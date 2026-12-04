//! Frontier credentials and authenticated snapshots live in this service. Local journal state,
//! mission progression and the live event stream are readers' authority for gameplay.

mod data;
mod http;
mod store;
#[cfg(test)]
mod tests;
#[cfg(windows)]
mod windows;

use crate::jobs::Job;
use base64::Engine as _;
use data::{Evidence, Observation, Payload};
use http::{Api, Pending, Session};
use nexus_journal::Timestamp;
use nexus_model::Model;
use parking_lot::RwLock;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};
use store::{Store, Stored};
use zeroize::Zeroizing;

const TOKEN_MARGIN: Duration = Duration::from_secs(30);

pub(crate) fn callback_launch(args: &[OsString]) -> bool {
    #[cfg(windows)]
    {
        windows::launch(args)
    }
    #[cfg(not(windows))]
    {
        args.iter().any(|arg| arg == "--frontier-callback")
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Error {
    AuthorizationDenied,
    AuthorizationExpired,
    AuthorizationRejected,
    Backoff(u64),
    Browser,
    CallbackDelivery,
    CallbackExpired,
    CallbackRegistration,
    Cancelled,
    Credential,
    Identity,
    Incomplete,
    Malformed,
    Network,
    NoData,
    Permissions,
    Provider,
    Random,
    RefreshRequired,
    TooLarge,
    Unavailable,
}

impl Error {
    fn label(self) -> &'static str {
        match self {
            Self::AuthorizationDenied => "Authorization was declined",
            Self::AuthorizationExpired => "Authorization expired or was revoked",
            Self::AuthorizationRejected => "Frontier rejected authorization. Try Connect again",
            Self::Backoff(_) => "Frontier requested a cooldown",
            Self::Browser => "Could not open the Frontier sign-in page",
            Self::CallbackDelivery => {
                "Could not receive a Frontier callback. Close other pending Praetorium sign-ins"
            }
            Self::CallbackExpired => "The sign-in window expired",
            Self::CallbackRegistration => "Windows could not register the Praetorium sign-in link",
            Self::Cancelled => "Cancelled",
            Self::Credential => "Could not read or update the protected credential",
            Self::Identity => "The Frontier account does not match the selected journal commander",
            Self::Incomplete => "Frontier returned partial data",
            Self::Malformed => "Unexpected response from Frontier",
            Self::Network => "Could not reach Frontier or the request timed out",
            Self::NoData => "No data for this account or location",
            Self::Permissions => "Insufficient Frontier permissions",
            Self::Provider => "Frontier returned a service error",
            Self::Random => "Could not start a secure sign-in",
            Self::RefreshRequired => "Frontier authorization needs refreshing",
            Self::TooLarge => "Frontier response exceeded the size limit",
            Self::Unavailable => "Endpoint unavailable",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Galaxy {
    Live,
    Legacy,
}

#[derive(Clone, PartialEq, Eq)]
struct Scope {
    fid: String,
    commander: String,
    galaxy: Galaxy,
    binding: String,
    source_generation: u64,
    commander_generation: u64,
}

impl Scope {
    fn capture(model: &Model, source: &Path) -> Option<Self> {
        let gs = model.active()?;
        let fid = model.verified_fid()?;
        let number = fid.strip_prefix('F')?;
        if gs.cmdr.name.trim().is_empty()
            || number.is_empty()
            || !number.bytes().all(|b| b.is_ascii_digit())
        {
            return None;
        }
        let (galaxy, host) = if gs.cmdr.is_legacy() {
            (Galaxy::Legacy, b"legacy".as_slice())
        } else if gs.cmdr.game_version.starts_with("4.") {
            (Galaxy::Live, b"live".as_slice())
        } else {
            return None;
        };
        let mut digest = Sha256::new();
        digest.update(host);
        digest.update([0]);
        digest.update(fid.as_bytes());
        digest.update([0]);
        digest.update(source.as_os_str().as_encoded_bytes());
        Some(Self {
            fid: fid.to_owned(),
            commander: gs.cmdr.name.clone(),
            galaxy,
            binding: base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(digest.finalize()),
            source_generation: model.source_generation(),
            commander_generation: model.active_generation(),
        })
    }

    fn matches(&self, model: &Model) -> bool {
        model.verified_fid() == Some(&self.fid)
            && model.source_generation() == self.source_generation
            && model.active_generation() == self.commander_generation
            && model.active().is_some_and(|game| {
                game.cmdr.name == self.commander
                    && match self.galaxy {
                        Galaxy::Live => game.cmdr.game_version.starts_with("4."),
                        Galaxy::Legacy => game.cmdr.is_legacy(),
                    }
            })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Endpoint {
    Directory,
    Profile,
    Market,
    Shipyard,
    Carrier,
}

impl Endpoint {
    const ALL: [Self; 5] = [
        Self::Directory,
        Self::Profile,
        Self::Market,
        Self::Shipyard,
        Self::Carrier,
    ];

    fn path(self) -> &'static str {
        match self {
            Self::Directory => "/",
            Self::Profile => "/profile",
            Self::Market => "/market",
            Self::Shipyard => "/shipyard",
            Self::Carrier => "/fleetcarrier",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Directory => "Endpoint directory",
            Self::Profile => "Commander profile and fleet",
            Self::Market => "Last docked market",
            Self::Shipyard => "Last docked shipyard and outfitting",
            Self::Carrier => "Fleet carrier",
        }
    }

    fn cooldown(self) -> Duration {
        Duration::from_secs(match self {
            Self::Carrier | Self::Directory => 900,
            _ => 60,
        })
    }

    fn freshness(self) -> Duration {
        Duration::from_secs(match self {
            Self::Directory => 3600,
            _ => 900,
        })
    }
}

#[derive(Default)]
struct Reading {
    observation: Option<Observation>,
    issue: Option<Error>,
    last_success: Option<Timestamp>,
}

impl Reading {
    fn set(&mut self, result: Result<Observation, Error>) {
        self.issue = result.as_ref().err().copied();
        match result {
            Ok(next) => {
                self.last_success = Some(next.received);
                if let Some(old) = &self.observation
                    && (old.received > next.received
                        || old
                            .source_time
                            .zip(next.source_time)
                            .is_some_and(|(old, next)| old > next))
                {
                    self.issue = Some(Error::Incomplete);
                } else {
                    self.observation = Some(next);
                }
            }
            Err(Error::NoData | Error::Permissions | Error::Unavailable | Error::Identity) => {
                self.observation = None
            }
            Err(_) => {}
        }
    }
}

#[derive(Default)]
pub(crate) struct Cache {
    scope: Option<Scope>,
    active_until: Option<Instant>,
    snapshots: HashMap<Endpoint, Reading>,
}

impl Cache {
    /// An allowlisted projection for the existing local read-only commander tool. A provider
    /// timestamp is required for numeric evidence. Raw responses and identifiers stay in the service.
    pub(crate) fn local_commander(&self, model: &Model) -> Option<serde_json::Value> {
        let scope = self.scope.as_ref().filter(|scope| scope.matches(model))?;
        self.active_until.filter(|until| *until > Instant::now())?;
        let local = model.active()?;
        let snapshot = |endpoint| {
            let reading = self
                .snapshots
                .get(&endpoint)
                .filter(|reading| reading.issue.is_none())?;
            let observation = reading.observation.as_ref()?;
            let source_time = observation.source_time?;
            let status = observation.assess(endpoint, local, Timestamp::now());
            matches!(status, Evidence::Confirmed | Evidence::Supplemental)
                .then_some((observation, source_time))
        };
        let (profile, at) = snapshot(Endpoint::Profile)?;
        let Payload::Profile(data) = &profile.payload else {
            return None;
        };
        Some(serde_json::json!({
            "source": "Frontier Companion API",
            "galaxy": if scope.galaxy == Galaxy::Live { "Live" } else { "Legacy" },
            "source_timestamp": at.to_iso(),
            "retrieved_at": profile.received.to_iso(),
            "status": "supplemental",
            "owned_ship_count": data.fleet_size(),
            "active_ship_module_count": data.ship.as_ref().and_then(|ship| ship.module_count()),
        }))
    }
}

#[derive(Default)]
struct Limits {
    auth: Option<Instant>,
    provider: Option<Instant>,
    next_request: Option<Instant>,
    endpoints: HashMap<(Galaxy, Endpoint), Instant>,
}

impl Limits {
    fn allows_auth(&self, now: Instant) -> bool {
        [self.auth, self.provider]
            .into_iter()
            .flatten()
            .all(|until| until <= now)
    }

    fn remaining(&self, galaxy: Galaxy, endpoint: Endpoint, now: Instant) -> Duration {
        [
            self.provider,
            self.next_request,
            self.endpoints.get(&(galaxy, endpoint)).copied(),
        ]
        .into_iter()
        .flatten()
        .map(|until| until.saturating_duration_since(now))
        .max()
        .unwrap_or_default()
    }

    fn begin(&mut self, galaxy: Galaxy, endpoint: Endpoint, now: Instant) {
        self.next_request = Some(now + Duration::from_secs(1));
        self.endpoints
            .insert((galaxy, endpoint), now + endpoint.cooldown());
    }

    fn backoff(&mut self, issue: Option<Error>, now: Instant) {
        if let Some(Error::Backoff(seconds)) = issue {
            let until = now + Duration::from_secs(seconds.min(604_800));
            self.provider = Some(self.provider.map_or(until, |old| old.max(until)));
        }
    }
}

enum ResultOf {
    Session(Result<Session, Error>, Option<Endpoint>),
    Snapshot(Endpoint, Result<Observation, Error>),
}

pub(crate) struct Frontier {
    enabled: bool,
    profile: PathBuf,
    api: Option<Api>,
    scope: Option<Scope>,
    session: Option<Session>,
    stored: Stored,
    disconnected: bool,
    auth_issue: Option<Error>,
    job: Option<Job<ResultOf>>,
    busy: &'static str,
    limits: Limits,
    cache: Arc<RwLock<Cache>>,
}

impl Frontier {
    pub(crate) fn new(profile: PathBuf, enabled: bool) -> Self {
        let enabled = enabled && cfg!(windows);
        let api = enabled.then(Api::new).transpose();
        let auth_issue = api.as_ref().err().copied();
        Self {
            enabled,
            profile,
            api: api.ok().flatten(),
            scope: None,
            session: None,
            stored: Stored::Missing,
            disconnected: false,
            auth_issue,
            job: None,
            busy: "",
            limits: Limits::default(),
            cache: Arc::default(),
        }
    }

    pub(crate) fn cache(&self) -> Arc<RwLock<Cache>> {
        self.cache.clone()
    }

    pub(crate) fn tick(
        &mut self,
        model: &Model,
        source: Option<&Path>,
        ctx: &egui::Context,
        rt: &tokio::runtime::Handle,
    ) {
        if !self.enabled {
            return;
        }
        let scope = source.and_then(|dir| Scope::capture(model, dir));
        if scope != self.scope {
            self.change_scope(scope);
        }
        let Some(result) = self.job.as_mut().and_then(Job::poll_outcome) else {
            return;
        };
        self.job = None;
        let Some(scope) = self.scope.as_ref() else {
            return;
        };
        match result {
            Ok(ResultOf::Session(outcome, follow)) => {
                self.auth_issue = outcome.as_ref().err().copied();
                self.limits.backoff(self.auth_issue, Instant::now());
                if let Ok(session) = outcome {
                    match Store::new(&self.profile, scope).save(scope, &session.refresh) {
                        Ok(()) => {
                            self.disconnected = false;
                            self.stored = Stored::Refresh(session.refresh.clone());
                            self.cache.write().active_until = Some(session.expires);
                            self.session = Some(session);
                            if let Some(endpoint) = follow {
                                self.fetch(endpoint, ctx, rt);
                            }
                        }
                        Err(error) => {
                            // Keep this verified session in memory so a rotated credential can be saved on retry.
                            self.disconnected = false;
                            self.auth_issue = Some(error);
                            self.session = Some(session);
                        }
                    }
                } else if matches!(
                    self.auth_issue,
                    Some(Error::AuthorizationExpired | Error::Identity | Error::Permissions)
                ) {
                    self.invalidate_access();
                }
            }
            Ok(ResultOf::Snapshot(endpoint, outcome)) => {
                let issue = outcome.as_ref().err().copied();
                self.limits.backoff(issue, Instant::now());
                if matches!(issue, Some(Error::RefreshRequired | Error::Identity)) {
                    self.auth_issue = issue;
                    self.invalidate_access();
                }
                self.cache
                    .write()
                    .snapshots
                    .entry(endpoint)
                    .or_default()
                    .set(outcome);
            }
            Err(_) => self.auth_issue = Some(Error::Network),
        }
    }

    pub(crate) fn retire_source(&mut self) {
        self.change_scope(None);
    }

    fn change_scope(&mut self, scope: Option<Scope>) {
        self.job = None;
        self.session = None;
        self.stored = Stored::Missing;
        self.disconnected = false;
        self.auth_issue = None;
        *self.cache.write() = Cache {
            scope: scope.clone(),
            ..Cache::default()
        };
        self.scope = scope;
        if let Some(scope) = &self.scope {
            match Store::new(&self.profile, scope).load(scope) {
                Ok(stored) => {
                    self.disconnected = matches!(stored, Stored::Disconnected);
                    self.stored = stored;
                }
                Err(error) => self.auth_issue = Some(error),
            }
        }
    }

    fn invalidate_access(&mut self) {
        self.session = None;
        self.cache.write().active_until = None;
    }

    fn connect(&mut self, ctx: &egui::Context, rt: &tokio::runtime::Handle) {
        let (Some(api), Some(scope)) = (self.api.clone(), self.scope.clone()) else {
            return;
        };
        let now = Instant::now();
        if self.job.is_some() || !self.limits.allows_auth(now) {
            return;
        }
        self.invalidate_access();
        self.cache.write().snapshots.clear();
        self.auth_issue = None;
        self.limits.auth = Some(now + Duration::from_secs(5));
        self.busy = "Authorization required in your browser";
        self.job = Some(Job::spawn_async(ctx, rt, async move {
            let result = async {
                let pending = Pending::new()?;
                let url = api.authorization_url(&pending)?;
                let code = browser_authorize(&pending, &url).await?;
                api.exchange(pending, code, &scope).await
            }
            .await;
            ResultOf::Session(result, Some(Endpoint::Profile))
        }));
    }

    fn refresh(
        &mut self,
        follow: Option<Endpoint>,
        ctx: &egui::Context,
        rt: &tokio::runtime::Handle,
    ) {
        let (Some(api), Some(scope)) = (self.api.clone(), self.scope.clone()) else {
            return;
        };
        let now = Instant::now();
        if self.job.is_some() || !self.limits.allows_auth(now) {
            return;
        }
        if self.auth_issue == Some(Error::Credential)
            && let Some(session) = &self.session
        {
            match Store::new(&self.profile, &scope).save(&scope, &session.refresh) {
                Ok(()) => {
                    self.stored = Stored::Refresh(session.refresh.clone());
                    self.cache.write().active_until = Some(session.expires);
                    self.auth_issue = None;
                }
                Err(error) => self.auth_issue = Some(error),
            }
            return;
        }
        if matches!(
            self.auth_issue,
            Some(Error::AuthorizationExpired | Error::Identity | Error::Permissions)
        ) {
            return;
        }
        let Stored::Refresh(refresh) = &self.stored else {
            return;
        };
        let refresh = refresh.clone();
        self.invalidate_access();
        self.auth_issue = None;
        self.limits.auth = Some(now + Duration::from_secs(5));
        self.busy = "Refreshing Frontier authorization";
        self.job = Some(Job::spawn_async(ctx, rt, async move {
            ResultOf::Session(api.refresh(&refresh, &scope).await, follow)
        }));
    }

    fn fetch(&mut self, endpoint: Endpoint, ctx: &egui::Context, rt: &tokio::runtime::Handle) {
        let (Some(api), Some(scope)) = (self.api.clone(), self.scope.clone()) else {
            return;
        };
        let now = Instant::now();
        if self.job.is_some() || !self.limits.remaining(scope.galaxy, endpoint, now).is_zero() {
            return;
        }
        let Some(session) = self
            .session
            .as_ref()
            .filter(|session| {
                session.expires.saturating_duration_since(now) > TOKEN_MARGIN
                    && self.auth_issue != Some(Error::Credential)
            })
            .cloned()
        else {
            self.refresh(Some(endpoint), ctx, rt);
            return;
        };
        self.auth_issue = None;
        self.limits.begin(scope.galaxy, endpoint, now);
        self.busy = "Retrieving Frontier data";
        self.job = Some(Job::spawn_async(ctx, rt, async move {
            ResultOf::Snapshot(endpoint, api.snapshot(&session, &scope, endpoint).await)
        }));
    }

    fn disconnect(&mut self) {
        let Some(scope) = &self.scope else { return };
        self.job = None;
        self.session = None;
        self.stored = Stored::Disconnected;
        self.disconnected = true;
        self.cache.write().active_until = None;
        self.cache.write().snapshots.clear();
        self.auth_issue = Store::new(&self.profile, scope).disconnect().err();
    }

    fn status(&self) -> &'static str {
        if !self.enabled {
            return if cfg!(windows) {
                "Unavailable in this run"
            } else {
                "Frontier sign-in is available on Windows"
            };
        }
        if self.api.is_none() {
            return "Could not initialize the Frontier client";
        }
        if self.scope.is_none() {
            return "Waiting for a verified Live or Legacy journal commander";
        }
        if self.job.is_some() {
            return self.busy;
        }
        if let Some(issue) = self.auth_issue {
            return issue.label();
        }
        if self
            .session
            .as_ref()
            .is_some_and(|s| s.expires.saturating_duration_since(Instant::now()) > TOKEN_MARGIN)
        {
            return "Connected";
        }
        if matches!(self.stored, Stored::Refresh(_)) {
            return "Refresh required";
        }
        if self.disconnected {
            "Disconnected"
        } else {
            "Not connected"
        }
    }
}

#[cfg(windows)]
async fn browser_authorize(
    pending: &Pending,
    url: &reqwest::Url,
) -> Result<Zeroizing<String>, Error> {
    windows::authorize(pending, url).await
}

#[cfg(not(windows))]
async fn browser_authorize(_: &Pending, _: &reqwest::Url) -> Result<Zeroizing<String>, Error> {
    Err(Error::Unavailable)
}

mod ui;
