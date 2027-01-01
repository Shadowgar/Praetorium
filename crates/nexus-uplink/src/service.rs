//! The running uplink: a processing thread that turns live events into queued uploads, and one
//! async sender per service on the app's tokio runtime.
//!
//! ```text
//! core thread ──on_event/on_companion (enqueue only)──► uplink thread ──► persistent queues
//!                                                          │ (EDDN builder, EDSM, Inara mapper, EDAstro filter)
//! tokio: EDDN sender (1 request at a time, ≥ 0.5 s apart, 400/403/413/426 never retried, ≥ 60 s backoff)
//!        EDSM sender (batches ≤ 100, ≥ 10 s apart, discard list, msgnum handling, rate-limit headers)
//!        Inara sender (batches ≤ 50, ≥ 35 s apart, 1 h pause on "too much requests")
//!        EDAstro sender (accepted events only, batches ≤ 50, ≥ 10 s apart)
//! ```

#[path = "history.rs"]
pub mod history;

use crate::config::{UplinkConfig, fingerprint, is_prerelease};
use crate::context::UploadContext;
use crate::eddn::{self, EddnBuilder, EddnMessage, EddnOptions, Schema};
use crate::edastro::{self, EdastroItem};
use crate::ledger::Disposition;
use crate::edsm::{self, EdsmItem, EdsmOutcome};
use crate::inara::{self, InaraEvent, InaraItem, InaraMapper, InaraOutcome};
use crate::json::{Obj, form_urlencode, gzip, parse_object};
use crate::queue::{DiskQueue, Decision};
use crate::ledger::{Evidence, Ledger, Key};
use crate::session::Session;
use crate::status::{Counters, ServiceStatus, UplinkStatus};
use crate::transport::{FailingTransport, HttpRequest, HttpResponse, ReqwestTransport, Transport, TransportError};
use crossbeam_channel::{Receiver, Sender};
use nexus_journal::{Companion, CompanionKind, LiveEvent, RawEvent, Timestamp};
use parking_lot::{Mutex, RwLock};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::thread::JoinHandle;
use std::time::Duration;
use tokio::sync::{Notify, watch};
use tokio::time::Instant;

/// Events older than this (vs. the PC clock) are never uploaded: they are not live.
const MAX_EVENT_AGE_SECS: i64 = 3600;
/// Market/outfitting/shipyard data goes stale fast; other EDDN data is useless after a day.
const EDDN_STATION_TTL_SECS: i64 = 3600;
const EDDN_TTL_SECS: i64 = 24 * 3600;
const EDSM_TTL_SECS: i64 = 7 * 24 * 3600;
const INARA_TTL_SECS: i64 = 7 * 24 * 3600;
const EDASTRO_TTL_SECS: i64 = 24 * 3600;
/// The old gateway's 1 MiB compressed limit (larger bodies get 413).
const EDDN_MAX_BODY: usize = 1 << 20;
const EDDN_MAX_ATTEMPTS: u32 = 5;
const EDSM_MAX_BATCH: usize = 100;
const INARA_MAX_BATCH: usize = 50;
const EDASTRO_MAX_BATCH: usize = 50;
const EDASTRO_MAX_ATTEMPTS: u32 = 5;
const LIST_MAX_AGE_SECS: i64 = 6 * 3600;
/// Backoff steps, in "backoff units" (seconds in production).
const EDDN_BACKOFF: [u64; 5] = [60, 120, 300, 600, 900];
const EDSM_BACKOFF: [u64; 6] = [30, 60, 120, 300, 600, 900];
const INARA_BACKOFF: [u64; 5] = [70, 140, 300, 600, 900];
const EDASTRO_BACKOFF: [u64; 5] = [60, 120, 300, 600, 900];

/// Pacing of the senders (tests run with a fast copy).
#[derive(Debug, Clone, Copy)]
pub(crate) struct Timing {
    /// Pause after every EDDN request: one at a time, ≤ 2 per second.
    pub eddn_spacing: Duration,
    /// Minimum time between two EDSM POSTs.
    pub edsm_min_gap: Duration,
    /// An EDSM batch goes out after this many quiet seconds (or at once for urgent events).
    pub edsm_quiet_secs: i64,
    /// …and at the latest this long after its first event.
    pub edsm_max_wait_secs: i64,
    /// Minimum time between two Inara POSTs (Inara allows ~2 a minute).
    pub inara_min_gap: Duration,
    /// Events are collected this long before an Inara POST.
    pub inara_gather_secs: i64,
    /// Pause after "too much requests" (Inara locks the key for an hour).
    pub inara_lockout: Duration,
    pub edastro_min_gap: Duration,
    pub edastro_gather_secs: i64,
    /// Wait after a failed list download (EDSM discard list, EDAstro accepted events).
    pub list_retry: Duration,
    /// Length of one backoff step unit.
    pub backoff_unit: Duration,
}

pub(crate) const PRODUCTION: Timing = Timing {
    eddn_spacing: Duration::from_millis(500),
    edsm_min_gap: Duration::from_secs(10),
    edsm_quiet_secs: 15,
    edsm_max_wait_secs: 60,
    inara_min_gap: Duration::from_secs(35),
    inara_gather_secs: 10,
    inara_lockout: Duration::from_secs(3660),
    edastro_min_gap: Duration::from_secs(10),
    edastro_gather_secs: 10,
    list_retry: Duration::from_secs(600),
    backoff_unit: Duration::from_secs(1),
};

/// Test pacing: same logic, millisecond waits; batches only go out when flushed or urgent.
#[cfg(test)]
pub(crate) const FAST: Timing = Timing {
    eddn_spacing: Duration::from_millis(2),
    edsm_min_gap: Duration::from_millis(40),
    edsm_quiet_secs: 3600,
    edsm_max_wait_secs: 3600,
    inara_min_gap: Duration::from_millis(40),
    inara_gather_secs: 3600,
    inara_lockout: Duration::from_secs(3660),
    edastro_min_gap: Duration::from_millis(20),
    edastro_gather_secs: 3600,
    list_retry: Duration::from_secs(600),
    backoff_unit: Duration::from_millis(1),
};

fn timing() -> &'static Timing {
    #[cfg(test)]
    {
        &FAST
    }
    #[cfg(not(test))]
    {
        &PRODUCTION
    }
}

/// One queued EDDN message.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct EddnItem {
    pub schema: Schema,
    /// The exact (uncompressed) body.
    pub json: String,
    pub event_time: Timestamp,
    pub queued_at: Timestamp,
    pub expires: Timestamp,
    pub attempts: u32,
}

enum Input {
    Event(RawEvent, Box<UploadContext>),
    Companion(Companion, Box<UploadContext>),
    /// The current session for an Inara profile update (see [`Uplink::sync_inara_profile`]).
    InaraSnapshot(Vec<RawEvent>, Box<UploadContext>, u64),
    Flush,
    Stop,
}

/// Queue + wake-up + counters of one service.
struct Service<T> {
    history: Mutex<Option<String>>,
    ledger: Mutex<Ledger>,
    file: &'static str,
    capacity: usize,
    dir: PathBuf,
    queue: Mutex<DiskQueue<T>>,
    notify: Notify,
    counters: Counters,
    flush: AtomicBool,
}

