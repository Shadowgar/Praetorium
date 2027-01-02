//! Galaxy map: a pannable, zoomable map of the Milky Way, oriented like the in-game map (galactic
//! centre up), with your travels, the active route, your carriers and ships, and landmarks.
//! Drag to pan, scroll or pinch to zoom, double-click to zoom in, click a system for details.
//!
//! The galaxy itself is painted procedurally (a barred spiral fitted to Elite's coordinates), so no
//! game artwork is bundled.

use crate::pages::navigation::Waypoint;
use crate::theme::{display, pal, size};
use crate::widgets;
use super::fieldwork;
use egui::{Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, Ui, Vec2, pos2, vec2};
use egui_phosphor::regular as icon;
use nexus_model::GameState;
use std::sync::Arc;

/// Verified EDSM (name, [x, y, z]) coordinates in light years.
pub(crate) const LANDMARKS: &[(&str, [f64; 3])] = &[
    ("Sol", [0.0, 0.0, 0.0]),
    ("Shinrarta Dezhra", [55.71875, 17.59375, 27.15625]),
    ("Colonia", [-9530.5, -910.28125, 19808.125]),
    ("Sagittarius A*", [25.21875, -20.90625, 25899.96875]),
    ("Beagle Point", [-1111.5625, -134.21875, 65269.75]),
];

/// World area covered by the background image (x and z, ly) and the galactic centre.
const GX: (f64, f64) = (-46_000.0, 46_000.0);
const GZ: (f64, f64) = (-20_000.0, 72_000.0);
const CORE: (f64, f64) = (25.2, 25_900.0);
const TEX: usize = 1024;
/// Deep-space backdrop behind the galaxy.
const SPACE: Color32 = Color32::from_rgb(9, 10, 16);
/// Scale limits, screen points per light year.
const MIN_SCALE: f64 = 0.004;
const MAX_SCALE: f64 = 40.0;
const HIT_RADIUS: f32 = 14.0;

pub enum MapAction {
    /// Open Navigation with this system as the destination.
    PlotTo(String),
}

#[derive(Clone, Debug, PartialEq)]
enum PickKind {
    Here,
    Visited { visits: u32, last: nexus_journal::Timestamp },
    Route(usize),
    Carrier(Option<String>),
    Ship(Option<String>),
    Landmark,
}

#[derive(Clone, Debug, PartialEq)]
struct Pick {
    name: String,
    detail: String,
    pos: [f64; 2],
    y: Option<f64>,
    kind: PickKind,
}

impl Pick {
    fn destination(&self) -> Option<&str> {
        match &self.kind {
            PickKind::Here => None,
            PickKind::Carrier(system) | PickKind::Ship(system) => system.as_deref(),
            _ => Some(self.name.as_str()),
        }.filter(|name| !name.trim().is_empty())
    }

    fn still_present(&self, gs: &GameState, route: &[Waypoint], picks: &[Pick]) -> bool {
        let xyz = self.y.map(|y| [self.pos[0], y, self.pos[1]]);
        match self.kind {
            PickKind::Landmark => true,
            // Itinerary and search remain available when their layers are hidden.
            PickKind::Route(i) => route.get(i).is_some_and(|w| w.system == self.name && w.pos == xyz),
            PickKind::Visited { visits, last } => gs.history.visits_for_display().any(|v| {
                v.name == self.name && v.pos == xyz && v.visits == visits && v.last == last
            }),
            _ => picks.contains(self),
        }
    }

    fn distance_from(&self, here: Option<[f64; 3]>) -> Option<f64> {
        Some(nexus_model::location::distance(here?, [self.pos[0], self.y?, self.pos[1]]))
    }
}

struct ScreenMarker {
    center: Pos2,
    pick: usize,
}

#[cfg(test)]
mod phase02_tests {
    use super::*;

    #[test]
    fn selection_retires_moved_assets_and_removed_stops() {
        let gs = GameState::default();
        let mut ship = Pick { name: "Ship".into(), detail: "Display label".into(), pos: [0.0; 2], y: Some(0.0),
            kind: PickKind::Ship(Some("Sol".into())) };
        assert_eq!(ship.destination(), Some("Sol"));
        assert!(ship.still_present(&gs, &[], &[ship.clone()]));
        let parked = ship.clone();
        ship.kind = PickKind::Ship(None);
        assert!(!parked.still_present(&gs, &[], &[ship.clone()]));
        assert_eq!(ship.destination(), None);
        ship.kind = PickKind::Route(1);
        assert!(!ship.still_present(&gs, &[], &[]));
    }

    #[test]
    fn phase02_camera_round_trips_after_pan_zoom_and_resize() {
        let world = [137.25, -54.5];
        for (center, scale, size) in [
            ([0.0, 0.0], 0.6, vec2(800.0, 620.0)),
            ([120.0, -35.0], 3.75, vec2(1170.0, 790.0)),
        ] {
            let rect = Rect::from_min_size(pos2(85.0, 110.0), size);
            let cam = Camera { rect, center, scale };
            let screen = cam.to_screen(world);
            assert!(screen.x > rect.center().x && screen.y > rect.center().y);
            let recovered = cam.to_world(screen);
            assert!((recovered[0] - world[0]).abs() < 0.001);
            assert!((recovered[1] - world[1]).abs() < 0.001);
        }
    }

    #[test]
    fn phase02_displaced_pin_and_route_dot_use_their_drawn_centres() {
        let world = [11.0, 20.0];
        for (center, scale, size) in [
            ([0.0, 0.0], 0.5, vec2(700.0, 420.0)),
            ([19.5, 18.0], 12.0, vec2(1000.0, 650.0)),
        ] {
            let rect = Rect::from_min_size(pos2(20.0, 48.0), size);
            let cam = Camera { rect, center, scale };
            let origin = cam.to_screen(world);
            let displaced = pin_center(origin, &[origin], None).unwrap();
            let markers = [
                ScreenMarker { center: origin, pick: 0 },
                ScreenMarker { center: origin, pick: 1 },
                ScreenMarker { center: displaced, pick: 2 },
            ];
            assert_eq!(nearest(&markers, rect, displaced).unwrap().pick, 2);
            assert_eq!(nearest(&markers, rect, origin).unwrap().pick, 1);
            assert!(nearest(&markers, rect, rect.left_top()).is_none());
            assert!(nearest(&markers, Rect::from_min_max(rect.min, origin), displaced).is_none());
        }
    }

    #[test]
    fn phase02_map_distance_includes_height_and_propagates_missing_coordinates() {
        let (_, xyz) = LANDMARKS.iter().find(|(name, _)| *name == "Shinrarta Dezhra").unwrap();
        let shinrarta = landmark("Shinrarta Dezhra", *xyz);
        assert_eq!(shinrarta.pos, [55.71875, 27.15625]);
        assert_eq!(shinrarta.y, Some(17.59375));
        assert!(LANDMARKS.iter().all(|(name, _)| !name.starts_with("Eol Prou")));
        let mut pick = Pick { name: "Y fixture".into(), detail: String::new(), pos: [3.0, 12.0], y: Some(4.0), kind: PickKind::Route(0) };
        assert_eq!(pick.distance_from(Some([0.0; 3])), Some(13.0));
        assert_eq!(pick.distance_from(None), None);
        pick.y = None;
        assert_eq!(pick.distance_from(Some([0.0; 3])), None);
    }

