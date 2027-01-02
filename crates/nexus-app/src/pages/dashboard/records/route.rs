//! Dashboard route evidence. The active plan never changes the game's plotted route.
use super::*;
use crate::core::SnapshotStatus;
use crate::pages::navigation::{self as nav, PlannedRoute, Waypoint};
use egui::StrokeKind;
use nexus_journal::companion::RouteHop;
use system::line_at;
mod scouting;

const UNK: &str = "Unknown";
pub(super) const TABS: [&str; 3] = ["Itinerary", "Fuel & refueling", "Evidence & limits"];
type Pos = [f64; 3];

fn matches_location(g: &GameState, h: &RouteHop) -> bool {
    let l = &g.location;
    l.system_address != 0
        && l.system_address == h.system_address
        && !l.system.is_empty()
        && l.system.eq_ignore_ascii_case(&h.star_system)
}
pub(in crate::pages::dashboard) fn journal(g: &GameState) -> &[RouteHop] {
    g.route_remaining()
}
fn record(g: &GameState) -> &[RouteHop] {
    if g.route_clear_at.is_some() {
        return &[];
    }
    g.route_record.as_ref().map_or(&g.nav_route, |r| &r.route)
}
fn ly(d: Option<f64>) -> String {
    d.map_or(UNK.into(), |v| format!("{v:.1} ly"))
}
fn finite(pos: Option<Pos>) -> Option<Pos> {
    pos.filter(|p| p.iter().all(|v| v.is_finite()))
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum SourceKey {
    Plan(u64),
    Journal(u64),
}
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Scope {
    fid: String,
    name: String,
    session: i64,
    key: SourceKey,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Stop {
    index: usize,
    address: u64,
}
#[derive(Default)]
pub(in crate::pages::dashboard) struct Selection {
    scope: Option<Scope>,
    stop: Option<Stop>,
    reveal: bool,
    pub(super) tab: usize,
    explain: bool,
    scout: scouting::Report,
}
impl Selection {
    pub(super) fn scroll_id(&self) -> impl std::hash::Hash + std::fmt::Debug + use<> {
        (self.scope.clone(), self.tab)
    }
    pub(in crate::pages::dashboard) fn bind(&mut self, v: &View<'_>) {
        if self.scope.as_ref() != Some(&v.scope) {
            *self = Self {
                scope: Some(v.scope.clone()),
                ..Default::default()
            };
        }
        if !v.nodes.iter().any(|n| Some(n.id) == self.stop) {
            self.stop = v.next().or(v.nodes.first()).map(|n| n.id)
        }
    }
    #[cfg(debug_assertions)]
    pub(in crate::pages::dashboard) fn preview(&mut self, ctx: &egui::Context, v: &View<'_>) {
        if let Some(mode) = ctx.data_mut(|d| d.remove_temp::<String>(Id::new("route-preview"))) {
            let mut parts = mode.split('-');
            self.tab = parts
                .next()
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(0)
                .min(2);
            if let Some(n) = parts
                .next()
                .and_then(|s| s.parse::<usize>().ok())
                .and_then(|i| v.nodes.get(i))
            {
                self.stop = Some(n.id)
            }
        }
    }
}
struct Node {
    id: Stop,
    w: Waypoint,
    leg: Option<f64>,
    origin: bool,
}
impl Node {
    fn class(&self) -> &str {
        self.w
            .star_class
            .as_deref()
            .filter(|s| !s.is_empty())
            .unwrap_or("?")
    }
    fn quality(&self, current: bool) -> &'static str {
        if self.origin {
            if current { "Current" } else { "Origin" }
        } else {
            match self.w.scoopable {
                Some(true) => "Scoop",
                Some(false) => "No scoop",
                None => UNK,
            }
        }
    }
    fn color(&self, c: Colors) -> Color32 {
        if self.origin {
            c.accent
        } else {
            match self.w.scoopable {
                Some(true) => c.green,
                Some(false) => c.warn,
                None => c.muted,
            }
        }
    }
}
pub(in crate::pages::dashboard) struct View<'a> {
    g: &'a GameState,
    catalog: Option<&'a nexus_galaxy::GalaxyDb>,
    plan: Option<&'a PlannedRoute>,
    active: bool,
    scope: Scope,
    nodes: Vec<Node>,
    ahead: usize,
    total: Option<f64>,
    jumps: Option<u64>,
    fuel: nav::FuelEvidence,
    tank: monitor::Tank,
    fuel_sample: Option<(f64, nexus_journal::Timestamp)>,
    current: bool,
    verified: bool,
    paused: bool,
    mission_stop: Option<String>,
    replay: bool,
    arrived: bool,
    snapshot: Option<SnapshotStatus>,
}
impl<'a> View<'a> {
    pub(in crate::pages::dashboard) fn new(
        g: &'a GameState,
        plan: Option<&'a PlannedRoute>,
        source: &Source,
        live: bool,
        replay: bool,
        survey: bool,
        snapshot: Option<SnapshotStatus>,
    ) -> Self {
        let loc = &g.location;
        let current = live
            && !replay
            && !loc.hyperspace
            && !loc.system.is_empty()
            && loc.system_address != 0
            && g.journal_arrival_in_session
            && !g.game_stopped()
            && g.session.active()
            && !g.session.start.is_zero()
            && loc.last_arrival >= g.session.start;
        let plotted = record(g);
        let remaining = journal(g);
        let offset = plotted.len().saturating_sub(remaining.len());
        let origin = offset
            .checked_sub(1)
            .and_then(|i| plotted.get(i))
            .filter(|h| matches_location(g, h));
        let active_plan = plan.filter(|p| !p.complete());
        let active = active_plan.is_some();
        let carrier = active_plan.is_some_and(|p| p.carrier().is_some());
        let key = active_plan.map_or(SourceKey::Journal(g.nav_route_revision), |p| {
            SourceKey::Plan(p.id)
        });
        let scope = Scope {
            fid: g.cmdr.fid.clone(),
            name: g.cmdr.name.clone(),
            session: g.session.start.0,
            key,
        };
        let mut points = if active {
            nav::active_route(g, active_plan)
        } else {
            nav::journal_waypoints(remaining)
        };
        let ahead = points.len();
        let base = active_plan.map_or(offset, |p| p.waypoints.len() - ahead);
        for (i, w) in points.iter_mut().enumerate() {
            if !active && g.route_missing_positions.binary_search(&(base + i)).is_ok() {
                w.pos = None
            }
            w.pos = finite(w.pos);
            w.scoopable = w
                .scoopable
                .or_else(|| w.star_class.as_deref().and_then(nav::class_fuel_evidence));
        }
        let fuel = nav::fuel_evidence(&points);
        let jumps = points.iter().try_fold(0u64, |sum, w| {
            (w.jumps > 0).then(|| sum + u64::from(w.jumps))
        });
        let mut nodes = Vec::with_capacity(ahead + 1);
        let mut prev = None;
        if !active && let Some(h) = origin {
            let mut w = nav::journal_waypoints(std::slice::from_ref(h)).remove(0);
            w.pos = finite(w.pos).filter(|_| {
                g.route_missing_positions
                    .binary_search(&(offset - 1))
                    .is_err()
            });
            prev = finite(loc.star_pos).or(w.pos);
            nodes.push(Node {
                id: Stop {
                    index: offset - 1,
                    address: h.system_address,
                },
                w,
                leg: None,
                origin: true,
            });
        } else if active && !carrier && loc.system_address != 0 {
            prev = crate::station::departure_pos(g);
        }
        let mut total = Some(0f64);
        for (i, w) in points.into_iter().enumerate() {
            let leg = prev
                .zip(w.pos)
                .map(|(a, b)| nexus_model::location::distance(a, b))
                .filter(|d| d.is_finite());
            total = total.zip(leg).map(|(t, d)| t + d).filter(|d| d.is_finite());
            prev = w.pos;
            let address = if active {
                0
            } else {
                remaining[i].system_address
            };
            nodes.push(Node {
                id: Stop {
                    index: active_plan.map_or(base + i, |p| p.original_index(i)),
                    address,
                },
                w,
                leg,
                origin: false,
            });
        }
        let arrived = !active && ahead == 0 && origin.is_some() && plotted.len() > 1;
        let verified = !active
            && !loc.on_foot
            && !loc.in_srv
            && !loc.landed
            && !survey
            && current
            && origin.is_some()
            && snapshot == Some(SnapshotStatus::Current)
            && g.route_record
                .as_ref()
                .is_some_and(|r| !r.timestamp.is_zero() && r.timestamp >= g.session.start);
        let paused = ahead > 0 && (survey || loc.on_foot || loc.landed || loc.in_srv);
        Self {
            g,
            catalog: None,
            plan,
            scope,
            nodes,
            ahead,
            active,
            total,
            jumps,
            fuel,
            tank: monitor::tank(g, source, current),
            fuel_sample: crate::pages::dashboard::navigation_fuel(g, source, current),
            current,
            verified,
            paused,
            mission_stop: None,
            replay,
            arrived,
            snapshot,
        }
    }
    pub(in crate::pages::dashboard) fn with_catalog(mut self, db: Option<&'a nexus_galaxy::GalaxyDb>) -> Self {
        self.catalog = db;
        self
    }
    fn next(&self) -> Option<&Node> {
        self.nodes.iter().find(|n| !n.origin)
    }
    pub(in crate::pages::dashboard) fn next_name(&self) -> &str {
        if let Some((system, _)) = self.g.jumping_to() { return system; }
        self.next().map_or_else(|| self.dest(), |n| &n.w.system)
    }
    #[cfg(test)]
    pub(in crate::pages::dashboard) fn distance(&self) -> Option<f64> {
        self.total
    }
    #[cfg(test)]
    pub(in crate::pages::dashboard) fn counts(&self) -> (usize, usize) {
        (self.fuel.scoopable, self.fuel.unknown)
    }
    pub(in crate::pages::dashboard) fn with_mission(mut self, current: Option<&MissionView>) -> Self {
        if let Some(leg) = current.and_then(|m| m.leg.as_ref())
            && !self.arrived && (self.ahead == 0 || !leg.system.eq_ignore_ascii_case(self.dest()))
        {
            self.mission_stop = Some(leg.system.clone());
        }
        self
    }

