//! Local prospect comparison. Percentages describe readings, never recoverable tonnes.
use super::{GameState, MiningPrefs, MiningSession, Timestamp, Ui, card};
use nexus_model::mining::ProspectResult;
use std::collections::BTreeSet;

fn proportion(r: &ProspectResult, target: &str) -> Option<f64> {
    if !(0.0 < r.remaining && r.remaining <= 100.0)
        || r.materials.is_empty()
        || r.materials
            .iter()
            .any(|(name, v)| name.trim().is_empty() || !(0.0..=100.0).contains(v))
    {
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
    if r.remaining == 0. {
        return "Skip · depleted".into();
    }
    if r.materials.is_empty() && r.motherlode.is_none() {
        return "Await composition".into();
    }
    if !(0.0 < r.remaining && r.remaining <= 100.) {
        return "Await valid reading".into();
    }
    if r.motherlode
        .as_deref()
        .is_some_and(|name| name.eq_ignore_ascii_case(target))
    {
        return "Core match · check charges".into();
    }
    let Some(v) = proportion(r, target) else {
        return "Await complete composition".into();
    };
    if v == 0.0 {
        return "Skip · target absent from report".into();
    }
    if v < f64::from(minimum) {
        return format!("Skip · {v:.1}% below {minimum}%");
    }
    format!("Laser mine · {v:.1}% meets {minimum}%")
}

pub(crate) fn prospect_advice(
    gs: &GameState,
    prefs: &MiningPrefs,
    now: Timestamp,
) -> Option<(String, String, String)> {
    let target = prefs.prospect_target.trim();
    let s = current_ring(gs)?;
    let r = s.prospects.last()?;
    if target.is_empty()
        || r.ts.is_zero()
        || r.ts < gs.location.last_arrival.max(gs.session.start)
        || !(0..=crate::core::cockpit::RECENT_SECONDS).contains(&now.secs_since(r.ts))
    {
        return None;
    }
    let free = remaining(gs, now);
    let decision = match free {
        Some(0) => "Hold · recorded cargo full".into(),
        _ => suggestion(r, target, prefs.minimum_yield),
    };
    let space = free.map_or_else(|| "Check cargo space".into(), |n| format!("{n} t free"));
    Some((
        target.to_string(),
        decision,
        format!(
            "{} s ago · {:.0}% remaining · {space}",
            now.secs_since(r.ts),
            r.remaining
        ),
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
        let now = Timestamp::now();
        if let Some((name, advice, scope)) = prospect_advice(gs, prefs, now) {
            ui.strong(format!("{name} · {advice}"));
            ui.label(scope);
            if let Some(r) = current_ring(gs).and_then(|s| s.prospects.last()) {
                ui.label(
                    r.materials
                        .iter()
                        .map(|(n, v)| format!("{n} {v:.1}%"))
                        .collect::<Vec<_>>()
                        .join(" · "),
                );
                if let Some(core) = &r.motherlode {
                    ui.label(format!("Core · {core}"));
                }
            }
        } else {
            ui.label("Waiting for a recent prospect on the current ship.");
        }
        operations(ui, gs, &prefs.prospect_target, now);
        if let Some(s) = current_ring(gs) {
            let recent: Vec<_> = s
                .prospects
                .iter()
                .rev()
                .filter_map(|r| proportion(r, &prefs.prospect_target))
                .take(10)
                .collect();
            if recent.len() >= 5 {
                let mean = |values: &[f64]| values.iter().sum::<f64>() / values.len() as f64;
                let mut line = format!(
                    "Last 5 usable prospects · {:.1}% mean including misses",
                    mean(&recent[..5])
                );
                if recent.len() == 10 {
                    line.push_str(&format!(" · previous 5 {:.1}%", mean(&recent[5..])));
                }
                ui.small(line);
            }
        }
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
    assert!(suggestion(&rock(0., 25.), "Gold", 0).starts_with("Skip"));
    assert!(suggestion(&rock(100., 0.), "Gold", 0).starts_with("Skip"));
    assert!(suggestion(&rock(100., 25.), "Silver", 0).starts_with("Skip"));
    assert!(suggestion(&rock(100., 110.), "Gold", 0).starts_with("Await"));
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

pub(crate) fn current_ring(gs: &GameState) -> Option<&MiningSession> {
    let s = gs.mining.session.as_ref()?;

    let loc = &gs.location;
    if s.surface
        || gs.game_closed
        || gs.session.end.is_some()
        || !gs.journal_arrival_in_session
        || loc.hyperspace
        || loc.docked
        || loc.in_srv
        || loc.on_foot
        || loc.system_address == 0
        || s.system.is_empty()
        || !s.system.eq_ignore_ascii_case(&loc.system)
        || s.body != loc.body
        || s.ship_id.is_none()
        || s.ship_id != gs.aboard()
    {
        return None;
    }
    Some(s)
}

fn remaining(gs: &GameState, now: Timestamp) -> Option<i64> {
    let cargo = &gs.inventory.cargo;
    let ship = &gs.fleet.measurements;
    ship.cargo_capacity
        .filter(|cap| {
            *cap > 0
                && !cargo.transfer_pending()
                && !cargo.updated.is_zero()
                && cargo.items.iter().all(|i| i.count >= 0)
                && cargo.updated >= ship.since.max(gs.session.start)
                && cargo.updated <= now
        })
        .map(|cap| i64::from(cap) - cargo.total())
        .filter(|n| *n >= 0)
}

fn pace(s: &MiningSession, target: &str) -> Option<(u32, f64)> {
    if s.last_activity <= s.start || s.start.is_zero() {
        return None;
    }
    let tonnes = s
        .refined
        .iter()
        .filter(|(name, _)| name.eq_ignore_ascii_case(target))
        .map(|(_, t)| *t)
        .sum::<u32>();
    Some((tonnes, f64::from(tonnes) * 3600. / s.duration_secs() as f64))
}

fn operations(ui: &mut Ui, gs: &GameState, target: &str, now: Timestamp) {
    let Some(s) = current_ring(gs) else { return };
    let rate = pace(s, target);
    if let Some((tonnes, r)) = rate {
        ui.strong(format!("{target} · {tonnes} t refined · {r:.1} t/h"));
        if r > 0. {
            ui.label(format!(
                "~{:.0} min per 100 t at this session pace",
                6000. / r
            ));
        }
    } else {
        ui.label("Target rate awaiting timed refinery activity.");
    }
    let Some(free) = remaining(gs, now) else {
        ui.label("Hold and limpets unverified · check the current ship manifest.");
        return;
    };
    let cargo = &gs.inventory.cargo;
    let drones = cargo.count("drones");
    ui.label(format!(
        "{free} t free · {drones} limpets · manifest {}",
        cargo.updated.to_local_string("%H:%M:%S")
    ));
    if free == 0 {
        ui.strong("Hold full · return to unload before refining more.");
    } else if drones == 0 {
        ui.strong("No limpets recorded · check resupply before prospecting.");
    } else if s.last_activity > s.start && s.total_refined() > 0 && !s.start.is_zero() {
        ui.label(format!(
            "~{:.0} min to fill at all-mineral pace if cargo and limpet use stay unchanged",
            60. * free as f64 / s.tons_per_hour()
        ));
    }
    if target.eq_ignore_ascii_case("Tritium") {
        let stock: i64 = cargo
            .items
            .iter()
            .filter(|i| i.symbol == "tritium" && i.mission_id.is_none() && i.stolen == 0)
            .map(|i| i.count)
            .sum();
        let c = &gs.carrier;
        ui.label(format!("{stock} t clean non-mission Tritium aboard"));
        if c.active(now)
            && !c.fuel_updated.is_zero()
            && c.fuel_updated >= gs.session.start
            && c.fuel_updated <= now
            && (0..=1000).contains(&c.fuel)
        {
            let room = 1000 - c.fuel;
            ui.label(format!(
                "Personal tank · {} t recorded at {} · {room} t to full",
                c.fuel,
                c.fuel_updated.to_local_string("%H:%M:%S")
            ));
            if room == 0 {
                ui.label("Tank recorded full. Check storage before returning.");
            } else if stock >= room {
                ui.strong("Enough aboard to top up · check return route and docking access.");
            } else if room - stock > free {
                ui.label(
                    "A full top-up needs more than this hold can take. Plan staged deliveries.",
                );
            } else if let Some((_, r)) = rate.filter(|(_, r)| *r > 0.) {
                ui.label(format!(
                    "~{:.0} min for the top-up at target pace if space remains",
                    60. * (room - stock) as f64 / r
                ));
            }
        } else {
            ui.label("Refresh Carrier Management for a current personal tank reading.");
        }
    }
}

#[test]
fn target_pace_and_manifest_are_independent() {
    let s = MiningSession {
        start: Timestamp(1),
        last_activity: Timestamp(3131),
        refined: [("Tritium".into(), 145), ("Other".into(), 17)].into(),
        ..Default::default()
    };
    let (t, r) = pace(&s, "Tritium").unwrap();
    assert_eq!(
        (t, format!("{r:.1}"), format!("{:.0}", 6000. / r)),
        (145, "166.8".into(), "36".into())
    );
    assert!(s.tons_per_hour() > r);
    let mut gs = GameState::default();
    gs.fleet.measurements.cargo_capacity = Some(200);
    assert_eq!(remaining(&gs, Timestamp(5)), None);
    gs.inventory.cargo.updated = Timestamp(4);
    gs.inventory
        .cargo
        .adjust_at(Timestamp(4), "drones", None, 20, None);
    assert_eq!(remaining(&gs, Timestamp(5)), Some(180));
}
