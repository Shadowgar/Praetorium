//! Commander evidence stays in the active model. Only unowned galaxy observations
//! cross the worker boundary. Page selection and network access play no role.
use crate::jobs::Job;
use nexus_galaxy::{GalaxyDb, IdentityObservation, Source};
use nexus_journal::Timestamp;
use nexus_model::GameState;
use std::time::{Duration, Instant};

pub fn age(at: i64, ttl: i64) -> &'static str {
    let now = Timestamp::now().0;
    if at <= 0 || at > now {
        "unknown age"
    } else if now - at >= ttl {
        "stale"
    } else {
        "recent"
    }
}

pub fn provenance(o: IdentityObservation, body: bool) -> String {
    let source = match o.source {
        Source::Journal => "shared journal history",
        Source::Eddn => "EDDN",
        Source::Spansh => "Spansh",
        Source::EddnArchive => "EDDN archive",
    };
    let state = age(o.observed, if body { 86400 } else { 30 * 86400 });
    let at = if o.observed > 0 {
        Timestamp(o.observed).to_iso()
    } else {
        "unknown".into()
    };
    format!(
        "{source} ({state}) observed {at}, stored {}{}",
        Timestamp(o.retrieved).to_iso(),
        if o.conflict {
            " · identity conflict recorded"
        } else {
            ""
        }
    )
}

pub fn journal(gs: &GameState, address: u64) -> Option<String> {
    if address == 0 {
        return None;
    }
    if address == gs.location.system_address {
        let at = gs.location.last_arrival;
        let scope =
            if gs.journal_arrival_in_session && !gs.location.hyperspace && at >= gs.session.start {
                "verified session arrival"
            } else {
                "last recorded location"
            };
        let body = gs
            .location
            .body_id
            .map_or_else(String::new, |id| format!(" · body {id}"));
        return Some(
            format!(
                "Commander journal · {scope} · {} #{address}{body} · {} · {}",
                gs.location.system,
                age(at.0, 86400),
                if at.is_zero() {
                    "unknown".into()
                } else {
                    at.to_iso()
                }
            ) + &crate::ai_tools::coverage(address, &gs.location.system, gs.location.star_pos),
        );
    }
    let s = gs.exploration.systems.get(&address)?;
    let scope = if gs.history.visited.contains_key(&address) {
        "historical visit"
    } else {
        "scan evidence"
    };
    Some(
        format!(
            "Commander journal · {scope} · {} #{address} · {}",
            s.name,
            age(s.last_visit.0, 86400)
        ) + &crate::ai_tools::coverage(address, &s.name, s.star_pos),
    )
}

type Key = (u64, Option<u32>, String, Option<[f64; 3]>);

pub fn stored(db: &GalaxyDb, key: &Key, row: Option<&nexus_galaxy::SystemInfo>) -> (String, bool) {
    let (address, body, name, pos) = key;
    let Some(row) = row else {
        let other = db.find_systems(name, 2).is_ok_and(|rows| {
            rows.iter()
                .any(|s| s.id64 != *address && s.name.eq_ignore_ascii_case(name))
        });
        return (
            if other {
                " (different catalog address ignored)".into()
            } else {
                String::new()
            },
            false,
        );
    };
    if !row.name.eq_ignore_ascii_case(name) || row.pos.zip(*pos).is_some_and(|(a, b)| a != b) {
        return ("\nConflicting galaxy row excluded".into(), false);
    }
    let source = db
        .identity(*address, None)
        .ok()
        .flatten()
        .map_or_else(|| "unknown source and age".into(), |o| provenance(o, false));
    let mut text = format!("\nSystem - {source}");
    if let Some(id) = body
        && let Ok(Some(o)) = db.identity(*address, Some(*id))
    {
        text.push_str(&format!("\nBody - {}", provenance(o, true)));
    }
    (text, true)
}

#[derive(Default)]
pub struct Readout {
    job: Option<Job<(Key, String)>>,
    last: Option<(Key, Instant, String)>,
}

impl Readout {
    pub fn describe(
        &mut self,
        ctx: &egui::Context,
        db: Option<&GalaxyDb>,
        gs: &GameState,
    ) -> String {
        let key = (
            gs.location.system_address,
            gs.location.body_id,
            gs.location.system.clone(),
            gs.location.star_pos,
        );
        let Some(mut text) = journal(gs, key.0) else {
            return "System identity unknown".into();
        };
        if let Some(result) = self.job.as_mut().and_then(Job::poll_outcome) {
            self.job = None;
            if let Ok((k, rows)) = result {
                self.last = Some((k, Instant::now(), rows));
            }
        }
        let last = self.last.as_ref().filter(|(k, _, _)| *k == key);
        if self.job.is_none()
            && last.is_none_or(|(_, t, _)| t.elapsed() >= Duration::from_secs(30))
            && let Some(db) = db.cloned()
        {
            self.job = Some(Job::spawn(ctx, move || {
                let row = db.system_by_id(key.0).ok().flatten();
                let (details, _) = stored(&db, &key, row.as_ref());
                (key, details)
            }));
        }
        if let Some((_, _, details)) = last {
            text.push_str(details);
        }
        text
    }
}