    fn dest(&self) -> &str {
        if self.ahead == 0 && let Some((system, _)) = self.g.jumping_to() { return system; }
        if let Some(n) = self.nodes.last() {
            &n.w.system
        } else if let Some(p) = self.plan.filter(|p| p.complete()) {
            p.waypoints.last().map_or(UNK, |w| &w.system)
        } else if self.g.route_clear_at.is_some() {
            "Route cleared"
        } else if self.g.route_pending_at.is_some() {
            "Awaiting route file"
        } else if self.g.route_record.is_some() {
            "Empty route record"
        } else {
            if self.state() == "Unverified" {
                "Route unknown"
            } else {
                "No plotted route"
            }
        }
    }
    fn state(&self) -> &'static str {
        if self.g.location.hyperspace { return if self.replay { "Recorded transit" } else { "In transit" }; }
        if self.ahead == 0 {
            if self.arrived {
                return if self.verified {
                    "Arrived"
                } else {
                    "Recorded arrival"
                };
            }
            if let Some(plan) = self.plan.filter(|p| p.complete()) {
                return plan.end_label();
            }
            if self.g.route_clear_at.is_some() {
                return "Cleared";
            }
            if self.g.route_pending_at.is_some() || self.g.route_record.is_some()
                || self.snapshot.is_some_and(|s| {
                    matches!(
                        s,
                        SnapshotStatus::Stale
                            | SnapshotStatus::Unknown
                            | SnapshotStatus::Incomplete
                    )
                })
            {
                return "Unverified";
            }
            return "No route";
        }
        if self.paused {
            "Retained · paused"
        } else if self.g.location.hyperspace {
            "In transit"
        } else if self.active {
            if self.current {
                "Plan"
            } else {
                "Retained plan"
            }
        } else if self.verified {
            "Route plotted"
        } else if self.replay {
            "Replay · unverified"
        } else {
            "Unverified"
        }
    }
    fn source(&self) -> String {
        if let Some(p) = self
            .plan
            .filter(|p| self.active || (self.nodes.is_empty() && p.complete()))
        {
            format!("{} · companion plan", p.kind)
        } else {
            "Journal · NavRoute".into()
        }
    }
    fn note(&self) -> String {
        if let Some((system, _)) = self.g.jumping_to() {
            return format!("StartJump · {system} · arrival not confirmed");
        }
        if self.active && self.plan.is_some_and(|p| p.carrier().is_some()) {
            "Carrier plan. Ship tank readings do not describe carrier fuel.".into()
        } else if self.active {
            "Companion waypoints only. Check the plotted route in game.".into()
        } else if self.arrived {
            "Destination matched the recorded location. Check skipped stops.".into()
        } else if self.ahead == 0 {
            if self.g.location.fsd_target.is_some() {
                "Target recorded without a plotted route."
            } else {
                "No upcoming jump recorded."
            }
            .into()
        } else if self.paused {
            "Route paused for current activity.".into()
        } else if self.nodes.first().is_some_and(|n| !n.origin) {
            "Origin unverified. Check the route in game.".into()
        } else {
            format!("Next jump · {}", self.next_name())
        }
    }
    fn neutron_ahead(&self) -> bool {
        self.nodes.iter().any(|n| !n.origin && n.w.neutron)
    }

    fn risk(&self) -> String {
        if let Some((system, class)) = self.g.jumping_to() {
            let kind = if class.is_empty() { "Class unknown".to_owned() } else { nexus_data::exploration::star_description(class) };
            return format!("{system} · {kind} · awaiting arrival");
        }
        if self.ahead == 0 {
            return if self.arrived {
                "Review required stops before continuing."
            } else if self.g.location.fsd_target.is_some() {
                "Plot the route in game before departure."
            } else {
                "Choose a destination in Navigation."
            }
            .into();
        }
        let f = &self.fuel;
        let mut text = if f.non_scoopable > 0 {
            format!(
                "{} non-scoopable · longest run {}. ",
                f.non_scoopable, f.longest_non_scoopable
            )
        } else {
            String::new()
        };
        if f.unknown > 0 {
            text += &format!("{} unknown. ", f.unknown)
        }
        if self.neutron_ahead() {
            text += "Neutron ahead · boost and escape range unverified. ";
        }
        text += if text.is_empty() {
            "No known non-scoopable arrivals. Check the Fuel tab before departure."
        } else {
            "Check fuel before departure."
        };
        text
    }
    fn metrics(&self) -> [(&'static str, String); 3] {
        [
            (
                if self.active {
                    "Waypoints"
                } else {
                    "Jumps left"
                },
                self.ahead.to_string(),
            ),
            ("Remaining", ly(self.total)),
            (
                "Next leg",
                if self.arrived {
                    "—".into()
                } else {
                    ly(self.next().and_then(|n| n.leg))
                },
            ),
        ]
    }
}

