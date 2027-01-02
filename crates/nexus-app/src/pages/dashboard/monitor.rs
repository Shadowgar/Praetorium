//! Read-only presentation of already admitted Status and journal evidence.
use super::*;
use nexus_journal::companion::{Status, flags as f, flags2 as g};

pub(crate) use crate::core::cockpit::Source;

enum State<'a> {
    Unknown(&'static str),
    Recorded(&'a Status, &'static str),
    Observed(&'a Status),
}

fn state(source: &Source) -> State<'_> {
    match source {
        Source::Offline => State::Unknown("Journal offline"),
        Source::Unavailable(reason) => State::Unknown(reason),
        Source::Reading {
            data,
            retained: Some(reason),
            ..
        } => State::Recorded(data, reason),
        Source::Reading { data, .. } => State::Observed(data),
        #[cfg(debug_assertions)]
        Source::Fixture(st) => {
            if let Some(reason) = crate::core::cockpit::other_vehicle(st) {
                State::Unknown(reason)
            } else if Timestamp::now().0 - st.timestamp.0 > crate::core::cockpit::RECENT_SECONDS {
                State::Recorded(st, "No recent update")
            } else {
                State::Observed(st)
            }
        }
    }
}

pub(super) fn observed_status(source: &Source) -> Option<&Status> {
    match state(source) {
        State::Observed(st) => Some(st),
        _ => None,
    }
}

fn warnings(st: &Status) -> Vec<&'static str> {
    [
        (f::OVER_HEATING, "Overheating"),
        (f::LOW_FUEL, "Low fuel"),
        (f::BEING_INTERDICTED, "Interdiction"),
        (f::IS_IN_DANGER, "Danger"),
    ]
    .into_iter()
    .filter_map(|(mask, label)| st.has(mask).then_some(label))
    .collect()
}

fn flight(st: &Status) -> &'static str {
    if st.has(f::FSD_JUMP) {
        "Jumping"
    } else if st.has(f::DOCKED) {
        "Docked"
    } else if st.has(f::LANDED) {
        "Landed"
    } else if st.has2(g::GLIDE_MODE) {
        "Glide"
    } else if st.has(f::SUPERCRUISE) {
        "Supercruise"
    } else {
        "Normal space"
    }
}

fn drive(st: &Status) -> &'static str {
    if st.has(f::FSD_JUMP) {
        "Jumping"
    } else if st.has2(g::FSD_HYPERDRIVE_CHARGING) {
        "Hyperspace charging"
    } else if st.has(f::FSD_CHARGING) {
        "Charging"
    } else if st.has(f::FSD_COOLDOWN) {
        "Cooldown"
    } else if st.has(f::FSD_MASS_LOCKED) {
        "Mass lock"
    } else {
        "No activity reported"
    }
}

fn switches(st: &Status) -> [(&'static str, &'static str); 14] {
    let on = |yes| if yes { "On" } else { "Off" };
    [
        (
            "Landing gear",
            if st.has(f::LANDING_GEAR_DOWN) {
                "Down"
            } else {
                "Up"
            },
        ),
        ("Headlights", on(st.has(f::LIGHTS_ON))),
        ("Night vision", on(st.has(f::NIGHT_VISION))),
        ("Flight assist", on(!st.has(f::FLIGHT_ASSIST_OFF))),
        (
            "Cargo scoop",
            if st.has(f::CARGO_SCOOP_DEPLOYED) {
                "Open"
            } else {
                "Shut"
            },
        ),
        (
            "Hardpoints",
            if st.has(f::SUPERCRUISE | f::FSD_JUMP) {
                "N/A"
            } else if st.has(f::HARDPOINTS_DEPLOYED) {
                "Deployed"
            } else {
                "Retracted"
            },
        ),
        (
            "HUD",
            if st.has(f::HUD_ANALYSIS_MODE) {
                "Analysis"
            } else {
                "Combat"
            },
        ),
        ("Silent running", on(st.has(f::SILENT_RUNNING))),
        (
            "Fuel scoop",
            if st.has(f::SCOOPING_FUEL) {
                "Active"
            } else {
                "Idle"
            },
        ),
        (
            "Mass lock",
            if st.has(f::FSD_MASS_LOCKED) {
                "Locked"
            } else {
                "Clear"
            },
        ),
        (
            "Supercruise overcharge",
            on(st.has2(g::SUPERCRUISE_OVERCHARGE)),
        ),
        ("Supercruise assist", on(st.has2(g::SUPERCRUISE_ASSIST))),
        ("Wing", if st.has(f::IN_WING) { "Yes" } else { "No" }),
        (
            "NPC crew",
            if st.has2(g::NPC_CREW_ACTIVE) {
                "Active"
            } else {
                "Idle"
            },
        ),
    ]
}