impl<T: Serialize + DeserializeOwned + Evidence> Service<T> {
    fn partition(cfg:&UplinkConfig,file:&str)->String{
        use sha2::{Digest,Sha256};
        let (i,url,account)=match file{
            "eddn.jsonl"=>(0,eddn::UPLOAD_URL,cfg.eddn_force_test().to_string()),
            "edsm.jsonl"=>(1,edsm::JOURNAL_URL,serde_json::to_string(&cfg.edsm).unwrap()),
            "inara.jsonl"=>(2,inara::API_URL,serde_json::to_string(&(&cfg.inara,cfg.inara_profile_consent)).unwrap()),
            _=>(3,edastro::JOURNAL_URL,String::new()),
        };
        let grant=&cfg.grants[i];
        if grant.is_empty(){
            // Legacy callers have no durable authority. Never reopen a prior unbound spool.
            static NEXT:AtomicU64=AtomicU64::new(0);
            return format!("unbound-{}-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos(),NEXT.fetch_add(1,Ordering::Relaxed))
        }
        Sha256::digest(serde_json::to_vec(&(grant,url,account,cfg.software())).unwrap()).iter().map(|b|format!("{b:02x}")).collect()
    }
    fn new(dir: Option<&Path>, file: &'static str, capacity:usize,cfg:&UplinkConfig)->Self{
        let dir=dir.unwrap().to_owned();
        let base=dir.join(Self::partition(cfg,file));
        let path=base.join(format!("{file}.db"));
        let bound=match file {
            "eddn.jsonl"=>cfg.eddn,
            "edsm.jsonl"=>cfg.edsm.is_some(),
            "inara.jsonl"=>cfg.inara.is_some(),
            _=>cfg.edastro,
        };
        let mut queue=if bound {DiskQueue::open(path,capacity)} else {DiskQueue::detached(path,capacity)};
        let mut ledger=Ledger::open(Some(base.join(format!("{file}.receipts"))));
        queue.restore_receipts(&mut ledger);
        let history = std::fs::read_to_string(base.join("history.txt")).ok().filter(|s| s.len() < 600);
        Self{history:Mutex::new(history),file,dir,capacity,queue:Mutex::new(queue),
            ledger:Mutex::new(ledger),
            notify:Notify::new(),counters:Counters::default(),flush:AtomicBool::new(false)}
    }
    fn rebind(&self,cfg:&UplinkConfig){
        let next=Self::new(Some(&self.dir),self.file,self.capacity,cfg);
        *self.history.lock()=next.history.into_inner();
        *self.queue.lock()=next.queue.into_inner();
        *self.ledger.lock()=next.ledger.into_inner();
        self.flush.store(false,Ordering::Relaxed);
        self.counters.retire();
    }
    fn status(&self,enabled:bool)->ServiceStatus{
        let q=self.queue.lock();
        let mut s=self.counters.snapshot(enabled,q.len());
        let ledger = self.ledger.lock();
        s.unresolved = q.uncertain;
        s.history = self.history.lock().clone();
        s.last_success = s.last_success.or_else(|| ledger.last_success());
        if q.degraded || ledger.degraded{
            s.last_error=Some("Local queue or receipt storage unavailable. Check disk space and permissions.".into());
            s.recovered=false;
        }else if q.uncertain>0{
            let noun = if q.uncertain == 1 { "record" } else { "records" };
            let detail = s.last_error.take().map(|e| format!(" · {e}")).unwrap_or_default();
            s.last_error=Some(format!("{} quarantined {noun} (individual delivery unknown or unreadable){detail}",q.uncertain));
            // Only a subsequent acknowledgement in this run demonstrates restored transport.
            // Retained receipts alone say nothing about the current connection.
            if s.last_error_at.is_none() { s.recovered = s.sent > 0; }
        }
        s
    }
    fn push(&self,item:T){
        let mut q=self.queue.lock();
        let key=item.key();
        let mut l=self.ledger.lock();
        if !q.recover(){self.counters.failed(1,"Storage unavailable. Event not admitted");return;}
        let token=serde_json::to_string(&key).unwrap();
        if item.deduplicate() && (q.known(&token)||l.acknowledged(&key)){
            return;
        }
        if q.admit(item,Some(&token)){l.record(key,"queued",None);}
        else{
            let reason=if q.degraded{"storage unavailable"}else{"capacity reached"};
            l.record(key,reason,None);
            self.counters.failed(1,reason);
        }
    }
    fn delay(&self)->Option<Duration>{
        let mut q=self.queue.lock();
        if !q.recover(){return Some(Duration::from_secs(5))}
        let secs=q.retry_at.saturating_sub(Timestamp::now().0);
        (secs>0).then(||Duration::from_secs(secs as u64))
    }
    fn claim(&self,shared:&Shared,epoch:u64,ids:&[u64])->bool{
        let _authority=shared.config.read();
        if !shared.active_epoch(epoch) {return false}
        let mut q=self.queue.lock();
        if !q.claim(ids) {return false}
        let mut log=self.ledger.lock();
        for e in q.iter().filter(|e|ids.contains(&e.id)){
            log.record(e.item.key(),"attempt",None);
        }
        true
    }
    fn retry(&self,ids:&[u64],delay:Duration){
        self.queue.lock().retry(ids,Timestamp::now().0+delay.as_secs() as i64);
    }
    // Caller holds the epoch's configuration read lock until publication.
    fn finish(&self, decisions:&[Decision], claimed:bool)->bool{
        let mut q=self.queue.lock();
        let keys=decisions.iter().map(|d|q.iter().find(|e|e.id==d.id).map(|e|e.item.key())).collect::<Option<Vec<_>>>();
        let Some(keys)=keys else {return false};
        if !q.decide(decisions,claimed) {
            self.counters.error("Local outcome commit failed. Check storage. Delivery unconfirmed.");
            return false;
        }
        let mut log=self.ledger.lock();
        for (d,key) in decisions.iter().zip(keys) { log.record(key,d.state,d.code); }
        true
    }
    fn batch(&self,ids:&[u64],state:&'static str,code:Option<u16>,hold:bool)->bool{
        self.finish(&ids.iter().map(|&id|Decision{id,state,code,hold}).collect::<Vec<_>>(),true)
    }
    fn unknown(&self,ids:&[u64]){
        if self.batch(ids,"outcome unknown",None,true){
            self.counters.failed(ids.len() as u64,"Delivery unknown. Held for reconciliation.");
        }
    }
    fn oversize(&self,shared:&Shared,epoch:u64,id:u64){
        let _authority=shared.config.read();
        if shared.active_epoch(epoch) && self.finish(&[Decision{id,state:"dropped oversize",code:None,hold:false}],false) {
            self.counters.failed(1,"Message too large to send");
        }
    }
    fn wake(&self) {
        self.notify.notify_one();
    }

}

/// A server-provided list of event names (EDSM discard list, EDAstro accepted events).
struct EventList {
    set: Arc<HashSet<String>>,
    fetched: Option<Timestamp>,
    last_attempt: Option<Instant>,
}

impl EventList {
    fn new(defaults: &[&str], cache: Option<(Timestamp, Vec<String>)>) -> Self {
        match cache {
            Some((fetched, events)) if !events.is_empty() || defaults.is_empty() => {
                EventList { set: Arc::new(events.into_iter().collect()), fetched: Some(fetched), last_attempt: None }
            }
            _ => EventList { set: Arc::new(defaults.iter().map(|s| s.to_string()).collect()), fetched: None, last_attempt: None },
        }
    }

    fn is_fresh(&self) -> bool {
        self.fetched.is_some_and(|f| (0..LIST_MAX_AGE_SECS).contains(&Timestamp::now().0.saturating_sub(f.0)))
    }
}

#[derive(Serialize, Deserialize)]
struct ListCache {
    fetched: Timestamp,
    events: Vec<String>,
}

struct Shared {
    config: RwLock<UplinkConfig>,
    /// Bumped when the configuration changes: services stopped by a rejection resume.
    epoch: AtomicU64,
    changed: watch::Sender<u64>,
    source: AtomicU64,
    admit_since: Mutex<Option<std::time::Instant>>,
    shutdown: AtomicBool,
    transport: Arc<dyn Transport>,
    dir: Option<PathBuf>,
    eddn: Service<EddnItem>,
    edsm: Service<EdsmItem>,
    inara: Service<InaraItem>,
    edastro: Service<EdastroItem>,
    edsm_discard: RwLock<EventList>,
    edastro_accepting: RwLock<EventList>,
    /// Ask Inara who the key belongs to (inside the next batch).
    inara_check: AtomicBool,
    /// ... or on its own if nothing else is waiting (after a key was entered or changed).
    inara_check_now: AtomicBool,
    /// What Inara answered to the last check.
    inara_account: Mutex<Option<crate::status::Account>>,
}

impl Shared {
    fn active_epoch(&self, epoch: u64) -> bool {
        self.epoch.load(Ordering::Relaxed) == epoch && !self.stopping()
    }

    // Called while holding the configuration write lock.
    fn advance(&self) {
        let epoch = self.epoch.fetch_add(1, Ordering::Relaxed).wrapping_add(1);
        self.changed.send_replace(epoch);
    }

    async fn send(&self, epoch: u64, request: HttpRequest) -> Option<Result<HttpResponse, TransportError>> {
        let _transmission = match request.url.as_str() {
            eddn::UPLOAD_URL => Some(self.eddn.counters.transmitting()),
            edsm::JOURNAL_URL => Some(self.edsm.counters.transmitting()),
            edastro::JOURNAL_URL => Some(self.edastro.counters.transmitting()),
            inara::API_URL => Some(self.inara.counters.transmitting()),
            _ => None,
        };
        let mut changed = self.changed.subscribe();
        let mut send = {
            let _authority = self.config.read();
            if !self.active_epoch(epoch) { return None; }
            self.transport.send(request)
        };
        // Poll under the read lock so a retired snapshot cannot start a transport operation
        // between the authorization check and its first poll. In-flight requests are canceled
        // where the transport permits it. Traffic already dispatched cannot be recalled.
        let poll = std::future::poll_fn(|cx| {
            let _authority = self.config.read();
            if !self.active_epoch(epoch) { return std::task::Poll::Ready(None); }
            send.as_mut().poll(cx).map(Some)
        });
        tokio::select! {
            biased;
            _ = changed.changed() => None,
            result = poll => result,
        }
    }
    fn stopping(&self) -> bool {
        self.shutdown.load(Ordering::Relaxed)
    }

    fn wake_all(&self) {
        self.eddn.wake();
        self.edsm.wake();
        self.inara.wake();
        self.edastro.wake();
    }

    fn list_cache_path(&self, name: &str) -> Option<PathBuf> {
        self.dir.as_ref().map(|d| d.join(name))
    }
}

fn read_list_cache(path: Option<PathBuf>) -> Option<(Timestamp, Vec<String>)> {
    let text = std::fs::read_to_string(path?).ok()?;
    let c: ListCache = serde_json::from_str(&text).ok()?;
    Some((c.fetched, c.events))
}

/// Which in-game commander each EDSM/Inara credential set uploads for, so that playing an alt
/// never writes the alt's journal into the main account. Persisted in `bindings.json`; keys are
/// credential fingerprints (never the secrets).
#[derive(Debug, Default, Serialize, Deserialize)]
struct Bindings {
    map: std::collections::BTreeMap<String, String>,
}

impl Bindings {
    fn load(dir: Option<&Path>) -> Self {
        dir.and_then(|d| std::fs::read_to_string(d.join("bindings.json")).ok())
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }

    fn save(&self, dir: Option<&Path>) -> std::io::Result<()> {
        use std::io::Write;
        let dir = dir.ok_or_else(|| std::io::Error::other("No binding store"))?;
        std::fs::create_dir_all(dir)?;
        let pending = dir.join("bindings.new");
        let mut file = std::fs::File::create(&pending)?;
        file.write_all(&serde_json::to_vec(self)?)?;
        file.sync_all()?;
        drop(file);
        std::fs::rename(pending, dir.join("bindings.json"))
    }

    /// Bind credentials without a configured commander to the first commander seen.
    fn allow(&mut self, key: String, cmdr: &str, dir: Option<&Path>) -> Result<(), String> {
        match self.map.get(&key) {
            Some(bound) if bound.eq_ignore_ascii_case(cmdr) => Ok(()),
            Some(bound) => Err(bound.clone()),
            None => {
                let Some(dir) = dir else { return Err(String::new()) };
                let file = dir.join("bindings.json");
                if file.try_exists().unwrap_or(true)
                    && std::fs::read(file).ok().and_then(|b| serde_json::from_slice::<Bindings>(&b).ok()).is_none()
                {
                    return Err(String::new());
                }
                self.map.insert(key.clone(), cmdr.to_string());
                if self.save(Some(dir)).is_err() {
                    self.map.remove(&key);
                    return Err(String::new());
                }
                Ok(())
            }
        }
    }
}

/// Inara pacing state that must survive restarts (≤ 2 requests a minute, hour-long lock-out).
#[derive(Debug, Default, Serialize, Deserialize)]
struct InaraPacing {
    last_post: Option<Timestamp>,
    locked_until: Option<Timestamp>,
}

impl InaraPacing {
    fn path(shared: &Shared) -> Option<PathBuf> {
        shared.dir.as_ref().map(|d| d.join("inara-pacing.json"))
    }

    fn load(shared: &Shared) -> Self {
        Self::path(shared)
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }

