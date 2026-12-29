//! Which model service answers, plus the HTTP plumbing shared by the protocol clients.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::cell::{Cell, RefCell};
use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use tokio::runtime::Handle;
use crate::budget::{QuestionPolicy, TaskClass};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ProviderKind {
    /// Google Gemini through its OpenAI-compatible endpoint (has a free tier).
    #[default]
    Gemini,
    /// Anthropic Claude (native Messages API, prompt caching).
    Claude,
    /// A model running on this PC (Ollama, LM Studio, llama.cpp server): free, no key.
    Local,
    /// Any other OpenAI-compatible service (OpenRouter, DeepSeek, Groq, …).
    Custom,
    /// OpenAI through its native Responses API.
    OpenAi,
}

impl ProviderKind {
    pub const ALL: [ProviderKind; 5] = [ProviderKind::Gemini, ProviderKind::OpenAi, ProviderKind::Claude, ProviderKind::Local, ProviderKind::Custom];

    pub fn label(self) -> &'static str {
        match self {
            ProviderKind::Gemini => "Google Gemini",
            ProviderKind::Claude => "Anthropic Claude",
            ProviderKind::Local => "Local model (Ollama, LM Studio)",
            ProviderKind::Custom => "Other OpenAI-compatible service",
            ProviderKind::OpenAi => "OpenAI (Responses)",
        }
    }

    pub fn needs_key(self) -> bool {
        !matches!(self, ProviderKind::Local)
    }

    /// Only Local and Custom accept a user-supplied address.
    pub fn takes_address(self) -> bool {
        matches!(self, ProviderKind::Local | ProviderKind::Custom)
    }

    /// Where users get an API key.
    pub fn key_url(self) -> Option<&'static str> {
        match self {
            ProviderKind::Gemini => Some("https://aistudio.google.com/apikey"),
            ProviderKind::Claude => Some("https://platform.claude.com/settings/keys"),
            ProviderKind::OpenAi => Some("https://platform.openai.com/api-keys"),
            _ => None,
        }
    }

    pub fn default_base_url(self) -> &'static str {
        match self {
            ProviderKind::Gemini => "https://generativelanguage.googleapis.com/v1beta/openai/",
            ProviderKind::Claude => "https://api.anthropic.com/v1/",
            ProviderKind::Local => "http://localhost:11434/v1/",
            ProviderKind::Custom => "",
            ProviderKind::OpenAi => "https://api.openai.com/v1/",
        }
    }
}

/// The complete normalized API base, including its path. The provider is part of the credential identity.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Destination {
    kind: ProviderKind,
    base: String,
}

impl fmt::Debug for Destination {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Destination").field("kind", &self.kind).finish_non_exhaustive()
    }
}

impl Destination {
    pub fn new(kind: ProviderKind, address: &str) -> Result<Self, AiError> {
        let address = address.trim();
        let raw = if kind.takes_address() && !address.is_empty() { address } else { kind.default_base_url() };
        let mut base = reqwest::Url::parse(raw).map_err(|_| AiError::Destination)?;
        let loopback = is_loopback(&base);
        if !(base.scheme() == "https" && base.has_host() || base.scheme() == "http" && loopback)
            || !base.username().is_empty() || base.password().is_some() || base.query().is_some() || base.fragment().is_some()
        {
            return Err(AiError::Destination);
        }
        if !base.path().ends_with('/') {
            let path = format!("{}/", base.path());
            base.set_path(&path);
        }
        Ok(Self { kind, base: base.into() })
    }

    pub fn is_loopback(&self) -> bool {
        reqwest::Url::parse(&self.base).is_ok_and(|url| is_loopback(&url))
    }

    pub fn base_url(&self) -> &str {
        &self.base
    }
}

fn is_loopback(url: &reqwest::Url) -> bool {
    url.host_str().is_some_and(|host| {
        host == "localhost" || host.trim_matches(['[', ']']).parse::<std::net::IpAddr>().is_ok_and(|ip| ip.is_loopback())
    })
}

#[derive(Clone)]
struct Credential {
    destination: Destination,
    key: String,
}

/// An immutable model connection for one request. Keys are attached only to their exact destination.
#[derive(Clone, Default)]
pub struct ProviderConfig {
    pub kind: ProviderKind,
    pub model: String,
    pub base_url: String,
    credential: Option<Credential>,
    pub openai_enabled: bool,
    pub openai_text_only: bool,
    pub confirmed_tool_support: bool,
}