    #[test]
    fn phase02_crowded_ships_keep_unique_hits_and_open_an_individual_ship_picker() {
        let ships: Vec<_> = (0..24).collect();
        let picks: Vec<_> = ships.iter().map(|id| Pick {
            name: "Sidewinder".into(),
            detail: format!("Sol · parked · Ship ID {id}"),
            pos: [0.0, 0.0],
            y: Some(70.0),
            kind: PickKind::Ship(None),
        }).collect();
        for (center, scale, width) in [
            ([0.0, 0.0], 1.0, 700.0),
            ([-44.0, 0.0], 3.0, 320.0),
        ] {
            let rect = Rect::from_min_size(pos2(80.0, 50.0), vec2(width, 420.0));
            let cam = Camera { rect, center, scale };
            let origin = cam.to_screen([0.0, 0.0]);
            let mut occupied = vec![origin]; // Current location.
            for _ in 0..3 { // Two carriers and the destination flag.
                let center = pin_center(origin, &occupied, None).unwrap();
                occupied.push(center);
            }
            let mut markers: Vec<_> = occupied.iter().enumerate().map(|(i, &center)| ScreenMarker {
                center, pick: ships.len() + i,
            }).collect();
            let (placed, overflow) = place_ship_pins(&cam, rect, &picks, &ships, &mut occupied);
            assert!(!placed.is_empty());
            assert!(placed.len() < ships.len() && overflow);
            let hit_checks: Vec<_> = placed.iter().map(|marker| (marker.center, marker.pick)).collect();
            markers.extend(placed);
            for (i, &center) in occupied[..4].iter().enumerate() {
                if rect.contains(center) {
                    assert_eq!(nearest(&markers, rect, center).unwrap().pick, ships.len() + i);
                }
            }
            for (center, pick) in hit_checks {
                assert!(rect.shrink(HIT_RADIUS).contains(center));
                assert_eq!(nearest(&markers, rect, center).unwrap().pick, pick);
            }
            let accessible: Vec<_> = (0..ships.len().div_ceil(SHIPS_PER_PAGE))
                .flat_map(|page| ship_picker_page(&ships, page).iter().copied())
                .collect();
            assert_eq!(accessible, ships);
            for pick in accessible {
                assert!(picks[pick].detail.ends_with(&format!("Ship ID {pick}")));
                assert_eq!(picks[pick].distance_from(Some([0.0; 3])), Some(70.0));
            }
        }
    }

