//! Read-only R12 ship instrument. Keep journal evidence separate from Status.
use super::*;
use crate::pages::Page;
use egui::{Rect, pos2, vec2};
use facts::stamp;

fn scope(gs: &GameState, st: Option<&Status>) -> &'static str {
    if gs.location.on_foot {
        "Commander on foot"
    } else if gs.location.in_srv {
        "Commander in SRV"
    } else {
        st.map_or("Telemetry unverified", flight)
    }
}

fn sample<'a>(gs: &GameState, source: &'a Source) -> State<'a> {
    let snapshot = state(source);
    match snapshot {
        State::Observed(st) if !gs.in_own_main_ship() => {
            State::Recorded(st, "Outside ship")
        }
        _ => snapshot,
    }
}

fn range(s: &nexus_model::fleet::Ship) -> String {
    if s.max_jump_range > 0. {
        format!("{:.1} ly", s.max_jump_range)
    } else {
        "Unknown".into()
    }
}
fn module_condition(ship: &nexus_model::fleet::Ship) -> String {
    let mut readings = ship.modules.iter().filter_map(|m| m.recorded_health);
    let Some(first) = readings.next() else { return "Unknown".into() };
    let (count, lowest) = readings.fold((1, first), |(n, low), h| (n + 1, low.min(h)));
    format!("{count}/{} measured · lowest {:.1}%", ship.modules.len(), lowest * 100.)
}

#[test]
fn module_readings_distinguish_missing_fields_and_explicit_damage() {
    let mut gs = GameState::default();
    let raw = r#"{"Ship":"krait_light","ShipID":7,"Modules":[
        {"Slot":"MainEngines","Item":"engine","Health":0.85,"On":true},
        {"Slot":"ShieldGenerator","Item":"shield"}]}"#;
    for (data, expected) in [
        (raw.to_string(), "1/2 measured · lowest 85.0%"),
        (raw.replace("0.85", "0"), "1/2 measured · lowest 0.0%"),
        (raw.replace("0.85", "-1"), "Unknown"),
    ] {
        gs.fleet.on_loadout(&serde_json::from_str(&data).unwrap(), &data, Timestamp(10));
        let ship = gs.fleet.current().unwrap();
        assert_eq!(module_condition(ship), expected);
        assert_eq!(ship.modules[1].recorded_on, None);
    }
}

fn power(ui: &mut Ui, st: Option<&Status>) {
    let Some(p) = st.and_then(pips) else {
        caption(ui, "Unavailable");
        return;
    };
    ui.spacing_mut().item_spacing.x = 5.;
    ui.columns(3, |cols| {
        for ((col, label), count) in cols.iter_mut().zip(["SYS", "ENG", "WEP"]).zip(p) {
            let r = col.allocate_space(vec2(col.available_width(), 28.)).1;
            let reading = format!("{:.1}", count as f32 / 2.);
            let response = col.interact(r, col.id().with(("power", label)), egui::Sense::hover());
            response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, format!("{label} {reading} pips")));
            let painter = col.painter();
            let size = if r.width() < 48. { 10. } else { 11. };
            let compact = widgets::line_width(col, label, display(size))
                + widgets::line_width(col, &reading, display(size)) + 4. > r.width();
            if compact {
                response.on_hover_text(format!("{label} {reading} pips"));
            } else {
                painter.text(
                    r.left_top(),
                    egui::Align2::LEFT_TOP,
                    label,
                    display(size),
                    pal::dim(),
                );
            }
            painter.text(
                r.right_top(),
                egui::Align2::RIGHT_TOP,
                if compact { format!("{} {reading}", &label[..1]) } else { reading },
                display(size),
                pal::text(),
            );
            let pitch = (r.width() + 2.) / 4.;
            for i in 0..4 {
                let mut block = Rect::from_min_size(
                    pos2(r.left() + pitch * i as f32, r.bottom() - 10.),
                    vec2(pitch - 2., 10.),
                );
                painter.rect_filled(block, 1, pal::separator());
                block.set_width(block.width() * count.saturating_sub(2 * i).min(2) as f32 / 2.);
                if block.width() > 0. {
                    painter.rect_filled(block, 1, pal::blue());
                }
            }
        }
    });
}
#[test]
fn retained_status_cannot_drive_departure_indicators() {
    use crate::interaction::Screen;
    let mut gs = GameState::default();
    gs.fleet.current_ship_id = Some(7);
    gs.fleet.ships.insert(7, nexus_model::fleet::Ship::new(7, "krait_light"));
    let mut screen = Screen::new(340., 472.);
    let media = Catalogue::load(&screen.ctx);
    let data = std::sync::Arc::new(Status {
        timestamp: Timestamp::now(), flags: f::DOCKED | f::OVER_HEATING,
        pips: Some([5, 4, 3]), ..Default::default()
    });
    for retained in [None, Some("No recent update")] {
        let source = Source::Reading { data: data.clone(), received: data.timestamp, process: Some(true), retained };
        screen.settle(|ui| { summary(ui, &gs, &source, &media); });
        if retained.is_some() {
            screen.rect("Current shield, pips and flags unverified");
            assert!(screen.find("2.5").is_none() && screen.find("Overheat").is_none());
        } else {
            for reading in ["2.5", "2.0", "1.5", "Overheat"] { screen.whole(reading); }
        }
    }
}

