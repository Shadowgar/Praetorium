//! Local companion routes only. No clipboard actions, provider URLs, credentials
//! or objective edits are replayed when a commander returns.
use super::{FlightProfile, GameState, NavUi, PlannedRoute, Timestamp, Waypoint};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

const KINDS: &[&str] = &[
    "Road to riches",
    "Exobiology",
    "Bonus hunt",
    "Surface mining",
    "Shopping trip",
    "Trade run",
    "Tour",
    "Neutron",
    "Exact",
    "Carrier",
    "Squadron carrier",
];

#[derive(Serialize, Deserialize)]
struct Saved {
    version: u8,
    scope: String,
    kind: String,
    summary: String,
    stops: Vec<Waypoint>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    addresses: Vec<Option<u64>>,
    #[serde(default)]
    expedition: super::expedition::Plan,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    support_csv: String,
    visited: Vec<usize>,
    at: String,
    carrier: Option<(u64, Timestamp)>,
    flight: Option<(u64, FlightProfile)>,
    // A matching arrival anchors replay even when earlier journal files rotate.
    anchor: Option<(Timestamp, u64, String)>,
    since: Timestamp,
    #[serde(default)]
    resume: Option<Box<Saved>>,
}

type Mark = (u64, u64, usize, Option<usize>, Option<(u64, Timestamp)>);

fn mark(nav: &NavUi) -> Option<Mark> {
    nav.planned
        .as_ref()
        .map(|p| (p.id, p.expedition.revision, p.visited.len(), p.history_cursor, p.carrier_progress))
}

#[derive(Default)]
pub(crate) struct Store {
    bound: Option<((u64, u64), PathBuf, String)>,
    written: Option<Mark>,
    commander: String,
    source: PathBuf,
}

impl Store {
    pub(crate) fn unbind(&mut self) {
        *self = Self::default();
    }

    pub(crate) fn bind(&mut self, dir: &Path, source: &Path, generation: (u64, u64), gs: &GameState, nav: &mut NavUi) {
        let mut retry = false;
        if let Some((previous, _, _)) = &self.bound {
            if *previous == generation && self.commander == gs.cmdr.fid && self.source == source {
                if !std::mem::take(&mut nav.retry_recovery_read) || !nav.can_retry_restore() {
                    return;
                }
                retry = true;
            } else {
                // Never move an in-memory route or retry to another commander's file.
                self.unbind();
                *nav = NavUi::default();
            }
        }
        let Some(path) = source.to_str().filter(|_| source.is_absolute()) else {
            return;
        };
        if gs.cmdr.fid.trim().is_empty() {
            return;
        }
        let mut digest = Sha256::new();
        digest.update(path.as_bytes());
        digest.update([0]);
        digest.update(gs.cmdr.fid.as_bytes());
        let key: String = digest.finalize().iter().map(|b| format!("{b:02x}")).collect();
        let file = dir.join(format!("itinerary-{key}.json"));
        self.commander.clone_from(&gs.cmdr.fid);
        self.source = source.to_owned();
        self.bound = Some((generation, file.clone(), key.clone()));
        self.written = None;
        if nav.planned.is_some() {
            return;
        }
        let bytes = match std::fs::read(file) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                if retry { nav.recovery_notice = Some("No saved itinerary found for this commander and journal."); }
                return;
            }
            Err(_) => {
                nav.recovery_notice = Some("Could not read the saved itinerary. Check profile access.");
                return;
            }
        };
        let Some(saved) = serde_json::from_slice::<Saved>(&bytes)
            .ok()
            .filter(|s| s.version == 1 && s.scope == key)
        else {
            nav.recovery_notice = Some("Saved route unavailable. Review your destination before plotting again.");
            return;
        };
        let old_visits = saved.visited.len();
        let old_carrier = saved.carrier;
        let old_kind = saved.kind.clone();
        let old_anchor = saved.anchor.as_ref().map(|a| a.0);
        // An explicit retry must not overwrite a destination typed since startup.
        let draft = (retry && !nav.to.is_empty()).then(|| nav.to.clone());
        let restored = saved.restore(gs, nav);
        if let Some(draft) = draft { nav.to = draft; }
        if let Err(reason) = restored {
            nav.recovery_notice = Some(reason);
        } else {
            // Commit arrivals consumed while the application was closed before
            // another restart or removal of the previous anchor journal.
            if nav.planned.as_ref().is_some_and(|p| p.visited.len() != old_visits
                || p.carrier_progress != old_carrier || p.kind != old_kind
                || (p.carrier().is_none() && gs.history.jumps.last().map(|j| j.ts) != old_anchor))
            {
                self.checkpoint(generation, gs, nav);
            } else {
                self.written = mark(nav);
            }
        }
    }

    pub(crate) fn checkpoint(&mut self, generation: (u64, u64), gs: &GameState, nav: &mut NavUi) {
        let Some((bound, file, key)) = &self.bound else { return };
        let current = mark(nav);
        if generation != *bound || self.commander != gs.cmdr.fid { return; }
        let retry = std::mem::take(&mut nav.retry_recovery_write);
        if !retry && current == self.written {
            return;
        }
        // Only clearing a route removes its checkpoint. An incomplete capture must
        // leave the last recoverable itinerary intact, including during a detour.
        let result = match nav.planned.as_ref() {
            None => match std::fs::remove_file(file) {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                result => result,
            },
            Some(route) => Saved::capture(key, route, nav, gs)
                .ok_or_else(|| std::io::Error::other("Incomplete route evidence"))
                .and_then(|saved| {
                    let tmp = file.with_extension("json.tmp");
                    serde_json::to_vec(&saved)
                        .map_err(std::io::Error::other)
                        .and_then(|data| crate::settings::write_private(&tmp, &data))
                        .and_then(|_| std::fs::rename(tmp, file))
                }),
        };
        nav.recovery_write_failed = result.is_err();
        // Suppress repeated disk attempts every frame. A new change or an
        // explicit retry schedules another atomic replacement.
        self.written = current;
    }
}

