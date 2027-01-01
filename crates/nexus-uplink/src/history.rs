//! Explicit recovery under the application's exclusive profile lock. Never inject
//! replay into the live stream. Only EDSM visits have a comparable remote log.
use super::*;
use crate::context::ContextTracker;
use anyhow::{Context, Result, ensure};
use std::{collections::BTreeMap, io::BufRead};

const LOGS: &str = "https://www.edsm.net/api-logs-v1/get-logs";
const WEEK: i64 = 7 * 86400;

#[derive(Default)]
struct Scan {
    records: usize,
    skipped: usize,
    astro: HashSet<String>,
    other: usize,
    jumps: BTreeMap<i64, Option<EdsmItem>>,
}

fn scan(
    dir: &Path,
    fid: &str,
    owner: &str,
    creds: &crate::EdsmCredentials,
    discard: &HashSet<String>,
) -> Result<Scan> {
    let mut out = Scan::default();
    let now = Timestamp::now().0;
    for file in nexus_journal::list_journal_files(dir)? {
        let mut session = Session::new();
        let mut tracker = ContextTracker::new();
        let mut bound = false;
        let mut header = false;
        if !file.path.symlink_metadata()?.is_file() {
            continue;
        }
        for line in std::io::BufReader::new(std::fs::File::open(file.path)?).split(b'\n') {
            let line = line?;
            let Some(ev) = std::str::from_utf8(&line)
                .ok()
                .and_then(|s| parse_object(s.trim_start_matches('\u{feff}')))
            else {
                if !line.is_empty() {
                    bound = false;
                    out.skipped += 1;
                }
                continue;
            };
            let Some(name) = ev.get("event").and_then(Value::as_str) else {
                bound = false;
                continue;
            };
            session.apply(name, &ev);
            tracker.apply_json(name, &ev);
            let ctx = tracker.context();
            match name {
                "Fileheader" => {
                    bound = false;
                    header = session.is_live_galaxy(ctx) && !session.is_beta(ctx);
                }
                "Commander" | "NewCommander" | "Shutdown" | "ClearSavedGame" => bound = false,
                "LoadGame" => {
                    bound = header
                        && ev.get("FID").and_then(Value::as_str) == Some(fid)
                        && ev.get("Commander").and_then(Value::as_str) == Some(owner)
                }
                _ => {}
            }
            let Some(ts) = ev
                .get("timestamp")
                .and_then(Value::as_str)
                .and_then(Timestamp::parse)
            else {
                out.skipped += 1;
                continue;
            };
            if !bound
                || ts.0 <= 0
                || ts.0 > now - 3600
                || session.blocked(Some(&ev)).is_some()
                || session.is_beta(ctx)
                || !session.is_live_galaxy(ctx)
                || session.fid(ctx) != Some(fid)
                || session.cmdr(ctx) != Some(owner)
            {
                out.skipped += 1;
                continue;
            }
            out.records += 1;
            if let Some(filtered) = edastro::filter_event(name, &ev) {
                out.astro.insert(serde_json::to_string(&Key::new(
                    owner, ts, &filtered, false,
                ))?);
            }
            if edsm::is_discarded(discard, name) {
                continue;
            }
            if name != "FSDJump" {
                out.other += 1;
                continue;
            }
            let (version, build) = session.game_version(ctx);
            let valid = session.location(ctx).is_some_and(|l| {
                crate::geo::star_pos_matches_address(l.system_address, l.star_pos)
            }) && !build.trim().is_empty()
                && ev.get("timestamp") == Some(&json!(ts.to_iso()))
                && !ev.keys().any(|k| {
                    k.starts_with('_')
                        || matches!(k.as_str(), "FID" | "Commander" | "Message" | "ApiKey")
                });
            let item = valid.then(|| EdsmItem {
                cmdr: owner.to_owned(),
                game_version: version.into(),
                game_build: build.into(),
                cred: fingerprint(&[&creds.commander_name, &creds.api_key]),
                event: name.into(),
                event_time: ts,
                queued_at: Timestamp::now(),
                urgent: true,
                json: Value::Object(edsm::with_transient_fields(&ev, ctx)).to_string(),
            });
            out.jumps
                .entry(ts.0)
                .and_modify(|old| {
                    if old.as_ref().map(|i| &i.json) != item.as_ref().map(|i| &i.json) {
                        *old = None;
                    }
                })
                .or_insert(item);
        }
    }
    Ok(out)
}

