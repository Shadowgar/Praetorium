use base64::Engine as _;
use nexus_journal::Timestamp;
use reqwest::{Client, Response, Url, header};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::time::{Duration, Instant};
use subtle::ConstantTimeEq as _;
use zeroize::Zeroizing;

use super::{Endpoint, Error, Galaxy, Observation, Payload, Scope};

const CLIENT_ID: &str = "faffbd61-f0ac-4fd9-9ad8-8a18088d0b46";
pub(super) const CALLBACK: &str = "praetorium://auth";
pub(super) const MAX_CALLBACK: usize = 8192;
pub(super) const AUTH_WINDOW: Duration = Duration::from_secs(300);
const AUTH: &str = "https://auth.frontierstore.net";
const MAX_TOKEN: usize = 16 * 1024;
const MAX_JSON: usize = 4 * 1024 * 1024;
const B64: base64::engine::GeneralPurpose = base64::engine::general_purpose::URL_SAFE_NO_PAD;

fn random_secret() -> Result<Zeroizing<String>, Error> {
    let mut bytes = Zeroizing::new([0; 32]);
    getrandom::fill(&mut *bytes).map_err(|_| Error::Random)?;
    Ok(Zeroizing::new(B64.encode(&*bytes)))
}

fn challenge(verifier: &str) -> String {
    B64.encode(Sha256::digest(verifier.as_bytes()))
}

pub(super) struct Pending {
    verifier: Zeroizing<String>,
    state: Zeroizing<String>,
    expires: Instant,
}

pub(super) enum Callback {
    Ignore,
    Denied,
    Code(Zeroizing<String>),
}

impl Pending {
    pub(super) fn new() -> Result<Self, Error> {
        Ok(Self {
            verifier: random_secret()?,
            state: random_secret()?,
            expires: Instant::now() + AUTH_WINDOW,
        })
    }

    pub(super) fn url(&self, auth: &str) -> Result<Url, Error> {
        let mut url = Url::parse(&format!("{auth}/auth")).map_err(|_| Error::Network)?;
        url.query_pairs_mut().extend_pairs([
            ("response_type", "code"),
            ("client_id", CLIENT_ID),
            ("audience", "frontier,steam,epic"),
            ("scope", "auth capi"),
            ("redirect_uri", CALLBACK),
            ("state", &self.state),
            ("code_challenge", &challenge(&self.verifier)),
            ("code_challenge_method", "S256"),
        ]);
        Ok(url)
    }

    pub(super) fn callback(&self, raw: &str, now: Instant) -> Callback {
        if now >= self.expires || !callback_shape(raw) {
            return Callback::Ignore;
        }
        let Ok(url) = Url::parse(raw) else {
            return Callback::Ignore;
        };
        let mut state = None;
        let mut code = None;
        let mut error = None;
        for (key, val) in url.query_pairs() {
            let slot = match key.as_ref() {
                "state" => &mut state,
                "code" => &mut code,
                "error" => &mut error,
                _ => continue,
            };
            if slot.replace(val).is_some() {
                return Callback::Ignore;
            }
        }
        if !state.is_some_and(|s| bool::from(s.as_bytes().ct_eq(self.state.as_bytes()))) {
            return Callback::Ignore;
        }
        match (code, error) {
            (Some(code), None)
                if !code.is_empty() && code.bytes().all(|b| b.is_ascii_graphic()) =>
            {
                Callback::Code(Zeroizing::new(code.into_owned()))
            }
            (None, Some(error)) if !error.is_empty() => Callback::Denied,
            _ => Callback::Ignore,
        }
    }
}

pub(super) fn callback_shape(raw: &str) -> bool {
    raw.len() <= MAX_CALLBACK
        && raw.starts_with("praetorium://auth?")
        && raw
            .bytes()
            .all(|b| b.is_ascii_graphic() && !matches!(b, b'#' | b'\\' | b'"'))
        && raw.as_bytes().iter().enumerate().all(|(i, b)| {
            *b != b'%'
                || raw
                    .as_bytes()
                    .get(i + 1..i + 3)
                    .is_some_and(|pair| pair.iter().all(u8::is_ascii_hexdigit))
        })
}

