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
use http::{Api, Pending, Session, Unverified};
use nexus_journal::Timestamp;
use nexus_model::Model;
use parking_lot::RwLock;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};
use store::{Operation, Reply, Stored, Worker};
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

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Deserialize, serde::Serialize)]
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
    RenewalUnauthorized,
    GatewayTimeout,
    TooLarge,
    Unavailable,
    Unsupported,
    VerificationPending,
}

impl Error {
    fn label(self) -> &'static str {
        match self {
            Self::AuthorizationDenied => "Authorization was declined",
            Self::AuthorizationExpired => "Frontier rejected the grant. Reconnect to renew authorization",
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
            Self::RenewalUnauthorized => "Frontier renewal HTTP 401 · grant status unknown. Credentials retained for delayed retry",
            Self::GatewayTimeout => "Frontier gateway timeout (HTTP 504). Retry after cooldown",
            Self::Provider => "Frontier returned a service error",
            Self::Random => "Could not start a secure sign-in",
            Self::RefreshRequired => "Frontier authorization needs refreshing",
            Self::TooLarge => "Frontier response exceeded the size limit",
            Self::Unavailable => "Endpoint unavailable",
            Self::Unsupported => "Endpoint not supported",
            Self::VerificationPending => {
                "Account verification pending. Retry Frontier verification"
            }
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Deserialize, serde::Serialize)]
enum Endpoint {
    Directory,
    Profile,
    Market,
    Shipyard,
    Carrier,
}