    #[test]
    fn phase02_layers_control_reports_state_on_keyboard_activation() {
        let ctx = egui::Context::default();
        let mut id = egui::Id::NULL;
        let mut initial = ctx.run_ui(Default::default(), |ui| {
            id = round_button(ui, icon::STACK, "Layers", Some(false)).id;
        });
        initial.textures_delta.clear();
        ctx.memory_mut(|memory| memory.request_focus(id));
        let input = egui::RawInput {
            events: vec![egui::Event::Key {
                key: egui::Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
            ..Default::default()
        };
        let mut open = false;
        let mut output = ctx.run_ui(input, |ui| {
            if round_button(ui, icon::STACK, "Layers", Some(open)).clicked() {
                open = !open;
            }
        });
        output.textures_delta.clear();
        assert!(open);
        assert!(output.platform_output.events.iter().any(|event| {
            matches!(event, egui::output::OutputEvent::Clicked(info)
                if info.typ == egui::WidgetType::Checkbox
                    && info.label.as_deref() == Some("Layers")
                    && info.selected == Some(false))
        }));
    }
}

pub struct MapUi {
    pub show_route: bool,
    density: bool,
    pub show_labels: bool,
    pub show_landmarks: bool,
    pub show_assets: bool,
    /// Camera centre (x, z in ly) and scale (screen points per ly).
    center: [f64; 2],
    scale: f64,
    /// Where the camera is flying to (centre, scale).
    flight: Option<([f64; 2], f64)>,
    selected: Option<Pick>,
    search: String,
    show_layers: bool,
    overflow_page: Option<usize>,
    framed: bool,
    image: Arc<parking_lot::Mutex<Option<egui::ColorImage>>>,
    painting: bool,
    texture: Option<egui::TextureHandle>,
    /// Open on the whole galaxy instead of your travels.
    start_wide: bool,
}

impl MapUi {
    /// `start_wide`: open on the whole galaxy instead of your travels.
    pub fn new(start_wide: bool) -> Self {
        MapUi { start_wide, ..Default::default() }
    }
}

impl Default for MapUi {
    fn default() -> Self {
        MapUi {
            show_route: true,
            density: false,
            show_labels: true,
            show_landmarks: true,
            show_assets: true,
            center: [0.0, 0.0],
            scale: 0.5,
            flight: None,
            selected: None,
            search: String::new(),
            show_layers: false,
            overflow_page: None,
            framed: false,
            image: Arc::default(),
            painting: false,
            texture: None,
            start_wide: false,
        }
    }
}

struct Camera {
    rect: Rect,
    center: [f64; 2],
    scale: f64,
}

impl Camera {
    fn to_screen(&self, p: [f64; 2]) -> Pos2 {
        let c = self.rect.center();
        pos2(c.x + ((p[0] - self.center[0]) * self.scale) as f32, c.y - ((p[1] - self.center[1]) * self.scale) as f32)
    }
    fn to_world(&self, s: Pos2) -> [f64; 2] {
        let c = self.rect.center();
        [self.center[0] + f64::from(s.x - c.x) / self.scale, self.center[1] - f64::from(s.y - c.y) / self.scale]
    }
}

fn cell([x, _, z]: [f64; 3], width: f64) -> (i32, i32) {
    ((x / width).floor() as i32, (z / width).floor() as i32)
}

fn plot_status(hops: &[nexus_journal::companion::RouteHop], name: &str, address: u64) -> &'static str {
    if name.is_empty() || address == 0 || hops.is_empty() {
        return "Plot position unknown";
    }
    if hops.iter().any(|h| h.system_address == address && h.star_system.eq_ignore_ascii_case(name)) {
        "On in-game plot"
    } else if hops.iter().any(|h| h.system_address == 0 || h.system_address == address || h.star_system.eq_ignore_ascii_case(name)) {
        "Plot position unknown"
    } else {
        "Off-route · in-game plot"
    }
}

#[test]
fn map_density_and_plot_use_world_cells_and_confirmed_systems() {
    assert_eq!(cell([-0.1, 900.0, 100.0], 100.0), (-1, 1));
    assert_eq!(cell([-99.0, -1.0, 150.0], 100.0), (-1, 1));
    let hops = [nexus_journal::companion::RouteHop {
        star_system: "Sol".into(), system_address: 1, star_pos: [0.; 3], star_class: "G".into(),
    }];
    assert_eq!(plot_status(&hops, "sol", 1), "On in-game plot");
    assert_eq!(plot_status(&hops, "Other", 2), "Off-route · in-game plot");
    assert_eq!(plot_status(&hops, "Other", 0), "Plot position unknown");
    assert_eq!(plot_status(&hops, "Sol", 2), "Plot position unknown");
}

pub fn show(ui: &mut Ui, gs: &GameState, st: &mut MapUi, route: &[Waypoint]) -> Option<MapAction> {
    let mut action = None;
    let avail = ui.available_rect_before_wrap();
    let side = fieldwork::inspector(avail.width(), 672.0);
    let mut rect = avail;
    let mut detail = avail;
    if let Some(width) = side {
        detail.min.x = avail.right() - width;
        rect.max.x = detail.left() - widgets::GAP;
    } else {
        // A bounded lower pane leaves camera, search and layer controls reachable.
        let height: f32 = if st.selected.is_some() { 144.0 } else if route.is_empty() { 76.0 } else { 102.0 };
        detail.min.y = avail.bottom() - height.min((avail.height() - 234.0).max(60.0));
        rect.max.y = detail.top() - 8.0;
    }
    let resp = ui.allocate_rect(rect, Sense::click_and_drag());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Other, ui.is_enabled(), "Galaxy map. Use arrow keys to pan. Use Search your galaxy to select a place."));
    let here_xyz = crate::station::departure_pos(gs);
    let here = here_xyz.map(|p| [p[0], p[2]]);
    ensure_galaxy(ui.ctx(), st);

    // Gather what to draw.
    let pos_of = |name: &str| gs.history.visited.values().find(|v| v.name.eq_ignore_ascii_case(name)).and_then(|v| v.pos);
    let mut picks: Vec<Pick> = Vec::new();
    let mut route_picks = Vec::new();
    if st.show_route {
        let route_pts = route.iter().enumerate().filter_map(|(i, w)| w.pos.map(|p| (i, p, &w.system)));
        for (i, [x, y, z], name) in route_pts {
            route_picks.push(picks.len());
            picks.push(Pick { name: name.clone(), detail: format!("Route stop {}", i + 1), pos: [x, z], y: Some(y), kind: PickKind::Route(i) });
        }
    }
    // The commander's carriers (their own and their squadron's) with a marker colour and name.
    let mut carriers = Vec::new();
    let mut ships = Vec::new();
    if st.show_assets {
        let now = nexus_journal::Timestamp::now();
        for (kind, c) in gs.carriers(now) {
            let Some(p) = c.system.as_deref().and_then(pos_of) else { continue };
            let name = crate::pages::carrier::carrier_name(kind, c);
            let colr = if kind == nexus_model::carrier::CarrierKind::Squadron { pal::purple() } else { pal::good() };
            let label = if c.callsign.is_empty() || c.callsign == name { name.clone() } else { format!("{name} {}", c.callsign) };
            carriers.push((picks.len(), colr, name));
            let destination = super::carrier::route_system(c, now);
            let status = if destination.is_none() { " · last known, arrival unconfirmed" } else { "" };
            picks.push(Pick { name: label, detail: format!("{} · {}{status}", c.system.as_deref().unwrap_or_default(), kind.label()),
                pos: [p[0], p[2]], y: Some(p[1]), kind: PickKind::Carrier(destination.map(str::to_owned)) });
        }
        let mut stored: Vec<_> = gs.fleet.ships.values().collect();
        stored.sort_by_key(|ship| ship.id);
        for s in stored {
            if Some(s.id) == gs.fleet.current_ship_id {
                continue;
            }
            if let Some(p) = s.location.system.as_deref().and_then(pos_of) {
                let state = if s.location.in_transit { "in transit" } else { "parked" };
                ships.push(picks.len());
                picks.push(Pick { name: s.display_name(), detail: format!("{} · {state} · Ship ID {}", s.location.system.as_deref().unwrap_or_default(), s.id), pos: [p[0], p[2]], y: Some(p[1]), kind: PickKind::Ship(s.location.system.clone().filter(|_| !s.location.in_transit)) });
            }
        }
    }
    let mut landmarks = Vec::new();
    if st.show_landmarks {
        for (n, xyz) in LANDMARKS {
            landmarks.push(picks.len());
            picks.push(landmark(n, *xyz));
        }
    }
    let here_pick = here_xyz.map(|[x, y, z]| {
        let index = picks.len();
        picks.push(Pick { name: gs.location.system.clone(), detail: gs.location.situation(), pos: [x, z], y: Some(y), kind: PickKind::Here });
        index
    });

    if st.selected.as_ref().is_some_and(|pick| !pick.still_present(gs, route, &picks)) {
        st.selected = None;
        st.flight = None;
    }

    // First view: frame your travels.
    if !st.framed {
        st.framed = true;
        let pts = if st.start_wide {
            vec![[GX.0 + 6000.0, GZ.0 + 4000.0], [GX.1 - 6000.0, GZ.1 - 4000.0]]
        } else {
            travel_points(gs, &picks)
        };
        let (c, s) = fit(&pts, rect).unwrap_or(([0.0, 0.0], 0.5));
        st.center = c;
        st.scale = s;
    }

    // Input: drag to pan, scroll / pinch to zoom around the cursor, double-click to zoom in.
    let mut cam = Camera { rect, center: st.center, scale: st.scale };
    if resp.has_focus() {
        ui.memory_mut(|memory| memory.set_focus_lock_filter(resp.id, egui::EventFilter {
            horizontal_arrows: true,
            vertical_arrows: true,
            ..Default::default()
        }));
        let movement = ui.input_mut(|input| {
            let mut movement = Vec2::ZERO;
            for (key, direction) in [
                (egui::Key::ArrowLeft, vec2(-1.0, 0.0)),
                (egui::Key::ArrowRight, vec2(1.0, 0.0)),
                (egui::Key::ArrowUp, vec2(0.0, 1.0)),
                (egui::Key::ArrowDown, vec2(0.0, -1.0)),
            ] {
                if input.consume_key(egui::Modifiers::NONE, key) {
                    movement += direction;
                }
            }
            movement
        });
        if movement != Vec2::ZERO {
            cam.center[0] += f64::from(movement.x) * 60.0 / cam.scale;
            cam.center[1] += f64::from(movement.y) * 60.0 / cam.scale;
            st.flight = None;
        }
    }
    if resp.dragged() {
        let d = resp.drag_delta();
        cam.center[0] -= f64::from(d.x) / cam.scale;
        cam.center[1] += f64::from(d.y) / cam.scale;
        st.flight = None;
    }
    if let Some(hover) = resp.hover_pos() {
        let (scroll, pinch) = ui.input(|i| (i.smooth_scroll_delta.y, i.zoom_delta()));
        let mut factor = f64::from(pinch) * (f64::from(scroll) / 300.0).exp();
        if resp.double_clicked() {
            factor *= 2.5;
        }
        if (factor - 1.0).abs() > 1e-4 {
            let before = cam.to_world(hover);
            cam.scale = (cam.scale * factor).clamp(MIN_SCALE, MAX_SCALE);
            let after = cam.to_world(hover);
            cam.center[0] += before[0] - after[0];
            cam.center[1] += before[1] - after[1];
            st.flight = None;
        }
    }
    // Smooth camera flights (locate, search, fit).
    if let Some((tc, ts)) = st.flight {
        let k = 0.18;
        cam.center[0] += (tc[0] - cam.center[0]) * k;
        cam.center[1] += (tc[1] - cam.center[1]) * k;
        cam.scale *= (ts / cam.scale).powf(k);
        let close = ((tc[0] - cam.center[0]).abs() * cam.scale) < 0.5 && ((tc[1] - cam.center[1]).abs() * cam.scale) < 0.5 && (ts / cam.scale - 1.0).abs() < 0.002;
        if close {
            cam.center = tc;
            cam.scale = ts;
            st.flight = None;
        }
        ui.ctx().request_repaint();
    }
    st.center = cam.center;
    st.scale = cam.scale;

    // Paint: space, the galaxy, a fine grid when close in, then the overlays.
    let p = ui.painter_at(rect);
    let radius = CornerRadius::same(16);
    p.rect_filled(rect, radius, SPACE);
    if let Some(tex) = &st.texture {
        let a = cam.to_world(rect.min);
        let b = cam.to_world(rect.max);
        let u = |x: f64| ((x - GX.0) / (GX.1 - GX.0)) as f32;
        let v = |z: f64| ((GZ.1 - z) / (GZ.1 - GZ.0)) as f32;
        let uv = Rect::from_min_max(pos2(u(a[0]), v(a[1])), pos2(u(b[0]), v(b[1])));
        p.add(egui::epaint::RectShape::filled(rect, radius, Color32::WHITE).with_texture(tex.id(), uv));
    }
    grid(&p, &cam);

    let dot = (cam.scale * 4.0).clamp(1.6, 4.0) as f32;
    let visible = rect.intersect(ui.clip_rect());
    let pointer = resp.interact_pointer_pos().or_else(|| resp.hover_pos());
    let mut markers = Vec::new();
    if st.show_route {
        // Travel path: faint orange trail.
        let mut last: Option<Pos2> = None;
        for j in &gs.history.jumps {
            let Some(pp) = j.pos else { continue };
            let s = cam.to_screen([pp[0], pp[2]]);
            if let Some(l) = last
                && (rect.contains(l) || rect.contains(s))
                && l.distance(s) > 0.5
            {
                p.line_segment([l, s], Stroke::new(1.2, pal::accent().gamma_multiply(0.45)));
            }
            last = Some(s);
        }
    }
    let mut nearest_visit = None;
    let mut nearest_distance = HIT_RADIUS;
    let width = 2f64.powf((28.0 / cam.scale).log2().ceil());
    let mut counts = std::collections::HashMap::<_, u32>::new();
    for v in gs.history.visits_for_display() {
        if let Some(pp) = v.pos {
            let s = cam.to_screen([pp[0], pp[2]]);
            if st.density && visible.expand(56.0).contains(s) && pp.iter().all(|n| n.is_finite()) {
                *counts.entry(cell(pp, width)).or_default() += 1;
            }
            if visible.expand(dot).contains(s) {
                p.circle_filled(s, dot, Color32::from_rgb(120, 200, 255).gamma_multiply(0.85));
                if let Some(at) = pointer {
                    let distance = s.distance(at);
                    if distance <= nearest_distance {
                        nearest_distance = distance;
                        nearest_visit = Some((v, pp, s));
                    }
                }
            }
        }
    }
    if st.density {
        for ((x, z), count) in counts {
            let corner = cam.to_screen([f64::from(x) * width, f64::from(z + 1) * width]);
            let tile = Rect::from_min_size(corner, Vec2::splat((width * cam.scale) as f32)).shrink(1.0);
            let alpha = 32 + 22 * count.ilog2().min(7) as u8;
            p.rect_filled(tile, 2.0, Color32::from_rgba_unmultiplied(0, 210, 180, alpha));
            if count > 1 {
                p.text(tile.center(), egui::Align2::CENTER_CENTER, count, FontId::proportional(11.0), Color32::WHITE);
            }
        }
    }
    // The nearest travel dot is the only one that can win hit testing.
    if let Some((v, [x, y, z], center)) = nearest_visit {
        markers.push(ScreenMarker { center, pick: picks.len() });
        picks.push(Pick { name: v.name.clone(), detail: String::new(), pos: [x, z], y: Some(y), kind: PickKind::Visited { visits: v.visits, last: v.last } });
    }
    // The active route: dashed cyan line with stop markers, the next stop highlighted.
    if !route_picks.is_empty() {
        let mut prev = here.map(|h| cam.to_screen(h));
        for (n, &pick) in route_picks.iter().enumerate() {
            let s = cam.to_screen(picks[pick].pos);
            if let Some(a) = prev {
                p.extend(egui::Shape::dashed_line(&[a, s], Stroke::new(2.0, pal::cyan()), 6.0, 4.0));
            }
            let r = if n == 0 { 5.5 } else { 4.0 };
            p.circle(s, r, if n == 0 { pal::cyan() } else { SPACE }, Stroke::new(2.0, pal::cyan()));
            markers.push(ScreenMarker { center: s, pick });
            prev = Some(s);
        }
    }
    // Declutter: the blue dot keeps its place, pins step aside, labels never overlap.
    let mut spots: Vec<Pos2> = Vec::new();
    let mut labels: Vec<Rect> = Vec::new();
    let here_s = here.map(|h| cam.to_screen(h));
    if let Some(h) = here_s {
        spots.push(h);
        labels.push(Rect::from_center_size(h, Vec2::splat(22.0)));
    }
    let mut pins = Vec::new();
    for (pick, color, name) in &carriers {
        pins.push((*pick, icon::ANCHOR, *color, name.as_str()));
    }
    if let Some(&pick) = route_picks.last() {
        pins.push((pick, icon::FLAG_CHECKERED, pal::teal(), picks[pick].name.as_str()));
    }
    let mut drawn = Vec::new();
    for (pick, glyph, color, name) in pins {
        let s = cam.to_screen(picks[pick].pos);
        let at = pin_center(s, &spots, None).unwrap_or(s);
        spots.push(at);
        if at != s {
            p.line_segment([s, at], Stroke::new(1.0, Color32::from_white_alpha(90)));
        }
        drawn.push((at, glyph, color, name, pick));
    }
    let (ship_markers, has_overflow) = place_ship_pins(&cam, visible, &picks, &ships, &mut spots);
    for ScreenMarker { center, pick } in ship_markers {
        let origin = cam.to_screen(picks[pick].pos);
        if center != origin {
            p.line_segment([origin, center], Stroke::new(1.0, Color32::from_white_alpha(90)));
        }
        drawn.push((center, icon::ROCKET, pal::purple(), picks[pick].name.as_str(), pick));
    }
    for pick in landmarks {
        let s = cam.to_screen(picks[pick].pos);
        if rect.expand(60.0).contains(s) {
            let d = 5.0;
            p.add(egui::Shape::convex_polygon(vec![s + vec2(0.0, -d), s + vec2(d, 0.0), s + vec2(0.0, d), s + vec2(-d, 0.0)], pal::gold(), Stroke::new(1.0, Color32::from_black_alpha(120))));
            markers.push(ScreenMarker { center: s, pick });
            if st.show_labels {
                label(&p, &mut labels, s + vec2(0.0, 9.0), &picks[pick].name, Color32::from_rgb(255, 216, 128));
            }
        }
    }
    for (at, glyph, color, name, pick) in drawn {
        pin(&p, at, glyph, color);
        markers.push(ScreenMarker { center: at, pick });
        if st.show_labels {
            label(&p, &mut labels, at + vec2(0.0, 16.0), name, Color32::WHITE);
        }
    }
    if let Some((h, pick)) = here_s.zip(here_pick) {
        you_are_here(&p, h);
        markers.push(ScreenMarker { center: h, pick });
    }

    let hovered = pointer.and_then(|at| nearest(&markers, visible, at));
    if let Some(marker) = hovered
        && !resp.dragged()
    {
        p.circle_stroke(marker.center, HIT_RADIUS, Stroke::new(2.0, Color32::WHITE));
        tooltip(&p, marker.center, &picks[marker.pick], here_xyz);
    }
    if resp.clicked() && resp.interact_pointer_pos().is_some() {
        st.selected = hovered.map(|marker| picks[marker.pick].clone());
    }

    // Floating controls (glass): search on the left, map controls on the right, scale bottom-left.
    let mut ui_over = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink(14.0)).layout(egui::Layout::top_down(egui::Align::Min)));
    let ui2 = &mut ui_over;
    let stacked = rect.width() < 594.0;
    let mut controls = |ui: &mut Ui| {
        if let Some(target) = search_box(ui, st, gs, &picks) {
            st.selected = Some(target.clone());
            st.flight = Some((target.pos, st.scale.max(0.6)));
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min).with_main_wrap(true), |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            if round_button(ui, icon::STACK, "Layers", Some(st.show_layers)).clicked() {
                st.show_layers = !st.show_layers;
            }
            if round_button(ui, icon::CORNERS_OUT, "Show all your travels", None).clicked() {
                let pts = travel_points(gs, &picks);
                if let Some(f) = fit(&pts, rect) {
                    st.flight = Some(f);
                }
            }
            if round_button(ui, icon::GLOBE_HEMISPHERE_WEST, "Whole galaxy", None).clicked() {
                st.flight = fit(&[[GX.0 + 6000.0, GZ.0 + 4000.0], [GX.1 - 6000.0, GZ.1 - 4000.0]], rect);
            }
            if let Some(h) = here
                && round_button(ui, icon::NAVIGATION_ARROW, "Where you are", None).clicked()
            {
                st.flight = Some((h, st.scale.max(1.0)));
            }
            if round_button(ui, icon::MINUS, "Zoom out", None).clicked() {
                st.flight = Some((st.center, (st.scale / 2.0).max(MIN_SCALE)));
            }
            if round_button(ui, icon::PLUS, "Zoom in", None).clicked() {
                st.flight = Some((st.center, (st.scale * 2.0).min(MAX_SCALE)));
            }
        });
    };
    if stacked { controls(ui2); } else { ui2.horizontal(|ui| controls(ui)); }
    if st.show_layers {
        ui2.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
            let height = (rect.bottom() - ui.cursor().top() - 36.0).max(60.0);
            glass_panel(ui, 230.0, |ui| {
                egui::ScrollArea::vertical().id_salt("map-layers").max_height(height).show(ui, |ui| {
                    ui.label(egui::RichText::new("Show on the map").font(display(size::FOOTNOTE)).color(pal::dim()));
                    crate::widgets::toggle(ui, &mut st.show_route, "Travels and route");
                    crate::widgets::toggle(ui, &mut st.density, "Visit density");
                    if st.density {
                        ui.small(format!("Distinct journal systems per {width} ly square, all heights. Brighter cells have more visits to different systems. Empty areas are unknown."));
                    }
                    crate::widgets::toggle(ui, &mut st.show_assets, "Carrier and ships");
                    crate::widgets::toggle(ui, &mut st.show_landmarks, "Landmarks");
                    crate::widgets::toggle(ui, &mut st.show_labels, "Names");
                });
            });
        });
    }
    scale_bar(&p, &cam);
    legend(&p, rect, gs, st);
    if here_xyz.is_none() {
        p.text(rect.right_bottom() - vec2(20.0, 45.0), Align2::RIGHT_BOTTOM, "Current coordinates unknown", display(size::CAPTION), Color32::LIGHT_GRAY);
    }
    if resp.has_focus() {
        p.rect_stroke(visible, radius, Stroke::new(2.0, pal::accent()), egui::StrokeKind::Inside);
    }

    let ship_picker = if has_overflow { ships.as_slice() } else { &[] };
    if let Some(pick) = overflow_ships(ui, visible, &picks, ship_picker, &mut st.overflow_page) {
        st.selected = Some(picks[pick].clone());
    }

    let mut pane = ui.new_child(egui::UiBuilder::new().max_rect(detail).layout(egui::Layout::top_down(egui::Align::Min)));
    pane.set_clip_rect(detail.intersect(ui.clip_rect()));
    ui.painter().rect_filled(detail, 14.0, pal::card());
    let key = st.selected.as_ref().map(|p| (&p.name, &p.detail));
    let scroll = egui::ScrollArea::vertical().id_salt(("map-inspector", key)).auto_shrink([false, false]);
    scroll.show(&mut pane, |ui| {
        egui::Frame::new().inner_margin(10).show(ui, |ui| {
            ui.set_width(ui.available_width());
            if let Some(sel) = st.selected.clone() {
                ui.horizontal_wrapped(|ui| {
                    if widgets::icon_button(ui, icon::X, "Close map selection").clicked() {
                        st.selected = None;
                        resp.request_focus();
                    }
                    ui.label(egui::RichText::new(&sel.name).font(display(size::HEADLINE)).color(pal::text()));
                });
                let mut lines = Vec::new();
                match &sel.kind {
                    PickKind::Visited { visits, last } => lines.push(format!("{} visit{} · last {}", visits, if *visits == 1 { "" } else { "s" }, last.to_local_string("%d %b %Y"))),
                    _ if !sel.detail.is_empty() => lines.push(sel.detail.clone()),
                    _ => {}
                }
                if sel.kind != PickKind::Here {
                    lines.push(sel.distance_from(here_xyz).map_or_else(|| "Distance from you unknown".into(), |d| format!("{d:.1} ly from you")));
                }
                for l in lines {
                    ui.label(egui::RichText::new(l).size(size::FOOTNOTE).color(pal::dim()));
                }
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    if crate::widgets::button(ui, &format!("{} Copy name", icon::COPY)).clicked() {
                        ui.ctx().copy_text(sel.name.clone());
                    }
                    if let Some(system) = sel.destination()
                        && crate::widgets::primary_button(ui, "Plot route").clicked()
                    {
                        action = Some(MapAction::PlotTo(system.to_owned()));
                    }
                });

                ui.separator();
            }
            if let Some(next) = route.first() {
                let distance = here_xyz.zip(next.pos).map(|(a,b)| nexus_model::location::distance(a,b));
                fieldwork::leg(ui, crate::station::departure(gs).unwrap_or("Unknown"), &next.system, distance);
                ui.separator();
                if let Some(plot) = &gs.route_record && !gs.route_remaining().is_empty() {
                    let status = plot_status(&plot.route, crate::station::departure(gs).unwrap_or_default(), gs.location.system_address);
                    ui.colored_label(if status.starts_with("Off-route") { pal::accent() } else { pal::dim() }, status);
                }
                fieldwork::heading(ui, "Itinerary", crate::presentation::Evidence {
                    source: format!("{} waypoints · {}", route.len(), crate::tours::jump_label(&route)),
                    observed_at: None,
                });
                fieldwork::rows(ui, "map-stops", route.len(), 32.0, |ui, i| {
                    let w = &route[i];
                    let Some([x,y,z]) = w.pos else {
                        ui.label(format!("{}   {} · position unknown", i+1, w.system));
                        return;
                    };
                    let mark = if i == 0 { icon::NAVIGATION_ARROW } else if i+1 == route.len() { icon::FLAG_CHECKERED } else { icon::CIRCLE };
                    let label = format!("{mark}   {}   {}", i+1, w.system);
                    let active = st.selected.as_ref().is_some_and(|s| s.kind == PickKind::Route(i) && s.name == w.system);
                    if ui.push_id(("waypoint", i, &w.system), |ui| ui.selectable_label(active, label)).inner.clicked() {
                        st.selected = Some(Pick { name: w.system.clone(), detail: format!("Route stop {}", i+1), pos: [x,z], y: Some(y), kind: PickKind::Route(i) });
                        st.flight = Some(([x,z], st.scale.max(0.6)));
                    }
                });
            } else {
                fieldwork::facts(ui, &[("Current system", crate::station::departure(gs).unwrap_or("Unknown").to_owned(), pal::text()),
                    ("Itinerary", "No active route".into(), pal::dim())]);
            }
            if st.show_landmarks {
                ui.separator();
                fieldwork::heading(ui, "Landmarks", crate::presentation::Evidence { source: "EDSM".into(), observed_at: None });
                for (name, xyz) in LANDMARKS {
                    if ui.selectable_label(st.selected.as_ref().is_some_and(|p| p.name == *name), *name).clicked() {
                        let target = landmark(name, *xyz);
                        st.flight = Some((target.pos, st.scale.max(0.6)));
                        st.selected = Some(target);
                    }
                }
            }
        });
    });
    ui.advance_cursor_after_rect(detail);
    action
}

