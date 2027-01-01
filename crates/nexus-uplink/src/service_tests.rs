//! End-to-end tests of the running uplink with a recording transport (nothing is sent anywhere).

use super::*;
use crate::config::{EdsmCredentials, InaraCredentials};
use crate::context::ContextTracker;
use crate::json::{form_urldecode, gunzip};
use crate::queue::tests::TempDir;
use crate::transport::{HttpResponse, Method, RecordingTransport, TransportError, simulated_response};
use nexus_journal::{Event, LineSource};

const FILEHEADER: &str = r#""event":"Fileheader", "part":1, "language":"English/UK", "Odyssey":true, "gameversion":"4.4.1.1", "build":"r332841/r0 ""#;
const LOADGAME: &str = r#""event":"LoadGame", "FID":"F1", "Commander":"Jameson", "Horizons":true, "Odyssey":true, "Ship":"explorer_nx", "ShipID":22, "ShipName":"", "ShipIdent":"AL-11E", "GameMode":"Solo", "Credits":100, "Loan":0, "language":"English/UK", "gameversion":"4.4.1.1", "build":"r332841/r0 ""#;
const FSDJUMP: &str = r#""event":"FSDJump", "Taxi":false, "Multicrew":false, "StarSystem":"Synuefe BR-L c24-23", "SystemAddress":6406446944978, "StarPos":[220.96875,-124.81250,-12.59375], "SystemAllegiance":"Independent", "Population":0, "Body":"Synuefe BR-L c24-23 A", "BodyID":1, "BodyType":"Star", "JumpDist":9.851, "FuelUsed":0.484949, "FuelLevel":7.515051, "Factions":[ { "Name":"Sacra Oculus", "FactionState":"None", "Influence":0.16, "MyReputation":12.5 } ]"#;
const DISCOVERY: &str = r#""event":"FSSDiscoveryScan", "Progress":0.465262, "BodyCount":22, "NonBodyCount":27, "SystemName":"Synuefe BR-L c24-23", "SystemAddress":6406446944978"#;
const MUSIC: &str = r#""event":"Music", "MusicTrack":"Supercruise""#;
const ORGANIC: &str = r#""event":"ScanOrganic", "ScanType":"Log", "Genus":"$Codex_Ent_Stratum_Genus_Name;", "Genus_Localised":"Stratum", "Species":"$Codex_Ent_Stratum_07_Name;", "Species_Localised":"Stratum Tectonicas", "Variant":"$Codex_Ent_Stratum_07_K_Name;", "Variant_Localised":"Stratum Tectonicas - Lime", "WasLogged":false, "SystemAddress":6406446944978, "Body":6"#;