impl Saved {
    fn capture(scope: &str, p: &PlannedRoute, nav: &NavUi, gs: &GameState) -> Option<Self> {
        let mut snapshot = Self::single(scope, p, nav, gs)?;
        if let Some(previous) = &nav.refill.resume {
            if p.kind != "Exact" || !previous.required_stops() {
                return None;
            }
            snapshot.resume = Some(Box::new(Self::single(scope, previous, nav, gs)?));
        }
        Some(snapshot)
    }

    fn single(scope: &str, p: &PlannedRoute, nav: &NavUi, gs: &GameState) -> Option<Self> {
        if !KINDS.contains(&p.kind) || p.waypoints.is_empty()
            || p.waypoints.iter().any(|s| s.system.trim().is_empty())
            || p.visited.windows(2).any(|w| w[0] >= w[1])
            || p.visited.last().is_some_and(|i| *i >= p.waypoints.len())
        {
            return None;
        }
        if p.carrier().is_some() && p.carrier_progress.is_none() {
            return None;
        }
        let flight = if matches!(p.kind, "Exact" | "Neutron") {
            if nav.observed_ship.is_some_and(|old| old != gs.fleet.current_ship_id) {
                return None;
            }
            Some((
                gs.fleet.current_ship_id?,
                nav.flight_profile.unwrap_or_else(|| FlightProfile::read(gs)),
            ))
        } else {
            None
        };
        let anchor = p
            .history_cursor
            .and_then(|n| n.checked_sub(1))
            .and_then(|i| gs.history.jumps.get(i))
            .map(|j| (j.ts, j.address, j.system.clone()));
        Some(Self {
            version: 1,
            scope: scope.into(),
            kind: p.kind.into(),
            summary: p.summary.clone(),
            stops: p.waypoints.clone(),
            addresses: p.addresses.clone(),
            expedition: p.expedition.clone(),
            support_csv: p.support_csv.clone(),
            visited: p.visited.clone(),
            at: p.at.clone(),
            carrier: p.carrier_progress,
            flight,
            anchor,
            since: gs.last_event,
            resume: None,
        })
    }

