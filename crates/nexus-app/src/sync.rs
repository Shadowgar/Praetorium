//! Uploads to EDDN / EDSM / Inara / EDAstro: forwards the core's live events to `nexus-uplink`.
//!
//! Only live events ever reach this (the history load never does), and every service stays off
//! until the user enables it in Accounts & sync.

use crate::core::{Core, EventContext, LiveMsg, Phase};
use crate::secrets;
use crate::settings::Accounts;
use crossbeam_channel::Receiver;
use nexus_uplink::{EdsmCredentials, InaraCredentials, Uplink, UplinkConfig, UplinkStatus, UploadContext};
use nexus_journal::{LineSource, RawEvent};
use std::path::Path;
use std::sync::Arc;

mod policy;
pub(crate) fn recover(profile: &Path) -> anyhow::Result<()> {
    use anyhow::{Context, ensure};
    use std::io::BufRead;
    use sha2::{Digest, Sha256};
    ensure!(!crate::launch::local_only() && std::env::var_os(crate::launch::DATA_HOME).is_none());
    let file = profile.join("settings.json");
    let digest = || std::fs::read(&file).map(Sha256::digest).ok();
    let before = digest().context("settings")?;
    let (mut settings, problem) = crate::settings::Settings::load(profile);
    ensure!(problem.is_none() && settings.journal_dir.is_none());
    let dir = nexus_journal::default_journal_dir().context("journal")?.canonicalize()?;
    let files = nexus_journal::list_journal_files(&dir)?;
    let mut identity = None;
    for journal in files.iter().rev() {
        ensure!(journal.path.symlink_metadata()?.is_file());
        for line in std::io::BufReader::new(std::fs::File::open(&journal.path)?).lines() {
            let line = line?;
            let Some(ev) = nexus_uplink::json::parse_object(&line) else { continue };
            if ev.get("event").and_then(serde_json::Value::as_str) == Some("LoadGame") {
                let value = |k: &str| ev.get(k).and_then(serde_json::Value::as_str).map(str::to_owned);
                identity = Some((value("FID").context("FID")?,value("Commander").context("commander")?));
            }
        }
        if identity.is_some() { break }
    }
    let (fid, owner) = identity.context("identity")?;
    ensure!(fid.strip_prefix('F').is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())));
    settings.accounts.bind_sharing(Some((&fid,dir.to_str().context("source")?)),false);
    let cfg = config(&settings.accounts);
    let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build()?;
    rt.block_on(nexus_uplink::service::history::recover(profile,&dir,&fid,&owner,cfg,|| digest()==Some(before)))
}
use policy::config_with;
pub(crate) use policy::{Approval, UploadService, UploadState};

pub struct SyncService {
    /// None for test runs: the uplink is never started, so its persisted queues are not touched.
    uplink: Option<Arc<Uplink>>,
    applied: UplinkConfig,
    /// Send the current session's profile to Inara once the journal history is loaded.
    inara_due: Option<u64>,
    attachment: Arc<parking_lot::Mutex<Attachment>>,
}

#[derive(Default)]
struct Attachment {
    id: u64,
    scope: u64,
    observed: Option<(u64, u64)>,
    revoked: bool,
}

impl SyncService {
    pub fn start(core: &Core, acc: &Accounts, data_dir: &Path, rt: &tokio::runtime::Handle) -> SyncService {
        Self::start_with(core, acc, crate::launch::isolated(), UploadService::approval, |cfg| Uplink::new(cfg, data_dir, rt))
    }

    fn start_with(
        core: &Core,
        acc: &Accounts,
        isolated: bool,
        approval: impl Fn(UploadService) -> Approval,
        create: impl FnOnce(UplinkConfig) -> Uplink,
    ) -> Self {
        if isolated || !UploadService::ALL.iter().any(|service| approval(*service) == Approval::Approved) {
            return Self::disabled();
        }
        let cfg = config_with(acc, approval);
        let uplink = Arc::new(create(cfg.clone()));
        let inara_due = inara_snapshot_due(&UplinkConfig::default(), &cfg);
        let mut sync = SyncService { uplink: Some(uplink), applied: cfg, inara_due: None, attachment: Default::default() };
        sync.attach(core);
        sync.inara_due = inara_due.then(|| sync.attachment.lock().scope);
        sync
    }