    fn save(&self, shared: &Shared) {
        if let Some(p) = Self::path(shared)
            && let Ok(t) = serde_json::to_string(self)
        {
            let _ = std::fs::write(p, t);
        }
    }
}

/// Everything Elite Nexus uploads. Cheap to call from the core thread: `on_event` and
/// `on_companion` only enqueue; parsing, building and HTTP happen elsewhere.
pub struct Uplink {
    tx: Sender<(u64, Input)>,
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
}

impl Uplink {
    /// Starts the uplink with the real HTTP transport. Queues live in `data_dir\uplink\`;
    /// `rt` must have the time and I/O drivers enabled.
    pub fn new(cfg: UplinkConfig, data_dir: &Path, rt: &tokio::runtime::Handle) -> Uplink {
        let transport: Arc<dyn Transport> = match ReqwestTransport::new(&cfg.user_agent()) {
            Ok(t) => Arc::new(t),
            Err(e) => {
                tracing::error!(%e, "uplink: no HTTP client, uploads will fail");
                Arc::new(FailingTransport(e.0))
            }
        };
        Self::with_transport(cfg, data_dir, rt, transport)
    }

    /// Starts the uplink with a custom transport (tests capture requests instead of sending).
    pub fn with_transport(cfg: UplinkConfig, data_dir: &Path, rt: &tokio::runtime::Handle, transport: Arc<dyn Transport>) -> Uplink {
        let dir = data_dir.join("uplink");
        let dir=Some(dir);
        let d = dir.as_deref();
        let edsm_cache = read_list_cache(d.map(|d| d.join("edsm-discard.json")));
        let edastro_cache = read_list_cache(d.map(|d| d.join("edastro-accepting.json")));
        let shared = Arc::new(Shared {
            config: RwLock::new(cfg.clone()),
            epoch: AtomicU64::new(0),
            changed: watch::channel(0).0,
            source: AtomicU64::new(0),
            admit_since: Mutex::new(None),
            shutdown: AtomicBool::new(false),
            transport,
            eddn: Service::new(d, "eddn.jsonl", 5000,&cfg),
            edsm: Service::new(d, "edsm.jsonl", 20_000,&cfg),
            inara: Service::new(d, "inara.jsonl", 5000,&cfg),
            edastro: Service::new(d, "edastro.jsonl", 2000,&cfg),
            edsm_discard: RwLock::new(EventList::new(&edsm::DEFAULT_DISCARD, edsm_cache)),
            edastro_accepting: RwLock::new(EventList::new(&[], edastro_cache)),
            dir,
            // Confirm the key once per run (once resumed, if Inara starts paused).
            inara_check: AtomicBool::new(cfg.inara_credentials().is_some()),
            inara_check_now: AtomicBool::new(false),
            inara_account: Mutex::new(None),
        });
        let (tx, rx) = crossbeam_channel::unbounded();
        let proc_shared = shared.clone();
        let thread = std::thread::Builder::new()
            .name("uplink".into())
            .spawn(move || Processor::new(proc_shared, cfg).run(rx))
            .map_err(|e| tracing::error!(%e, "uplink: cannot start the processing thread"))
            .ok();
        rt.spawn(run_eddn(shared.clone()));
        rt.spawn(run_edsm(shared.clone()));
        rt.spawn(run_inara(shared.clone()));
        rt.spawn(run_edastro(shared.clone()));
        Uplink { tx, shared, thread }
    }

    /// Discard attribution and buffered observations when the app changes journal scope.
    pub fn source_changed(&self) {
        let s = &self.shared;
        let _authority = s.config.write();
        *s.admit_since.lock() = Some(std::time::Instant::now());
        s.source.fetch_add(1, Ordering::Relaxed);
        s.eddn.rebind(&_authority);
        s.edsm.rebind(&_authority);
        s.inara.rebind(&_authority);
        s.edastro.rebind(&_authority);
        s.advance();
        s.wake_all();
    }

    /// Hands over one live journal event (call after the model applied it).
    pub fn on_event(&self, ev: &LiveEvent, ctx: &UploadContext) {
        self.on_event_at(ev, ctx, std::time::Instant::now());
    }

    pub fn on_event_at(&self, ev: &LiveEvent, ctx: &UploadContext, observed: std::time::Instant) {
        if ev.live {
            self.enqueue(Input::Event(ev.raw.clone(), Box::new(ctx.clone())), observed);
        }
    }

    /// Hands over a companion file the watcher read (Status.json, Market.json, …).
    pub fn on_companion(&self, c: &Companion, ctx: &UploadContext) {
        self.on_companion_at(c, ctx, std::time::Instant::now());
    }

    pub fn on_companion_at(&self, c: &Companion, ctx: &UploadContext, observed: std::time::Instant) {
        self.enqueue(Input::Companion(c.clone(), Box::new(ctx.clone())), observed);
    }

    fn enqueue(&self, input: Input, observed: std::time::Instant) {
        let _authority = self.shared.config.read();
        if self.shared.admit_since.lock().is_none_or(|since| observed >= since) {
            let _ = self.tx.send((self.shared.epoch.load(Ordering::Relaxed), input));
        }
    }

    /// Rebind only the affected authority. Pause preserves admitted work.
    pub fn set_config(&self, cfg: UplinkConfig) {
        // A new or changed Inara key: find out again who it belongs to.
        let inara_key = |c: &UplinkConfig| c.inara_credentials().map(|i| fingerprint(&[&i.api_key]));
        let new_key = inara_key(&cfg);
        let mut current = self.shared.config.write();
        if new_key != inara_key(&current) {
            *self.shared.inara_account.lock() = None;
            self.shared.inara_check.store(new_key.is_some(), Ordering::Relaxed);
            self.shared.inara_check_now.store(new_key.is_some(), Ordering::Relaxed);
        }
        if *current == cfg { return; }
        // Cancelling an in-flight operation cannot prove rejection. Reload claims as unknown.
        self.shared.eddn.queue.lock().cancel_claims();
        self.shared.edsm.queue.lock().cancel_claims();
        self.shared.inara.queue.lock().cancel_claims();
        self.shared.edastro.queue.lock().cancel_claims();
        {
            *self.shared.admit_since.lock() = Some(std::time::Instant::now());
            let identity=current.software()!=cfg.software();
            if identity || current.grants[0]!=cfg.grants[0] || current.eddn!=cfg.eddn || current.eddn_force_test()!=cfg.eddn_force_test(){self.shared.eddn.rebind(&cfg);}
            if identity || current.grants[1]!=cfg.grants[1] || current.edsm!=cfg.edsm{self.shared.edsm.rebind(&cfg);}
            if identity || current.grants[2]!=cfg.grants[2] || current.inara!=cfg.inara || current.inara_profile_consent!=cfg.inara_profile_consent{self.shared.inara.rebind(&cfg);}
            if identity || current.grants[3]!=cfg.grants[3] || current.edastro!=cfg.edastro{self.shared.edastro.rebind(&cfg);}
        }
        *current = cfg;
        self.shared.advance();
        drop(current);
        self.shared.wake_all();
    }

    pub fn config(&self) -> UplinkConfig {
        self.shared.config.read().clone()
    }

    pub fn held_reports(&self, owner:&str)->Vec<crate::HeldReport>{
        let s=&self.shared;
        let _authority=s.config.read();
        let epoch=s.epoch.load(Ordering::Relaxed);
        let mut rows=s.eddn.queue.lock().held("EDDN",epoch,owner);
        rows.extend(s.edsm.queue.lock().held("EDSM",epoch,owner));
        rows.extend(s.inara.queue.lock().held("Inara",epoch,owner));
        rows.extend(s.edastro.queue.lock().held("EDAstro",epoch,owner));
        rows
    }
    pub fn archived_reports(&self,owner:&str)->Vec<crate::HeldReport>{
        let s=&self.shared;
        let _authority=s.config.read();
        let epoch=s.epoch.load(Ordering::Relaxed);
        let mut rows=s.eddn.queue.lock().archives("EDDN",epoch,owner);
        rows.extend(s.edsm.queue.lock().archives("EDSM",epoch,owner));
        rows.extend(s.inara.queue.lock().archives("Inara",epoch,owner));
        rows.extend(s.edastro.queue.lock().archives("EDAstro",epoch,owner));
        rows
    }
    pub fn review_epoch(&self)->u64 { self.shared.epoch.load(Ordering::Relaxed) }
    pub fn retire_report(&self,owner:&str,row:&crate::HeldReport)->bool{
        let s=&self.shared;
        let _authority=s.config.read();
        let epoch=s.epoch.load(Ordering::Relaxed);
        macro_rules! close { ($lane:ident)=>{{
            let mut queue=s.$lane.queue.lock();
            if row.archived {queue.close_archive(row,epoch,owner)}
            else {queue.retire(row,epoch,owner,&mut s.$lane.ledger.lock())}
        }} }
        match row.service {"EDDN"=>close!(eddn),"EDSM"=>close!(edsm),"Inara"=>close!(inara),"EDAstro"=>close!(edastro),_=>false}
    }

    pub fn receipts(&self, service: &str, commander: &str, at: Option<i64>) -> Vec<String> {
        let _authority=self.shared.config.read();
        let ledger = match service {
            "EDDN" => &self.shared.eddn.ledger,
            "EDSM" => &self.shared.edsm.ledger,
            "EDAstro" => &self.shared.edastro.ledger,
            "Inara" => &self.shared.inara.ledger,
            _ => return Vec::new(),
        }
        .lock();
        let mut lines = ledger.lines(commander, at);
        if ledger.degraded {
            lines.insert(0, "Receipt persistence incomplete".into());
        }
        lines
    }

    pub fn status(&self) -> UplinkStatus {
        let s = &self.shared;
        let cfg = s.config.read();
        UplinkStatus {
            eddn: s.eddn.status(cfg.eddn_enabled()),
            edsm: ServiceStatus {
                rules_checked: s.edsm_discard.read().fetched,
                ..s.edsm.status(cfg.edsm_enabled())
            },
            inara: ServiceStatus {
                account: s.inara_account.lock().clone(),
                checking: cfg.inara_enabled() && s.inara_check.load(Ordering::Relaxed),
                ..s.inara.status(cfg.inara_enabled())
            },
            edastro: ServiceStatus {
                rules_checked: s.edastro_accepting.read().fetched,
                ..s.edastro.status(cfg.edastro_enabled())
            },
        }
    }

    /// Asks Inara again who the key belongs to (answer in [`Uplink::status`]).
    pub fn check_inara(&self) {
        let config = self.shared.config.read();
        if config.inara_enabled() {
            self.shared.inara_check.store(true, Ordering::Relaxed);
            self.shared.inara_check_now.store(true, Ordering::Relaxed);
            self.shared.inara.wake();
        }
    }

