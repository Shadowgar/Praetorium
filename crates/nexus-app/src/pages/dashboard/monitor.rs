//! Read-only presentation of already admitted Status and journal evidence.
use super::*;
use nexus_journal::companion::{Status, flags as f, flags2 as g};

pub(crate) enum Source {
    Offline,
    Unavailable,
    Current(Timestamp),
    #[cfg(debug_assertions)]
    Fixture(Box<Status>),
}

enum State<'a> {
    Unknown(&'static str),
    Recorded(Timestamp),
    Observed(&'a Status),
}

fn state<'a>(gs: &'a GameState, source: &'a Source, now: Timestamp) -> State<'a> {
    let loc = &gs.location;
    if matches!(source, Source::Offline) {
        return State::Unknown("Journal offline");
    }
    if gs.at_main_menu || gs.game_stopped() {
        return State::Unknown("Game closed or in menu");
    }
    if loc.on_foot {
        return State::Unknown("On foot");
    }
    if loc.in_taxi {
        return State::Unknown("Taxi passenger");
    }
    if loc.multicrew {
        return State::Unknown("Multicrew");
    }
    if loc.in_srv {
        return State::Unknown("In SRV");
    }
    if loc.in_fighter {
        return State::Unknown("In fighter");
    }
    let (st, session) = match source {
        Source::Offline => return State::Unknown("Journal offline"),
        Source::Unavailable => return State::Unknown("No verified Status"),
        Source::Current(start) => {
            let Some(st) = gs.status.as_deref() else {
                return State::Unknown("No ship Status");
            };
            if gs.cmdr.fid.is_empty() || start.is_zero() || !gs.journal_login_in_session {
                return State::Unknown("Session unverified");
            }
            (st, *start)
        }
        #[cfg(debug_assertions)]
        Source::Fixture(st) => (st.as_ref(), Timestamp::default()),
    };
    if st.on_foot()
        || st.has2(
            g::ON_FOOT_IN_STATION
                | g::ON_FOOT_ON_PLANET
                | g::ON_FOOT_IN_HANGAR
                | g::ON_FOOT_SOCIAL_SPACE
                | g::ON_FOOT_EXTERIOR,
        )
    {
        return State::Unknown("On foot");
    }
    if st.has2(g::IN_TAXI | g::IN_MULTICREW | g::TELEPRESENCE_MULTICREW | g::PHYSICAL_MULTICREW)
        || st.has(f::IN_SRV | f::IN_FIGHTER)
        || !st.has(f::IN_MAIN_SHIP)
        || gs.fleet.left_at.is_some()
        || gs.aboard().is_none()
        || gs.fleet.current().is_none()
        || !st.flags2_reported
    {
        return State::Unknown("Main ship not verified");
    }
    // A journal event can change vessel without changing commander. The Status file has
    // neither ID, and timestamps have second resolution. Preserve the R2 strict boundary.
    if st.timestamp.is_zero()
        || st.timestamp <= session
        || st.timestamp <= gs.fleet.measurements.since
        || st.timestamp <= gs.last_event
        || st.timestamp > now
    {
        return State::Unknown("Awaiting newer ship Status");
    }
    if now.0.saturating_sub(st.timestamp.0) > 30 {
        return State::Recorded(st.timestamp);
    }
    State::Observed(st)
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
        "No flag"
    }
}