/// Camera that fits `pts` into `rect` with a margin.
fn fit(pts: &[[f64; 2]], rect: Rect) -> Option<([f64; 2], f64)> {
    let first = pts.first()?;
    let (mut x0, mut x1, mut z0, mut z1) = (first[0], first[0], first[1], first[1]);
    for p in pts {
        x0 = x0.min(p[0]);
        x1 = x1.max(p[0]);
        z0 = z0.min(p[1]);
        z1 = z1.max(p[1]);
    }
    let w = (x1 - x0).max(60.0);
    let h = (z1 - z0).max(60.0);
    let s = (f64::from(rect.width() - 160.0) / w).min(f64::from(rect.height() - 160.0) / h).clamp(MIN_SCALE, MAX_SCALE);
    Some(([(x0 + x1) / 2.0, (z0 + z1) / 2.0], s))
}

fn travel_points(gs: &GameState, picks: &[Pick]) -> Vec<[f64; 2]> {
    gs.history.visits_for_display().filter_map(|visit| visit.pos.map(|p| [p[0], p[2]]))
        .chain(picks.iter().filter(|pick| !matches!(pick.kind, PickKind::Landmark | PickKind::Visited { .. })).map(|pick| pick.pos))
        .collect()
}

fn landmark(name: &str, [x, y, z]: [f64; 3]) -> Pick {
    Pick { name: name.into(), detail: String::new(), pos: [x, z], y: Some(y), kind: PickKind::Landmark }
}

