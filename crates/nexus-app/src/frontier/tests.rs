#[cfg(windows)]
use super::store::Store;
use super::*;
use nexus_journal::{Event, EventCtx};
use nexus_model::Alerts;
use std::net::Ipv4Addr;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

fn local_event(model: &mut Model, time: Timestamp, event: &str, line: &str, live: bool) {
    model.apply(
        &EventCtx {
            ts: time,
            name: event,
            line,
            live,
        },
        &Event::parse(event, line).unwrap(),
        &mut Alerts::disabled(),
    );
}

fn commander_at(now: Timestamp) -> Model {
    let mut model = Model::default();
    model.set_source_generation(1);
    local_event(
        &mut model,
        now,
        "LoadGame",
        r#"{"Commander":"Test Pilot","FID":"F42","gameversion":"4.2.0","Credits":1200,"Ship":"sidewinder","ShipID":1}"#,
        false,
    );
    model
}

fn scope(model: &Model) -> Scope {
    Scope::capture(model, Path::new("test-journals")).unwrap()
}

fn response(mode: Endpoint, body: &str, scope: &Scope, at: Timestamp) -> Observation {
    Observation {
        payload: Payload::parse(mode, body.as_bytes(), scope).unwrap(),
        source_time: Some(at),
        received: at,
    }
}

#[test]
fn commander_source_and_galaxy_bindings_are_independent() {
    let mut model = commander_at(Timestamp::now());
    let original = scope(&model);
    assert!(original.matches(&model));
    assert_ne!(
        original.binding,
        Scope::capture(&model, Path::new("other-source"))
            .unwrap()
            .binding
    );
    model.set_source_generation(2);
    assert!(!original.matches(&model));
    let other = scope(&model);
    assert_eq!(original.binding, other.binding);
    local_event(
        &mut model,
        Timestamp::now(),
        "LoadGame",
        r#"{"Commander":"Other","FID":"F43","gameversion":"3.8.0"}"#,
        true,
    );
    assert!(!other.matches(&model));
    assert_ne!(other.binding, scope(&model).binding);
    assert_eq!(scope(&model).galaxy, Galaxy::Legacy);
}

