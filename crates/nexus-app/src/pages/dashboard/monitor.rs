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
        ("Ship lights", on(st.has(f::LIGHTS_ON))),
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

fn distribution(ui: &mut Ui, st: &Status) {
    let Some(power) = pips(st) else {
        caption(ui, "Power allocation unavailable");
        return;
    };
    ui.columns(3, |cols| {
        for ((col, label), count) in cols.iter_mut().zip(["SYS", "ENG", "WEP"]).zip(power) {
            let (r, resp) = col.allocate_exact_size(Vec2::new(col.available_width(), 20.0), egui::Sense::hover());
            resp.on_hover_text(
                "Power allocated to systems, engines and weapons. Each block represents one pip. Capacitor charge is unavailable.",
            );
            let val = format!("{label} {:.1}", f32::from(count) / 2.0);
            col.painter().text(
                r.left_center(),
                egui::Align2::LEFT_CENTER,
                val,
                display(12.0),
                pal::text(),
            );
            if r.width() < 77. { continue; }
            let pitch = ((r.width() - 56.0) / 4.0).clamp(5.0, 27.0);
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

fn indicators(ui: &mut Ui, st: &Status, detail: bool) {
    let group = selected_group(st);
    let items = switches(st);
    let icons = [
        icon::ARROW_FAT_DOWN,
        icon::LIGHTBULB,
        icon::MOON,
        icon::COMPASS,
        icon::CUBE,
        icon::CROSSHAIR,
        icon::SQUARES_FOUR,
        icon::SPEAKER_SLASH,
        icon::GAS_PUMP,
        icon::MAGNET,
        icon::LIGHTNING,
        icon::ROCKET_LAUNCH,
        icon::USERS_THREE,
        icon::USER,
    ];
    let readings = [
        (icon::GAUGE, "Frame shift drive", drive(st)),
        (icon::TARGET, "Fire group", group.as_str()),
    ];
    let cells = readings.into_iter().chain(
        icons
            .into_iter()
            .zip(items)
            .map(|(glyph, (name, val))| (glyph, name, val)),
    );
    let width = ui.available_width();
    let size = if width >= 510. { 12.0 } else { 11.5 };
    let cols = if width >= 502. {
        4
    } else if width >= 348. {
        3
    } else {
        2
    };
    let cell_width = width / cols as f32;
    let cap = 16_usize.div_ceil(cols);
    let rows = if detail {
        cap
    } else {
        ((ui.available_height() / 33.).floor() as usize).min(cap)
    };
    if rows == 0 {
        return;
    }
    let pitch = if detail {
        46.
    } else {
        (ui.available_height() / rows as f32).min(54.)
    };
    let r = ui.allocate_space(Vec2::new(width, pitch * rows as f32)).1;
    let paint = ui.painter();
    paint.rect_filled(r, 8, pal::field());
    for index in 1..cols {
        let x = r.left() + index as f32 * cell_width;
        paint.vline(x, r.y_range().shrink(5.), Stroke::new(1., pal::separator()));
    }
    for index in 1..rows {
        let y = r.top() + index as f32 * pitch;
        paint.hline(r.x_range().shrink(6.), y, Stroke::new(1., pal::separator()));
    }
    for (i, (glyph, full, value)) in cells.take(rows * cols).enumerate() {
        let cell = egui::Rect::from_min_size(
            r.min + Vec2::new((i % cols) as f32 * cell_width, (i / cols) as f32 * pitch),
            Vec2::new(cell_width, pitch),
        );
        let label = match full {
            "Frame shift drive" if cell_width < 140. => "FSD",
            "Supercruise overcharge" if cell_width < 170. => "SC overcharge",
            "Supercruise assist" if cell_width < 148. => "SC assist",
            _ => full,
        };
        let val = match value {
            "No activity reported" if cell_width < 155. => "None reported",
            "Hyperspace charging" if cell_width < 163. => "Hyperdrive charge",
            _ => value,
        };
        let max_width = widgets::line_width(ui, label, display(size)).max(widgets::line_width(
            ui,
            val,
            display(13.0),
        ));
        let inset = if max_width + 34.0 <= cell_width {
            27.0
        } else {
            7.0
        };
        if inset > 10.0 {
            paint.text(
                egui::pos2(cell.left() + 14., cell.center().y),
                egui::Align2::CENTER_CENTER,
                glyph,
                display(16.),
                pal::dim(),
            );
        }
        let left = cell.left() + inset;
        let center = cell.center().y;
        let clip = paint.with_clip_rect(cell.intersect(ui.clip_rect()));
        for (text, y, sz, ink) in [
            (label, center - 8., size, pal::dim()),
            (val, center + 7.5, 13., pal::text()),
        ] {
            let font = display(sz);
            let galley = clip.layout(text.to_string(), font, ink, f32::INFINITY);
            let fit = if galley.size().x > cell_width - inset - 3. {
                clip.layout(text.to_string(), display(11.), ink, f32::INFINITY)
            } else {
                galley
            };
            clip.galley(egui::pos2(left, y - fit.size().y * 0.5), fit, ink);
        }
        ui.interact(cell, ui.id().with(("reading", i)), egui::Sense::hover())
            .on_hover_text(format!("{full} · {value}"));
    }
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
            Self::Observed(st) | Self::Recorded(st, _) => Some(st),
            Self::Unknown(_) => None,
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
        if let Some(main) = status_main(st) {
            values[0] = (
                "Fuel · Status",
                match ev.fuel_capacity.filter(|cap| *cap > 0.) {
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
        (Some(cap), Some(load)) if cap > 0 && load <= f64::from(cap) => {
            format!("{} t free", f64::from(cap) - load)
        }
        _ => String::new(),
    };
    (values, free)
}

fn vehicle(gs: &GameState) -> &'static str {
    let location = &gs.location;
    if location.on_foot { "On foot · ship readings separate from suit" }
    else if location.in_srv { "In SRV · ship readings separate from rover" }
    else if location.docked { "Docked · departure readiness unverified" }
    else if location.landed { "Landed · surface conditions separate" }
    else { "Ship · journal context" }
}

pub(super) fn inspect(ui: &mut Ui, gs: &GameState, source: &Source, media: &Catalogue, tab: usize) {
    let snapshot = state(source);
    let (measured, free) = condition(gs, &snapshot);
    #[cfg(debug_assertions)]
    if matches!(source, Source::Fixture(_)) {
        ui.strong("Simulated cockpit · isolated replay");
    }
    ui.strong(snapshot_label(&snapshot));
    ui.label(format!("{} · journal {}", vehicle(gs), facts::stamp(gs.last_event)));
    signals(ui, &snapshot);
    ui.separator();
    if tab == 0 {
        ship(ui, gs, media, measured);
        if !free.is_empty() { ui.label(format!("Cargo space · {free}")); }
        let st = snapshot.instruments();
        ui.label(format!("Shield activation · {} · strength unknown", st.map_or("unknown", shield)));
        ui.label(match st {
            Some(st) if st.has(f::OVER_HEATING) => "Heat · overheating reported",
            Some(_) => "Heat · no overheat flag · percentage unavailable",
            None => "Heat · unknown",
        });
        if let Some(st) = st { distribution(ui, st); }
        return;
    }
    if tab == 2 {
        let Some(s) = gs.fleet.current() else {
            ui.label("No ship loadout recorded. Review known ships in Fleet.");
            return;
        };
        ui.strong(format!("{} · {}", s.type_name, s.ident));
        ui.label(format!("Loadout · {} · {} fitted · {} engineered", facts::stamp(s.loadout_ts),
            s.modules.len(), s.engineered_modules()));
        ui.label("Check module integrity and departure requirements in the game.");
        for module in &s.modules {
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                ui.strong(&module.slot);
                ui.label(&module.item);
                ui.label(if module.on { "Enabled at loadout" } else { "Disabled at loadout" });
            });
        }
        return;
    }
    if tab == 3 {
        ui.strong("Observation register");
        for (label, (value, _)) in &measured {
            ui.label(format!("{label} · {value}"));
        }
        ui.label(format!("Journal fuel observation · {}", facts::stamp(gs.fleet.measurements.fuel_observed_at)));
    }
    if let Source::Reading {
        received, process, ..
    } = source
    {
        let seen = match process {
            Some(true) => "running",
            Some(false) => "not detected",
            None => "unknown",
        };
        meta(
            ui,
            format!(
                "First received locally {} · Game process {seen}",
                received.to_local_string("%d %b %Y %H:%M:%S")
            ),
        );
    }
    if let Some(st) = snapshot.instruments() {
        if matches!(snapshot, State::Recorded(..)) {
            ui.label("Historical cockpit readings. Check the game for current conditions.");
            let history = warnings(st);
            if !history.is_empty() {
                meta(ui, format!("Earlier warnings · {}", history.join(" · ")));
            }
        }
        ui.label(format!(
            "{} · Shields {} · Frame shift drive (FSD) {} · Selected fire group {}",
            flight(st),
            shield(st),
            drive(st),
            selected_group(st)
        ));
        if let Some(legal) = st.legal_state.as_ref().filter(|l| !l.is_empty()) {
            ui.label(format!("Legal state · {legal}"));
        }
        if let Some(reserve) = reserve(st) {
            ui.label(format!("Fuel reservoir · {reserve} t"));
        }
        distribution(ui, st);
        indicators(ui, st, true);
        meta(
            ui,
            "SYS, ENG and WEP allocate power to systems, engines and weapons. The blocks show allocation only. SC means supercruise. A quiet FSD reading does not establish drive readiness. Fire groups A–K correspond to reported indices 0–10.",
        );
    } else {
        ui.label(
            "Power, shields and switches require a verified observation from your own cockpit.",
        );
    }
    if !free.is_empty() {
        ui.label(format!("Cargo space · {free}"));
    }
    meta(
        ui,
        "Shields show activation only. Hull follows recorded ship events. Fuel and cargo use separately labeled readings. Times are local.",
    );
    if let Some(s) = gs.fleet.current() {
        if let Some(place) = s.location.system.as_deref() {
            ui.label(format!("Last recorded ship location · {place}"));
        }
        if !s.loadout_ts.is_zero() {
            caption(
                ui,
                format!(
                    "Loadout · {}",
                    s.loadout_ts.to_local_string("%d %b %Y %H:%M:%S")
                ),
            );
        }
    }
}

fn reserve(st: &Status) -> Option<f64> {
    st.fuel
        .map(|f| f.reservoir)
        .filter(|v| v.is_finite() && *v > 0.)
}

fn identity(
    ui: &mut Ui,
    s: &nexus_model::fleet::Ship,
    media: &Catalogue,
    snapshot: &State<'_>,
    height: f32,
) {
    let name = if s.name.trim().is_empty() {
        &s.type_name
    } else {
        &s.name
    };
    let r = ui.allocate_space(Vec2::new(ui.available_width(), height)).1;
    let mut info = r;
    let st = snapshot.instruments();
    let wide = r.width() >= 415.;
    if height >= 41.
        && (wide || height >= 59.)
        && let Some(tex) = media.image(Subject::Ship, &s.ship_type)
    {
        let mut photo = r;
        photo.max.x = r.left() + (height * 1.65).min(if wide { 127. } else { 85. });
        info.min.x = photo.right() + 10.;
        ui.put(
            photo,
            egui::Image::new((tex.id(), tex.size_vec2()))
                .max_size(photo.size())
                .alt_text(&s.type_name)
                .corner_radius(7.),
        )
        .on_hover_text(crate::game_media::ATTRIBUTION);
    }
    if wide && height >= 43. {
        let mut right = r;
        right.min.x = right.right() - if height >= 58. { 162. } else { 142. };
        info.max.x = right.left() - 5.;
        let mut context = child(ui, right);
        let (glyph, label) = match st {
            Some(st) => (
                if st.has(f::SHIELDS_UP) {
                    icon::SHIELD_CHECK
                } else {
                    icon::SHIELD_SLASH
                },
                shield(st),
            ),
            None => (icon::SHIELD, "unknown"),
        };
        line(
            &mut context,
            format!("{glyph}  Shields {label}"),
            if st.is_none() { 13. } else { 15. },
            pal::text(),
        );
        if let Some(st) = st {
            line(&mut context, flight(st), 14., pal::text());
        } else {
            caption(&mut context, "No cockpit reading");
        }
        if height >= 59.
            && let Some(legal) = st
                .and_then(|st| st.legal_state.as_deref())
                .filter(|v| !v.is_empty())
        {
            caption(&mut context, format!("Legal · {legal}"));
        }
    }
    let mut info_ui = child(ui, info);
    let big = height >= 58. && info.width() >= 192.;
    let font = if big && widgets::line_width(&info_ui, name, display(19.)) <= info.width() {
        19.
    } else {
        14.
    };
    let long = height >= 59. && widgets::line_width(&info_ui, name, display(font)) > info.width();
    if long {
        wrapped(&mut info_ui, name, 13., 2, pal::text());
    } else {
        line(&mut info_ui, name, font, pal::text());
    }
    if height >= 39. {
        let range = if s.max_jump_range > 0. {
            format!("{:.1} ly max", s.max_jump_range)
        } else {
            "Range unknown".into()
        };
        let model = if name == &s.type_name {
            range
        } else {
            format!("{} · {range}", s.type_name)
        };
        caption(&mut info_ui, model);
        if !long && height >= 59. && !s.ident.is_empty() {
            caption(&mut info_ui, &s.ident);
        }
    }
}

fn meters(ui: &mut Ui, gs: &GameState, snapshot: &State<'_>, large: bool) -> String {
    let (measured, free) = condition(gs, snapshot);
    let gauges = ui.available_height() >= 77.;
    ui.columns(3, |cols| {
        for (col, (label, (text, meter))) in cols.iter_mut().zip(measured) {
            let text = text.strip_prefix("Last known ").unwrap_or(&text);
            let size = if large && col.available_width() > 138. {
                17.
            } else if col.available_width() > 122. {
                15.
            } else {
                12.
            };
            let compact = widgets::line_width(col, label, display(12.)) > col.available_width() - 2.;
            let short = label.split_once(" · ").map_or(label, |(name, _)| name);
            caption(col, if compact { short } else { label });
            line(col, text, size, pal::text());
            if gauges && let Some((fraction, color)) = meter {
                bar(col, fraction, color, if large { 7. } else { 5. }, None);
            }
        }
    });
    free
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
    let snapshot = state(source);
    if let Source::Reading {
        data,
        retained: None,
        ..
    } = source
    {
        let age = Timestamp::now().0.saturating_sub(data.timestamp.0);
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_secs(
                (31 - age).clamp(1, 31) as u64
            ));
    }
    // The persistent Watch owns current warnings. Inspection keeps their evidence.
    let st = snapshot.instruments();
    let wide = ui.available_width() >= 415.;
    let tall = ui.available_height() >= 230.;
    let recorded = matches!(snapshot, State::Recorded(..));
    let status = snapshot_label(&snapshot);
    #[cfg(debug_assertions)]
    let status = if matches!(source, Source::Fixture(_)) {
        format!("Simulated · {status}")
    } else {
        status
    };
    let available = ui.available_height();

    let height = if st.is_none() && tall {
        82.
    } else if tall {
        62.
    } else if available >= 163. {
        43.
    } else if available >= 110. {
        20.
    } else {
        0.
    };
    if height > 0. {
        identity(ui, s, media, &snapshot, height);
    }
    let side = wide && height >= 43.;
    if ui.available_height() >= 73. || recorded {
        let text = if height == 0. && !s.name.trim().is_empty() {
            format!("{status} · {}", s.name)
        } else if !side && ui.available_width() > 325. && let Some(st) = st {
            format!("{status} · {}", flight(st))
        } else {
            status
        };
        line(
            ui,
            text,
            12.,
            if recorded { pal::text() } else { pal::dim() },
        );
    }
    if tall {
        caption(ui, vehicle(gs));
        ui.add_space(3.);
    }
    if ui.available_width() < 320. && ui.available_height() >= 68. {
        caption(ui, if matches!(snapshot, State::Observed(_)) { "Status · recorded hull" } else { "Recorded ship readings" });
    }
    let free = meters(ui, gs, &snapshot, tall);
    let mut facts = Vec::new();
    if !side {
        facts.push(format!("{} {}", if recorded { "Shields last" } else { "Shields" }, st.map_or("unknown", shield)));
    }
    if !free.is_empty() {
        facts.push(format!("Cargo {free}"));
    }
    if let Some(reserve) = st.and_then(reserve) {
        facts.push(format!("Reserve {reserve} t"));
    }
    if let Some(st) = st
        && ui.available_height() < 76.
        && drive(st) != "No activity reported"
    {
        facts.insert(usize::from(!side), format!("FSD {}", drive(st)));
    }
    if !facts.is_empty() && ui.available_height() >= 15. {
        let size = if tall { 13. } else { 12. };
        let mut text = facts.join(" · ");
        while facts.len() > 1
            && widgets::line_width(ui, &text, display(size)) > ui.available_width() - 3.
        {
            facts.pop();
            text = facts.join(" · ");
        }
        line(ui, text, size, pal::text());
    }
    if let Some(st) = st {
        if ui.available_height() >= 85. {
            let heat = if st.has(f::OVER_HEATING) { "overheating reported" } else { "no overheat flag" };
            caption(ui, format!("{} · {heat}", if recorded { "Last heat flag" } else { "Heat" }));
        }
        if ui.available_height() >= 112. {
            line(ui, "Shield activation · strength unknown", 12., pal::dim());
            ui.separator();
            caption(ui, if recorded { "LAST POWER ALLOCATION" } else { "POWER ALLOCATION" });
        }
        if ui.available_height() >= 21. {
            distribution(ui, st);
        }
        if ui.available_height() >= 115. {
            caption(ui, if gs.location.docked { "DEPARTURE CONFIGURATION" } else { "FLIGHT SYSTEMS" });
        }
        indicators(ui, st, false);
    } else if ui.available_height() >= 44. {
        ui.add_space(if tall { 10. } else { 4. });
        ui.separator();
        if ui.available_height() >= 59. && !s.loadout_ts.is_zero() {
            line(
                ui,
                format!(
                    "Loadout · {}",
                    s.loadout_ts.to_local_string("%d %b %Y %H:%M")
                ),
                14.,
                pal::text(),
            );
        }
        if ui.available_height() >= 63. && s.rebuy > 0 {
            line(
                ui,
                format!("Rebuy cost · {}", credits(s.rebuy)),
                14.,
                pal::text(),
            );
        }
        wrapped(
            ui,
            "Power and switches appear when your own ship reports cockpit data.",
            13.,
            2,
            pal::dim(),
        );
        if ui.available_height() > 116. {
            caption(ui, "Heat · unknown    Power allocation · unknown");
            caption(ui, "Flight systems · no verified cockpit report");
        }
        if ui.available_height() > 91. && !s.loadout_ts.is_zero() {
            ui.separator();
            caption(ui, "RECORDED LOADOUT");
            if let Some(place) = s.location.system.as_deref() {
                line(ui, format!("Ship location · {place}"), 13., pal::text());
            }
            if s.max_jump_range > 0. { line(ui,format!("Maximum jump  {:.1} ly",s.max_jump_range),14.,pal::text()); }
            if ui.available_height() > 24. && !s.modules.is_empty() { line(ui,format!("{} fitted modules",s.modules.len()),14.,pal::text()); }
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
        assert_eq!(warnings(last.instruments().unwrap()).len(), 4);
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

fn status_main(st: &Status) -> Option<f64> {
    st.fuel.and_then(|tank| tank.main).filter(|v| v.is_finite() && *v >= 0.)
}

pub(super) fn tank(gs: &GameState, source: &Source, current: bool) -> Tank {
    let ev = &gs.fleet.measurements;
    let capacity = ev.fuel_capacity.filter(|v| v.is_finite() && *v > 0.);
    if let State::Observed(st) = state(source)
        && gs.in_own_main_ship()
        && let Some(main) = status_main(st)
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

pub(super) fn compact(ui: &mut Ui, gs: &GameState, source: &Source) {
    let snapshot = state(source);
    let (values, _) = condition(gs, &snapshot);
    if ui.available_height() < 80. {
        let (name, (text, _)) = &values[1];
        line(ui, format!("{name} · {text}"), 12., pal::text());
        if ui.available_height() >= 18. { caption(ui, snapshot_label(&snapshot)); }
        if ui.available_height() >= 18. { caption(ui, format!("Fuel · {}", values[0].1.0)); }
        return;
    }
    caption(ui, snapshot_label(&snapshot));
    for (name, (value, _)) in values {
        if ui.available_height() < 18. { break; }
        let key = name.split_once(" · ").map_or(name, |(short, _)| short);
        line(ui, format!("{key}   {value}"), 13., pal::text());
    }
    if ui.available_height() >= 18. {
        caption(ui,format!("Shields · {}",snapshot.instruments().map_or("unknown",shield)));
    }
}