impl fmt::Debug for ProviderConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ProviderConfig").field("kind", &self.kind).finish_non_exhaustive()
    }
}

impl ProviderConfig {
    pub fn new(kind: ProviderKind, base_url: String, model: String) -> Self {
        Self { kind, base_url, model, ..Self::default() }
    }

    pub fn destination(&self) -> Result<Destination, AiError> {
        Destination::new(self.kind, &self.base_url)
    }

    pub fn with_credential(mut self, destination: Destination, key: String) -> Self {
        self.credential = Some(Credential { destination, key });
        self
    }

    fn key_for(&self, destination: &Destination) -> Option<&str> {
        self.credential.as_ref().filter(|c| c.destination == *destination).map(|c| c.key.trim()).filter(|key| !key.is_empty())
    }

    /// Keep only a bounded model identifier for in-memory usage details.
    pub fn measurement_model(&self, model: &str) -> Option<String> {
        let model = model.trim();
        if model.is_empty() || model.len() > 128
            || !model.bytes().all(|byte| byte.is_ascii_alphanumeric() || b"-_.:/@+".contains(&byte))
            || self.credential.as_ref().is_some_and(|c| {
                let key = c.key.trim();
                !key.is_empty() && model.contains(key)
            })
        {
            return None;
        }
        Some(model.to_owned())
    }

    pub(crate) fn reported_model(&self, response: &Value) -> crate::agent::ReportedModel {
        use crate::agent::ReportedModel;
        match response.get("model") {
            None | Some(Value::Null) => ReportedModel::Unavailable,
            Some(value) => value.as_str().and_then(|model| self.measurement_model(model))
                .map_or(ReportedModel::Invalid, ReportedModel::Identified),
        }
    }

    pub(crate) fn pricing_matches(&self, requested: &str, reported: &str) -> bool {
        let Some(configured) = self.measurement_model(&self.model) else { return false };
        if requested.trim() != configured {
            return false;
        }
        configured == reported
            // OpenAI documents this snapshot under the alias's pricing. The alias
            // may resolve to this snapshot, but a pinned request must match exactly.
            || (configured == "gpt-5.4-mini" && reported == "gpt-5.4-mini-2026-03-17"
                && self.destination().is_ok_and(|destination| {
                    destination.base_url() == ProviderKind::OpenAi.default_base_url()
                }))
    }

    pub fn has_credential(&self) -> bool {
        self.destination().is_ok_and(|destination| self.key_for(&destination).is_some())
    }

    fn authorize_kind(&self) -> Result<(), AiError> {
        if self.kind == ProviderKind::OpenAi {
            if !self.openai_enabled {
                return Err(AiError::OptIn);
            }
            if self.model.trim().is_empty() || self.model.len() > 256 {
                return Err(AiError::NoModel);
            }
        }
        Ok(())
    }

    pub fn is_ready(&self) -> bool {
        self.authorize_kind().is_ok() && !self.model.trim().is_empty() && self.model.len() <= 256
            && self.destination().is_ok() && (!self.kind.needs_key() || self.has_credential())
    }

    /// Known capability pairs are explicit. An unlisted model can use tools if the user confirms support.
    pub fn known_tool_support(&self) -> bool {
        matches!((self.kind, self.model.trim()),
            (ProviderKind::OpenAi, "gpt-5" | "gpt-5-mini" | "gpt-5-nano" | "gpt-5.4-mini" | "gpt-5.4-mini-2026-03-17" | "gpt-4.1" | "gpt-4.1-mini" | "gpt-4.1-nano")
            | (ProviderKind::Gemini, "gemini-2.5-flash" | "gemini-2.5-flash-lite" | "gemini-3.1-flash-lite" | "gemini-3.5-flash")
            | (ProviderKind::Claude, "claude-haiku-4-5" | "claude-sonnet-4-6" | "claude-opus-4-6"
                | "claude-haiku-5-5" | "claude-sonnet-5-5" | "claude-opus-5-5"))
    }

    pub fn tools_enabled(&self) -> bool {
        !(self.kind == ProviderKind::OpenAi && self.openai_text_only)
            && (self.known_tool_support() || self.confirmed_tool_support)
    }