    fn restore(mut self, gs: &GameState, nav: &mut NavUi) -> Result<(), &'static str> {
        let mut original = None;
        if let Some(previous) = self.resume.take() {
            if self.kind != "Exact"
                || previous.scope != self.scope
                || previous.resume.is_some()
                || previous.version != 1
            {
                return Err("Incompatible saved detour. Review the itinerary.");
            }
            let mut saved = NavUi::default();
            previous.restore_single(gs, &mut saved)?;
            original = saved.planned.filter(PlannedRoute::required_stops);
            if original.is_none() {
                return Err("Original itinerary unavailable.");
            }
        }
        match self.restore_single(gs, nav) {
            Ok(()) => {
                nav.refill.resume = original;
                nav.advance_routes(gs);
                Ok(())
            }
            Err(_) if original.is_some() => {
                nav.set_planned(original);
                nav.recovery_notice = Some("Detour unavailable. Restored the original itinerary.");
                Ok(())
            }
            Err(reason) => Err(reason),
        }
    }

    fn restore_single(self, gs: &GameState, nav: &mut NavUi) -> Result<(), &'static str> {
        const INVALID: &str = "Saved itinerary invalid. Plot again to replace it.";
        let kind = KINDS.iter().copied().find(|k| *k == self.kind).ok_or(INVALID)?;
        if self.stops.is_empty()
            || self.stops.iter().any(|s| s.system.trim().is_empty())
            || (!self.addresses.is_empty() && ( !matches!(kind, "Tour" | "Bonus hunt") || self.addresses.len() != self.stops.len() || self.addresses.contains(&Some(0))))
            || self.visited.windows(2).any(|w| w[0] >= w[1])
            || self.visited.last().is_some_and(|i| *i >= self.stops.len())
            || matches!(kind, "Exact" | "Neutron") != self.flight.is_some()
        {
            return Err(INVALID);
        }
        let mut p = PlannedRoute::new(kind, self.summary, String::new(), self.stops);
        p.addresses = self.addresses;
        if p.expedition_kind() {
            p.expedition = self.expedition;
            p.support_csv = self.support_csv;
            p.expedition.stops.retain(|i, _| *i < p.waypoints.len());
        }
        p.at = self.at;
        p.done = self.visited.last().map_or(0, |i| i + 1);
        p.visited = self.visited;
        p.reconcile();
        if let Some(kind) = p.carrier() {
            let (id, _) = self.carrier.ok_or(INVALID)?;
            if gs.carrier_of(kind).id != Some(id) {
                return Err("Saved carrier identity could not be confirmed. Check the carrier before replotting.");
            }
            p.carrier_progress = self.carrier;
        } else {
            if self.carrier.is_some() {
                return Err(INVALID);
            }
            let jumps = &gs.history.jumps;
            let cursor = if let Some((ts, address, name)) = self.anchor {
                let mut matches = jumps
                    .iter()
                    .enumerate()
                    .filter(|(_, j)| j.ts == ts && j.address == address && j.system.eq_ignore_ascii_case(&name));
                match (matches.next(), matches.next()) {
                    (Some((i, _)), None) => i + 1,
                    _ => return Err("Saved arrival missing or ambiguous. Restore journal coverage or plot again."),
                }
            } else {
                jumps.partition_point(|j| j.ts <= self.since)
            };
            p.history_cursor = Some(cursor);
        }
        if let Some((id, profile)) = self.flight {
            nav.to = p.waypoints.last().unwrap().system.clone();
            if gs.fleet.current_ship_id != Some(id) || profile != FlightProfile::read(gs) {
                p.advance_for(gs);
                nav.refill.retired = Some(p);
                return Err("Saved flight inputs changed. Check the destination and plot again.");
            }
        }
        p.advance_for(gs);
        nav.set_planned(Some(p));
        nav.flight_profile = self.flight.map(|(_, profile)| profile);
        nav.recovery_notice = Some("Local itinerary restored. System visits do not confirm objective tasks.");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn game() -> GameState {
        let mut g = GameState::default();
        g.cmdr.fid = "F1".into();
        g.location.system = "A".into();
        g.journal_arrival_in_session = true;
        g.location.last_arrival = Timestamp(10);
        g.last_event = Timestamp(10);
        g
    }
    fn route(kind: &'static str) -> PlannedRoute {
        PlannedRoute::new(
            kind,
            "Trip".into(),
            "private URL".into(),
            ["A", "B", "C", "A"]
                .map(|name| Waypoint {
                    system: name.into(),
                    pos: None,
                    star_class: None,
                    jumps: 1,
                    neutron: false,
                    refuel: false,
                    scoopable: None,
                    value: None,
                    note: String::new(),
                })
                .to_vec(),
        )
    }
    fn jump(gs: &mut GameState, ts: i64, name: &str) {
        gs.location.system = name.into();
        gs.last_event = Timestamp(ts);
        gs.history.jumps.push(nexus_model::history::JumpRecord {
            ts: Timestamp(ts),
            ship: Some(1),
            system: name.into(),
            address: ts as u64,
            pos: None,
            dist: 0.,
            fuel_used: 0.,
            carrier: false,
        });
    }

    #[test]
    fn retained_location_cannot_visit_a_stop_but_recorded_jumps_still_count() {
        let mut g = game();
        let mut plan = route("Exobiology");
        plan.advance_for(&g);
        g.session.start = Timestamp(11);
        g.journal_arrival_in_session = false;
        g.location.system = "B".into();
        plan.advance_for(&g);
        assert!(plan.visited(0) && !plan.visited(1));
        jump(&mut g, 12, "C");
        plan.advance_for(&g);
        assert!(plan.visited(2) && !plan.visited(1));
        g.location.system = "B".into();
        g.location.last_arrival = Timestamp(13);
        g.journal_arrival_in_session = true;
        plan.advance_for(&g);
        assert!(plan.visited(1) && !plan.visited(3));
    }

    #[test]
    fn reviewed_tour_restart_preserves_canonical_stop_addresses() {
        let mut gs = game();
        let mut nav = NavUi::default();
        let mut p = route("Tour");
        p.addresses = vec![Some(7), Some(8), Some(9), Some(7)];
        gs.location.system_address = 7;
        p.advance_for(&gs);
        let saved = Saved::capture("scope", &p, &nav, &gs).unwrap();
        let bytes = serde_json::to_vec(&saved).unwrap();
        serde_json::from_slice::<Saved>(&bytes).unwrap().restore(&gs, &mut nav).unwrap();
        let restored = nav.planned.as_mut().unwrap();
        assert_eq!(restored.addresses, p.addresses);
        restored.arrive("B", 42);
        assert!(!restored.visited(1));
        restored.arrive("B", 8);
        assert!(restored.visited(1));
    }

    #[test]
    fn bonus_hunt_restart_checks_addresses_after_grouping() {
        let gs = game();
        let mut nav = NavUi::default();
        let mut p = route("Bonus hunt");
        let sol = 10_477_373_803;
        p.waypoints[1].pos = Some([0.; 3]);
        p.identify_bonus_stops(|name| if name == "B" { Some(sol) } else { None });
        assert_eq!(p.addresses[1], Some(sol));
        let saved = Saved::capture("scope", &p, &nav, &gs).unwrap();
        saved.restore(&gs, &mut nav).unwrap();
        let restored = nav.planned.as_mut().unwrap();
        assert!(p.same_tour(restored));
        restored.arrive("B", 42);
        assert!(!restored.visited(1));
        restored.arrive("B", sol);
        assert!(restored.visited(1));
        p.identify_bonus_stops(|_| None);
        assert!(!p.same_tour(restored));
    }

    #[test]
    fn restart_keeps_missed_stops_and_replays_only_new_arrivals() {
        let dir = std::env::temp_dir().join(format!("praetorium-route-test-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let mut g = game();
        let mut nav = NavUi::default();
        let mut store = Store::default();
        store.bind(&dir, &dir, (1, 1), &g, &mut nav);
        let mut p = route("Exobiology");
        p.advance_for(&g);
        jump(&mut g, 11, "C");
        p.advance_for(&g);
        assert_eq!(p.remaining()[0].system, "B");
        assert!(p.visited(2) && !p.visited(1));
        nav.set_planned(Some(p));
        store.checkpoint((1, 1), &g, &mut nav);
        let file = store.bound.unwrap().1;
        assert!(!std::fs::read_to_string(&file).unwrap().contains("private URL"));
        let mut nav = NavUi::default();
        g.cmdr.fid = "F2".into();
        Store::default().bind(&dir, &dir, (1, 2), &g, &mut nav);
        assert!(nav.planned.is_none());
        g.cmdr.fid = "F1".into();
        Store::default().bind(&dir, &dir.join("other"), (1, 1), &g, &mut nav);
        assert!(nav.planned.is_none());
        let mut missing = game();
        missing.location.system = "B".into();
        let mut retry_store = Store::default();
        retry_store.bind(&dir, &dir, (1, 1), &missing, &mut nav);
        assert!(nav.planned.is_none() && nav.recovery_notice.is_some());
        assert_eq!(nav.itinerary_issue(), Some("Itinerary not restored"));
        retry_store.bind(&dir, &dir, (1, 1), &g, &mut nav);
        assert!(nav.planned.is_none());
        nav.to = "Unsubmitted draft".into();
        nav.retry_recovery_read = true;
        retry_store.bind(&dir, &dir, (1, 1), &g, &mut nav);
        assert!(nav.planned.is_some() && nav.itinerary_issue().is_none());
        assert_eq!(nav.to, "Unsubmitted draft");
        assert!(!nav.retry_recovery_read);
        let mut nav = NavUi::default();
        jump(&mut g, 12, "Detour");
        jump(&mut g, 13, "A");
        let mut store = Store::default();
        store.bind(&dir, &dir, (2, 3), &g, &mut nav);
        let persisted: Saved = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
        assert_eq!(persisted.visited, vec![0, 2, 3]);
        assert_eq!(persisted.anchor.unwrap().0, Timestamp(13));
        let p = nav.planned.as_mut().unwrap();
        assert!(!p.complete());
        assert_eq!(p.remaining().len(), 1);
        assert_eq!(p.original_index(0), 1);
        jump(&mut g, 14, "B");
        p.advance_for(&g);
        assert!(p.complete() && p.skipped() == 0);
        store.checkpoint((2, 3), &g, &mut nav);
        nav.set_planned(None);
        store.checkpoint((2, 3), &g, &mut nav);
        assert!(!file.exists());
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn failed_capture_and_same_generation_identity_changes_protect_the_previous_route() {
        let dir = std::env::temp_dir().join(format!("praetorium-route-scope-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let mut g = game();
        let mut nav = NavUi::default();
        let mut store = Store::default();
        let generation = (1, 1);
        store.bind(&dir, &dir, generation, &g, &mut nav);
        nav.set_planned(Some(route("Tour")));
        store.checkpoint(generation, &g, &mut nav);
        let file = store.bound.as_ref().unwrap().1.clone();
        let previous = std::fs::read(&file).unwrap();
        nav.set_planned(Some(route("Exact")));
        store.checkpoint(generation, &g, &mut nav);
        assert!(nav.recovery_write_failed);
        assert_eq!(std::fs::read(&file).unwrap(), previous);
        g.cmdr.fid = "F2".into();
        nav.set_planned(None);
        store.checkpoint(generation, &g, &mut nav);
        assert_eq!(std::fs::read(&file).unwrap(), previous);
        nav.set_planned(Some(route("Tour")));
        store.bind(&dir, &dir, generation, &g, &mut nav);
        assert!(nav.planned.is_none() && !nav.recovery_write_failed);
        store.checkpoint(generation, &g, &mut nav);
        assert!(!store.bound.as_ref().unwrap().1.exists());
        g.cmdr.fid = "F1".into();
        store.bind(&dir, &dir, generation, &g, &mut nav);
        assert_eq!(nav.planned.as_ref().unwrap().kind, "Tour");
        nav.set_planned(None);
        store.checkpoint(generation, &g, &mut nav);
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn failed_save_retries_only_on_request_and_respects_scope() {
        let dir = std::env::temp_dir().join(format!("praetorium-itinerary-retry-{}", std::process::id()));
        let g = game();
        let mut nav = NavUi::default();
        let mut store = Store::default();
        store.bind(&dir, &dir, (1,1), &g, &mut nav);
        nav.set_planned(Some(route("Tour")));
        store.checkpoint((1,1), &g, &mut nav);
        assert!(nav.recovery_write_failed);
        std::fs::create_dir(&dir).unwrap();
        let file = store.bound.as_ref().unwrap().1.clone();
        store.checkpoint((1,1), &g, &mut nav);
        assert!(!file.exists());
        nav.retry_recovery_write = true;
        store.checkpoint((1,2), &g, &mut nav);
        assert!(!file.exists());
        store.checkpoint((1,1), &g, &mut nav);
        assert!(file.exists() && !nav.recovery_write_failed);
        nav.set_planned(None);
        store.checkpoint((1,1), &g, &mut nav);
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn expedition_optional_pass_survives_restart_without_faking_visits() {
        let mut gs = game();
        let mut p = route("Tour");
        p.advance_for(&gs);
        p.expedition.home = "Home port".into();
        p.support_csv = "saved list".into();
        let m = p.expedition.stops.entry(1).or_default();
        m.optional = true;
        m.checked = true;
        m.due = "2027-01-02 15:10".into();
        m.note = "Visit ridge".into();
        jump(&mut gs, 15, "C");
        p.advance_for(&gs);
        assert!(p.visited(2) && !p.visited(1));
        assert_eq!(p.remaining()[0].system,"A");
        let mut nav = NavUi::default();
        let saved = Saved::capture("scope", &p, &nav, &gs).unwrap();
        let bytes = serde_json::to_vec(&saved).unwrap();
        serde_json::from_slice::<Saved>(&bytes).unwrap().restore(&gs,&mut nav).unwrap();
        let restored = nav.planned.as_mut().unwrap();
        assert_eq!(restored.expedition, p.expedition);
        assert_eq!(restored.support_csv, p.support_csv);
        assert_eq!(restored.remaining()[0].system,"A");
        restored.expedition.stops.get_mut(&1).unwrap().optional=false;
        restored.reconcile();
        assert_eq!(restored.remaining()[0].system,"B");
        assert!(!restored.visited(1));
    }

    #[test]
    fn restart_during_refill_rejoins_mandatory_stops_after_detour() {
        let mut gs = game();
        gs.fleet.current_ship_id = Some(1);
        let mut nav = NavUi::default();
        let mut plan = route("Exobiology");
        plan.expedition.home = "Return to A".into();
        plan.advance_for(&gs);
        nav.set_planned(Some(plan));
        nav.refill.preparing = Some((nav.planned.as_ref().unwrap().id, "Refill".into()));
        nav.to = "Refill".into();
        let mut leg = route("Exact");
        leg.waypoints.truncate(1);
        leg.waypoints[0].system = "Refill".into();
        nav.activate_ship_route(leg, &gs);
        let saved = Saved::capture("k", nav.planned.as_ref().unwrap(), &nav, &gs).unwrap();
        let mut reopened = NavUi::default();
        saved.restore(&gs, &mut reopened).unwrap();
        assert_eq!(reopened.planned.as_ref().unwrap().kind, "Exact");
        assert!(reopened.refill.resume.is_some());
        jump(&mut gs, 15, "C");
        jump(&mut gs, 16, "Refill");
        reopened.advance_routes(&gs);
        let plan = reopened.planned.unwrap();
        assert_eq!(plan.kind, "Exobiology");
        assert_eq!(plan.expedition.home,"Return to A");
        assert_eq!(plan.remaining()[0].system, "B");
        assert!(plan.visited(2) && !plan.visited(1));
        assert!(reopened.refill.resume.is_none());
    }

    #[test]
    fn restart_rejects_changed_carrier_ship_and_invalid_occurrences() {
        let mut gs = game();
        let mut nav = NavUi::default();
        gs.fleet.current_ship_id = Some(1);
        let mut carrier = route("Carrier");
        carrier.carrier_progress = Some((7, Timestamp(1)));
        gs.carrier.id = Some(8);
        assert!(
            Saved::capture("k", &carrier, &nav, &gs)
                .unwrap()
                .restore(&gs, &mut nav)
                .is_err()
        );
        gs.carrier.id = Some(7);
        Saved::capture("k", &carrier, &nav, &gs)
            .unwrap()
            .restore(&gs, &mut nav)
            .unwrap();
        assert_eq!(nav.planned.as_ref().unwrap().remaining().len(), 4);
        let saved = Saved::capture("k", &route("Exact"), &nav, &gs).unwrap();
        gs.fleet.current_ship_id = Some(2);
        assert!(saved.restore(&gs, &mut nav).is_err());
        let mut saved = Saved::capture("k", &route("Tour"), &nav, &gs).unwrap();
        saved.visited = vec![0, 0];
        assert!(saved.restore(&gs, &mut nav).is_err());
    }
}