fn switches(st: &Status) -> [(&'static str, &'static str); 15] {
    let on = |yes| if yes { "On" } else { "Off" };
    [
        ("Gear", if st.has(f::LANDING_GEAR_DOWN) { "Down" } else { "Up" }),
        ("Lights", on(st.has(f::LIGHTS_ON))),
        ("Night vision", on(st.has(f::NIGHT_VISION))),
        ("Assist", on(!st.has(f::FLIGHT_ASSIST_OFF))),
        (
            "Scoop",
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
                "Out"
            } else {
                "In"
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
        ("Silent", on(st.has(f::SILENT_RUNNING))),
        ("Fuel scoop", if st.has(f::SCOOPING_FUEL) { "Active" } else { "Idle" }),
        ("Mass lock", on(st.has(f::FSD_MASS_LOCKED))),
        ("Overcharge", on(st.has2(g::SUPERCRUISE_OVERCHARGE))),
        ("Cruise aid", on(st.has2(g::SUPERCRUISE_ASSIST))),
        ("Wing", if st.has(f::IN_WING) { "Yes" } else { "No" }),
        ("NPC crew", if st.has2(g::NPC_CREW_ACTIVE) { "Active" } else { "Idle" }),
        ("Shields", if st.has(f::SHIELDS_UP) { "Up" } else { "Down" }),
    ]
}

// Status encodes SYS, ENG and WEP in half units. Reject impossible allocations.
fn pips(st: &Status) -> Option<[u8; 3]> {
    st.pips
        .filter(|p| p.iter().all(|v| *v <= 8) && p.iter().sum::<u8>() == 12)
}

fn distribution(ui: &mut Ui, st: &Status) {
    let Some(power) = pips(st) else {
        caption(ui, "Power allocation unavailable");
        return;
    };
    ui.columns(3, |cols| {
        for ((col, label), count) in cols.iter_mut().zip(["SYS", "ENG", "WEP"]).zip(power) {
            let (r, resp) = col.allocate_exact_size(Vec2::new(col.available_width(), 20.0), egui::Sense::hover());
            resp.on_hover_text(
                "Power sent to systems, engines and weapons. Each block represents one pip, not capacitor charge.",
            );
            let val = format!("{label} {:.1}", f32::from(count) / 2.0);
            col.painter().text(
                r.left_center(),
                egui::Align2::LEFT_CENTER,
                val,
                display(12.0),
                pal::text(),
            );
            let pitch = ((r.width() - 56.0) / 4.0).clamp(5.0, 18.0);
            for i in 0..4 {
                let mut block = egui::Rect::from_min_size(
                    egui::pos2(r.right() - pitch * (4 - i) as f32, r.center().y - 4.0),
                    Vec2::new(pitch - 2.0, 8.0),
                );
                col.painter().rect_filled(block, 2, pal::separator());
                block.max.x = block.min.x + block.width() * f32::from(count.saturating_sub(i * 2).min(2)) / 2.0;
                if block.width() > 0.0 {
                    col.painter().rect_filled(block, 2, pal::accent());
                }
            }
        }
    });
}

fn signal(ui: &mut Ui, st: &Status, detail: bool) {
    let alerts = warnings(st);
    if !alerts.is_empty() {
        let message = format!("{}  {}", icon::WARNING, alerts.join(" · "));
        wrapped(
            ui,
            &message,
            13.0,
            if detail || ui.available_width() < 355.0 { 2 } else { 1 },
            pal::bad(),
        );
    }
}

fn indicators(ui: &mut Ui, st: &Status, detail: bool) {
    let items = switches(st);
    let columns = if ui.available_width() >= 445.0 {
        4
    } else if ui.available_width() >= 332.0 {
        3
    } else {
        2
    };
    let rows = if detail {
        items.len()
    } else {
        ((ui.available_height() - 2.0) / 20.0).floor() as usize
    };
    for row in items[..14].chunks(columns).take(rows) {
        ui.columns(columns, |cols| {
            for (col, (name, val)) in cols.iter_mut().zip(row) {
                let text = format!("{name}  {val}");
                if detail {
                    col.label(text);
                } else {
                    let ink = if matches!(*val, "On" | "Active" | "Down" | "Open" | "Out" | "Yes") {
                        pal::text()
                    } else {
                        pal::dim()
                    };
                    line(col, text, 12.0, ink);
                }
            }
        });
    }
}

fn snapshot_label(state: &State<'_>) -> String {
    match state {
        State::Unknown(reason) => format!("{reason} · recorded ship data"),
        State::Recorded(at) => format!("Status stale · {}", at.to_local_string("%d %b %H:%M:%S")),
        State::Observed(st) => format!("{} · {}", flight(st), st.timestamp.to_local_string("%H:%M:%S")),
    }
}

/// Only overlay the fields that Status actually supplied. Detail and summary use
/// the same sample so neither silently substitutes a recorded value for live data.
fn condition(gs: &GameState, snapshot: &State<'_>) -> ([Reading; 3], String) {
    let mut values = readings(gs);
    let ev = &gs.fleet.measurements;
    let hold = &gs.inventory.cargo;
    let mut used = (!hold.updated.is_zero() && hold.updated >= ev.since).then(|| hold.total() as f64);
    values[0].0 = "Fuel · recorded";
    values[1].0 = "Hull · recorded";
    values[2].0 = "Cargo · recorded";
    if let State::Observed(st) = snapshot {
        if let Some(main) = st
            .fuel
            .and_then(|tank| tank.main)
            .filter(|v| v.is_finite() && *v >= 0.0)
        {
            values[0] = (
                "Fuel · Status",
                match ev.fuel_capacity.filter(|cap| *cap > 0.) {
                    Some(cap) => {
                        let ratio = (main / cap).clamp(0.0, 1.0) as f32;
                        (
                            format!("{main:.1} / {cap} t"),
                            Some((ratio, if ratio < 0.25 { pal::bad() } else { pal::accent() })),
                        )
                    }
                    None => (format!("{main:.1} t"), None),
                },
            );
        }
        if let Some(load) = st.cargo.filter(|v| v.is_finite() && *v >= 0.0) {
            used = Some(load);
            values[2] = (
                "Cargo · Status",
                match ev.cargo_capacity {
                    Some(cap) if cap > 0 => (
                        format!("{load} / {cap} t"),
                        Some(((load as f32 / cap as f32).min(1.), pal::accent())),
                    ),
                    Some(0) if load == 0. => ("No cargo racks".into(), None),
                    _ => (format!("{load} t"), None),
                },
            );
        }
    }
    let free = match (ev.cargo_capacity, used) {
        (Some(cap), Some(load)) if cap > 0 && load <= f64::from(cap) => format!("{} t free", f64::from(cap) - load),
        _ => String::new(),
    };
    (values, free)
}

pub(super) fn inspect(ui: &mut Ui, gs: &GameState, source: &Source, media: &Catalogue) {
    let snapshot = state(gs, source, Timestamp::now());
    let (measured, free) = condition(gs, &snapshot);
    ui.strong(snapshot_label(&snapshot));
    if !free.is_empty() {
        ui.label(format!("Cargo space · {free}"));
    }
    if let State::Observed(st) = snapshot {
        signal(ui, st, true);
        ui.label(format!(
            "Shields {} · Frame shift drive (FSD) {} · Fire group index {}",
            switches(st)[14].1,
            drive(st),
            st.fire_group.map_or_else(|| "unknown".into(), |i| i.to_string())
        ));
        if let Some(legal) = &st.legal_state {
            ui.label(format!("Legal state · {legal}"));
        }
        if let Some(reserve) = st.fuel.map(|f| f.reservoir).filter(|v| v.is_finite() && *v > 0.0) {
            ui.label(format!("Fuel reservoir · {reserve} t"));
        }
        distribution(ui, st);
        indicators(ui, st, true);
        meta(
            ui,
            "SYS, ENG and WEP are power allocations to systems, engines and weapons. They are not stored energy. No FSD flag does not prove readiness. Assist means flight assist. Cruise aid means supercruise assist.",
        );
    } else {
        ui.label("Shields, power and live switches unavailable. Check the main cockpit and wait for a newer Status snapshot.");
    }
    meta(
        ui,
        "Shields show activation only. Hull is recorded at loadout. Fuel and cargo depend on the latest ship readings. Snapshot time is local.",
    );
    if let Some(s) = gs.fleet.current() {
        if let Some(place) = s.location.system.as_deref() {
            ui.label(format!("Last recorded ship location · {place}"));
        }
        if !s.loadout_ts.is_zero() {
            caption(
                ui,
                format!("Loadout · {}", s.loadout_ts.to_local_string("%d %b %Y %H:%M:%S")),
            );
        }
    }
    ship(ui, gs, media, measured);
}

pub(super) fn summary(ui: &mut Ui, gs: &GameState, source: &Source, media: &Catalogue) {
    let Some(s) = gs.fleet.current() else {
        ui.strong("Ship details unavailable");
        meta(
            ui,
            "Board your ship to record its loadout. Open Fleet to review known ships.",
        );
        return;
    };
    let snapshot = state(gs, source, Timestamp::now());
    if let State::Observed(st) = snapshot {
        signal(ui, st, false);
    }
    if ui.available_height() < 139.0 {
        if ui.available_height() >= 78.0 {
            let name = if s.name.trim().is_empty() {
                &s.type_name
            } else {
                &s.name
            };
            line(ui, name, 14.0, pal::text());
        }
    } else {
        let tall = ui.available_height() >= 235.0;
        let height = if tall { 69.0 } else { 44.0 };
        let r = ui.allocate_space(Vec2::new(ui.available_width(), height)).1;
        let mut info = r;
        if let Some(texture) = media.image(Subject::Ship, &s.ship_type) {
            let mut photo = r;
            photo.min.x = r.right() - if tall { 120.0 } else { 77.0 };
            info.max.x = photo.left() - 6.0;
            ui.put(
                photo,
                egui::Image::new((texture.id(), texture.size_vec2()))
                    .max_size(photo.size())
                    .alt_text(&s.type_name)
                    .corner_radius(7.0),
            )
            .on_hover_text(crate::game_media::ATTRIBUTION);
        }
        let mut identity = child(ui, info);
        let name = if s.name.trim().is_empty() {
            &s.type_name
        } else {
            &s.name
        };
        line(
            &mut identity,
            name,
            if tall && info.width() >= 225.0 { 20.0 } else { 15.0 },
            pal::text(),
        );
        let jump = if s.max_jump_range > 0.0 {
            format!("{:.1} ly max", s.max_jump_range)
        } else {
            "Range unknown".into()
        };
        if name == &s.type_name {
            caption(&mut identity, jump);
        } else {
            caption(&mut identity, format!("{} · {jump}", s.type_name));
        }
        if tall {
            caption(&mut identity, &s.ident);
        }
        if media.image(Subject::Ship, &s.ship_type).is_some() {
            caption(ui, crate::game_media::ATTRIBUTION);
        }
    }
    let observed = if let State::Observed(st) = snapshot {
        Some(st)
    } else {
        None
    };
    if ui.available_height() >= 68.0 {
        line(ui, snapshot_label(&snapshot), 12.0, pal::dim());
    }
    let (measured, free) = condition(gs, &snapshot);
    let meters = ui.available_height() > 128.0;
    ui.columns(3, |cols| {
        for (col, (label, (text, meter))) in cols.iter_mut().zip(measured) {
            let text = text.strip_prefix("Last known ").unwrap_or(&text);
            caption(col, label);
            line(
                col,
                text,
                if col.available_width() > 140.0 { 15.0 } else { 12.0 },
                pal::text(),
            );
            if meters && let Some((fraction, color)) = meter {
                bar(col, fraction, color, 5.0, None);
            }
        }
    });
    let shield = observed.map_or("unknown", |st| switches(st)[14].1);
    let fsd = observed.map(|st| format!(" · FSD {}", drive(st))).unwrap_or_default();
    let space = if free.is_empty() {
        String::new()
    } else {
        format!(" · Cargo {free}")
    };
    if ui.available_height() >= 16.0 {
        line(ui, format!("Shields {shield}{fsd}{space}"), 13.0, pal::text());
    }
    if let Some(st) = observed {
        if ui.available_height() >= 22.0 {
            distribution(ui, st);
        }
        indicators(ui, st, false);
        if ui.available_height() >= 20.0
            && let Some(index) = st.fire_group
        {
            caption(
                ui,
                format!("Fire group index {index} · SYS / ENG / WEP show allocation"),
            );
        }
    } else if ui.available_height() >= 48.0 {
        wrapped(
            ui,
            "Power and switches require a recent Status reading from your own cockpit.",
            13.0,
            2,
            pal::dim(),
        );
        if ui.available_height() >= 30.0 && !s.loadout_ts.is_zero() {
            caption(
                ui,
                format!("Loadout recorded · {}", s.loadout_ts.to_local_string("%d %b %Y %H:%M")),
            );
        }
    }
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

    fn visible(gs: &GameState) -> bool {
        matches!(
            state(gs, &Source::Current(Timestamp(70)), Timestamp(100)),
            State::Observed(_)
        )
    }

    #[test]
    fn fixed_dashboard_ownership() {
        let mut gs = sample();
        assert!(visible(&gs));
        for bit in [
            g::ON_FOOT,
            g::IN_TAXI,
            g::IN_MULTICREW,
            g::TELEPRESENCE_MULTICREW,
            g::PHYSICAL_MULTICREW,
            g::ON_FOOT_IN_STATION,
        ] {
            Arc::make_mut(gs.status.as_mut().unwrap()).flags2 = bit;
            assert!(!visible(&gs));
        }
        for flag in [0, f::IN_MAIN_SHIP | f::IN_SRV, f::IN_MAIN_SHIP | f::IN_FIGHTER] {
            let mut other = sample();
            Arc::make_mut(other.status.as_mut().unwrap()).flags = flag;
            assert!(!visible(&other));
        }
        let cases: &[fn(&mut GameState)] = &[
            |g| Arc::make_mut(g.status.as_mut().unwrap()).flags2_reported = false,
            |g| g.status = None,
            |g| g.cmdr.fid.clear(),
            |g| g.journal_login_in_session = false,
            |g| g.game_closed = true,
            |g| g.at_main_menu = true,
            |g| g.location.in_srv = true,
            |g| g.location.in_fighter = true,
            |g| g.location.on_foot = true,
            |g| g.location.in_taxi = true,
            |g| g.location.multicrew = true,
            |g| g.fleet.left_at = Some(Default::default()),
            |g| g.fleet.current_ship_id = None,
            |g| g.fleet.measurements.since = Timestamp(100),
            |g| g.last_event = Timestamp(100),
            |g| g.last_event = Timestamp(101),
        ];
        for change in cases {
            let mut other = sample();
            change(&mut other);
            assert!(!visible(&other));
        }
    }

    #[test]
    fn fixed_dashboard_snapshot_age() {
        let gs = sample();
        for source in [
            Source::Offline,
            Source::Unavailable,
            Source::Current(Timestamp(100)),
            Source::Current(Timestamp(101)),
        ] {
            assert!(matches!(state(&gs, &source, Timestamp(110)), State::Unknown(_)));
        }
        let source = Source::Current(Timestamp(70));
        assert!(matches!(state(&gs, &source, Timestamp(99)), State::Unknown(_)));
        assert!(matches!(state(&gs, &source, Timestamp(130)), State::Observed(_)));
        assert!(matches!(state(&gs, &source, Timestamp(131)), State::Recorded(_)));
    }

    #[test]
    fn fixed_dashboard_status_file() {
        let parse = |text| {
            let Companion::Status(s) = Companion::parse(CompanionKind::Status, text).unwrap() else {
                panic!()
            };
            s
        };
        let raw = parse(r#"{"Flags":16777224,"Flags2":0,"Pips":[5,4,3],"FireGroup":0}"#);
        assert!(raw.flags2_reported && raw.has(f::IN_MAIN_SHIP) && raw.has(f::SHIELDS_UP));
        assert_eq!(raw.fire_group, Some(0));
        assert_eq!(pips(&raw).unwrap().map(|v| f32::from(v) / 2.0), [2.5, 2., 1.5]);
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
    fn fixed_dashboard_partial_readings() {
        let mut gs = sample();
        gs.fleet.measurements.fuel_capacity = Some(32.);
        gs.fleet.measurements.cargo_capacity = Some(64);
        let mut st = Status {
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
        assert_eq!((values[0].1).0, "0.0 / 32 t");
        assert_eq!(
            condition(&gs, &State::Recorded(Timestamp(1))).0[2].0,
            "Cargo · recorded"
        );
        gs.fleet.measurements.fuel_capacity = None;
        assert_eq!((condition(&gs, &State::Observed(&st)).0[0].1).0, "0.0 t");
    }

    #[test]
    fn fixed_dashboard_conditions() {
        let mut st = Status::default();
        assert_eq!(flight(&st), "Normal space");
        for (bit, expected) in [
            (0, "No flag"),
            (1 << 16, "Mass lock"),
            (1 << 17, "Charging"),
            (1 << 18, "Cooldown"),
            (1 << 30, "Jumping"),
        ] {
            st.flags = bit;
            assert_eq!(drive(&st), expected);
        }
        for (bit, expected) in [(1, "Docked"), (2, "Landed"), (16, "Supercruise"), (1 << 30, "Jumping")] {
            st.flags = bit;
            assert_eq!(flight(&st), expected);
        }
        st.flags = (1 << 19) | (1 << 20) | (1 << 22) | (1 << 23);
        st.flags2 = (1 << 12) | (1 << 19);
        assert_eq!(warnings(&st), ["Overheating", "Low fuel", "Interdiction", "Danger"]);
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
                "Down", "On", "On", "Off", "Open", "Out", "Analysis", "On", "Active", "On", "On", "On", "Yes",
                "Active", "Up"
            ]
        );
        assert!(warnings(&st).is_empty());
        st.flags |= f::SUPERCRUISE;
        assert_eq!(switches(&st)[5].1, "N/A");
    }
}