fn live_event(body: &str, ts: Timestamp) -> LiveEvent {
    let line = format!(r#"{{ "timestamp":"{}", {body} }}"#, ts.to_iso());
    let raw = RawEvent::new(&line, LineSource::default()).expect("test line");
    let event = Event::parse(&raw.name, &raw.line).unwrap_or(Event::Other);
    LiveEvent { raw, event, live: true }
}

struct Harness {
    rt: tokio::runtime::Runtime,
    dir: TempDir,
    transport: Arc<RecordingTransport>,
    uplink: Option<Uplink>,
    tracker: ContextTracker,
}

impl Harness {
    fn new(cfg: UplinkConfig, transport: Arc<RecordingTransport>) -> Self {
        let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().unwrap();
        let dir = TempDir::new("service");
        let uplink = Uplink::with_transport(cfg, &dir.0, rt.handle(), transport.clone());
        Harness { rt, dir, transport, uplink: Some(uplink), tracker: ContextTracker::new() }
    }

    fn uplink(&self) -> &Uplink {
        self.uplink.as_ref().unwrap()
    }

    fn send_at(&mut self, body: &str, ts: Timestamp) {
        let ev = live_event(body, ts);
        self.tracker.apply(&ev.raw);
        let ctx = self.tracker.context().clone();
        self.uplink().on_event(&ev, &ctx);
    }

    fn send(&mut self, body: &str) {
        self.send_at(body, Timestamp::now());
    }

    fn session(&mut self) {
        self.send(FILEHEADER);
        self.send(LOADGAME);
        self.send(FSDJUMP);
    }

    /// Polls until `pred` holds for the recorded requests (5 s max).
    fn wait_for(&self, pred: impl Fn(&[HttpRequest]) -> bool) -> bool {
        for _ in 0..500 {
            if pred(&self.transport.requests()) {
                return true;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        false
    }

    /// Lets the uplink run for a while (to prove that something does *not* happen).
    fn settle(&self) {
        std::thread::sleep(Duration::from_millis(300));
    }

    fn restart(&mut self, cfg: UplinkConfig, transport: Arc<RecordingTransport>) {
        drop(self.uplink.take());
        self.transport = transport.clone();
        self.uplink = Some(Uplink::with_transport(cfg, &self.dir.0, self.rt.handle(), transport));
    }
}

fn eddn_cfg() -> UplinkConfig {
    UplinkConfig { eddn: true, eddn_test_mode: true, ..UplinkConfig::default() }
}

fn eddn_bodies(reqs: &[HttpRequest]) -> Vec<Value> {
    reqs.iter().filter(|r| r.url == eddn::UPLOAD_URL).map(|r| serde_json::from_str(&r.body_text()).unwrap()).collect()
}

#[test]
fn production_timings_respect_service_limits() {
    assert!(PRODUCTION.eddn_spacing >= Duration::from_millis(400), "EDDN: ~2 messages per second at most");
    assert!(EDDN_BACKOFF[0] >= 60 && PRODUCTION.backoff_unit == Duration::from_secs(1), "EDDN: retry after ≥ 1 minute");
    assert!(PRODUCTION.inara_min_gap >= Duration::from_secs(35), "Inara: ≤ 2 requests a minute");
    assert!(PRODUCTION.inara_lockout >= Duration::from_secs(3600));
    assert!(PRODUCTION.edsm_min_gap >= Duration::from_secs(10));
    assert!(PRODUCTION.edastro_min_gap >= Duration::from_secs(10));
    assert!(INARA_BACKOFF[0] >= 35 && EDSM_BACKOFF[0] >= 30);
}

#[test]
fn nothing_is_sent_by_default() {
    let mut h = Harness::new(UplinkConfig::default(), RecordingTransport::simulated());
    h.session();
    h.send(DISCOVERY);
    h.send(ORGANIC);
    h.uplink().flush();
    h.settle();
    assert!(h.transport.requests().is_empty(), "no request of any kind (not even list downloads)");
    let st = h.uplink().status();
    assert!(!st.eddn.enabled && !st.edsm.enabled && !st.inara.enabled && !st.edastro.enabled);
}

#[test]
fn eddn_end_to_end() {
    let mut h = Harness::new(eddn_cfg(), RecordingTransport::simulated());
    h.session();
    h.send(DISCOVERY);
    assert!(h.wait_for(|r| eddn_bodies(r).len() >= 2));
    let reqs = h.transport.requests_to("eddn.edcd.io");
    for r in &reqs {
        assert_eq!(r.method, Method::Post);
        assert_eq!(r.url, "https://eddn.edcd.io:4430/upload/");
        assert_eq!(r.header_value("Content-Encoding"), Some("gzip"));
        assert_eq!(r.header_value("Content-Type"), Some("application/json"));
        assert!(gunzip(&r.body).is_ok(), "body is gzip");
    }
    let bodies = eddn_bodies(&reqs);
    for b in &bodies {
        let (schema, test) = Schema::from_schema_ref(b["$schemaRef"].as_str().unwrap()).unwrap();
        assert!(test, "test mode uses /test schemas");
        let errors = crate::eddn::tests::validate(schema, b);
        assert!(errors.is_empty(), "{errors:?}");
    }
    assert_eq!(bodies[0]["message"]["event"], "FSDJump");
    assert_eq!(bodies[1]["message"]["event"], "FSSDiscoveryScan");
    assert!(h.wait_for(|_| h.uplink().status().eddn.sent == 2));
    let st = h.uplink().status();
    assert_eq!(st.eddn.queued, 0);
    assert!(st.eddn.last_success.is_some());
}

#[test]
fn history_is_never_uploaded() {
    let mut h = Harness::new(eddn_cfg(), RecordingTransport::simulated());
    let old = Timestamp::parse("2026-09-05T01:06:02Z").unwrap();
    for body in [FILEHEADER, LOADGAME, FSDJUMP, DISCOVERY] {
        h.send_at(body, old);
    }
    h.uplink().flush();
    h.settle();
    assert!(h.transport.requests().is_empty());
}

#[test]
fn eddn_rejections_are_dropped_not_retried() {
    let t = RecordingTransport::new(|r| {
        if r.url.contains("eddn") { Ok(HttpResponse::new(400, "FAIL: Schema Validation: [...]")) } else { simulated_response(r) }
    });
    let mut h = Harness::new(eddn_cfg(), t);
    h.session();
    assert!(h.wait_for(|_| h.uplink().status().eddn.failed == 1));
    h.settle();
    assert_eq!(h.transport.requests_to("eddn").len(), 1, "a 400 is never retried");
    let st = h.uplink().status();
    assert_eq!(st.eddn.queued, 0);
    assert!(st.eddn.last_error.as_deref().unwrap_or_default().contains("HTTP 400"));
}

#[test]
fn eddn_transient_errors_back_off_then_give_up() {
    let t = RecordingTransport::new(|r| {
        if r.url.contains("eddn") { Ok(HttpResponse::new(503, "Service Unavailable")) } else { simulated_response(r) }
    });
    let mut h = Harness::new(eddn_cfg(), t);
    h.session();
    assert!(h.wait_for(|r| r.len() >= EDDN_MAX_ATTEMPTS as usize));
    assert!(h.wait_for(|_| h.uplink().status().eddn.failed == 1));
    h.settle();
    assert_eq!(h.transport.requests_to("eddn").len(), EDDN_MAX_ATTEMPTS as usize, "bounded retries");
    assert_eq!(h.uplink().status().eddn.queued, 0);
}

#[test]
fn eddn_repeated_403_stops_until_settings_change() {
    let t = RecordingTransport::new(|r| if r.url.contains("eddn") { Ok(HttpResponse::new(403, "Forbidden")) } else { simulated_response(r) });
    let mut h = Harness::new(eddn_cfg(), t);
    h.session();
    for offset in 0..4 {
        h.send_at(DISCOVERY, Timestamp(Timestamp::now().0 + offset));
    }
    assert!(h.wait_for(|r| r.len() >= 3));
    h.settle();
    assert_eq!(h.transport.requests().len(), 3, "stopped after three 403s");
    assert!(h.uplink().status().eddn.paused.is_some());
    h.uplink().set_config(eddn_cfg());
    h.settle();
    assert_eq!(h.transport.requests().len(), 3, "reapplying identical settings must not bypass refusal");
    h.uplink().set_config(UplinkConfig { eddn_paused:true, ..eddn_cfg() });
    h.uplink().set_config(eddn_cfg());
    assert!(h.wait_for(|r| r.len() >= 4), "resumes after a settings change");
}

#[test]
fn prior_run_queue_requires_new_source_authority() {
    let offline = RecordingTransport::new(|_| Err(TransportError("offline".into())));
    let mut h = Harness::new(eddn_cfg(), offline);
    h.session();
    assert!(h.wait_for(|r| !r.is_empty()));
    assert!(h.wait_for(|_| h.uplink().shared.eddn.queue.lock().uncertain == 1));
    h.restart(eddn_cfg(), RecordingTransport::simulated());
    h.uplink().flush();
    h.settle();
    assert!(h.transport.requests().is_empty(), "an unbound prior-run queue has no current source authority");
    assert_eq!(h.uplink().status().eddn.queued, 0);
    h.session();
    assert!(h.wait_for(|r| eddn_bodies(r).len() == 1), "fresh authorized input still sends");
    assert!(h.wait_for(|_| h.uplink().status().eddn.queued == 0));
}

#[test]
fn disabling_a_service_discards_its_queue() {
    let offline = RecordingTransport::new(|_| Err(TransportError("offline".into())));
    let mut h = Harness::new(eddn_cfg(), offline);
    h.session();
    assert!(h.wait_for(|_| h.uplink().shared.eddn.queue.lock().uncertain == 1));
    h.uplink().set_config(UplinkConfig::default());
    assert_eq!(h.uplink().status().eddn.queued, 0);
}

#[test]
fn source_retirement_clears_retries_and_rejects_late_observations() {
    let offline = RecordingTransport::new(|_| Err(TransportError("offline".into())));
    let mut h = Harness::new(eddn_cfg(), offline);
    h.session();
    assert!(h.wait_for(|r| !r.is_empty()));
    assert!(h.wait_for(|_| h.uplink().shared.eddn.queue.lock().uncertain == 1));
    let at = std::time::Instant::now();
    let old = live_event(&FSDJUMP.replace("Synuefe BR-L c24-23", "Retired fixture"), Timestamp::now());
    h.uplink().source_changed();
    h.uplink().on_event_at(&old, h.tracker.context(), at);
    h.uplink().flush();
    h.settle();
    assert_eq!(h.uplink().status().eddn.queued, 0);
    assert!(!eddn_bodies(&h.transport.requests()).iter().any(|b| b["message"]["StarSystem"] == "Retired fixture"));
}

fn edsm_cfg() -> UplinkConfig {
    UplinkConfig {
        edsm: Some(EdsmCredentials { commander_name: "Jameson".into(), api_key: "edsm-secret-key".into(), ..Default::default() }),
        ..UplinkConfig::default()
    }
}

#[test]
fn edsm_batches_with_transient_fields() {
    let mut h = Harness::new(edsm_cfg(), RecordingTransport::simulated());
    h.session();
    h.send(MUSIC);
    h.send(DISCOVERY);
    h.uplink().flush();
    let posted = |reqs: &[HttpRequest]| -> Vec<Value> {
        reqs.iter()
            .filter(|r| r.url == edsm::JOURNAL_URL)
            .flat_map(|p| {
                let f = form_urldecode(&p.body_text());
                let m = f.into_iter().find(|(k, _)| k == "message").map(|(_, v)| v).unwrap_or_default();
                serde_json::from_str::<Vec<Value>>(&m).unwrap_or_default()
            })
            .collect()
    };
    assert!(h.wait_for(|r| posted(r).iter().filter(|e| e["event"] == "LoadGame" || e["event"] == "FSDJump" || e["event"] == "FSSDiscoveryScan").count() == 3));
    let reqs = h.transport.requests();
    assert_eq!(reqs[0].url, edsm::DISCARD_URL, "discard list fetched before the first upload");
    let posts: Vec<_> = reqs.iter().filter(|r| r.url == edsm::JOURNAL_URL).collect();
    let form = form_urldecode(&posts[0].body_text());
    let get = |k: &str| form.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone()).unwrap_or_default();
    assert_eq!(get("commanderName"), "Jameson");
    assert_eq!(get("apiKey"), "edsm-secret-key");
    assert_eq!(get("fromSoftware"), "Elite Nexus");
    assert_eq!(get("fromGameVersion"), "4.4.1.1");
    assert_eq!(get("fromGameBuild"), "r332841/r0 ", "build sent byte-exact");
    let events: Vec<Value> = posts.iter().flat_map(|p| {
        let f = form_urldecode(&p.body_text());
        let m = f.into_iter().find(|(k, _)| k == "message").map(|(_, v)| v).unwrap_or_default();
        serde_json::from_str::<Vec<Value>>(&m).unwrap()
    }).collect();
    let names: Vec<&str> = events.iter().filter_map(|e| e["event"].as_str()).collect();
    assert!(!names.contains(&"Fileheader") && !names.contains(&"Music"), "discarded events are not sent: {names:?}");
    assert!(names.contains(&"LoadGame") && names.contains(&"FSDJump") && names.contains(&"FSSDiscoveryScan"));
    let jump = events.iter().find(|e| e["event"] == "FSDJump").unwrap();
    assert_eq!(jump["_systemName"], "Synuefe BR-L c24-23");
    assert_eq!(jump["_systemAddress"], 6_406_446_944_978u64);
    assert_eq!(jump["_shipId"], 22);
    assert_eq!(jump["_marketId"], Value::Null);
    assert_eq!(jump["JumpDist"], 9.851, "EDSM gets the event unmodified");
    // The API key is never written to disk.
    let on_disk = std::fs::read_to_string(h.dir.0.join("uplink").join("edsm.jsonl")).unwrap_or_default();
    assert!(!on_disk.contains("edsm-secret-key"));
}

#[test]
fn edsm_bad_credentials_stop_until_settings_change() {
    let t = RecordingTransport::new(|r| {
        if r.url == edsm::JOURNAL_URL {
            Ok(HttpResponse::new(200, r#"{"msgnum":203,"msg":"Commander name/API Key not found","events":[]}"#))
        } else {
            simulated_response(r)
        }
    });
    let mut h = Harness::new(edsm_cfg(), t);
    h.session();
    h.uplink().flush();
    assert!(h.wait_for(|r| r.iter().any(|q| q.url == edsm::JOURNAL_URL)));
    h.send(DISCOVERY);
    h.uplink().flush();
    h.settle();
    let posts = h.transport.requests().iter().filter(|r| r.url == edsm::JOURNAL_URL).count();
    assert_eq!(posts, 1, "no more posts with bad credentials");
    let st = h.uplink().status();
    assert!(st.edsm.paused.is_some());
    assert!(st.edsm.queued > 0, "events are kept for when the key is fixed");
}

fn inara_cfg() -> UplinkConfig {
    UplinkConfig { inara: Some(InaraCredentials { api_key: "inara-secret".into() }), inara_profile_consent: true, ..UplinkConfig::default() }
}

#[test]
fn inara_key_replacement_cannot_reuse_the_retired_batch() {
    let offline = RecordingTransport::new(|_| Err(TransportError("offline".into())));
    let mut h = Harness::new(inara_cfg(), offline);
    h.session();
    h.uplink().flush();
    assert!(h.wait_for(|r| r.iter().any(|q| q.url == inara::API_URL)));
    assert!(h.wait_for(|_|h.uplink().shared.inara.queue.lock().uncertain>0));
    let replacement = UplinkConfig { inara: Some(InaraCredentials { api_key: "fixture-replacement".into() }), ..inara_cfg() };
    h.uplink().set_config(replacement);
    assert_eq!(h.uplink().status().inara.queued, 0);
    let body = |r: &HttpRequest| serde_json::from_str::<Value>(&r.body_text()).unwrap();
    assert!(h.wait_for(|r| r.iter().any(|q| q.url == inara::API_URL && body(q)["header"]["APIkey"] == "fixture-replacement")));
    for request in h.transport.requests_to(inara::API_URL) {
        let body = body(&request);
        if body["header"]["APIkey"] == "fixture-replacement" {
            let events = body["events"].as_array().unwrap();
            assert_eq!(events.len(), 1);
            assert_eq!(events[0]["eventName"], "getCommanderProfile");
        }
    }
}

#[test]
fn inara_posts_batches_with_header() {
    let cfg = UplinkConfig { software_name: "Praetorium".into(), software_version: "0.1.0-alpha.2".into(), ..inara_cfg() };
    let mut h = Harness::new(cfg, RecordingTransport::simulated());
    h.session();
    h.uplink().flush();
    assert!(h.wait_for(|r| r.iter().any(|q| q.url == inara::API_URL)));
    let post = &h.transport.requests_to(inara::API_URL)[0];
    let body: Value = serde_json::from_str(&post.body_text()).unwrap();
    assert_eq!(body["header"]["appName"], "Praetorium");
    assert_eq!(body["header"]["isBeingDeveloped"], true);
    assert_eq!(body["header"]["APIkey"], "inara-secret");
    assert_eq!(body["header"]["commanderName"], "Jameson");
    assert_eq!(body["header"]["commanderFrontierID"], "F1");
    let names: Vec<&str> = body["events"].as_array().unwrap().iter().filter_map(|e| e["eventName"].as_str()).collect();
    assert!(names.contains(&"addCommanderTravelFSDJump"), "{names:?}");
    assert!(names.contains(&"setCommanderReputationMinorFaction"));
}

#[test]
fn inara_rate_limit_pauses_for_an_hour() {
    let t = RecordingTransport::new(|r| {
        if r.url == inara::API_URL {
            Ok(HttpResponse::new(200, r#"{"header":{"eventStatus":400,"eventStatusText":"Too much requests, slow down, cowboy. ;)"}}"#))
        } else {
            simulated_response(r)
        }
    });
    let mut h = Harness::new(inara_cfg(), t);
    h.session();
    h.uplink().flush();
    assert!(h.wait_for(|r| !r.is_empty()));
    h.send(FSDJUMP);
    h.uplink().flush();
    h.settle();
    assert_eq!(h.transport.requests().len(), 1);
    let st = h.uplink().status();
    assert!(st.inara.paused.is_some());
    assert!(st.inara.queued > 0, "events kept for after the lock-out");
}

#[test]
fn edastro_sends_accepted_whitelisted_events_only() {
    let mut h = Harness::new(UplinkConfig { edastro: true, ..UplinkConfig::default() }, RecordingTransport::simulated());
    h.session();
    h.send(ORGANIC);
    h.send(DISCOVERY);
    h.uplink().flush();
    assert!(h.wait_for(|r| r.iter().any(|q| q.url == edastro::JOURNAL_URL)));
    let reqs = h.transport.requests();
    assert_eq!(reqs[0].url, edastro::ACCEPTING_URL);
    let post = reqs.iter().find(|r| r.url == edastro::JOURNAL_URL).unwrap();
    let body: Vec<Value> = serde_json::from_str(&post.body_text()).unwrap();
    assert_eq!(body[0]["appName"], "Elite Nexus");
    assert_eq!(body[0]["system"], "Synuefe BR-L c24-23");
    assert_eq!(body[0]["odyssey"], true);
    assert_eq!(body.len(), 2, "only the ScanOrganic: {body:?}");
    assert_eq!(body[1]["event"], "ScanOrganic");
    assert!(body[1].get("WasLogged").is_none());
}

#[test]
fn edastro_records_batch_acknowledgments_without_assuming_every_event_was_accepted() {
    let transport = RecordingTransport::simulated();
    let mut h = Harness::new(UplinkConfig { edastro: true, ..Default::default() }, transport);
    h.session();
    h.send(ORGANIC);
    h.send(&ORGANIC.replace("Log\"", "Sample\""));
    h.uplink().flush();
    assert!(h.wait_for(|r| r.iter().any(|q| q.url == edastro::JOURNAL_URL)));
    let posts = h.transport.requests_to(edastro::JOURNAL_URL);
    let body: Vec<Value> = serde_json::from_str(&posts[0].body_text()).unwrap();
    assert_eq!(body.len(), 3, "one header and two events");
    h.settle();
    let status = h.uplink().status().edastro;
    assert!(status.last_success.is_some());
    assert_eq!(status.sent, 1);
    assert_eq!(status.unresolved, 2);
    assert!(status.recovered);
    assert!(status.last_error.unwrap().contains("2 quarantined records"));
}

#[test]
fn edastro_needs_a_current_accepting_list() {
    let transport = RecordingTransport::new(|request| {
        if request.url == edastro::ACCEPTING_URL {
            return Ok(HttpResponse::new(503, "unavailable"));
        }
        simulated_response(request)
    });
    let mut h = Harness::new(UplinkConfig { edastro: true, ..Default::default() }, transport);
    h.session();
    h.send(ORGANIC);
    h.uplink().flush();
    assert!(h.wait_for(|requests| requests.iter().any(|r| r.url == edastro::ACCEPTING_URL)));
    h.settle();
    assert!(h.transport.requests().iter().all(|r| r.method == Method::Get));
    assert!(h.uplink().status().edastro.last_error.is_some());
}

#[test]
fn edastro_no_valid_events_does_not_report_success() {
    let transport = RecordingTransport::new(|request| {
        if request.url == edastro::JOURNAL_URL {
            return Ok(HttpResponse::new(200, r#"{"status":401,"message":"No valid events"}"#));
        }
        simulated_response(request)
    });
    let mut h = Harness::new(UplinkConfig { edastro: true, ..Default::default() }, transport);
    h.session();
    h.send(ORGANIC);
    h.uplink().flush();
    assert!(h.wait_for(|requests| requests.iter().any(|r| r.url == edastro::JOURNAL_URL)));
    h.settle();
    let status = h.uplink().status().edastro;
    assert_eq!(status.queued, 0);
    assert_eq!(status.sent, 0);
    assert!(status.last_success.is_none());
}

#[test]
fn beta_clients_only_use_test_schemas_and_skip_journal_sync() {
    let cfg = UplinkConfig { eddn: true, edsm: edsm_cfg().edsm, inara: inara_cfg().inara, edastro: true, ..UplinkConfig::default() };
    let mut h = Harness::new(cfg, RecordingTransport::simulated());
    h.send(&FILEHEADER.replace("4.4.1.1", "4.5.0.100 Beta"));
    h.send(&LOADGAME.replace("4.4.1.1", "4.5.0.100 Beta"));
    h.send(FSDJUMP);
    h.send(ORGANIC);
    h.uplink().flush();
    assert!(h.wait_for(|r| eddn_bodies(r).len() >= 2));
    h.settle();
    let reqs = h.transport.requests();
    assert!(reqs.iter().all(|r| r.url.contains("eddn")), "beta data never goes to EDSM/Inara/EDAstro: {:?}", reqs.iter().map(|r| &r.url).collect::<Vec<_>>());
    for b in eddn_bodies(&reqs) {
        assert!(b["$schemaRef"].as_str().unwrap().ends_with("/test"));
    }
}

#[test]
fn multicrew_is_never_uploaded() {
    let cfg = UplinkConfig { eddn: true, edsm: edsm_cfg().edsm, ..UplinkConfig::default() };
    let mut h = Harness::new(cfg, RecordingTransport::simulated());
    h.send(FILEHEADER);
    h.send(LOADGAME);
    h.send(r#""event":"JoinACrew", "Captain":"Someone Else""#);
    h.send(FSDJUMP);
    h.send(DISCOVERY);
    h.uplink().flush();
    h.settle();
    assert!(h.transport.requests_to("eddn").is_empty());
    let edsm_events: usize = h
        .transport
        .requests()
        .iter()
        .filter(|r| r.url == edsm::JOURNAL_URL)
        .map(|p| {
            let f = form_urldecode(&p.body_text());
            let m = f.into_iter().find(|(k, _)| k == "message").map(|(_, v)| v).unwrap_or_default();
            serde_json::from_str::<Vec<Value>>(&m).map(|v| v.iter().filter(|e| e["event"] == "FSDJump").count()).unwrap_or(0)
        })
        .sum();
    assert_eq!(edsm_events, 0);
}

#[test]
fn edsm_does_not_bind_its_credentials_to_the_first_unrelated_commander() {
    let mut h = Harness::new(edsm_cfg(), RecordingTransport::simulated());
    h.send(FILEHEADER);
    h.send(&LOADGAME.replace("Jameson", "Alt Account"));
    h.send(FSDJUMP);
    h.uplink().flush();
    h.settle();
    assert!(!h.transport.requests().iter().any(|r| r.url == edsm::JOURNAL_URL));
    h.session();
    h.uplink().flush();
    assert!(h.wait_for(|r| r.iter().any(|q| q.url == edsm::JOURNAL_URL)));
}

#[test]
fn edsm_explicit_journal_commander_can_use_a_different_account_name() {
    let mut cfg = edsm_cfg();
    let credentials = cfg.edsm.as_mut().unwrap();
    credentials.commander_name = "Registered Alias".into();
    credentials.journal_commander = " jameson ".into();
    let mut h = Harness::new(cfg, RecordingTransport::simulated());
    h.session();
    h.uplink().flush();
    assert!(h.wait_for(|r| r.iter().any(|q| q.url == edsm::JOURNAL_URL)));
    let post = h.transport.requests().into_iter().find(|r| r.url == edsm::JOURNAL_URL).unwrap();
    let fields = form_urldecode(&post.body_text());
    assert!(fields.iter().any(|(key, value)| key == "commanderName" && value == "Registered Alias"));
}

#[test]
fn credentials_are_bound_to_one_commander() {
    let mut h = Harness::new(edsm_cfg(), RecordingTransport::simulated());
    h.session();
    h.uplink().flush();
    assert!(h.wait_for(|r| r.iter().any(|q| q.url == edsm::JOURNAL_URL)));
    // The main commander's events may go out in more than one batch: wait until all are sent.
    for _ in 0..500 {
        if h.uplink().status().edsm.queued == 0 {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    h.settle();
    let posts_before = h.transport.requests().iter().filter(|r| r.url == edsm::JOURNAL_URL).count();
    // An alt logs in: its journal must never reach Jameson's EDSM account.
    h.send(FILEHEADER);
    h.send(&LOADGAME.replace("Jameson", "Alt Account"));
    h.send(FSDJUMP);
    h.uplink().flush();
    h.settle();
    assert_eq!(h.transport.requests().iter().filter(|r| r.url == edsm::JOURNAL_URL).count(), posts_before);
    let reason=h.uplink().status().edsm.last_error.unwrap_or_default();
    assert!(reason.contains("mismatch")&&!reason.contains("Alt Account"));

    // Inara has no account name: the first commander seen is bound.
    let mut h = Harness::new(inara_cfg(), RecordingTransport::simulated());
    h.session();
    h.send(FILEHEADER);
    h.send(&LOADGAME.replace("Jameson", "Alt Account"));
    h.send(FSDJUMP);
    h.uplink().flush();
    assert!(h.wait_for(|r| r.iter().any(|q| q.url == inara::API_URL)));
    h.settle();
    for post in h.transport.requests_to(inara::API_URL) {
        let body: Value = serde_json::from_str(&post.body_text()).unwrap();
        assert_eq!(body["header"]["commanderName"], "Jameson");
    }
}

#[test]
fn binding_rules() {
    let dir = TempDir::new("bindings");
    let path = Some(dir.0.as_path());
    let mut b = Bindings::default();
    assert!(b.allow("inara:1".into(), "Alt", None).is_err());
    assert!(b.map.is_empty());
    assert!(b.allow("inara:1".into(), "Alt", path).is_ok());
    let mut b = Bindings::load(path);
    assert!(b.allow("inara:1".into(), "alt", path).is_ok());
    assert_eq!(b.allow("inara:1".into(), "Other", path), Err("Alt".to_string()));
    assert!(b.allow("inara:2".into(), "Other", path).is_ok());
    let corrupt = dir.0.join("bindings.json");
    std::fs::write(&corrupt, b"broken").unwrap();
    let mut b = Bindings::load(path);
    assert!(b.allow("inara:1".into(), "Other", path).is_err());
    assert_eq!(std::fs::read(&corrupt).unwrap(), b"broken");
}

#[test]
fn inara_lockout_survives_a_restart() {
    let limited = || {
        RecordingTransport::new(|r| {
            if r.url == inara::API_URL {
                Ok(HttpResponse::new(200, r#"{"header":{"eventStatus":400,"eventStatusText":"Too much requests, slow down, cowboy. ;)"}}"#))
            } else {
                simulated_response(r)
            }
        })
    };
    let mut h = Harness::new(inara_cfg(), limited());
    h.session();
    h.uplink().flush();
    assert!(h.wait_for(|r| !r.is_empty()));
    h.restart(inara_cfg(), RecordingTransport::simulated());
    h.send(FSDJUMP);
    h.uplink().flush();
    h.settle();
    assert!(h.transport.requests().is_empty(), "still locked out after a restart");
    assert!(h.uplink().status().inara.paused.is_some());
}

// ---- EDDN pause -----------------------------------------------------------------------------

const DOCKED_CARRIER: &str = r#""event":"Docked", "StationName":"B4Z-LQY", "StationType":"FleetCarrier", "Taxi":false, "Multicrew":false, "StarSystem":"Synuefe BR-L c24-23", "SystemAddress":6406446944978, "MarketID":3704011520, "StationFaction":{ "Name":"FleetCarrier" }, "StationGovernment":"$government_Carrier;", "StationGovernment_Localised":"Private Ownership", "StationServices":[ "dock", "autodock", "commodities", "contacts" ], "StationEconomy":"$economy_Carrier;", "StationEconomy_Localised":"Private Enterprise", "StationEconomies":[ { "Name":"$economy_Carrier;", "Name_Localised":"Private Enterprise", "Proportion":1.000000 } ], "DistFromStarLS":10.5, "LandingPads":{ "Small":4, "Medium":4, "Large":8 }"#;
const UNDOCKED_CARRIER: &str = r#""event":"Undocked", "StationName":"B4Z-LQY", "StationType":"FleetCarrier", "MarketID":3704011520, "Taxi":false, "Multicrew":false"#;

impl Harness {
    fn companion(&mut self, kind: CompanionKind, text: &str) {
        let c = Companion::parse(kind, text).expect("companion parses");
        let ctx = self.tracker.context().clone();
        self.uplink().on_companion(&c, &ctx);
    }

    /// Opens the carrier's commodity market: the journal `Market` event plus Market.json.
    fn open_carrier_market(&mut self) {
        let now = Timestamp::now();
        self.send_at(r#""event":"Market", "MarketID":3704011520, "StationName":"B4Z-LQY", "StationType":"FleetCarrier", "CarrierDockingAccess":"all", "StarSystem":"Synuefe BR-L c24-23""#, now);
        let file = format!(
            r#"{{ "timestamp":"{}", "event":"Market", "MarketID":3704011520, "StationName":"B4Z-LQY", "StationType":"FleetCarrier", "CarrierDockingAccess":"all", "StarSystem":"Synuefe BR-L c24-23", "Items":[ {{ "id":128668547, "Name":"$unknownartifact_name;", "Name_Localised":"Thargoid Sensor", "Category":"$MARKET_category_salvage;", "Category_Localised":"Salvage", "BuyPrice":0, "SellPrice":30418000, "MeanPrice":0, "StockBracket":"", "DemandBracket":2, "Stock":0, "Demand":15, "Consumer":true, "Producer":false, "Rare":false }} ] }}"#,
            now.to_iso()
        );
        self.companion(CompanionKind::Market, &file);
    }
}

fn commodity_count(reqs: &[HttpRequest]) -> usize {
    eddn_bodies(reqs).iter().filter(|b| b["$schemaRef"].as_str().is_some_and(|s| s.contains("/commodity/"))).count()
}

fn paused(on: bool) -> UplinkConfig {
    UplinkConfig { eddn_paused: on, ..eddn_cfg() }
}

#[test]
fn eddn_market_data_waits_until_undocking() {
    let mut h = Harness::new(eddn_cfg(), RecordingTransport::simulated());
    h.session();
    h.send(DOCKED_CARRIER);
    h.open_carrier_market();
    assert!(h.wait_for(|r| eddn_bodies(r).iter().any(|b| b["message"]["event"] == "Docked")), "the docking itself is shared at once");
    h.settle();
    assert_eq!(commodity_count(&h.transport.requests()), 0, "prices are held while docked");
    h.send(UNDOCKED_CARRIER);
    assert!(h.wait_for(|r| commodity_count(r) == 1), "and sent after undocking");
    let market = eddn_bodies(&h.transport.requests()).into_iter().find(|b| b["$schemaRef"].as_str().is_some_and(|s| s.contains("/commodity/"))).unwrap();
    assert_eq!(market["message"]["commodities"][0]["stockBracket"], "");
    assert_eq!(market["message"]["commodities"][0]["stock"], 0);
}

#[test]
fn source_change_retires_held_market_and_ignores_quiet_events() {
    let mut h = Harness::new(eddn_cfg(), RecordingTransport::simulated());
    h.session();
    h.send(DOCKED_CARRIER);
    h.open_carrier_market();
    assert!(h.wait_for(|r| eddn_bodies(r).iter().any(|b| b["message"]["event"] == "Docked")));
    h.uplink().source_changed();
    h.session();
    h.send(UNDOCKED_CARRIER);
    let jump = FSDJUMP.replace("Synuefe BR-L c24-23", "Quiet Fixture");
    let replay = LiveEvent { live: false, ..live_event(&jump, Timestamp::now()) };
    h.tracker.apply(&replay.raw);
    h.uplink().on_event(&replay, h.tracker.context());
    h.uplink().flush();
    h.settle();
    let requests = h.transport.requests();
    assert_eq!(commodity_count(&requests), 0);
    assert!(!eddn_bodies(&requests).iter().any(|b| b["message"]["StarSystem"] == "Quiet Fixture"));
}

#[test]
fn eddn_pause_while_docked_keeps_the_market_private() {
    let mut h = Harness::new(eddn_cfg(), RecordingTransport::simulated());
    h.session();
    h.send(DOCKED_CARRIER);
    h.open_carrier_market();
    // The commander spots a deal and presses Pause before leaving.
    assert!(h.wait_for(|r| eddn_bodies(r).iter().any(|b| b["message"]["event"] == "Docked")));
    h.uplink().set_config(paused(true));
    h.settle();
    let before = eddn_bodies(&h.transport.requests()).len();
    h.send(UNDOCKED_CARRIER);
    h.send(FSDJUMP);
    h.uplink().flush();
    h.settle();
    let reqs = h.transport.requests();
    assert_eq!(commodity_count(&reqs), 0, "held prices were dropped, not sent");
    assert_eq!(eddn_bodies(&reqs).len(), before, "nothing at all is sent while paused");
    assert!(!h.uplink().status().eddn.enabled, "status shows EDDN as not sending");
    // Resume: new data flows again.
    h.uplink().set_config(paused(false));
    h.send_at(FSDJUMP, Timestamp(Timestamp::now().0 + 1));
    assert!(h.wait_for(|r| eddn_bodies(r).len() > before), "sending resumes");
}

#[test]
fn rapid_pause_and_resume_retires_buffered_announcements() {
    let mut h = Harness::new(eddn_cfg(), RecordingTransport::simulated());
    h.session();
    h.send(DOCKED_CARRIER);
    h.open_carrier_market();
    assert!(h.wait_for(|r| eddn_bodies(r).iter().any(|b| b["message"]["event"] == "Docked")));
    h.uplink().set_config(paused(true));
    let at = std::time::Instant::now();
    let event = live_event(&FSDJUMP.replace("Synuefe BR-L c24-23", "Paused fixture"), Timestamp::now());
    h.uplink().set_config(paused(false));
    h.uplink().on_event_at(&event, h.tracker.context(), at);
    h.send(UNDOCKED_CARRIER);
    h.uplink().flush();
    h.settle();
    let requests = h.transport.requests();
    assert_eq!(commodity_count(&requests), 0);
    assert!(!eddn_bodies(&requests).iter().any(|b| b["message"]["StarSystem"] == "Paused fixture"));
    let before = eddn_bodies(&requests).len();
    h.send_at(FSDJUMP, Timestamp(Timestamp::now().0 + 1));
    assert!(h.wait_for(|r| eddn_bodies(r).len() > before));
}

// ---- EDSM, Inara and EDAstro pause ----------------------------------------------------------

/// The journal events EDSM was sent.
fn edsm_events(reqs: &[HttpRequest]) -> Vec<String> {
    reqs.iter()
        .filter(|r| r.url == edsm::JOURNAL_URL)
        .flat_map(|p| {
            let f = form_urldecode(&p.body_text());
            let m = f.into_iter().find(|(k, _)| k == "message").map(|(_, v)| v).unwrap_or_default();
            serde_json::from_str::<Vec<Value>>(&m).unwrap_or_default()
        })
        .filter_map(|e| e["event"].as_str().map(str::to_string))
        .collect()
}

/// The event names Inara was sent.
fn inara_events(reqs: &[HttpRequest]) -> Vec<String> {
    reqs.iter()
        .filter(|r| r.url == inara::API_URL)
        .flat_map(|p| serde_json::from_str::<Value>(&p.body_text()).ok().and_then(|b| b["events"].as_array().cloned()).unwrap_or_default())
        .filter_map(|e| e["eventName"].as_str().map(str::to_string))
        .collect()
}

/// Paused as EDDN is: nothing goes out while paused (not even a key check or a list download), admitted work is
/// retained, and what happened meanwhile isn't sent after resuming either.
#[test]
fn edsm_inara_and_edastro_pause_like_eddn() {
    let on = UplinkConfig { edsm: edsm_cfg().edsm, inara: inara_cfg().inara, edastro: true, ..UplinkConfig::default() };
    let pause = |p: bool| UplinkConfig { edsm_paused: p, inara_paused: p, edastro_paused: p, ..on.clone() };
    let mut h = Harness::new(pause(true), RecordingTransport::simulated());
    h.session();
    h.send(DISCOVERY);
    h.send(ORGANIC);
    h.uplink().flush();
    h.settle();
    assert!(h.transport.requests().is_empty(), "nothing at all goes out while paused");
    let st = h.uplink().status();
    assert_eq!((st.edsm.queued, st.inara.queued, st.edastro.queued), (0, 0, 0), "nothing is kept to send later");
    assert!(!st.edsm.enabled && !st.inara.enabled && !st.edastro.enabled, "status shows them as not sending");

    h.uplink().set_config(pause(false));
    h.send(FSDJUMP);
    h.send(ORGANIC);
    h.uplink().flush();
    assert!(h.wait_for(|r| edsm_events(r).iter().any(|e| e == "FSDJump") && !inara_events(r).is_empty() && r.iter().any(|q| q.url == edastro::JOURNAL_URL)));
    h.settle();
    let reqs = h.transport.requests();
    let edsm = edsm_events(&reqs);
    assert!(!edsm.iter().any(|e| e == "LoadGame" || e == "FSSDiscoveryScan"), "only what happened after resuming: {edsm:?}");
    let inara = inara_events(&reqs);
    assert!(inara.iter().any(|e| e == "addCommanderTravelFSDJump"), "{inara:?}");
    assert!(!inara.iter().any(|e| e == "setCommanderCredits"), "the login during the pause isn't sent: {inara:?}");
    let edastro: Vec<Value> = reqs.iter().filter(|r| r.url == edastro::JOURNAL_URL).flat_map(|p| serde_json::from_str::<Vec<Value>>(&p.body_text()).unwrap_or_default()).collect();
    assert_eq!(edastro.iter().filter(|e| e["event"] == "ScanOrganic").count(), 1, "one scan after resuming, none from the pause");
}

const MISSION_ACCEPTED: &str = r#""event":"MissionAccepted", "Faction":"Sacra Oculus", "Name":"Mission_Courier", "LocalisedName":"Courier", "DestinationSystem":"Sol", "DestinationStation":"Abraham Lincoln", "Expiry":"2030-01-01T00:00:00Z", "Wing":false, "Influence":"++", "Reputation":"++", "Reward":50000, "MissionID":999"#;
const MISSION_COMPLETED: &str = r#""event":"MissionCompleted", "Faction":"Sacra Oculus", "Name":"Mission_Courier_name", "MissionID":999, "DestinationSystem":"Sol", "DestinationStation":"Abraham Lincoln", "Reward":50000, "FactionEffects":[ { "Faction":"Sacra Oculus", "Effects":[ ], "Influence":[ { "SystemAddress":6406446944978, "Trend":"UpGood", "Influence":"++" } ], "ReputationTrend":"UpGood", "Reputation":"++" } ]"#;
const RANKS: [&str; 2] = [
    r#""event":"Rank", "Combat":1, "Trade":4, "Explore":6, "Soldier":0, "Exobiologist":2, "Empire":7, "Federation":1, "CQC":0"#,
    r#""event":"Progress", "Combat":30, "Trade":46, "Explore":78, "Soldier":0, "Exobiologist":35, "Empire":37, "Federation":100, "CQC":0"#,
];

/// A mission handed in while Inara was paused isn't sent when it resumes, nor one handed in before Inara was switched
/// on: the profile sync the app runs then (`sync_inara_profile`) sends the commander's state, never what was done.
#[test]
fn a_profile_sync_never_sends_a_past_mission() {
    let at = Timestamp(Timestamp::now().0 - 120);
    let session = [FILEHEADER, LOADGAME, RANKS[0], RANKS[1], FSDJUMP, MISSION_ACCEPTED, MISSION_COMPLETED];
    let lines = || -> Vec<RawEvent> { session.iter().map(|b| live_event(b, at).raw).collect() };
    let synced = |h: &Harness| h.wait_for(|r| inara_events(r).iter().any(|e| e == "setCommanderRankPilot"));

    // Accepted, paused, handed in, resumed (the app resumes, then syncs the profile).
    let mut h = Harness::new(inara_cfg(), RecordingTransport::simulated());
    for b in &session[..6] {
        h.send_at(b, at);
    }
    h.uplink().set_config(UplinkConfig { inara_paused: true, ..inara_cfg() });
    h.send_at(MISSION_COMPLETED, at);
    h.uplink().set_config(inara_cfg());
    h.uplink().sync_inara_profile(lines(), h.tracker.context());
    h.uplink().flush();
    assert!(synced(&h), "the profile is synced");
    h.settle();
    let sent = inara_events(&h.transport.requests());
    assert!(!sent.iter().any(|e| e.starts_with("setCommanderMission")), "the hand-in during the pause stays out: {sent:?}");

    // Handed in, then Inara switched on.
    let mut h = Harness::new(UplinkConfig::default(), RecordingTransport::simulated());
    for b in &session {
        h.send_at(b, at);
    }
    h.uplink().set_config(inara_cfg());
    h.uplink().sync_inara_profile(lines(), h.tracker.context());
    h.uplink().flush();
    assert!(synced(&h), "the profile is synced");
    h.settle();
    let sent = inara_events(&h.transport.requests());
    assert!(!sent.iter().any(|e| e.contains("Mission")), "nothing from before sync was on: {sent:?}");
}

#[test]
fn profile_snapshot_uses_verified_replay_after_partial_live_session() {
    let cfg = inara_cfg();
    let mut h = Harness::new(cfg.clone(), RecordingTransport::simulated());
    let mut processor = Processor::new(h.uplink().shared.clone(), cfg.clone());
    let at = Timestamp(Timestamp::now().0 - 120);
    let rows: Vec<_> = [FILEHEADER, LOADGAME, RANKS[0], RANKS[1]]
        .into_iter().map(|body| live_event(body, at).raw).collect();
    // The previous epoch may consume Fileheader before its queued LoadGame is retired.
    processor.on_event(&rows[0], &UploadContext::default());
    for row in &rows {
        h.tracker.apply(row);
    }
    let key = fingerprint(&[cfg.inara_snapshot_key().unwrap()]);
    processor.inara_snapshot(&rows, h.tracker.context(), key);
    assert!(h.wait_for(|requests| inara_events(requests).iter().any(|e| e == "setCommanderRankPilot")));
    let request = h.transport.requests_to(inara::API_URL).pop().unwrap();
    let body: Value = serde_json::from_str(&request.body_text()).unwrap();
    assert_eq!(body["header"]["commanderName"], "Jameson");
    assert_eq!(body["header"]["commanderFrontierID"], "F1");
}

/// Pausing preserves already admitted work.
#[test]
fn pausing_preserves_the_queue() {
    let mut h = Harness::new(inara_cfg(), RecordingTransport::simulated());
    h.session();
    // The test timings gather Inara's events until a flush: they wait in the queue.
    assert!(h.wait_for(|_| h.uplink().status().inara.queued > 0));
    h.uplink().set_config(UplinkConfig { inara_paused: true, ..inara_cfg() });
    h.uplink().flush();
    h.settle();
    assert!(h.uplink().status().inara.queued>0);
    assert!(inara_events(&h.transport.requests()).is_empty(), "nothing of it was sent");
}

// ---- Inara: who is this key, and syncing the current profile -------------------------------

fn wait_status(h: &Harness, pred: impl Fn(&ServiceStatus) -> bool) -> ServiceStatus {
    for _ in 0..500 {
        let st = h.uplink().status().inara;
        if pred(&st) {
            return st;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    h.uplink().status().inara
}

#[test]
fn inara_check_rides_along_with_the_first_batch() {
    let mut h = Harness::new(inara_cfg(), RecordingTransport::simulated());
    assert!(h.uplink().status().inara.checking, "a configured key is confirmed every run");
    h.session();
    h.uplink().flush();
    let st = wait_status(&h, |s| s.account.is_some() && s.sent>0);
    let account = st.account.clone().expect("account confirmed");
    assert_eq!(account.name, "Jameson");
    assert_eq!(account.url.as_deref(), Some("https://inara.cz/elite/cmdr/1/"));
    assert!(!st.checking);
    let posts = h.transport.requests_to(inara::API_URL);
    assert_eq!(posts.len(), 1, "no extra request for the check");
    let body: Value = serde_json::from_str(&posts[0].body_text()).unwrap();
    assert_eq!(body["events"][0]["eventName"], "getCommanderProfile");
    assert_eq!(st.failed, 0);
    assert!(st.sent > 0 && st.last_error.is_none(), "{st:?}");
}

#[test]
fn inara_new_key_is_checked_at_once() {
    let h = Harness::new(UplinkConfig::default(), RecordingTransport::simulated());
    h.uplink().set_config(inara_cfg());
    let st = wait_status(&h, |s| s.account.is_some());
    assert_eq!(st.account.map(|a| a.name), Some("Jameson".into()));
    let body: Value = serde_json::from_str(&h.transport.requests_to(inara::API_URL)[0].body_text()).unwrap();
    assert_eq!(body["events"].as_array().map(Vec::len), Some(1), "just the check");
    assert_eq!(body["header"]["isBeingDeveloped"], true);
    // Removing the key forgets the account.
    h.uplink().set_config(UplinkConfig::default());
    assert!(h.uplink().status().inara.account.is_none());
}

#[test]
fn inara_check_again_right_after_a_request_is_still_sent() {
    let h = Harness::new(UplinkConfig::default(), RecordingTransport::simulated());
    h.uplink().set_config(inara_cfg());
    assert!(h.wait_for(|r| r.iter().any(|q| q.url == inara::API_URL)));
    // "Check again" within the request spacing: the check waits it out, then goes.
    h.uplink().check_inara();
    assert!(h.wait_for(|r| r.iter().filter(|q| q.url == inara::API_URL).count() >= 2), "second check never sent");
    let posts = h.transport.requests_to(inara::API_URL);
    let body: Value = serde_json::from_str(&posts[1].body_text()).unwrap();
    assert_eq!(body["events"][0]["eventName"], "getCommanderProfile");
    let st = wait_status(&h, |s| !s.checking);
    assert_eq!(st.account.map(|a| a.name), Some("Jameson".into()));
}

#[test]
fn inara_transient_key_check_retries_without_waiting_for_gameplay() {
    let attempts = std::sync::atomic::AtomicUsize::new(0);
    let transport = RecordingTransport::new(move |request| {
        if attempts.fetch_add(1, Ordering::Relaxed) == 0 {
            return Err(TransportError("simulated outage".into()));
        }
        simulated_response(request)
    });
    let h = Harness::new(UplinkConfig::default(), transport);
    h.uplink().set_config(inara_cfg());
    let status = wait_status(&h, |s| s.account.is_some() && s.recovered);
    assert!(status.recovered && !status.checking);
    assert_eq!(status.sent, 0, "a key check did not send journal events");
}

#[test]
fn inara_rejected_key_is_reported() {
    let t = RecordingTransport::new(|r| {
        if r.url == inara::API_URL {
            Ok(HttpResponse::new(200, r#"{"header":{"eventStatus":400,"eventStatusText":"Invalid API key."}}"#))
        } else {
            simulated_response(r)
        }
    });
    let h = Harness::new(UplinkConfig::default(), t);
    h.uplink().set_config(inara_cfg());
    let st = wait_status(&h, |s| s.paused.is_some());
    assert!(st.paused.unwrap_or_default().contains("authorization refused"));
    assert!(st.account.is_none() && !st.checking);
}

#[test]
fn current_session_snapshot_needs_consent_and_a_current_unpaused_key() {
    let configured = inara_cfg();
    let unconsented = UplinkConfig { inara_profile_consent: false, ..configured.clone() };
    let mut h = Harness::new(unconsented.clone(), RecordingTransport::simulated());
    h.session();
    h.uplink().flush();
    h.settle();
    let ts = Timestamp(Timestamp::now().0 - 3 * 3600);
    let rows = || [FILEHEADER, LOADGAME,
        r#""event":"Rank", "Combat":1, "Trade":4, "Explore":6, "Soldier":0, "Exobiologist":2, "Empire":7, "Federation":1, "CQC":0"#,
        r#""event":"Progress", "Combat":30, "Trade":46, "Explore":78, "Soldier":0, "Exobiologist":35, "Empire":37, "Federation":100, "CQC":0"#,
    ].into_iter().map(|body| live_event(body, ts).raw).collect();
    let sent_rank = |r: &[HttpRequest]| inara_events(r).iter().filter(|name| *name == "setCommanderRankPilot").count();
    let before = sent_rank(&h.transport.requests());
    let snapshot = |h: &Harness| {
        h.uplink().sync_inara_profile(rows(), h.tracker.context());
        h.uplink().flush();
    };
    snapshot(&h);
    h.settle();
    assert_eq!(sent_rank(&h.transport.requests()), before);
    h.uplink().set_config(UplinkConfig { inara_paused: true, ..configured.clone() });
    snapshot(&h);
    h.settle();
    assert_eq!(sent_rank(&h.transport.requests()), before);
    h.uplink().set_config(configured.clone());
    snapshot(&h);
    assert!(h.wait_for(|r| sent_rank(r) > before), "the opted-in snapshot is sent");
    let accepted = sent_rank(&h.transport.requests());
    h.uplink().set_config(UplinkConfig { inara: Some(InaraCredentials { api_key: "other-fixture-key".into() }), ..unconsented });
    snapshot(&h);
    h.settle();
    assert_eq!(sent_rank(&h.transport.requests()), accepted);
    h.uplink().set_config(UplinkConfig::default());
    snapshot(&h);
    h.settle();
    assert_eq!(sent_rank(&h.transport.requests()), accepted);
}

#[test]
fn inara_profile_snapshot_sends_current_state_only() {
    let h = Harness::new(inara_cfg(), RecordingTransport::simulated());
    // A session that started three hours ago (live syncing would refuse events that old).
    let then = Timestamp(Timestamp::now().0 - 3 * 3600);
    let bodies = [
        FILEHEADER,
        LOADGAME,
        r#""event":"Rank", "Combat":1, "Trade":4, "Explore":6, "Soldier":0, "Exobiologist":2, "Empire":7, "Federation":1, "CQC":0"#,
        r#""event":"Progress", "Combat":30, "Trade":46, "Explore":78, "Soldier":0, "Exobiologist":35, "Empire":37, "Federation":100, "CQC":0"#,
        FSDJUMP,
        r#""event":"Cargo", "Vessel":"Ship", "Count":0, "Inventory":[ ]"#,
    ];
    let events: Vec<RawEvent> = bodies.iter().map(|b| live_event(b, then).raw).collect();
    let mut tracker = ContextTracker::new();
    for e in &events {
        tracker.apply(e);
    }
    h.uplink().sync_inara_profile(events, tracker.context());
    assert!(h.wait_for(|r| r.iter().any(|q| q.url == inara::API_URL)));
    h.settle();
    let names: Vec<String> = h
        .transport
        .requests_to(inara::API_URL)
        .iter()
        .flat_map(|p| {
            let v: Value = serde_json::from_str(&p.body_text()).unwrap();
            v["events"].as_array().cloned().unwrap_or_default()
        })
        .filter_map(|e| e["eventName"].as_str().map(str::to_string))
        .filter(|n| n != "getCommanderProfile")
        .collect();
    assert!(names.contains(&"setCommanderRankPilot".to_string()), "{names:?}");
    assert!(names.iter().all(|n| inara::is_state(n)), "only current state, no past activity: {names:?}");
    assert!(h.transport.requests().iter().all(|r| r.url == inara::API_URL), "nothing goes to EDDN or EDSM");
}

#[test]
fn qualified_live_scan_receipts_are_scoped_and_deduplicated() {
    let mut h = Harness::new(UplinkConfig { eddn: true, eddn_qualified: true, ..Default::default() }, RecordingTransport::simulated());
    h.session();
    let scan=r#""event":"Scan","ScanType":"Detailed","PlanetClass":"Earthlike body","BodyName":"Synuefe BR-L c24-23 A 3","BodyID":6,"SystemAddress":6406446944978,"WasMapped":false,"WasDiscovered":false"#;
    let ts=Timestamp::now();
    h.send_at(scan,ts);
    h.send_at(scan,ts);
    assert!(h.wait_for(|_|h.uplink().receipts("EDDN","Jameson",Some(ts.0)).iter().any(|s|s.contains("Scan")&&s.contains("gateway accepted"))));
    let bodies=eddn_bodies(&h.transport.requests());
    let scans:Vec<_>=bodies.iter().filter(|v|v["message"]["event"]=="Scan").collect();
    assert_eq!(scans.len(),1);
    let v=scans[0];
    assert_eq!(v["$schemaRef"],"https://eddn.edcd.io/schemas/journal/1");
    assert_eq!(v["header"]["softwareVersion"],env!("CARGO_PKG_VERSION"));
    assert!(v["message"]["StarPos"].is_array());
    assert!(crate::eddn::tests::validate(Schema::Journal, v).is_empty());
    assert!(h.uplink().receipts("EDDN", "Other", None).is_empty());
    let file = h.uplink().shared.eddn.ledger.lock().path.clone().unwrap();
    let text = std::fs::read_to_string(&file).unwrap();
    assert!(!text.contains("Jameson") && !text.contains("Synuefe"));
    assert!(Ledger::open(Some(file)).lines("Jameson", Some(ts.0)).iter().any(|s| s.contains("gateway accepted")));
}

#[test]
fn edsm_invalid_receipts_never_inflate_storage() {
    for reply in [
        r#"{"msgnum":100,"events":[{"msgnum":100},{"msgnum":100},{"msgnum":100},{"msgnum":100},{"msgnum":100}]}"#,
        r#"{"msgnum":100,"events":[{},{}]}"#,
        r#"{"msgnum":500,"events":[{"msgnum":100},{"msgnum":100}]}"#,
        r#"{"msgnum":100,"events":[{"msgnum":101},{"msgnum":103}]}"#,
    ] {
        let t = RecordingTransport::new(move |r| {
            if r.url == edsm::JOURNAL_URL { Ok(HttpResponse::new(200, reply)) } else { simulated_response(r) }
        });
        let mut h = Harness::new(edsm_cfg(), t);
        h.session();
        h.uplink().flush();
        assert!(h.wait_for(|r| !edsm_events(r).is_empty() && h.uplink().status().edsm.queued == 0));
        let st = h.uplink().status().edsm;
        assert_eq!(st.sent, 0, "{reply}");
        assert!(st.last_success.is_none());
    }
}

#[test]
fn edsm_storage_codes_preserve_slots_and_system_identity() {
    let r = HttpResponse::new(200, r#"{"msgnum":100,"events":[{},{"msgnum":100},null]}"#);
    assert_eq!(edsm::classify_response(&r, Timestamp::now()), EdsmOutcome::Done(100, vec![None, Some(100), None]));
    let mut counts = ReceiptCounts::default();
    for (code, label) in [(100,"accepted"),(101,"already stored"),(102,"older than stored"),(103,"duplicate"),
        (104,"crew skipped"),(304,"discarded"),(451,"system unresolved"),(500,"deferred / storage unconfirmed"),
        (199,"unknown"),(65636,"individual unknown"),(-1,"individual unknown")] {
        assert_eq!(counts.observe(Some(code), edsm::disposition).0, label);
    }
    assert_eq!(counts.accepted, 1);
    let ctx = UploadContext { system_address: 1, system_name: "Old".into(), star_pos: Some([1.,2.,3.]), ..Default::default() };
    let event = json!({"event":"Scan","BodyID":0,"SystemAddress":2,"WasDiscovered":false});
    let wire = edsm::with_transient_fields(event.as_object().unwrap(), &ctx);
    assert!(wire["_systemName"].is_null() && wire["_systemCoordinates"].is_null());
    assert_eq!(wire["BodyID"],0);
    assert_eq!(wire["SystemAddress"],2);
    assert_eq!(wire["WasDiscovered"],false);
}

#[test]
fn inara_correlates_profile_and_events_by_unique_id() {
    for (ids, valid) in [(vec![2,1],true),(vec![1,1],false),(vec![1],false),(vec![0,2],false)] {
        let events: Vec<_> = ids.iter().map(|id| json!({"eventCustomID":id,"eventStatus":199+id})).collect();
        let mut reply = HttpResponse::new(200, json!({"header":{"eventStatus":200},"events":events}).to_string());
        let InaraOutcome::Done(rows) = inara::correlated_response(&mut reply, 2) else { panic!() };
        if valid { assert_eq!(rows, vec![(200,None),(201,None)]); } else { assert!(rows.is_empty()); }
    }
}

#[test]
fn repeated_live_discovery_is_filtered_across_restart() {
    let mut cfg=eddn_cfg(); cfg.grants[0]="same-verified-authority".into();
    let mut h = Harness::new(cfg.clone(), RecordingTransport::simulated());
    let ts = Timestamp::now();
    h.session();
    h.send_at(DISCOVERY, ts);
    h.send_at(DISCOVERY, ts);
    assert!(h.wait_for(|_| h.uplink().receipts("EDDN","Jameson",Some(ts.0)).iter()
        .any(|r| r.contains("FSSDiscoveryScan") && r.contains("gateway accepted"))));
    h.settle();
    assert_eq!(eddn_bodies(&h.transport.requests()).iter().filter(|v| v["message"]["event"]=="FSSDiscoveryScan").count(),1);
    h.restart(cfg,RecordingTransport::simulated());
    h.session();
    h.send_at(DISCOVERY, ts);
    h.send_at(DISCOVERY, Timestamp(ts.0+1));
    assert!(h.wait_for(|r| eddn_bodies(r).iter().any(|v| v["message"]["timestamp"]==Timestamp(ts.0+1).to_iso() && v["message"]["event"]=="FSSDiscoveryScan")));
    assert_eq!(eddn_bodies(&h.transport.requests()).iter().filter(|v| v["message"]["event"]=="FSSDiscoveryScan").count(),1);
}

#[test]
fn edastro_does_not_attach_stale_system_to_remote_scan() {
    let mut h = Harness::new(UplinkConfig { edastro: true, ..Default::default() }, RecordingTransport::simulated());
    h.session();
    let event = ORGANIC.replace("6406446944978","1234");
    let ts = Timestamp::now();
    h.send_at(&event,ts);
    h.send_at(&event,ts);
    h.uplink().flush();
    assert!(h.wait_for(|r| r.iter().any(|q| q.url == edastro::JOURNAL_URL)));
    h.settle();
    let posts = h.transport.requests_to(edastro::JOURNAL_URL);
    assert_eq!(posts.len(),1);
    let body:Vec<Value> = serde_json::from_str(&posts[0].body_text()).unwrap();
    assert_eq!(body.len(),2);
    assert!(body[0].get("system").is_none());
    assert_eq!(body[1]["SystemAddress"],1234);
    assert!(h.uplink().receipts("EDAstro","Jameson",None).iter().any(|s|s.contains("accepted (200)")));
}

#[test]
fn durable_live_work_survives_upgrade_reattach_and_pause_for_all_services(){
    let mut cfg=UplinkConfig{edsm:edsm_cfg().edsm,inara:inara_cfg().inara,edastro:true,
        grants:std::array::from_fn(|i|format!("verified-fixture-{i}")),..eddn_cfg()};
    let dir=TempDir::new("durable");
    let wire=RecordingTransport::simulated();
    // Real processor, but the sender runtime has not been polled yet.
    let rt=tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
    let mut h=Harness{uplink:Some(Uplink::with_transport(cfg.clone(),&dir.0,rt.handle(),wire.clone())),rt,dir,transport:wire,tracker:ContextTracker::new()};
    h.session();h.send(ORGANIC);h.uplink().flush();
    let counts=|u:&Uplink|{let s=u.status();[s.eddn.queued,s.edsm.queued,s.inara.queued,s.edastro.queued]};
    assert!(h.wait_for(|_|counts(h.uplink()).iter().all(|n|*n>0)));
    h.settle();
    let before=counts(h.uplink());
    cfg.software_version="next".into();
    cfg.eddn_paused=true;cfg.edsm_paused=true;cfg.inara_paused=true;cfg.edastro_paused=true;
    h.restart(cfg.clone(),RecordingTransport::simulated());
    for _ in 0..2{h.uplink().source_changed();assert_eq!(counts(h.uplink()),before);}
    let mut other=cfg.clone();other.edsm.as_mut().unwrap().api_key="changed".into();
    h.uplink().set_config(other);assert_eq!(counts(h.uplink()),[before[0],0,before[2],before[3]]);
    h.uplink().set_config(cfg.clone());
    assert_eq!(counts(h.uplink()),before);
    h.rt.block_on(async{tokio::time::sleep(Duration::from_millis(100)).await});
    assert!(h.transport.requests().is_empty());
    cfg.eddn_paused=false;cfg.edsm_paused=false;cfg.inara_paused=false;cfg.edastro_paused=false;
    h.uplink().set_config(cfg.clone());h.uplink().flush();
    h.rt.block_on(async{for _ in 0..250{
        tokio::time::sleep(Duration::from_millis(20)).await;
        if counts(h.uplink())==[0;4]{break;}
    }});
    assert_eq!(counts(h.uplink()),[0;4]);
    let reqs=h.transport.requests();
    for url in [eddn::UPLOAD_URL,edsm::JOURNAL_URL,inara::API_URL,edastro::JOURNAL_URL]{
        assert!(reqs.iter().any(|r|r.url==url),"{url}");
    }
    h.restart(cfg,RecordingTransport::simulated());
    assert_eq!(counts(h.uplink()),[0;4]);
}

#[test]
fn interrupted_posts_are_redacted_and_quarantined_across_all_lanes() {
    let cfg = UplinkConfig {
        edsm: edsm_cfg().edsm, inara: inara_cfg().inara, edastro: true,
        grants: std::array::from_fn(|i| format!("verified-lane-{i}")), ..eddn_cfg()
    };
    let transport = RecordingTransport::new(|req| match req.method {
        Method::Get => simulated_response(req),
        Method::Post => Err(TransportError("Jameson\nsecret-fixture\rFID=F1".into())),
    });
    let mut h = Harness::new(cfg.clone(),transport);
    h.session();
    h.send(ORGANIC);
    h.uplink().flush();
    let quarantined = |u: &Uplink| {
        let s = u.status();
        [s.eddn,s.edsm,s.inara,s.edastro].iter().all(|lane| {
            let error = lane.last_error.as_deref().unwrap_or("");
            assert!(!error.contains("secret-fixture") && !error.contains("Jameson") && !error.contains('\n'));
            error.contains("quarantined") && lane.queued == 0 && lane.sent == 0
        })
    };
    assert!(h.wait_for(|_| quarantined(h.uplink())), "{:?}", h.uplink().status());
    h.restart(cfg,RecordingTransport::simulated());
    h.uplink().flush();
    h.settle();
    assert!(quarantined(h.uplink()));
    assert!(!h.transport.requests().iter().any(|req|matches!(req.method,Method::Post)));
}

#[test]
fn retired_oversize_and_claim_cannot_mutate_reused_id() {
    let mut cfg=eddn_cfg();
    cfg.eddn_paused=true;
    cfg.grants[0]="original".into();
    let h=Harness::new(cfg.clone(),RecordingTransport::simulated());
    let shared=&h.uplink().shared;
    let lane=&shared.eddn;
    let old=shared.epoch.load(Ordering::Relaxed);
    let item=EddnItem{schema:Schema::Journal,json:r#"{"header":{"uploaderID":"Jameson"},"message":{"event":"Scan"}}"#.into(),
        event_time:Timestamp::now(),queued_at:Timestamp::now(),expires:Timestamp(Timestamp::now().0+60),attempts:0};
    lane.push(item.clone());
    let id=lane.queue.lock().front().unwrap().id;
    cfg.grants[0]="replacement".into();
    h.uplink().set_config(cfg);
    lane.push(item);
    assert_eq!(id,lane.queue.lock().front().unwrap().id);
    lane.oversize(shared,old,id);
    assert!(!lane.claim(shared,old,&[id]));
    assert_eq!(lane.queue.lock().len(),1);
    assert_eq!(h.uplink().receipts("EDDN","Jameson",None).len(),1);
    lane.oversize(shared,shared.epoch.load(Ordering::Relaxed),id);
    assert!(lane.queue.lock().is_empty());
    assert!(h.uplink().receipts("EDDN","Jameson",None)[0].contains("oversize"));
}

#[test]
fn ambiguous_batches_keep_payloads_across_restart_and_revocation() {
    let mut cfg=edsm_cfg();
    cfg.edastro=true;
    cfg.grants=std::array::from_fn(|i|format!("scope-{i}"));
    let wire=RecordingTransport::new(|req| {
        if req.url==edsm::JOURNAL_URL {Ok(HttpResponse::new(200,r#"{"msgnum":500}"#))}
        else {simulated_response(req)}
    });
    let mut h=Harness::new(cfg.clone(),wire);
    h.session();
    h.send(ORGANIC);
    h.send(&ORGANIC.replace("Log\"", "Sample\""));
    h.uplink().flush();
    assert!(h.wait_for(|_|h.uplink().shared.edsm.queue.lock().uncertain>0 && h.uplink().shared.edastro.queue.lock().uncertain==2));
    h.settle();
    let count=|db:&rusqlite::Connection|db.query_row("SELECT count(*) FROM pending p JOIN decisions d USING(id) JOIN submissions s USING(id) WHERE s.position<s.size AND s.attempted>0 AND p.claimed=2 AND length(payload)>0 AND d.state LIKE '%unknown%' AND NOT EXISTS(SELECT 1 FROM final f WHERE f.token=p.token)",[],|r|r.get::<_,i64>(0)).unwrap();
    let held=||[count(h.uplink().shared.edsm.queue.lock().database()),count(h.uplink().shared.edastro.queue.lock().database())];
    let before=held();
    assert!(before[0]>0 && before[1]==2);
    let batch=h.uplink().shared.edastro.queue.lock().database().query_row(
        "SELECT count(DISTINCT batch),max(size),sum(position) FROM submissions",[], |r| Ok((r.get::<_,u32>(0)?,r.get::<_,u32>(1)?,r.get::<_,u32>(2)?))).unwrap();
    assert_eq!(batch,(1,2,1));
    let rows=h.uplink().held_reports("Jameson");
    assert_eq!(rows.len(),(before[0]+before[1]) as usize);
    assert!(h.uplink().held_reports("Other").is_empty());
    assert!(!h.uplink().retire_report("Other",&rows[0]));
    let held_astro=rows.iter().find(|r|r.service=="EDAstro").unwrap();
    let mutate=|sql:&str|h.uplink().shared.edastro.queue.lock().database().execute_batch(sql).unwrap();
    mutate("UPDATE pending SET payload=payload || ' '");
    assert!(!h.uplink().retire_report("Jameson",held_astro));
    let revised=h.uplink().held_reports("Jameson");
    mutate("UPDATE submissions SET size=size+1");
    assert!(!h.uplink().retire_report("Jameson",revised.iter().find(|r|r.service=="EDAstro").unwrap()));
    mutate("UPDATE submissions SET size=size-1");
    assert_eq!(held(),before);
    let mut revoked=cfg.clone();
    revoked.grants=std::array::from_fn(|i|format!("new-grant-{i}"));
    revoked.edsm.as_mut().unwrap().commander_name="Different".into();
    h.uplink().set_config(revoked);
    assert_eq!(held(),[0,0]);
    assert!(!h.uplink().retire_report("Jameson",&rows[0]));
    let old=h.uplink().archived_reports("Jameson");
    assert_eq!(old.len(),rows.len());
    assert!(h.uplink().archived_reports("Other").is_empty());
    let archived=old.iter().find(|r|r.service=="EDAstro").unwrap();
    assert!(!h.uplink().retire_report("Other",archived));
    assert!(h.uplink().retire_report("Jameson",archived));
    assert!(!h.uplink().retire_report("Jameson",archived));
    assert_eq!(h.uplink().archived_reports("Jameson").len(),rows.len()-1);
    assert_eq!(held(),[0,0]);
    h.restart(cfg.clone(),RecordingTransport::simulated());
    h.uplink().flush();
    h.settle();
    assert_eq!(count(h.uplink().shared.edsm.queue.lock().database()),before[0]);
    assert_eq!(count(h.uplink().shared.edastro.queue.lock().database()),before[1]-1);
    let current=h.uplink().held_reports("Jameson");
    assert!(h.uplink().retire_report("Jameson",&current[0]));
    assert!(!h.uplink().retire_report("Jameson",&current[0]));
    h.restart(cfg,RecordingTransport::simulated());
    assert_eq!(h.uplink().held_reports("Jameson").len(),current.len()-1);
    assert!(h.uplink().receipts(current[0].service,"Jameson",None).join(" ").contains("closed locally"));
    h.uplink().flush();h.settle();
    assert!(h.transport.requests().is_empty());
}

#[test]
fn failed_receipt_commit_keeps_claim_and_cache_loss_recovers_from_sqlite() {
    for fail in [true,false] {
        let mut cfg=eddn_cfg();
        cfg.grants[0]="durable".into();
        let mut h=Harness::new(cfg.clone(),RecordingTransport::simulated());
        let svc=&h.uplink().shared.eddn;
        let path=svc.ledger.lock().path.clone().unwrap();
        if fail {
            svc.queue.lock().database().execute_batch("CREATE TEMP TRIGGER deny_final BEFORE DELETE ON pending BEGIN SELECT RAISE(ABORT,'fault'); END;").unwrap();
        }
        h.session();
        h.uplink().flush();
        assert!(h.wait_for(|reqs|!eddn_bodies(reqs).is_empty() && {
            let s=h.uplink().status().eddn;
            if fail {s.last_error.is_some()} else {s.sent>0}
        }));
        h.settle();
        if fail {assert_eq!(h.uplink().status().eddn.sent,0);}
        drop(h.uplink.take());
        std::fs::remove_file(path).unwrap();
        h.restart(cfg,RecordingTransport::simulated());
        let rows=h.uplink().receipts("EDDN","Jameson",None).join(" ");
        assert!(rows.contains(if fail {"outcome unknown"} else {"gateway accepted"}),"{rows}");
        h.uplink().flush();h.settle();
        assert!(h.transport.requests().is_empty());
    }
}

#[test]
fn edsm_unavailable_discard_list_holds_pending_until_restart_with_verified_rules() {
    let mut cfg=edsm_cfg();
    cfg.grants[1]="fixture-list".into();
    let transport=RecordingTransport::new(|_|Ok(HttpResponse::new(503,"")));
    let mut h=Harness::new(cfg.clone(),transport);
    h.session();
    h.uplink().flush();
    assert!(h.wait_for(|_| h.uplink().status().edsm.paused.is_some()));
    assert!(h.transport.requests().iter().all(|r| r.url == edsm::DISCARD_URL && r.method == Method::Get));
    h.restart(cfg.clone(),RecordingTransport::simulated());
    h.uplink().flush();
    assert!(h.wait_for(|_| h.uplink().status().edsm.sent==2));
    h.restart(cfg,RecordingTransport::simulated());
    let status=h.uplink().status().edsm;
    assert_eq!(status.sent,0);
    assert!(status.last_success.is_some());
    assert_eq!(status.queued,0);
}