    /// Brings the Inara profile up to date from the current game session: journal lines from the
    /// session's start (`Fileheader`/`LoadGame`) to now. Only the events that describe the
    /// commander as they are now are sent (`inara::STATE_EVENTS`: credits, ranks, reputation,
    /// ship, loadout, materials, cargo, location, …), so repeating it is harmless, and nothing done
    /// earlier in the session goes out (a mission handed in before sync was switched on, or while
    /// it was paused); nothing goes to EDDN, EDSM or EDAstro.
    pub fn sync_inara_profile(&self, session: Vec<RawEvent>, ctx: &UploadContext) {
        let config = self.shared.config.read();
        let key = config.inara_snapshot_key().map(|key| fingerprint(&[key]));
        if let Some(key) = key {
            let epoch = self.shared.epoch.load(Ordering::Relaxed);
            let _ = self.tx.send((epoch, Input::InaraSnapshot(session, Box::new(ctx.clone()), key)));
        }
    }

    /// Closes pending batches and sends everything queued as soon as each service's rate
    /// limit allows (e.g. when the game shuts down or the app exits).
    pub fn flush(&self) {
        self.enqueue(Input::Flush, std::time::Instant::now());
    }
}

impl Drop for Uplink {
    fn drop(&mut self) {
        let _ = self.tx.send((0, Input::Stop));
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
        let _authority = self.shared.config.write();
        self.shared.shutdown.store(true, Ordering::Relaxed);
        self.shared.advance();
        self.shared.wake_all();
    }
}

// ---------------------------------------------------------------------------------------------
// Processing thread
// ---------------------------------------------------------------------------------------------

/// An EDSM stub event waiting for its companion file.
struct PendingStub {
    kind: CompanionKind,
    ts: Timestamp,
    item: EdsmItem,
    ctx: UploadContext,
}

struct Processor {
    shared: Arc<Shared>,
    cfg: UplinkConfig,
    scope_since: Option<std::time::Instant>,
    source: u64,
    session: Session,
    eddn: EddnBuilder,
    inara: InaraMapper,
    stub: Option<PendingStub>,
    /// The most recent context from the app (used when flushing).
    last_ctx: UploadContext,
    bindings: Bindings,
    /// EDDN station data (market, outfitting, shipyard) held until the commander undocks, so the
    /// pause button still keeps a market private that was opened a moment ago.
    held: Vec<EddnMessage>,
}

fn eddn_options(cfg: &UplinkConfig) -> EddnOptions {
    EddnOptions {
        software_name: cfg.software().to_string(),
        software_version: cfg.version().to_string(),
        force_test: cfg.eddn_force_test(),
        outfitting_v3: false,
    }
}

fn is_live(ts: Timestamp, now: Timestamp) -> bool {
    now.0 - ts.0 <= MAX_EVENT_AGE_SECS && ts.0 - now.0 <= 300
}

impl Processor {
    fn new(shared: Arc<Shared>, cfg: UplinkConfig) -> Self {
        Processor {
            eddn: EddnBuilder::new(eddn_options(&cfg)),
            bindings: Bindings::load(shared.dir.as_deref()),
            shared,
            cfg,
            scope_since: None,
            source: 0,
            session: Session::new(),
            inara: InaraMapper::new(),
            stub: None,
            last_ctx: UploadContext::default(),
            held: Vec::new(),
        }
    }

    /// Commander binding check for Inara (see [`Bindings`]).
    fn bound(&mut self, fp: u64, cmdr: &str, counters: &Counters) -> bool {
        match self.bindings.allow(format!("inara:{fp:016x}"), cmdr, self.shared.dir.as_deref()) {
            Ok(()) => true,
            Err(owner) => {
                counters.error(if owner.is_empty() { "Commander binding storage unavailable" } else { "Commander mismatch for these credentials" });
                false
            }
        }
    }

