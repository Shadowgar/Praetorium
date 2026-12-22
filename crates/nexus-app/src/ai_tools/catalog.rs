//! Same bounded on-demand catalog cache for exact names, misses and dumps.
//! Only public data enters this cache. Recheck the owner after waiting for a provider.
use super::*;
use crate::inbound::{age, journal, provenance};
use nexus_journal::Timestamp;

#[derive(Clone)]
enum Answer {
    Name(Place),
    Dump(Arc<SpanshSystem>, i64),
    Missing,
    Unavailable(String),
}
impl Answer {
    fn ttl(&self) -> Duration {
        match self {
            Self::Name(_) => Duration::from_secs(3600),
            Self::Dump(..) => SPANSH_CACHE_TTL,
            Self::Missing => Duration::from_secs(300),
            Self::Unavailable(_) => Duration::from_secs(60),
        }
    }
}
#[derive(Default)]
struct Catalog {
    entries: Vec<(String, Instant, Timestamp, Answer)>,
    edsm_after: Option<Instant>,
}
static CATALOG: LazyLock<Mutex<Catalog>> = LazyLock::new(|| Mutex::new(Catalog::default()));
impl Catalog {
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

fn cached(key: String, fetch: impl FnOnce() -> Answer) -> (Answer, Timestamp) {
    if let Some(hit) = CATALOG.lock().get(&key, Instant::now()) {
        return hit;
    }
    let answer = fetch();
    let mut cache = CATALOG.lock();
    // A concurrent completed request wins over this late response.
    if let Some(hit) = cache.get(&key, Instant::now()) {
        return hit;
    }
    cache.save(key, Instant::now(), answer)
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

async fn edsm(name: &str) -> Answer {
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
        .get("https://www.edsm.net/api-v1/system")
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
        let seconds = r
            .headers()
            .get("Retry-After")
            .and_then(|v| v.to_str().ok()?.parse::<u64>().ok())
            .unwrap_or(300);
        CATALOG.lock().edsm_after =
            Some(Instant::now() + Duration::from_secs(seconds.clamp(60, 86400)));
        return Answer::Unavailable("EDSM throttled or unavailable".into());
    }
    if !r.status().is_success() {
        return unavailable();
    }
    let mut bytes = Vec::new();
    loop {
        match r.chunk().await {
            Ok(Some(chunk)) if bytes.len() + chunk.len() <= 65536 => {
                bytes.extend_from_slice(&chunk)
            }
            Ok(None) => break,
            _ => return unavailable(),
        }
    }
    serde_json::from_slice(&bytes).map_or_else(|_| unavailable(), |v| edsm_record(name, &v))
}

impl NexusTools {
    pub(super) fn local_place(
        &self,
        name: &str,
    ) -> Result<Option<(Place, Option<nexus_galaxy::SystemInfo>)>, String> {
        let own = {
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
            found.and_then(|(id64, name, pos)| {
                let mut evidence = journal(gs?, id64)?;
                if here.is_some()
                    && let Some(check) = self
                        .frontier
                        .as_ref()
                        .and_then(|c| c.read().system_check(&model))
                {
                    evidence.push_str(&format!(" · {check}"));
                }
                Some(Place {
                    id64,
                    name,
                    pos,
                    population: None,
                    region: None,
                    evidence,
                })
            })
        };
        let row = if let Some(db) = &self.db {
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
        if row.is_none()
            && self.db.as_ref().is_some_and(|db| {
                db.find_systems(name, 2).is_ok_and(|matches| {
                    matches
                        .iter()
                        .any(|s| s.id64 != place.id64 && s.name.eq_ignore_ascii_case(name))
                })
            })
        {
            place
                .evidence
                .push_str(" (different catalog address ignored)");
        }
        if let Some(s) = &row {
            if !s.name.eq_ignore_ascii_case(&place.name)
                || s.pos.zip(place.pos).is_some_and(|(a, b)| a != b)
            {
                place
                    .evidence
                    .push_str(" · conflicting galaxy row excluded");
                return Ok(Some((place, None)));
            }
            place.pos = place.pos.or(s.pos);
            place.population = s.population;
            let source = self
                .db
                .as_ref()
                .and_then(|db| db.identity(s.id64, None).ok().flatten())
                .map_or_else(|| "unknown source and age".into(), |o| provenance(o, false));
            place.evidence.push_str(&format!(" · {source}"));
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
                Ok(Ok(None)) if self.caller == Caller::Ask => self
                    .run_online(SPANSH_TIMEOUT, edsm(name))
                    .unwrap_or(Answer::Unavailable("EDSM timeout".into())),
                Ok(Ok(None)) => Answer::Missing,
                _ => Answer::Unavailable("Spansh unavailable or ambiguous".into()),
            },
        );
        if let Some((local, _)) = self.local_place(name)? {
            return Ok(local);
        }
        match answer {
            Answer::Name(mut p) => {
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

    pub(super) fn spansh_system(&self, p: &Place) -> Result<(Arc<SpanshSystem>, String), String> {
        if crate::launch::local_only() {
            return Err("local only".into());
        }
        let (answer, at) = cached(format!("dump:{}", p.id64), || {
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
        });
        match answer {
            Answer::Dump(d, observed)
                if (p.name.is_empty() || p.name.eq_ignore_ascii_case(&d.name))
                    && !p.pos.zip(d.pos).is_some_and(|(a, b)| a != b) =>
            {
                Ok((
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
                ))
            }
            Answer::Dump(..) => Err("identity conflict".into()),
            Answer::Unavailable(e) => Err(e),
            _ => Err("no matching dump".into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inbound_negative_expiry_recovery_and_unavailable() {
        let now = Instant::now();
        let mut cache = Catalog::default();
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