    /// No uploads at all (screenshot / replay runs).
    pub fn disabled() -> SyncService {
        SyncService { uplink: None, applied: UplinkConfig::default(), inara_due: None, attachment: Default::default() }
    }

    /// Call every frame: brings the Inara profile up to date when it is due (at start-up and
    /// when sync is switched on or the key changes) and the journal history has been read.
    pub fn tick(&mut self, core: &Core) {
        if self.inara_due.is_none() || !matches!(core.status.read().phase, Phase::Live) {
            return;
        }
        let due = self.inara_due.take();
        let Some(u) = &self.uplink else { return };
        let model = core.model.read();
        let attachment = self.attachment.lock();
        if due != Some(attachment.scope) || attachment.observed != Some((model.source_generation(), model.active_generation())) { return; }
        let events = current_session(core, &model);
        if !events.is_empty() {
            let ctx = upload_context(&EventContext::capture(&model));
            u.sync_inara_profile(events, &ctx);
        }
    }

    /// Asks Inara again who the key belongs to.
    pub fn check_inara(&self) {
        if let Some(u) = &self.uplink {
            u.check_inara();
        }
    }

    /// Follows a (re)started core. The previous forwarder ends when its core stops.
    pub fn attach(&self, core: &Core) {
        if let Some(u) = &self.uplink {
            let model = core.model.read();
            let owner = {
                let mut active = self.attachment.lock();
                active.id = active.id.wrapping_add(1);
                active.scope = active.scope.wrapping_add(1);
                active.observed = (model.source_generation() != 0).then(|| (model.source_generation(), model.active_generation()));
                u.source_changed();
                active.id
            };
            let active = self.attachment.clone();
            let uplink = u.clone();
            core.on_scope_changed(move |current| {
                let mut a = active.lock();
                if a.id == owner && a.observed != Some(current) && a.observed.replace(current).is_some() {
                    a.scope = a.scope.wrapping_add(1);
                    a.revoked = true;
                    uplink.set_config(UplinkConfig::default());
                    uplink.source_changed();
                }
            });
            forward(core.subscribe(), u.clone(), self.attachment.clone(), owner);
        }
    }

    pub fn clear_revoked(&mut self, acc: &mut Accounts) {
        if std::mem::take(&mut self.attachment.lock().revoked) {
            acc.upload_consent.fill(false);
            acc.inara_profile_consent = false;
            self.inara_due = None;
            self.applied = UplinkConfig::default();
        }
    }

    /// Call after the account settings changed (decrypts the keys, so not every frame).
    pub fn apply(&mut self, acc: &Accounts) {
        let Some(u) = &self.uplink else { return };
        let cfg = config(acc);
        if cfg != self.applied {
            let active = self.attachment.lock();
            if active.revoked {
                return;
            }
            let previous_key = snapshot_key(&self.applied);
            let retained = self.inara_due == Some(active.scope) && previous_key.is_some() && previous_key == snapshot_key(&cfg);
            self.inara_due = (retained || inara_snapshot_due(&self.applied, &cfg)).then_some(active.scope);
            u.set_config(cfg.clone());
            self.applied = cfg;
        }
    }

    pub fn reporting(&self) -> Option<&Uplink> { self.uplink.as_deref() }
    pub fn receipts(&self, service: UploadService, owner: &str, at: Option<i64>) -> Vec<String> {
        self.uplink.as_ref().map(|u| u.receipts(service.name(), owner, at)).unwrap_or_default()
    }

