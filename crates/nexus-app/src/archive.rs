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
        CREATE TABLE IF NOT EXISTS reference_history(
          topic TEXT,source INTEGER,revision TEXT,observed INTEGER,confidence TEXT,detail TEXT,retired INTEGER);
        CREATE TRIGGER IF NOT EXISTS reference_changed BEFORE UPDATE ON facts
          WHEN OLD.owner='' AND OLD.source<0 AND (NEW.revision<>OLD.revision OR NEW.detail<>OLD.detail)
          BEGIN INSERT INTO reference_history VALUES(OLD.topic,OLD.source,OLD.revision,OLD.observed,OLD.confidence,OLD.detail,unixepoch()); END;
        CREATE TRIGGER IF NOT EXISTS reference_retired BEFORE DELETE ON facts
          WHEN OLD.owner='' AND OLD.source<0
          BEGIN INSERT INTO reference_history VALUES(OLD.topic,OLD.source,OLD.revision,OLD.observed,OLD.confidence,OLD.detail,unixepoch()); END;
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
    reconcile_catalogue(&tx)?;
    tx.commit()?;
    Ok(db)
}
fn reconcile_catalogue(tx: &Connection) -> Result<()> {
    use nexus_data::{commodities, engineering, fitting, materials};
    tx.execute_batch(
        "CREATE TEMP TABLE active_reference(source INTEGER,topic TEXT,PRIMARY KEY(source,topic))",
    )?;
    let mut mark = tx.prepare("INSERT INTO active_reference VALUES(?,?)")?;
    let mut upsert=tx.prepare("INSERT INTO facts VALUES('',?,?,?,?, 'bundled catalogue, game version and availability unverified',?)
        ON CONFLICT(owner,topic,source) DO UPDATE SET detail=excluded.detail,revision=excluded.revision,observed=excluded.observed,confidence=excluded.confidence
        WHERE facts.revision<>excluded.revision OR facts.detail<>excluded.detail OR facts.confidence<>excluded.confidence")?;
    let now = Timestamp::now().0;
    let mut records = std::collections::BTreeMap::new();
    let mut add = |id: i64, title: String, detail: String| -> Result<()> {
        records
            .entry((id, title))
            .or_insert_with(std::collections::BTreeSet::new)
            .insert(detail);
        Ok(())
    };
    for h in fitting::hulls() {
        add(
            -4,
            format!("{} · {}", h.name, h.symbol),
            format!(
                "{} · {} pad · {:.0} t hull · {:.0} Cr stock · Mk II vessel hangar support {}",
                h.manufacturer, h.pad, h.hull_mass, h.retail_cost, h.vessel_hangars_mk2
            ),
        )?;
    }
    for m in fitting::modules() {
        add(
            -5,
            format!(
                "{} · {} · {} · {}/{}",
                m.display_name(),
                m.symbol,
                if m.pre_engineered {
                    m.name.as_deref().unwrap_or("special variant")
                } else {
                    "standard"
                },
                m.grp,
                m.variant_id()
            ),
            format!(
                "Class {}{} · {:.2} t · {:.2} MW draw · {} · {}",
                m.class,
                m.rating,
                m.mass,
                m.power,
                if m.cost > 0. {
                    format!("{:.0} Cr list price", m.cost)
                } else {
                    "credit price unverified".into()
                },
                if m.pre_engineered {
                    "pre-engineered or Merc variant · verify entitlement"
                } else {
                    "base equipment"
                }
            ),
        )?;
    }
    for m in materials::all() {
        add(
            -6,
            format!("{} · {}", m.name, m.symbol),
            format!(
                "{:?} · {} · grade {} · material trader eligible {}",
                m.kind, m.category, m.grade, m.tradeable
            ),
        )?;
    }
    for e in engineering::engineers() {
        add(
            -7,
            format!("{} · workshop {}", e.name, e.id),
            format!(
                "{} · {} {} · permit required {} · discovery {} · invitation {} · unlock {} · verify current access in Engineering",
                e.base, e.system, e.body, e.permit, e.discovery, e.meeting, e.unlock
            ),
        )?;
    }
    let recipe = |cost: &[engineering::Ingredient]| {
        cost.iter()
            .map(|i| format!("{} × {}", i.name(), i.count))
            .collect::<Vec<_>>()
            .join(", ")
    };
    for r in engineering::synthesis_recipes() {
        add(
            -7,
            format!("{} · synthesis · {} · {}", r.family, r.grade_name(), r.name),
            format!(
                "{} · ingredients {} · check stock and equipment in Engineering. Shared journal names require family and ingredient verification.",
                r.effect,
                recipe(&r.cost)
            ),
        )?;
    }
    for e in engineering::experimentals() {
        add(
            -7,
            format!("{} · experimental · {}", e.name, e.symbol),
            format!(
                "Modules {} · recipe {} · check blueprint compatibility in Fleet",
                e.modules.join(", "),
                recipe(&e.cost)
            ),
        )?;
    }
    for b in engineering::blueprints() {
        let providers = b
            .engineers
            .iter()
            .map(|e| format!("{} G{}", e.engineer, e.max_grade))
            .collect::<Vec<_>>()
            .join(", ");
        add(
            -7,
            format!(
                "{} · {} · {} · {}",
                b.name,
                b.module,
                b.symbol,
                b.merc_module.as_deref().unwrap_or("standard")
            ),
            format!(
                "{} grades · engineers {} · G{} per roll {} · check Engineering for access and required rolls",
                b.grades.len(),
                providers,
                b.max_grade(),
                b.grade(b.max_grade()).map(recipe).unwrap_or_default()
            ),
        )?;
    }
    for c in commodities::all() {
        add(
            -8,
            format!("{} · {} · {}", c.name, c.symbol, c.id),
            format!(
                "{} · rare {} · check live quotes in Market",
                c.category, c.rare
            ),
        )?;
    }
    for (id, name, kind) in catalog() {
        add(
            -9,
            format!("{name} · resource {id}"),
            format!("{kind} · reference only · check service access in Accounts & Sync"),
        )?;
    }
    for ((id, title), variants) in records {
        let detail = if variants.len() > 1 && id == -5 {
            // A price-only disagreement shares technical specifications. Do
            // not promote either row by sort order or by local import time.
            let parsed = variants
                .iter()
                .map(|s| {
                    let (head, tail) = s.split_once(" Cr list price")?;
                    let (body, price) = head.rsplit_once(' ')?;
                    Some((body, price.parse::<u64>().ok()?, tail))
                })
                .collect::<Option<Vec<_>>>();
            if let Some(mut rows) = parsed
                && rows.iter().all(|r| r.0 == rows[0].0 && r.2 == rows[0].2)
            {
                rows.sort_by_key(|r| r.1);
                let prices = rows
                    .iter()
                    .map(|r| r.1.to_string())
                    .collect::<Vec<_>>()
                    .join(" / ");
                format!(
                    "Price conflict · {prices} Cr · same variant and revision · no preferred price. Verify at outfitting before budgeting. {} price unresolved{}",
                    rows[0].0, rows[0].2
                )
            } else {
                format!(
                    "Conflicting specifications · identity unresolved · {}",
                    variants.into_iter().collect::<Vec<_>>().join(" / ")
                )
            }
        } else if variants.len() > 1 {
            format!(
                "Conflicting catalogue entries · {}",
                variants.into_iter().collect::<Vec<_>>().join(" / ")
            )
        } else {
            variants.into_iter().next().unwrap()
        };
        let detail = if matches!(id, -4 | -5) {
            format!("{detail} · EDCD coriolis-data 4.1.9 · 6249150e98 · 2026-10-25")
        } else {
            detail
        };
        let hash = nexus_update::sha256_bytes(&[title.as_bytes(), b"\0", detail.as_bytes()]);
        let rev = hash[..8]
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>();
        mark.execute(params![id, title])?;
        upsert.execute(params![title, id, rev, now, detail])?;
    }
    tx.execute_batch("DELETE FROM facts WHERE owner='' AND source BETWEEN -9 AND -4 AND (source,topic) NOT IN (SELECT source,topic FROM active_reference);
        DROP TABLE active_reference;")?;
    Ok(())
}

fn excerpt(text: &str, limit: usize) -> String {
    let Some((end, _)) = text.char_indices().nth(limit) else {
        return text.to_owned();
    };
    let prefix = &text[..end];
    let cut = prefix
        .rfind(['.', '!', '?', '\n'])
        .filter(|n| *n > prefix.len() / 2 && text[*n + 1..].starts_with(char::is_whitespace))
        .map(|n| n + 1)
        .or_else(|| prefix.rfind(char::is_whitespace))
        .or_else(|| text.find(char::is_whitespace))
        .unwrap_or(text.len());
    if cut == text.len() {
        text.to_owned()
    } else {
        format!("{} …", text[..cut].trim_end())
    }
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
#[cfg(test)]
fn ingest(db: &mut Connection, owner: &str, entries: &[Entry]) -> Result<()> {
    store_entries(db, owner, entries, &[])
}

fn store_entries(
    db: &mut Connection,
    owner: &str,
    entries: &[Entry],
    local: &[Entry],
) -> Result<()> {
    ensure!(!owner.is_empty());
    let tx = db.transaction()?;
    for (topic, detail, at) in entries {
        ensure!(!topic.trim().is_empty() && *at > 0);
        tx.execute("INSERT INTO facts VALUES(?,?,15,'CodexEntry/v1',?,'journal observation',?)
            ON CONFLICT(owner,topic,source) DO UPDATE SET observed=excluded.observed,detail=excluded.detail
            WHERE excluded.observed>=facts.observed AND (excluded.detail<>facts.detail OR excluded.observed<>facts.observed)",
            params![owner,topic,at,detail])?;
    }
    for (topic, detail, at) in local {
        ensure!(!topic.trim().is_empty() && *at > 0);
        tx.execute("INSERT INTO facts VALUES(?,?,-10,'Location/v1',?,'local observation, current access unverified',?)
            ON CONFLICT(owner,topic,source) DO UPDATE SET observed=excluded.observed,detail=excluded.detail
            WHERE excluded.observed>facts.observed",params![owner,topic,at,detail])?;
    }
    tx.commit()?;
    Ok(())
}
fn local_records(game: &nexus_model::GameState) -> Vec<Entry> {
    let mut entries = Vec::new();
    let l = &game.location;
    if l.system_address == 0
        || l.system.trim().is_empty()
        || l.info.updated.is_zero()
        || l.info.updated < game.cmdr.last_login
    {
        return entries;
    }
    for f in &l.info.factions {
        if !f.name.is_empty() {
            entries.push((
                format!("Faction · {} · {}", l.system_address, f.name),
                format!(
                    "Faction {} in {} · {} · {} · {}",
                    f.name, l.system, f.allegiance, f.government, f.state
                ),
                l.info.updated.0,
            ));
        }
    }
    if let Some(station) = l.station.as_ref().filter(|s| {
        l.docked
            && s.market_id != 0
            && s.system_address == l.system_address
            && !s.services.is_empty()
    }) {
        let at = game
            .history
            .docks
            .last()
            .filter(|d| {
                d.market_id == station.market_id && d.system == l.system && d.ts >= l.info.updated
            })
            .map_or(l.info.updated, |d| d.ts);
        entries.push((
            format!("Services · {} · {}", l.system_address, station.market_id),
            format!(
                "Services at {} in {} · {}",
                station.display_name(),
                l.system,
                station.services.join(", ")
            ),
            at.0,
        ));
    }
    entries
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
    static PROGRESS: Mutex<Option<(u64, u64, usize, (i64, u64, usize))>> = Mutex::new(None);
    let Ok(mut last) = PROGRESS.try_lock() else {
        return;
    };
    let start = last
        .filter(|v| (v.0, v.1) == scope && v.2 <= records.len())
        .map_or(0, |v| v.2);
    let stamp = (
        gs.location.info.updated.0,
        gs.location.system_address,
        gs.history.docks.len(),
    );
    let changed = last.is_none_or(|v| (v.0, v.1) != scope || v.3 != stamp);
    if start == records.len() && !changed {
        return;
    }
    let local = if changed {
        local_records(gs)
    } else {
        Vec::new()
    };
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

    static BUSY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    use std::sync::atomic::Ordering;
    if BUSY.swap(true, Ordering::AcqRel) {
        return;
    }
    *last = Some((scope.0, scope.1, end, stamp));
    std::thread::spawn(move || {
        if connection().is_none_or(|mut db| store_entries(&mut db, &key, &rows, &local).is_err()) {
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
       ORDER BY (owner=''),(lower(topic)=?2) DESC,(instr(lower(topic),?2||' · ')=1) DESC,
        (instr(lower(topic),' · '||?2||' · ')>0) DESC,(source=-2) DESC,(instr(lower(topic),?2)=1) DESC,
        (source=-5 AND instr(topic,' · standard · ')>0) DESC,
        (source BETWEEN -9 AND -4), (source=-3),observed DESC,topic LIMIT 8")?;
    let rows = stmt.query_map(params![key, query.to_lowercase()], |r| {
        let id = r.get::<_, i64>(1)?;
        let source = match id {
            15 | -10 => "Elite journal",
            -1 => "Praetorium species table",
            -2 => "Frontier",
            -3 => "Praetorium guide",
            -4 | -5 => "Praetorium fitting data",
            -6 => "Materials reference",
            -7 => "Engineering reference",
            -8 => "Commodity reference",
            -9 => "Integration registry",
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
                15 | -10 => "observed",
                -2 => "published",
                -4 | -5 => "indexed locally",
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
            let selected = detail.lines().skip(start).collect::<Vec<_>>().join("\n");
            format!("{} · {}", r.get::<_, String>(0)?, excerpt(&selected, 420))
        } else {
            if (-9..=-4).contains(&id) {
                format!("{} · {detail}", r.get::<_, String>(0)?)
            } else {
                detail
            }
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
                            excerpt(&text, 480)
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
    let mut game = nexus_model::GameState::default();
    game.location.system = "Test star".into();
    game.location.system_address = 999;
    game.location.info.updated = Timestamp(42);
    game.location.info.factions.push(Default::default());
    game.location.info.factions[0].name = "Test faction".into();
    store_entries(&mut db, "A", &[], &local_records(&game)).unwrap();
    assert!(search(&db, "A", "Test faction").unwrap()[0].contains("Test star"));
    assert!(search(&db, "B", "Test faction").unwrap().is_empty());
    assert!(search(&db, "", "Test faction").unwrap().is_empty());
    assert_eq!(excerpt("Alpha βeta gamma", 8), "Alpha …");
    assert_eq!(
        db.query_row(
            "SELECT count(distinct source) FROM facts WHERE source BETWEEN -9 AND -4",
            [],
            |r| r.get::<_, i64>(0)
        )
        .unwrap(),
        6
    );
    assert!(
        search(&db, "", "Python")
            .unwrap()
            .iter()
            .any(|s| s.contains("stock"))
    );
    let hits = search(&db, "", "Price conflict").unwrap();
    // The indexed guide also explains how to ask about price conflicts.
    let tanks: Vec<_> = hits.iter().filter(|row| row.contains(" · Price conflict · ")).collect();
    for size in 3..=8 {
        assert_eq!(tanks.iter().filter(|r| r.contains(&format!("int_fueltank_size{size}_class3"))).count(), 1);
    }
    assert_eq!(tanks.len(), 6, "{tanks:?}");
    assert!(tanks.iter().all(|s| s.contains("no preferred price")
        && s.contains("6249150e98")
        && s.contains("indexed locally")));
    let boosts = search(&db, "", "FSD Injection").unwrap();
    assert!(
        boosts
            .iter()
            .any(|s| s.contains("synthesis") && s.contains("ingredients"))
    );
    let variants = search(&db, "", "hpt_mining_abrblstr_fixed_small").unwrap();
    assert!(
        variants[0].contains("standard") && variants[0].contains("6249150e98"),
        "{variants:?}"
    );
    assert!(variants.iter().any(|s| s.contains("Far-Reaching")));
    assert!(
        variants.iter().all(
            |s| !s.contains("Conflicting catalogue entries") && !s.contains(" 0 Cr list price")
        )
    );
    assert!(search(&db, "", "Python").unwrap()[0].starts_with("Python ·"));
    assert!(search(&db, "", "Felicity Farseer").unwrap()[0].contains("Deciat"));
    db.execute("UPDATE facts SET detail='broken' WHERE source=-4", [])
        .unwrap();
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
    assert!(
        db.query_row(
            "SELECT count(*) FROM reference_history WHERE detail='broken'",
            [],
            |r| r.get::<_, i64>(0)
        )
        .unwrap()
            > 0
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