    fn run(mut self, rx: Receiver<(u64, Input)>) {
        let shared = self.shared.clone();
        for (epoch, input) in rx {
            if matches!(input, Input::Stop) {
                break;
            }
            let config = shared.config.read();
            if !shared.active_epoch(epoch) { continue; }
            self.update_scope(&config);
            // Never let one malformed input kill the uplink.
            let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.handle(input)));
            if res.is_err() {
                tracing::error!("uplink: internal error while processing an event (skipped)");
            }
        }
        let config = shared.config.read();
        self.update_scope(&config);
        self.release_stub();
    }

    fn update_scope(&mut self, cfg: &UplinkConfig) {
        let since = *self.shared.admit_since.lock();
        if self.scope_since == since { return; }
        self.scope_since = since;
        let source = self.shared.source.load(Ordering::Relaxed);
        if self.source != source {
            self.source = source;
            self.session = Session::new();
            self.last_ctx = UploadContext::default();
        }
        self.cfg = cfg.clone();
        self.eddn = EddnBuilder::new(eddn_options(cfg));
        self.inara = InaraMapper::new();
        self.stub = None;
        self.held.clear();
    }

    fn handle(&mut self, input: Input) {
        match input {
            Input::Event(raw, ctx) => {
                self.on_event(&raw, &ctx);
                self.last_ctx = *ctx;
            }
            Input::Companion(c, ctx) => {
                self.on_companion(&c, &ctx);
                self.last_ctx = *ctx;
            }
            Input::InaraSnapshot(events, ctx, key) => self.inara_snapshot(&events, &ctx, key),
            Input::Flush => {
                self.release_stub();
                let now = Timestamp::now();
                self.release_held(now);
                let msgs = self.eddn.flush(&self.session, &self.last_ctx);
                self.queue_eddn(msgs, now);
                for f in [&self.shared.eddn.flush, &self.shared.edsm.flush, &self.shared.inara.flush, &self.shared.edastro.flush] {
                    f.store(true, Ordering::Relaxed);
                }
                self.shared.wake_all();
            }
            Input::Stop => {}
        }
    }

    /// Common gate for EDSM/Inara/EDAstro: live, not beta, Live galaxy, not crew/CQC/Operation.
    fn journal_sync_allowed(&self, ctx: &UploadContext, ev: Option<&Obj>, live: bool) -> bool {
        live && self.session.blocked(ev).is_none() && !self.session.is_beta(ctx) && self.session.is_live_galaxy(ctx)
    }

    fn on_event(&mut self, raw: &RawEvent, ctx: &UploadContext) {
        // The companion of a pending stub would have been the very next input.
        self.release_stub();
        let Some(ev) = parse_object(&raw.line) else {
            tracing::debug!(event = %raw.name, "uplink: skipping a journal line that is not valid JSON");
            return;
        };
        let name: &str = &raw.name;
        let now = Timestamp::now();
        let live = is_live(raw.ts, now);

        // The docking that produced the held station data is over (or never happened here).
        if matches!(name, "Undocked" | "Docked" | "Location" | "FSDJump" | "Died" | "Shutdown") {
            self.release_held(now);
        }
        let msgs = self.eddn.on_event(&mut self.session, ctx, name, &ev, self.cfg.eddn_enabled() && live);
        if self.cfg.eddn_enabled()
            && !msgs.iter().any(|m| m.event_time == raw.ts)
            && let Some(owner) = self.session.cmdr(ctx)
        {
            self.shared.eddn.ledger.lock().record(
                Key::new(
                    owner,
                    raw.ts,
                    &Value::Object(ev.clone()),
                    self.cfg.eddn_force_test() || self.session.is_beta(ctx) || !self.session.is_live_galaxy(ctx),
                ),
                if live { "skipped / filtered or buffered" } else { "skipped age" },
                None,
            );
        }
        self.queue_eddn(msgs, now);

        let allowed = self.journal_sync_allowed(ctx, Some(&ev), live);
        let cmdr = self.session.cmdr(ctx).map(str::to_string);
        let (game_version, game_build) = {
            let (v, b) = self.session.game_version(ctx);
            (v.to_string(), b.to_string())
        };

        // Inara: the mapper tracks state from every event.
        let inara_events = self.inara.on_event(name, &ev, &self.session, ctx);
        if allowed && !inara_events.is_empty() {
            self.queue_inara(inara_events, ctx, now, None);
        }

        // Record filtered input without storing journal text.
        if let Some(owner) = cmdr.as_ref() {
            if let Some(creds) = self.cfg.edsm_sending()
                && (!allowed
                    || !creds.journal_commander().eq_ignore_ascii_case(owner.trim())
                    || { let list = self.shared.edsm_discard.read(); list.is_fresh() && edsm::is_discarded(&list.set, name) })
            {
                self.shared.edsm.ledger.lock().record(
                    Key::new(owner, raw.ts, &Value::Object(ev.clone()), false),
                    "skipped scope or discard",
                    None,
                );
            }
            if self.cfg.edastro_enabled() && (!allowed || edastro::whitelist(name).is_none()) {
                self.shared.edastro.ledger.lock().record(
                    Key::new(owner, raw.ts, &Value::Object(ev.clone()), false),
                    "skipped scope or whitelist",
                    None,
                );
            }
        }
        // EDSM
        let shared = self.shared.clone();
        if allowed
            && let (Some(creds), Some(cmdr)) = (self.cfg.edsm_sending().cloned(), cmdr.as_ref())
            && { let list = shared.edsm_discard.read(); !list.is_fresh() || !edsm::is_discarded(&list.set, name) }
        {
            if game_build.trim().is_empty() {
                shared.edsm.counters.error("EDSM requires a live game build");
            } else if !creds.journal_commander().eq_ignore_ascii_case(cmdr.trim()) {
                shared.edsm.counters.error("EDSM configured in-game commander mismatch");
            } else {
                let item = EdsmItem {
                    cmdr: cmdr.clone(),
                    game_version: game_version.clone(),
                    game_build: game_build.clone(),
                    cred: fingerprint(&[&creds.commander_name, &creds.api_key]),
                    event: name.to_string(),
                    event_time: raw.ts,
                    queued_at: now,
                    urgent: edsm::URGENT_EVENTS.contains(&name),
                    json: Value::Object(edsm::with_transient_fields(&ev, ctx)).to_string(),
                };
                match edsm::stub_companion(name, &ev) {
                    Some(kind) => self.stub = Some(PendingStub { kind, ts: raw.ts, item, ctx: ctx.clone() }),
                    None => {
                        self.shared.edsm.push(item);
                        self.shared.edsm.wake();
                    }
                }
            }
        }

        // EDAstro
        if allowed
            && self.cfg.edastro_enabled()
            && let Some(cmdr) = cmdr
            && let Some(event) = edastro::filter_event(name, &ev)
        {
            let mut system = self.session.location(ctx).map(|l| l.system_name).unwrap_or_else(|| ctx.system_name.clone());
            if matches!(name, "ScanOrganic" | "Docked") {
                if let Some(name) = event["StarSystem"].as_str() {
                    system = name.to_owned();
                } else if self.session.location(ctx).is_none_or(|l| Some(l.system_address) != event["SystemAddress"].as_u64()) {
                    system.clear();
                }
            }
            self.shared.edastro.push(EdastroItem {
                cmdr,
                system,
                odyssey: self.session.expansions(ctx).1,
                event,
                event_time: raw.ts,
                queued_at: now,
            });
            self.shared.edastro.wake();
        }
    }

    fn on_companion(&mut self, c: &Companion, ctx: &UploadContext) {
        let now = Timestamp::now();
        // Status and other unrelated sidecars can arrive between the journal
        // stub and its inventory. They cannot complete or consume that stub.
        if self.stub.as_ref().is_some_and(|s| c.kind() == s.kind)
            && let Some(stub) = self.stub.take()
        {
            let mut item = stub.item;
            if ctx.fid == stub.ctx.fid && ctx.cmdr == stub.ctx.cmdr
                && c.timestamp().0.abs_diff(stub.ts.0) <= 2
                && let Some(mut file) = companion_text(c).and_then(parse_object)
                && file.get("event").and_then(Value::as_str) == Some(item.event.as_str())
            {
                // EDMC sends the companion file in place of the stub event.
                file.insert("timestamp".into(), json!(stub.ts.to_iso()));
                item.json = Value::Object(edsm::with_transient_fields(&file, &stub.ctx)).to_string();
            }
            self.shared.edsm.push(item);
            self.shared.edsm.wake();
        }

        let msgs = self.eddn.on_companion(&mut self.session, ctx, c, self.cfg.eddn_enabled());
        self.queue_eddn(msgs, now);

        let inara_events = self.inara.on_companion(c);
        if !inara_events.is_empty() && self.journal_sync_allowed(ctx, None, true) {
            self.queue_inara(inara_events, ctx, now, None);
        }
    }

    fn release_stub(&mut self) {
        if let Some(stub) = self.stub.take() {
            self.shared.edsm.push(stub.item);
            self.shared.edsm.wake();
        }
    }

    fn queue_eddn(&mut self, msgs: Vec<EddnMessage>, now: Timestamp) {
        self.queue_eddn_inner(msgs, now, true);
    }

    fn queue_eddn_inner(&mut self, msgs: Vec<EddnMessage>, now: Timestamp, hold: bool) {
        if msgs.is_empty() {
            return;
        }
        for m in msgs {
            if !is_live(m.event_time, now) {
                continue;
            }
            if hold && m.schema.is_station_data() {
                self.held.push(m);
                continue;
            }
            let ttl = if m.schema.is_station_data() { EDDN_STATION_TTL_SECS } else { EDDN_TTL_SECS };
            let expires = Timestamp(m.event_time.0 + ttl);
            if expires <= now {
                continue;
            }
            self.shared.eddn.push(EddnItem { schema: m.schema, json: m.to_json(), event_time: m.event_time, queued_at: now, expires, attempts: 0 });
        }
        self.shared.eddn.wake();
    }

    /// Queues the held station data (it was dropped instead if EDDN was paused or turned off).
    fn release_held(&mut self, now: Timestamp) {
        let held = std::mem::take(&mut self.held);
        self.queue_eddn_inner(held, now, false);
    }

    /// Replays the current session through a fresh mapper and queues its state events
    /// (`inara::is_state`): the commander's present state, sent at once. Past activity is left
    /// out, the "add" events and the "set" events that record something done (missions handed in,
    /// failed or abandoned, ship transfers) alike.
    fn inara_snapshot(&mut self, events: &[RawEvent], ctx: &UploadContext, key: u64) {
        if self.cfg.inara_snapshot_key().is_none_or(|configured| fingerprint(&[configured]) != key) {
            return;
        }
        let mut session = Session::new();
        let mut mapper = InaraMapper::new();
        let mut out: Vec<InaraEvent> = Vec::new();
        for raw in events {
            let Some(ev) = parse_object(&raw.line) else { continue };
            session.apply(&raw.name, &ev);
            out.extend(mapper.on_event(&raw.name, &ev, &session, ctx).into_iter().filter(|e| inara::is_state(&e.name)));
        }
        // The same rules as live syncing: Live galaxy only, no beta, not as someone's crew.
        if out.is_empty() || session.is_beta(ctx) || !session.is_live_galaxy(ctx) || session.blocked(None).is_some() {
            return;
        }
        // The current epoch may have retired the live LoadGame while keeping its Fileheader.
        // Attribute the snapshot using its replay, and require it to match the verified context.
        if ctx.fid.is_empty() || session.fid(ctx) != Some(ctx.fid.as_str())
            || !session.cmdr(ctx).is_some_and(|cmdr| cmdr.eq_ignore_ascii_case(&ctx.cmdr))
        {
            return;
        }
        self.queue_inara(out, ctx, Timestamp::now(), Some(&session));
        self.shared.inara.flush.store(true, Ordering::Relaxed);
        self.shared.inara.wake();
    }

    fn queue_inara(&mut self, events: Vec<InaraEvent>, ctx: &UploadContext, now: Timestamp, replay: Option<&Session>) {
        let session = replay.unwrap_or(&self.session);
        let (Some(creds), Some(cmdr)) = (self.cfg.inara_sending().cloned(), session.cmdr(ctx).map(str::to_string)) else {
            return;
        };
        let fid = session.fid(ctx).unwrap_or_default().to_string();
        let key = fingerprint(&[&creds.api_key]);
        let shared = self.shared.clone();
        if !self.bound(key, &cmdr, &shared.inara.counters) {
            return;
        }
        let cmdr = cmdr.as_str();
        {
            let mut q = self.shared.inara.queue.lock();
            for e in events {
                let event_time = Timestamp::parse(&e.timestamp).unwrap_or(now);
                let item = InaraItem { cmdr: cmdr.to_string(), fid: fid.clone(), key, event:e, event_time, queued_at:now };
                let token=serde_json::to_string(&item.key()).unwrap();
                if q.known(&token) || self.shared.inara.ledger.lock().acknowledged(&item.key()) {continue;}
                let receipt=item.key();
                let coalesce=item.event.coalesce_key();
                let replaced=if let Some(k)=coalesce {
                    q.replace_pending(item,&token,|it|it.cmdr==cmdr && it.key==key && it.event.coalesce_key().as_deref()==Some(k.as_str()))
                } else {q.admit(item,Some(&token)).then(Vec::new)};
                if let Some(retired)=replaced {
                    let mut ledger=self.shared.inara.ledger.lock();
                    for old in retired {ledger.record(old.key(),"superseded",None);}
                    ledger.record(receipt,"queued",None);
                }
                else{self.shared.inara.counters.failed(1,"Queue full or storage failure. Event not admitted");}
            }
        }
        self.shared.inara.wake();
    }
}

fn companion_text(c: &Companion) -> Option<&str> {
    match c {
        Companion::Cargo(_, raw)
        | Companion::ShipLocker(_, raw)
        | Companion::Backpack(_, raw)
        | Companion::FCMaterials(_, raw)
        | Companion::Market(_, raw)
        | Companion::Outfitting(_, raw)
        | Companion::Shipyard(_, raw)
        | Companion::NavRoute(_, raw)
        | Companion::ModulesInfo(_, raw) => Some(raw),
        Companion::Status(_) => None,
    }
}

// ---------------------------------------------------------------------------------------------
// Sender helpers
// ---------------------------------------------------------------------------------------------

/// Waits for a wake-up or the timeout, whichever comes first.
async fn idle(notify: &Notify, dur: Duration) {
    let _ = tokio::time::timeout(dur.max(Duration::from_millis(50)), notify.notified()).await;
}

/// Exponential backoff with up to +10 % jitter: `steps[level]` units (the last step repeats).
fn backoff(steps: &[u64], level: u32) -> Duration {
    let base = steps.get(level as usize).or(steps.last()).copied().unwrap_or(60);
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.subsec_nanos()).unwrap_or(0);
    let jitter = u64::from(nanos) % (base / 10 + 1);
    timing().backoff_unit * u32::try_from(base + jitter).unwrap_or(u32::MAX)
}

/// State shared by every sender loop: pauses, stops and backoff.
struct Gate {
    pause_until: Option<Instant>,
    stopped_at_epoch: Option<u64>,
    level: u32,
}

impl Gate {
    fn new() -> Self {
        Gate { pause_until: None, stopped_at_epoch: None, level: 0 }
    }

    /// Returns how long to wait before doing anything (None = go ahead).
    fn wait(&mut self, epoch: u64, counters: &Counters) -> Option<Duration> {
        if let Some(e) = self.stopped_at_epoch {
            if e == epoch {
                return Some(Duration::from_secs(3600));
            }
            self.stopped_at_epoch = None;
            self.pause_until = None;
            self.level = 0;
            counters.set_paused(None);
        }
        if let Some(t) = self.pause_until {
            let now = Instant::now();
            if t > now {
                return Some(t - now);
            }
            self.pause_until = None;
            counters.set_paused(None);
        }
        None
    }

    fn stop(&mut self, epoch: u64, counters: &Counters, reason: String) {
        tracing::warn!(%reason, "uplink: service stopped until the settings change");
        counters.error(reason.clone());
        counters.set_paused(Some(format!("{reason} (paused until the settings change)")));
        self.stopped_at_epoch = Some(epoch);
    }

    fn pause(&mut self, d: Duration, counters: &Counters, reason: String) {
        tracing::info!(%reason, secs = d.as_secs(), "uplink: pausing");
        counters.error(reason.clone());
        counters.set_paused(Some(format!("{reason}; retrying in {} s", d.as_secs())));
        self.pause_until = Some(Instant::now() + d);
    }

    fn retry(&mut self, steps: &[u64], counters: &Counters, reason: String) {
        let d = backoff(steps, self.level);
        self.level = self.level.saturating_add(1);
        self.pause(d, counters, reason);
    }

