//! Same bounded on-demand catalog cache for exact names, misses and dumps.
//! Only public data enters this cache. Recheck the owner after waiting for a provider.
use super::*;
use crate::inbound::{age, journal, stored};
use nexus_journal::Timestamp;

#[derive(Clone)]
enum Answer {
    Name(Place),
    Dump(Arc<SpanshSystem>, i64),
    Bodies(Arc<Vec<BodyIdentity>>),
    Missing,
    Unavailable(String),
}
impl Answer {
    fn ttl(&self) -> Duration {
        match self {
            Self::Name(_) => Duration::from_secs(3600),
            Self::Dump(..) | Self::Bodies(_) => SPANSH_CACHE_TTL,
            Self::Missing => Duration::from_secs(300),
            Self::Unavailable(_) => Duration::from_secs(60),
        }
    }
}
#[derive(Default)]
struct Catalog {
    entries: Vec<(String, Instant, Timestamp, Answer)>,
    edsm_after: Option<Instant>,
    pending: std::collections::HashSet<String>,
}
static CATALOG: LazyLock<Mutex<Catalog>> = LazyLock::new(|| Mutex::new(Catalog::default()));
impl Catalog {
    fn defer_edsm(&mut self, header: Option<&str>, now: Instant) {
        let seconds = header
            .and_then(|raw| {
                let raw = raw.trim();
                raw.parse::<u64>().ok().or_else(|| {
                    chrono::DateTime::parse_from_rfc2822(raw)
                        .ok()
                        .map(|at| (at.timestamp() - Timestamp::now().0).max(0) as u64)
                })
            })
            .unwrap_or(300);
        let until = now + Duration::from_secs(seconds.clamp(60, 604800));
        self.edsm_after = self.edsm_after.max(Some(until));
    }

    fn get(&self, key: &str, now: Instant) -> Option<(Answer, Timestamp)> {
        self.entries
            .iter()
            .find(|(k, t, _, v)| k == key && now.duration_since(*t) < v.ttl())
            .map(|(_, _, at, v)| (v.clone(), *at))
    }
    fn save(&mut self, key: String, now: Instant, answer: Answer) -> (Answer, Timestamp) {
        self.entries
            .retain(|(k, t, _, v)| *k != key && now.duration_since(*t) < v.ttl());
        if self.entries.len() >= 8 {
            self.entries.remove(0);
        }
        let at = Timestamp::now();
        self.entries.push((key, now, at, answer.clone()));
        (answer, at)
    }
}

// Do not hold a mutex across transport or allow a second lookup to race the first.
struct Pending(String);
impl Drop for Pending {
    fn drop(&mut self) {
        CATALOG.lock().pending.remove(&self.0);
    }
}
fn cached(key: String, fetch: impl FnOnce() -> Answer) -> (Answer, Timestamp) {
    {
        let mut cache = CATALOG.lock();
        if let Some(hit) = cache.get(&key, Instant::now()) {
            return hit;
        }
        if !cache.pending.insert(key.clone()) {
            return (
                Answer::Unavailable("lookup in progress".into()),
                Timestamp::now(),
            );
        }
    }
    let _pending = Pending(key.clone());
    let answer = fetch();
    let result = CATALOG.lock().save(key, Instant::now(), answer);
    result
}

fn agrees(d: &SpanshSystem, name: &str, pos: Option<[f64; 3]>) -> bool {
    (name.is_empty() || name.eq_ignore_ascii_case(&d.name))
        && pos.zip(d.pos).is_none_or(|(a, b)| a == b)
}

/// Current coverage is visible even when the query was made by another service.
/// Only public provenance crosses this boundary. Never initiate traffic from a view.
pub(crate) fn coverage(address: u64, name: &str, pos: Option<[f64; 3]>) -> String {
    let dump = format!("dump:{address}");
    let bodies = format!("edsm:{address}:{}", name.to_lowercase());
    let mut out = String::new();
    let Some(cache) = CATALOG.try_lock() else {
        return out;
    };
    for (key, label) in [(&dump, "Spansh"), (&bodies, "EDSM")] {
        if let Some((_, t, at, answer)) = cache.entries.iter().find(|(k, ..)| k == key) {
            let state = if t.elapsed() >= answer.ttl() {
                "expired, coverage unknown"
            } else {
                match answer {
                    Answer::Missing => "no match, coverage unknown",
                    Answer::Unavailable(why) if why.contains("conflict") => "identity conflict",
                    Answer::Unavailable(_) => "unavailable, coverage unknown",
                    Answer::Dump(d, _) if !agrees(d, name, pos) => "identity conflict",
                    Answer::Dump(_, ts) => age(*ts, 86400),
                    Answer::Bodies(_) => "supplemental identities",
                    Answer::Name(_) => continue,
                }
            };
            out.push_str(&format!("\n{label} - {state} (checked {})", at.to_iso()));
        }
    }
    out
}