#[derive(Clone)]
pub(super) struct Api {
    client: Client,
    auth: String,
    #[cfg(test)]
    mock_capi: Option<String>,
}

impl Api {
    pub(super) fn new() -> Result<Self, Error> {
        Self::build(AUTH.into(), true)
    }

    fn build(auth: String, https: bool) -> Result<Self, Error> {
        let client = Client::builder()
            .user_agent(concat!("Praetorium/", env!("CARGO_PKG_VERSION")))
            .connect_timeout(Duration::from_secs(5))
            .timeout(Duration::from_secs(12))
            .redirect(reqwest::redirect::Policy::none())
            .retry(reqwest::retry::never())
            .https_only(https)
            .build()
            .map_err(|_| Error::Network)?;
        Ok(Self {
            client,
            auth,
            #[cfg(test)]
            mock_capi: None,
        })
    }

    #[cfg(test)]
    pub(super) fn mock(base: String) -> Self {
        let mut api = Self::build(base.clone(), false).unwrap();
        api.mock_capi = Some(base);
        api
    }

    pub(super) fn authorization_url(&self, pending: &Pending) -> Result<Url, Error> {
        pending.url(&self.auth)
    }

    pub(super) async fn exchange(
        &self,
        pending: Pending,
        code: Zeroizing<String>,
    ) -> Result<Unverified, Error> {
        self.token(
            &[
                ("grant_type", "authorization_code"),
                ("client_id", CLIENT_ID),
                ("redirect_uri", CALLBACK),
                ("code", &code),
                ("code_verifier", &pending.verifier),
            ],
            None,
        )
        .await
    }

    pub(super) async fn refresh(&self, refresh: &str) -> Result<Unverified, Error> {
        self.token(
            &[
                ("grant_type", "refresh_token"),
                ("client_id", CLIENT_ID),
                ("refresh_token", refresh),
            ],
            Some(refresh),
        )
        .await
    }

    async fn token(
        &self,
        form: &[(&str, &str)],
        previous: Option<&str>,
    ) -> Result<Unverified, Error> {
        let res = self
            .client
            .post(format!("{}/token", self.auth))
            .form(form)
            .send()
            .await
            .map_err(|_| Error::Network)?;
        let status = res.status().as_u16();
        let renewal = previous.is_some();
        match status {
            200 => {}
            400 | 401 => {
                #[derive(Deserialize)]
                struct OAuthError {
                    error: String,
                }
                let failure = decode::<OAuthError>(res, MAX_TOKEN).await;
                let (class, issue) = match failure.as_ref().map(|e| e.error.as_str()) {
                    Ok("invalid_grant") => ("invalid_grant", Error::AuthorizationExpired),
                    Ok("invalid_client" | "unauthorized_client") => ("client_refused", Error::AuthorizationRejected),
                    Ok("invalid_scope") => ("scope_refused", Error::Permissions),
                    Ok("server_error" | "temporarily_unavailable") => ("service", Error::Provider),
                    _ => (if failure.is_ok() { "other_oauth" } else { "non_oauth" },
                        if renewal && status == 401 { Error::RenewalUnauthorized } else if renewal { Error::Provider } else { Error::AuthorizationRejected }),
                };
                tracing::warn!(status, renewal, class, "Frontier token refusal");
                return Err(issue);
            }
            _ => {
                tracing::warn!(status, renewal, "Frontier token HTTP failure");
                return Err(response_error(&res));
            }
        }
        let mut wire: Token = decode(res, MAX_TOKEN).await.inspect_err(|issue| {
            tracing::warn!(status, renewal, ?issue, "Frontier token response");
        })?;
        if wire.scope.as_ref().is_some_and(|raw| {
            let scopes: Vec<_> = raw.split_ascii_whitespace().collect();
            !scopes.contains(&"auth")
                || !scopes.contains(&"capi")
                || scopes.iter().any(|s| !matches!(*s, "auth" | "capi"))
        }) {
            return Err(Error::Permissions);
        }
        if !wire.token_type.eq_ignore_ascii_case("bearer")
            || wire.expires_in == 0
            || wire.access_token.is_empty()
            || !wire.access_token.bytes().all(|b| b.is_ascii_graphic())
        {
            return Err(Error::Malformed);
        }
        let refresh = wire
            .refresh_token
            .take()
            .filter(|s| !s.is_empty())
            .or_else(|| previous.map(str::to_owned))
            .filter(|s| s.len() <= MAX_TOKEN && s.bytes().all(|b| b.is_ascii_graphic()))
            .ok_or(Error::Malformed)?;
        let expires = Instant::now()
            .checked_add(Duration::from_secs(wire.expires_in.min(86_400)))
            .ok_or(Error::Malformed)?;
        Ok(Unverified {
            access: Zeroizing::new(std::mem::take(&mut wire.access_token)),
            refresh: Zeroizing::new(refresh),
            expires,
        })
    }