fn date(s: &Value) -> Option<i64> {
    let raw = s.as_str()?;
    let t = Timestamp::parse(raw)?;
    (t.to_chrono().format("%Y-%m-%d %H:%M:%S").to_string() == raw).then_some(t.0)
}
fn visits(reply: &Value, end: i64) -> Option<Vec<(i64, String)>> {
    if reply["msgnum"] != 100
        || date(&reply["startDateTime"])? != end - WEEK
        || date(&reply["endDateTime"])? != end
    {
        return None;
    }
    reply["logs"]
        .as_array()?
        .iter()
        .map(|row| {
            let at = date(&row["date"])?;
            let name = row["system"].as_str()?.trim();
            ((end - WEEK..=end).contains(&at) && !name.is_empty()).then(|| (at, name.to_owned()))
        })
        .collect()
}

fn summary(base: &Path, text: String) -> Result<()> {
    std::fs::create_dir_all(base)?;
    let tmp = base.join("history.tmp");
    std::fs::write(&tmp, text)?;
    std::fs::rename(tmp, base.join("history.txt"))?;
    Ok(())
}

fn outcome(at: i64, system: &str, logs: &[(i64, String)]) -> &'static str {
    if logs
        .iter()
        .any(|(t, n)| *t == at && system.eq_ignore_ascii_case(n))
    {
        "present"
    } else if logs.iter().any(|(t, n)| {
        (*t - at).abs() <= 300 || system.eq_ignore_ascii_case(n) && (*t - at).abs() <= 86400
    }) {
        "ambiguous"
    } else {
        "missing"
    }
}