// Status encodes SYS, ENG and WEP in half units. Reject impossible allocations.
fn pips(st: &Status) -> Option<[u8; 3]> {
    st.pips
        .filter(|p| p.iter().all(|v| *v <= 8) && p.iter().sum::<u8>() == 12)
}

fn selected_group(st: &Status) -> String {
    match st.fire_group {
        Some(i @ 0..=10) => char::from(b'A' + i as u8).to_string(),
        Some(i) => format!("Index {i}"),
        None => "Unknown".into(),
    }
}

fn shield(st: &Status) -> &'static str {
    if st.has(f::SHIELDS_UP) { "Up" } else { "Down" }
}

fn snapshot_label(state: &State<'_>) -> String {
    match state {
        State::Unknown(reason) => format!("{reason} · recorded ship data"),
        State::Recorded(st, reason) => format!(
            "Last observed {} · {reason}",
            st.timestamp.to_local_string("%d %b %H:%M:%S")
        ),
        State::Observed(st) => format!("Observed {}", st.timestamp.to_local_string("%H:%M:%S")),
    }
}

impl<'a> State<'a> {
    fn instruments(&self) -> Option<&'a Status> {
        match self {
            Self::Observed(st) => Some(st),
            Self::Recorded(..) | Self::Unknown(_) => None,
        }
    }
    fn current_warnings(&self) -> Vec<&'static str> {
        if let Self::Observed(st) = self {
            warnings(st)
        } else {
            Vec::new()
        }
    }
}

fn signals(ui: &mut Ui, snapshot: &State<'_>) {
    let alerts = snapshot.current_warnings();
    if !alerts.is_empty() {
        let message = format!("{}  {}", icon::WARNING, alerts.join(" · "));
        let width = ui.available_width();
        let size = if widgets::line_width(ui, &message, display(14.)) <= width {
            14.
        } else {
            12.5
        };
        wrapped(ui, &message, size, 2, pal::bad());
    }
}

/// Only overlay the fields that Status actually supplied. Detail and summary use
/// the same sample so neither silently substitutes a recorded value for live data.
fn condition(gs: &GameState, snapshot: &State<'_>) -> ([Reading; 3], String) {
    let mut values = readings(gs);
    let ev = &gs.fleet.measurements;
    let hold = &gs.inventory.cargo;
    let mut used =
        (!hold.updated.is_zero() && hold.updated >= ev.since).then(|| hold.total() as f64);
    values[0].0 = "Fuel · recorded";
    values[1].0 = "Hull · recorded";
    values[2].0 = "Cargo · recorded";
    if let State::Observed(st) = snapshot {
        if let Some(main) = status_main(gs, st) {
            values[0] = (
                "Fuel · Status",
                match ev.fuel_capacity.filter(|cap| cap.is_finite() && *cap > 0. && main <= *cap) {
                    Some(cap) => {
                        let ratio = (main / cap).clamp(0.0, 1.0) as f32;
                        (
                            format!("{main:.1} / {cap} t"),
                            Some((
                                ratio,
                                if ratio < 0.25 {
                                    pal::bad()
                                } else {
                                    pal::accent()
                                },
                            )),
                        )
                    }
                    None => (format!("{main:.1} t"), None),
                },
            );
        }
        if let Some(load) = st.cargo.filter(|v| v.is_finite() && *v >= 0.0)
            && gs.in_own_main_ship() && st.timestamp >= ev.since && st.timestamp >= hold.updated
        {
            used = Some(load);
            values[2] = (
                "Cargo · Status",
                match ev.cargo_capacity {
                    Some(cap) if load > f64::from(cap) => (format!("{load} t · verify capacity"), None),
                    Some(cap) if cap > 0 => (
                        format!("{load} / {cap} t"),
                        Some((load as f32 / cap as f32, pal::accent())),
                    ),
                    Some(0) if load == 0. => ("No cargo racks".into(), None),
                    _ => (format!("{load} t"), None),
                },
            );
        }
    }
    let free = match (ev.cargo_capacity, used) {
        (Some(cap), Some(load)) if cap > 0 && load <= f64::from(cap) => {
            format!("{} t free", f64::from(cap) - load)
        }
        _ => String::new(),
    };
    (values, free)
}