fn edsm_record(name: &str, v: &Value) -> Answer {
    if v.as_array().is_some_and(Vec::is_empty) {
        return Answer::Missing;
    }
    let Some(id64) = v["id64"].as_u64().filter(|id| *id > 1) else {
        return Answer::Unavailable("EDSM address unavailable".into());
    };
    if !v["name"]
        .as_str()
        .is_some_and(|n| n.eq_ignore_ascii_case(name))
        || v["duplicates"]
            .as_array()
            .is_some_and(|ids| !ids.is_empty())
    {
        return Answer::Unavailable("EDSM identity conflict".into());
    }
    let c = &v["coords"];
    let pos = (|| Some([c["x"].as_f64()?, c["y"].as_f64()?, c["z"].as_f64()?]))();
    Answer::Name(Place {
        id64,
        name: name.into(),
        pos,
        population: None,
        region: None,
        evidence: "EDSM".into(),
    })
}

struct BodyIdentity {
    id: u32,
    name: String,
    observed: Option<i64>,
}

// EDSM's "id" fields are database keys. Require an address binding and a game
// bodyId. An encoded body address, if supplied, must agree with both.
fn edsm_bodies(name: &str, address: u64, v: &Value) -> Answer {
    if v.as_array().is_some_and(Vec::is_empty) {
        return Answer::Missing;
    }
    let conflict = || Answer::Unavailable("EDSM body association conflict".into());
    if !v["name"]
        .as_str()
        .is_some_and(|n| n.eq_ignore_ascii_case(name))
        || (!v["id64"].is_null() && v["id64"].as_u64() != Some(address))
    {
        return conflict();
    }
    let Some(rows) = v["bodies"].as_array() else {
        return conflict();
    };
    let mut ids = std::collections::HashSet::new();
    let mut names = std::collections::HashSet::new();
    let mut bodies = Vec::new();
    for row in rows {
        let Some(id) = row["bodyId"].as_u64().and_then(|i| u32::try_from(i).ok()) else {
            continue;
        };
        let Some(n) = row["name"]
            .as_str()
            .map(str::trim)
            .filter(|n| !n.is_empty() && n.len() <= 160)
        else {
            continue;
        };
        if !row["id64"].is_null() {
            let Some(encoded) = row["id64"].as_u64() else {
                return conflict();
            };
            if encoded & ((1u64 << 55) - 1) != address || encoded >> 55 != u64::from(id) {
                return conflict();
            }
        } else if v["id64"].as_u64() != Some(address) {
            continue;
        }
        if !ids.insert(id) || !names.insert(n.to_lowercase()) {
            return conflict();
        }
        bodies.push(BodyIdentity {
            id,
            name: n.into(),
            observed: row["updateTime"]
                .as_str()
                .and_then(nexus_spansh::parse_timestamp),
        });
    }
    if bodies.is_empty() {
        Answer::Missing
    } else {
        Answer::Bodies(Arc::new(bodies))
    }
}

async fn edsm(name: &str, address: Option<u64>) -> Answer {
    let unavailable = || Answer::Unavailable("EDSM unavailable".into());
    let Some(http) = EDGD_HTTP.as_ref() else {
        return unavailable();
    };
    {
        let mut cache = CATALOG.lock();
        if cache.edsm_after.is_some_and(|t| t > Instant::now()) {
            return unavailable();
        }
        cache.edsm_after = Some(Instant::now() + Duration::from_secs(10));
    }
    let Ok(mut r) = http
        .get(if address.is_some() {
            "https://www.edsm.net/api-system-v1/bodies"
        } else {
            "https://www.edsm.net/api-v1/system"
        })
        .query(&[
            ("systemName", name),
            ("showId", "1"),
            ("showCoordinates", "1"),
        ])
        .send()
        .await
    else {
        return unavailable();
    };
    if r.status().as_u16() == 429 || r.status().as_u16() == 503 {
        CATALOG.lock().defer_edsm(
            r.headers().get("Retry-After").and_then(|v| v.to_str().ok()),
            Instant::now(),
        );
        return Answer::Unavailable("EDSM throttled or unavailable".into());
    }
    if !r.status().is_success() {
        return unavailable();
    }
    let mut bytes = Vec::new();
    loop {
        match r.chunk().await {
            Ok(Some(chunk))
                if bytes.len() + chunk.len()
                    <= if address.is_some() {
                        2 * 1024 * 1024
                    } else {
                        65536
                    } =>
            {
                bytes.extend_from_slice(&chunk)
            }
            Ok(None) => break,
            _ => return unavailable(),
        }
    }
    serde_json::from_slice(&bytes).map_or_else(
        |_| unavailable(),
        |v| match address {
            Some(id) => edsm_bodies(name, id, &v),
            None => edsm_record(name, &v),
        },
    )
}

