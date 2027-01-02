//! Local north-up plan. The journal has no rig deployment or operating-limit telemetry.
use super::{
    GameState, MAX_RIGS, RIG_SPACING_M, Stroke, Timestamp, Ui, Vec2, east_north, pal, patch_width,
    surface_bearing, surface_distance,
};

#[derive(Clone, Default)]
struct Plan {
    centre: Option<(f64, f64)>,
    rigs: u32,
    spacing: f64,
    limit: f64,
    fill_remaining: u32,
}

fn offsets(count: u32, spacing: f64) -> Vec<(f64, f64)> {
    let radius = patch_width(count, spacing) / 2.;
    let outer = count.min(5);
    let mut points = Vec::new();
    for i in 0..outer {
        let angle = std::f64::consts::TAU * f64::from(i) / f64::from(outer);
        points.push((radius * angle.sin(), radius * angle.cos()));
    }
    if count == 6 {
        points.push((0., 0.));
    }
    points
}

fn margin(points: &[(f64, f64)], here: (f64, f64), limit: f64) -> f64 {
    let furthest = points
        .iter()
        .map(|(x, y)| (x - here.0).hypot(y - here.1))
        .fold(0., f64::max);
    limit - furthest
}

pub(super) fn panel(ui: &mut Ui, gs: &GameState, now: Timestamp) {
    let loc = &gs.location;
    let id = ui.id().with((
        "rhino-plan",
        &gs.cmdr.fid,
        &gs.cmdr.name,
        gs.session.start.0,
        loc.system_address,
        loc.body_id,
        &loc.body,
        loc.last_arrival.0,
    ));
    let mut plan = ui.data(|d| d.get_temp::<Plan>(id)).unwrap_or(Plan {
        rigs: MAX_RIGS,
        spacing: RIG_SPACING_M,
        ..Default::default()
    });
    ui.collapsing("Plan a rig layout", |ui| {
        ui.small("North up · planned positions only. Check terrain and actual placements in game.");
        ui.add(egui::Slider::new(&mut plan.rigs, 1..=MAX_RIGS).text("Rigs"));
        ui.add(egui::Slider::new(&mut plan.spacing, RIG_SPACING_M..=100.).step_by(1.).suffix(" m").text("Spacing"));
        let points = offsets(plan.rigs, plan.spacing);
        let extent = patch_width(plan.rigs, plan.spacing) / 2.;
        let side = ui.available_width().min(220.);
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(side), egui::Sense::hover());
        let p = ui.painter_at(rect);
        let scale = (side * 0.4) / extent.max(1.) as f32;
        let at = |x: f64, y: f64| rect.center() + Vec2::new(x as f32, -y as f32) * scale;
        p.circle_stroke(rect.center(), extent as f32 * scale, Stroke::new(1., pal::dim()));
        for (i, &(x,y)) in points.iter().enumerate() {
            p.circle_filled(at(x,y), 10., pal::accent());
            p.text(at(x,y), egui::Align2::CENTER_CENTER, (i+1).to_string(), egui::FontId::monospace(12.), egui::Color32::BLACK);
        }
        ui.label(format!("Planned footprint · {:.1} m across", 2. * extent));
        ui.horizontal_wrapped(|ui| {
            ui.label("Personal distance limit from each rig");
            ui.add(egui::DragValue::new(&mut plan.limit).range(0.0..=10000.).suffix(" m"));
        });
        let fix = gs.surface_status().filter(|st| (0..=crate::core::cockpit::RECENT_SECONDS).contains(&now.secs_since(st.timestamp)))
            .and_then(|st| Some((st.lat_lon()?, st.planet_radius?)));
        ui.horizontal_wrapped(|ui| {
            if ui.add_enabled(fix.is_some(), egui::Button::new("Centre on current fix")).clicked() {
                plan.centre = fix.map(|(pos,_)| pos);
            }
            if plan.centre.is_some() && ui.button("Clear centre").clicked() { plan.centre = None; }
        });
        if let (Some((pos, radius)), Some(centre)) = (fix, plan.centre) {
            let distance = surface_distance(centre, pos, radius);
            let here = east_north(distance, surface_bearing(centre, pos));
            ui.label(format!("Centre {:.5}°, {:.5}° · {:.0} m away", centre.0, centre.1, distance));
            if distance <= 10000. && plan.limit > 0. {
                let left = margin(&points, here, plan.limit);
                if left >= 0. {
                    ui.label(format!("Personal margin to farthest planned rig · {left:.0} m"));
                } else {
                    ui.colored_label(pal::warn(), format!("Outside personal limit by {:.0} m", -left));
                }
            } else { ui.small("Set a positive limit and stay within 10 km of the centre for a local estimate."); }
            for (i, (x,y)) in points.iter().enumerate() {
                let (e,n) = (x-here.0, y-here.1);
                let range = e.hypot(n);
                if range < 1. { ui.label(format!("Rig {} · here", i+1)); }
                else { ui.label(format!("Rig {} · {range:.0} m · {:.0}° true", i+1, e.atan2(n).to_degrees().rem_euclid(360.))); }
            }
        } else { ui.small("Distance guidance needs a recent fix and a selected centre."); }
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            ui.label("Space to fill in Rhino or ship");
            ui.add(egui::DragValue::new(&mut plan.fill_remaining).range(0..=10000).suffix(" t"));
        });
        let rate = gs.mining.session.as_ref().filter(|s| s.surface && s.start >= gs.session.start
            && s.system == loc.system && s.body == loc.body && s.last_activity > s.start)
            .map(|s| s.tons_per_hour()).filter(|r| r.is_finite() && *r > 0.);
        if let Some(rate) = rate.filter(|_| plan.fill_remaining > 0) {
            ui.label(format!("About {:.0} min at {rate:.1} t/h", (60. * f64::from(plan.fill_remaining) / rate).ceil()));
        }
        ui.small("Enter free space manually. The estimate uses this run’s refinery output. Unloads and active rigs are unconfirmed.");
    });
    ui.data_mut(|d| d.insert_temp(id, plan));
}

#[test]
fn planned_rigs_respect_spacing_and_personal_limit() {
    for count in 1..=6 {
        let points = offsets(count, 80.);
        assert_eq!(points.len(), count as usize);
        for (i, (x, y)) in points.iter().enumerate() {
            for (a, b) in &points[..i] {
                assert!((x - a).hypot(y - b) >= 79.999);
            }
        }
    }
    let six = offsets(6, 80.);
    assert!((margin(&six, (0., 0.), 100.) - 20.).abs() < 1e-6);
    assert!(margin(&six, (0., -30.), 100.) < 0.);
}