/// Called only by an explicit, exclusive, owner-authorized run. A separate
/// durable checkpoint stores no payloads. The existing spool owns all sends.
pub async fn recover(
    profile: &Path,
    source: &Path,
    fid: &str,
    owner: &str,
    cfg: UplinkConfig,
    unchanged: impl Fn() -> bool,
) -> Result<()> {
    let creds = cfg.edsm_sending().context("EDSM disabled")?;
    ensure!(
        !cfg.grants[1].is_empty()
            && !fid.is_empty()
            && !owner.is_empty()
            && creds.journal_commander().eq_ignore_ascii_case(owner)
    );
    let root = profile.join("uplink");
    let partition = |file| root.join(Service::<EdsmItem>::partition(&cfg, file));
    let base = partition("edsm.jsonl");
    std::fs::create_dir_all(&base)?;
    let db = rusqlite::Connection::open(base.join("history.sqlite"))?;
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS visits(at INTEGER PRIMARY KEY,state TEXT,checked INTEGER);
        CREATE TABLE IF NOT EXISTS pace(id INTEGER PRIMARY KEY,until INTEGER);",
    )?;
    summary(&base, "Historical recovery incomplete. Waiting for verified EDSM lists and account history. Rerun recovery to resume.".into())?;
    let wire = ReqwestTransport::new(&cfg.user_agent())?;
    let list = wire
        .send(HttpRequest::get(edsm::DISCARD_URL, Duration::from_secs(20)))
        .await?;
    ensure!(list.is_success());
    let discard: HashSet<String> = serde_json::from_str(&list.body)?;
    ensure!(!discard.is_empty());
    let scan = scan(source, fid, owner, creds, &discard)?;
    ensure!(scan.records > 0);
    if cfg.eddn_enabled() && !cfg.grants[0].is_empty() {
        summary(
            &partition("eddn.jsonl"),
            format!(
                "History · {} records kept local. EDDN accepts live events only. No historical submissions.",
                scan.records
            ),
        )?;
    }
    if cfg.edastro_enabled() && !cfg.grants[3].is_empty() {
        let astro = partition("edastro.jsonl");
        // Only request public capability metadata. No historical payload is
        // transmitted even if the provider currently accepts that event live.
        if let Ok(resp) = wire
            .send(HttpRequest::get(
                edastro::ACCEPTING_URL,
                Duration::from_secs(20),
            ))
            .await
            && resp.is_success()
            && let Ok(events) = serde_json::from_str::<Vec<String>>(&resp.body)
            && !events.is_empty()
            && events.iter().all(|s| !s.trim().is_empty())
        {
            let cache = ListCache {
                fetched: Timestamp::now(),
                events,
            };
            let tmp = root.join("edastro-accepting.tmp");
            std::fs::write(&tmp, serde_json::to_vec(&cache)?)?;
            std::fs::rename(tmp, root.join("edastro-accepting.json"))?;
        }
        let mut prior = HashSet::new();
        for path in [
            root.join("edastro.jsonl.receipts"),
            astro.join("edastro.jsonl.receipts"),
        ] {
            if !path.try_exists()? {
                continue;
            }
            for line in std::io::BufReader::new(std::fs::File::open(path)?).lines() {
                let receipt: Value = serde_json::from_str(&line?)?;
                if receipt["state"] == "accepted" {
                    let key: Key = serde_json::from_value(receipt["key"].clone())?;
                    prior.insert(serde_json::to_string(&key)?);
                }
            }
        }
        let accepted = scan.astro.intersection(&prior).count();
        summary(
            &astro,
            format!(
                "History · {accepted} prior receipts matched, {} unresolved. No verified historical channel. {} skipped, 0 submitted.",
                scan.astro.len() - accepted,
                scan.records - scan.astro.len() + scan.skipped
            ),
        )?;
    }
    let mut prior = HashSet::new();
    // A receipt outside this grant cannot establish acceptance here, but it
    // prevents another submission when credentials were changed or rotated.
    for entry in std::fs::read_dir(&root)? {
        let path = entry?.path();
        if path.is_dir() {
            if path.symlink_metadata()?.file_type().is_symlink() {
                continue;
            }
            let spool = path.join("edsm.jsonl.db");
            if spool.try_exists()? {
                let local = rusqlite::Connection::open_with_flags(
                    spool,
                    rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
                )?;
                let mut stmt=local.prepare("SELECT token FROM pending UNION SELECT token FROM final UNION SELECT token FROM decisions")?;
                let mut rows = stmt.query([])?;
                while let Some(row) = rows.next()? {
                    let key: Value = serde_json::from_str(&row.get::<_, String>(0)?)?;
                    if key["owner"] == fingerprint(&[owner]) && key["event"] == "FSDJump" {
                        prior.insert(key["at"].as_i64().context("invalid visit receipt")?);
                    }
                }
            }
        }
        let receipts = if path.is_dir() {
            path.join("edsm.jsonl.receipts")
        } else {
            path
        };
        if receipts
            .file_name()
            .is_some_and(|n| n == "edsm.jsonl.receipts")
            && receipts.try_exists()?
        {
            for line in std::io::BufReader::new(std::fs::File::open(receipts)?).lines() {
                let r: Value = serde_json::from_str(&line?)?;
                if r["key"]["owner"] == fingerprint(&[owner]) && r["key"]["event"] == "FSDJump" {
                    prior.insert(r["key"]["at"].as_i64().context("invalid receipt")?);
                }
            }
        }
    }
    let mut known = 0;
    let mut unresolved = scan.other;
    let mut missing = Vec::new();
    let mut logs = Vec::new();
    let mut end = 0;

    for (&at, item) in &scan.jumps {
        let Some(item) = item else {
            unresolved += 1;
            continue;
        };
        // Only confirmed positive matches are reusable. Missing visits always
        // need another read in case the owner imported journals while stopped.
        if db.query_row(
            "SELECT EXISTS(SELECT 1 FROM visits WHERE at=? AND state='present')",
            [at],
            |r| r.get::<_, bool>(0),
        )? {
            known += 1;
            continue;
        }
        if end < at + 300 {
            end = (at + WEEK - 300).min(Timestamp::now().0);
            let until: i64 =
                db.query_row("SELECT coalesce(max(until),0) FROM pace", [], |r| r.get(0))?;
            let delay = until - Timestamp::now().0;
            ensure!(delay <= 12, "provider cooldown");
            if delay > 0 {
                tokio::time::sleep(Duration::from_secs(delay as u64)).await;
            }
            ensure!(unchanged());
            db.execute("INSERT OR REPLACE INTO pace VALUES(1,unixepoch()+11)", [])?;
            let date = Timestamp(end)
                .to_chrono()
                .format("%Y-%m-%d %H:%M:%S")
                .to_string();
            let body = form_urlencode(&[
                ("commanderName", creds.commander_name.trim()),
                ("apiKey", creds.api_key.trim()),
                ("endDateTime", &date),
            ]);
            let resp = wire
                .send(
                    HttpRequest::post(LOGS, body.into_bytes(), Duration::from_secs(20))
                        .header("Content-Type", "application/x-www-form-urlencoded"),
                )
                .await?;
            if let Some(wait) = edsm::rate_limit_wait(&resp, Timestamp::now()) {
                db.execute("UPDATE pace SET until=unixepoch()+?", [wait.max(11) as i64])?;
            }
            ensure!(resp.is_success());
            logs = visits(&serde_json::from_str(&resp.body)?, end)
                .context("incomplete EDSM window")?;
        }
        let event: Value = serde_json::from_str(&item.json)?;
        let name = event["StarSystem"].as_str().context("system")?;
        let mut state = outcome(at, name, &logs);
        if state == "present" {
            known += 1;
        } else if state == "ambiguous"
            || prior.contains(&at)
            || db.query_row(
                "SELECT EXISTS(SELECT 1 FROM visits WHERE at=? AND state='admitted')",
                [at],
                |r| r.get::<_, bool>(0),
            )?
        {
            unresolved += 1;
            state = "ambiguous";
        } else {
            missing.push(item.clone());
        }
        db.execute("INSERT INTO visits VALUES(?,?,unixepoch()) ON CONFLICT(at) DO UPDATE SET state=excluded.state,checked=excluded.checked WHERE visits.state NOT IN ('present','admitted')",
            rusqlite::params![at,state])?;
        summary(
            &base,
            format!(
                "History · checking {} jumps. {known} found, {} possible gaps. Other event types lack individual history.",
                scan.jumps.len(),
                missing.len()
            ),
        )?;
    }
    ensure!(unchanged());
    let skipped = scan.skipped + scan.records.saturating_sub(scan.other + scan.jumps.len());
    if known == 0 {
        unresolved += missing.len();
        missing.clear();
    }
    let mut only = cfg.clone();
    only.eddn = false;
    only.edsm_paused = true;
    only.inara = None;
    only.edastro = false;
    let u = Uplink::with_transport(
        only,
        profile,
        &tokio::runtime::Handle::current(),
        Arc::new(wire),
    );
    let svc = &u.shared.edsm;
    let mut tokens = Vec::new();
    for mut item in missing {
        ensure!(unchanged());
        item.queued_at = Timestamp::now();
        let token = serde_json::to_string(&item.key())?;
        let at = item.event_time.0;
        let mut queue = svc.queue.lock();
        ensure!(queue.recover());
        if !queue.known(&token) {
            let key = item.key();
            ensure!(queue.admit(item, Some(&token)));
            svc.ledger.lock().record(key, "historical queued", None);
        }
        db.execute("UPDATE visits SET state='admitted' WHERE at=?", [at])?;
        tokens.push(token);
    }
    ensure!(unchanged());
    let mut resumed = u.config();
    resumed.edsm_paused = false;
    u.set_config(resumed);
    svc.wake();
    let started = Instant::now();
    loop {
        if !unchanged() {
            u.set_config(UplinkConfig::default());
            anyhow::bail!("scope changed")
        }
        let mut ack = 0;
        let mut rejected = 0;
        let mut pending = 0;
        let mut other = 0;
        {
            let q = svc.queue.lock();
            for token in &tokens {
                match q.delivery(token)?.as_str() {
                    "accepted" => ack += 1,
                    "rejected" | "rejected batch" => rejected += 1,
                    "pending" => pending += 1,
                    _ => other += 1,
                }
            }
        }
        summary(
            &base,
            format!(
                "Jump history · {} checked · {known} present · {ack} acknowledged · {rejected} rejected · {pending} pending · {} unresolved jumps. Other records · {} without event-level history · {skipped} skipped. Checked {}.",
                scan.jumps.len(),
                (unresolved - scan.other) + other,
                scan.other,
                Timestamp::now().to_iso()
            ),
        )?;
        if pending == 0 || started.elapsed() > Duration::from_secs(240) {
            break;
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
    Ok(())
}

#[test]
fn manual_visits_and_uncertain_windows_are_never_gaps() {
    let end = Timestamp::parse("2026-12-28 00:00:00").unwrap().0;
    let mut v = json!({"msgnum":100,"startDateTime":"2026-12-21 00:00:00","endDateTime":"2026-12-28 00:00:00","logs":[{"date":"2026-12-27 00:00:00","system":"Sol"}]});
    let rows = visits(&v, end).unwrap();
    assert_eq!(outcome(end - 86400, "Sol", &rows), "present");
    assert_eq!(outcome(end - 86401, "Sol", &rows), "ambiguous");
    assert_eq!(outcome(end - 50000, "Achenar", &rows), "missing");
    v["logs"][0]["date"] = Value::Null;
    assert!(visits(&v, end).is_none());
    assert!(visits(&v, end + 1).is_none());
}

#[test]
fn historical_scan_requires_ownership_preserves_time_and_never_admits_station_data() {
    let dir = crate::queue::tests::TempDir::new("visits");
    let path = dir.0.join("Journal.2025-02-01T000000.01.log");
    let lines = [
        json!({"event":"Fileheader","gameversion":"4.4.1.1","build":"abc","part":1}),
        json!({"event":"LoadGame","FID":"F1","Commander":"Test","ShipID":12}),
        json!({"event":"Market","MarketID":24}),
        json!({"event":"Docked","MarketID":24}),
        json!({"event":"FSDJump","StarSystem":"Synuefe BR-L c24-23","StarPos":[220.96875,-124.81250,-12.59375],"SystemAddress":6406446944978u64}),
        json!({"event":"FSDJump","Multicrew":true}),
    ];
    let text = lines
        .into_iter()
        .enumerate()
        .map(|(i, mut row)| {
            row["timestamp"] = json!(format!("2025-02-01T00:00:0{i}Z"));
            row.to_string()
        })
        .collect::<Vec<_>>()
        .join("\n");
    std::fs::write(path, text).unwrap();
    let creds = crate::EdsmCredentials::default();
    let read = |fid, discard| scan(&dir.0, fid, "Test", &creds, &discard).unwrap();
    let own = read("F1", HashSet::new());
    assert_eq!(own.astro.len(), 1);
    assert_eq!(own.jumps.len(), 1);
    let it = own.jumps.values().next().unwrap().as_ref().unwrap();
    let wire: Value = serde_json::from_str(&it.json).unwrap();
    assert_eq!(wire["timestamp"], "2025-02-01T00:00:04Z");
    assert_eq!(wire["_shipId"], 12);
    assert!(wire["_marketId"].is_null());
    assert!(read("F2", HashSet::new()).jumps.is_empty());
    assert!(
        read("F1", HashSet::from(["FSDJump".into()]))
            .jumps
            .is_empty()
    );
}