impl NexusTools {
    pub(super) fn local_place(
        &self,
        name: &str,
    ) -> Result<Option<(Place, Option<nexus_galaxy::SystemInfo>)>, String> {
        let (own, body, check) = {
            let model = self.model_in_scope()?;
            let gs = model.active();
            let mut matches = gs
                .into_iter()
                .flat_map(|gs| gs.exploration.systems.values())
                .filter(|s| s.address > 0 && s.name.eq_ignore_ascii_case(name));
            let here = gs
                .map(|g| &g.location)
                .filter(|l| l.system_address > 0 && l.system.eq_ignore_ascii_case(name));
            let found = if let Some(l) = here {
                Some((l.system_address, l.system.clone(), l.star_pos))
            } else {
                let first = matches.next();
                if matches.next().is_some() {
                    return Err("Ambiguous journal system name".into());
                }
                first.map(|s| (s.address, s.name.clone(), s.star_pos))
            };
            let check = here.and_then(|_| self.frontier.as_ref()?.read().system_check(&model));
            let own = found.and_then(|(id64, name, pos)| {
                let evidence = journal(gs?, id64)?;
                Some(Place {
                    id64,
                    name,
                    pos,
                    population: None,
                    region: None,
                    evidence,
                })
            });
            (own, here.and_then(|l| l.body_id), check)
        };
        let mut row = if let Some(db) = &self.db {
            if let Some(p) = &own {
                db.system_by_id(p.id64).ok().flatten()
            } else {
                let row = db.system_by_name(name).map_err(|e| e.to_string())?;
                if row.is_none()
                    && db
                        .find_systems(name, 2)
                        .map_err(|e| e.to_string())?
                        .iter()
                        .any(|s| s.name.eq_ignore_ascii_case(name))
                {
                    return Err("Ambiguous galaxy name".into());
                }
                row
            }
        } else {
            None
        };
        let mut place = match (own, row.as_ref()) {
            (Some(p), _) => p,
            (None, Some(s)) => Place {
                id64: s.id64,
                name: s.name.clone(),
                pos: s.pos,
                population: s.population,
                region: None,
                evidence: "Local galaxy".into(),
            },
            _ => return Ok(None),
        };
        if let Some(db) = &self.db {
            let (details, consistent) = stored(
                db,
                &(place.id64, body, place.name.clone(), place.pos),
                row.as_ref(),
            );
            place.evidence.push_str(&details);
            if !consistent {
                row = None;
            }
        }
        if let Some(check) = check {
            place.evidence.push_str(&format!("\n{check}"));
        }
        if let Some(s) = &row {
            place.pos = place.pos.or(s.pos);
            place.population = s.population;
        }
        Ok(Some((place, row)))
    }