    pub(super) async fn verify_account(
        &self,
        session: &Unverified,
        scope: &Scope,
    ) -> Result<Session, Error> {
        let res = self
            .client
            .get(format!("{}/decode", self.auth))
            .bearer_auth(&*session.access)
            .send()
            .await
            .map_err(|_| Error::Network)?;
        match res.status().as_u16() {
            200 => {}
            401 => return Err(Error::RefreshRequired),
            _ => return Err(response_error(&res)),
        }
        let identity: Identity = decode(res, MAX_TOKEN).await?;
        if !identity.usr.customer_id.matches_fid(&scope.fid) {
            return Err(Error::Identity);
        }
        Ok(Session {
            access: session.access.clone(),
            expires: session.expires,
        })
    }

    pub(super) async fn snapshot(
        &self,
        session: &Session,
        scope: &Scope,
        endpoint: Endpoint,
    ) -> Result<Observation, Error> {
        let host = match scope.galaxy {
            Galaxy::Live => "https://companion.orerve.net",
            Galaxy::Legacy => "https://legacy-companion.orerve.net",
        };
        #[cfg(test)]
        let host = self.mock_capi.as_deref().unwrap_or(host);
        let request = self
            .client
            .get(format!("{host}{}", endpoint.path()))
            .bearer_auth(&*session.access)
            .header(header::ACCEPT, "application/json");
        let res = request.send().await.map_err(|_| Error::Network)?;
        if res.status().as_u16() != 200 {
            let issue = response_error(&res);
            tracing::info!(?endpoint, status = res.status().as_u16(), ?issue, "Frontier snapshot status");
            return Err(issue);
        }
        let source_time = res
            .headers()
            .get(header::LAST_MODIFIED)
            .and_then(|h| h.to_str().ok())
            .and_then(|s| {
                chrono::NaiveDateTime::parse_from_str(s, "%a, %d %b %Y %H:%M:%S GMT").ok()
            })
            .map(|d| Timestamp(d.and_utc().timestamp()))
            .filter(|t| *t > Timestamp::ZERO && *t <= Timestamp::now());
        let body = bounded_body(res, MAX_JSON).await?;
        let payload = Payload::parse(endpoint, &body, scope)?;
        Ok(Observation {
            received: Timestamp::now(),
            source_time,
            payload,
        })
    }
}

async fn decode<T: serde::de::DeserializeOwned>(
    response: Response,
    max: usize,
) -> Result<T, Error> {
    let body = bounded_body(response, max).await?;
    serde_json::from_slice(&body).map_err(|_| Error::Malformed)
}