    pub fn reporting_answer(&self, question: &str, owner: &str, acc: &Accounts, live: bool, version: Option<&str>) -> Option<String> {
        let q = question.to_lowercase();
        let providers: Vec<_> = UploadService::ALL.into_iter().filter(|s| q.contains(&s.name().to_lowercase())).collect();
        if !q.contains("reporting status")
            && !q.contains("upload status")
            && !q.contains("transmission history")
            && (providers.is_empty()
                || !["upload", "sent", "submit", "reported", "accepted", "transmit", "receipt", "status", "sync", "reporting", "rejected"]
                    .iter()
                    .any(|w| q.contains(w)))
        {
            return None;
        }
        let at =
            question.split_whitespace().find_map(|w| nexus_journal::Timestamp::parse(w.trim_end_matches(['?', '.', ','])).map(|t| t.0));
        let snapshot = self.status();
        let mut lines=vec!["Local reporting evidence. Only a matching individual acceptance confirms a submission. Missing receipts prove neither successful delivery nor historical failure. Filter with an ISO UTC timestamp.".to_owned()];
        for s in UploadService::ALL {
            if !providers.is_empty() && !providers.contains(&s) {
                continue;
            }
            let t = s.transport(&snapshot);
            lines.push(format!("{} | {}", s.name(), s.capability()));
            let report = s.reporting_status(acc, live, crate::launch::local_only(), t, version);
            if s == UploadService::Eddn {
                lines.push(report.mode.discovery_answer().into());
                lines.push("Incoming EDDN reception is separate from uploading your discoveries. An enabled preference does not establish authorization, scoped consent or delivery.".into());
            }
            if !report.restrictions.is_empty() {
                lines.push(format!("{}: {}", s.name(), report.restrictions.join(" ")));
            }
            lines.push(format!(
                "{} | {} | {} queued, {} failed{}",
                s.name(),
                crate::pages::accounts::upload_label(report.primary).0,
                t.queued,
                t.failed,
                if t.paused.is_some() { " | suspended" } else { "" }
            ));
            if t.transmitting {
                lines.push("Transmitting now".into());
            }
            if let Some(stamp) = t.last_success {
                lines.push(format!("Service-wide acknowledgement {}", stamp.to_iso()));
            }
            let receipts = self.receipts(s, owner, at);
            if receipts.is_empty() {
                lines.push("No matching retained receipt.".into());
            }
            lines.extend(receipts);
        }
        Some(lines.join("\n"))
    }

    pub fn status(&self) -> UplinkStatus {
        self.uplink.as_ref().map(|u| u.status()).unwrap_or_default()
    }

    pub fn any_enabled(&self) -> bool {
        self.applied.any_enabled()
    }

    pub(crate) fn uploads(&self) -> Vec<(UploadService, bool)> {
        UploadService::ALL.into_iter().filter_map(|service| service.configured(&self.applied).map(|paused| (service, paused))).collect()
    }

    pub(crate) fn toggle_pause(&mut self, acc: &mut Accounts) {
        let uploads = self.uploads();
        let pause = !uploads.iter().any(|(_, paused)| *paused);
        for (service, _) in uploads {
            *service.pause(acc) = pause;
            if service == UploadService::Inara {
                acc.inara_profile_consent = false;
            }
        }
        self.apply(acc);
    }

    /// Sends what is batched now (rate limits still apply; the rest stays queued on disk).
    pub fn flush(&self) {
        if let Some(u) = &self.uplink {
            u.flush();
        }
    }
}

/// Read the current commander's session from verified, generation-bound raw observations.
fn current_session(core: &Core, model: &nexus_model::Model) -> Vec<RawEvent> {
    let Some(fid) = model.verified_fid() else { return Vec::new() };
    let scope = model.active_generation();
    let idx = core.index.read();
    if idx.source_generation != model.source_generation() {
        return Vec::new();
    }
    let mut events: Vec<_> = idx.entries.iter().rev().take_while(|e| idx.in_scope(e, scope))
        .filter(|e| idx.belongs_to(e, fid))
        .filter_map(|e| {
            let line = idx.read_line(e)?;
            RawEvent::new(&line, LineSource::default())
        })
        .collect();
    events.reverse();
    events
}