    fn remaining(&self)->Duration{self.pause_until.map_or(Duration::ZERO,|t|t.saturating_duration_since(Instant::now()))}
    fn success(&mut self) {
        self.level = 0;
    }
}

/// Refreshes a server-provided event list (once, then every 6 h; 10 min after a failure).
async fn refresh_list(shared: &Shared, epoch: u64, list: &RwLock<EventList>, url: &str, cache_file: &str) {
    {
        let l = list.read();
        let recently_tried = l.last_attempt.is_some_and(|t| t.elapsed() < timing().list_retry);
        if l.is_fresh() || recently_tried {
            return;
        }
    }
    list.write().last_attempt = Some(Instant::now());
    let Some(res) = shared.send(epoch, HttpRequest::get(url, Duration::from_secs(20))).await else { return };
    let _authority = shared.config.read();
    if !shared.active_epoch(epoch) { return; }
    let events: Option<Vec<String>> = match res {
        Ok(r) if r.is_success() => serde_json::from_str::<Vec<String>>(&r.body).ok()
            .filter(|v| !v.is_empty()),
        Ok(r) => {
            tracing::debug!(url, status = r.status, "uplink: list fetch failed");
            None
        }
        Err(_) => {
            tracing::debug!(url, "uplink: list fetch failed");
            None
        }
    };
    if let Some(events) = events.filter(|names| !names.is_empty() && names.iter().all(|n| !n.trim().is_empty())) {
        let now = Timestamp::now();
        if let Some(path) = shared.list_cache_path(cache_file)
            && let Ok(text) = serde_json::to_string(&ListCache { fetched: now, events: events.clone() })
        {
            let _ = std::fs::write(path, text);
        }
        let mut l = list.write();
        l.set = Arc::new(events.into_iter().collect());
        l.fetched = Some(now);
    }
}

// ---------------------------------------------------------------------------------------------
// Only individual, correlated results may advance provider counters.

#[derive(Default)]
struct ReceiptCounts {
    accepted: u64,
    rejected: u64,
    unknown: u64,
}

impl ReceiptCounts {
    fn observe(&mut self, raw: Option<i64>, classify: fn(u16) -> Disposition) -> (&'static str, Option<u16>) {
        let code = raw.filter(|c| (100..=599).contains(c)).map(|c| c as u16);
        let state = match code.map(classify) {
            Some(Disposition::Accepted) => {
                self.accepted += 1;
                "accepted"
            }
            Some(Disposition::Rejected) => {
                self.rejected += 1;
                "rejected"
            }
            Some(Disposition::Other(label)) => label,
            Some(Disposition::Unknown) | None => {
                self.unknown += 1;
                if code.is_some() { "unknown" } else { "individual unknown" }
            }
        };
        (state, code)
    }

    fn apply(self, counters: &Counters, provider: &str) {
        if self.accepted > 0 {
            counters.sent(self.accepted);
        }
        if self.rejected + self.unknown > 0 {
            let detail = format!("{provider}: {} rejected, {} unconfirmed", self.rejected, self.unknown);
            if self.rejected > 0 {
                counters.failed(self.rejected, detail);
            } else {
                counters.error(detail);
            }
        }
    }
}

async fn run_eddn(shared: Arc<Shared>) {
    let svc = &shared.eddn;
    let mut gate = Gate::new();
    let mut forbidden = 0u32;
    while !shared.stopping() {
        let (enabled, epoch) = {
            let config = shared.config.read();
            (config.eddn_enabled(), shared.epoch.load(Ordering::Relaxed))
        };
        if !enabled {
            idle(&svc.notify, Duration::from_secs(300)).await;
            continue;
        }
        if let Some(d) = gate.wait(epoch, &svc.counters).or_else(||svc.delay()) {
            idle(&svc.notify, d).await;
            continue;
        }
        let now = Timestamp::now();
        let next = {
            let _authority = shared.config.read();
            if !shared.active_epoch(epoch) { continue; }
            let mut q = svc.queue.lock();
            let expired = q.retain("dropped expired", |it| it.expires > now && is_live(it.event_time, now));
            for it in &expired {
                svc.ledger.lock().record(it.key(), "dropped expired", None);
            }
            if !expired.is_empty() {
                svc.counters.failed(expired.len() as u64, "expired before it could be sent");
            }
            q.front().map(|e| (e.id, e.item.clone()))
        };
        let Some((id, item)) = next else {
            svc.flush.store(false, Ordering::Relaxed);
            idle(&svc.notify, Duration::from_secs(300)).await;
            continue;
        };
        let body = match gzip(item.json.as_bytes()) {
            Ok(b) if b.len() < EDDN_MAX_BODY => b,
            _ => {
                svc.oversize(&shared,epoch,id);
                continue;
            }
        };
        let req = HttpRequest::post(eddn::UPLOAD_URL, body, Duration::from_secs(10))
            .header("Content-Type", "application/json")
            .header("Content-Encoding", "gzip");
        let ids=[id];
        if !svc.claim(&shared,epoch,&ids){continue;}
        let Some(res) = shared.send(epoch, req).await else { continue };
        {
            let _authority = shared.config.read();
            if !shared.active_epoch(epoch) { continue; }
            if res.is_err(){svc.unknown(&ids);gate.retry(&EDDN_BACKOFF, &svc.counters, "Delivery unknown. Pausing new sends.".into());continue;}
            match res {
                Ok(resp) if resp.is_success() => {
                    if !svc.batch(&ids,"gateway accepted",Some(resp.status),false){continue;}
                    svc.counters.sent(1);
                    gate.success();
                    forbidden = 0;
                }
                Ok(resp) if matches!(resp.status, 400 | 403 | 413 | 426) => {
                    // Never retried (400/403/426), 413 dropped: a bad message must not block the queue.
                    if !svc.batch(&ids,"rejected",Some(resp.status),false){continue;}
                    let reason = format!("EDDN rejected a {} message: HTTP {}", item.schema.path(), resp.status);
                    tracing::warn!(%reason);
                    svc.counters.failed(1, reason);
                    if resp.status == 403 {
                        forbidden += 1;
                        if forbidden >= 3 {
                            // Probably a block of this software: stop instead of hammering the gateway.
                            forbidden = 0;
                            gate.stop(epoch, &svc.counters, "EDDN refuses uploads from Praetorium (HTTP 403)".into());
                        }
                    }
                }
                other => {
                    let reason = match other {
                        Ok(resp) => format!("EDDN: HTTP {}", resp.status),
                        Err(_) => "Transport failure".into(),
                    };
                    let attempts = item.attempts + 1;
                    if attempts >= EDDN_MAX_ATTEMPTS {
                        if !svc.batch(&ids,"dropped retries",None,false){continue;}
                        svc.counters.failed(1, format!("{reason} (gave up after {attempts} attempts)"));
                    } else {
                        svc.ledger.lock().record(item.key(),"retry",None);
                        svc.queue.lock().update(id, |it| it.attempts = attempts);
                    }
                    gate.retry(&EDDN_BACKOFF, &svc.counters, reason);
                    if attempts < EDDN_MAX_ATTEMPTS { svc.retry(&ids,gate.remaining()); }
                }
            }
        }
        // One request at a time, at most ~2 per second.
        tokio::time::sleep(timing().eddn_spacing).await;
    }
}

// ---------------------------------------------------------------------------------------------
// EDSM sender
// ---------------------------------------------------------------------------------------------