    pub(super) fn online_place(&self, name: &str) -> Result<Place, String> {
        if crate::launch::local_only() || self.caller == Caller::LocalAsk {
            return Err("Local evidence unavailable".into());
        }
        let (answer, at) = cached(
            format!(
                "name:{}:{}",
                self.caller == Caller::Ask,
                name.to_lowercase()
            ),
            || match self.run_online(SPANSH_TIMEOUT, self.spansh.exact_position(name)) {
                Ok(Ok(Some((id64, pos)))) => Answer::Name(Place {
                    id64,
                    name: name.into(),
                    pos,
                    population: None,
                    region: None,
                    evidence: "Spansh".into(),
                }),
                Ok(Ok(None)) | Ok(Err(_)) | Err(_) if self.caller == Caller::Ask => self
                    .run_online(SPANSH_TIMEOUT, edsm(name, None))
                    .unwrap_or(Answer::Unavailable("EDSM timeout".into())),
                Ok(Ok(None)) => Answer::Missing,
                _ => Answer::Unavailable("Spansh unavailable or ambiguous".into()),
            },
        );
        if let Some((mut local, _)) = self.local_place(name)? {
            if let Answer::Name(remote)=&answer {
                let conflict=local.pos.zip(remote.pos).is_some_and(|(l,r)|(l[0]-r[0]).hypot(l[1]-r[1]).hypot(l[2]-r[2])>0.1);
                if local.id64!=remote.id64 || conflict{
                    local.evidence.push_str(" · catalog conflict, retaining local identity");
                }
            }
            return Ok(local);
        }
        match answer {
            Answer::Name(mut p) => {
                // A name miss is insufficient if this address already has a different identity.
                let model = self.model_in_scope()?;
                if let Some(gs) = model.active() {
                    if gs.location.system_address == p.id64
                        && !gs.location.system.eq_ignore_ascii_case(&p.name)
                        || gs.exploration.systems.get(&p.id64).is_some_and(|s| {
                            !s.name.is_empty() && !s.name.eq_ignore_ascii_case(&p.name)
                        })
                    {
                        return Err("Catalog address conflicts with the journal.".into());
                    }
                }
                drop(model);
                if let Some(db) = &self.db
                    && let Some(row) = db.system_by_id(p.id64).map_err(|e| e.to_string())?
                    && !row.name.eq_ignore_ascii_case(&p.name)
                {
                    return Err("Catalog address conflicts with the galaxy database.".into());
                }
                p.evidence.push_str(&format!(
                    " · estimated · observation time unknown · retrieved {}",
                    at.to_iso()
                ));
                Ok(p)
            }
            Answer::Unavailable(e) => Err(e),
            _ => Err(format!("No catalog match for {name}. Coverage unknown.")),
        }
    }

    pub(super) fn locate_system(
        &self,
        name: &str,
        filter: &mut Option<String>,
    ) -> Result<Place, String> {
        if let Some((p, _)) = self.local_place(name)? {
            return Ok(p);
        }
        if let Some(db) = &self.db
            && let Ok(Some(b)) = db.body_by_name(name)
        {
            filter.get_or_insert_with(|| name.into());
            let row = db.system_by_id(b.system_id64).ok().flatten();
            return Ok(Place {
                id64: b.system_id64,
                name: row.as_ref().map_or_else(String::new, |s| s.name.clone()),
                pos: row.as_ref().and_then(|s| s.pos),
                population: row.and_then(|s| s.population),
                region: None,
                evidence: "Exact local body association".into(),
            });
        }
        self.online_place(name)
    }

    /// Supplemental public identities only, never evidence of a scan, landing or visit.
    pub(super) fn public_bodies(
        &self,
        p: &Place,
        filter: Option<&str>,
        notes: &mut Vec<String>,
    ) -> Result<Vec<Value>, String> {
        if p.name.is_empty() {
            return Ok(Vec::new());
        }
        let key = format!("edsm:{}:{}", p.id64, p.name.to_lowercase());
        let (answer, at) = if self.caller != Caller::Ask || crate::launch::local_only() {
            let Some(hit) = CATALOG.lock().get(&key, Instant::now()) else { return Ok(Vec::new()) };
            hit
        } else { cached(key, || {
            self.run_online(SPANSH_TIMEOUT, edsm(&p.name, Some(p.id64)))
                .unwrap_or(Answer::Unavailable("EDSM timeout".into()))
        }) };
        let rows = match answer {
            Answer::Bodies(rows) => rows,
            Answer::Unavailable(reason) => {
                notes.push(reason);
                return Ok(Vec::new());
            }
            _ => {
                notes.push("No usable EDSM body coverage.".into());
                return Ok(Vec::new());
            }
        };
        let stored = match &self.db {
            Some(db) => db.bodies_in_system(p.id64).map_err(|e| e.to_string())?,
            None => Vec::new(),
        };
        let model = self.model_in_scope()?;
        let own = model
            .active()
            .and_then(|gs| gs.exploration.systems.get(&p.id64));
        if own.is_some_and(|s| !s.name.is_empty() && !s.name.eq_ignore_ascii_case(&p.name)) {
            notes.push("EDSM system conflict.".into());
            return Ok(Vec::new());
        }
        let mut out = Vec::new();
        for b in rows
            .iter()
            .filter(|b| filter.is_none_or(|f| body_matches(&b.name, &p.name, f)))
        {
            let conflict=|id:u32,n:&str| !n.is_empty() && ((id==b.id) != n.eq_ignore_ascii_case(&b.name));
            if stored.iter().any(|r|conflict(r.body_id,r.name.as_deref().unwrap_or_default())) ||
                own.is_some_and(|s|s.bodies.iter().any(|(&id,r)|conflict(id,&r.name))) {
                const NOTICE:&str="EDSM body identity conflict. Retained local names and IDs, excluded conflicting catalog rows.";
                if !notes.iter().any(|n|n==NOTICE){notes.push(NOTICE.into());}
                continue;
            }
            let overlaps = |id: u32, n: &str| id == b.id || n.eq_ignore_ascii_case(&b.name);
            if stored
                .iter()
                .any(|r| overlaps(r.body_id, r.name.as_deref().unwrap_or_default()))
                || own.is_some_and(|s| s.bodies.iter().any(|(&id, r)| overlaps(id, &r.name)))
            {
                continue;
            }
            out.push(json!({"body_id":b.id,"name":b.name,"source":"EDSM public catalog",
                "observed_unix":b.observed,"freshness":age(b.observed.unwrap_or(0),86400),"retrieved_at":at.to_iso()}));
            if out.len() == 10 {
                break;
            }
        }
        Ok(out)
    }