fn reserve(st: &Status) -> Option<f64> {
    st.fuel
        .map(|f| f.reservoir)
        .filter(|v| v.is_finite() && (*v > 0. || *v == 0. && st.reservoir_reported))
}

#[cfg(test)]
mod tests {
    use super::*;
    use nexus_journal::companion::{Companion, CompanionKind};
    use std::sync::Arc;

    fn sample() -> GameState {
        let mut gs = GameState::default();
        gs.cmdr.fid = "synthetic".into();
        gs.journal_login_in_session = true;
        gs.fleet.current_ship_id = Some(7);
        gs.fleet
            .ships
            .insert(7, nexus_model::fleet::Ship::new(7, "krait_light"));
        gs.fleet.measurements.since = Timestamp(80);
        gs.last_event = Timestamp(90);
        gs.status = Some(Arc::new(Status {
            timestamp: Timestamp(100),
            flags: f::IN_MAIN_SHIP,
            flags2_reported: true,
            ..Default::default()
        }));
        gs
    }

    #[test]
    fn fixed_dashboard_status_file() {
        let parse = |text| {
            let Companion::Status(s) = Companion::parse(CompanionKind::Status, text).unwrap()
            else {
                panic!()
            };
            s
        };
        let raw = parse(r#"{"Flags":16777224,"Flags2":0,"Pips":[5,4,3],"FireGroup":0}"#);
        assert!(raw.flags2_reported && raw.has(f::IN_MAIN_SHIP) && raw.has(f::SHIELDS_UP));
        assert_eq!(raw.fire_group, Some(0));
        assert_eq!(
            pips(&raw).unwrap().map(|v| f32::from(v) / 2.0),
            [2.5, 2., 1.5]
        );
        let missing = parse(r#"{"Flags":16777216}"#);
        assert!(!missing.flags2_reported);
        assert_eq!(missing.fire_group, None);
        assert_eq!(pips(&missing), None);
        for values in [[0, 0, 0], [9, 2, 1], [8, 8, 8], [255, 255, 255]] {
            assert_eq!(
                pips(&Status {
                    pips: Some(values),
                    ..Default::default()
                }),
                None
            );
        }
        assert_eq!(
            pips(&Status {
                pips: Some([8, 0, 4]),
                ..Default::default()
            }),
            Some([8, 0, 4])
        );
    }

    #[test]
    fn fixed_dashboard_reservoir_zero_and_unknown_are_distinct() {
        let empty = Status::parse(r#"{"Fuel":{"FuelReservoir":0}}"#).unwrap();
        let absent = Status::parse(r#"{"Fuel":{"FuelMain":1}}"#).unwrap();
        assert_eq!(reserve(&empty), Some(0.));
        assert_eq!(reserve(&absent), None);
        assert_eq!(reserve(&Status::parse(r#"{"Fuel":{"FuelReservoir":0.6}}"#).unwrap()), Some(0.6));
    }

    #[test]
    fn fixed_dashboard_partial_readings() {
        let mut gs = sample();
        gs.fleet.measurements.fuel_capacity = Some(32.);
        gs.fleet.measurements.cargo_capacity = Some(64);
        let mut st = Status {
            timestamp: Timestamp(100),
            cargo: Some(27.),
            ..Default::default()
        };
        let (values, free) = condition(&gs, &State::Observed(&st));
        assert_eq!(free, "37 t free");
        assert_eq!(values[2].0, "Cargo · Status");
        assert_eq!(values[0].0, "Fuel · recorded");
        st.cargo = Some(65.);
        st.fuel = Some(nexus_journal::companion::StatusFuel {
            main: Some(0.),
            reservoir: 0.,
        });
        let (values, free) = condition(&gs, &State::Observed(&st));
        assert!(free.is_empty());
        assert!((values[2].1).1.is_none());
        assert!((values[2].1).0.contains("verify capacity"));
        gs.inventory.cargo.updated = Timestamp(101);
        assert_eq!(condition(&gs, &State::Observed(&st)).0[2].0, "Cargo · recorded");
        gs.inventory.cargo.updated = Timestamp(0);
        gs.location.in_srv = true;
        assert_eq!(condition(&gs, &State::Observed(&st)).0[2].0, "Cargo · recorded");
        gs.location.in_srv = false;
        assert_eq!((values[0].1).0, "0.0 / 32 t");
        assert_eq!(
            condition(&gs, &State::Recorded(&st, "Earlier")).0[2].0,
            "Cargo · recorded"
        );
        gs.fleet.measurements.fuel_capacity = None;
        assert_eq!((condition(&gs, &State::Observed(&st)).0[0].1).0, "0.0 t");
    }

    #[test]
    fn fixed_dashboard_conditions() {
        let mut st = Status::default();
        assert_eq!(flight(&st), "Normal space");
        for (index, label) in [
            (None, "Unknown"),
            (Some(0), "A"),
            (Some(10), "K"),
            (Some(11), "Index 11"),
        ] {
            st.fire_group = index;
            assert_eq!(selected_group(&st), label);
        }
        for (bit, expected) in [
            (0, "No activity reported"),
            (1 << 16, "Mass lock"),
            (1 << 17, "Charging"),
            (1 << 18, "Cooldown"),
            (1 << 30, "Jumping"),
        ] {
            st.flags = bit;
            assert_eq!(drive(&st), expected);
        }
        for (bit, expected) in [
            (1, "Docked"),
            (2, "Landed"),
            (16, "Supercruise"),
            (1 << 30, "Jumping"),
        ] {
            st.flags = bit;
            assert_eq!(flight(&st), expected);
        }
        st.flags = (1 << 19) | (1 << 20) | (1 << 22) | (1 << 23);
        st.flags2 = (1 << 12) | (1 << 19);
        assert_eq!(
            warnings(&st),
            ["Overheating", "Low fuel", "Interdiction", "Danger"]
        );
        assert_eq!(State::Observed(&st).current_warnings().len(), 4);
        let last = State::Recorded(&st, "Old");
        assert!(last.current_warnings().is_empty());
        assert!(last.instruments().is_none());
        assert!(State::Unknown("No Status").instruments().is_none());
        assert_eq!(flight(&st), "Glide");
        assert_eq!(drive(&st), "Hyperspace charging");
        st.flags = (1 << 2)
            | (1 << 3)
            | (1 << 5)
            | (1 << 6)
            | (1 << 7)
            | (1 << 8)
            | (1 << 9)
            | (1 << 10)
            | (1 << 11)
            | (1 << 16)
            | (1 << 27)
            | (1 << 28);
        st.flags2 = (1 << 20) | (1 << 21) | (1 << 22);
        assert_eq!(
            switches(&st).map(|(_, value)| value),
            [
                "Down", "On", "On", "Off", "Open", "Deployed", "Analysis", "On", "Active",
                "Locked", "On", "On", "Yes", "Active"
            ]
        );
        assert!(warnings(&st).is_empty());
        assert_eq!(shield(&st), "Up");
        st.flags |= f::SUPERCRUISE;
        assert_eq!(switches(&st)[5].1, "N/A");
    }
}

pub(super) fn watch(source: &Source) -> (Vec<&'static str>, String, bool) {
    let snapshot = state(source);
    (snapshot.current_warnings(), snapshot_label(&snapshot), matches!(snapshot, State::Observed(_)))
}

pub(super) struct Tank {
    pub main: Option<f64>,
    pub capacity: Option<f64>,
    pub observed: bool,
    pub at: Timestamp,
    pub source: &'static str,
}

impl Tank {
    pub fn ratio(&self) -> Option<f32> {
        let (main, capacity) = (self.main?, self.capacity?);
        (main <= capacity).then(|| (main / capacity) as f32)
    }
}

fn status_main(gs: &GameState, st: &Status) -> Option<f64> {
    if !gs.in_own_main_ship() || !gs.fleet.measurements.accepts_fuel_sample(st.timestamp) {
        return None;
    }
    st.fuel.and_then(|tank| tank.main).filter(|v| v.is_finite() && *v >= 0.)
}

pub(super) fn tank(gs: &GameState, source: &Source, current: bool) -> Tank {
    let ev = &gs.fleet.measurements;
    let capacity = ev.fuel_capacity.filter(|v| v.is_finite() && *v > 0.);
    if let State::Observed(st) = state(source)
        && let Some(main) = status_main(gs, st)
    {
        return Tank { main: Some(main), capacity, observed: current, at: st.timestamp, source: "Status" };
    }
    Tank {
        main: ev.fuel.filter(|v| v.is_finite() && *v >= 0.),
        capacity,
        observed: false,
        at: ev.fuel_observed_at,
        source: "Ship journal",
    }
}

mod presentation;
pub(super) use presentation::{inspect, summary};
