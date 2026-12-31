//! Local prospect comparison. Percentages describe readings, never recoverable tonnes.
use super::{GameState, MiningPrefs, MiningSession, Timestamp, Ui, card};
use nexus_model::mining::ProspectResult;
use std::collections::BTreeSet;

fn proportion(r: &ProspectResult, target: &str) -> Option<f64> {
    if !(0.0 < r.remaining && r.remaining <= 100.0) {
        return None;
    }
    let mut rows = r
        .materials
        .iter()
        .filter(|(name, _)| name.eq_ignore_ascii_case(target));
    let Some((_, value)) = rows.next() else {
        return Some(0.0);
    };
    (rows.next().is_none() && (0.0..=100.0).contains(value)).then_some(*value)
}

#[derive(Default)]
pub(super) struct Distribution {
    eligible: usize,
    hits: usize,
    qualified: usize,
    total: f64,
    best: f64,
    bins: [usize; 4],
}

pub(super) fn distribution(s: &MiningSession, target: &str, minimum: u8) -> Distribution {
    let mut d = Distribution::default();
    for v in s.prospects.iter().filter_map(|r| proportion(r, target)) {
        d.eligible += 1;
        if v <= 0.0 {
            continue;
        }
        d.hits += 1;
        d.qualified += usize::from(v >= f64::from(minimum));
        d.total += v;
        d.best = d.best.max(v);
        d.bins[((v / 10.) as usize).min(3)] += 1;
    }
    d
}

impl Distribution {
    pub(super) fn summary(&self, name: &str) -> Option<String> {
        (self.hits > 0).then(|| {
            format!(
                "Best {name} {:.1}% · {}/{} non-depleted hits · all {:.1}% · hits {:.1}%",
                self.best,
                self.hits,
                self.eligible,
                self.total / self.eligible as f64,
                self.total / self.hits as f64
            )
        })
    }
}

fn suggestion(r: &ProspectResult, target: &str, minimum: u8) -> String {
    let Some(v) = proportion(r, target) else {
        return "Depleted or incomplete · recheck".into();
    };
    if r.motherlode
        .as_deref()
        .is_some_and(|name| name.eq_ignore_ascii_case(target))
    {
        return "Core match · check charges".into();
    }
    if v == 0.0 {
        return "Skip · target absent from report".into();
    }
    if v < f64::from(minimum) {
        return format!("Skip · {v:.1}% below {minimum}%");
    }
    format!("Laser candidate · {v:.1}%")
}

pub(crate) fn prospect_advice(
    gs: &GameState,
    prefs: &MiningPrefs,
    now: Timestamp,
) -> Option<(String, String, String)> {
    let target = prefs.prospect_target.trim();
    let s = gs.mining.session.as_ref()?;
    let r = s.prospects.last()?;
    let loc = &gs.location;
    if target.is_empty()
        || s.surface
        || gs.game_closed
        || gs.session.end.is_some()
        || !gs.journal_arrival_in_session
        || loc.hyperspace
        || loc.system_address == 0
        || s.system.is_empty()
        || !s.system.eq_ignore_ascii_case(&loc.system)
        || s.body != loc.body
        || s.ship_id.is_none()
        || s.ship_id != gs.aboard()
        || r.ts.is_zero()
        || r.ts < loc.last_arrival.max(gs.session.start)
        || !(0..=crate::core::cockpit::RECENT_SECONDS).contains(&now.secs_since(r.ts))
    {
        return None;
    }
    let cargo = &gs.inventory.cargo;
    let ship = &gs.fleet.measurements;
    let free = ship
        .cargo_capacity
        .filter(|cap| {
            *cap > 0
                && !cargo.updated.is_zero()
                && cargo.updated >= ship.since.max(gs.session.start)
                && cargo.updated <= now
        })
        .map(|cap| i64::from(cap) - cargo.total())
        .filter(|n| *n >= 0);
    let decision = match free {
        Some(0) => "Hold · recorded cargo full".into(),
        _ => suggestion(r, target, prefs.minimum_yield),
    };
    let space = free.map_or_else(|| "Check cargo space".into(), |n| format!("{n} t free"));
    Some((
        target.to_string(),
        decision,
        format!("{} · {space}", r.ts.to_local_string("%H:%M:%S")),
    ))
}