fn pin_center(center: Pos2, occupied: &[Pos2], bounds: Option<Rect>) -> Option<Pos2> {
    let direction = if bounds.is_some_and(|r| center.x > r.center().x) { -1.0 } else { 1.0 };
    (0..=8)
        .map(|step| center + vec2(direction * 26.0 * step as f32, 0.0))
        .find(|&at| bounds.is_none_or(|r| r.contains(at)) && occupied.iter().all(|other| other.distance(at) >= 24.0))
}

fn place_ship_pins(cam: &Camera, visible: Rect, picks: &[Pick], ships: &[usize], occupied: &mut Vec<Pos2>) -> (Vec<ScreenMarker>, bool) {
    let mut markers = Vec::new();
    let mut overflow = false;
    let bounds = visible.shrink(HIT_RADIUS);
    for &pick in ships {
        let origin = cam.to_screen(picks[pick].pos);
        if visible.contains(origin) {
            if let Some(center) = pin_center(origin, occupied, Some(bounds)) {
                occupied.push(center);
                markers.push(ScreenMarker { center, pick });
            } else {
                overflow = true;
            }
        }
    }
    (markers, overflow)
}

const SHIPS_PER_PAGE: usize = 6;

fn ship_picker_page(ships: &[usize], page: usize) -> &[usize] {
    ships.chunks(SHIPS_PER_PAGE).nth(page).unwrap_or_default()
}