#[test]
fn profile_optional_fields_and_sparse_ship_collections_are_typed() {
    let scope = scope(&commander_at(Timestamp::now()));
    for ships in [
        r#"[null,{"name":"sidewinder"}]"#,
        r#"{"2":{"name":"sidewinder"}}"#,
    ] {
        let body = format!(
            r#"{{"commander":{{"name":"TEST PILOT","email":"synthetic"}},"ships":{ships},"unexpected":{{}}}}"#
        );
        let Payload::Profile(parsed) =
            Payload::parse(Endpoint::Profile, body.as_bytes(), &scope).unwrap()
        else {
            panic!("wrong response type")
        };
        assert_eq!(parsed.fleet_size(), Some(1));
        assert_eq!(parsed.credits(), None);
    }
    assert!(matches!(
        Payload::parse(
            Endpoint::Profile,
            br#"{"commander":{"name":"Other"}}"#,
            &scope
        ),
        Err(Error::Identity)
    ));
    assert!(matches!(
        Payload::parse(Endpoint::Market, br#"{"id":0}"#, &scope),
        Err(Error::NoData)
    ));
    assert!(matches!(
        Payload::parse(Endpoint::Shipyard, br#"{"id":"bad-id"}"#, &scope),
        Err(Error::Malformed)
    ));
}

#[test]
fn directory_market_shipyard_and_carrier_only_decode_known_fields() {
    let scope = scope(&commander_at(Timestamp::now()));
    let directory = Payload::parse(
        Endpoint::Directory,
        br#"{"links":[
        {"href":"/profile","type":"GET"},{"href":"/journal","type":"GET"},
        {"href":"/market","type":"POST"},{"href":"https://elsewhere/market","type":"GET"}]}"#,
        &scope,
    )
    .unwrap();
    let Payload::Directory(directory) = directory else {
        panic!("wrong response type")
    };
    assert!(directory.advertises("/journal"));
    assert!(!directory.advertises("/market"));
    let market = Payload::parse(Endpoint::Market,
        br#"{"id":55,"commodities":[{"name":"gold","buyPrice":12,"sellPrice":20,"stock":2,"demand":3,"added":true}]}"#, &scope).unwrap();
    let Payload::Market(market) = market else {
        panic!("wrong response type")
    };
    assert_eq!(market.id, 55);
    let item = market
        .commodities
        .as_ref()
        .and_then(|items| items.first())
        .unwrap();
    assert_eq!(
        (item.buy_price, item.sell_price, item.stock, item.demand),
        (Some(12), Some(20), Some(2), Some(3))
    );
    let yard = Payload::parse(Endpoint::Shipyard,
        br#"{"id":55,"ships":{"shipyard_list":{"sidewinder":{"name":"sidewinder"}}},"modules":{"75":{"name":"module"}}}"#, &scope).unwrap();
    let Payload::Shipyard(yard) = yard else {
        panic!("wrong response type")
    };
    assert_eq!((yard.ship_count(), yard.module_count()), (Some(1), Some(1)));
    for (raw,counts) in [
        (r#"{"id":55,"ships":{"shipyard_list":[{"name":"Cobra"}]},"modules":[null]}"#, (Some(1),None)),
        (r#"{"id":55,"ships":false,"modules":[{"name":"Module"}]}"#, (None,Some(1))),
        (r#"{"id":55,"modules":[]}"#, (None,Some(0))),
    ] {
        let Payload::Shipyard(yard) = Payload::parse(Endpoint::Shipyard,raw.as_bytes(),&scope).unwrap() else {panic!()};
        assert_eq!((yard.ship_count(),yard.module_count()),counts);
    }
    let carrier = Payload::parse(Endpoint::Carrier,
        br#"{"name":{"callsign":"ABC-123","vanityName":"discarded"},"currentStarSystem":"Sol","fuel":423,"balance":null}"#, &scope).unwrap();
    let Payload::Carrier(carrier) = carrier else {
        panic!("wrong response type")
    };
    for empty in ["", "  ", "null", "[]", "{}", r#"{"name":{"callsign":""}}"#] {
        assert!(matches!(Payload::parse(Endpoint::Carrier,empty.as_bytes(),&scope),Err(Error::Incomplete)));
    }
    assert!(matches!(Payload::parse(Endpoint::Carrier,b"not JSON",&scope),Err(Error::Malformed)));
    let Payload::Carrier(numeric) = Payload::parse(Endpoint::Carrier,
        br#"{"name":{"callsign":"ABC-123"},"balance":"234","fuel":"0"}"#, &scope).unwrap() else { panic!() };
    assert_eq!((numeric.balance, numeric.fuel), (Some(234), Some(0)));
    for bad in [r#"{"name":{"callsign":"ABC-123"},"fuel":"-1"}"#, r#"{"balance":"18446744073709551616"}"#, "[1]"] {
        assert!(matches!(Payload::parse(Endpoint::Carrier,bad.as_bytes(),&scope),Err(Error::Malformed)));
    }
    assert_eq!(carrier.callsign(), Some("ABC-123"));
    assert_eq!((carrier.fuel, carrier.balance), (Some(423), None));
}

#[test]
fn scoped_snapshot_evidence_preserves_local_observations_and_ignores_older_downloads() {
    let now = Timestamp::now();
    let model = commander_at(now);
    let scope = scope(&model);
    let local = model.active().unwrap();
    let balance = r#"{"commander":{"name":"Test Pilot","credits":1200}}"#;
    let conflict = r#"{"commander":{"name":"Test Pilot","credits":7}}"#;
    let endpoint = Endpoint::Profile;
    let agreed = response(endpoint, balance, &scope, now);
    assert_eq!(agreed.assess(endpoint, local, now), Evidence::Confirmed);
    assert_eq!(
        response(endpoint, conflict, &scope, Timestamp(now.0 - 60)).assess(endpoint, local, now),
        Evidence::Stale
    );
    assert_eq!(
        response(endpoint, conflict, &scope, now).assess(endpoint, local, now),
        Evidence::Conflict
    );
    let mut repeated = commander_at(Timestamp(now.0 - 100));
    local_event(&mut repeated, now, "LoadGame",
        r#"{"Commander":"Test Pilot","FID":"F42","Credits":1200,"Ship":"sidewinder","ShipID":1}"#, false);
    let refreshed = repeated.active().unwrap();
    assert_eq!(refreshed.history.credit_samples.len(),1);
    assert_eq!(response(endpoint, conflict, &scope, Timestamp(now.0 - 15)).assess(endpoint, refreshed, now), Evidence::Stale);
    assert_eq!(response(endpoint, conflict, &scope, now).assess(endpoint, refreshed, now), Evidence::Conflict);
    let mut cache = Reading::default();
    cache.set(Ok(agreed));
    let mut old = response(endpoint, conflict, &scope, Timestamp(now.0 - 60));
    old.received = Timestamp(now.0 + 1);
    cache.set(Ok(old));
    assert_eq!(cache.observation.as_ref().unwrap().source_time, Some(now));
    assert_eq!(cache.issue, Some(Error::Incomplete));
    assert_eq!(local.cmdr.credits, 1200);
    for issue in [Error::Permissions, Error::Unavailable, Error::Unsupported, Error::Malformed, Error::Network] {
        cache.set(Err(issue));
        assert_eq!(cache.observation.as_ref().unwrap().source_time, Some(now));
        assert_eq!(cache.issue, Some(issue));
    }
    cache.set(Err(Error::NoData));
    assert!(cache.observation.is_none());
    assert!(cache.last_success.is_some());
}

#[test]
fn inbound_frontier_name_never_replaces_the_journal_address() {
    let now = Timestamp::now();
    let mut model = commander_at(now);
    local_event(
        &mut model,
        now,
        "Location",
        r#"{"StarSystem":"Alpha","SystemAddress":100}"#,
        true,
    );
    let scope = scope(&model);
    let profile = response(
        Endpoint::Profile,
        r#"{"commander":{"name":"Test Pilot"},"lastSystem":{"id":100,"name":"Alpha B"}}"#,
        &scope,
        now,
    );
    let mut cache = Cache {
        scope: Some(scope),
        active_until: Some(Instant::now() + Duration::from_secs(60)),
        ..Cache::default()
    };
    cache
        .snapshots
        .entry(Endpoint::Profile)
        .or_default()
        .set(Ok(profile));
    assert!(
        cache
            .system_check(&model)
            .unwrap()
            .contains("name conflict")
    );
    assert_eq!(model.active().unwrap().location.system, "Alpha");
    model.set_source_generation(3);
    assert!(cache.system_check(&model).is_none());
}

#[test]
fn native_read_only_projection_is_scoped_and_allowlisted() {
    let now = Timestamp::now();
    let mut model = commander_at(now);
    let scope = scope(&model);
    let profile = response(
        Endpoint::Profile,
        r#"{"commander":{"name":"Test Pilot","credits":1200,"email":"synthetic"},"ships":[{}],
            "ship":{"id":1,"modules":{"Slot":{"module":{"name":"Game item"}}}}}"#,
        &scope,
        now,
    );
    let mut cache = Cache {
        scope: Some(scope),
        active_until: Some(Instant::now() + Duration::from_secs(60)),
        ..Cache::default()
    };
    cache
        .snapshots
        .entry(Endpoint::Profile)
        .or_default()
        .set(Ok(profile));
    let projection = cache.local_commander(&model).unwrap();
    assert_eq!(projection["owned_ship_count"], 1);
    assert_eq!(projection["active_ship_module_count"], 1);
    let text = projection.to_string();
    assert!(
        !text.contains("Game item")
            && !text.contains("synthetic")
            && !text.contains("Test Pilot")
            && !text.contains("credits")
    );
    local_event(
        &mut model,
        Timestamp(now.0 + 1),
        "Loadout",
        r#"{"Ship":"cobra","ShipID":2}"#,
        true,
    );
    assert!(cache.local_commander(&model).unwrap()["active_ship_module_count"].is_null());
    model.set_source_generation(3);
    assert!(cache.local_commander(&model).is_none());
    assert!(Cache::default().local_commander(&model).is_none());
}

#[test]
fn provider_backoff_is_shared_and_endpoint_cooldowns_are_distinct() {
    let mut limits = Limits::default();
    let now = Instant::now();
    limits.begin(Galaxy::Live, Endpoint::Carrier, now);
    assert_eq!(
        limits
            .remaining(Galaxy::Live, Endpoint::Carrier, now)
            .as_secs(),
        900
    );
    assert_eq!(
        limits
            .remaining(Galaxy::Live, Endpoint::Market, now)
            .as_secs(),
        1
    );
    assert_eq!(
        limits
            .remaining(Galaxy::Legacy, Endpoint::Carrier, now)
            .as_secs(),
        1
    );
    limits.backoff(Some(Error::Backoff(120)), now);
    assert!(!limits.allows_auth(now + Duration::from_secs(119)));
    assert_eq!(
        limits
            .remaining(Galaxy::Legacy, Endpoint::Market, now)
            .as_secs(),
        120
    );
    assert!(limits.allows_auth(now + Duration::from_secs(120)));
}

#[cfg(windows)]
fn credential_fixture() -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let nonce = NEXT.fetch_add(1, Ordering::Relaxed);
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "praetorium-frontier-test-{}-{stamp}-{nonce}",
        std::process::id()
    ));
    std::fs::create_dir(&dir).unwrap();
    dir
}

#[cfg(windows)]
#[test]
fn credentials_are_dpapi_only_bound_to_source_and_replaceable_on_disconnect() {
    let dir = credential_fixture();
    let model = commander_at(Timestamp::now());
    let scope = scope(&model);
    let store = Store::new(&dir, &scope);
    assert!(matches!(store.load(&scope), Ok(Stored::Missing)));
    store.save(&scope, "fixture-refresh").unwrap();
    let file = dir.join(format!("frontier-{}.credential", scope.binding));
    let first = std::fs::read_to_string(&file).unwrap();
    assert!(first.starts_with("dpapi:"));
    assert!(!first.contains("fixture-refresh"));
    assert!(
        matches!(store.load(&scope), Ok(Stored::Refresh(value)) if value.as_str() == "fixture-refresh")
    );
    let other = Scope::capture(&model, Path::new("other-source")).unwrap();
    assert!(matches!(store.load(&other), Err(Error::Credential)));
    store.save(&scope, "rotated-fixture").unwrap();
    assert!(
        matches!(store.load(&scope), Ok(Stored::Refresh(value)) if value.as_str() == "rotated-fixture")
    );
    store.disconnect().unwrap();
    assert!(matches!(store.load(&scope), Ok(Stored::Disconnected)));
}

struct MockResponse {
    method_path: &'static str,
    expect: &'static str,
    status: u16,
    headers: &'static str,
    body: &'static str,
}

async fn mock(responses: Vec<MockResponse>) -> (Api, tokio::task::JoinHandle<()>) {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    let address = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        for expected in responses {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut buf = Vec::new();
            loop {
                let mut chunk = [0; 1024];
                let n = socket.read(&mut chunk).await.unwrap();
                assert!(n > 0 && buf.len() < 8192);
                buf.extend_from_slice(&chunk[..n]);
                let Some(split) = buf.windows(4).position(|b| b == b"\r\n\r\n") else {
                    continue;
                };
                let headers = String::from_utf8_lossy(&buf[..split]);
                let length = headers
                    .lines()
                    .find_map(|line| {
                        let (name, value) = line.split_once(':')?;
                        name.eq_ignore_ascii_case("content-length")
                            .then(|| value.trim().parse::<usize>().unwrap())
                    })
                    .unwrap_or(0);
                if buf.len() >= split + 4 + length {
                    break;
                }
            }
            let request = String::from_utf8_lossy(&buf);
            assert!(request.starts_with(expected.method_path));
            assert!(request.contains(expected.expect));
            let reply = format!(
                "HTTP/1.1 {} Mock\r\nConnection: close\r\nContent-Length: {}\r\n{}\r\n{}",
                expected.status,
                expected.body.len(),
                expected.headers,
                expected.body
            );
            socket.write_all(reply.as_bytes()).await.unwrap();
        }
    });
    (Api::mock(format!("http://{address}")), server)
}

fn reply(
    method_path: &'static str,
    expect: &'static str,
    status: u16,
    body: &'static str,
) -> MockResponse {
    MockResponse {
        method_path,
        expect,
        status,
        headers: "",
        body,
    }
}

#[tokio::test]
async fn code_exchange_refresh_rotation_and_http_errors_use_scoped_mock_transport() {
    let (api, server) = mock(vec![
        reply("POST /token ", "grant_type=authorization_code", 200,
            r#"{"access_token":"fixture-a","refresh_token":"fixture-r1","expires_in":3600,"token_type":"bearer","scope":"capi auth"}"#),
        reply("GET /decode ", "Bearer fixture-a", 200, r#"{"usr":{"customer_id":42,"email":"discarded"}}"#),
        reply("POST /token ", "refresh_token=fixture-r1", 200,
            r#"{"access_token":"fixture-b","refresh_token":"fixture-r2","expires_in":3600,"token_type":"bearer"}"#),
        reply("GET /decode ", "Bearer fixture-b", 200, r#"{"usr":{"customer_id":"42"}}"#),
        MockResponse { headers: "Last-Modified: Wed, 21 Oct 2015 07:28:00 GMT\r\n",
            ..reply("GET /profile ", "Bearer fixture-b", 200, r#"{"commander":{"name":"Test Pilot"}}"#) },
        reply("GET /fleetcarrier ", "Bearer fixture-b", 204, ""),
        reply("GET /fleetcarrier ", "Bearer fixture-b", 405, ""),
        reply("GET /fleetcarrier ", "Bearer fixture-b", 200, "null"),
        reply("GET /fleetcarrier ", "Bearer fixture-b", 200, "<html>"),
        reply("GET /fleetcarrier ", "Bearer fixture-b", 401, ""),
        reply("GET /shipyard ", "Bearer fixture-b", 504, "timeout"),
        reply("GET /shipyard ", "Bearer fixture-b", 404, ""),
        reply("GET /market ", "Bearer fixture-b", 403, ""),
        MockResponse { headers: "Retry-After: 125\r\n", ..reply("GET / ", "Bearer fixture-b", 429, "ignore this") },
        reply("POST /token ", "refresh_token=fixture-r2", 400, r#"{"error":"invalid_grant"}"#),
    ]).await;
    let scope = scope(&commander_at(Timestamp::now()));
    let pending = Pending::new().unwrap();
    let session = api
        .exchange(pending, Zeroizing::new("fixture-code".into()))
        .await
        .unwrap();
    assert!(session.refresh.as_str() == "fixture-r1");
    assert!(api.verify_account(&session, &scope).await.is_ok());
    let token = api.refresh(&session.refresh).await.unwrap();
    assert!(token.refresh.as_str() == "fixture-r2");
    let session = api.verify_account(&token, &scope).await.unwrap();
    let profile = api
        .snapshot(&session, &scope, Endpoint::Profile)
        .await
        .unwrap();
    assert_eq!(
        profile.source_time,
        Timestamp::parse("2015-10-21T07:28:00Z")
    );
    for (endpoint, issue) in [
        (Endpoint::Carrier, Error::NoData),
        (Endpoint::Carrier, Error::Unsupported),
        (Endpoint::Carrier, Error::Incomplete),
        (Endpoint::Carrier, Error::Malformed),
        (Endpoint::Carrier, Error::RefreshRequired),
        (Endpoint::Shipyard, Error::GatewayTimeout),
        (Endpoint::Shipyard, Error::Unavailable),
        (Endpoint::Market, Error::Permissions),
        (Endpoint::Directory, Error::Backoff(125)),
    ] {
        assert!(matches!(api.snapshot(&session, &scope, endpoint).await, Err(err) if err == issue));
    }
    assert!(matches!(
        api.refresh(&token.refresh).await,
        Err(Error::AuthorizationExpired)
    ));
    tokio::time::timeout(Duration::from_secs(2), server)
        .await
        .unwrap()
        .unwrap();
}

#[cfg(windows)]
#[tokio::test]
async fn renewal_inside_margin_keeps_rotation_without_exposing_session() {
    let (api, server) = mock(vec![
        reply("POST /token ", "refresh_token=fixture-saved", 200,
            r#"{"access_token":"short","refresh_token":"rotated","expires_in":20,"token_type":"bearer"}"#),
        reply("GET /decode ", "Bearer short", 200, r#"{"usr":{"customer_id":42}}"#),
    ]).await;
    let dir = credential_fixture();
    let model = commander_at(Timestamp::now());
    let scope = scope(&model);
    let store = Store::new(&dir, &scope);
    store.save(&scope, "fixture-saved").unwrap();
    let ctx = egui::Context::default();
    let path = Path::new("test-journals");
    let mut frontier = Frontier::new(dir, true);
    frontier.api = Some(api);
    drive(&mut frontier, &model, path, &ctx).await;
    frontier.refresh(Some(Endpoint::Carrier), &ctx, &tokio::runtime::Handle::current());
    drive(&mut frontier, &model, path, &ctx).await;
    assert_eq!(frontier.auth_issue, Some(Error::RefreshRequired));
    assert!(frontier.session.is_none() && frontier.cache.read().active_until.is_none());
    assert!(frontier.limits.auth.unwrap().saturating_duration_since(Instant::now()).as_secs() >= 55);
    assert!(matches!(store.load(&scope), Ok(Stored::Refresh(v)) if v.as_str() == "rotated"));
    server.await.unwrap();
}

#[tokio::test]
async fn classify_refresh_refusals_without_using_response_text() {
    let (api, server) = mock(vec![
        reply("POST /token ", "grant_type=refresh_token", 401, r#"{"error":"invalid_client"}"#),
        reply("POST /token ", "grant_type=refresh_token", 400, r#"{"error":"temporarily_unavailable"}"#),
        reply("POST /token ", "grant_type=refresh_token", 400, r#"{"error":"invalid_scope"}"#),
    ]).await;
    for expected in [Error::AuthorizationRejected, Error::Provider, Error::Permissions] {
        assert_eq!(api.refresh("fixture").await.err(), Some(expected));
    }
    server.await.unwrap();
}

#[tokio::test]
async fn mismatched_account_and_excess_scope_never_yield_a_session() {
    let (api, server) = mock(vec![
        reply("POST /token ", "grant_type=refresh_token", 200,
            r#"{"access_token":"fixture","expires_in":3600,"token_type":"bearer"}"#),
        reply("GET /decode ", "Bearer fixture", 200, r#"{"usr":{"customer_id":43}}"#),
        reply("POST /token ", "grant_type=refresh_token", 200,
            r#"{"access_token":"fixture","expires_in":3600,"token_type":"bearer","scope":"auth capi extra"}"#),
    ]).await;
    let scope = scope(&commander_at(Timestamp::now()));
    let token = api.refresh("fixture-r").await.unwrap();
    assert!(matches!(
        api.verify_account(&token, &scope).await,
        Err(Error::Identity)
    ));
    assert!(matches!(
        api.refresh("fixture-r").await,
        Err(Error::Permissions)
    ));
    tokio::time::timeout(Duration::from_secs(2), server)
        .await
        .unwrap()
        .unwrap();
}

#[tokio::test]
async fn scope_retirement_cancels_an_inflight_job_without_publishing_it() {
    let mut frontier = Frontier::new(PathBuf::new(), false);
    let model = commander_at(Timestamp::now());
    frontier.cache.write().scope = Some(scope(&model));
    let (started, waiting) = tokio::sync::oneshot::channel();
    let (dropped, stopped) = tokio::sync::oneshot::channel();
    struct Notify(Option<tokio::sync::oneshot::Sender<()>>);
    impl Drop for Notify {
        fn drop(&mut self) {
            let _ = self.0.take().unwrap().send(());
        }
    }
    let notify = Notify(Some(dropped));
    frontier.job = Some(Job::spawn_async(
        &egui::Context::default(),
        &tokio::runtime::Handle::current(),
        async move {
            let _notify = notify;
            let _ = started.send(());
            std::future::pending::<ResultOf>().await
        },
    ));
    waiting.await.unwrap();
    frontier.change_scope(None);
    tokio::time::timeout(Duration::from_secs(2), stopped)
        .await
        .unwrap()
        .unwrap();
    assert!(frontier.job.is_none());
    assert!(frontier.cache.read().scope.is_none());
}

#[test]
fn disconnected_frontier_cannot_change_journal_mission_state() {
    let at = Timestamp::now();
    let mut model = commander_at(at);
    local_event(
        &mut model,
        Timestamp(at.0 + 1),
        "MissionAccepted",
        r#"{"MissionID":88,"Name":"Mission_Delivery","DestinationSystem":"Sol"}"#,
        false,
    );
    let applied = model.events_applied;
    let frontier = Frontier::new(PathBuf::new(), false);
    assert!(frontier.cache.read().local_commander(&model).is_none());
    assert_eq!(model.events_applied, applied);
    assert!(model.active().unwrap().missions.active.contains_key(&88));
    local_event(
        &mut model,
        Timestamp(at.0 + 2),
        "MissionCompleted",
        r#"{"MissionID":88,"Reward":150}"#,
        true,
    );
    assert!(!model.active().unwrap().missions.active.contains_key(&88));
}

#[cfg(windows)]
async fn drive(frontier: &mut Frontier, model: &Model, path: &Path, ctx: &egui::Context) {
    frontier.automatic = false;
    let rt = tokio::runtime::Handle::current();
    tokio::time::timeout(Duration::from_secs(3), async {
        loop {
            frontier.tick(model, Some(path), ctx, &rt);
            if !frontier.busy() {
                return;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .unwrap();
}

#[cfg(windows)]
#[tokio::test]
async fn initial_and_rotated_credentials_survive_transient_verification_without_granting_access() {
    let (api, server) = mock(vec![
        reply("POST /token ", "grant_type=authorization_code", 200,
            r#"{"access_token":"fixture-a","refresh_token":"fixture-r1","expires_in":3600,"token_type":"bearer"}"#),
        reply("GET /decode ", "Bearer fixture-a", 500, ""),
        reply("GET /decode ", "Bearer fixture-a", 200, r#"{"usr":{"customer_id":42}}"#),
        reply("POST /token ", "refresh_token=fixture-r1", 200,
            r#"{"access_token":"fixture-b","refresh_token":"fixture-r2","expires_in":3600,"token_type":"bearer"}"#),
        reply("GET /decode ", "Bearer fixture-b", 500, ""),
        // When the pending access token has expired, only the rotated credential is usable.
        reply("POST /token ", "refresh_token=fixture-r2", 200,
            r#"{"access_token":"fixture-c","refresh_token":"fixture-r3","expires_in":3600,"token_type":"bearer"}"#),
        reply("GET /decode ", "Bearer fixture-c", 403, ""),
    ]).await;
    let dir = credential_fixture();
    let model = commander_at(Timestamp::now());
    let path = Path::new("test-journals");
    let ctx = egui::Context::default();
    let rt = tokio::runtime::Handle::current();
    let mut frontier = Frontier::new(dir.clone(), true);
    frontier.api = Some(api.clone());
    drive(&mut frontier, &model, path, &ctx).await;
    let token = api
        .exchange(
            Pending::new().unwrap(),
            Zeroizing::new("fixture-code".into()),
        )
        .await;
    frontier.job = Some(Job::spawn_async(&ctx, &rt, async {
        ResultOf::Token(token, None)
    }));
    let scope = scope(&model);
    let store = Store::new(&dir, &scope);
    drive(&mut frontier, &model, path, &ctx).await;
    assert_eq!(frontier.auth_issue, Some(Error::VerificationPending));
    assert!(frontier.session.is_none() && frontier.cache.read().active_until.is_none());
    assert!(
        matches!(store.load(&scope), Ok(Stored::Refresh(value)) if value.as_str() == "fixture-r1")
    );
    frontier.limits.auth = None;
    frontier.refresh(None, &ctx, &rt);
    drive(&mut frontier, &model, path, &ctx).await;
    assert!(frontier.session.is_some());

    frontier.limits.auth = None;
    frontier.refresh(None, &ctx, &rt);
    drive(&mut frontier, &model, path, &ctx).await;
    assert_eq!(frontier.auth_issue, Some(Error::VerificationPending));
    assert!(frontier.session.is_none() && frontier.cache.read().active_until.is_none());
    assert!(
        matches!(store.load(&scope), Ok(Stored::Refresh(value)) if value.as_str() == "fixture-r2")
    );
    frontier.pending.as_mut().unwrap().expires = Instant::now();
    frontier.limits.auth = None;
    frontier.refresh(None, &ctx, &rt);
    drive(&mut frontier, &model, path, &ctx).await;
    assert_eq!(frontier.auth_issue, Some(Error::Permissions));
    assert!(frontier.session.is_none() && frontier.pending.is_none());
    assert!(matches!(store.load(&scope), Ok(Stored::Disconnected)));
    server.await.unwrap();
}

#[cfg(windows)]
#[tokio::test]
async fn queued_save_then_disconnect_survives_scope_switch_and_ignores_retired_replies() {
    let dir = credential_fixture();
    let model = commander_at(Timestamp::now());
    let original = scope(&model);
    let alternate_path = Path::new("other-source");
    let alternate = Scope::capture(&model, alternate_path).unwrap();
    let ctx = egui::Context::default();
    let mut frontier = Frontier::new(dir.clone(), true);
    frontier.change_scope(Some(original.clone()));
    frontier.disk(
        Operation::Save(Zeroizing::new("fixture-rotation".into())),
        "Saving",
        &ctx,
    );
    let saved_generation = frontier.disk_generation;
    frontier.clear(None, &ctx);
    let cleared_generation = frontier.disk_generation;
    assert!(frontier.session.is_none());
    frontier.change_scope(Some(alternate.clone()));
    frontier.disk(Operation::Load, "Loading", &ctx);
    // A previous scope's delayed reply cannot replace the current load or publish its credential.
    frontier.apply_disk(
        saved_generation,
        Reply::Loaded(Ok(Stored::Refresh(Zeroizing::new("fixture-stale".into())))),
        &ctx,
        &tokio::runtime::Handle::current(),
    );
    assert!(frontier.disk_busy);
    assert!(matches!(frontier.stored, Stored::Missing));
    drive(&mut frontier, &model, alternate_path, &ctx).await;
    assert!(frontier.disk_generation > cleared_generation && cleared_generation > saved_generation);
    assert!(matches!(frontier.stored, Stored::Missing));
    assert!(frontier.session.is_none() && frontier.cache.read().active_until.is_none());
    assert!(matches!(
        Store::new(&dir, &original).load(&original),
        Ok(Stored::Disconnected)
    ));
    assert!(matches!(
        Store::new(&dir, &alternate).load(&alternate),
        Ok(Stored::Missing)
    ));
    drive(&mut frontier, &model, Path::new("test-journals"), &ctx).await;
    assert_eq!(frontier.status(), "Disconnected");
}

#[cfg(windows)]
#[tokio::test]
async fn automatic_startup_restores_then_retrieves_and_persists_scoped_data() {
    let (api, server) = mock(vec![
        reply("POST /token ", "refresh_token=fixture-saved", 200,
            r#"{"access_token":"fixture-a","refresh_token":"fixture-next","expires_in":3600,"token_type":"bearer"}"#),
        reply("GET /decode ", "Bearer fixture-a", 200, r#"{"usr":{"customer_id":42}}"#),
        reply("GET /profile ", "Bearer fixture-a", 200, r#"{"commander":{"name":"Test Pilot","credits":1200}}"#),
        reply("GET /market ", "Bearer fixture-a", 200, r#"{"id":42,"commodities":[]}"#),
        reply("GET /shipyard ", "Bearer fixture-a", 200, r#"{"id":42}"#),
        reply("GET /fleetcarrier ", "Bearer fixture-a", 204, ""),
        reply("GET / ", "Bearer fixture-a", 200, r#"{"links":[{"href":"/journal","type":"GET"}]}"#),
        reply("POST /token ", "refresh_token=fixture-next", 200,
            r#"{"access_token":"fixture-b","refresh_token":"fixture-final","expires_in":3600,"token_type":"bearer"}"#),
        reply("GET /decode ", "Bearer fixture-b", 200, r#"{"usr":{"customer_id":42}}"#),
    ]).await;
    let path = Path::new("test-journals");
    let dir = credential_fixture();
    let model = commander_at(Timestamp::now());
    let scope = scope(&model);
    let store = Store::new(&dir, &scope);
    store.save(&scope, "fixture-saved").unwrap();
    let ctx = egui::Context::default();
    let rt = tokio::runtime::Handle::current();
    let mut frontier = Frontier::new(dir.clone(), true);
    frontier.api = Some(api);
    tokio::time::timeout(Duration::from_secs(12), async {
        loop {
            frontier.tick(&model, Some(path), &ctx, &rt);
            if !frontier.busy() && frontier.cache.read().snapshots.len() == 5 {
                break;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        assert_eq!(
            frontier.cache.read().snapshots[&Endpoint::Carrier].issue,
            Some(Error::NoData)
        );
        let mut docked = model.clone();
        local_event(&mut docked, Timestamp::now(), "Docked",
            r#"{"StarSystem":"Colonia","SystemAddress":12345,"StationName":"Jaques Station","MarketID":42}"#, false);
        frontier.dock = Some(42);
        frontier.cache.write().snapshots.entry(Endpoint::Market).or_default().set(Err(Error::NoData));
        assert!(frontier.income_market(&docked, &ctx, &rt).unwrap().contains("unsuccessful"));
        assert!(!frontier.busy());
        frontier.session.as_mut().unwrap().expires = Instant::now();
        frontier.limits.auth = None;
        loop {
            frontier.tick(&model, Some(path), &ctx, &rt);
            if !frontier.busy()
                && frontier
                    .session
                    .as_ref()
                    .is_some_and(|session| session.expires > Instant::now())
            {
                break;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .unwrap();
    server.await.unwrap();
    let mut restored = Frontier::new(dir, true);
    drive(&mut restored, &model, path, &ctx).await;
    let cache = restored.cache.read();
    assert_eq!(cache.snapshots.len(), 5);
    assert!(cache.active_until.is_none());
    assert_eq!(
        cache.snapshots[&Endpoint::Carrier].issue,
        Some(Error::NoData)
    );
}

#[test]
fn repeated_authentication_failures_back_off_and_cap_retry_delay() {
    let mut frontier = Frontier::new(PathBuf::new(), false);
    for _ in 0..20 {
        frontier.defer_auth(Error::Network);
    }
    let delay = frontier
        .limits
        .auth
        .unwrap()
        .saturating_duration_since(Instant::now());
    assert!(delay > Duration::from_secs(299) && delay <= Duration::from_secs(300));
    assert!(matches!(frontier.auth_issue, Some(Error::Network)));
}

/// Explicit local qualification only. Never open the credential or start the sync service.
#[cfg(windows)]
#[test]
#[ignore = "requires owner-authorized snapshot and journal directories"]
fn qualify_recorded_frontier_snapshot() {
    use std::io::BufRead;
    let dir = PathBuf::from(std::env::var_os("PRAETORIUM_CHECK_SNAPSHOTS").unwrap());
    let source = PathBuf::from(std::env::var_os("PRAETORIUM_CHECK_JOURNAL").unwrap());
    let mut model = Model::default();
    model.set_source_generation(1);
    let source = source.canonicalize().unwrap();
    let files = nexus_journal::list_journal_files(&source).unwrap();
    let last = files.last().unwrap().started;
    for file in files.iter().filter(|f| f.started == last) {
        let reader = std::io::BufReader::new(std::fs::File::open(&file.path).unwrap());
        for line in reader.lines().map_while(Result::ok) {
            let Some((at, event)) = nexus_journal::raw::scan_line(&line) else {
                continue;
            };
            if matches!(
                event,
                "Fileheader" | "Commander" | "LoadGame" | "FSDJump" | "Location" | "CarrierJump"
            ) {
                local_event(&mut model, at, event, &line, false);
            }
        }
    }
    let scope = Scope::capture(&model, &source).expect("verified journal identity");
    let snapshots = Store::new(&dir, &scope).read_snapshots(&scope).unwrap();
    let profile = snapshots
        .get(&Endpoint::Profile)
        .and_then(|r| r.observation.as_ref())
        .expect("recorded profile");
    let Payload::Profile(p) = &profile.payload else {
        panic!("wrong endpoint")
    };
    assert!(p.commander_name().eq_ignore_ascii_case(&scope.commander));
    let now = Timestamp::now();
    println!(
        "bound=true endpoints={} age_seconds={} source_time={} last_system={} assessment={:?}",
        snapshots.len(),
        now.secs_since(profile.received),
        profile.source_time.is_some(),
        p.system_name().is_some(),
        profile.assess(Endpoint::Profile, model.active().unwrap(), now)
    );
    let cache = Cache {
        scope: Some(scope),
        snapshots,
        active_until: None,
    };
    assert!(cache.system_check(&model).is_none() && cache.local_commander(&model).is_none());
}

#[test]
fn outage_undated_frontier_reply_cannot_retimestamp_an_observation() {
    let now = Timestamp::now();
    let model = commander_at(now);
    let scope = scope(&model);
    let profile = response(
        Endpoint::Profile,
        r#"{"commander":{"name":"Test Pilot"}}"#,
        &scope,
        now,
    );
    let mut reading = Reading::default();
    reading.set(Ok(profile.clone()));
    reading.set(Err(Error::Network));
    assert_eq!(reading.observation.as_ref().unwrap().source_time, Some(now));
    let mut late = profile.clone();
    late.received = Timestamp(now.0 + 5);
    late.source_time = None;
    reading.set(Ok(late));
    assert_eq!(reading.issue, Some(Error::Incomplete));
    assert_eq!(reading.last_success, Some(now));
    reading.set(Ok(profile));
    assert!(reading.issue.is_none());
}

#[cfg(windows)]
#[tokio::test(flavor="multi_thread", worker_threads=2)]
async fn upgrade_close_drains_rotation_and_client_refusal_does_not_revoke() {
    let (api, server) = mock(vec![
        reply("POST /token ", "refresh_token=fixture-before", 200,
            r#"{"access_token":"fixture-a","refresh_token":"fixture-after","expires_in":3600,"token_type":"bearer"}"#),
        reply("POST /token ", "refresh_token=fixture-after", 401, "proxy error"),
        reply("POST /token ", "refresh_token=fixture-after", 400, r#"{"error":"invalid_grant"}"#),
    ]).await;
    let dir=credential_fixture();
    let model=commander_at(Timestamp::now());
    let scope=scope(&model);
    let store=Store::new(&dir,&scope);
    store.save(&scope,"fixture-before").unwrap();
    let ctx=egui::Context::default();
    let rt=tokio::runtime::Handle::current();
    let path=Path::new("test-journals");
    let mut first=Frontier::new(dir.clone(),true);
    first.api=Some(api.clone());
    drive(&mut first,&model,path,&ctx).await;
    first.refresh(None,&ctx,&rt);
    first.finish_refresh();
    drop(first);
    assert!(matches!(store.load(&scope),Ok(Stored::Refresh(v)) if v.as_str()=="fixture-after"));
    let mut next=Frontier::new(dir,true);
    next.api=Some(api);
    drive(&mut next,&model,path,&ctx).await;
    next.refresh(None,&ctx,&rt);
    drive(&mut next,&model,path,&ctx).await;
    assert_eq!(next.auth_issue,Some(Error::RenewalUnauthorized));
    assert!(next.limits.auth.unwrap().saturating_duration_since(Instant::now()).as_secs() >= 55);
    next.limits.auth = None;
    next.refresh(None,&ctx,&rt);
    drive(&mut next,&model,path,&ctx).await;
    assert_eq!(next.auth_issue,Some(Error::AuthorizationExpired));
    assert!(next.session.is_none() && next.cache.read().active_until.is_none());
    assert!(matches!(store.load(&scope),Ok(Stored::Refresh(v)) if v.as_str()=="fixture-after"));
    server.await.unwrap();
}