pub(super) fn prospect_panel(ui: &mut Ui, gs: &GameState, prefs: &mut MiningPrefs) -> bool {
    let sessions = || {
        gs.mining
            .session
            .iter()
            .chain(gs.mining.history.iter().rev())
            .filter(|s| !s.surface && !s.prospects.is_empty())
    };
    let names: BTreeSet<_> = sessions()
        .flat_map(|s| s.best_proportion.keys().chain(s.motherlodes.keys()))
        .collect();
    if names.is_empty() && prefs.prospect_target.is_empty() {
        return false;
    }
    let mut changed = false;
    card(ui, "Prospect target", |ui| {
        ui.horizontal_wrapped(|ui| {
            egui::ComboBox::from_id_salt("prospect-target")
                .selected_text(if prefs.prospect_target.is_empty() {
                    "Off"
                } else {
                    prefs.prospect_target.as_str()
                })
                .show_ui(ui, |ui| {
                    changed |= ui
                        .selectable_value(&mut prefs.prospect_target, String::new(), "Off")
                        .changed();
                    for name in names {
                        changed |= ui
                            .selectable_value(
                                &mut prefs.prospect_target,
                                name.clone(),
                                name.as_str(),
                            )
                            .changed();
                    }
                });
            changed |= ui
                .add(
                    egui::Slider::new(&mut prefs.minimum_yield, 0..=100)
                        .suffix("%")
                        .text("Laser minimum"),
                )
                .changed();
        });
        if prefs.prospect_target.is_empty() {
            ui.small("Choose a recorded mineral to compare sessions and show recent prospects in the overlay.");
            return;
        }
        if let Some((name, advice, scope)) = prospect_advice(gs, prefs, Timestamp::now()) {
            ui.strong(format!("{name} · {advice}"));
            ui.label(scope);
        } else {
            ui.label("Waiting for a recent prospect on the current ship.");
        }
        ui.small("Check equipment and cargo before mining. The threshold applies to laser readings only.");
        ui.collapsing("Compare recorded runs", |ui| {
            for s in sessions() {
                let d = distribution(s, &prefs.prospect_target, prefs.minimum_yield);
                let ship = s
                    .ship_id
                    .map_or_else(|| "Unknown ship".into(), |id| format!("Ship {id}"));
                ui.separator();
                ui.strong(format!(
                    "{} · {} · {} · {ship}",
                    s.start.to_local_string("%d %b %H:%M"),
                    s.system,
                    s.body.as_deref().unwrap_or("Ring unknown")
                ));
                if d.eligible == 0 {
                    ui.label("No usable readings");
                    continue;
                }
                if let Some(summary) = d.summary(&prefs.prospect_target) {
                    ui.label(summary);
                }
                ui.label(format!(
                    "{} of {} meet target ({:.1}%) · {} excluded",
                    d.qualified,
                    d.eligible,
                    100. * d.qualified as f64 / d.eligible as f64,
                    s.prospects.len() - d.eligible
                ));
                let [a, b, c, e] = d.bins;
                ui.label(format!(
                    "Positive hits · below 10% {a} · 10–<20% {b} · 20–<30% {c} · 30%+ {e}"
                ));
                let cores = s
                    .motherlodes
                    .get(&prefs.prospect_target)
                    .copied()
                    .unwrap_or_default();
                ui.label(format!(
                    "{cores} matching cores · {} rocks cracked",
                    s.cracked
                ));
                if s.last_activity > s.start {
                    ui.label(format!(
                        "All refinery output · {:.1} t/h",
                        s.tons_per_hour()
                    ));
                }
            }
            ui.small("A prospect reading cannot establish extraction method or future yield.");
        });
    });
    changed
}

#[test]
fn prospect_overlay_requires_opt_in_current_ship_and_recent_evidence() {
    let mut gs = GameState::default();
    gs.location.system_address = 42;
    gs.location.system = "Sol".into();
    gs.journal_arrival_in_session = true;
    gs.fleet.current_ship_id = Some(1);
    gs.mining.session = Some(MiningSession {
        ship_id: Some(1),
        system: "Sol".into(),
        prospects: vec![ProspectResult {
            ts: Timestamp(100),
            remaining: 100.,
            materials: vec![("Gold".into(), 24.)],
            ..Default::default()
        }],
        ..Default::default()
    });
    let mut prefs = MiningPrefs::default();
    assert!(prospect_advice(&gs, &prefs, Timestamp(100)).is_none());
    prefs.prospect_target = "Gold".into();
    assert!(
        prospect_advice(&gs, &prefs, Timestamp(101))
            .unwrap()
            .1
            .starts_with("Laser")
    );
    assert!(prospect_advice(&gs, &prefs, Timestamp(900)).is_none());
    gs.fleet.current_ship_id = Some(2);
    assert!(prospect_advice(&gs, &prefs, Timestamp(101)).is_none());
}

#[test]
fn prospect_selection_excludes_depletion_and_separates_core_from_laser() {
    let rock = |remaining, value| ProspectResult {
        remaining,
        materials: vec![("Gold".into(), value)],
        ..Default::default()
    };
    let mut core = rock(100., 3.);
    core.motherlode = Some("Gold".into());
    assert!(suggestion(&core, "Gold", 20).starts_with("Core"));
    assert!(suggestion(&rock(50., 20.), "Gold", 20).starts_with("Laser"));
    assert!(suggestion(&rock(100., 19.), "Gold", 20).starts_with("Skip"));
    let run = MiningSession {
        prospects: vec![
            rock(0., 95.),
            rock(100., 110.),
            rock(80., 20.),
            core,
            rock(90., 0.),
        ],
        ..Default::default()
    };
    let d = distribution(&run, "Gold", 20);
    assert_eq!(
        (d.eligible, d.hits, d.qualified, d.best, d.total),
        (3, 2, 1, 20., 23.)
    );
    assert_eq!(d.bins, [1, 0, 1, 0]);
}