    pub(super) fn spansh_system(
        &self,
        p: &Place,
    ) -> Result<Option<(Arc<SpanshSystem>, String)>, String> {
        let key = format!("dump:{}", p.id64);
        let (answer, at) = if crate::launch::local_only() || self.caller == Caller::LocalAsk {
            CATALOG.lock().get(&key, Instant::now()).ok_or("no fresh cached dump")?
        } else { cached(key, || {
            match self.run_online(SPANSH_TIMEOUT, self.spansh.checked_dump(p.id64)) {
                Ok(Ok((d, pos))) => Answer::Dump(
                    Arc::new(SpanshSystem::from_dump(&d, pos)),
                    d.date
                        .as_deref()
                        .and_then(nexus_spansh::parse_timestamp)
                        .unwrap_or(0),
                ),
                Ok(Err(nexus_spansh::Error::NotFound { .. })) => Answer::Missing,
                Ok(Err(nexus_spansh::Error::InvalidRequest(_))) => {
                    Answer::Unavailable("identity conflict".into())
                }
                _ => Answer::Unavailable("throttled or offline".into()),
            }
        }) };
        match answer {
            Answer::Dump(d, observed) if agrees(&d, &p.name, p.pos) => Ok(Some((
                d,
                format!(
                    "Spansh observed {} ({}), retrieved {}",
                    if observed > 0 {
                        Timestamp(observed).to_iso()
                    } else {
                        "unknown".into()
                    },
                    age(observed, 86400),
                    at.to_iso()
                ),
            ))),
            Answer::Dump(..) => Err("identity conflict".into()),
            Answer::Unavailable(e) => Err(e),
            Answer::Missing => Ok(None),
            _ => Err("unexpected catalog entry".into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inbound_offline_restart_and_catalog_recovery_agree_in_both_views() {
        use super::super::tests::{commander, model_tools};
        use nexus_journal::{Event, EventCtx, raw::scan_line};
        use nexus_model::Alerts;
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let mut fixture = crate::testutil::TempDb::new("inbound-restart");
        let now = Timestamp::now();
        let id = 81032003;
        let name = "M203 Test";
        let event = json!({"timestamp":now.to_iso(),"event":"Location","StarSystem":name,
            "SystemAddress":id,"StarPos":[1.,2.,3.],"BodyID":0,"Body":"M203 Test A","BodyType":"Planet"});
        fixture.db().ingest_journal("FSDJump", &event);
        fixture.db().ingest_journal(
            "Scan",
            &json!({"timestamp":now.to_iso(),"SystemAddress":id,
            "BodyName":"M203 Test A","BodyID":0,"PlanetClass":"Rocky body","Landable":true}),
        );
        fixture.db().flush().unwrap();
        let path = fixture.db().path().to_owned();
        fixture.db = None;
        fixture.db = Some(nexus_galaxy::GalaxyDb::open(path).unwrap());
        let mut tools = model_tools(commander(), &rt);
        tools.db = Some(fixture.db().clone());
        let line = event.to_string();
        let (ts, kind) = scan_line(&line).unwrap();
        tools.model.write().apply(
            &EventCtx {
                ts,
                name: kind,
                line: &line,
                live: false,
            },
            &Event::parse(kind, &line).unwrap(),
            &mut Alerts::disabled(),
        );
        let mut view = crate::inbound::Readout::default();
        let ctx = egui::Context::default();
        let mut compare = |expected: &str| {
            let answer = tools.call("system_info", &json!({"system":name})).unwrap();
            assert_eq!(answer["system_address"], id);
            assert_eq!(answer["coords"], json!([1., 2., 3.]));
            let model = tools.model.read();
            let start = Instant::now();
            loop {
                let text = view.describe(&ctx, tools.db.as_ref(), model.active().unwrap());
                if text.contains("System - shared journal history") {
                    assert_eq!(answer["identity"], text);
                    assert!(
                        text.contains("body 0")
                            && text.contains("Body - shared journal history")
                            && text.contains(expected),
                        "{text}"
                    );
                    break;
                }
                assert!(start.elapsed() < Duration::from_secs(3), "{text}");
                std::thread::sleep(Duration::from_millis(10));
            }
        };
        compare("Commander journal");
        let key = format!("dump:{id}");
        let expire = || {
            let mut cache = CATALOG.lock();
            let (_, t, _, answer) = cache.entries.iter_mut().find(|(k, ..)| k == &key).unwrap();
            *t = Instant::now() - answer.ttl();
        };
        cached(key.clone(), || {
            assert!(matches!(
                cached(key.clone(), || panic!("duplicate request")).0,
                Answer::Unavailable(_)
            ));
            Answer::Unavailable("timeout".into())
        });
        compare("unavailable, coverage unknown");
        expire();
        cached(key.clone(), || Answer::Missing);
        cached(key.clone(), || panic!("cached miss"));
        compare("no match, coverage unknown");
        expire();
        compare("expired, coverage unknown");
        let dump = |label: &str| {
            Answer::Dump(
                Arc::new(SpanshSystem {
                    name: label.into(),
                    pos: Some([1., 2., 3.]),
                    population: None,
                    bodies: vec![],
                }),
                now.0 - 90000,
            )
        };
        cached(key.clone(), || dump("Other"));
        compare("identity conflict");
        expire();
        cached(key.clone(), || dump(name));
        compare("Spansh - stale (checked");
        CATALOG.lock().entries.retain(|(k, ..)| k != &key);
    }

    #[test]
    fn inbound_edsm_requires_bound_game_body_ids() {
        let mut v = json!({"name":"Sol","id64":100,"bodies":[{"id":502,"name":"Other"},{"bodyId":0,"name":"Sol","id64":100}]});
        let Answer::Bodies(rows) = edsm_bodies("Sol", 100, &v) else {
            panic!()
        };
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].id, 0);
        v["bodies"][1]["id64"] = json!(101);
        assert!(matches!(
            edsm_bodies("Sol", 100, &v),
            Answer::Unavailable(_)
        ));
        assert!(matches!(
            edsm_bodies("Sol", 101, &v),
            Answer::Unavailable(_)
        ));
    }

    #[test]
    fn inbound_negative_expiry_recovery_and_unavailable() {
        let now = Instant::now();
        let mut cache = Catalog::default();
        cache.defer_edsm(None, now);
        assert_eq!(cache.edsm_after, Some(now + Duration::from_secs(300)));
        let later_date = (chrono::Utc::now() + chrono::Duration::seconds(900)).to_rfc2822();
        cache.defer_edsm(Some(&later_date), now);
        let gate = cache.edsm_after.unwrap();
        assert!(gate >= now + Duration::from_secs(895));
        cache.defer_edsm(Some("60"), now);
        assert_eq!(cache.edsm_after, Some(gate));
        cache.save("x".into(), now, edsm_record("X", &json!([])));
        assert!(matches!(cache.get("x", now), Some((Answer::Missing, _))));
        let later = now + Duration::from_secs(300);
        assert!(cache.get("x", later).is_none());
        let data = json!({"name":"X","id64":481,"coords":{"x":0,"y":0}});
        assert!(matches!(edsm_record("X1", &data), Answer::Unavailable(_)));
        cache.save("x".into(), later, edsm_record("X", &data));
        assert!(matches!(
            cache.get("x", later),
            Some((
                Answer::Name(Place {
                    id64: 481,
                    pos: None,
                    ..
                }),
                _
            ))
        ));
        cache.save("y".into(), later, Answer::Unavailable("429".into()));
        assert!(matches!(
            cache.get("y", later),
            Some((Answer::Unavailable(_), _))
        ));
        assert!(cache.get("y", later + Duration::from_secs(60)).is_none());
    }
}