impl View<'_> {
    fn fuel_text(&self) -> String {
        let t = &self.tank;
        let main = t.main.map_or("—".into(), |v| format!("{v:.1}"));
        let cap = t.capacity.map_or("?".into(), |v| format!("{v}"));
        format!("{main} / {cap} t")
    }
    fn fuel_bar(&self, ui: &Ui, r: Rect, c: Colors) {
        let label = if self.tank.main.is_none() {
            "Fuel unverified"
        } else if self.tank.observed {
            "Observed fuel"
        } else {
            "Last recorded fuel"
        };
        let value = self.fuel_text();
        let source = self.fuel_source();
        ui.interact(r, ui.id().with(("route-fuel", r.top().to_bits())), egui::Sense::hover())
            .on_hover_text(&source);

        let w = widgets::line_width(ui, &value, bold(11.));
        let color = if self.tank.observed { c.blue } else { c.muted };
        line_at(
            ui,
            r.left_top() + vec2(0., 7.),
            r.width() - w - 6.,
            label,
            FontId::proportional(10.),
            c.muted,
        );
        line_at(
            ui,
            r.right_top() + vec2(-w, 7.),
            w + 2.,
            &value,
            bold(11.),
            color,
        );
        if let Some(ratio) = self.tank.ratio() {
            let bar = Rect::from_min_size(r.left_top() + vec2(0., 17.), vec2(r.width(), 5.));
            ui.painter().rect_filled(bar, 2., c.divider);
            ui.painter().rect_filled(
                Rect::from_min_size(bar.min, vec2(r.width() * ratio, 5.)),
                2.,
                if self.tank.observed {
                    c.blue
                } else if c.contrast {
                    c.muted
                } else {
                    Color32::from_rgb(117, 130, 145)
                },
            );
        }
        describe(ui, r, &format!("{label} {value} · {source}"));
    }
    fn graph(&self, ui: &Ui, r: Rect, c: Colors, selected: Option<Stop>) -> Option<Stop> {
        let count = self.nodes.len();
        if count == 0 {
            return None;
        }
        let max = ((r.width() / 49.).floor() as usize).max(1).min(count);
        let index = self
            .nodes
            .iter()
            .position(|n| Some(n.id) == selected)
            .unwrap_or(0);
        let start = index.saturating_sub(max / 2).min(count - max);
        let gap = r.width() / max as f32;
        let mut chosen = None;
        let compact = r.height() < 68.;
        let y = r.top() + if compact { 16. } else { 26. };
        if count > max {
            let omitted = format!(
                "{}–{} of {} · {} omitted",
                start + 1,
                start + max,
                count,
                count - max
            );
            line_at(
                ui,
                r.left_bottom() - vec2(0., 6.),
                r.width(),
                &omitted,
                FontId::proportional(10.),
                c.muted,
            );
        }
        ui.painter().hline(
            r.left() + gap / 2. ..=r.right() - gap / 2.,
            y,
            Stroke::new(2., c.outline),
        );
        for (i, n) in self.nodes[start..start + max].iter().enumerate() {
            let x = r.left() + gap * (i as f32 + 0.5);
            let mid = pos2(x, y);
            let rect = Rect::from_min_size(pos2(x - gap / 2., r.top()), vec2(gap, r.height().min(68.)));
            let leg = if n.origin {
                if self.current { "HERE" } else { "—" }.into()
            } else {
                n.leg.map_or("?".into(), |v| format!("{v:.1} ly"))
            };
            let quality = n.quality(self.current);
            let name = format!(
                "{} {} · {} · {} · {leg} · {quality}",
                if selected.is_some() {
                    "Select"
                } else {
                    "Inspect"
                },
                n.id.index + 1,
                n.w.system,
                n.class()
            );
            let response = hit(
                ui,
                rect,
                ("route-node", selected.is_some(), &self.scope, n.id),
                &name,
                selected.map(|id| id == n.id),
                true,
            )
            .on_hover_text(&name)
            .on_hover_cursor(egui::CursorIcon::PointingHand);
            if response.clicked() {
                chosen = Some(n.id)
            }
            focus(ui, &response, c);
            let ring = n.color(c);
            let p = ui.painter();
            p.circle(
                mid,
                11.5,
                Color32::from_rgb(18, 23, 29),
                Stroke::new(1., ring),
            );
            if response.hovered() || Some(n.id) == selected {
                p.circle_stroke(mid, 15., Stroke::new(1., c.accent));
            }
            let tint = hue(n.class());
            for radius in [10., 9., 8., 7.] {
                p.circle_filled(mid, radius, tint.gamma_multiply(0.12));
            }
            p.circle_filled(mid, 6., tint);
            for (text, dy, font, color) in [
                (n.class(), 6., FontId::monospace(10.), c.muted),
                (&leg, if compact { 37. } else { 47. }, FontId::monospace(10.), c.text),
                (quality, 60., FontId::proportional(9.), ring),
            ] {
                if compact && dy != 37. { continue; }
                let width = widgets::line_width(ui, text, font.clone()).min(gap - 1.);
                line_at(
                    ui,
                    pos2(x - width / 2., r.top() + dy),
                    (width + 2.).min(gap),
                    text,
                    font,
                    color,
                );
            }
        }
        chosen
    }
    fn metric_row(&self, ui: &Ui, r: Rect, c: Colors) {
        let w = r.width() / 3.;
        for (i, (label, val)) in self.metrics().into_iter().enumerate() {
            let at = r.left_top() + vec2(w * i as f32, 6.);
            line_at(
                ui,
                at,
                w - 2.,
                &label.to_uppercase(),
                FontId::proportional(9.),
                c.dim,
            );
            line_at(ui, at + vec2(0., 15.), w - 2., &val, bold(13.), c.text);
        }
    }
    pub(in crate::pages::dashboard) fn summary_limit(&self) -> f32 {
        if self.ahead == 0 && !self.active && !self.arrived
            && self.g.jumping_to().is_none() && !self.g.location.hyperspace {
            118.
        } else {
            f32::INFINITY
        }
    }

    pub(in crate::pages::dashboard) fn card(
        &self,
        ui: &mut Ui,
        r: Rect,
        c: Colors,
        state: &mut Selection,
        dest: &mut Option<Action>,
    ) -> bool {
        let h = r.height();
        let w = r.width();
        let head = if h >= 125. { 29. } else { 19. };
        let pad = if h >= 125. { 10. } else { 6. };
        let name = format!(
            "Navigation details · {} · {} · {} remaining · To {} · {} · {}",
            self.state(),
            self.next_name(),
            self.ahead,
            self.dest(),
            if self.ahead > 0 || self.arrived {
                ly(self.total)
            } else {
                UNK.into()
            },
            self.risk()
        );
        let res = ui
            .interact(r, ui.id().with("Navigation"), egui::Sense::click())
            .on_hover_text(&name)
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        res.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &name));
        ui.painter().rect(
            r,
            6.,
            c.panel,
            Stroke::new(1., if res.hovered() { c.accent } else { c.border }),
            StrokeKind::Inside,
        );
        focus(ui, &res, c);
        let mut open = res.clicked();
        let mut tile = child(ui, r);
        tile.set_clip_rect(ui.clip_rect().intersect(r));
        let ui = &mut tile;
        let left = r.left() + pad;
        let right = r.right() - pad;
        let width = right - left;
        let center = r.top() + head / 2.;
        icons::paint(ui, "route", pos2(left + 8., center), 15., c.accent);
        tracked(
            ui,
            pos2(left + 21., center),
            "NAVIGATION",
            bold(if w < 185. { 9. } else { 11. }),
            0.35,
            c.text,
        );
        let detail = if w >= 218. {
            "Route details"
        } else {
            "Details"
        };
        let mut edge = right;
        // The whole tile opens details. Preserve the distinct workspace action first.
        let header = widgets::line_width(ui, "NAVIGATION", bold(if w < 185. { 9. } else { 11. })) + 31.;
        let open_size = widgets::line_width(ui, "Open", FontId::proportional(10.)) + 21.;
        for (title, page) in [(detail, None), ("Open", Some(Page::Navigation))] {
            let size = widgets::line_width(ui, title, FontId::proportional(10.)) + 21.;
            if page.is_none() && edge - size - 4. - open_size < left + header {
                continue;
            }
            if edge - size < left + header {
                if page.is_some() && edge - left >= header + 22. {
                    let rect = Rect::from_center_size(pos2(edge - 11., center), vec2(22., head - 1.));
                    let open = hit(ui, rect, "navigation-compact", "Open Navigation workspace", None, true)
                        .on_hover_text("Open Navigation workspace");
                    icons::paint(ui, "expand", rect.center(), 13., c.accent);
                    focus(ui, &open, c);
                    if open.clicked() {
                        *dest = Some(Action::Open(Page::Navigation));
                    }
                }
                break;
            }
            let rect =
                Rect::from_center_size(pos2(edge - size / 2., center), vec2(size, head - 1.));
            let button = hit(
                ui,
                rect,
                ("route", title),
                if page.is_some() {
                    "Open Navigation workspace"
                } else {
                    "Route details"
                },
                None,
                true,
            );
            if button.hovered() {
                ui.painter().rect_filled(rect, 3., c.hover);
            }
            focus(ui, &button, c);
            tracked(
                ui,
                rect.left_center() + vec2(3., 0.),
                title,
                FontId::proportional(10.),
                0.,
                c.muted,
            );
            icons::paint(ui, "expand", pos2(edge - 7., center), 11., c.muted);
            if button.clicked() {
                if let Some(page) = page {
                    *dest = Some(Action::Open(page))
                } else {
                    open = true
                }
            }
            edge -= size + 4.;
        }
        ui.painter()
            .hline(r.x_range(), r.top() + head, Stroke::new(1., c.border));
        let mut y = r.top() + head + 4.;
        let footer = h >= 293. && width >= 257.;
        let bottom = r.bottom() - if footer { 37. } else { 4. };
        if footer {
            let mut row = child(ui, Rect::from_min_size(pos2(left,bottom+4.),vec2(width,30.)));
            row.horizontal(|ui| {
                ui.spacing_mut().button_padding.x = 6.;
                if action(ui,c,"Navigation workspace ↗") {
                    *dest=Some(Action::Open(Page::Navigation));
                }
                if action(ui,c,"Explain terms") {
                    state.explain=true;
                    state.tab=0;
                    open=true;
                }
            });
        }
        let band = |y: f32, height: f32| Rect::from_min_size(pos2(left, y), vec2(width, height));
        let tone = if self.paused {
            c.blue
        } else if self.verified {
            c.green
        } else if self.ahead > 0 {
            c.warn
        } else {
            c.muted
        };
        let high = (h >= 132. || self.ahead == 0 && h >= 110.) && width >= 198.;
        let tag = self.state();
        let tw = widgets::line_width(ui, tag, bold(10.)) + 12.;
        if h >= 62. {
            let tag_rect = Rect::from_min_size(pos2(right - tw, y), vec2(tw, 16.));
            ui.painter()
                .rect_filled(tag_rect, 4., tone.gamma_multiply(0.12));
            tracked(
                ui,
                tag_rect.left_center() + vec2(6., 0.),
                tag,
                bold(10.),
                0.,
                tone,
            );
            let eyebrow = if self.g.location.hyperspace { "JUMP DESTINATION" } else if self.active && self.plan.is_some_and(|p| p.carrier().is_some()) {
                "CARRIER STOP"
            } else if self.active {
                "NEXT WAYPOINT"
            } else if self.arrived {
                "ARRIVAL"
            } else if self.ahead == 0 {
                "ROUTE STATUS"
            } else if !self.verified {
                "ROUTE EVIDENCE"
            } else {
                "NEXT JUMP"
            };
            line_at(
                ui,
                pos2(left, y + 8.),
                width - tw - 4.,
                if high { eyebrow } else { self.next_name() },
                bold(if high { 10. } else { 12. }),
                if high { c.dim } else { c.text },
            );
            y += 18.;
        }
        if high || h < 62. {
            let text = if h < 62. {
                format!("{} · {}", tag, self.next_name())
            } else {
                self.next_name().into()
            };
            let font = bold(if high { 15. } else { 11. });
            if high && self.g.jumping_to().is_some() && bottom - y >= 60.
                && widgets::line_width(ui, &text, font.clone()) > width
            {
                let mut job = egui::text::LayoutJob::simple(text, font, c.text, width);
                job.wrap.max_rows = 2;
                let name = ui.painter().layout_job(job);
                let height = name.size().y;
                ui.painter().galley(pos2(left, y), name, c.text);
                y += height + 2.;
            } else {
                line_at(ui, pos2(left, y + 9.), width, &text, font, c.text);
                y += 20.;
            }
        }
        if let Some(stop) = &self.mission_stop
            && self.g.jumping_to().is_none() && bottom - y >= 50.
        {
            let label = if self.ahead > 0 { "Different route · Mission" } else { "Mission stop" };
            line_at(ui, pos2(left, y + 7.), width, &format!("{label} / {stop}"), bold(11.), c.warn);
            y += 16.;
        }
        if let Some((_, class)) = self.g.jumping_to() {
            if bottom - y >= 16. {
                // The destination is already above. Keep the warning visible for long names.
                let kind = match class {
                    "N" => "Neutron star",
                    c if c.starts_with('D') => "White dwarf",
                    "" => "Class unknown",
                    _ => &nexus_data::exploration::star_description(class),
                };
                let caution = class == "N" || class.starts_with('D');
                let text = format!("{kind} · awaiting arrival");
                line_at(ui, pos2(left, y + 8.), width, &text, bold(11.), if caution { c.warn } else { c.text });
                y += 16.;
            }
            if bottom - y >= 18. {
                let context = if self.ahead > 0 {
                    format!("Retained itinerary · {} stops · {}", self.ahead, self.dest())
                } else if self.g.route_clear_at.is_some() {
                    "Route cleared · jump still in progress".into()
                } else {
                    "StartJump · no remaining itinerary".into()
                };
                line_at(ui, pos2(left, y + 8.), width, &context, FontId::proportional(11.), c.muted);
                y += 19.;
            }
            if let Some(stop) = &self.mission_stop && bottom - y >= 18. {
                line_at(ui, pos2(left, y + 8.), width, &format!("Mission stop · {stop}"), bold(11.), c.text);
                y += 19.;
            }
            if self.tank.main.is_some() && bottom - y >= 24. && width >= 195. {
                self.fuel_bar(ui, band(y, 22.), c);
            }
        } else if let Some(n) = self.next() {
            let badge = format!("{} class", n.class());
            let bw = (widgets::line_width(ui, &badge, bold(10.)) + 10.).min(width * 0.35);
            let show_class = high && width > 220.;
            if show_class {
                ui.painter().rect_filled(
                    Rect::from_min_size(pos2(left, y), vec2(bw, 16.)),
                    4.,
                    n.color(c).gamma_multiply(0.12),
                );
                line_at(
                    ui,
                    pos2(left + 5., y + 8.),
                    bw - 8.,
                    &badge,
                    bold(10.),
                    n.color(c),
                );
            }
            let shift = if show_class { bw + 6. } else { 0. };
            let meta = if show_class {
                format!("{} · To {}", n.quality(false), self.dest())
            } else if bottom - y >= 33. {
                format!("To {}", self.dest())
            } else {
                format!(
                    "To {} · {} {}",
                    self.dest(),
                    self.ahead,
                    if self.active { "stops" } else { "jumps" }
                )
            };
            if bottom - y >= 14. {
                line_at(
                    ui,
                    pos2(left + shift, y + 8.),
                    width - shift,
                    &meta,
                    FontId::proportional(11.),
                    c.muted,
                );
                y += 18.;
            }
            if bottom - y >= 52. && width >= 195. {
                self.metric_row(ui, band(y + 2., 30.), c);
                y += 35.;
            } else if bottom - y >= 15. {
                line_at(
                    ui,
                    pos2(left, y + 7.),
                    width,
                    &format!(
                        "{} {} · {} · next {}",
                        self.ahead,
                        if self.active { "stops" } else { "jumps" },
                        ly(self.total),
                        ly(n.leg)
                    ),
                    bold(11.),
                    c.text,
                );
                y += 15.;
            }
            let graph_h = if self.nodes.len() as f32 * 49. > width {
                82.
            } else {
                68.
            };
            // A paused itinerary must not displace the fuel strip or its risk text.
            let reserve = if width >= 195. && !self.plan.is_some_and(|p| self.active && p.carrier().is_some()) { 47. } else { 16. };

            let graph_h = if bottom - y < graph_h + reserve {
                graph_h - 22.
            } else { graph_h };
            if bottom - y >= graph_h + reserve {
                if let Some(id) = self.graph(ui, band(y, graph_h), c, None) {
                    state.stop = Some(id);
                    state.reveal = true;
                    state.tab = 0;
                    open = true;
                }
                y += graph_h + 2.;
            }
            if bottom - y >= 45.
                && width >= 195.
                && !self
                    .plan
                    .is_some_and(|p| self.active && p.carrier().is_some())
            {
                self.fuel_bar(ui, band(y, 22.), c);
                y += 27.;
            }
        } else {
            if bottom - y >= 32. {
                line_at(
                    ui,
                    pos2(left, y + 7.),
                    width,
                    &self.note(),
                    FontId::proportional(11.),
                    c.muted,
                );
                y += 17.;
            }
            if self.arrived && bottom - y >= 50. {
                self.metric_row(ui, band(y, 30.), c);
                y += 34.;
            }
        }
        if self.g.jumping_to().is_none() && bottom - y >= 13. {
            let warn = self.fuel.non_scoopable > 0 || self.fuel.unknown > 0 || self.neutron_ahead();
            let color = if warn { c.warn } else { c.muted };
            icons::paint(ui, "info", pos2(left + 7., y + 7.), 14., color);
            let full = self.risk();
            let lines = ((bottom - y) / 14.).floor().max(1.) as usize;
            let fit = |text: String| {
                let mut job = egui::text::LayoutJob::simple(text, FontId::proportional(11.), color, width - 19.);
                job.wrap.max_rows = lines;
                ui.painter().layout_job(job)
            };
            let mut g = fit(full.clone());
            if g.elided && self.ahead > 0 {
                let f = &self.fuel;
                let brief = if self.neutron_ahead() {
                    format!("Check fuel · Neutron ahead · {} non-scoop · {} unknown", f.non_scoopable, f.unknown)
                } else if warn {
                    format!("Check fuel · {} non-scoop · run {} · {} unknown", f.non_scoopable, f.longest_non_scoopable, f.unknown)
                } else {
                    "Scoopable arrivals · burn unknown".into()
                };
                g = fit(brief);
                if g.elided {
                    g = fit(if self.neutron_ahead() {
                        "Neutron · Check fuel"
                    } else if warn {
                        "Check fuel · see route risks"
                    } else {
                        "Fuel burn unknown"
                    }.into());
                }
            }
            describe(ui, band(y, bottom - y), &full);
            ui.painter().galley(pos2(left + 19., y), g, color);
        }
        open
    }
}
fn hue(class: &str) -> Color32 {
    let rgb = match class.chars().next().unwrap_or('?') {
        'O' => 0x8ca9ff,
        'B' => 0xb1c5ff,
        'A' => 0xe1e8ff,
        'F' => 0xf7ebcb,
        'G' => 0xf5cb68,
        'K' => 0xf0a35b,
        'M' => 0xdd795a,
        'L' => 0xb76f59,
        'T' => 0xa96c58,
        'Y' => 0x835a55,
        'N' => 0xb5d6ff,
        'D' => 0xdce5fa,
        _ => 0x8894a3u32,
    };
    Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

pub(super) fn links(ui: &mut Ui, dest: &mut Option<Action>) {
    for page in [Page::Navigation, Page::GalaxyMap] {
        if link(ui, page.label()).clicked() {
            *dest = Some(Action::Open(page));
        }
    }
}
fn callout(ui: &mut Ui, c: Colors, warn: bool, text: &str) {
    ui.add_space(8.);
    let tone = if warn { c.warn } else { c.blue };
    Frame::new()
        .inner_margin(10)
        .corner_radius(4)
        .fill(tone.gamma_multiply(0.08))
        .stroke(Stroke::new(1., tone.gamma_multiply(0.4)))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.add(egui::Label::new(RichText::new(text).size(12.).color(c.text)).wrap());
        });
}
fn paired(ui: &mut Ui, mut draw: impl FnMut(&mut Ui, usize)) {
    if ui.ctx().content_rect().width() <= 850. {
        for i in 0..4 {
            if i > 0 {
                ui.add_space(10.)
            }
            draw(ui, i)
        }
        return;
    }
    for i in [0, 2] {
        if i > 0 {
            ui.add_space(10.)
        }
        let r = ui.available_rect_before_wrap();
        let split = (r.width() - 10.) * 1.3 / 2.3;
        let mut height = 0f32;
        for (j, (x, w)) in [(0., split), (split + 10., r.width() - split - 10.)]
            .into_iter()
            .enumerate()
        {
            let rect = Rect::from_min_size(r.min + vec2(x, 0.), vec2(w, r.height()));
            let mut col = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(rect)
                    .id_salt(("route-col", i + j))
                    .layout(Layout::top_down(Align::Min)),
            );
            draw(&mut col, i + j);
            height = height.max(col.min_rect().height());
        }
        ui.allocate_space(vec2(r.width(), height));
    }
}
impl View<'_> {
    pub(super) fn inspect(
        &self,
        ui: &mut Ui,
        l: LayoutSpec,
        state: &mut Selection,
        advice: Option<&Guidance>,
        mission: Option<&MissionView>,
        dest: &mut Option<Action>,
        footer: bool,
    ) {
        let c = l.0;
        ui.add_space(8.);
        if action(ui, c, "Explain relevant terminology") {
            state.explain = !state.explain;
        }
        if state.explain {
            system::note(
                ui,
                c,
                "A leg connects successive recorded systems. A waypoint can span multiple jumps. Scoop means the star class or plan indicates a potential fuel source. FSD means Frame Shift Drive.",
            );
        }
        ui.add_space(5.);
        let wide = ui.available_width() > 610.;
        let metrics = self.ahead > 0 || self.arrived;
        let top = ui.available_rect_before_wrap();
        let w = if wide && metrics {
            let note = widgets::line_width(ui, &self.note(), FontId::proportional(12.));
            let name = widgets::line_width(ui, self.dest(), bold(18.));
            let label = widgets::line_width(
                ui,
                &format!("{} · {}", self.state(), self.source()).to_uppercase(),
                FontId::proportional(10.),
            );
            (name.max(note).max(label) + 16.).clamp(172., top.width() - 310.)
        } else {
            top.width()
        };
        let mut info = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(Rect::from_min_size(top.min, vec2(w, top.height())))
                .layout(Layout::top_down(Align::Min)),
        );
        info.label(
            RichText::new(format!("{} · {}", self.state(), self.source()).to_uppercase())
                .size(10.)
                .color(c.dim),
        );
        info.add(egui::Label::new(RichText::new(self.dest()).font(bold(18.)).color(c.text)).wrap());
        system::note(&mut info, c, self.note());
        let height = info.min_rect().height().max(46.);
        ui.allocate_space(vec2(top.width(), height));
        if metrics {
            let rect = if wide {
                Rect::from_min_size(
                    top.left_top() + vec2(w, (height - 30.) / 2.),
                    vec2(300., 30.),
                )
            } else {
                ui.allocate_space(vec2(ui.available_width(), 30.)).1
            };
            let mut spoken = Vec::new();
            for (i, (label, value)) in self.metrics().into_iter().enumerate() {
                let x = rect.left() + rect.width() * i as f32 / 3.;
                let width = rect.width() / 3. - 4.;
                line_at(
                    ui,
                    pos2(x, rect.top() + 7.),
                    width,
                    &value,
                    bold(15.),
                    c.text,
                );
                line_at(
                    ui,
                    pos2(x, rect.top() + 24.),
                    width,
                    &label.to_uppercase(),
                    FontId::proportional(9.),
                    c.dim,
                );
                spoken.push(format!("{label} {value}"));
            }
            describe(ui, rect, &spoken.join(" · "));
        }
        ui.add_space(10.);
        l.rule(ui);
        ui.add_space(10.);
        if !footer {
            ui.horizontal_wrapped(|ui| links(ui, dest));
            ui.add_space(6.);
        }
        if state.tab == 0
            && let Some(view) = mission.filter(|m| !m.historical)
        {
            if let Some(leg) = &view.leg {
                ui.horizontal_wrapped(|ui| {
                    ui.strong(format!(
                        "Accepted mission / {} / {}",
                        leg.target(),
                        leg.task
                    ));
                    if action(ui, c, "Use mission system") {
                        *dest = Some(Action::PrepareLeg(leg.clone()));
                    }
                });
            } else {
                system::note(ui, c, &view.status);
            }
            system::note(ui, c, view.journal_summary());
            ui.add_space(6.);
        }
        match state.tab {
            0 => paired(ui, |ui, i| self.itinerary(ui, l, state, advice, mission, i)),
            1 => self.refuel(ui, l),
            _ => self.evidence(ui, l),
        }
    }
    fn itinerary(
        &self,
        ui: &mut Ui,
        l: LayoutSpec,
        state: &mut Selection,
        advice: Option<&Guidance>,
        mission: Option<&MissionView>,
        i: usize,
    ) {
        let c = l.0;
        match i {
            0 => l.group(ui, "Route sequence", |ui| self.sequence(ui, l, state)),
            1 => l.group(ui, "Selected waypoint", |ui| self.selected(ui, l, state)),
            2 => l.group(ui, "Progress & arrival", |ui| self.progress(ui, l, advice, mission)),
            _ => l.group(ui, "Travel watch", |ui| {
                callout(ui, c, self.fuel.non_scoopable + self.fuel.unknown > 0 || self.neutron_ahead(), &self.risk());
                ui.add_space(8.);
                system::note(ui, c, "Schematic only, not to scale. No automatic replot. Straight lines between recorded coordinates do not establish a flyable jump.");
                if let Some(leg) = mission.and_then(|m|m.leg.as_ref()) {
                    system::note(ui,c,format!("Accepted stop · {}",leg.target()));
                    if let Some(end)=journal(self.g).last()
                        && let Some(warning)=mission.and_then(|m|m.route_warning(&end.star_system)) {
                        callout(ui,c,true,&warning);
                    }
                } else if let Some(g)=advice.filter(|g| !g.target.is_empty()) {
                    system::note(ui,c,format!("Suggested · {}",g.target));
                }
                let s = &self.g.session;
                if !s.start.is_zero() {
                    ui.add_space(10.);
                    l.facts(
                        ui,
                        &[
                            ("Session jumps", s.jumps.to_string()),
                            ("Travelled", format!("{:.1} ly", s.distance_ly)),
                            ("Systems visited", s.systems_visited.to_string()),
                            ("Session start", stamp(s.start)),
                        ],
                    );
                }
                if let Some(t) = &self.g.location.fsd_target {
                    system::note(ui, c, format!("Journal target · {} · {}", t.name, t.star_class));
                }
                if let Some((to, class)) = self.g.jumping_to() {
                    system::note(ui, c, format!("In transit · {to} · {class}"));
                }
            }),
        }
    }
    fn sequence(&self, ui: &mut Ui, l: LayoutSpec, state: &mut Selection) {
        if self.nodes.is_empty() {
            system::note(ui, l.0, self.risk());
            return;
        }
        let w = ui.available_width().min(640.);
        let h = if self.nodes.len() as f32 * 49. > w {
            84.
        } else {
            69.
        };
        ui.add_space(4.);
        let (_, r) = ui.allocate_space(vec2(w, h));
        if let Some(id) = self.graph(ui, r, l.0, state.stop) {
            state.stop = Some(id);
            state.reveal = true;
        }
        if self.nodes.len() as f32 * 49. > w {
            let last = self.nodes.len() - 1;
            let selected = self.nodes.iter().position(|n| Some(n.id) == state.stop).unwrap_or(0);
            ui.horizontal_wrapped(|ui| {
                ui.label(format!("Stop {} of {}", selected + 1, last + 1));
                for (label, index) in [
                    ("Previous stop", selected.saturating_sub(1)),
                    ("Next stop", (selected + 1).min(last)),
                    ("Last stop", last),
                ] {
                    if ui.add_enabled(index != selected, egui::Button::new(label)).clicked() {
                        state.stop = Some(self.nodes[index].id);
                        state.reveal = true;
                    }
                }
            });
        }
        ui.add_space(10.);
        if self.nodes.len() > 10 {
            egui::ScrollArea::vertical()
                .id_salt(("itinerary-table", &self.scope))
                .max_height(320.)
                .show(ui, |ui| self.table(ui, l, state));
        } else {
            self.table(ui, l, state);
        }
    }
    fn table(&self, ui: &mut Ui, l: LayoutSpec, state: &mut Selection) {
        let c = l.0;
        let width = ui.available_width();
        let ratios = [0.42, 0.16, 0.21, 0.21];
        for i in 0..=self.nodes.len() {
            let node = i.checked_sub(1).map(|i| &self.nodes[i]);
            let values = if let Some(n) = node {
                [
                    n.w.system.clone(),
                    n.class().into(),
                    if n.origin { "—".into() } else { ly(n.leg) },
                    n.quality(self.current).into(),
                ]
            } else {
                ["WAYPOINT", "CLASS", "LEG", "SCOOP"].map(str::to_owned)
            };
            let mut height = 0f32;
            let mut x = 0.;
            let top = ui.available_rect_before_wrap().min;
            for (j, (text, ratio)) in values.iter().zip(ratios).enumerate() {
                let w = width * ratio;
                let rect = Rect::from_min_size(top + vec2(x + 4., 0.), vec2(w - 8., 60.));
                let mut col = ui.new_child(
                    egui::UiBuilder::new()
                        .max_rect(rect)
                        .id_salt(("leg", node.map(|n| n.id), j))
                        .layout(Layout::top_down(Align::Min)),
                );
                let row = &mut col;
                if let Some(n) = node {
                    if j == 0 {
                        let active = state.stop == Some(n.id);
                        row.spacing_mut().button_padding = vec2(6., 4.);
                        row.push_id((&self.scope, n.id), |ui| {
                            let res = ui.add(
                                egui::Button::new(RichText::new(text).size(12.).color(if active {
                                    c.accent
                                } else {
                                    c.text
                                }))
                                .wrap()
                                .selected(active)
                                .fill(if active { c.selected } else { c.control })
                                .corner_radius(4)
                                .stroke(Stroke::new(1., if active { c.accent } else { c.divider })),
                            );
                            res.widget_info(|| {
                                egui::WidgetInfo::selected(
                                    egui::WidgetType::SelectableLabel,
                                    true,
                                    active,
                                    format!("Select waypoint {} · {text}", n.id.index + 1),
                                )
                            });
                            if active && state.reveal {
                                res.scroll_to_me(Some(egui::Align::Center));
                                state.reveal = false;
                            }
                            if res.clicked() {
                                state.stop = Some(n.id);
                            }
                        });
                    } else {
                        row.add_space(4.);
                        row.add(
                            egui::Label::new(RichText::new(text).size(12.).color(if j == 3 {
                                n.color(c)
                            } else {
                                c.text
                            }))
                            .wrap(),
                        );
                    }
                } else {
                    row.label(RichText::new(text).size(10.).color(c.muted));
                }
                height = height.max(row.min_rect().height());
                x += w;
            }
            ui.allocate_space(vec2(width, height + 6.));
            l.rule(ui);
            ui.add_space(6.);
        }
    }
    fn selected(&self, ui: &mut Ui, l: LayoutSpec, state: &mut Selection) {
        let c = l.0;
        let Some(n) = self.nodes.iter().find(|n| Some(n.id) == state.stop) else {
            system::note(ui, c, "No verified upcoming waypoint to inspect.");
            return;
        };
        let w = &n.w;
        ui.add(egui::Label::new(RichText::new(&w.system).font(bold(16.))).wrap());
        ui.add_space(8.);
        let role = if n.origin {
            if self.current {
                "Current system"
            } else {
                "Recorded location"
            }
        } else if self.next().is_some_and(|a| a.id == n.id) {
            if self.active {
                "Next waypoint"
            } else {
                "Next arrival"
            }
        } else {
            "Upcoming arrival"
        };
        let mut pairs = vec![
            ("Route role", role.into()),
            (
                "Star class",
                if n.class() == "?" {
                    UNK.into()
                } else {
                    n.class().into()
                },
            ),
            (
                "Leg distance",
                if n.origin {
                    "Not applicable".into()
                } else {
                    ly(n.leg)
                },
            ),
            (
                "Fuel scoop",
                if n.origin {
                    "See System".into()
                } else {
                    n.quality(false).into()
                },
            ),
            ("Journal visits", scouting::visits(self.g, n)),
            ("Station access", "Unverified".into()),
            (
                "Boost suitability",
                if w.neutron {
                    "Neutron · unverified"
                } else if n.class().starts_with('D') {
                    "White dwarf · hazard"
                } else {
                    "Not assessed"
                }
                .into(),
            ),
            ("Source", self.source()),
        ];
        if self.active {
            pairs.extend([
                (
                    "Planned jumps",
                    if w.jumps > 0 {
                        w.jumps.to_string()
                    } else {
                        UNK.into()
                    },
                ),
                (
                    "Refuel stop",
                    if w.refuel { "Planned" } else { "Not indicated" }.into(),
                ),
                (
                    "Scoop evidence",
                    if w.scoopable.is_some() {
                        "Planner or class only"
                    } else {
                        UNK
                    }
                    .into(),
                ),
                (
                    "Estimated value",
                    w.value.map_or(UNK.into(), |v| format!("{v} cr")),
                ),
            ]);
        }
        l.facts(ui, &pairs);
        callout(
            ui,
            c,
            w.scoopable == Some(false),
            match w.scoopable {
                Some(false) => {
                    "Do not count on stellar refueling here. Check fuel before departure."
                }
                Some(true) => {
                    "Scoopability is indicated. Equipment, readiness and actual collection are unverified."
                }
                None => "No refueling or boost assumption is made.",
            },
        );
        ui.add_space(7.);
        if !w.note.is_empty() {
            system::note(ui, c, &w.note);
        }
        system::note(
            ui,
            c,
            w.pos.map_or("Coordinates unknown".into(), |[x, y, z]| {
                format!("Coordinates · {x:.1}, {y:.1}, {z:.1} ly")
            }),
        );
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("System").size(11.).color(c.muted));
            nav::copy_route_system(ui, &w.system, c.accent);
        });
        if !n.origin {
            state.scout.show(ui, self.g, n, self.catalog);
        }
    }
    fn progress(
        &self,
        ui: &mut Ui,
        l: LayoutSpec,
        advice: Option<&Guidance>,
        mission: Option<&MissionView>,
    ) {
        let c = l.0;
        let visits = self.g.route_visits();
        let plot = record(self.g);
        let cut = plot.len().saturating_sub(journal(self.g).len());
        let companion = self.plan.filter(|_| self.active || self.nodes.is_empty());
        let (visited, skipped) = if let Some(p) = companion {
            (format!("{} matched stop{}", p.processed() - p.skipped(), if p.processed() - p.skipped() == 1 { "" } else { "s" }), p.skipped().to_string())
        } else if let Some(&last) = visits.last() {
            let missed = last.saturating_sub(visits.len());
            (format!("{} journal arrivals", visits.len()), format!("{missed} passed without a matched jump"))
        } else {
            ("No matched journal jumps".into(), UNK.into())
        };
        let mut pairs = vec![
            ("Route state", self.state().into()),
            ("Destination", self.dest().into()),
            (
                if self.active {
                    "Waypoints left"
                } else {
                    "Remaining legs"
                },
                if self.ahead > 0 || self.arrived {
                    self.ahead.to_string()
                } else {
                    UNK.into()
                },
            ),
            ("Session jumps", self.g.session.jumps.to_string()),
            (
                "Systems visited",
                self.g.session.systems_visited.to_string(),
            ),
            (
                "Distance travelled",
                format!("{:.1} ly", self.g.session.distance_ly),
            ),
            ("Visited history", visited),
            ("Missed waypoints", skipped),
            ("Replot", "Commander review".into()),
        ];
        if self.active {
            pairs.push((
                "Planned jumps",
                self.jumps.map_or(UNK.into(), |v| v.to_string()),
            ))
        }
        l.facts(ui, &pairs);
        system::note(
            ui,
            c,
            "A system visit does not confirm the objective task. Missing journal evidence leaves a visit unverified.",
        );
        ui.add_space(8.);
        navigation(ui, self.g, self.plan, advice, mission);
        if let Some(plan) = self.plan.filter(|p| self.active && p.carrier().is_none())
            && let (Some(next), Some(end)) = (plan.remaining().first(), journal(self.g).last())
            && !next.system.eq_ignore_ascii_case(&end.star_system)
        {
            let ahead = journal(self.g).iter().any(|h| h.star_system.eq_ignore_ascii_case(&next.system));
            if !ahead {
                callout(ui, c, true, &format!("Recorded route ends at {} without the next waypoint {}. Check for a detour in Navigation.",
                    end.star_system, next.system));
            }
        }
        if let Some(p) = self.plan {
            ui.label(
                RichText::new(format!(
                    "{} · {} · {}",
                    p.kind,
                    if p.complete() {
                        p.end_label()
                    } else {
                        "Companion plan"
                    },
                    p.summary
                ))
                .strong(),
            );
            for (i, w) in p.waypoints.iter().take(p.processed()).enumerate() {
                let status = if p.visited(i) {
                    "Visited"
                } else if p.optional(i) {
                    "Passed · optional"
                } else if p.required_stops() {
                    "Skipped · still required"
                } else { "Skipped" };
                system::note(ui, c, format!("{} · {status} · {}", i + 1, w.system));
            }
        }
        for (i, h) in plot.iter().enumerate() {
            if i >= cut && !self.active {
                break;
            }
            let label = if i >= cut {
                "Journal route"
            } else if i == 0 {
                "Plotted origin"
            } else if visits.binary_search(&i).is_ok() {
                "Visited"
            } else if i + 1 == cut && matches_location(self.g, h) {
                "Matched location"
            } else if visits.last().is_some_and(|last| *last > i) {
                "Passed · no matched jump"
            } else {
                "Earlier · unverified"
            };
            system::note(
                ui,
                c,
                format!("{label} · {} · {}", h.star_system, h.star_class),
            );
        }
    }
    fn fuel_source(&self) -> String {
        if self.tank.main.is_none() {
            return "Main tank unknown".into();
        }
        if self.tank.ratio().is_none() {
            return format!("{} · {} · capacity missing or incompatible · no ratio", self.tank.source, stamp(self.tank.at));
        }
        format!(
            "{} · {} · {}",
            self.tank.source,
            if self.tank.observed {
                "observed"
            } else {
                "retained"
            },
            stamp(self.tank.at)
        )
    }
    fn refuel(&self, ui: &mut Ui, l: LayoutSpec) {
        system::grid(ui, 4, |ui, i| self.fuel_group(ui, l, i));
    }
    fn fuel_group(&self, ui: &mut Ui, l: LayoutSpec, i: usize) {
        let c = l.0;
        let f = &self.fuel;
        let count = |n: usize| {
            if self.ahead > 0 {
                n.to_string()
            } else {
                UNK.into()
            }
        };
        let carrier = self
            .plan
            .is_some_and(|p| self.active && p.carrier().is_some());
        match i {
            0 => l.group(ui, "Fuel & range", |ui| {
                let (_, r) = ui.allocate_space(vec2(ui.available_width(), 22.));
                self.fuel_bar(ui, r, c);
                ui.add_space(8.);
                let range = self.g.fleet.current().map(|s| s.max_jump_range).filter(|v| !carrier && v.is_finite() && *v > 0.);
                let estimate = if carrier {
                    Err("Ship fuel cannot be used for carrier jumps.")
                } else if !self.active && !self.verified {
                    Err("Confirm the current route in game before relying on a fuel estimate.")
                } else {
                    self.next().ok_or("No remaining jump.").and_then(|n|
                        nav::refill::next_leg(self.g, self.fuel_sample, &n.w))
                };
                let tonnes = |n: f64| format!("{n:.2} t");
                l.facts(
                    ui,
                    &[
                        ("Recorded max range", ly(range)),
                        ("Next burn estimate", estimate.map_or_else(|_| UNK.into(), |v| tonnes(v.0))),
                        ("Arrival fuel estimate", estimate.map_or_else(|_| UNK.into(), |v| tonnes(v.1))),
                        ("10% comparison floor", estimate.map_or_else(|_| UNK.into(), |v| tonnes(v.2))),
                    ],
                );
                system::note(ui, c, self.fuel_source());
                system::note(
                    ui,
                    c,
                    match estimate {
                        Ok(_) => "Single unboosted jump only. Check the selected reserve and detours in Navigation.",
                        Err(reason) => reason,
                    },
                );
            }),
            1 => l.group(ui, "Refueling evidence", |ui| {
                l.facts(
                    ui,
                    &[
                        ("Scoopable arrivals", count(f.scoopable)),
                        ("Non-scoopable arrivals", count(f.non_scoopable)),
                        ("Longest known non-scoop run", count(f.longest_non_scoopable)),
                        ("Unknown classifications", count(f.unknown)),
                    ],
                );
                if self.active {
                    system::note(ui, c, "Planner flags and classes describe waypoints only. Intermediate jumps may be missing.");
                }
                system::note(ui, c, "Unknowns interrupt the known run. Never count them as safe. Verify station services and pad access before relying on refueling.");
            }),
            2 => l.group(ui, "Stellar classification reference", |ui| {
                let rows = [
                    ["O B A F G K M", "Scoopable"],
                    ["L T Y", "Not scoopable"],
                    ["N · neutron", "Jet boost candidate · readiness unverified"],
                    ["D · white dwarf", "Distinct exclusion zone hazard · boost unverified"],
                    ["Unknown", "No safe assumption"],
                ]
                .map(|pair| pair.map(str::to_owned).to_vec());
                l.columns_table(ui, &["Class", "Scoopability / caution"], &rows, false, &[0.35, 0.65]);
            }),
            _ => l.group(ui, "Boost & recovery", |ui| {
                system::note(ui, c, "Open Navigation and choose Compare route and refill detours for unboosted estimates. Check hazards and access in game. Replotting requires your selection.")
            }),
        }
    }
    fn evidence(&self, ui: &mut Ui, l: LayoutSpec) {
        let g = self.g;
        let ts = g
            .route_clear_at
            .or(g.route_pending_at)
            .or_else(|| g.route_record.as_ref().map(|r| r.timestamp));
        let location = if self.replay {
            "Replay"
        } else if g.location.hyperspace {
            "In transit"
        } else if self.current {
            "Current"
        } else {
            "Retained / unknown"
        };
        system::grid(ui, 2, |ui, i| {
            if i == 0 {
                l.group(ui, "Source and freshness", |ui| {
                    l.facts(
                        ui,
                        &[
                            ("Route record", self.source()),
                            (
                                "Location",
                                format!(
                                    "{location} · {} · {}",
                                    g.location.system,
                                    stamp(g.location.last_arrival)
                                ),
                            ),
                            ("Fuel", self.fuel_source()),
                            (
                                "NavRoute observation",
                                ts.map_or("Time unknown".into(), stamp),
                            ),
                            (
                                "Current route verified",
                                if self.verified {
                                    "Matched journal location"
                                } else {
                                    "No"
                                }
                                .into(),
                            ),
                            ("Community lookups", "None by this panel".into()),
                            (
                                "Snapshot admission",
                                self.snapshot.map_or("Not checked".into(), |s| match s {
                                    SnapshotStatus::Current if self.replay => {
                                        "Accepted replay".into()
                                    }
                                    SnapshotStatus::Current if !self.current => {
                                        "Accepted record".into()
                                    }
                                    _ => format!("{s:?}"),
                                }),
                            ),
                            ("Journal revision", g.nav_route_revision.to_string()),
                        ],
                    );
                    if let Some(p) = self.plan {
                        system::note(
                            ui,
                            l.0,
                            format!(
                                "{} · plan time unknown · {}",
                                p.kind,
                                if p.web_url.is_empty() {
                                    "No route link recorded"
                                } else {
                                    &p.web_url
                                }
                            ),
                        );
                    }
                    system::note(
                        ui,
                        l.0,
                        "Times are local. A missing origin proves neither deviation nor arrival.",
                    );
                })
            } else {
                l.group(ui, "Integration boundary", |ui| {
                    system::note(
                        ui,
                        l.0,
                        "Navigation supplies waypoints and scoop classifications. A companion plan takes precedence until complete. It does not plot the game route or activate a mission.",
                    );
                    ui.add_space(8.);
                    system::note(ui, l.0, "No provider calls, game commands or route changes here. Fuel forecasts, boost safety, route deviation and recovery are unverified.");
                })
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interaction::Screen;
    fn game() -> GameState {
        let mut g = GameState::default();
        g.location.system_address = 1;
        g.location.system = "Start".into();
        g.location.star_pos = Some([0.; 3]);
        g.nav_route = ["K", "L", "", "N", "DA", "G"]
            .into_iter()
            .enumerate()
            .map(|(i, class)| RouteHop {
                star_system: if i == 0 {
                    "Start".into()
                } else {
                    format!("Stop {i}")
                },
                star_class: class.into(),
                system_address: i as u64 + 1,
                star_pos: [10. * i as f64, 0., 0.],
            })
            .collect();
        g
    }
    fn view(g: &GameState) -> View<'_> {
        View::new(g, None, &Source::Offline, false, true, false, None)
    }
    #[test]
    fn neutron_guidance_follows_remaining_route() {
        let mut g = game();
        assert!(view(&g).risk().contains("Neutron ahead"));
        g.nav_route.truncate(3);
        assert!(!view(&g).risk().contains("Neutron ahead"));
    }
    #[test]
    fn origin_scope_and_remaining_evidence() {
        let mut g = game();
        let v = view(&g);
        assert_eq!(
            (
                v.total,
                v.ahead,
                v.fuel.scoopable,
                v.fuel.unknown,
                v.fuel.longest_non_scoopable
            ),
            (Some(50.), 5, 1, 1, 2)
        );
        assert!(!v.verified);
        g.location.system_address = 0;
        g.nav_route[0].system_address = 0;
        assert_eq!(view(&g).ahead, 6);
        assert_eq!(view(&g).total, None);
        g.location.system_address = 6;
        g.location.system = "Stop 5".into();
        assert!(view(&g).arrived);
        g.location.system_address = 99;
        assert!(!view(&g).arrived);
        g.nav_route.clear();
        g.route_clear_at = Some(Timestamp(10));
        assert_eq!(view(&g).state(), "Cleared");
    }
    #[test]
    fn pending_plot_has_no_destination_or_copy_target() {
        let mut g = game();
        g.nav_route.clear();
        g.route_pending_at = Some(Timestamp(11));
        assert_eq!(view(&g).state(), "Unverified");
        assert_eq!(view(&g).dest(), "Awaiting route file");
        assert!(view(&g).next().is_none());
    }

    #[test]
    fn carrier_plan_and_occurrence_binding() {
        let mut g = game();
        let mut waypoints = nav::active_route(&g, None);
        waypoints[2].system = waypoints[0].system.clone();
        waypoints[0].jumps = 3;
        waypoints[1].jumps = 0;
        let mut p = PlannedRoute::new("Carrier", String::new(), String::new(), waypoints);
        let planned = |p: &PlannedRoute| {
            let v = View::new(&g, Some(p), &Source::Offline, false, true, false, None);
            (v.ahead, v.total, v.jumps)
        };
        assert_eq!(planned(&p), (5, None, None));
        let mut state = Selection::default();
        let v = View::new(&g, Some(&p), &Source::Offline, false, true, false, None);
        state.bind(&v);
        state.stop = Some(v.nodes[2].id);
        state.tab = 1;
        p.advance("Stop 1");
        let v = View::new(&g, Some(&p), &Source::Offline, false, true, false, None);
        state.bind(&v);
        assert_eq!(state.stop, Some(v.nodes[1].id));
        assert_eq!(state.tab, 1);
        p.advance("Stop 5");
        let v = View::new(&g, Some(&p), &Source::Offline, false, true, false, None);
        state.bind(&v);
        assert!(!v.active);
        assert_eq!(state.tab, 0);
        state.stop = Some(v.nodes[4].id);
        g.nav_route_revision += 1;
        state.bind(&view(&g));
        assert_eq!(state.stop.unwrap().index, 1);
        g.nav_route[3].star_pos[0] = f64::NAN;
        assert_eq!(view(&g).total, None);
    }
    #[test]
    fn only_admitted_session_matches_are_current() {
        let mut g = game();
        g.journal_arrival_in_session = true;
        g.session.start = Timestamp(100);
        g.location.last_arrival = Timestamp(101);
        g.route_record = Some(std::sync::Arc::new(
            nexus_journal::companion::NavRouteFile {
                timestamp: Timestamp(102),
                route: g.nav_route.clone(),
                ..Default::default()
            },
        ));
        let check = |g: &GameState, status| {
            View::new(g, None, &Source::Offline, true, false, false, Some(status)).verified
        };
        assert!(check(&g, SnapshotStatus::Current));
        assert!(!check(&g, SnapshotStatus::Stale));
        g.location.hyperspace = true;
        assert!(!check(&g, SnapshotStatus::Current));
        g.location.hyperspace = false;
        g.game_closed = true;
        assert!(!check(&g, SnapshotStatus::Current));
    }
    #[test]
    fn consumed_origin_does_not_skip_a_return_visit() {
        let mut g = game();
        g.nav_route.push(g.nav_route[0].clone());
        g.route_record = Some(std::sync::Arc::new(
            nexus_journal::companion::NavRouteFile {
                route: g.nav_route.clone(),
                ..Default::default()
            },
        ));
        g.nav_route.remove(0);
        let v = view(&g);
        assert_eq!(v.ahead, 6);
        assert!(!v.arrived);
        assert_ne!(v.nodes[0].id, v.nodes[6].id);
    }
    #[test]
    fn scoped_fuel() {
        use nexus_journal::companion::{Status, StatusFuel};
        let mut g = game();
        g.fleet.current_ship_id = Some(4);
        let source = Source::Reading {
            data: std::sync::Arc::new(Status {
                timestamp: Timestamp::now(),
                fuel: Some(StatusFuel {
                    main: Some(0.),
                    reservoir: 0.,
                }),
                ..Default::default()
            }),
            received: Timestamp::now(),
            process: Some(true),
            retained: None,
        };
        assert_eq!(monitor::tank(&g, &source, true).ratio(), None);
        g.fleet.measurements.fuel_capacity = Some(32.);
        assert_eq!(monitor::tank(&g, &source, true).ratio(), Some(0.));
        assert_eq!(crate::pages::dashboard::navigation_fuel(&g, &source, true).unwrap().0, 0.);
        assert!(crate::pages::dashboard::navigation_fuel(&g, &source, false).is_none());
        assert_eq!(crate::pages::dashboard::navigation_heat(&source), Some(false));
        assert_eq!(crate::pages::dashboard::navigation_heat(&Source::Offline), None);
        let mut v = view(&g);
        v.tank = monitor::tank(&g, &source, true);
        assert!(v.tank.observed);
        let mut screen = Screen::new(244., 60.);
        screen.settle(|ui| {
            let c = Colors::new(ui.ctx().theme(), Default::default(), false);
            v.fuel_bar(ui, ui.available_rect_before_wrap(), c);
        });
        screen.whole("Observed fuel");
        screen.whole("0.0 / 32 t");
        g.location.in_srv = true;
        assert_eq!(monitor::tank(&g, &source, true).main, None);
        g.fleet.measurements.fuel = Some(16.);
        g.fleet.measurements.fuel_observed_at = Timestamp(125);
        let t = monitor::tank(&g, &source, true);
        assert!(!t.observed);
        assert_eq!(t.at, Timestamp(125));
        assert_eq!(t.ratio(), Some(0.5));
    }
    #[test]
    fn long_route_window_and_scope_reset() {
        let mut g = game();
        for i in 6..40 {
            g.nav_route.push(RouteHop {
                star_system: format!("Long stop {i}"),
                system_address: i + 1,
                star_class: "K".into(),
                ..Default::default()
            });
        }
        let mut selection = Selection::default();
        let v = view(&g);
        selection.bind(&v);
        selection.stop = Some(v.nodes[39].id);
        let mut screen = Screen::new(530., 600.);
        // Match the enclosing dashboard inspector.
        screen.ctx.style_mut_of(screen.ctx.theme(), |s| s.scroll_animation = egui::style::ScrollAnimation::none());
        screen.settle(|ui| {
            let c = Colors::new(ui.ctx().theme(), Default::default(), false);
            v.sequence(ui, LayoutSpec(c), &mut selection);
        });
        screen.whole("of 40");
        screen.whole("omitted");
        let mut draw = |ui: &mut Ui| {
            let c = Colors::new(ui.ctx().theme(), Default::default(), false);
            v.sequence(ui, LayoutSpec(c), &mut selection);
        };
        screen.click("Previous stop", &mut draw);
        screen.settle(&mut draw);
        screen.rect("Long stop 38");
        screen.click("Last stop", &mut draw);
        screen.settle(&mut draw);
        screen.rect("Long stop 39");
        screen.settle(|ui| {
            let c = Colors::new(ui.ctx().theme(), Default::default(), false);
            let rect = ui.allocate_space(vec2(510., 60.)).1;
            v.graph(ui, rect, c, None);
        });
        screen.whole("omitted");
        assert_eq!(selection.stop, Some(v.nodes[39].id));
        g.cmdr.fid = "Another".into();
        selection.bind(&view(&g));
        assert_eq!(selection.stop.unwrap().index, 1);
    }
    #[test]
    fn itinerary_shows_missed_required_occurrence_and_route_divergence() {
        let g = game();
        let mut stops = nav::active_route(&g, None);
        stops[0].system = "Remote".into();
        let mut p = PlannedRoute::new("Exobiology", String::new(), String::new(), stops);
        p.advance("Stop 2");
        let v = View::new(&g, Some(&p), &Source::Offline, false, true, false, None);
        assert_eq!(v.next().unwrap().id.index, 0);
        let mut screen = Screen::new(750., 950.);
        screen.settle(|ui| {
            let c = Colors::new(ui.ctx().theme(), Default::default(), false);
            v.progress(ui, LayoutSpec(c), None, None);
        });
        screen.rect("1 matched stop");
        screen.rect("Skipped · still required · Remote");
        screen.rect("Visited · Stop 2");
        screen.rect("Recorded route ends at Stop 5 without the next waypoint Remote");
    }

    #[test]
    fn m1_travel_watch_keeps_scope_and_copy_target() {
        let mut g = game();
        g.session.start = Timestamp(10);
        g.session.jumps = 7;
        g.session.distance_ly = 117.5;
        g.session.systems_visited = 6;
        let (_, mut memory) = crate::objectives::plan::mapping_fixture();
        crate::objectives::populate_mission_fixture(&mut memory, false);
        let m = memory.current_mission(memory.active.unwrap()).unwrap();
        let mut screen = Screen::new(800., 1300.);
        let v = view(&g);
        let mut selection = Selection::default();
        selection.bind(&v);
        let mut draw = |ui: &mut Ui| {
            let c = Colors::new(ui.ctx().theme(), Default::default(), false);
            for i in [1, 2, 3] {
                v.itinerary(ui, LayoutSpec(c), &mut selection, None, Some(&m), i);
            }
        };
        screen.settle(&mut draw);
        for label in [
            "SESSION JUMPS",
            "117.5 ly",
            "SYSTEMS VISITED",
            "Accepted stop",
            "Route ends at Stop 5",
        ] {
            screen.rect(label);
        }
        let link = screen
            .text
            .iter()
            .rev()
            .find(|(s, _, _, _)| s == "Stop 1")
            .unwrap()
            .1;
        screen.click_at(link.center(), &mut draw);
        assert_eq!(screen.copied, ["Stop 1"]);
    }

    #[test]
    fn m1_transit_card_keeps_warning_until_arrival_after_clear() {
        use nexus_journal::{Event, EventCtx, raw::scan_line};
        let mut g = game();
        let mut alerts = nexus_model::Alerts::live();
        let mut apply = |g: &mut GameState, line: &str| {
            let (ts, name) = scan_line(line).unwrap();
            g.apply(&EventCtx { ts, name, line, live: true }, &Event::parse(name, line).unwrap(), &mut alerts);
        };
        apply(&mut g, r#"{"timestamp":"2026-12-10T19:25:02Z","event":"StartJump","JumpType":"Hyperspace","StarSystem":"Long Survey Sector AB-C d12-12345","SystemAddress":12345,"StarClass":"N"}"#);
        apply(&mut g, r#"{"timestamp":"2026-12-10T19:25:03Z","event":"NavRouteClear"}"#);
        let v = view(&g);
        assert_eq!(v.next_name(), "Long Survey Sector AB-C d12-12345");
        let mut screen = Screen::new(238., 154.);
        screen.settle(|ui| {
            let c = Colors::new(ui.ctx().theme(), Default::default(), false);
            v.card(ui, ui.available_rect_before_wrap(), c, &mut Selection::default(), &mut None);
        });
        screen.whole("Neutron star · awaiting arrival");
        assert!(screen.rect("Long Survey Sector AB-C d12-12345").height() > 18.);
        apply(&mut g, r#"{"timestamp":"2026-12-10T19:25:04Z","event":"FSDJump","StarSystem":"Long Survey Sector AB-C d12-12345","SystemAddress":12345,"StarPos":[1,2,3],"JumpDist":15.0}"#);
        assert_eq!(view(&g).state(), "Cleared");
        assert!(!view(&g).risk().contains("awaiting"));
    }

    #[test]
    fn m1_retained_tank_and_paused_risk_remain_scoped() {
        let mut g = game();
        g.location.landed = true;
        g.fleet.measurements.fuel = Some(16.);
        g.fleet.measurements.fuel_capacity = Some(32.);
        let v = view(&g);
        assert!(v.paused && !v.tank.observed);
        assert_eq!(v.tank.ratio(), Some(0.5));
        assert!(v.fuel_source().contains("retained"));
        let mut screen = Screen::new(242., 267.);
        let mut state = Selection::default();
        screen.settle(|ui| {
            let c = Colors::new(ui.ctx().theme(), Default::default(), false);
            v.card(ui, ui.available_rect_before_wrap(), c, &mut state, &mut None);
        });
        assert!(screen.rect("Check fuel").height() <= 28.);
        assert_eq!(screen.rect("Neutron"), screen.rect("Check fuel"));
        screen.whole("Last recorded fuel");
        g.fleet.measurements.fuel_capacity = Some(8.);
        assert!(view(&g).fuel_source().contains("no ratio"));
    }

    #[test]
    fn m1_compact_route_keeps_workspace_and_inspector_distinct() {
        let mut screen = Screen::new(182., 195.);
        let g = game();
        let v = view(&g);
        let mut state = Selection::default();
        state.bind(&v);
        let workspace = std::cell::Cell::new(false);
        let details = std::cell::Cell::new(false);
        let mut draw = |ui: &mut Ui| {
            let c = Colors::new(ui.ctx().theme(), Default::default(), false);
            let mut dest = None;
            if v.card(ui, ui.available_rect_before_wrap(), c, &mut state, &mut dest) {
                details.set(true);
            }
            if matches!(dest, Some(Action::Open(Page::Navigation))) { workspace.set(true); }
        };
        screen.settle(&mut draw);
        screen.click("Open", &mut draw);
        assert!(workspace.get() && !details.get());
        screen.click("NAVIGATION", &mut draw);
        assert!(details.get());
    }

    #[test]
    fn m1_route_footer_opens_terms_and_navigation() {
        let mut screen = Screen::new(400., 340.);
        let g = game();
        let v = view(&g);
        let mut state = Selection::default();
        state.bind(&v);
        let terms = std::cell::Cell::new(false);
        let workspace = std::cell::Cell::new(false);
        let mut draw = |ui: &mut Ui| {
            let c = Colors::new(ui.ctx().theme(), Default::default(), false);
            let mut dest = None;
            if v.card(
                ui,
                ui.available_rect_before_wrap(),
                c,
                &mut state,
                &mut dest,
            ) {
                terms.set(state.explain);
            }
            if matches!(dest, Some(Action::Open(Page::Navigation))) {
                workspace.set(true);
            }
        };
        screen.settle(&mut draw);
        screen.click("Explain terms", &mut draw);
        assert!(terms.get());
        screen.click("Navigation workspace", &mut draw);
        assert!(workspace.get());
        assert!(screen.copied.is_empty());
    }

    #[test]
    fn track_and_table_select_the_same_record() {
        let mut screen = Screen::new(720., 640.);
        let g = game();
        let v = view(&g);
        let mut state = Selection::default();
        state.bind(&v);
        let opened = std::cell::Cell::new(false);
        let pick = std::cell::Cell::new(None);
        let mut draw = |ui: &mut Ui| {
            let c = Colors::new(ui.ctx().theme(), Default::default(), false);
            let (_, r) = ui.allocate_space(vec2(390., 280.));
            if v.card(ui, r, c, &mut state, &mut None) {
                opened.set(true);
            }
            v.sequence(ui, LayoutSpec(c), &mut state);
            pick.set(state.stop);
        };
        screen.settle(&mut draw);
        let pt = screen.rect("DA").center();
        screen.click_at(pt, &mut draw);
        assert!(opened.get());
        assert_eq!(pick.get(), Some(v.nodes[4].id));
        screen.click("Stop 2", &mut draw);
        assert_eq!(pick.get(), Some(v.nodes[2].id));
        let neutron = screen
            .text
            .iter()
            .find(|(s, rect, _, _)| s == "N" && rect.top() > 280.)
            .unwrap()
            .1;
        screen.click_at(neutron.center() + vec2(0., 20.), &mut draw);
        assert_eq!(pick.get(), Some(v.nodes[3].id));
        assert!(screen.copied.is_empty());
    }
}