async fn bounded_body(mut response: Response, max: usize) -> Result<Zeroizing<Vec<u8>>, Error> {
    if response.content_length().is_some_and(|n| n > max as u64) {
        return Err(Error::TooLarge);
    }
    let mut body = Zeroizing::new(Vec::new());
    while let Some(chunk) = response.chunk().await.map_err(|_| Error::Network)? {
        if chunk.len() > max - body.len() {
            return Err(Error::TooLarge);
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

fn response_error(response: &Response) -> Error {
    match response.status().as_u16() {
        204 => Error::NoData,
        206 => Error::Incomplete,
        401 => Error::RefreshRequired,
        403 => Error::Permissions,
        504 => Error::GatewayTimeout,
        404 | 410 => Error::Unavailable,
        405 | 501 => Error::Unsupported,
        418 | 429 | 503 => {
            let seconds = response
                .headers()
                .get(header::RETRY_AFTER)
                .and_then(|v| v.to_str().ok())
                .and_then(|v| {
                    v.parse::<u64>().ok().or_else(|| {
                        chrono::NaiveDateTime::parse_from_str(v, "%a, %d %b %Y %H:%M:%S GMT")
                            .ok()
                            .map(|d| (d.and_utc().timestamp() - Timestamp::now().0).max(0) as u64)
                    })
                });
            // An absent or invalid Retry-After still receives a bounded cooldown.
            Error::Backoff(seconds.unwrap_or(60).max(60))
        }
        300..=399 => Error::Unavailable,
        _ => Error::Provider,
    }
}

#[derive(Deserialize)]
struct Token {
    access_token: String,
    refresh_token: Option<String>,
    token_type: String,
    expires_in: u64,
    scope: Option<String>,
}

impl Drop for Token {
    fn drop(&mut self) {
        use zeroize::Zeroize;
        self.access_token.zeroize();
        self.refresh_token.zeroize();
    }
}

#[derive(Clone)]
pub(super) struct Unverified {
    access: Zeroizing<String>,
    pub(super) refresh: Zeroizing<String>,
    pub(super) expires: Instant,
}

#[derive(Clone)]
pub(super) struct Session {
    access: Zeroizing<String>,
    pub(super) expires: Instant,
}

#[derive(Deserialize)]
struct Identity {
    usr: User,
}

#[derive(Deserialize)]
struct User {
    customer_id: CustomerId,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum CustomerId {
    Number(u64),
    Text(String),
}

impl CustomerId {
    fn matches_fid(&self, fid: &str) -> bool {
        let Some(id) = fid.strip_prefix('F') else {
            return false;
        };
        match self {
            Self::Number(n) => id == n.to_string(),
            Self::Text(s) => s == id,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pkce_matches_rfc_and_generates_independent_state() {
        assert_eq!(
            challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"),
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
        let a = Pending::new().unwrap();
        let b = Pending::new().unwrap();
        assert!(a.verifier.len() == 43 && a.state.len() == 43);
        assert!(a.verifier != a.state && a.state != b.state && a.verifier != b.verifier);
        let url = a.url(AUTH).unwrap();
        let query: std::collections::HashMap<_, _> = url.query_pairs().collect();
        assert_eq!(url.host_str(), Some("auth.frontierstore.net"));
        assert_eq!(
            query.get("redirect_uri").map(|v| v.as_ref()),
            Some(CALLBACK)
        );
        assert_eq!(
            query.get("code_challenge_method").map(|v| v.as_ref()),
            Some("S256")
        );
        assert!(!url.as_str().contains(a.verifier.as_str()));
    }

    #[test]
    fn callbacks_require_the_exact_uri_one_state_and_a_current_attempt() {
        let a = Pending::new().unwrap();
        let b = Pending::new().unwrap();
        let state = a.state.as_str();
        let uri = format!("{CALLBACK}?code=fixture-state-check&state={state}");
        let now = Instant::now();
        assert!(matches!(a.callback(&uri, now), Callback::Code(_)));
        for callback in [
            format!("praetorium://auth/?code=code&state={state}"),
            format!("praetorium://auth.evil?code=code&state={state}"),
            format!("praetorium://user@auth?code=code&state={state}"),
            format!("praetorium://auth:12?code=code&state={state}"),
            format!("{uri}#fragment"),
            format!("{uri}&state={state}"),
            format!("{uri}&code=duplicate"),
            format!("{uri}&error=access_denied"),
            format!("{CALLBACK}?code=%00&state={state}"),
            format!("{CALLBACK}?code=%xx&state={state}"),
            format!("{CALLBACK}?code=x&state=other"),
        ] {
            assert!(matches!(a.callback(&callback, now), Callback::Ignore));
        }
        assert!(matches!(a.callback(&uri, a.expires), Callback::Ignore));
        assert!(matches!(b.callback(&uri, now), Callback::Ignore));
        assert!(matches!(
            a.callback(
                &format!("{CALLBACK}?error=access_denied&state={state}"),
                now
            ),
            Callback::Denied
        ));
    }
}