impl Endpoint {
    const ALL: [Self; 5] = [
        Self::Profile,
        Self::Market,
        Self::Shipyard,
        Self::Carrier,
        Self::Directory,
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

#[derive(Clone, Default, serde::Deserialize, serde::Serialize)]
struct Reading {
    observation: Option<Observation>,
    issue: Option<Error>,
    last_success: Option<Timestamp>,
}

impl Reading {
    fn set(&mut self, result: Result<Observation, Error>) {
        if matches!(result, Err(Error::NoData)) {
            self.last_success = Some(Timestamp::now());
        }
        self.issue = result.as_ref().err().copied();
        match result {
            Ok(next) => {
                // Retrieval alone cannot refresh an older or undated observation.
                if self.observation.as_ref().is_some_and(|old|
                    old.received > next.received || old.source_time > next.source_time)
                    || next.source_time.is_some_and(|at| at > next.received)
                {
                    self.issue = Some(Error::Incomplete);
                } else {
                    self.last_success = Some(next.received);
                    self.observation = Some(next);
                }
            }
            Err(Error::NoData | Error::Identity) => {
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
    // lastSystem.id is not reliably a system address. Never promote it to one.
    pub(crate) fn system_check(&self, model: &Model) -> Option<String> {
        self.scope.as_ref().filter(|scope| scope.matches(model))?;
        self.active_until.filter(|until| *until > Instant::now())?;
        let local = &model.active()?.location;
        let reading = self.snapshots.get(&Endpoint::Profile)?;
        match reading.issue {
            Some(Error::Network | Error::Backoff(_) | Error::GatewayTimeout | Error::Provider | Error::Incomplete) => {
                let obs = reading.observation.as_ref()?;
                return Some(format!("Frontier profile unavailable (last retrieval {}, unverified)", obs.received.to_iso()));
            }
            Some(_) => return None,
            None => {}
        }
        let obs = reading.observation.as_ref()?;
        let Payload::Profile(profile) = &obs.payload else { return None };
        let name = profile.system_name()?;
        let now = Timestamp::now();
        let ttl = Endpoint::Profile.freshness().as_secs() as i64;
        let Some(at) = obs.source_time else {
            return Some(format!("Frontier profile observation time unknown (retrieved {})",obs.received.to_iso()));
        };
        let status = if at > now || obs.received > now || local.system.is_empty() { "unknown" }
            else if at < local.last_arrival || now.secs_since(at) >= ttl || now.secs_since(obs.received) >= ttl { "stale" }
            else if name.eq_ignore_ascii_case(&local.system) { "name agrees" } else { "name conflict" };
        Some(format!("Frontier profile · {status} · observed {} · retrieved {}", at.to_iso(), obs.received.to_iso()))
    }

    /// Compact observational evidence for one matched, docked market and commodity.
    pub(crate) fn research_quote(&self, model: &Model, market_id: u64, symbol: &str) -> Option<serde_json::Value> {
        self.scope.as_ref().filter(|scope| scope.matches(model))?;
        self.active_until.filter(|until| *until > Instant::now())?;
        let local = model.active()?;
        let reading = self.snapshots.get(&Endpoint::Market).filter(|reading| reading.issue.is_none())?;
        let observation = reading.observation.as_ref()?;
        let at = observation.source_time.filter(|at| *at >= local.location.last_arrival && *at <= Timestamp::now())?;
        if observation.assess(Endpoint::Market, local, Timestamp::now()) != Evidence::Confirmed {
            return None;
        }
        let Payload::Market(market) = &observation.payload else { return None };
        if market.id != market_id {
            return None;
        }
        let mut quotes = market.commodities.as_ref()?.iter().filter(|quote| {
            quote.name.as_deref().is_some_and(|name| name.eq_ignore_ascii_case(symbol))
        });
        let quote = quotes.next()?;
        if quotes.next().is_some() {
            return None;
        }
        Some(serde_json::json!({
            "source": "Frontier Companion API",
            "observed_at": at.to_iso(),
            "market_id": market_id,
            "buy_price": quote.buy_price, "sell_price": quote.sell_price,
            "stock": quote.stock, "demand": quote.demand,
        }))
    }

    pub(crate) fn research_readiness(&self, model: &Model) -> Option<serde_json::Value> {
        let scope = self.scope.as_ref().filter(|scope| scope.matches(model))?;
        self.active_until.filter(|until| *until > Instant::now())?;
        let local = model.active()?;
        let now = Timestamp::now();
        let snapshot = |endpoint| {
            let reading = self.snapshots.get(&endpoint).filter(|reading| reading.issue.is_none())?;
            let observed = reading.observation.as_ref()?;
            let at = observed.source_time.filter(|at| *at <= now)?;
            matches!(observed.assess(endpoint, local, now), Evidence::Confirmed | Evidence::Supplemental)
                .then_some((observed, at))
        };
        let (obs, at) = snapshot(Endpoint::Profile)?;
        let Payload::Profile(profile) = &obs.payload else { return None };
        let fitted = profile.ship.as_ref().filter(|ship| {
            ship.id.is_some() && ship.id == local.fleet.current_ship_id && at >= local.fleet.measurements.since
        }).and_then(|ship| ship.fitted_research_equipment());
        let stock = snapshot(Endpoint::Shipyard).and_then(|(obs, at)| {
            let Payload::Shipyard(yard) = &obs.payload else { return None };
            (local.location.docked && at >= local.location.last_arrival
                && local.location.station.as_ref().is_some_and(|station| station.market_id == yard.id))
                .then(|| serde_json::json!({
                    "observed_at": at.to_iso(),
                    "ship_listings": yard.ship_count(),
                    "outfitting_listings": yard.module_count(),
                }))
        });
        let fsd_grade = local.fleet.current().filter(|ship| {
            !ship.loadout_ts.is_zero() && ship.loadout_ts >= local.fleet.measurements.since
        }).and_then(|ship| ship.modules.iter().find(|module| {
            module.item.to_ascii_lowercase().starts_with("int_hyperdrive_")
        })).and_then(|module| module.engineering.as_ref()).map(|engineering| engineering.level);
        Some(serde_json::json!({
            "frontier_observed_at": at.to_iso(),
            "galaxy": if scope.galaxy == Galaxy::Live { "Live" } else { "Legacy" },
            "owned_ships": profile.fleet_size(),
            "fitted_listings": fitted,
            "docked_stock_listings": stock,
            "journal_fsd_engineering_grade": fsd_grade,
        }))
    }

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
        // A market or carrier observation has its own lifetime. An unavailable
        // profile must not erase a separately verified dock or carrier reading.
        let profile = snapshot(Endpoint::Profile).and_then(|(obs, at)| match &obs.payload {
            Payload::Profile(data) => Some((data, at, obs.received)),
            _ => None,
        });
        // Station summaries require the currently docked journal station to match.
        let dock = local
            .location
            .station
            .as_ref()
            .filter(|_| local.location.docked);
        let market = snapshot(Endpoint::Market).and_then(|(obs, at)| match &obs.payload {
            Payload::Market(market) if dock.is_some_and(|station| station.market_id == market.id) =>
                Some(serde_json::json!({"source_timestamp": at.to_iso(), "commodity_count": market.commodities.as_ref().map(Vec::len)})),
            _ => None,
        });
        let outfitting = snapshot(Endpoint::Shipyard).and_then(|(obs, at)| match &obs.payload {
            Payload::Shipyard(yard) if dock.is_some_and(|station| station.market_id == yard.id) =>
                Some(serde_json::json!({"source_timestamp": at.to_iso(), "ship_count": yard.ship_count(), "module_count": yard.module_count()})),
            _ => None,
        });
        let carrier = snapshot(Endpoint::Carrier).and_then(|(obs, at)| match &obs.payload {
            Payload::Carrier(carrier)
                if obs.assess(Endpoint::Carrier, local, Timestamp::now())
                    == Evidence::Confirmed =>
            {
                Some(
                    serde_json::json!({"source_timestamp": at.to_iso(), "tritium_t": carrier.fuel}),
                )
            }
            _ => None,
        });
        if profile.is_none() && market.is_none() && outfitting.is_none() && carrier.is_none() {
            return None;
        }
        Some(serde_json::json!({
            "source": "Frontier Companion API",
            "galaxy": if scope.galaxy == Galaxy::Live { "Live" } else { "Legacy" },
            "source_timestamp": profile.map(|(_,at,_)| at.to_iso()),
            "retrieved_at": profile.map(|(_,_,at)| at.to_iso()),
            "status": "supplemental",
            "owned_ship_count": profile.and_then(|(data,_,_)| data.fleet_size()),
            "docked_market": market,
            "docked_shipyard": outfitting,
            "fleet_carrier": carrier,
            "active_ship_module_count": profile.and_then(|(data,_,_)| data.ship.as_ref()).filter(|ship| ship.id.is_some() && ship.id == local.fleet.current_ship_id).and_then(|ship| ship.module_count()),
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
    Token(Result<Unverified, Error>, Option<Endpoint>),
    Verified(Result<Session, Error>),
    Snapshot(Endpoint, Result<Observation, Error>),
}

pub(crate) struct Frontier {
    enabled: bool,
    profile: PathBuf,
    api: Option<Api>,
    scope: Option<Scope>,
    session: Option<Session>,
    stored: Stored,
    pending: Option<Unverified>,
    needs_save: bool,
    follow: Option<Endpoint>,
    credentials: Option<Worker>,
    disk_generation: u64,
    disk_busy: bool,
    disconnected: bool,
    auth_issue: Option<Error>,
    job: Option<Job<ResultOf>>,
    refreshing: bool,
    busy: &'static str,
    limits: Limits,
    due: HashMap<Endpoint, Instant>,
    dock: Option<u64>,
    active_ship: Option<u64>,
    auth_failures: u32,
    automatic: bool,
    snapshot_issue: Option<Error>,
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
            pending: Default::default(),
            needs_save: Default::default(),
            follow: Default::default(),
            credentials: Default::default(),
            disk_generation: Default::default(),
            disk_busy: Default::default(),
            disconnected: false,
            auth_issue,
            job: None,
            refreshing: false,
            busy: "",
            limits: Limits::default(),
            due: HashMap::default(),
            dock: None,
            active_ship: None,
            auth_failures: 0,
            automatic: true,
            snapshot_issue: None,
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
            if self.scope.is_some() {
                self.disk(Operation::Load, "Loading Frontier credentials", ctx);
            }
        }
        // A temporary file lock during replacement must not leave startup
        // permanently stuck in the missing-credential state.
        if !self.busy() && self.scope.is_some() && self.auth_issue == Some(Error::Credential)
            && matches!(self.stored, Stored::Missing) && !self.needs_save
            && let Some(until) = self.limits.auth
        {
            let delay = until.saturating_duration_since(Instant::now());
            if delay.is_zero() {
                self.auth_issue = None;
                self.disk(Operation::Load, "Retrying protected sign-in", ctx);
            } else {
                ctx.request_repaint_after(delay);
            }
        }
        while let Some((generation, reply)) = self
            .credentials
            .as_ref()
            .and_then(|worker| worker.replies.try_recv().ok())
        {
            self.apply_disk(generation, reply, ctx, rt);
        }
        let Some(result) = self.job.as_mut().and_then(Job::poll_outcome) else {
            if self.automatic {
                self.synchronize(model, ctx, rt);
            }
            return;
        };
        self.job = None;
        self.refreshing = false;
        match result {
            Ok(ResultOf::Token(Ok(token), follow)) => {
                // The provider may already have invalidated the old refresh token.
                self.stored = Stored::Refresh(token.refresh.clone());
                self.disconnected = false;
                self.pending = Some(token);
                self.needs_save = true;
                self.follow = follow;
                self.save_pending(ctx);
            }
            Ok(ResultOf::Token(Err(issue), _)) => {
                self.limits.backoff(Some(issue), Instant::now());
                if Self::terminal(issue) {
                    // Token refusal stops renewal. Only explicit disconnect or
                    // failed account verification clears the scoped store.
                    self.invalidate_access();
                    self.pending = None;
                    self.follow = None;
                    self.auth_issue = Some(issue);
                } else {
                    self.defer_auth(issue);
                }
            }
            Ok(ResultOf::Verified(Ok(session))) => {
                self.pending = None;
                if session.expires.saturating_duration_since(Instant::now()) <= TOKEN_MARGIN {
                    // Rotation is already durable. Do not fetch or spin on a short lease.
                    self.invalidate_access();
                    self.defer_auth(Error::RefreshRequired);
                    return;
                }
                self.auth_failures = 0;
                self.auth_issue = None;
                self.cache.write().active_until = Some(session.expires);
                self.session = Some(session);
                if let Some(endpoint) = self.follow.take() {
                    self.fetch(endpoint, ctx, rt);
                }
            }
            Ok(ResultOf::Verified(Err(issue))) => {
                if Self::terminal(issue) {
                    self.clear(Some(issue), ctx);
                } else {
                    if issue == Error::RefreshRequired { self.pending = None; }
                    self.limits.backoff(Some(issue), Instant::now());
                    self.defer_auth(Error::VerificationPending);
                }
            }
            Ok(ResultOf::Snapshot(endpoint, outcome)) => {
                let issue = outcome.as_ref().err().copied();
                self.limits.backoff(issue, Instant::now());
                if matches!(issue, Some(Error::RefreshRequired | Error::Identity)) {
                    self.auth_issue = issue;
                    self.invalidate_access();
                }
                let now = Instant::now();
                let delay = match issue {
                    None | Some(Error::NoData) => endpoint.freshness(),
                    Some(Error::Unsupported | Error::Unavailable | Error::Permissions) => Duration::from_secs(3600),
                    _ => endpoint.cooldown(),
                };
                self.due.insert(endpoint, now + delay);
                let saved = {
                    let mut cache = self.cache.write();
                    cache.snapshots.entry(endpoint).or_default().set(outcome);
                    if matches!(
                        issue,
                        None | Some(Error::NoData | Error::Unavailable | Error::Unsupported | Error::Permissions)
                    ) {
                        let mut saved = cache.snapshots.clone();
                        // Alpha.37 understands Unavailable on disk.
                        for record in saved.values_mut() {
                            if record.issue == Some(Error::Unsupported) {
                                record.issue = Some(Error::Unavailable);
                            }
                        }
                        Some(saved)
                    } else {
                        None
                    }
                };
                if let Some(saved) = saved {
                    self.disk(
                        Operation::WriteSnapshots(saved),
                        "Saving Frontier snapshots",
                        ctx,
                    );
                }
            }
            Err(_) => self.defer_auth(Error::Network),
        }
        ctx.request_repaint();
    }

    fn defer_auth(&mut self, issue: Error) {
        self.auth_issue = Some(issue);
        let delay = (5 * 2u64.pow(self.auth_failures.min(6))).min(300);
        let delay = match issue {
            Error::RenewalUnauthorized | Error::Provider | Error::Malformed | Error::RefreshRequired => delay.max(60),
            _ => delay,
        };
        self.auth_failures = self.auth_failures.saturating_add(1);
        self.limits.auth = Some(Instant::now() + Duration::from_secs(delay));
    }

    /// Join automatic reads only. Never override endpoint backoff or connect a provider.
    pub(crate) fn income_market(&mut self, model: &Model, ctx: &egui::Context, rt: &tokio::runtime::Handle) -> Option<&'static str> {
        let endpoint = Endpoint::Market;
        let now = Instant::now();
        if !self.enabled || !self.automatic || crate::launch::local_only()
            || !self.scope.as_ref().is_some_and(|scope| scope.matches(model))
            || !matches!(self.stored, Stored::Refresh(_)) || self.api.is_none()
            || self.auth_issue.is_some_and(Self::terminal)
        {
            return Some("Automatic Frontier market refresh unavailable. Checking local quotes.");
        }
        let Some(game) = model.active().filter(|g| g.location.docked && g.location.station.as_ref().is_some_and(|s| s.market_id != 0)) else {
            return Some("No verified dock for a Frontier market refresh. Checking local quotes.");
        };
        let cache = self.cache.read();
        let reading = cache.snapshots.get(&endpoint);
        if cache.active_until.is_some_and(|at| at > now) && reading.is_some_and(|r| r.issue.is_none()
            && r.observation.as_ref().is_some_and(|o| o.source_time.is_some_and(|at| at >= game.location.last_arrival && at <= Timestamp::now())
                && o.assess(endpoint, game, Timestamp::now()) == Evidence::Confirmed)) {
            return Some("Frontier dock snapshot confirmed. Remote market quotes remain observational.");
        }
        if self.due.get(&endpoint).is_some_and(|at| *at > now) && self.dock == game.location.station.as_ref().map(|s|s.market_id) {
            return Some(if reading.is_some_and(|r| r.issue.is_some()) {
                "Frontier market refresh unsuccessful. Retry deferred by provider schedule."
            } else {
                "Dock snapshot unconfirmed. Next refresh not yet due. Checking local quotes."
            });
        }
        drop(cache);
        self.synchronize(model, ctx, rt);
        None
    }

    fn synchronize(&mut self, model: &Model, ctx: &egui::Context, rt: &tokio::runtime::Handle) {
        if self.busy()
            || !matches!(self.stored, Stored::Refresh(_))
            || self.auth_issue.is_some_and(Self::terminal)
            || self.api.is_none()
        {
            return;
        }
        let (Some(scope), Some(local)) = (&self.scope, model.active()) else {
            return;
        };
        let now = Instant::now();
        let auth_delay = self
            .limits
            .auth
            .max(self.limits.provider)
            .map_or(Duration::ZERO, |at| at.saturating_duration_since(now));
        let renewal = self.session.as_ref().map_or(Duration::ZERO, |session| {
            session
                .expires
                .saturating_duration_since(now)
                .saturating_sub(TOKEN_MARGIN)
        });
        if renewal.is_zero() {
            if auth_delay.is_zero() {
                self.refresh(None, ctx, rt);
            } else {
                ctx.request_repaint_after(auth_delay);
            }
            return;
        }

        let dock = local
            .location
            .station
            .as_ref()
            .filter(|station| local.location.docked && station.market_id != 0)
            .map(|station| station.market_id);
        if dock.is_some() && self.dock != dock {
            self.due.remove(&Endpoint::Market);
            self.due.remove(&Endpoint::Shipyard);
        }
        self.dock = dock;
        let ship = local.fleet.current_ship_id;
        if self.active_ship != ship {
            self.active_ship = ship;
            self.due.remove(&Endpoint::Profile);
        }
        let mut wake = renewal;
        for endpoint in [
            Endpoint::Profile,
            Endpoint::Market,
            Endpoint::Shipyard,
            Endpoint::Carrier,
            Endpoint::Directory,
        ] {
            let due = self.due.get(&endpoint).copied();
            if dock.is_none()
                && due.is_some()
                && matches!(endpoint, Endpoint::Market | Endpoint::Shipyard)
            {
                continue;
            }
            let delay = due
                .map_or(Duration::ZERO, |until| until.saturating_duration_since(now))
                .max(self.limits.remaining(scope.galaxy, endpoint, now));
            if delay.is_zero() {
                self.fetch(endpoint, ctx, rt);
                return;
            }
            wake = wake.min(delay);
        }
        ctx.request_repaint_after(wake);
    }

    pub(crate) fn retire_source(&mut self) {
        self.change_scope(None);
    }

    // An update may close the window between rotation and the next UI poll.
    // Finish this bounded exchange while the runtime and profile lock are alive.
    pub(crate) fn finish_refresh(&mut self) {
        if !self.refreshing { return; }
        let Some(mut job) = self.job.take() else { return };
        let until = Instant::now() + Duration::from_secs(13);
        while Instant::now() < until {
            if let Some(result) = job.poll_outcome() {
                if let Ok(ResultOf::Token(Ok(token), _)) = result {
                    self.disk(Operation::Save(token.refresh), "Saving renewal", &egui::Context::default());
                }
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    fn change_scope(&mut self, scope: Option<Scope>) {
        self.retire_operations();
        self.pending = None;
        self.due.clear();
        self.dock = None;
        self.active_ship = None;
        self.auth_failures = 0;
        self.snapshot_issue = None;
        self.needs_save = false;
        self.follow = None;
        self.session = None;
        self.stored = Stored::Missing;
        self.disconnected = false;
        self.auth_issue = None;
        *self.cache.write() = Cache {
            scope: scope.clone(),
            ..Cache::default()
        };
        self.scope = scope;
    }

    fn busy(&self) -> bool {
        self.disk_busy || self.job.is_some()
    }

    fn retire_operations(&mut self) {
        self.refreshing = false;
        self.job = None;
        self.disk_generation = self.disk_generation.wrapping_add(1);
        self.disk_busy = false;
    }

    fn disk(&mut self, op: Operation, status: &'static str, ctx: &egui::Context) {
        let Some(scope) = self.scope.clone() else {
            return;
        };
        let result = (|| {
            if self.credentials.is_none() {
                self.credentials = Some(Worker::start(self.profile.clone())?);
            }
            self.disk_generation = self.disk_generation.wrapping_add(1);
            self.credentials.as_ref().ok_or(Error::Credential)?.submit(
                self.disk_generation,
                scope,
                op,
                ctx,
            )
        })();
        self.disk_busy = result.is_ok();
        self.busy = status;
        if let Err(issue) = result {
            self.defer_auth(issue);
        }
    }

    fn apply_disk(
        &mut self,
        generation: u64,
        reply: Reply,
        ctx: &egui::Context,
        rt: &tokio::runtime::Handle,
    ) {
        if generation != self.disk_generation || !self.disk_busy {
            return;
        }
        self.disk_busy = false;
        match reply {
            Reply::Loaded(Ok(stored)) => {
                self.disconnected = matches!(stored, Stored::Disconnected);
                self.stored = stored;
                if matches!(self.stored, Stored::Refresh(_)) {
                    self.disk(Operation::ReadSnapshots, "Loading Frontier snapshots", ctx);
                }
            }
            Reply::Snapshots(Ok(snapshots)) => self.cache.write().snapshots = snapshots,
            Reply::Snapshots(Err(issue)) | Reply::SnapshotsWritten(Err(issue)) => {
                self.snapshot_issue = Some(issue)
            }
            Reply::SnapshotsWritten(Ok(())) => self.snapshot_issue = None,
            Reply::Saved(Ok(())) => {
                self.needs_save = false;
                self.verify_pending(ctx, rt);
            }
            Reply::Cleared(Ok(()), reason) => self.auth_issue = reason,
            Reply::Loaded(Err(issue))
            | Reply::Saved(Err(issue))
            | Reply::Cleared(Err(issue), _) => {
                self.defer_auth(issue);
                ctx.request_repaint_after(Duration::from_secs(5));
            }
        }
    }

    fn save_pending(&mut self, ctx: &egui::Context) {
        if let Some(token) = &self.pending {
            self.disk(
                Operation::Save(token.refresh.clone()),
                "Protecting Frontier credentials",
                ctx,
            );
        }
    }

    fn verify_pending(&mut self, ctx: &egui::Context, rt: &tokio::runtime::Handle) {
        let (Some(api), Some(scope), Some(pending)) =
            (self.api.clone(), self.scope.clone(), self.pending.clone())
        else {
            return;
        };
        if pending.expires <= Instant::now() {
            self.pending = None;
            let follow = self.follow.take();
            self.refresh(follow, ctx, rt);
            return;
        }
        self.busy = "Verifying Frontier account";
        self.job = Some(Job::spawn_async(ctx, rt, async move {
            ResultOf::Verified(api.verify_account(&pending, &scope).await)
        }));
    }

    fn terminal(issue: Error) -> bool {
        matches!(
            issue,
            Error::Identity
                | Error::Permissions
                | Error::AuthorizationExpired
                | Error::AuthorizationRejected
        )
    }

    fn invalidate_access(&mut self) {
        self.session = None;
        self.cache.write().active_until = None;
    }

    fn connect(&mut self, ctx: &egui::Context, rt: &tokio::runtime::Handle) {
        let Some(api) = self.api.clone().filter(|_| self.scope.is_some()) else {
            return;
        };
        let now = Instant::now();
        if self.busy() || !self.limits.allows_auth(now) {
            return;
        }
        self.invalidate_access();
        self.cache.write().snapshots.clear();
        self.due.clear();
        self.auth_issue = None;
        self.limits.auth = Some(now + Duration::from_secs(5));
        self.busy = "Authorization required in your browser";
        self.job = Some(Job::spawn_async(ctx, rt, async move {
            let result = async {
                let pending = Pending::new()?;
                let url = api.authorization_url(&pending)?;
                let code = browser_authorize(&pending, &url).await?;
                api.exchange(pending, code).await
            }
            .await;
            ResultOf::Token(result, Some(Endpoint::Profile))
        }));
    }

    fn refresh(
        &mut self,
        follow: Option<Endpoint>,
        ctx: &egui::Context,
        rt: &tokio::runtime::Handle,
    ) {
        let Some(api) = self.api.clone().filter(|_| self.scope.is_some()) else {
            return;
        };
        let now = Instant::now();
        if self.busy() || !self.limits.allows_auth(now) {
            return;
        }
        if self.auth_issue.is_some_and(Self::terminal) {
            return;
        }
        self.follow = follow;
        if self.needs_save {
            self.save_pending(ctx);
            return;
        }
        if self
            .pending
            .as_ref()
            .is_some_and(|token| token.expires > now)
        {
            self.verify_pending(ctx, rt);
            return;
        }
        self.pending = None;
        let Stored::Refresh(refresh) = &self.stored else {
            return;
        };
        let refresh = refresh.clone();
        self.invalidate_access();
        self.auth_issue = None;
        self.limits.auth = Some(now + Duration::from_secs(5));
        self.refreshing = true;
        self.busy = "Refreshing Frontier authorization";
        self.job = Some(Job::spawn_async(ctx, rt, async move {
            ResultOf::Token(api.refresh(&refresh).await, follow)
        }));
    }

    fn fetch(&mut self, endpoint: Endpoint, ctx: &egui::Context, rt: &tokio::runtime::Handle) {
        let (Some(api), Some(scope)) = (self.api.clone(), self.scope.clone()) else {
            return;
        };
        let now = Instant::now();
        if self.busy() || !self.limits.remaining(scope.galaxy, endpoint, now).is_zero() {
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

    fn cancel(&mut self) {
        self.retire_operations();
        self.follow = None;
        self.auth_issue = Some(Error::Cancelled);
    }

    fn clear(&mut self, reason: Option<Error>, ctx: &egui::Context) {
        self.retire_operations();
        self.invalidate_access();
        self.pending = None;
        self.needs_save = false;
        self.follow = None;
        self.stored = Stored::Disconnected;
        self.disconnected = true;
        self.cache.write().snapshots.clear();
        self.due.clear();
        self.auth_issue = reason;
        self.disk(
            Operation::Clear(reason),
            "Clearing Frontier credentials",
            ctx,
        );
    }

    pub(crate) fn status(&self) -> &'static str {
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
        if self.busy() {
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