fn forward(rx: Receiver<LiveMsg>, uplink: Arc<Uplink>, attachment: Arc<parking_lot::Mutex<Attachment>>, owner: u64) {
    let spawned = std::thread::Builder::new().name("nexus-sync".into()).spawn(move || {
        // Watcher order is preserved (EDSM swaps Cargo/ShipLocker events for their companion files).
        for msg in rx {
            let active = attachment.lock();
            if active.id != owner { break; }
            let context = match &msg {
                LiveMsg::Event(_, c) | LiveMsg::Companion(_, c) => c,
            };
            if active.revoked
                || context.fid.trim().is_empty()
                || context.cmdr.trim().is_empty()
                || active.observed != Some((context.source_generation, context.commander_generation))
            {
                continue;
            }
            match msg {
                LiveMsg::Event(e, c) => {
                    if let Some(at) = c.observed_at { uplink.on_event_at(&e, &upload_context(&c), at); }
                }
                LiveMsg::Companion(cmp, c) => {
                    if let Some(at) = c.observed_at { uplink.on_companion_at(&cmp, &companion_context(&c, &cmp), at); }
                }
            }
        }
    });
    if let Err(e) = spawned {
        tracing::error!("sync: cannot start the forwarding thread: {e}");
    }
}

// Companion files can arrive later than their journal announcement. Never lend
// an older observation the system or station we have since travelled to.
fn companion_context(c: &EventContext, file: &nexus_journal::Companion) -> UploadContext {
    use nexus_journal::Companion;
    let mut ctx = upload_context(c);
    let market = match file {
        Companion::Market(m, _) => Some(m.market_id),
        Companion::Outfitting(m, _) => Some(m.market_id),
        Companion::Shipyard(m, _) => Some(m.market_id),
        Companion::FCMaterials(m, _) => Some(m.market_id),
        _ => None,
    };
    let at = file.timestamp();
    let same_system = c.system_since.is_some_and(|start| at >= start)
        && market.is_none_or(|id| Some(id) == c.market_id);
    if !same_system {
        ctx.system_name.clear();
        ctx.system_address = 0;
        ctx.star_pos = None;
    }
    if !same_system || c.station_since.is_none_or(|start| at < start) {
        ctx.market_id = None;
        ctx.station_name = None;
    }
    ctx
}

fn upload_context(c: &EventContext) -> UploadContext {
    UploadContext {
        cmdr: c.cmdr.clone(),
        fid: c.fid.clone(),
        game_version: c.game_version.clone(),
        game_build: c.game_build.clone(),
        horizons: c.horizons,
        odyssey: c.odyssey,
        system_name: c.system_name.clone(),
        system_address: c.system_address,
        star_pos: c.star_pos,
        market_id: c.market_id,
        station_name: c.station_name.clone(),
        ship_id: c.ship_id,
        is_beta: nexus_uplink::json::is_beta_version(&c.game_version),
    }
}

fn snapshot_key(cfg: &UplinkConfig) -> Option<&str> {
    cfg.inara_sending().filter(|_| cfg.inara_profile_consent).map(|c| c.api_key.as_str())
}

fn inara_snapshot_due(previous: &UplinkConfig, next: &UplinkConfig) -> bool {
    !previous.inara_profile_consent && snapshot_key(next).is_some()
}

