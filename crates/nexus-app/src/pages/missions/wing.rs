//! Manual coordination only. No teammate accounts, invitations or mission changes.
use super::{BTreeMap, GameState, Mission, Timestamp, Ui, footnote};

#[derive(Default)]
pub(super) struct Checklist {
    scope: Option<(String, Timestamp)>,
    members: [String; 3],
    rows: BTreeMap<u64, Checks>,
}

#[derive(Default)]
struct Checks {
    identity: Option<egui::Id>,
    shared: bool,
    acknowledged: [bool; 3],
    ready: bool,
    turn_in: bool,
}

impl Checklist {
    fn refresh(&mut self, gs: &GameState, now: Timestamp) {
        let scope = (gs.cmdr.fid.clone(), gs.session.start);
        if self.scope.as_ref() != Some(&scope) {
            *self = Self { scope: Some(scope), ..Default::default() };
        }
        self.rows.retain(|id, _| gs.missions.active.get(id).is_some_and(|m| eligible(m, now)));
        for m in gs.missions.active.values().filter(|m| eligible(m, now)) {
            let id = egui::Id::new((m.id, m.accepted, &m.faction, &m.destination_system, &m.destination_station,
                &m.target_faction, &m.target, m.expiry, m.kill_count, &m.name));
            let row = self.rows.entry(m.id).or_default();
            if row.identity != Some(id) { *row = Checks { identity: Some(id), ..Default::default() }; }
        }
    }

    fn reset_member(&mut self, i: usize) {
        for row in self.rows.values_mut() {
            row.acknowledged[i] = false;
            row.ready = false;
            row.turn_in = false;
        }
    }
}

fn eligible(m: &Mission, now: Timestamp) -> bool {
    m.id != 0 && m.wing && !m.redirected && m.expiry.is_none_or(|t| t > now)
}

pub(super) fn show(ui: &mut Ui, gs: &GameState, now: Timestamp, state: &mut Checklist) {
    state.refresh(gs, now);
    if state.rows.is_empty() { return; }
    ui.collapsing(format!("Wing checklist · {} active wing missions", state.rows.len()), |ui| {
        footnote(ui, "Session notes only. Confirm sharing, acknowledgments and hand-in with your wing in game. Names and checks stay here.");
        ui.horizontal_wrapped(|ui| {
            for i in 0..3 {
                if ui.add(egui::TextEdit::singleline(&mut state.members[i]).hint_text(format!("Wingmate {}", i+1))
                    .desired_width(145.0).char_limit(48)).changed() { state.reset_member(i); }
            }
        });
        let mut issuers = BTreeMap::new();
        for id in state.rows.keys() {
            if let Some(m) = gs.missions.active.get(id) { *issuers.entry(m.faction.as_str()).or_insert(0) += 1; }
        }
        ui.horizontal_wrapped(|ui| {
            ui.label("By issuer");
            for (issuer, n) in issuers { ui.label(format!("{} · {n}", if issuer.is_empty() { "Unknown" } else { issuer })); }
        });
        for (id, checks) in &mut state.rows {
            let Some(m) = gs.missions.active.get(id) else { continue };
            ui.push_id(id, |ui| {
                ui.separator();
                ui.strong(format!("{} · {} · #{id}", m.title, m.faction));
                ui.label(format!("{} · {}", m.destination_system.as_deref().unwrap_or("Destination unknown"),
                    m.expiry.map_or_else(|| "Deadline unknown".into(), |t| t.to_local_string("Due %d %b %H:%M"))));
                ui.horizontal_wrapped(|ui| {
                    if ui.checkbox(&mut checks.shared, "Shared in game").changed() {
                        checks.acknowledged = [false; 3];
                        checks.ready = false;
                        checks.turn_in = false;
                    }
                    for (i, name) in state.members.iter().enumerate().filter(|(_, name)| !name.trim().is_empty()) {
                        ui.push_id(i, |ui| {
                            if ui.add_enabled(checks.shared, egui::Checkbox::new(&mut checks.acknowledged[i], format!("{} acknowledged", name.trim()))).changed() {
                                checks.ready = false;
                                checks.turn_in = false;
                            }
                        });
                    }
                    let all = state.members.iter().enumerate().all(|(i, n)| n.trim().is_empty() || checks.acknowledged[i]);
                    if ui.add_enabled(checks.shared && all, egui::Checkbox::new(&mut checks.ready, "Ready")).changed() { checks.turn_in = false; }
                    ui.add_enabled(checks.ready, egui::Checkbox::new(&mut checks.turn_in, "Turn-in coordinated"));
                });
            });
        }
    });
}

#[test]
fn wing_checks_retire_on_roster_mission_and_session_changes() {
    let mut gs = GameState::default();
    let mut state = Checklist::default();
    gs.missions.active.insert(1, Mission { id: 1, wing: true, ..Default::default() });
    gs.missions.active.insert(2, Mission { id: 2, wing: false, ..Default::default() });
    state.refresh(&gs, Timestamp(1));
    assert_eq!(state.rows.len(), 1);
    let row = state.rows.get_mut(&1).unwrap();
    row.shared = true;
    row.ready = true;
    row.acknowledged[0] = true;
    state.reset_member(0);
    assert!(!state.rows[&1].ready && !state.rows[&1].acknowledged[0]);
    gs.missions.active.get_mut(&1).unwrap().destination_system = Some("New".into());
    state.refresh(&gs, Timestamp(2));
    assert!(!state.rows[&1].shared);
    state.members[0] = "A".into();
    gs.session.start = Timestamp(3);
    state.refresh(&gs, Timestamp(3));
    assert!(state.members[0].is_empty());
    gs.missions.active.get_mut(&1).unwrap().expiry = Some(Timestamp(4));
    state.refresh(&gs, Timestamp(4));
    assert!(state.rows.is_empty());
}