#[test]
fn half_pip_readings_fit_compact_columns() {
    use crate::interaction::Screen;
    let status = Status { pips: Some([5, 4, 3]), ..Default::default() };
    for width in [130., 160., 280.] {
        let mut screen = Screen::new(width, 70.);
        screen.settle(|ui| power(ui, Some(&status)));
        for (label, reading) in [("SYS", "2.5"), ("ENG", "2.0"), ("WEP", "1.5")] {
            screen.whole(reading);
            if let Some(name) = screen.find(label) {
                assert!(name.right() < screen.rect(reading).left());
            } else {
                screen.whole(&format!("{} {reading}", &label[..1]));
            }
        }
    }
}

fn gauge(ui: &mut Ui, key: &str, value: &str, ratio: Option<f32>, tone: Color32) {
    let r = ui.allocate_space(vec2(ui.available_width(), 26.)).1;
    // Standard horizontal rows can be taller than the instrument. Draw both
    // readings inside the label band and reserve the track below it.
    let at = r.left_top() + vec2(0., 9.);
    let key_width = widgets::line_width(ui, key, egui::FontId::proportional(11.));
    let available = (r.width() - key_width - 4.).max(1.);
    let size = [14., 13., 12., 11., 10.].into_iter()
        .find(|&s| widgets::line_width(ui, value, egui::FontId::monospace(s)) <= available)
        .unwrap_or(10.);
    let font = egui::FontId::monospace(size);
    let width = (widgets::line_width(ui, value, font.clone()) + 1.).min(available);
    super::super::records::system::line_at(ui, at, key_width + 2., key, egui::FontId::proportional(11.), pal::dim());
    super::super::records::system::line_at(ui, pos2(r.right() - width, at.y), width, value, font, tone);
    let response = ui.interact(r, ui.id().with(("ship-gauge", key)), egui::Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, format!("{key} {value}")));
    let mut track = Rect::from_min_size(pos2(r.left(), r.bottom() - 5.), vec2(r.width(), 5.));
    ui.painter().rect_filled(track, 2, pal::separator());
    if let Some(v) = ratio {
        track.set_width(track.width() * v.clamp(0., 1.));
        if track.width() > 0. {
            ui.painter().rect_filled(track, 2, tone);
        }
    } else {
        let p = ui.painter().with_clip_rect(track);
        for x in (0..track.width() as i32).step_by(8) {
            let a = track.left_bottom() + vec2(x as f32, 0.);
            p.line_segment(
                [a, a + vec2(5., -5.)],
                Stroke::new(3., pal::dim().gamma_multiply(0.28)),
            );
        }
    }
}
fn system_pair<'a>(ui: &Ui, key: &'a str, value: &'a str, width: f32, font: egui::FontId) -> (&'a str, &'a str) {
    let fits = |a: &str, b: &str| widgets::line_width(ui, a, font.clone()) + 5.
        + widgets::line_width(ui, b, font.clone()) <= width;
    if fits(key, value) { return (key, value); }
    match (key, value) {
        ("FSD", "No activity reported") => ("FSD", "None reported"),
        ("Landing gear", _) => ("Gear", value),
        ("Flight assist", _) => ("Assist", value),
        ("Cargo scoop", _) => ("Scoop", value),
        ("Silent running", _) => ("Silent", value),
        _ => (key, value),
    }
}