/// The uplink configuration for the user's choices (keys decrypted here, never logged).
fn config(acc: &Accounts) -> UplinkConfig {
    config_with(acc, UploadService::approval)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn companion_location_respects_arrival_and_docking_times() {
        use nexus_journal::{Companion, CompanionKind, Timestamp};
        let file = Companion::parse(CompanionKind::Cargo,
            r#"{"event":"Cargo","timestamp":"2026-09-05T00:13:30Z","Vessel":"Ship","Inventory":[]}"#).unwrap();
        let t = file.timestamp();
        let mut c = EventContext {
            system_name: "Sol".into(), system_address: 17, star_pos: Some([1., 2., 3.]),
            station_name: Some("Port".into()), market_id: Some(42),
            system_since: Some(t), station_since: Some(t), ..Default::default()
        };
        assert_eq!(companion_context(&c, &file).market_id, Some(42));
        c.station_since = Some(Timestamp(t.0 + 2));
        let before_dock = companion_context(&c, &file);
        assert!(before_dock.market_id.is_none() && before_dock.station_name.is_none());
        assert_eq!(before_dock.system_name, "Sol");
        c.system_since = Some(Timestamp(t.0 + 1));
        let earlier = companion_context(&c, &file);
        assert!(earlier.system_name.is_empty() && earlier.system_address == 0 && earlier.star_pos.is_none());
    }

    #[test]
    fn restored_services_require_fresh_independent_consent() {
        let mut acc: Accounts = serde_json::from_str(r#"{"eddn_upload":true,"edastro_enabled":true,"eddn_consent":true,"inara_profile_consent":true}"#).unwrap();
        let authorization = |service| if service == UploadService::Eddn { Approval::Approved } else { Approval::ProviderHold };
        assert!(!config_with(&acc, authorization).any_enabled());
        assert!(!acc.inara_profile_consent);
        *UploadService::Eddn.consent(&mut acc) = true;
        *UploadService::Edastro.consent(&mut acc) = true;
        let cfg = config_with(&acc, authorization);
        assert!(cfg.eddn_enabled());
        assert!(!cfg.edastro_enabled());
        let saved = serde_json::to_string(&acc).unwrap();
        assert!(!config_with(&serde_json::from_str(&saved).unwrap(), authorization).any_enabled());
    }

    #[test]
    fn durable_grants_are_scoped_and_revocable(){
        let mut a=Accounts{eddn_upload:true,..Default::default()};
        a.upload_consent[0]=true;
        a.bind_sharing(Some(("F","A")),true);
        let mut b:Accounts=serde_json::from_str(&serde_json::to_string(&a).unwrap()).unwrap();
        for scope in [("G","A"),("F","B")]{b.bind_sharing(Some(scope),false);assert!(!config(&b).any_enabled());}
        b.bind_sharing(Some(("F","A")),false);
        assert!(config(&b).eddn_enabled());
        assert_eq!(b.active_grants,a.active_grants);
        b.upload_consent[0]=false;
        b.bind_sharing(Some(("F","A")),true);
        b.bind_sharing(Some(("F","A")),false);
        assert!(!config(&b).any_enabled());
    }

    #[test]
    fn effective_status_requires_runtime_evidence() {
        use nexus_uplink::ServiceStatus;
        let mut acc = Accounts { edsm_enabled: true, edsm_commander: "Fixture".into(), ..Default::default() };
        let mut transport = ServiceStatus::default();
        let service = UploadService::Edsm;
        let state = |acc: &Accounts, transport: &ServiceStatus| service.status_with(acc, true, false, Approval::Approved, transport, None).primary;
        assert_eq!(state(&acc, &transport), UploadState::MissingKey);
        acc.edsm_api_key = "b64:!".into();
        assert_eq!(state(&acc, &transport), UploadState::UnreadableKey);
        acc.edsm_api_key = secrets::seal("fixture-key").unwrap();
        assert_eq!(state(&acc, &transport), UploadState::AwaitingConsent);
        *service.consent(&mut acc) = true;
        assert_eq!(state(&acc, &transport), UploadState::Ready);
        transport.last_error = Some("rejected".into());
        assert_eq!(state(&acc, &transport), UploadState::Failed);
        transport.last_success = Some(nexus_journal::Timestamp::now());
        transport.recovered = true;
        assert_eq!(state(&acc, &transport), UploadState::Active);
        acc.edsm_paused = true;
        assert_eq!(state(&acc, &transport), UploadState::Paused);
        assert_eq!(service.status_with(&acc, true, true, Approval::Approved, &transport, None).primary, UploadState::Isolated);
    }

    #[test]
    fn reporting_explanation_keeps_simultaneous_holds() {
        let acc = Accounts::default();
        for service in UploadService::ALL {
            let report = service.reporting_status(&acc, false, true, &Default::default(), None);
            assert_eq!(report.primary, UploadState::Isolated);
            let reasons = report.restrictions.join(" ");
            assert!(reasons.contains("local-only") && !reasons.contains("isolated") && reasons.contains("sharing is off") && reasons.contains("No consent"));
            assert!(!reasons.contains("not qualified"));
            assert_eq!(reasons.contains("Inara must approve"), service == UploadService::Inara);
            assert_eq!(reasons.contains("API key missing"), matches!(service, UploadService::Edsm | UploadService::Inara));
            assert_eq!(reasons.contains("account name missing"), service == UploadService::Edsm);
        }
    }

    #[test]
    fn reporting_explanation_distinguishes_reception_and_delivery() {
        let acc = Accounts { eddn_upload: true, ..Default::default() };
        let answer = SyncService::disabled()
            .reporting_answer("Is EDDN uploading my discoveries?", "Fixture", &acc, false, None)
            .unwrap();
        for phrase in ["Gateway acceptance cannot confirm downstream ingestion", "currently blocked", "Incoming EDDN reception is separate", "neither successful delivery nor historical failure",
                       "preference does not establish authorization", "No live commander session", "No consent", "No matching retained receipt"] {
            assert!(answer.contains(phrase), "{answer}");
        }
        assert!(!answer.contains("sharing is off"));
    }

    #[test]
    fn reporting_explanation_follows_qualified_transport() {
        use nexus_uplink::ServiceStatus;
        let mut acc = Accounts { eddn_upload: true, ..Default::default() };
        let service = UploadService::Eddn;
        *service.consent(&mut acc) = true;
        let mut t = ServiceStatus { enabled: true, ..Default::default() };
        let explain = |t: &ServiceStatus, v| service.status_with(&acc, true, false, Approval::Approved, t, v).mode.discovery_answer();
        assert!(explain(&t, Some("4.0")).contains("eligible for live events"));
        assert!(explain(&t, Some("4.0 Beta")).contains("Only test schemas"));
        t.paused = Some("backoff".into());
        assert!(explain(&t, Some("4.0")).contains("suspended"));
        t = ServiceStatus::default();
        assert!(explain(&t, Some("4.0")).contains("blocked"));
    }

    #[test]
    fn defaults_upload_nothing() {
        let s = crate::settings::Settings::default();
        let cfg = config(&s.accounts);
        assert!(!cfg.any_enabled());
        assert_eq!(cfg.software(), "Praetorium");
        assert!(cfg.user_agent().starts_with("Praetorium/"));
    }

    #[test]
    fn preferences_do_not_enable_uploads() {
        let fixture = std::env::temp_dir().join(format!("gen2-gated-uplink-{}", std::process::id()));
        let core = Core::start(
            Some(fixture.join("journals")), || {}, None, Default::default(), Default::default(),
            nexus_model::exploration::HIGH_VALUE_THRESHOLD,
        );
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let acc = Accounts { eddn_upload: true, edastro_enabled: true, ..Default::default() };
        let sync = SyncService::start(&core, &acc, &fixture, rt.handle());
        assert!(!sync.any_enabled());
    }

    #[test]
    fn qualified_startup_to_recording_transport() {
        let dir = std::env::temp_dir().join(format!("reporting-fixture-{}-{}", std::process::id(), nexus_journal::Timestamp::now().0));
        let core = Core::start(
            Some(dir.join("journals")),
            || {},
            None,
            Default::default(),
            Default::default(),
            nexus_model::exploration::HIGH_VALUE_THRESHOLD,
        );
        let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().unwrap();
        let mut acc = Accounts { eddn_upload: true, ..Default::default() };
        *UploadService::Eddn.consent(&mut acc) = true;
        let wire = nexus_uplink::RecordingTransport::simulated();
        let allow = |s| if s == UploadService::Eddn { Approval::Approved } else { Approval::ProviderHold };
        assert!(!SyncService::start_with(&core, &acc, true, allow, |_| panic!()).any_enabled());
        let sync = SyncService::start_with(&core, &acc, false, allow, |cfg| Uplink::with_transport(cfg, &dir, rt.handle(), wire.clone()));
        let u = sync.uplink.as_ref().unwrap();
        assert!(!u.config().eddn_force_test());
        let now = nexus_journal::Timestamp::now();
        let line=serde_json::json!({"timestamp":now.to_iso(),"event":"Scan","BodyID":6,"BodyName":"Fixture A 3","PlanetClass":"Earthlike body","ScanType":"Detailed","WasDiscovered":false,"WasMapped":false,"StarSystem":"Fixture","SystemAddress":12345,"StarPos":[1.,2.,3.]}).to_string();
        let raw = RawEvent::new(&line, LineSource::default()).unwrap();
        let event = nexus_journal::Event::parse(&raw.name, &raw.line).unwrap();
        let ctx = EventContext {
            fid: "F123".into(),
            observed_at: Some(std::time::Instant::now()),
            source_generation: 1,
            commander_generation: 1,
            cmdr: "Fixture".into(),
            game_version: "4.5.0.2".into(),
            game_build: "fixture".into(),
            system_name: "Fixture".into(),
            system_address: 12345,
            ..Default::default()
        };
        let (tx, rx) = crossbeam_channel::unbounded();
        let attachment = Arc::new(parking_lot::Mutex::new(Attachment { observed: Some((1, 1)), ..Default::default() }));
        forward(rx, u.clone(), attachment, 0);
        let msg = LiveMsg::Event(nexus_journal::LiveEvent { raw, event, live: true }, ctx);
        tx.send(msg).unwrap();
        for _ in 0..100 {
            if u.status().eddn.sent > 0 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        assert_eq!(u.status().eddn.sent, 1);
        assert_eq!(wire.requests_to("eddn.edcd.io").len(), 1);
        let answer = sync.reporting_answer("EDDN upload status", "Fixture", &acc, true, Some("4.0")).unwrap();
        assert!(answer.contains("gateway accepted"));
        assert!(!sync.reporting_answer("EDDN upload status", "Other", &acc, true, Some("4.0")).unwrap().contains("gateway accepted"));
    }

    #[test]
    fn inara_snapshot_is_not_reissued_on_resume_or_key_replacement() {
        let consent = UplinkConfig {
            inara: Some(InaraCredentials { api_key: "fixture-old".into() }),
            inara_profile_consent: true,
            ..UplinkConfig::default()
        };
        let paused = UplinkConfig { inara_paused: true, ..consent.clone() };
        let rekeyed = UplinkConfig { inara: Some(InaraCredentials { api_key: "fixture-new".into() }), ..consent.clone() };
        let revoked = UplinkConfig { inara_profile_consent: false, ..rekeyed.clone() };
        assert!(inara_snapshot_due(&UplinkConfig::default(), &consent));
        assert!(!inara_snapshot_due(&consent, &paused));
        assert!(!inara_snapshot_due(&paused, &consent));
        assert!(!inara_snapshot_due(&consent, &rekeyed));
        assert!(inara_snapshot_due(&revoked, &rekeyed));
    }

    #[test]
    fn edsm_needs_name_and_key() {
        let mut acc = Accounts { edsm_enabled: true, ..Default::default() };
        let config = |acc: &Accounts| config_with(acc, |_| Approval::Approved);
        *UploadService::Edsm.consent(&mut acc) = true;
        assert!(!config(&acc).edsm_enabled());
        acc.edsm_commander = "Jameson".into();
        assert!(!config(&acc).edsm_enabled(), "no key yet");
        acc.edsm_api_key = secrets::seal("k").expect("synthetic key");
        assert!(config(&acc).edsm_enabled());
    }

    /// The header's button pauses every service that's on, and resumes them; one that's off isn't touched.
    #[test]
    fn pause_every_upload_that_is_on() {
        let mut acc = Accounts { eddn_upload: true, edsm_enabled: true, edsm_commander: "Jameson".into(), edsm_api_key: secrets::seal("k").expect("synthetic key"), edastro_enabled: true, ..Default::default() };
        acc.upload_consent.fill(true);
        let mut sync = SyncService::disabled();
        sync.applied = config_with(&acc, |_| Approval::Approved);
        assert_eq!(sync.uploads(), [(UploadService::Eddn, false), (UploadService::Edsm, false), (UploadService::Edastro, false)]);
        sync.toggle_pause(&mut acc);
        assert!(!acc.inara_paused);
        sync.applied = config_with(&acc, |_| Approval::Approved);
        assert!(!sync.any_enabled(), "nothing is sent");
        sync.toggle_pause(&mut acc);
        let resumed = config_with(&acc, |_| Approval::Approved);
        assert!(resumed.edsm_enabled() && resumed.eddn_enabled() && resumed.edastro_enabled());
    }
}