fn overflow_ships(ui: &Ui, visible: Rect, picks: &[Pick], ships: &[usize], open_page: &mut Option<usize>) -> Option<usize> {
    if ships.is_empty() {
        *open_page = None;
        return None;
    }
    let mut chosen = None;
    egui::Area::new(ui.id().with("map-ship-overflow"))
        .fixed_pos(visible.right_bottom() - vec2(14.0, 42.0))
        .pivot(egui::Align2::RIGHT_BOTTOM)
        .order(egui::Order::Foreground)
        .show(ui.ctx(), |ui| {
            if widgets::button(ui, &format!("Stored ships ({})", ships.len())).clicked() {
                *open_page = if open_page.is_some() { None } else { Some(0) };
            }
            if let Some(page) = open_page {
                glass_panel(ui, 330.0, |ui| {
                    let pages = ships.len().div_ceil(SHIPS_PER_PAGE);
                    *page = (*page).min(pages - 1);
                    for &pick in ship_picker_page(ships, *page) {
                        let ship = &picks[pick];
                        let name = format!("{} · {}", ship.name, ship.detail);
                        let button = egui::Button::new(&name).truncate();
                        if ui.push_id(pick, |ui| ui.add_sized([ui.available_width(), 28.0], button)).inner.on_hover_text(&name).clicked() {
                            chosen = Some(pick);
                        }
                    }
                    if pages > 1 {
                        ui.horizontal(|ui| {
                            if ui.add_enabled(*page > 0, egui::Button::new("Previous ships")).clicked() {
                                *page -= 1;
                            }
                            ui.label(format!("{}/{}", *page + 1, pages));
                            if ui.add_enabled(*page + 1 < pages, egui::Button::new("Next ships")).clicked() {
                                *page += 1;
                            }
                        });
                    }
                });
            }
        });
    if chosen.is_some() {
        *open_page = None;
    }
    chosen
}

fn nearest(markers: &[ScreenMarker], visible: Rect, at: Pos2) -> Option<&ScreenMarker> {
    if !visible.contains(at) {
        return None;
    }
    // At coincident centres prefer the last-painted marker.
    markers.iter().rev()
        .filter_map(|marker| {
            let distance = marker.center.distance(at);
            (distance <= HIT_RADIUS).then_some((distance, marker))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, marker)| marker)
}

/// Faint grid at 1 / 10 / 100 / 1000 ly steps once the galaxy image runs out of detail.
fn grid(p: &egui::Painter, cam: &Camera) {
    if cam.scale < 0.02 {
        return;
    }
    // Pick a step that is 60–600 points on screen.
    let mut step = 1.0;
    while step * cam.scale < 70.0 {
        step *= 10.0;
    }
    let a = cam.to_world(cam.rect.min);
    let b = cam.to_world(cam.rect.max);
    let alpha = ((cam.scale - 0.02) / 0.2).clamp(0.0, 1.0) as f32;
    let stroke = Stroke::new(1.0, Color32::from_white_alpha((10.0 * alpha) as u8));
    let mut x = (a[0] / step).floor() * step;
    while x <= b[0] {
        let sx = cam.to_screen([x, 0.0]).x;
        p.vline(sx, cam.rect.y_range(), stroke);
        x += step;
    }
    let mut z = (b[1] / step).floor() * step;
    while z <= a[1] {
        let sy = cam.to_screen([0.0, z]).y;
        p.hline(cam.rect.x_range(), sy, stroke);
        z += step;
    }
}

/// The blue "you are here" dot with a white ring and a soft halo (static: no idle repaints).
fn you_are_here(p: &egui::Painter, s: Pos2) {
    p.circle_filled(s, 18.0, pal::blue().gamma_multiply(0.16));
    p.circle_filled(s + vec2(0.0, 1.0), 9.0, Color32::from_black_alpha(80));
    p.circle_filled(s, 8.5, Color32::WHITE);
    p.circle_filled(s, 6.5, pal::blue());
}

/// A map pin: a coloured disc with a white rim and a glyph.
fn pin(p: &egui::Painter, s: Pos2, glyph: &str, color: Color32) {
    p.circle_filled(s + vec2(0.0, 1.5), 12.0, Color32::from_black_alpha(90));
    p.circle_filled(s, 12.0, color);
    p.circle_stroke(s, 12.0, Stroke::new(1.5, Color32::WHITE));
    p.text(s, Align2::CENTER_CENTER, glyph, FontId::proportional(13.0), Color32::WHITE);
}

