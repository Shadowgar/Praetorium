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
        return Some(format!(
            "Commander journal · {scope} · {} #{address}{body} · {} · {}",
            gs.location.system,
            age(at.0, 86400),
            if at.is_zero() {
                "unknown".into()
            } else {
                at.to_iso()
            }
        ));
    }
    let s = gs.exploration.systems.get(&address)?;
    let scope = if gs.history.visited.contains_key(&address) {
        "historical visit"
    } else {
        "scan evidence"
    };
    Some(format!(
        "Commander journal · {scope} · {} #{address} · {}",
        s.name,
        age(s.last_visit.0, 86400)
    ))
}

type Key = (u64, Option<u32>);
#[derive(Default)]
pub struct Readout {
    job: Option<Job<(Key, Vec<(bool, IdentityObservation)>)>>,
    last: Option<(Key, Instant, Vec<(bool, IdentityObservation)>)>,
}

impl Readout {
    pub fn describe(
        &mut self,
        ctx: &egui::Context,
        db: Option<&GalaxyDb>,
        gs: &GameState,
    ) -> String {
        let key = (gs.location.system_address, gs.location.body_id);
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
                let mut rows = Vec::new();
                for body in [None, key.1]
                    .into_iter()
                    .take(1 + usize::from(key.1.is_some()))
                {
                    if let Ok(Some(o)) = db.identity(key.0, body) {
                        rows.push((body.is_some(), o));
                    }
                }
                (key, rows)
            }));
        }
        if let Some((_, _, rows)) = last {
            for &(body, o) in rows {
                text.push_str(if body { "\nBody · " } else { "\nSystem · " });
                text.push_str(&provenance(o, body));
            }
        }
        text
    }
}