#[test]
fn compact_departure_retains_drive_and_reading_together() {
    let mut screen = crate::interaction::Screen::new(255., 90.);
    screen.settle(|ui| {
        let font = egui::FontId::proportional(10.);
        let pair = system_pair(ui, "FSD", "No activity reported", 105., font.clone());
        assert_eq!(pair.0, "FSD");
        assert!(widgets::line_width(ui, pair.0, font.clone()) + 3. + widgets::line_width(ui, pair.1, font.clone()) <= 105.);
        assert_eq!(system_pair(ui, "FSD", "No activity reported", 220., font), ("FSD", "No activity reported"));
    });
}

fn systems(st: &Status) -> Vec<(&'static str, &'static str)> {
    let mut items = switches(st);
    if !st.flags2_reported {
        for i in [10, 11, 13] {
            items[i].1 = "Unknown";
        }
    }
    let mut rows = vec![
        items[0],
        items[2],
        items[1],
        items[3],
        items[4],
        items[5],
        items[6],
        items[7],
        ("FSD", drive(st)),
        items[9],
    ];
    rows.extend([items[8], items[10], items[11], items[12], items[13]]);
    rows
}
fn fact(ui: &mut Ui, key: &str, val: impl Into<String>) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(key).size(12.).color(pal::dim()));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            line(ui, val, 13., pal::text());
        });
    });
}
pub(in crate::pages::dashboard) fn summary(
    ui: &mut Ui,
    gs: &GameState,
    source: &Source,
    media: &Catalogue,
) -> bool {
    let snapshot = sample(gs, source);
    let st = snapshot.instruments();
    let retained = st.is_none();
    let (values, free) = condition(gs, &snapshot);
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
    let h = ui.available_height();
    let w = ui.available_width();
    let tall = h >= 410.;
    ui.spacing_mut().item_spacing = vec2(10., if tall { 6. } else { 3. });
    let context = if matches!(snapshot, State::Recorded(..)) && !gs.location.on_foot && !gs.location.in_srv {
        "Last known"
    } else {
        scope(gs, st)
    };
    let Some(s) = gs.fleet.current() else {
        line(ui, "Ship identity unavailable", 14., pal::text());
        caption(ui, context);
        caption(ui, snapshot_label(&snapshot));
        return false;
    };
    let title = if s.name.trim().is_empty() {
        &s.type_name
    } else {
        &s.name
    };
    // At minimum height a vertical list could fit only fuel. Use two rows
    // and keep the source on the identity line. The entire card opens details.
    if h < 116. && h >= 54. && w >= 226. {
        line(ui, format!("{} · {title}", snapshot_label(&snapshot)), 12.,
            if retained { pal::warn() } else { pal::text() });
        for (a, b) in [
            (format!("Hull {}", values[1].1.0), format!("Fuel {}", values[0].1.0)),
            (format!("Shields {}", st.map_or("Unknown", shield)), format!("Cargo {}", values[2].1.0)),
        ] {
            ui.columns(2, |cols| {
                line(&mut cols[0], a, 11., pal::text());
                line(&mut cols[1], b, 11., pal::text());
            });
        }
        return false;
    }
    let head = ui
        .allocate_space(vec2(w, if h >= 222. { 39. } else { 19. }))
        .1;
    let mut header = child(ui, head);
    let mut name = head;
    if h >= 222. && w >= 270. {
        let photo = Rect::from_min_size(head.right_top() - vec2(65., 0.), vec2(65., 38.));
        name.max.x = photo.left() - 4.;
        if let Some(tex) = media.image(Subject::Ship, &s.ship_type) {
            media_tile(&mut child(&mut header, photo), tex, 38., &s.type_name);
        } else {
            header.painter().text(
                photo.center(),
                egui::Align2::CENTER_CENTER,
                icon::ROCKET_LAUNCH,
                display(24.),
                pal::dim(),
            );
        }
    }
    let mut identity = child(&mut header, name);
    line(
        &mut identity,
        title,
        if h >= 222. { 17. } else { 14. },
        pal::text(),
    );
    if h >= 222. {
        caption(
            &mut identity,
            format!("{} · {} · {}", s.type_name, s.ident, range(s)),
        );
    }
    let label = if retained {
        format!("{context} · journal ship")
    } else {
        format!("{context} · {}", snapshot_label(&snapshot))
    };
    line(
        ui,
        label,
        12.,
        if retained { pal::warn() } else { pal::dim() },
    );
    if h < 116. || w < 235. {
        for (label, (value, _)) in values {
            if ui.available_height() >= 19. {
                fact(ui, label, value);
            }
        }
        return false;
    }
    if h >= 290. {
        caption(
            ui,
            if retained {
                snapshot_label(&snapshot)
            } else {
                "SHIP CONDITION · HULL RECORDED".into()
            },
        );
    }
    let blue = if retained { pal::dim() } else { pal::blue() };
    let hull = values[1].1.1.map(|m| m.0);
    let hot = st.is_some_and(|s| s.has(f::OVER_HEATING));
    for i in [1, 3] {
        ui.columns(2, |c| {
            if i == 1 {
                gauge(
                    &mut c[0],
                    "Hull",
                    &values[1].1.0,
                    hull,
                    if retained || hull.is_none() {
                        pal::dim()
                    } else if hull.is_some_and(|v| v < 0.85) {
                        pal::warn()
                    } else {
                        pal::good()
                    },
                );
            } else {
                gauge(
                    &mut c[0],
                    "Heat",
                    if hot { "Overheat" } else { "Unknown" },
                    None,
                    if hot { pal::bad() } else { pal::dim() },
                );
            }
            let (key, (v, m)) = &values[i - 1];
            let label = if i == 1 { "Fuel" } else { "Cargo" };
            let conflict = v.contains("verify capacity");
            let label = if conflict {
                format!("{label} !")
            } else if !retained && key.ends_with("recorded") {
                format!("{label}¹")
            } else {
                label.into()
            };
            let mut ratio = m.map(|m| m.0);
            if i == 1 && retained && ratio.is_none() {
                ratio = tank(gs, source, false).ratio().map(|v| v as f32);
            }
            let value = v.strip_prefix("Last known ").unwrap_or(v);
            gauge(
                &mut c[1],
                &label,
                value,
                ratio,
                if conflict {
                    pal::warn()
                } else if key.ends_with("recorded") {
                    pal::dim()
                } else {
                    blue
                },
            );
        });
    }
    if h >= 280. && !free.is_empty() {
        ui.with_layout(Layout::top_down(Align::Max), |ui| {
            caption(ui, free);
        });
    }
    if retained {
        if ui.available_height() >= 24. {
            line(
                ui,
                "Current shield, pips and flags unverified",
                12.,
                pal::warn(),
            );
        }
        if ui.available_height() >= 86. {
            fact(
                ui,
                "Last ship location",
                s.location.system.as_deref().unwrap_or("Unverified"),
            );
            fact(ui, "Loadout", stamp(s.loadout_ts));
            if ui.available_height() > 75. {
                fact(
                    ui,
                    "Fuel observed",
                    stamp(gs.fleet.measurements.fuel_observed_at),
                );
            }
            if ui.available_height() > 75. {
                fact(ui, "Cargo recorded", stamp(gs.inventory.cargo.updated));
            }
            caption(
                ui,
                if gs.location.on_foot {
                    "Suit readings separate"
                } else if gs.location.in_srv {
                    "SRV readings separate"
                } else {
                    "No current vehicle verification"
                },
            );
        }
    } else if ui.available_height() >= 60. {
        let box_rect = ui.allocate_space(vec2(w, 56.)).1;
        ui.painter().rect(
            box_rect,
            4,
            Color32::from_black_alpha(38),
            Stroke::new(1., pal::separator()),
            egui::StrokeKind::Inside,
        );
        let r = box_rect.shrink2(vec2(7., 4.));
        let x = r.left() + r.width() * 0.40;
        ui.painter()
            .vline(x, r.y_range(), Stroke::new(1., pal::separator()));
        let mut a = child(ui, Rect::from_min_max(r.min, pos2(x - 4., r.bottom())));
        let compact_shield = a.available_width() < 108.;
        line(&mut a, if compact_shield { "SHIELDS" } else { "SHIELD ACTIVATION" }, 10., pal::dim());
        line(&mut a, st.map_or("Unknown", shield), 12., blue);
        line(&mut a, "Strength unknown", 10., pal::dim());
        let mut b = child(ui, Rect::from_min_max(pos2(x + 7., r.top()), r.max));
        let title = if b.available_width() < 114. { "POWER · PIPS" } else { "POWER ALLOCATION" };
        line(&mut b, title, 10., pal::dim());
        power(&mut b, st);
        if let Some(st) = st
            && ui.available_height() >= 49.
        {
            if ui.available_height() >= 70. {
                caption(
                    ui,
                    if st.has(f::DOCKED) {
                        "DEPARTURE CONFIGURATION"
                    } else {
                        "FLIGHT SYSTEMS"
                    },
                );
            }
            let rows = systems(st);
            // Static indicators need no button-sized hit targets. Budget a
            // complete Evidence row and retain drive / mass lock at every tier.
            let compact = ui.available_height() < 174. || st.has(f::DOCKED);
            let pitch = if compact { 18. } else { 25. };
            let count = ((ui.available_height() - 28.) / pitch).clamp(1., 5.) as usize;
            let area = ui.allocate_space(vec2(w, count as f32 * pitch)).1;
            for (i, index) in (0..count - 1).chain(std::iter::once(4)).enumerate() {
                let y = area.top() + (i as f32 + 0.5) * pitch;
                for (col, (key, value)) in rows[index * 2..index * 2 + 2].iter().enumerate() {
                    let x = area.left() + col as f32 * (w + 10.) * 0.5;
                    let right = x + (w - 10.) * 0.5;
                    let size = if compact || w < 330. { 10. } else { 12. };
                    let painter = ui.painter();
                    let font = egui::FontId::proportional(size);
                    let (label, reading) = system_pair(ui, key, value, right - x, font.clone());
                    let val = painter.text(pos2(right, y), egui::Align2::RIGHT_CENTER, reading, font.clone(), pal::text());
                    super::super::records::system::line_at(ui, pos2(x, y), val.left() - x - 3., label, font, pal::dim());
                    let rect = Rect::from_min_max(pos2(x, y - pitch / 2.), pos2(right, y + pitch / 2.));
                    let response = ui.interact(rect, ui.id().with(("departure", key)), egui::Sense::hover());
                    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, format!("{key} · {value}")));
                    if label != *key || reading != *value { response.on_hover_text(format!("{key} · {value}")); }
                    painter.hline(x..=right, y + pitch * 0.5, Stroke::new(1., pal::separator()));
                }
            }
        }
        if ui.available_height() >= 51. {
            caption(
                ui,
                if context == "Docked" {
                    "Module integrity and departure requirements unverified"
                } else {
                    "Shield activation only · heat percentage unavailable"
                },
            );
        }
    }
    if ui.available_height() < 22. {
        return false;
    }
    let mut open = false;
    ui.horizontal(|ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            open = ui
                .add(
                    egui::Button::new(RichText::new("Evidence ↗").color(pal::accent()).size(12.))
                        .frame(false),
                )
                .clicked();
            caption(
                ui,
                if retained {
                    "Retained / no live claim"
                } else {
                    if values[0].0.ends_with("recorded") || values[2].0.ends_with("recorded") {
                        "¹ Recorded · journal"
                    } else {
                        "Status · recorded hull"
                    }
                },
            );
        });
    });
    open
}
fn section(ui: &mut Ui, title: &str, body: impl FnOnce(&mut Ui)) {
    Frame::new()
        .stroke(Stroke::new(1., pal::separator()))
        .corner_radius(5)
        .inner_margin(12)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());

            ui.spacing_mut().item_spacing.y = 3.;
            ui.label(RichText::new(title.to_uppercase()).strong().size(12.));
            ui.add_space(3.);
            body(ui);
        });
}
fn actions(ui: &mut Ui, tab: &mut usize, dest: &mut Option<Action>) {
    ui.horizontal_wrapped(|ui| {
        if ui.button("Evidence ↗").clicked() {
            *tab = 3;
        }
        for (title, page) in [
            ("Open Fleet", Page::Fleet),
            ("Engineering", Page::Engineering),
        ] {
            if ui.button(title).clicked() {
                *dest = Some(Action::Open(page));
            }
        }
    });
}
fn facts_grid(ui: &mut Ui, rows: &[(&str, String)]) {
    for pair in rows.chunks(2) {
        ui.columns(2, |c| {
            for (col, (label, value)) in c.iter_mut().zip(pair) {
                caption(col, label.to_uppercase());
                col.label(value);
            }
        });
        ui.add_space(6.);
    }
    ui.separator();
}
fn table(ui: &mut Ui, rows: &[(&str, String)]) {
    for (k, v) in rows {
        ui.columns(2, |c| {
            c[0].label(RichText::new(*k).color(pal::dim()));
            c[1].label(v);
        });
        ui.separator();
    }
}
pub(in crate::pages::dashboard) fn inspect(
    ui: &mut Ui,
    gs: &GameState,
    source: &Source,
    media: &Catalogue,
    tab: &mut usize,
    row: &mut usize,
    dest: &mut Option<Action>,
) {
    let snapshot = sample(gs, source);
    let st = snapshot.instruments();
    let (m, free) = condition(gs, &snapshot);
    let ship = gs.fleet.current();
    let ev = &gs.fleet.measurements;
    let status = snapshot_label(&snapshot);
    let context = scope(gs, st);
    let retained = st.is_none();
    let history = if retained {
        "Retained ship"
    } else {
        "Own ship"
    };
    #[cfg(debug_assertions)]
    if matches!(source, Source::Fixture(_)) {
        ui.strong("Simulated cockpit · isolated replay");
    }
    ui.label(format!(
        "{} · {} · {} · {}",
        gs.cmdr.name, context, history, status
    ));
    signals(ui, &snapshot);
    ui.add_space(8.);
    let Some(s) = ship else {
        ui.label("No ship identity or loadout recorded.");
        actions(ui, tab, dest);
        return;
    };
    let name = format!("{} · {} · #{}", s.name, s.ident, s.id);
    let money = |n| {
        if n > 0 {
            credits(n)
        } else {
            "Unavailable".into()
        }
    };
    let unknown = "Unknown";
    let activation = st.map_or(unknown, shield);
    let allocation = st.and_then(pips).map_or_else(
        || unknown.into(),
        |p| {
            format!(
                "{:.1} / {:.1} / {:.1}",
                p[0] as f32 / 2.,
                p[1] as f32 / 2.,
                p[2] as f32 / 2.
            )
        },
    );
    let capacity = |v: Option<f64>| v.map_or_else(|| unknown.into(), |v| format!("{v} t"));
    let mut evidence = false;
    if *tab == 0 {
        ui.columns(2, |c| {
            section(&mut c[0], "Condition monitor", |ui| {
                let r = ui.allocate_space(vec2(ui.available_width(), 468.)).1;
                evidence = summary(&mut child(ui, r), gs, source, media);
            });
            section(&mut c[1], "Identity & readiness", |ui| {
                let tank = tank(gs, source, !retained);
                let remaining = tank.capacity.zip(tank.main).filter(|(cap, v)| v <= cap).map(|(cap, v)| cap - v);
                facts_grid(
                    ui,
                    &[
                        ("Ship", name),
                        ("Class", s.type_name.clone()),
                        ("Range · maximum", range(s)),
                        ("Commander", gs.cmdr.name.clone()),
                        ("Vehicle scope", context.into()),
                        ("Fuel space", remaining.map_or_else(|| unknown.into(), |q| format!("{q:.1} t"))),
                        ("Cargo space", if free.is_empty() { unknown.into() } else { free }),
                        ("Integrity at loadout", module_condition(s)),
                        ("Rebuy", money(s.rebuy)),
                        ("Maintenance", "Not verified".into()),
                    ],
                );
                ui.label("Confirm module condition, equipment and route requirements in game before departure.");
            });
            c[1].add_space(9.);
            section(&mut c[1], "Telemetry & fleet", |ui| {
                ui.label("Review individual observations and their sources, or open the full ship and fitting records.");
                actions(ui, tab, dest);
            });
        });
    } else if *tab == 1 {
        let flags = systems(st.unwrap_or(&Status::default()));
        ui.columns(2, |c| {
            section(&mut c[0], "Flight systems", |ui| {
                ui.columns(3, |c| {
                    c[0].strong("Instrument");
                    c[1].strong("Current state");
                    c[2].strong("Scope");
                });
                ui.separator();
                for (k, v) in flags.into_iter().take(10) {
                    ui.columns(3, |c| {
                        c[0].label(k);
                        c[1].strong(if retained { unknown } else { v });
                        c[2].small(if retained {
                            "No ship scope"
                        } else if v == "Unknown" {
                            "No Flags2"
                        } else {
                            "Status"
                        });
                    });
                    ui.separator();
                }
            });
            section(&mut c[1], "Power & protection", |ui| {
                power(ui, st);
                ui.add_space(7.);
                let extra = systems(st.unwrap_or(&Status::default()));
                let flag = |i: usize| if retained { unknown } else { extra[i].1 };
                facts_grid(
                    ui,
                    &[
                        ("Shield activation", activation.into()),
                        ("Shield strength", "Unavailable".into()),
                        ("Fire group", st.map_or_else(|| unknown.into(), selected_group)),
                        ("SCO", flag(11).into()),
                        ("Supercruise assist", flag(12).into()),
                        ("Wing", flag(13).into()),
                        ("NPC crew", flag(14).into()),
                        ("Fuel scoop", flag(10).into()),
                        ("FSD cooldown", st.map_or(unknown, |s| if s.has(f::FSD_COOLDOWN) { "Reported" } else { "Clear" }).into()),
                        ("Legal state", st.and_then(|s| s.legal_state.clone()).unwrap_or_else(|| unknown.into())),
                        ("Reservoir", capacity(st.filter(|s| gs.in_own_main_ship() && ev.accepts_reservoir_sample(s.timestamp)).and_then(reserve))),
                    ],
                );
                ui.label("SYS, ENG and WEP show allocation in half pips. Capacitor charge and drive readiness are unverified.");
            });
        });
        section(ui, "Retained observations", |ui| {
            if let State::Recorded(old, _) = snapshot {
                ui.label(format!(
                    "Historical only · {} · {} · shields {} · group {}",
                    stamp(old.timestamp),
                    flight(old),
                    shield(old),
                    selected_group(old)
                ));
                power(ui, Some(old));
                ui.label(
                    systems(old)
                        .iter()
                        .map(|(k, v)| format!("{k} {v}"))
                        .collect::<Vec<_>>()
                        .join(" · "),
                );
                let past = warnings(old);
                if !past.is_empty() {
                    ui.label(format!("Earlier warnings · {}", past.join(" · ")));
                }
            } else {
                ui.label("No separate historical cockpit observation available.");
            }
        });
    } else if *tab == 2 {
        ui.columns(2, |c| {
            section(&mut c[0], "Loadout summary", |ui| {
                ui.columns(2, |c| {
                    c[0].strong("System");
                    c[1].strong("Available evidence");
                });
                ui.separator();
                table(
                    ui,
                    &[
                        ("Frame shift drive", format!("{} maximum range", range(s))),
                        ("Fuel tank", capacity(ev.fuel_capacity)),
                        ("Cargo racks", capacity(ev.cargo_capacity.map(f64::from))),
                        ("Shield generator", "Integrity and strength unknown".into()),
                        ("Power plant / distributor", "Condition unknown".into()),
                        ("Thrusters / life support / sensors", "Condition unknown".into()),
                        ("Optional internal / utility / hardpoints", "See recorded slots below".into()),
                        (
                            "Engineering / synthesis",
                            if s.modules.is_empty() {
                                "Unverified".into()
                            } else {
                                format!("{} engineered · synthesis unverified", s.engineered_modules())
                            },
                        ),
                    ],
                );
            });
            section(&mut c[1], "Ship management", |ui| {
                facts_grid(
                    ui,
                    &[
                        ("Ship ID", name),
                        ("Loadout", stamp(s.loadout_ts)),
                        ("Rebuy", money(s.rebuy)),
                        ("Value", money(s.total_value())),
                        ("Maintenance", "Not verified".into()),
                        ("Fit constraints", "Not evaluated".into()),
                    ],
                );
                ui.label("A recorded fit cannot establish readiness. Review inventory, fitting and upgrades in the full workspaces.");
                actions(ui, tab, dest);
            });
        });
        section(ui, "Recorded modules", |ui| {
            if s.modules.is_empty() {
                ui.label("No individual module records available.");
            }
            for module in &s.modules {
                ui.horizontal_wrapped(|ui| {
                    ui.strong(&module.slot);
                    ui.label(&module.item);
                    ui.label(match module.recorded_on {
                        Some(true) => "Enabled at loadout",
                        Some(false) => "Disabled at loadout",
                        None => "Power unknown",
                    });
                    ui.label(module.recorded_health.map_or_else(
                        || "Integrity unknown".to_owned(),
                        |h| format!("{:.1}% at loadout", h * 100.),
                    ));
                });
            }
        });
    } else {
        let at = st.map_or_else(|| "Unverified".into(), |s| stamp(s.timestamp));
        let source_at = |i: usize, t| {
            if m[i].0.ends_with("Status") {
                at.clone()
            } else {
                stamp(t)
            }
        };
        let rows = [
            (
                "Ship identity",
                name,
                "Fleet · last loadout",
                stamp(s.loadout_ts),
            ),
            ("Hull", m[1].1.0.clone(), m[1].0, "Time unavailable".into()),
            (
                "Fuel",
                m[0].1.0.clone(),
                m[0].0,
                source_at(0, ev.fuel_observed_at),
            ),
            (
                "Cargo",
                m[2].1.0.clone(),
                m[2].0,
                source_at(2, gs.inventory.cargo.updated),
            ),
            (
                "Heat",
                unknown.into(),
                st.map_or("No observation", |s| {
                    if s.has(f::OVER_HEATING) {
                        "Overheating flag"
                    } else {
                        "No overheat flag"
                    }
                }),
                at.clone(),
            ),
            (
                "Shield activation",
                activation.into(),
                "Strength unavailable",
                at.clone(),
            ),
            (
                "Power allocation",
                allocation,
                "SYS / ENG / WEP",
                at.clone(),
            ),
            (
                "Flight flags",
                st.map_or(unknown, flight).into(),
                "See Flight systems",
                at,
            ),
        ];
        section(ui, "Observation register", |ui| {
            ui.spacing_mut().button_padding.y = 2.;
            ui.columns(4, |c| {
                for (col, k) in
                    c.iter_mut()
                        .zip(["Field", "Value", "Source / scope", "Observation"])
                {
                    col.strong(k);
                }
            });
            for (i, (key, value, origin, time)) in rows.iter().enumerate() {
                ui.separator();
                ui.columns(4, |c| {
                    if c[0].selectable_label(*row == i, *key).clicked() {
                        *row = i;
                    }
                    c[1].label(value);
                    c[2].label(*origin);
                    c[3].label(time);
                });
            }
            let (key, v, origin, t) = &rows[*row];
            ui.label(
                RichText::new(format!("Selected · {key} · {v} · {origin} · {t}"))
                    .color(pal::blue()),
            );
        });
        ui.add_space(8.);
        ui.columns(2, |c| {
            section(&mut c[0], "Authority & freshness", |ui| {
                ui.label(format!(
                    "Journal {} · fuel {} · last ship location {}",
                    stamp(gs.last_event),
                    stamp(ev.fuel_observed_at),
                    s.location.system.as_deref().unwrap_or(unknown)
                ));
                if let Source::Reading { received, process, .. } = source {
                    ui.label(format!(
                        "First received locally {} · game process {}",
                        stamp(*received),
                        match process {
                            Some(true) => "running",
                            Some(false) => "not detected",
                            None => "unknown",
                        }
                    ));
                }
                ui.label("Times are local. Status changes on events and is not a continuous heartbeat.");
            });
            section(&mut c[1], "Controls & limits", |ui| {
                ui.label(
                    "Read-only monitor. No game commands or provider requests. Retained readings describe the recorded ship only. Heat percentage, shield strength and readiness remain unverified.",
                );
            });
        });
    }
    if evidence {
        *tab = 3;
    }
}