/// A map label on a dark pill, skipped when it would overlap one already placed.
fn label(p: &egui::Painter, placed: &mut Vec<Rect>, top: Pos2, text: &str, color: Color32) {
    let g = p.layout_no_wrap(text.to_owned(), display(size::CAPTION), color);
    let r = Rect::from_center_size(top + vec2(0.0, g.size().y / 2.0), g.size() + vec2(10.0, 4.0));
    if placed.iter().any(|q| q.expand(2.0).intersects(r)) {
        return;
    }
    placed.push(r);
    p.rect_filled(r, CornerRadius::same(255), Color32::from_black_alpha(160));
    p.galley(r.min + vec2(5.0, 2.0), g, color);
}

fn tooltip(p: &egui::Painter, s: Pos2, pick: &Pick, here: Option<[f64; 3]>) {
    let mut sub = match &pick.kind {
        PickKind::Visited { visits, last } => format!("{} visit{} · {}", visits, if *visits == 1 { "" } else { "s" }, last.to_local_string("%d %b %Y")),
        PickKind::Landmark => "Landmark".into(),
        _ => pick.detail.clone(),
    };
    if pick.kind != PickKind::Here {
        let distance = pick.distance_from(here).map_or_else(|| "Distance unknown".into(), |d| format!("{d:.1} ly away"));
        sub = if sub.is_empty() { distance } else { format!("{sub} · {distance}") };
    }
    let clip = p.clip_rect().shrink(5.0);
    let width = (clip.width() - 24.0).max(64.0);
    let title = p.layout(pick.name.clone(), display(size::CALLOUT), Color32::WHITE, width);
    let detail = p.layout(sub, FontId::proportional(size::CAPTION), Color32::LIGHT_GRAY, width);
    let w = title.size().x.max(detail.size().x) + 24.0;
    let h = title.size().y + detail.size().y + 16.0;
    let origin = (s + vec2(14.0, -h - 10.0)).min(clip.max - vec2(w,h)).max(clip.min);
    let r = Rect::from_min_size(origin, vec2(w,h));
    p.add(egui::Shadow { offset: [0, 6], blur: 18, spread: 0, color: Color32::from_black_alpha(120) }.as_shape(r, CornerRadius::same(10)));
    p.rect_filled(r, CornerRadius::same(10), Color32::from_rgb(48, 48, 52));
    p.rect_stroke(r, CornerRadius::same(10), Stroke::new(1.0, Color32::from_white_alpha(20)), egui::StrokeKind::Inside);
    let th = title.size().y;
    p.galley(r.min + vec2(12.0, 8.0), title, pal::text());
    p.galley(r.min + vec2(12.0, 8.0 + th), detail, pal::dim());
}

/// Distance scale, bottom right, Apple Maps style.
fn scale_bar(p: &egui::Painter, cam: &Camera) {
    let target = 110.0 / cam.scale;
    let pow = 10f64.powf(target.log10().floor());
    let step = [1.0, 2.0, 5.0].iter().map(|m| m * pow).rfind(|s| *s <= target).unwrap_or(pow);
    let w = (step * cam.scale) as f32;
    let y = cam.rect.bottom() - 22.0;
    let x1 = cam.rect.right() - 20.0;
    let x0 = x1 - w;
    let s = Stroke::new(2.0, Color32::from_white_alpha(200));
    p.line_segment([pos2(x0, y), pos2(x1, y)], s);
    p.line_segment([pos2(x0, y - 4.0), pos2(x0, y + 1.0)], s);
    p.line_segment([pos2(x1, y - 4.0), pos2(x1, y + 1.0)], s);
    let text = if step >= 1000.0 { format!("{} ly", nexus_data::names::group_digits(step as i64)) } else { format!("{step} ly") };
    p.text(pos2(x1, y - 7.0), Align2::RIGHT_BOTTOM, text, display(size::CAPTION), Color32::from_white_alpha(220));
}

/// Counts in the corner: systems visited and distance flown.
fn legend(p: &egui::Painter, rect: Rect, gs: &GameState, st: &MapUi) {
    if st.selected.is_some() {
        return;
    }
    let text = format!("{} systems visited · {} ly travelled", gs.history.visited_count(), nexus_data::names::group_digits(gs.history.total_distance_ly as i64));
    let g = p.layout_no_wrap(text, FontId::proportional(size::CAPTION), Color32::LIGHT_GRAY);
    let r = Rect::from_min_size(pos2(rect.left() + 14.0, rect.bottom() - 14.0 - g.size().y - 10.0), g.size() + vec2(20.0, 10.0));
    p.rect_filled(r, CornerRadius::same(255), Color32::from_black_alpha(140));
    p.galley(r.min + vec2(10.0, 5.0), g, pal::dim());
}

fn round_button(ui: &mut Ui, glyph: &str, tip: &str, selected: Option<bool>) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::click());
    resp.widget_info(|| match selected {
        Some(selected) => egui::WidgetInfo::selected(egui::WidgetType::Checkbox, ui.is_enabled(), selected, tip),
        None => egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), tip),
    });
    let p = ui.painter();
    p.add(egui::Shadow { offset: [0, 4], blur: 14, spread: 0, color: Color32::from_black_alpha(110) }.as_shape(rect, CornerRadius::same(18)));
    p.rect_filled(rect, CornerRadius::same(18), if resp.hovered() || selected == Some(true) { Color32::from_rgb(64, 64, 68) } else { Color32::from_rgb(44, 44, 48) });
    let border = if resp.has_focus() { Stroke::new(2.0, pal::accent()) } else { Stroke::new(1.0, Color32::from_white_alpha(22)) };
    p.rect_stroke(rect, CornerRadius::same(18), border, egui::StrokeKind::Inside);
    p.text(rect.center(), Align2::CENTER_CENTER, glyph, FontId::proportional(17.0), Color32::WHITE);
    resp.on_hover_text(tip)
}

/// A floating glass panel of the given width.
fn glass_panel(ui: &mut Ui, width: f32, add: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .fill(pal::card_hi())
        .stroke(Stroke::new(1.0, Color32::from_white_alpha(22)))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(egui::Margin::same(14))
        .shadow(egui::Shadow { offset: [0, 8], blur: 24, spread: 0, color: Color32::from_black_alpha(120) })
        .show(ui, |ui| {
            ui.set_width(width - 28.0);
            ui.with_layout(egui::Layout::top_down(egui::Align::Min), add);
        });
}