async fn run_edsm(shared: Arc<Shared>) {
    let svc = &shared.edsm;
    let mut gate = Gate::new();
    let mut last_post: Option<Instant> = None;
    while !shared.stopping() {
        let (creds, software, version, epoch) = {
            let c = shared.config.read();
            (c.edsm_sending().cloned(), c.software().to_string(), c.version().to_string(), shared.epoch.load(Ordering::Relaxed))
        };
        let Some(creds) = creds else {
            idle(&svc.notify, Duration::from_secs(300)).await;
            continue;
        };
        if let Some(d) = gate.wait(epoch, &svc.counters).or_else(||svc.delay()) {
            idle(&svc.notify, d).await;
            continue;
        }
        if svc.queue.lock().is_empty() {
            svc.flush.store(false, Ordering::Relaxed);
            idle(&svc.notify, Duration::from_secs(300)).await;
            continue;
        }
        refresh_list(&shared, epoch, &shared.edsm_discard, edsm::DISCARD_URL, "edsm-discard.json").await;
        let discard = {
            let list = shared.edsm_discard.read();
            if !list.is_fresh() {
                gate.pause(timing().list_retry, &svc.counters, "EDSM discard list unavailable. Queue retained.".into());
                continue;
            }
            list.set.clone()
        };
        let fp = fingerprint(&[&creds.commander_name, &creds.api_key]);
        let now = Timestamp::now();
        let batch: Vec<(u64, EdsmItem)> = {
            let _authority = shared.config.read();
            if !shared.active_epoch(epoch) { continue; }
            let mut q = svc.queue.lock();
            let removed = q.retain("dropped scope, age or filter", |it| {
                it.cred == fp
                    && creds.journal_commander().eq_ignore_ascii_case(it.cmdr.trim())
                    && !edsm::is_discarded(&discard, &it.event)
                    && now.0 - it.queued_at.0 < EDSM_TTL_SECS
            });
            for it in &removed {
                svc.ledger.lock().record(it.key(), "dropped scope, age or filter", None);
            }
            let expired = removed.iter().filter(|it| it.cred == fp && now.0 - it.queued_at.0 >= EDSM_TTL_SECS).count();
            if expired > 0 {
                svc.counters.failed(expired as u64, "expired before it could be sent");
            }
            let mut batch = Vec::new();
            if let Some(first) = q.front() {
                let key = first.item.batch_key();
                let key = (key.0.to_string(), key.1.to_string(), key.2.to_string(), key.3);
                for e in q.iter() {
                    let k = e.item.batch_key();
                    if (k.0, k.1, k.2, k.3) != (key.0.as_str(), key.1.as_str(), key.2.as_str(), key.3) || batch.len() >= EDSM_MAX_BATCH {
                        break;
                    }
                    batch.push((e.id, e.item.clone()));
                }
            }
            batch
        };
        let Some((_, first)) = batch.first() else { continue };
        let quiet_for = now.0 - batch.iter().map(|(_, i)| i.queued_at.0).max().unwrap_or(now.0);
        let ready = svc.flush.load(Ordering::Relaxed)
            || batch.iter().any(|(_, i)| i.urgent)
            || batch.len() >= EDSM_MAX_BATCH
            || quiet_for >= timing().edsm_quiet_secs
            || now.0 - first.queued_at.0 >= timing().edsm_max_wait_secs;
        if !ready {
            idle(&svc.notify, Duration::from_secs((timing().edsm_quiet_secs - quiet_for).clamp(1, 60) as u64)).await;
            continue;
        }
        if let Some(t) = last_post
            && t.elapsed() < timing().edsm_min_gap
        {
            tokio::time::sleep(timing().edsm_min_gap - t.elapsed()).await;
            continue;
        }
        let message = format!("[{}]", batch.iter().map(|(_, i)| i.json.as_str()).collect::<Vec<_>>().join(","));
        let body = form_urlencode(&[
            ("commanderName", creds.commander_name.trim()),
            ("apiKey", creds.api_key.trim()),
            ("fromSoftware", &software),
            ("fromSoftwareVersion", &version),
            ("fromGameVersion", &first.game_version),
            ("fromGameBuild", &first.game_build),
            ("message", &message),
        ]);
        let req = HttpRequest::post(edsm::JOURNAL_URL, body.into_bytes(), Duration::from_secs(30))
            .header("Content-Type", "application/x-www-form-urlencoded; charset=UTF-8");
        last_post = Some(Instant::now());
        let ids: Vec<u64> = batch.iter().map(|(id, _)| *id).collect();
        if !svc.claim(&shared,epoch,&ids){continue;}
        let Some(res) = shared.send(epoch, req).await else { continue };
        let _authority = shared.config.read();
        if !shared.active_epoch(epoch) { continue; }
        match res {
            Err(_) => svc.unknown(&ids),
            Ok(resp) => {
                let now = Timestamp::now();
                let limit = edsm::rate_limit_wait(&resp, now);
                match edsm::classify_response(&resp, now) {
                    EdsmOutcome::Done(envelope, codes) => {
                        let mut receipts = ReceiptCounts::default();
                        let mut decisions=Vec::new();
                        for (i, (id, _)) in batch.iter().enumerate() {
                            let code = if envelope == 100 && codes.len() == batch.len() { codes[i] } else { None };
                            let (state, code) = receipts.observe(code, edsm::disposition);
                            let state = if envelope == 500 { "batch deferred / individual unknown" } else { state };
                            decisions.push(Decision{id:*id,state,code,hold:state.contains("unknown") || state.contains("unconfirmed")});
                        }
                        if !svc.finish(&decisions,true){continue;}
                        gate.success();
                        receipts.apply(&svc.counters, "EDSM");
                        if let Some(w) = limit {
                            gate.pause(Duration::from_secs(w), &svc.counters, "EDSM rate limit reached".into());
                        }
                    }
                    EdsmOutcome::BadCredentials(_) | EdsmOutcome::SoftwareRejected(_) => {
                        for (_, it) in &batch {
                            svc.ledger.lock().record(it.key(), "suspended authorization", None);
                        }
                        svc.retry(&ids,Duration::ZERO);gate.stop(epoch, &svc.counters, "EDSM authorization refused".into());
                    }
                    EdsmOutcome::BadBatch(_) => {
                        if !svc.batch(&ids,"rejected batch",None,false){continue;}
                        svc.counters.failed(ids.len() as u64, "EDSM rejected batch");
                    }
                    EdsmOutcome::RateLimited(secs) => {svc.retry(&ids,Duration::from_secs(secs));gate.pause(Duration::from_secs(secs), &svc.counters, "EDSM rate limit reached".into())},
                    EdsmOutcome::Retry(_) if resp.is_success() => svc.unknown(&ids),
                    EdsmOutcome::Retry(_) => {gate.retry(&EDSM_BACKOFF, &svc.counters, "EDSM temporary failure".into());svc.retry(&ids,gate.remaining());},
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Inara sender
// ---------------------------------------------------------------------------------------------

fn inara_header(software: &str, version: &str, key: &str) -> serde_json::Map<String, Value> {
    serde_json::Map::from_iter([
        ("appName".into(), json!(software)),
        ("appVersion".into(), json!(version)),
        ("APIkey".into(), json!(key.trim())),
        ("isBeingDeveloped".into(), json!(is_prerelease(version))),
    ])
}

async fn run_inara(shared: Arc<Shared>) {
    let svc = &shared.inara;
    let mut gate = Gate::new();
    // Pacing survives restarts: an app restart must not exceed Inara's limit or end a lock-out.
    let mut pacing = InaraPacing::load(&shared);
    let wall_now = Timestamp::now();
    let mut last_post: Option<Instant> = pacing.last_post.and_then(|t| {
        let ago = u64::try_from(wall_now.0 - t.0).ok()?;
        Instant::now().checked_sub(Duration::from_secs(ago))
    });
    if let Some(until) = pacing.locked_until
        && let Ok(left) = u64::try_from(until.0 - wall_now.0)
        && left > 0
    {
        gate.pause(Duration::from_secs(left), &svc.counters, "Inara rate limit (from a previous run)".into());
    }
    while !shared.stopping() {
        let (creds, software, version, epoch) = {
            let c = shared.config.read();
            (c.inara_sending().cloned(), c.software().to_string(), c.version().to_string(), shared.epoch.load(Ordering::Relaxed))
        };
        let Some(creds) = creds else {
            idle(&svc.notify, Duration::from_secs(300)).await;
            continue;
        };
        if let Some(d) = gate.wait(epoch, &svc.counters).or_else(||svc.delay()) {
            idle(&svc.notify, d).await;
            continue;
        }
        // "Who is this key?": normally asked inside the next batch (no extra request); on its own
        // only right after the key was entered or changed and nothing else is waiting.
        if shared.inara_check_now.load(Ordering::Relaxed) && svc.queue.lock().is_empty() {
            if let Some(t) = last_post
                && t.elapsed() < timing().inara_min_gap
            {
                // Still due after the wait ("Check again" right after another request).
                tokio::time::sleep(timing().inara_min_gap - t.elapsed()).await;
                continue;
            }
            let header = inara_header(&software, &version, &creds.api_key);
            let event = json!({ "eventCustomID": 1, "eventName": "getCommanderProfile", "eventTimestamp": Timestamp::now().to_iso(), "eventData": {} });
            let body = json!({ "header": header, "events": [event] }).to_string();
            let req = HttpRequest::post(inara::API_URL, body.into_bytes(), Duration::from_secs(20)).header("Content-Type", "application/json");
            last_post = Some(Instant::now());
            pacing.last_post = Some(Timestamp::now());
            pacing.save(&shared);
            let Some(res) = shared.send(epoch, req).await else { continue };
            let _authority = shared.config.read();
            if !shared.active_epoch(epoch) { continue; }
            match res {
                Err(_) => gate.retry(&INARA_BACKOFF, &svc.counters, "Inara transport failure".into()),
                Ok(mut resp) => match inara::single_profile_response(&mut resp) {
                    Ok(account) => {
                        shared.inara_check_now.store(false, Ordering::Relaxed);
                        shared.inara_check.store(false, Ordering::Relaxed);
                        *shared.inara_account.lock() = Some(account);
                        svc.counters.sent(0);
                        gate.success();
                    }
                    Err(InaraOutcome::RateLimited(_)) => {
                        let lock = timing().inara_lockout;
                        pacing.locked_until = Some(Timestamp(Timestamp::now().0 + lock.as_secs() as i64));
                        pacing.save(&shared);
                        gate.pause(lock, &svc.counters, "Inara rate limit".into());
                    }
                    Err(InaraOutcome::Rejected(_)) => {
                        shared.inara_check_now.store(false, Ordering::Relaxed);
                        shared.inara_check.store(false, Ordering::Relaxed);
                        gate.stop(epoch, &svc.counters, "Inara authorization refused".into());
                    }
                    // The key works, but Inara returned no profile for it.
                    Err(InaraOutcome::Done(statuses)) => {
                        shared.inara_check_now.store(false, Ordering::Relaxed);
                        shared.inara_check.store(false, Ordering::Relaxed);
                        let _text = statuses.first().and_then(|(_, t)| t.clone()).unwrap_or_else(|| "no commander profile".into());
                        svc.counters.error("Inara profile unavailable");
                    }
                    Err(InaraOutcome::Retry(_)) => gate.retry(&INARA_BACKOFF, &svc.counters, "Inara request failed".into()),
                },
            }
            continue;
        }
        let key = fingerprint(&[&creds.api_key]);
        let now = Timestamp::now();
        let batch: Vec<(u64, InaraItem)> = {
            let _authority = shared.config.read();
            if !shared.active_epoch(epoch) { continue; }
            let mut q = svc.queue.lock();
            let removed = q.retain("dropped scope or age", |it| it.key == key && now.0 - it.queued_at.0 < INARA_TTL_SECS && now.0 - it.event_time.0 < 29 * 86400);
            for old in &removed {
                svc.ledger.lock().record(old.key(), "dropped scope or age", None);
            }
            let expired = removed.iter().filter(|it| it.key == key).count();
            if expired > 0 {
                svc.counters.failed(expired as u64, "expired before it could be sent");
            }
            let mut batch: Vec<(u64, InaraItem)> = Vec::new();
            if let Some(first) = q.front() {
                let (cmdr, fid) = (first.item.cmdr.clone(), first.item.fid.clone());
                for e in q.iter() {
                    if e.item.cmdr != cmdr || e.item.fid != fid || batch.len() >= INARA_MAX_BATCH {
                        break;
                    }
                    batch.push((e.id, e.item.clone()));
                }
            } else {
                // Clear the flush while holding the same lock used to enqueue a snapshot.
                svc.flush.store(false, Ordering::Relaxed);
            }
            batch
        };
        let Some((_, first)) = batch.first() else {
            idle(&svc.notify, Duration::from_secs(300)).await;
            continue;
        };
        let age = now.0 - first.queued_at.0;
        if !svc.flush.load(Ordering::Relaxed) && age < timing().inara_gather_secs {
            idle(&svc.notify, Duration::from_secs((timing().inara_gather_secs - age).clamp(1, 60) as u64)).await;
            continue;
        }
        if let Some(t) = last_post
            && t.elapsed() < timing().inara_min_gap
        {
            // Never more than ~2 requests a minute: Inara locks the key for an hour otherwise.
            tokio::time::sleep(timing().inara_min_gap - t.elapsed()).await;
            continue;
        }
        let mut header = inara_header(&software, &version, &creds.api_key);
        header.insert("commanderName".into(), json!(first.cmdr));
        if !first.fid.is_empty() {
            header.insert("commanderFrontierID".into(), json!(first.fid));
        }
        // A pending "who is this key?" rides along as the first event.
        let check = shared.inara_check.load(Ordering::Relaxed);
        let mut events: Vec<Value> = Vec::with_capacity(batch.len() + 1);
        if check {
            events.push(json!({ "eventName": "getCommanderProfile", "eventTimestamp": Timestamp::now().to_iso(), "eventData": {} }));
        }
        events.extend(batch.iter().map(|(_, i)| serde_json::to_value(&i.event).unwrap_or(Value::Null)));
        for (i, event) in events.iter_mut().enumerate() {
            event["eventCustomID"] = json!(i + 1);
        }
        let body = json!({"header": header, "events": events}).to_string();
        let req = HttpRequest::post(inara::API_URL, body.into_bytes(), Duration::from_secs(20)).header("Content-Type", "application/json");
        last_post = Some(Instant::now());
        pacing.last_post = Some(Timestamp::now());
        pacing.save(&shared);
        let ids: Vec<u64> = batch.iter().map(|(id, _)| *id).collect();
        if !svc.claim(&shared,epoch,&ids){continue;}
        let Some(res) = shared.send(epoch, req).await else { continue };
        let _authority = shared.config.read();
        if !shared.active_epoch(epoch) { continue; }
        match res {
            Err(_) => svc.unknown(&ids),
            Ok(mut resp) => match inara::correlated_response(&mut resp, events.len()) {
                InaraOutcome::Done(mut statuses) => {
                    if check {
                        shared.inara_check.store(false, Ordering::Relaxed);
                        shared.inara_check_now.store(false, Ordering::Relaxed);
                        match inara::profile_response(&resp) {
                            Ok(account) => {
                                *shared.inara_account.lock() = Some(account);
                                svc.counters.sent(0);
                            }
                            Err(InaraOutcome::Done(st)) => {
                                let _text = st.first().and_then(|(_, t)| t.clone()).unwrap_or_else(|| "no commander profile".into());
                                svc.counters.error("Inara profile unavailable");
                            }
                            Err(_) => {}
                        }
                        if !statuses.is_empty() {
                            statuses.remove(0);
                        }
                    }
                    gate.success();
                    let mut receipts = ReceiptCounts::default();
                    let mut decisions=Vec::new();
                    for (i, (id, _)) in batch.iter().enumerate() {
                        let raw = statuses.get(i).map(|s| s.0);
                        let (state, code) = receipts.observe(raw, |c| match c {
                            200..=299 => Disposition::Accepted,
                            400..=599 => Disposition::Rejected,
                            _ => Disposition::Unknown,
                        });
                        decisions.push(Decision{id:*id,state,code,hold:state.contains("unknown") || state.contains("unconfirmed")});
                    }
                    if !svc.finish(&decisions,true){continue;}
                    receipts.apply(&svc.counters, "Inara");
                }
                InaraOutcome::RateLimited(_) => {
                    let lock = timing().inara_lockout;
                    pacing.locked_until = Some(Timestamp(Timestamp::now().0 + lock.as_secs() as i64));
                    pacing.save(&shared);
                    svc.retry(&ids,lock);gate.pause(lock, &svc.counters, "Inara rate limit".into());
                }
                InaraOutcome::Rejected(_) => {svc.retry(&ids,Duration::ZERO);gate.stop(epoch, &svc.counters, "Inara authorization refused".into())},
                InaraOutcome::Retry(_) if resp.is_success() => svc.unknown(&ids),
                InaraOutcome::Retry(_) => {gate.retry(&INARA_BACKOFF, &svc.counters, "Inara request failed".into());svc.retry(&ids,gate.remaining());},
            },
        }
    }
}

// ---------------------------------------------------------------------------------------------
// EDAstro sender
// ---------------------------------------------------------------------------------------------

async fn run_edastro(shared: Arc<Shared>) {
    let svc = &shared.edastro;
    let mut gate = Gate::new();
    let mut last_post: Option<Instant> = None;
    while !shared.stopping() {
        let (enabled, software, version, epoch) = {
            let c = shared.config.read();
            (c.edastro_enabled(), c.software().to_string(), c.version().to_string(), shared.epoch.load(Ordering::Relaxed))
        };
        if !enabled {
            idle(&svc.notify, Duration::from_secs(300)).await;
            continue;
        }
        if let Some(d) = gate.wait(epoch, &svc.counters).or_else(||svc.delay()) {
            idle(&svc.notify, d).await;
            continue;
        }
        if svc.queue.lock().is_empty() {
            svc.flush.store(false, Ordering::Relaxed);
            idle(&svc.notify, Duration::from_secs(300)).await;
            continue;
        }
        refresh_list(&shared, epoch, &shared.edastro_accepting, edastro::ACCEPTING_URL, "edastro-accepting.json").await;
        let accepting = {
            let _authority = shared.config.read();
            if !shared.active_epoch(epoch) { continue; }
            let list = shared.edastro_accepting.read();
            list.is_fresh().then(|| list.set.clone())
        };
        let Some(accepting) = accepting else {
            let _authority = shared.config.read();
            if !shared.active_epoch(epoch) { continue; }
            gate.pause(timing().list_retry, &svc.counters, "EDAstro: could not verify the accepted events list".into());
            continue;
        };
        let now = Timestamp::now();
        let batch: Vec<(u64, EdastroItem)> = {
            let _authority = shared.config.read();
            if !shared.active_epoch(epoch) { continue; }
            let mut q = svc.queue.lock();
            let removed = q.retain("dropped age or filter", |it| {
                now.0 - it.queued_at.0 < EDASTRO_TTL_SECS
                    && it.event.get("event").and_then(Value::as_str).is_some_and(|e| accepting.contains(e))
            });
            for it in &removed {
                svc.ledger.lock().record(it.key(), "dropped age or filter", None);
            }
            let mut batch: Vec<(u64, EdastroItem)> = Vec::new();
            if let Some(first) = q.front() {
                let key = (first.item.cmdr.clone(), first.item.system.clone(), first.item.odyssey);
                for e in q.iter() {
                    if (e.item.cmdr.clone(), e.item.system.clone(), e.item.odyssey) != key || batch.len() >= EDASTRO_MAX_BATCH {
                        break;
                    }
                    batch.push((e.id, e.item.clone()));
                }
            }
            batch
        };
        let Some((_, first)) = batch.first() else {
            svc.flush.store(false, Ordering::Relaxed);
            idle(&svc.notify, Duration::from_secs(300)).await;
            continue;
        };
        let age = now.0 - first.queued_at.0;
        if !svc.flush.load(Ordering::Relaxed) && age < timing().edastro_gather_secs {
            idle(&svc.notify, Duration::from_secs((timing().edastro_gather_secs - age).clamp(1, 60) as u64)).await;
            continue;
        }
        if let Some(t) = last_post
            && t.elapsed() < timing().edastro_min_gap
        {
            tokio::time::sleep(timing().edastro_min_gap - t.elapsed()).await;
            continue;
        }
        let mut header = serde_json::Map::new();
        header.insert("appName".into(), json!(software));
        header.insert("appVersion".into(), json!(version));
        if let Some(o) = first.odyssey {
            header.insert("odyssey".into(), json!(o));
        }
        if !first.system.is_empty() {
            header.insert("system".into(), json!(first.system));
        }
        let mut body = vec![Value::Object(header)];
        body.extend(batch.iter().map(|(_, i)| i.event.clone()));
        let req = HttpRequest::post(edastro::JOURNAL_URL, Value::Array(body).to_string().into_bytes(), Duration::from_secs(20))
            .header("Content-Type", "application/json");
        last_post = Some(Instant::now());
        let ids: Vec<u64> = batch.iter().map(|(id, _)| *id).collect();
        if !svc.claim(&shared,epoch,&ids){continue;}
        let Some(res) = shared.send(epoch, req).await else { continue };
        let _authority = shared.config.read();
        if !shared.active_epoch(epoch) { continue; }
        if res.is_err(){svc.unknown(&ids);continue;}
        if let Ok(response) = &res {
            if response.status == 429 {
                let delay = Duration::from_secs(edsm::rate_limit_wait(response, now).unwrap_or(300));
                svc.retry(&ids, delay);
                gate.pause(delay, &svc.counters, "EDAstro rate limit".into());
                continue;
            }
            if matches!(response.status, 400 | 401 | 403 | 413 | 422) {
                if svc.batch(&ids,"rejected batch",Some(response.status),false) {
                    svc.counters.failed(ids.len() as u64, format!("EDAstro HTTP {}",response.status));
                }
                continue;
            }
        }
        let status=res.as_ref().ok().map(|r| r.status);
        let success=res.as_ref().is_ok_and(|r|r.is_success());
        let res = res.map_err(|e| e.0).and_then(|r| edastro::classify_response(&r));
        match res {
            Ok(edastro::EdastroOutcome::Accepted) => {
                let hold=batch.len()>1;
                let state=if hold {"batch accepted / individual unknown"} else {"accepted"};
                if !svc.batch(&ids,state,status,hold){continue;}
                // A successful acknowledgment confirms at least one event in the batch.
                svc.counters.sent(1);
                gate.success();
            }
            Ok(edastro::EdastroOutcome::NoValidEvents) => {
                if !svc.batch(&ids,"rejected batch",status,false){continue;}
                svc.counters.failed(ids.len() as u64, "EDAstro accepted no events from the batch. Review the supported journal events.");
                gate.success();
            }
            Err(_) if success => {
                if svc.batch(&ids,"unrecognized acknowledgement",status,true) {
                    svc.counters.failed(ids.len() as u64,"EDAstro response unreadable. Delivery unknown.");
                }
            },
            Err(_) => {
                let exhausted=svc.queue.lock().exhausted(&ids,EDASTRO_MAX_ATTEMPTS);
                if !exhausted.is_empty() {
                    if !svc.batch(&exhausted,"dropped retries",None,false){continue;}
                    svc.counters.failed(exhausted.len() as u64, "EDAstro retries exhausted");
                }
                gate.retry(&EDASTRO_BACKOFF, &svc.counters, "EDAstro temporary failure".into());
                let retry: Vec<_> = ids.into_iter().filter(|id| !exhausted.contains(id)).collect();
                if !retry.is_empty() { svc.retry(&retry,gate.remaining()); }
            }
        }
    }
}

#[cfg(test)]
#[path = "service_tests.rs"]
mod tests;