    pub fn model_budget(&self, policy: QuestionPolicy) -> ModelBudget {
        let short = policy.class == TaskClass::Explanation;
        let reasoning_effort = match (self.kind, self.model.trim()) {
            // GPT-5.4 mini defaults to none and does not accept the older minimal setting.
            (ProviderKind::OpenAi, "gpt-5.4-mini" | "gpt-5.4-mini-2026-03-17") =>
                Some(if policy.class == TaskClass::Planning { "medium" } else { "low" }),
            (ProviderKind::OpenAi, "gpt-5" | "gpt-5-mini" | "gpt-5-nano")
            | (ProviderKind::Gemini, "gemini-3.1-flash-lite") => {
                Some(if policy.expanded { "medium" } else if short { "minimal" } else { "low" })
            }
            (ProviderKind::Gemini, "gemini-2.5-flash" | "gemini-2.5-flash-lite") => {
                Some(if short { "none" } else { "low" })
            }
            (ProviderKind::Claude, "claude-haiku-5-5" | "claude-sonnet-5-5" | "claude-opus-5-5") => {
                Some(if policy.expanded { "medium" } else { "low" })
            }
            _ => None,
        };
        let output_tokens = if self.kind == ProviderKind::OpenAi && self.openai_text_only {
            crate::TEXT_ONLY_OUTPUT_TOKENS
        } else {
            policy.output_tokens
        };
        ModelBudget { output_tokens, reasoning_effort }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ModelBudget {
    pub output_tokens: u32,
    pub reasoning_effort: Option<&'static str>,
}

pub const QUESTION_TIMEOUT: Duration = Duration::from_secs(90);
pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
pub const MAX_RETRIES: u8 = 2;
pub const MAX_REQUEST_BYTES: usize = 96 * 1024;
const MAX_RESPONSE_BYTES: usize = 256 * 1024;

/// Wall-clock and retry budget shared by discovery and every round of one question.
pub struct RequestBudget {
    pub deadline: Instant,
    retries: Cell<u8>,
    model_budget: Option<ModelBudget>,
    reported_model: RefCell<crate::agent::ReportedModel>,
}

impl RequestBudget {
    pub fn new(deadline: Instant) -> Self {
        Self { deadline, retries: Cell::new(MAX_RETRIES), model_budget: None, reported_model: RefCell::default() }
    }

    pub fn with_model_budget(mut self, model_budget: ModelBudget) -> Self {
        self.model_budget = Some(model_budget);
        self
    }

    pub(crate) fn model_budget(&self, cfg: &ProviderConfig) -> ModelBudget {
        self.model_budget.unwrap_or(ModelBudget {
            output_tokens: if cfg.kind == ProviderKind::OpenAi && cfg.openai_text_only {
                crate::TEXT_ONLY_OUTPUT_TOKENS
            } else {
                crate::agent::MAX_OUTPUT_TOKENS
            },
            reasoning_effort: None,
        })
    }

    pub(crate) fn take_reported_model(&self) -> crate::agent::ReportedModel {
        self.reported_model.take()
    }

    fn retry(&self) -> bool {
        let remaining = self.retries.get();
        self.retries.set(remaining.saturating_sub(1));
        remaining > 0
    }
}

/// Model-only transport. Redirects are never followed. There is no fallback to a caller's ambient client.
#[derive(Clone)]
pub struct ProviderHttp {
    remote: Result<reqwest::Client, AiError>,
    loopback: Result<reqwest::Client, AiError>,
}

impl Default for ProviderHttp {
    fn default() -> Self {
        let client = |direct| {
            let builder = reqwest::Client::builder().redirect(reqwest::redirect::Policy::none()).retry(reqwest::retry::never()).user_agent(concat!("Praetorium/", env!("CARGO_PKG_VERSION")));
            let builder = if direct { builder.no_proxy() } else { builder };
            builder.build().map_err(|_| AiError::Http("could not initialize the model connection".into()))
        };
        Self { remote: client(false), loopback: client(true) }
    }
}

impl ProviderHttp {
    pub(crate) fn request(&self, rt: &Handle, cfg: &ProviderConfig, path: &str, body: Option<&Value>, stop: Option<&AtomicBool>, budget: &RequestBudget) -> Result<Value, AiError> {
        cfg.authorize_kind()?;
        let destination = cfg.destination()?;
        // Only loopback is allowed to use HTTP. Keep cleartext loopback requests out of ambient proxies.
        let connection = if destination.is_loopback() { &self.loopback } else { &self.remote };
        let client = connection.as_ref().map_err(Clone::clone)?;
        let headers = auth_headers(cfg, &destination)?;
        let url = format!("{}{path}", destination.base_url());
        let value = send_json(client, rt, &url, &headers, body, stop, budget, body.is_none())?;
        if body.is_some() {
            budget.reported_model.replace(cfg.reported_model(&value));
        }
        Ok(value)
    }
}

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum AiError {
    #[error("enter an HTTPS model address or a loopback HTTP address without embedded credentials, query or fragment")]
    Destination,
    #[error("connect a credential for this model service first")]
    Credential,
    #[error("network error: {0}")]
    Http(String),
    #[error("{message} (HTTP {code})")]
    Status { code: u16, message: String },
    #[error("unexpected answer from the model service: {0}")]
    Parse(String),
    #[error("enable OpenAI requests in Ask settings first")]
    OptIn,
    #[error("the model refused the request")]
    Refused,
    #[error("the model returned an incomplete answer; try a shorter question or a different supported model")]
    Incomplete,
    #[error("the model service did not complete the response")]
    ResponseFailed,
    #[error("the question exceeded its time limit")]
    Deadline,
    #[error("the assistant reached its {0} limit; try a more specific question")]
    Limit(&'static str),
    #[error("This request would exceed the estimated session spending limit. Review the limit and reserved spending in AI usage.")]
    SpendLimit,
    #[error("Set input and output rates for the configured model in Ask settings to use the session spending limit.")]
    MissingRates,
    #[error("Earlier hosted spending could not be priced, so the spending limit blocks more requests in this app session.")]
    UnpricedSession,
    #[error("no model available")]
    NoModel,
    #[error("the tools offered for this question did not provide enough information")]
    InsufficientTools,
    /// The commander stopped the question.
    #[error("stopped")]
    Stopped,
}

impl AiError {
    /// Bad or missing API key.
    pub fn is_auth(&self) -> bool {
        matches!(self, AiError::Status { code: 400 | 401 | 403, message } if message.to_lowercase().contains("key") || message.to_lowercase().contains("auth") || message.to_lowercase().contains("permission"))
            || matches!(self, AiError::Status { code: 401 | 403, .. })
    }
}

/// A bounded request. Completion POSTs are never automatically reissued.
fn send_json(
    http: &reqwest::Client, rt: &Handle, url: &str, headers: &[(&str, String)],
    body: Option<&Value>, stop: Option<&AtomicBool>, budget: &RequestBudget, retryable_request: bool,
) -> Result<Value, AiError> {
    let body = body.map(serde_json::to_vec).transpose().map_err(|_| AiError::Parse("could not encode request".into()))?;
    if body.as_ref().is_some_and(|body| body.len() > MAX_REQUEST_BYTES) {
        return Err(AiError::Limit("request size"));
    }
    let mut attempt = 0u32;
    loop {
        if is_set(stop) {
            return Err(AiError::Stopped);
        }
        let left = budget.deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(AiError::Deadline);
        }
        let mut req = match &body {
            Some(b) => http.post(url).header("content-type", "application/json").body(b.clone()),
            None => http.get(url),
        };
        for (k, v) in headers {
            let mut value = reqwest::header::HeaderValue::from_str(v).map_err(|_| AiError::Credential)?;
            value.set_sensitive(matches!(*k, "authorization" | "x-api-key"));
            req = req.header(*k, value);
        }
        let request = async move {
            let mut response = req.timeout(left.min(REQUEST_TIMEOUT)).send().await?;
            let status = response.status().as_u16();
            let retry_after = response.headers().get("retry-after").and_then(|v| v.to_str().ok()).and_then(|s| s.trim().parse::<u64>().ok());
            let mut bytes = Vec::new();
            if response.status().is_success() {
                while let Some(chunk) = response.chunk().await? {
                    if chunk.len() > MAX_RESPONSE_BYTES - bytes.len() {
                        return Ok((status, retry_after, None));
                    }
                    bytes.extend_from_slice(&chunk);
                }
            }
            Ok::<_, reqwest::Error>((status, retry_after, Some(bytes)))
        };
        let res = rt.block_on(async {
            tokio::select! {
                biased;
                result = request => Some(result),
                () = until_set(stop) => None,
            }
        });
        let Some(res) = res else { return Err(AiError::Stopped) };
        if Instant::now() >= budget.deadline && !matches!(&res, Ok((200..=299, _, Some(_)))) {
            return Err(AiError::Deadline);
        }
        let (error, retry_delay) = match res {
            Ok((200..=299, _, Some(bytes))) => {
                return serde_json::from_slice(&bytes).map_err(|_| AiError::Parse("invalid JSON response".into()));
            }
            Ok((200..=299, _, None)) => return Err(AiError::Limit("response size")),
            Ok((code, retry_after, _)) => {
                let delay = (code >= 500 || (code == 429 && retry_after.is_some()))
                    .then(|| Duration::from_secs(retry_after.unwrap_or(1 << attempt).min(5)));
                let message = match code {
                    300..=399 => "The model service redirected the request. Check its configured address.",
                    400 => "The model service rejected the request. Check that the configured model supports the selected features.",
                    401 | 403 => "The model service rejected authorization.",
                    404 => "The model or service path was not found.",
                    429 => "The service returned a rate or quota limit.",
                    _ => "The model service rejected the request.",
                };
                (AiError::Status { code, message: message.into() }, delay)
            }
            Err(e) => {
                let message = if e.is_timeout() { "model request timed out" } else { "request could not be sent or read" };
                let delay = (e.is_timeout() || e.is_connect()).then(|| Duration::from_secs(1 + u64::from(attempt)));
                (AiError::Http(message.into()), delay)
            }
        };
        if let Some(delay) = retry_delay
            && retryable_request
            && budget.retry()
        {
            pause(delay.min(budget.deadline.saturating_duration_since(Instant::now())), stop);
            attempt += 1;
        } else {
            return Err(error);
        }
    }
}

fn is_set(stop: Option<&AtomicBool>) -> bool {
    stop.is_some_and(|s| s.load(Ordering::Relaxed))
}

/// Resolves once `stop` is set; never without a flag.
async fn until_set(stop: Option<&AtomicBool>) {
    match stop {
        Some(s) => {
            while !s.load(Ordering::Relaxed) {
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
        }
        None => std::future::pending().await,
    }
}

/// Waits `d` before a retry, or less once `stop` is set.
fn pause(d: Duration, stop: Option<&AtomicBool>) {
    let end = Instant::now() + d;
    while !is_set(stop) {
        let left = end.saturating_duration_since(Instant::now());
        if left.is_zero() {
            break;
        }
        std::thread::sleep(left.min(Duration::from_millis(100)));
    }
}

/// The provider's model IDs. Discovery and completion use the same destination and stop flag.
pub fn list_models(http: &ProviderHttp, rt: &Handle, cfg: &ProviderConfig, stop: &AtomicBool) -> Result<Vec<String>, AiError> {
    list_models_with_budget(http, rt, cfg, stop, &RequestBudget::new(Instant::now() + QUESTION_TIMEOUT))
}

pub fn list_models_with_budget(
    http: &ProviderHttp, rt: &Handle, cfg: &ProviderConfig, stop: &AtomicBool, budget: &RequestBudget,
) -> Result<Vec<String>, AiError> {
    let v = http.request(rt, cfg, "models", None, Some(stop), budget)?;
    let ids = v
        .get("data")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(|m| m.get("id").and_then(Value::as_str)).map(|s| s.trim_start_matches("models/").to_string()).collect())
        .unwrap_or_default();
    Ok(ids)
}

fn auth_headers(cfg: &ProviderConfig, destination: &Destination) -> Result<Vec<(&'static str, String)>, AiError> {
    let key = cfg.key_for(destination);
    if cfg.kind.needs_key() && key.is_none() {
        return Err(AiError::Credential);
    }
    Ok(match (cfg.kind, key) {
        (ProviderKind::Claude, Some(key)) => vec![("x-api-key", key.to_string()), ("anthropic-version", "2023-06-01".to_string())],
        (_, Some(key)) => vec![("authorization", format!("Bearer {key}"))],
        (_, None) => Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_openai_needs_consent_and_its_own_endpoint_bound_key_and_model() {
        let official = "https://api.openai.com/v1/";
        let custom = Destination::new(ProviderKind::Custom, official).unwrap();
        let native = Destination::new(ProviderKind::OpenAi, "https://example.invalid/").unwrap();
        assert_eq!(native.base_url(), official);
        assert_ne!(custom, native);
        let mut cfg = ProviderConfig::new(ProviderKind::OpenAi, String::new(), "fixture-model".into())
            .with_credential(custom, "fixture-custom-key".into());
        assert_eq!(cfg.authorize_kind(), Err(AiError::OptIn));
        cfg.openai_enabled = true;
        assert!(!cfg.is_ready());
        cfg = cfg.with_credential(native, "fixture-native-key".into());
        assert!(cfg.is_ready());
        assert!(!format!("{cfg:?}").contains("fixture-native-key"));
        cfg.model.clear();
        assert!(!cfg.is_ready());
    }

    #[test]
    fn retry_budget_is_shared_and_non_retryable_posts_are_sent_once() {
        use std::io::{BufRead, BufReader, Write};
        use std::net::TcpListener;

        let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(1).enable_all().build().unwrap();
        let http = ProviderHttp::default();
        let client = http.loopback.as_ref().unwrap();
        let budget = RequestBudget::new(Instant::now() + Duration::from_secs(10));
        for (allow_retry, expected) in [(false, 1), (true, 3), (true, 1)] {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let url = format!("http://{}/test", listener.local_addr().unwrap());
            listener.set_nonblocking(true).unwrap();
            let server = std::thread::spawn(move || {
                let deadline = Instant::now() + Duration::from_secs(3);
                let mut count = 0;
                while count < expected && Instant::now() < deadline {
                    let (mut stream, _) = match listener.accept() {
                        Ok(pair) => pair,
                        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                            std::thread::sleep(Duration::from_millis(5));
                            continue;
                        }
                        Err(e) => panic!("{e}"),
                    };
                    // Windows may inherit nonblocking mode from the listener. Once accepted,
                    // read the local fixture request with the finite timeout below.
                    stream.set_nonblocking(false).unwrap();
                    stream.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
                    let mut reader = BufReader::new(&mut stream);
                    let mut line = String::new();
                    while reader.read_line(&mut line).unwrap() != 0 && line != "\r\n" {
                        line.clear();
                    }
                    stream.write_all(b"HTTP/1.1 429 Too Many Requests\r\nRetry-After: 0\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").unwrap();
                    count += 1;
                }
                count
            });
            let request = serde_json::json!({});
            let error = send_json(client, rt.handle(), &url, &[], Some(&request), None, &budget, allow_retry).unwrap_err();
            assert!(matches!(error, AiError::Status { code: 429, .. }));
            assert_eq!(server.join().unwrap(), expected);
        }
    }

    #[test]
    fn urls_keys_and_errors() {
        let c = ProviderConfig { kind: ProviderKind::Custom, base_url: "https://example.org/v1".into(), ..Default::default() };
        assert_eq!(c.destination().unwrap().base_url(), "https://example.org/v1/");
        assert!(!c.is_ready(), "custom services need a key");
        assert!(ProviderConfig::new(ProviderKind::Local, String::new(), "fixture".into()).is_ready());
        let k = ProviderConfig::default();
        let destination = k.destination().unwrap();
        let k = k.with_credential(destination.clone(), "synthetic".into());
        assert!(!format!("{k:?}").contains("synthetic"));
        assert_eq!(auth_headers(&k, &destination).unwrap()[0].1, "Bearer synthetic");
        assert!(AiError::Status { code: 400, message: "API key not valid. Please pass a valid API key.".into() }.is_auth());
    }

    #[test]
    fn gemini_and_claude_ignore_a_left_over_address() {
        // Switching from a custom service back to Gemini used to keep sending Gemini's key to the custom address.
        for kind in [ProviderKind::Gemini, ProviderKind::Claude] {
            let c = ProviderConfig { kind, base_url: "https://agentrouter.org/v1".into(), ..Default::default() };
            assert_eq!(c.destination().unwrap().base_url(), kind.default_base_url(), "{kind:?}");
        }
        let local = ProviderConfig { kind: ProviderKind::Local, base_url: "http://localhost:1234/v1".into(), ..Default::default() };
        assert_eq!(local.destination().unwrap().base_url(), "http://localhost:1234/v1/", "LM Studio's port is kept");
    }

    #[test]
    fn endpoint_must_be_transport_safe() {
        for base_url in ["http://example.invalid/v1", "https://user:pass@example.invalid/v1", "https://example.invalid/v1?token=synthetic", "https://example.invalid/v1#api"] {
            let cfg = ProviderConfig { kind: ProviderKind::Custom, base_url: base_url.into(), ..Default::default() };
            assert_eq!(cfg.destination(), Err(AiError::Destination));
        }
        let cfg = ProviderConfig { kind: ProviderKind::Local, base_url: "http://example.invalid/v1".into(), ..Default::default() };
        assert!(!cfg.is_ready(), "remote model addresses require HTTPS even in Local");
    }

    #[test]
    fn one_key_is_valid_for_one_destination() {
        let custom = ProviderConfig::new(ProviderKind::Custom, "https://example.invalid/api".into(), String::new());
        let destination = custom.destination().unwrap();
        let mut config = custom.with_credential(destination.clone(), "fixture-token".into());
        assert_eq!(auth_headers(&config, &destination).unwrap()[0].1, "Bearer fixture-token");
        config.base_url = "https://example.invalid/other".into();
        assert_eq!(auth_headers(&config, &config.destination().unwrap()), Err(AiError::Credential));
        config.kind = ProviderKind::Local;
        assert!(auth_headers(&config, &config.destination().unwrap()).unwrap().is_empty());
        config.kind = ProviderKind::Claude;
        let dest = config.destination().unwrap();
        assert_eq!(auth_headers(&config, &dest), Err(AiError::Credential));
        let config = config.with_credential(dest.clone(), "claude-fixture".into());
        assert_eq!(auth_headers(&config, &dest).unwrap()[0], ("x-api-key", "claude-fixture".into()));
    }

    #[test]
    fn discovery_is_bound_and_redirects_stay_unfollowed() {
        use std::io::{BufRead, BufReader, Write};
        use std::net::TcpListener;

        let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(1).enable_all().build().unwrap();
        let origin = TcpListener::bind("127.0.0.1:0").unwrap();
        let other = TcpListener::bind("127.0.0.1:0").unwrap();
        other.set_nonblocking(true).unwrap();
        let address = origin.local_addr().unwrap();
        let target = other.local_addr().unwrap();
        origin.set_nonblocking(true).unwrap();
        let server = std::thread::spawn(move || {
            let deadline = Instant::now() + Duration::from_secs(5);
            let mut conn = loop {
                match origin.accept() {
                    Ok((socket, _)) => break socket,
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock && Instant::now() < deadline => std::thread::sleep(Duration::from_millis(10)),
                    Err(error) => panic!("synthetic model server did not receive a request: {error}"),
                }
            };
            conn.set_nonblocking(false).unwrap();
            conn.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
            let mut reader = BufReader::new(&mut conn);
            let mut head = String::new();
            loop {
                let mut line = String::new();
                if reader.read_line(&mut line).unwrap() == 0 || line == "\r\n" { break; }
                head.push_str(&line);
            }
            let body = "private-fixture-response";
            write!(conn, "HTTP/1.1 307 Temporary Redirect\r\nLocation: http://{target}/models\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
            head
        });
        let cfg = ProviderConfig::new(ProviderKind::Custom, format!("http://{address}/v1"), String::new());
        let cfg = cfg.clone().with_credential(cfg.destination().unwrap(), "synthetic-auth".into());
        let stop = AtomicBool::new(false);
        let err = list_models(&ProviderHttp::default(), runtime.handle(), &cfg, &stop).unwrap_err();
        assert!(matches!(err, AiError::Status { code: 307, .. }));
        assert!(!err.to_string().contains("private-fixture-response"));
        let request = server.join().unwrap();
        assert!(request.starts_with("GET /v1/models "));
        assert!(request.contains("authorization: Bearer synthetic-auth"));
        assert_eq!(other.accept().unwrap_err().kind(), std::io::ErrorKind::WouldBlock);
    }

    #[test]
    fn measurement_model_omits_credentials_and_unbounded_labels() {
        let cfg = ProviderConfig::new(ProviderKind::OpenAi, String::new(), String::new());
        let destination = cfg.destination().unwrap();
        let cfg = cfg.with_credential(destination, "synthetic-key".into());
        assert_eq!(cfg.measurement_model("  qwen3:8b  ").as_deref(), Some("qwen3:8b"));
        assert_eq!(cfg.measurement_model("model/synthetic-key"), None);
        assert_eq!(cfg.measurement_model(&"x".repeat(129)), None);
        assert_eq!(cfg.measurement_model("synthetic question text"), None);
    }

    #[test]
    fn loopback_completions_preserve_local_and_custom_wire_behavior() {
        use crate::{Backend, Remote, Turn};
        use std::io::{BufRead, BufReader, Read, Write};
        use std::net::TcpListener;

        let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(1).enable_all().build().unwrap();
        let http = ProviderHttp::default();
        for (kind, status, body) in [
            (ProviderKind::Local, "200 OK", r#"{"choices":[{"message":{"content":"Fixture answer"}}]}"#),
            (ProviderKind::Custom, "401 Unauthorized", r#"{"error":"synthetic credential rejected"}"#),
            (ProviderKind::Custom, "200 OK", r#"{"choices":[{"message":"wrong shape"}],"usage":{"prompt_tokens":13,"completion_tokens":0}}"#),
        ] {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let address = listener.local_addr().unwrap();
            listener.set_nonblocking(true).unwrap();
            let server = std::thread::spawn(move || {
                let deadline = Instant::now() + Duration::from_secs(5);
                let mut socket = loop {
                    match listener.accept() {
                        Ok((socket, _)) => break socket,
                        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock && Instant::now() < deadline => std::thread::sleep(Duration::from_millis(10)),
                        Err(e) => panic!("fixture request failed: {e}"),
                    }
                };
                socket.set_nonblocking(false).unwrap();
                socket.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
                let mut reader = BufReader::new(&mut socket);
                let mut header = String::new();
                loop {
                    let mut line = String::new();
                    if reader.read_line(&mut line).unwrap() == 0 || line == "\r\n" { break; }
                    header.push_str(&line);
                }
                let length = header.lines().find_map(|line| line.strip_prefix("content-length: ")).unwrap().parse().unwrap();
                let mut request = vec![0; length];
                reader.read_exact(&mut request).unwrap();
                write!(socket, "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
                (header, serde_json::from_slice::<Value>(&request).unwrap())
            });
            let mut cfg = ProviderConfig::new(kind, format!("http://{address}/v1"), "fixture".into());
            if kind == ProviderKind::Custom {
                let destination = cfg.destination().unwrap();
                cfg = cfg.with_credential(destination, "synthetic-token".into());
            }
            let budget = RequestBudget::new(Instant::now() + QUESTION_TIMEOUT);
            let remote = Remote { http: &http, rt: rt.handle(), cfg: &cfg, model: "fixture".into(), stop: None, budget: &budget };
            let mut reported = None;
            let result = remote.complete_reported("fixture instructions", &[], &[Turn::User("fixture question".into())], &mut |usage| reported = Some(usage));
            let (request, body) = server.join().unwrap();
            assert!(request.starts_with("POST /v1/chat/completions "));
            assert_eq!(request.contains("authorization: Bearer synthetic-token"), kind == ProviderKind::Custom);
            assert_eq!(body["messages"][1]["content"], "fixture question");
            if kind == ProviderKind::Local {
                assert_eq!(result.unwrap().text, "Fixture answer");
                assert_eq!(reported, Some(crate::Usage::default()));
            } else if status.starts_with("401") {
                let error = result.unwrap_err();
                assert!(error.is_auth());
                assert!(!error.to_string().contains("synthetic credential"));
                assert!(reported.is_none());
            } else {
                assert!(matches!(result, Err(AiError::Parse(_))));
                let reported = reported.unwrap();
                assert_eq!(reported.input_tokens, Some(13));
                assert_eq!(reported.output_tokens, Some(0));
                assert_eq!(reported.cached_tokens, None);
            }
        }
    }

    #[test]
    fn stop_ends_a_request_that_hangs() {
        let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(1).enable_all().build().unwrap();
        // A server that takes the connection and never answers.
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            let _held = listener.accept();
            std::thread::sleep(Duration::from_secs(30));
        });
        let stop = std::sync::Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(300));
            flag.store(true, Ordering::Relaxed);
        });
        let started = Instant::now();
        let http = reqwest::Client::new();
        assert_eq!(send_json(&http, rt.handle(), &url, &[], None, Some(&stop), &RequestBudget::new(Instant::now() + QUESTION_TIMEOUT), true), Err(AiError::Stopped));
        assert!(started.elapsed() < Duration::from_secs(5), "stopped after {:?}", started.elapsed());
        assert_eq!(send_json(&http, rt.handle(), &url, &[], None, Some(&stop), &RequestBudget::new(Instant::now() + QUESTION_TIMEOUT), true), Err(AiError::Stopped), "a set flag sends nothing");
    }
}
