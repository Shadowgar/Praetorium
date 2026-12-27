//! Local reference index and personal observations. No network or upload capability.
use anyhow::{Result, ensure};
use nexus_journal::Timestamp;
use nexus_model::Model;
use rusqlite::{Connection, params};
use std::{
    path::{Path, PathBuf},
    sync::{Mutex, OnceLock},
};
static DB: OnceLock<PathBuf> = OnceLock::new();
static ACTIVE: Mutex<Option<(u64, u64, String)>> = Mutex::new(None);

pub fn catalog() -> &'static [(usize, String, String)] {
    static SOURCES: OnceLock<Vec<(usize, String, String)>> = OnceLock::new();
    SOURCES.get_or_init(|| {
        serde_json::from_str(include_str!("sources.json")).expect("bundled integration registry")
    })
}
pub fn source(name: &str) -> Option<usize> {
    catalog()
        .iter()
        .find(|r| r.1.eq_ignore_ascii_case(name))
        .map(|r| r.0)
}
pub fn connection() -> Option<Connection> {
    Connection::open(DB.get()?).ok()
}
pub(crate) fn open(path: &Path) -> Result<Connection> {
    let mut db = Connection::open(path)?;
    let rev: i64 = db.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    ensure!(rev <= 1, "Newer local index");
    let tx = db.transaction()?;
    tx.execute_batch(
        "CREATE TABLE IF NOT EXISTS facts(
        owner TEXT NOT NULL,topic TEXT NOT NULL,source INTEGER NOT NULL,revision TEXT NOT NULL,
        observed INTEGER NOT NULL,confidence TEXT NOT NULL,detail TEXT NOT NULL,
        PRIMARY KEY(owner,topic,source));
        CREATE TABLE IF NOT EXISTS balances(owner TEXT PRIMARY KEY, checkpoint BLOB NOT NULL);
        PRAGMA user_version=1;",
    )?;
    // Compatibility is independent of ownership and local stock.
    tx.execute("INSERT INTO facts VALUES('',?,-2,?,?,'published compatibility',?)
        ON CONFLICT(owner,topic,source) DO UPDATE SET detail=excluded.detail,revision=excluded.revision,observed=excluded.observed
        WHERE excluded.revision<>facts.revision OR excluded.detail<>facts.detail",
        params!["Nomad vessel hangar","Operations 2026-07-01",1782864000i64,
        "Nomad (lander01) · deploy from a compatible Mk I or Mk II vessel hangar. Check hull and slot restrictions. Vehicle stock, unlocks and installed craft are separate evidence."])?;
    // Reconcile only this client-owned source. Leave personal and provider facts untouched.
    tx.execute_batch("CREATE TEMP TABLE active_guides(topic TEXT PRIMARY KEY)")?;
    for (ordinal, (title, body)) in nexus_ai::knowledge::sections().enumerate() {
        let topic = format!("{title} · section {}", ordinal + 1);
        let digest = nexus_update::sha256_bytes(&[title.as_bytes(), body.as_bytes()]);
        let revision = digest[..8]
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>();
        tx.execute("INSERT INTO active_guides VALUES(?)", [&topic])?;
        tx.execute("INSERT INTO facts VALUES('',?,-3,?,?,'bundled guidance, game version unverified',?)
          ON CONFLICT(owner,topic,source) DO UPDATE SET detail=excluded.detail,revision=excluded.revision,observed=excluded.observed
          WHERE facts.revision<>excluded.revision OR facts.detail<>excluded.detail",
          params![topic,revision,Timestamp::now().0,body])?;
    }
    tx.execute_batch("DELETE FROM facts WHERE owner='' AND source=-3 AND topic NOT IN (SELECT topic FROM active_guides);
        DROP TABLE active_guides;")?;
    for s in nexus_data::exobio::all_species() {
        let detail = format!(
            "{} · {} Cr base · {} m colony range · bonus unconfirmed",
            s.name, s.value, s.colony_range_m
        );
        let digest = nexus_update::sha256_bytes(&[s.codex.as_bytes(), detail.as_bytes()]);
        let rev = digest[..8]
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>();
        tx.execute("INSERT INTO facts VALUES('',?,-1,?,?,'bundled reference',?)
            ON CONFLICT(owner,topic,source) DO UPDATE SET detail=excluded.detail,revision=excluded.revision,observed=excluded.observed WHERE facts.revision<>excluded.revision",
            params![s.name,rev,Timestamp::now().0,detail])?;
    }
    tx.commit()?;
    Ok(db)
}
pub fn start(dir: &Path) {
    let path = dir.join("knowledge.sqlite3");
    if open(&path).is_ok() {
        let _ = DB.set(path);
    } else {
        tracing::warn!("Local Codex unavailable. Using bundled data");
    }
}
pub fn owner(fid: &str, source: &str) -> String {
    nexus_update::sha256_bytes(&[fid.as_bytes(), b"\0", source.as_bytes()])
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
type Entry = (String, String, i64);
fn ingest(db: &mut Connection, owner: &str, entries: &[Entry]) -> Result<()> {
    ensure!(!owner.is_empty());
    let tx = db.transaction()?;
    for (topic, detail, at) in entries {
        ensure!(!topic.trim().is_empty() && *at > 0);
        tx.execute("INSERT INTO facts VALUES(?,?,15,'CodexEntry/v1',?,'journal observation',?)
            ON CONFLICT(owner,topic,source) DO UPDATE SET observed=excluded.observed,detail=excluded.detail
            WHERE excluded.observed>=facts.observed AND (excluded.detail<>facts.detail OR excluded.observed<>facts.observed)",
            params![owner,topic,at,detail])?;
    }
    tx.commit()?;
    Ok(())
}
pub fn tick(model: &Model, source: Option<&Path>) {
    if DB.get().is_none() {
        return;
    }
    let mut active = ACTIVE.lock().unwrap();
    let Some(((fid, gs), dir)) = model.verified_fid().zip(model.active()).zip(source) else {
        *active = None;
        return;
    };
    let scope = (model.source_generation(), model.active_generation());
    if active.as_ref().is_none_or(|a| (a.0, a.1) != scope) {
        *active = Some((scope.0, scope.1, owner(fid, &dir.to_string_lossy())));
    }
    let key = active.as_ref().unwrap().2.clone();
    let records = &gs.exploration.codex;
    static PROGRESS: Mutex<Option<(u64, u64, usize)>> = Mutex::new(None);
    let Ok(mut last) = PROGRESS.try_lock() else {
        return;
    };
    let start = last
        .filter(|v| (v.0, v.1) == scope && v.2 <= records.len())
        .map_or(0, |v| v.2);
    if start == records.len() {
        return;
    }
    let end = (start + 128).min(records.len());
    let rows: Vec<_> = records[start..end]
        .iter()
        .filter(|r| !r.name.is_empty() && !r.ts.is_zero())
        .map(|r| {
            (
                format!("{} · {} · {:?} · {}", r.name, r.system, r.body_id, r.ts.0),
                format!("{} in {} · {} · {}", r.name, r.system, r.region, r.category),
                r.ts.0,
            )
        })
        .collect();
    *last = Some((scope.0, scope.1, end));
    static BUSY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    use std::sync::atomic::Ordering;
    if BUSY.swap(true, Ordering::AcqRel) {
        *last = Some((scope.0, scope.1, start));
        return;
    }
    std::thread::spawn(move || {
        if connection().is_none_or(|mut db| ingest(&mut db, &key, &rows).is_err()) {
            *PROGRESS.lock().unwrap() = None;
            tracing::warn!("Codex checkpoint unavailable");
        }
        BUSY.store(false, Ordering::Release);
    });
}
fn search(db: &Connection, key: &str, query: &str) -> Result<Vec<String>> {
    let query = query.trim();
    if query.is_empty() {
        return Ok(vec![]);
    }
    let mut stmt=db.prepare("SELECT topic,source,revision,observed,confidence,detail,
       EXISTS(SELECT 1 FROM facts b WHERE b.topic=f.topic AND b.owner=f.owner AND b.source<>f.source AND b.detail<>f.detail)
       FROM facts f WHERE owner IN ('',?1) AND (instr(lower(topic),?2)>0 OR instr(lower(detail),?2)>0)
       ORDER BY (source=-3), (owner=''),observed DESC,topic LIMIT 8")?;
    let rows = stmt.query_map(params![key, query.to_lowercase()], |r| {
        let id = r.get::<_, i64>(1)?;
        let source = match id {
            15 => "Elite journal",
            -1 => "Praetorium species table",
            -2 => "Frontier",
            -3 => "Praetorium guide",
            _ => catalog()
                .iter()
                .find(|r| r.0 as i64 == id)
                .map_or("Other reference", |r| r.1.as_str()),
        };
        let age = Timestamp::now().0.saturating_sub(r.get(3)?);
        let freshness = if age < 0 {
            "future timestamp · age unverified".to_string()
        } else {
            let what = match id {
                15 => "observed",
                -2 => "published",
                _ => "indexed (source age unknown)",
            };
            format!("{what} {} days ago", age / 86400)
        };
        let conflict = if r.get::<_, bool>(6)? {
            " · conflicting sources"
        } else {
            ""
        };
        let detail = r.get::<_, String>(5)?;
        let text = if id == -3 {
            let start = detail
                .lines()
                .position(|line| line.to_lowercase().contains(&query.to_lowercase()))
                .unwrap_or_default();
            let excerpt = detail.lines().skip(start).collect::<Vec<_>>().join("\n");
            format!(
                "{} · {}",
                r.get::<_, String>(0)?,
                excerpt.chars().take(420).collect::<String>()
            )
        } else {
            detail
        };
        Ok(format!(
            "{} · {source} {} · {freshness} · {}{conflict}",
            text,
            r.get::<_, String>(2)?,
            r.get::<_, String>(4)?
        ))
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}
pub fn lookup(model: Option<&Model>, q: &str) -> Vec<String> {
    let q = q.trim();
    if q.is_empty() {
        return vec![];
    }
    let key = model
        .filter(|m| m.verified_fid().is_some())
        .and_then(|m| {
            ACTIVE
                .lock()
                .ok()?
                .as_ref()
                .filter(|v| (v.0, v.1) == (m.source_generation(), m.active_generation()))
                .map(|v| v.2.clone())
        })
        .unwrap_or_default();
    let mut rows = connection()
        .and_then(|db| search(&db, &key, q).ok())
        .unwrap_or_default();
    if rows.is_empty() {
        if let Some(s) = nexus_data::exobio::species(q) {
            rows.push(format!(
                "{} · {} Cr base · bundled fallback · source age unknown",
                s.name, s.value
            ));
        } else if !q.is_empty() {
            rows.extend(
                nexus_ai::knowledge::search(q, 2)
                    .into_iter()
                    .map(|(title, text)| {
                        format!(
                            "Bundled guide · {} · {title} · age unknown\n{}",
                            env!("CARGO_PKG_VERSION"),
                            text.chars().take(480).collect::<String>()
                        )
                    }),
            );
        }
    }
    rows
}
#[test]
fn restart_and_interrupted_ingestion() {
    let path = std::env::temp_dir().join(format!("praet-codex-{}.db", std::process::id()));
    let mut db = open(&path).unwrap();
    assert_eq!(catalog().len(), 60);
    let count = |db: &Connection| {
        db.query_row("SELECT count(*) FROM facts WHERE source=-3", [], |r| {
            r.get::<_, i64>(0)
        })
        .unwrap()
    };
    assert_eq!(count(&db), nexus_ai::knowledge::section_count() as i64);
    assert!(
        search(&db, "", "engineering")
            .unwrap()
            .iter()
            .any(|s| s.contains("Praetorium guide"))
    );
    db.execute(
        "INSERT INTO facts VALUES('','obsolete',-3,'old',1,'old','old')",
        [],
    )
    .unwrap();
    db.execute("UPDATE facts SET detail='damaged' WHERE source=-3", [])
        .unwrap();
    assert!(search(&db, "", "Nomad").unwrap()[0].contains("Frontier Operations 2026-07-01"));
    assert!(search(&db, "", "  ").unwrap().is_empty());
    assert!(!search(&db, "", "Tectonicas").unwrap().is_empty());
    let row = (
        "alpha test".to_owned(),
        "personal discovery".to_owned(),
        123,
    );
    assert!(
        ingest(
            &mut db,
            "A",
            &[row.clone(), ("".into(), "invalid".into(), 1)]
        )
        .is_err()
    );
    assert!(search(&db, "A", "alpha test").unwrap().is_empty());
    ingest(&mut db, "A", &[row.clone(), row]).unwrap();
    drop(db);
    let db = open(&path).unwrap();
    assert_eq!(count(&db), nexus_ai::knowledge::section_count() as i64);
    assert_eq!(
        db.query_row(
            "SELECT count(*) FROM facts WHERE source=-3 AND detail='damaged'",
            [],
            |r| r.get::<_, i64>(0)
        )
        .unwrap(),
        0
    );
    assert_eq!(search(&db, "A", "alpha test").unwrap().len(), 1);
    assert!(search(&db, "B", "alpha test").unwrap().is_empty());
    let mut db = db;
    ingest(
        &mut db,
        "A",
        &[("alpha test".into(), "new observation".into(), 125)],
    )
    .unwrap();
    ingest(&mut db, "A", &[("alpha test".into(), "older".into(), 123)]).unwrap();
    assert!(search(&db, "A", "alpha test").unwrap()[0].contains("new observation"));
    db.execute(
        "INSERT INTO facts VALUES('A','alpha test',2,'rev',124,'fixture','contradiction')",
        [],
    )
    .unwrap();
    assert!(
        search(&db, "A", "alpha test")
            .unwrap()
            .iter()
            .all(|s| s.contains("conflicting sources"))
    );
    assert!(search(&db, "B", "alpha test").unwrap().is_empty());
    drop(db);
    let _ = std::fs::remove_file(path);
}