/// Search field over the map: type part of a visited system, landmark, ship or carrier name.
fn search_box(ui: &mut Ui, st: &mut MapUi, gs: &GameState, picks: &[Pick]) -> Option<Pick> {
    let mut chosen = None;
    let out = egui::Frame::new()
        .fill(pal::card_hi())
        .stroke(Stroke::new(1.0, Color32::from_white_alpha(22)))
        .corner_radius(CornerRadius::same(18))
        .inner_margin(egui::Margin { left: 12, right: 12, top: 0, bottom: 0 })
        .shadow(egui::Shadow { offset: [0, 4], blur: 14, spread: 0, color: Color32::from_black_alpha(110) })
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(icon::MAGNIFYING_GLASS).size(15.0).color(pal::dim()));
                let response = ui.add_sized([(ui.available_width() - 30.0).clamp(110.0, 220.0), 36.0], egui::TextEdit::singleline(&mut st.search).frame(egui::Frame::new()).hint_text("Search your galaxy").vertical_align(egui::Align::Center));
                if response.has_focus() {
                    ui.painter().rect_stroke(response.rect, 4.0, Stroke::new(1.0, pal::accent()), egui::StrokeKind::Inside);
                }
                response
            })
            .inner
        });
    let q = st.search.trim().to_lowercase();
    if q.len() < 2 {
        return None;
    }
    let mut hits: Vec<Pick> = gs
        .history
        .visits_for_display()
        .filter(|v| v.name.to_lowercase().contains(&q))
        .filter_map(|v| v.pos.map(|[x, y, z]| Pick { name: v.name.clone(), detail: String::new(), pos: [x, z], y: Some(y), kind: PickKind::Visited { visits: v.visits, last: v.last } }))
        .chain(LANDMARKS.iter().filter(|(n, _)| n.to_lowercase().contains(&q)).map(|(n, xyz)| landmark(n, *xyz)))
        .chain(picks.iter().filter(|p| matches!(p.kind, PickKind::Carrier(_) | PickKind::Ship(_) | PickKind::Route(_)) && p.name.to_lowercase().contains(&q)).cloned())
        .collect();
    hits.sort_by_key(|h| (!h.name.to_lowercase().starts_with(&q), h.name.len()));
    hits.truncate(6);
    if out.inner.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter))
        && let Some(hit) = hits.first()
    {
        st.search.clear();
        return Some(hit.clone());
    }
    let below = out.response.rect;
    egui::Area::new(ui.id().with("map-search"))
        .fixed_pos(below.left_bottom() + vec2(0.0, 6.0))
        .order(egui::Order::Foreground)
        .show(ui.ctx(), |ui| {
            glass_panel(ui, below.width().max(280.0), |ui| {
                if hits.is_empty() {
                    ui.label(egui::RichText::new("No matching places").color(pal::dim()));
                }
                for h in &hits {
                    let r = ui.add(egui::Button::new(egui::RichText::new(&h.name).color(pal::text())).frame(false));
                    if r.clicked() {
                        chosen = Some(h.clone());
                    }
                }
            });
        });
    if chosen.is_some() {
        st.search.clear();
    }
    chosen
}

/// Starts painting the galaxy on a worker thread the first time, then uploads it as a texture.
fn ensure_galaxy(ctx: &egui::Context, st: &mut MapUi) {
    if st.texture.is_some() {
        return;
    }
    if let Some(img) = st.image.lock().take() {
        st.texture = Some(ctx.load_texture("galaxy", img, egui::TextureOptions::LINEAR));
        return;
    }
    if !st.painting {
        st.painting = true;
        let slot = st.image.clone();
        let ctx = ctx.clone();
        let _ = std::thread::Builder::new().name("galaxy-paint".into()).spawn(move || {
            *slot.lock() = Some(galaxy_image());
            ctx.request_repaint();
        });
    }
}

/// Hash-based value noise in [0, 1].
fn noise(x: f64, y: f64) -> f64 {
    fn h(i: i64, j: i64) -> f64 {
        let mut n = (i.wrapping_mul(374_761_393) ^ j.wrapping_mul(668_265_263)) as u64;
        n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
        ((n ^ (n >> 16)) & 0xffff) as f64 / 65535.0
    }
    let (xi, yi) = (x.floor() as i64, y.floor() as i64);
    let (xf, yf) = (x - x.floor(), y - y.floor());
    let s = |t: f64| t * t * (3.0 - 2.0 * t);
    let (u, v) = (s(xf), s(yf));
    let a = h(xi, yi) + (h(xi + 1, yi) - h(xi, yi)) * u;
    let b = h(xi, yi + 1) + (h(xi + 1, yi + 1) - h(xi, yi + 1)) * u;
    a + (b - a) * v
}

fn fbm(x: f64, y: f64) -> f64 {
    let mut sum = 0.0;
    let mut amp = 0.5;
    let mut f = 1.0;
    for _ in 0..4 {
        sum += amp * noise(x * f, y * f);
        f *= 2.03;
        amp *= 0.5;
    }
    sum
}

/// A barred spiral matching Elite's galaxy: the core at Sagittarius A*, Sol near the rim, Colonia
/// and Beagle Point where they belong.
fn galaxy_image() -> egui::ColorImage {
    let mut px = vec![Color32::TRANSPARENT; TEX * TEX];
    let bar_angle: f64 = 0.45;
    let (bs, bc) = bar_angle.sin_cos();
    let pitch: f64 = 12.5f64.to_radians();
    let k = 1.0 / pitch.tan();
    for j in 0..TEX {
        let z = GZ.1 - (j as f64 + 0.5) / TEX as f64 * (GZ.1 - GZ.0);
        for i in 0..TEX {
            let x = GX.0 + (i as f64 + 0.5) / TEX as f64 * (GX.1 - GX.0);
            let (dx, dz) = (x - CORE.0, z - CORE.1);
            let r = (dx * dx + dz * dz).sqrt().max(1.0);
            let theta = dz.atan2(dx);
            // Bulge and bar.
            let bulge = (-(r / 2600.0).powf(1.5)).exp();
            let (u, v) = (dx * bc + dz * bs, -dx * bs + dz * bc);
            let bar = (-(u / 8200.0).powi(2) - (v / 2300.0).powi(2)).exp();
            // Logarithmic spiral arms: two major, two minor.
            let phase = theta - k * (r / 4000.0).ln();
            let major = (0.5 + 0.5 * (2.0 * phase).cos()).powi(5);
            let minor = (0.5 + 0.5 * (2.0 * phase + std::f64::consts::FRAC_PI_2).cos()).powi(7) * 0.55;
            let arms = (major + minor) * (((r - 5000.0) / 4000.0).clamp(0.0, 1.0));
            // Dust lane on the inside edge of each major arm.
            let dust = (0.5 + 0.5 * (2.0 * (phase + 0.32)).cos()).powi(9) * ((r - 4000.0) / 6000.0).clamp(0.0, 1.0);
            let disk = (-r / 13_500.0).exp() * (1.0 - ((r - 40_000.0) / 7000.0).clamp(0.0, 1.0));
            let n = fbm(x / 2600.0, z / 2600.0);
            let clumps = fbm(x / 900.0 + 31.0, z / 900.0 - 17.0);
            let arm_light = disk * (0.20 + 1.05 * arms * (0.55 + 0.9 * clumps)) * (0.75 + 0.5 * n) * (1.0 - 0.55 * dust);
            let core_light = bulge * 1.25 + bar * 0.7;
            let total = (arm_light * 1.6 + core_light).min(1.4);
            if total < 0.004 {
                continue;
            }
            // Warm core, blue-white arms, a touch of pink star-forming regions in the arms.
            let warm = (core_light / (core_light + arm_light + 1e-6)).clamp(0.0, 1.0);
            let pink = ((clumps - 0.62) * 6.0).clamp(0.0, 1.0) * arms * 0.6;
            let (cr, cg, cb) = (
                170.0 * (1.0 - warm) + 255.0 * warm,
                190.0 * (1.0 - warm) + 222.0 * warm,
                255.0 * (1.0 - warm) + 170.0 * warm,
            );
            let (cr, cg, cb) = (cr + (255.0 - cr) * pink, cg * (1.0 - 0.35 * pink), cb * (1.0 - 0.15 * pink));
            let a = (total.powf(0.8) * 255.0).clamp(0.0, 255.0);
            px[j * TEX + i] = Color32::from_rgba_unmultiplied(cr as u8, cg as u8, cb as u8, a as u8);
        }
    }
    // A sprinkle of bright stars across the disc.
    let mut seed: u64 = 0x9e37_79b9_7f4a_7c15;
    for _ in 0..9000 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let i = (seed % TEX as u64) as usize;
        let j = ((seed >> 20) % TEX as u64) as usize;
        let cur = px[j * TEX + i];
        if cur.a() > 20 {
            let b = (cur.a() as f32 / 255.0 * 1.6).min(1.0);
            px[j * TEX + i] = Color32::from_rgba_unmultiplied(255, 255, 255, (200.0 * b + 55.0) as u8);
        }
    }
    egui::ColorImage::new([TEX, TEX], px)
}
