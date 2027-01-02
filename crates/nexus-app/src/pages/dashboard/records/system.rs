//! Current System. Bind journal evidence before choosing a display density.
use super::super::board::Level;
use super::*;
use crate::pages::navigation::class_fuel_evidence;
use egui::StrokeKind;
use nexus_model::{
    exploration::{Body, BodyKind, SystemScan, interesting},
    location::{StationInfo, distance},
};
const UNK: &str = "Unknown";
pub(super) const TABS: [&str; 6] = [
    "Overview",
    "Stars & bodies",
    "Stations",
    "Factions & conflicts",
    "Signals & opportunities",
    "Evidence",
];

fn value(s: &str) -> String {
    if s.trim().is_empty() {
        UNK.into()
    } else {
        s.into()
    }
}
fn list(items: &[String]) -> String {
    value(&items.join(", "))
}
fn count(n: usize) -> String {
    match n {
        0 => UNK.into(),
        1 => "1 record".into(),
        _ => format!("{n} records"),
    }
}
fn quantity(n: Option<f64>, unit: &str) -> String {
    n.map_or_else(|| UNK.into(), |n| format!("{n:.2} {unit}"))
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Scope {
    Current,
    Replay,
    Retained,
    Transit,
    Unknown,
}
impl Scope {
    fn read(gs: &GameState, live: bool, replay: bool) -> Self {
        let loc = &gs.location;
        let id = loc.system_address;
        if loc.system.is_empty() || id == 0 {
            Scope::Unknown
        } else if loc.hyperspace {
            Scope::Transit
        } else if replay {
            Scope::Replay
        } else if live
            && gs.journal_arrival_in_session
            && !gs.game_closed
            && gs.session.active()
            && !gs.session.start.is_zero()
            && loc.last_arrival >= gs.session.start
        {
            Scope::Current
        } else {
            Scope::Retained
        }
    }

    fn short(self) -> &'static str {
        match self {
            Self::Replay => "Replay",
            Self::Transit => "Last system",
            Self::Unknown => "Unverified",
            _ => self.label(),
        }
    }
    fn label(self) -> &'static str {
        match self {
            Self::Current => "Current system",
            Self::Replay => "Replay · recorded location",
            Self::Retained => "Last recorded",
            Self::Transit => "In hyperspace · last system",
            Self::Unknown => "Location unverified",
        }
    }
}

pub(in crate::pages::dashboard) fn location_label(gs: &GameState, live: bool) -> &'static str {
    Scope::read(gs, live, crate::launch::isolated()).label()
}

pub(in crate::pages::dashboard) struct View<'a> {
    gs: &'a GameState,
    pub(super) scan: Option<&'a SystemScan>,
    pub(super) station: Option<&'a StationInfo>,
    primary: Option<&'a Body>,
    class: Option<&'a str>,
    class_source: &'static str,
    scope: Scope,
    survey: bool,
}

#[derive(Default)]
pub(in crate::pages::dashboard) struct Selection {
    key: Option<(u64, String)>,
    pub(super) tab: usize,
    body: Option<(u64, u32)>,
    explain: bool,
    #[cfg(debug_assertions)]
    bottom: bool,
}

impl Selection {
    pub(in crate::pages::dashboard) fn bind(&mut self, view: &View<'_>) {
        let address = view.address();
        if self
            .key
            .as_ref()
            .is_none_or(|(id, name)| *id != address || name != &view.gs.location.system)
        {
            *self = Self {
                key: Some((address, view.gs.location.system.clone())),
                ..Default::default()
            };
        }
        if self.selected(view).is_none() {
            self.body = view
                .scan
                .and_then(|s| s.bodies.keys().next().map(|&id| (address, id)));
        }
    }
    pub(super) fn open_record(&mut self, view: &View<'_>, tab: usize, body: Option<u32>) {
        self.bind(view);
        self.tab = tab;
        if let Some(id) = body
            && view.scan.is_some_and(|s| s.bodies.contains_key(&id))
        {
            self.body = Some((view.address(), id));
        }
    }

    fn selected<'a>(&self, v: &View<'a>) -> Option<&'a Body> {
        let (address, id) = self.body?;
        v.scan.filter(|s| s.address == address)?.bodies.get(&id)
    }
    #[cfg(debug_assertions)]
    pub(in crate::pages::dashboard) fn preview(&mut self, ctx: &egui::Context, view: &View<'_>) {
        if let Some(mode) = ctx.data(|d| d.get_temp::<String>(Id::new("system-preview"))) {
            self.bottom = mode == "selection";
            self.tab = if self.bottom {
                1
            } else {
                mode.parse::<usize>().unwrap_or(0).min(5)
            };
            if self.bottom {
                self.body = view
                    .scan
                    .and_then(|s| s.bodies.keys().nth(1).map(|&id| (s.address, id)));
            }
        }
    }
}

impl<'a> View<'a> {
    pub(in crate::pages::dashboard) fn new(
        gs: &'a GameState,
        live: bool,
        replay: bool,
        survey: bool,
    ) -> Self {
        let loc = &gs.location;
        let id = loc.system_address;
        let scope = Scope::read(gs, live, replay);
        let matches = |address, name: &str| {
            id != 0 && address == id && (name.is_empty() || loc.system.eq_ignore_ascii_case(name))
        };
        let station = loc
            .station
            .as_ref()
            .filter(|s| matches(s.system_address, &s.system));
        let scan = matching_scan(gs);
        // Distance defaults to zero for an incomplete Scan. Require the arrival
        // star's conventional primary name as well, never an arbitrary secondary.
        let primary = scan.and_then(|s| {
            s.bodies.values().find(|b| {
                b.has_scan
                    && b.star_type.is_some()
                    && b.distance_ls == 0.
                    && (b.name == loc.system
                        || b.name.strip_suffix(" A") == Some(loc.system.as_str()))
            })
        });
        let mut routes = gs.nav_route.iter()
            .filter(|r| matches(r.system_address, &r.star_system) && !r.star_class.trim().is_empty());
        let (class, class_source) = if let Some(r) = routes.next() {
            let class = r.star_class.trim();
            if routes.any(|other| !other.star_class.trim().eq_ignore_ascii_case(class)) {
                (None, "Conflicting route classes")
            } else {
                (Some(class), "Matching route entry")
            }
        } else if let Some(b) = primary {
            (
                b.star_type.as_deref().filter(|s| !s.is_empty()),
                "Recorded primary scan",
            )
        } else {
            if let Some(class)=gs.recorded_arrival_class(){
                (Some(class),"Recorded jump · matched departure and arrival")
            }else{(None, "No matching arrival class")}
        };
        Self {
            gs,
            scan,
            station,
            primary,
            class,
            class_source,
            scope,
            survey,
        }
    }
    pub(super) fn address(&self) -> u64 {
        self.gs.location.system_address
    }
    fn name(&self) -> &str {
        if self.gs.location.system.is_empty() {
            "System unknown"
        } else {
            &self.gs.location.system
        }
    }
    fn docked_station(&self) -> Option<&StationInfo> {
        self.station.filter(|s| crate::station::station_time(self.gs, s).is_some())
    }
    fn place(&self) -> String {
        let loc = &self.gs.location;
        if let Some(st) = self.docked_station() {
            return st.display_name().into();
        }
        if self.survey && !loc.landed && !loc.on_foot {
            return "FSS survey record".into();
        }
        if let Some(body) = &loc.body {
            return body.clone();
        }
        self.situation()
    }
    pub(super) fn situation(&self) -> String {
        let l = &self.gs.location;
        if l.hyperspace {
            return "In hyperspace · last observed system".into();
        }
        if l.docked {
            return self.docked_station().map_or_else(
                || "Docking location unverified".into(),
                |st| format!("Docked · {}", known(&st.station_type)),
            );
        }
        if l.system.is_empty() {
            return "No verified location".into();
        }
        if l.on_foot {
            return "On foot".into();
        }
        if l.in_srv {
            return "In SRV".into();
        }
        if self.survey && l.supercruise {
            return "Supercruise · survey record".into();
        }
        l.situation()
    }
    fn class_name(&self) -> String {
        self.class
            .map_or_else(|| "Star class unknown".into(), |s| format!("{s}-class"))
    }
    fn scoop(&self) -> &'static str {
        match (
            self.class.and_then(class_fuel_evidence),
            self.scope == Scope::Current,
        ) {
            (None, _) => "Scoopability unknown",
            (Some(true), true) => "Scoopable",
            (Some(false), true) => "Non-scoopable",
            (Some(true), false) => "Scoopable · recorded",
            (Some(false), false) => "Non-scoopable · recorded",
        }
    }
    fn economy(&self) -> String {
        let i = &self.gs.location.info;
        if i.second_economy.is_empty() || i.second_economy == "None" {
            value(&i.economy)
        } else {
            format!("{} / {}", known(&i.economy), i.second_economy)
        }
    }
    fn population(&self) -> String {
        let n = self.gs.location.info.population;
        if n == 0 {
            UNK.into()
        } else {
            nexus_data::names::group_unsigned(n)
        }
    }
    fn coverage(&self) -> String {
        let Some(s) = self.scan else {
            return UNK.into();
        };
        let total = s
            .fss_body_count
            .filter(|&n| n > 0)
            .map_or("?".into(), |n| n.to_string());
        if s.bodies.is_empty() && total == "?" {
            return UNK.into();
        }
        format!("{} / {total}", s.scanned_bodies())
    }
    fn facts(&self) -> [(&'static str, String); 4] {
        let i = &self.gs.location.info;
        if self.survey {
            let candidates = self.scan.map_or(0, |s| {
                s.bodies.values().filter(|b| b.bio_signals > 0).count()
            });
            [
                ("Survey coverage", format!("{} scanned", self.coverage())),
                (
                    "Bio candidates",
                    if candidates > 0 {
                        format!("{candidates} reported bodies")
                    } else {
                        UNK.into()
                    },
                ),
                ("Security", value(&i.security)),
                ("Economy", self.economy()),
            ]
        } else {
            [
                ("Security", value(&i.security)),
                ("Government", value(&i.government)),
                ("Economy", self.economy()),
                ("Allegiance", value(&i.allegiance)),
            ]
        }
    }
    fn source(&self) -> String {
        let scope = self.scope.label();
        if self.survey {
            format!("{scope} · {} scanned", self.coverage())
        } else {
            format!("{scope} · partial catalog")
        }
    }
    pub(in crate::pages::dashboard) fn height(&self, ui: &Ui) -> f32 {
        let line = |font| {
            ui.painter()
                .layout_no_wrap("Mg".into(), font, Color32::WHITE)
                .size()
                .y
        };
        let i = &self.gs.location.info;
        // With no catalog or political detail the reference uses a shorter
        // summary at the constrained breakpoint, leaving room for Navigation.
        if ui.ctx().content_rect().width() <= 1100.
            && self.class.is_none()
            && !self.survey
            && i.security.is_empty()
            && i.government.is_empty()
            && i.economy.is_empty()
            && i.allegiance.is_empty()
        {
            return 160.;
        }
        let facts = 2. * (line(FontId::proportional(10.)) + line(display(11.)) + 2.) + 5.;
        let identity =
            (line(display(16.)) + line(display(12.)) + line(FontId::proportional(11.)) + 7.)
                .max(52.);
        (34. + 18. + identity + 9. + facts + 7. + 14. + 8. + 13.).max(223.)
    }
}

// SVG geometry from the R12 stellar symbol and the schematic body buttons.
// Only raster masks are cached. Names and journal readings never enter the cache.
#[derive(Clone, Copy, Debug, Hash)]
enum Symbol {
    Star(&'static str),
    Rock,
    Gas,
    Unknown,
}
impl Symbol {
    fn star(class: Option<&str>) -> Self {
        Self::Star(match class.and_then(|s| s.chars().next()) {
            Some('K') => "#ed9a53",
            Some('M') => "#dc7654",
            Some('F') => "#f8ecc9",
            Some('G') => "#f6cb65",
            _ => "#8692a1",
        })
    }
    fn body(b: &Body) -> Self {
        match b.kind {
            BodyKind::Star => Self::star(b.star_type.as_deref()),
            BodyKind::Planet if b.has_scan && b.planet_class.is_some() => {
                if b.planet_class
                    .as_ref()
                    .is_some_and(|s| s.to_lowercase().contains("gas giant"))
                {
                    Self::Gas
                } else {
                    Self::Rock
                }
            }
            _ => Self::Unknown,
        }
    }
    fn paint(self, ui: &Ui, center: egui::Pos2, size: f32) {
        let px = (size * ui.ctx().pixels_per_point()).round() as u32;
        let id = Id::new(("system-symbol", self, px));
        let render = || {
            let shapes=match self{
    Self::Star(c)=>format!(r##"<defs><radialGradient id="s"><stop stop-color="#fff5db"/><stop offset=".55" stop-color="{c}"/><stop offset="1" stop-color="{c}" stop-opacity="0"/></radialGradient></defs><circle cx="40" cy="40" r="36" fill="none" stroke="#46525f" stroke-dasharray="2 4"/><circle cx="40" cy="40" r="30" fill="url(#s)"/><circle cx="40" cy="40" r="16" fill="{c}" opacity=".6"/><path d="M40 5v6m0 58v6M5 40h6m58 0h6" stroke="#586571"/>"##),
    Self::Unknown=>r##"<circle cx="40" cy="40" r="38" fill="none" stroke="#87939e" stroke-width="3" stroke-dasharray="7 6"/>"##.into(),
    Self::Gas|Self::Rock=>{
     let gradient=if matches!(self,Self::Gas){r##"<linearGradient id="s" x1="25%" y1="7%" x2="75%" y2="93%"><stop stop-color="#74756f"/><stop offset=".3" stop-color="#d3b083"/><stop offset=".4" stop-color="#766d60"/><stop offset=".65" stop-color="#d3b083"/><stop offset="1" stop-color="#4e514e"/></linearGradient>"##}else{r##"<radialGradient id="s" cx="32%" cy="29%" r="88%"><stop stop-color="#c1bdab"/><stop offset=".45" stop-color="#746b5f"/><stop offset=".85" stop-color="#2c333d"/></radialGradient>"##};
     format!(r##"<defs>{gradient}</defs><circle cx="40" cy="40" r="38" fill="url(#s)" stroke="#a09d90" stroke-width="3"/>"##)
    }
   };
            let svg = format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" width="{px}" height="{px}" viewBox="0 0 80 80">{shapes}</svg>"#
            );
            let image = egui_extras::image::load_svg_bytes(svg.as_bytes(), &Default::default())
                .expect("static system symbol");
            let tex = ui
                .ctx()
                .load_texture("system-symbol", image, egui::TextureOptions::LINEAR);
            ui.data_mut(|d| d.insert_temp(id, tex.clone()));
            tex
        };
        let texture = ui
            .data(|d| d.get_temp::<egui::TextureHandle>(id))
            .unwrap_or_else(render);
        ui.painter().image(
            texture.id(),
            Rect::from_center_size(center, Vec2::splat(size)),
            Rect::from_min_max(egui::Pos2::ZERO, pos2(1., 1.)),
            Color32::WHITE,
        );
    }
}

// Paint only whole lines that fit this tile. The accessible parent retains the
// complete identity even when an unusually long journal name needs an ellipsis.
pub(in crate::pages::dashboard) fn line_at(ui: &Ui, at: egui::Pos2, w: f32, text: &str, font: FontId, color: Color32) {
    if w <= 0. {
        return;
    }
    let mut job = egui::text::LayoutJob::simple(text.to_owned(), font, color, w);
    job.wrap.max_rows = 1;
    let g = ui.painter().layout_job(job);
    if g.elided {
        let rect = Rect::from_min_size(at - vec2(0., g.size().y / 2.), g.size());
        if ui.rect_contains_pointer(rect) {
            ui.interact(rect, ui.id().with(("full-line", at.x.to_bits(), at.y.to_bits())), egui::Sense::hover())
                .on_hover_text(text);
        }
    }
    ui.painter()
        .galley(at - vec2(0., g.size().y / 2.), g, color);
}

impl View<'_> {
    pub(in crate::pages::dashboard) fn card(
        &self,
        ui: &mut Ui,
        r: Rect,
        level: Level,
        c: Colors,
        dest: &mut Option<Action>,
    ) -> bool {
        let h = r.height();
        let w = r.width();
        let full = h >= 217. && w >= 235. && matches!(level, Level::Full | Level::Compact);
        let compact = !full && h >= 172. && w >= 205.;
        let summary = !full && !compact && h >= 126.;
        let pad = if full {
            11.
        } else if summary || compact {
            10.
        } else {
            6.
        };
        let place = self.place();
        let star = format!("{} · {}", self.class_name(), self.scoop());
        let facts = self.facts();
        let source = self.source();
        let name = format!(
            "Open system overview for {} · {place} · {star} · {source}",
            self.name()
        );
        let response = ui
            .interact(r, ui.id().with("Current system"), egui::Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(&name);
        response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &name));
        ui.painter().rect(
            r,
            6.,
            c.panel,
            Stroke::new(
                1.,
                if response.hovered() {
                    c.accent
                } else {
                    c.border
                },
            ),
            StrokeKind::Inside,
        );
        focus(ui, &response, c);
        let mut opened = response.clicked();
        let mut tile = child(ui, r);
        tile.set_clip_rect(ui.clip_rect().intersect(r));
        let ui = &tile;
        let x = r.left() + pad;
        let right = r.right() - pad;
        let head = if full {
            30.
        } else if compact || summary {
            29.
        } else if h >= 80. {
            23.
        } else {
            16.
        };
        let y = r.top() + head / 2.;
        let icon = w >= 165.;
        if icon {
            icons::paint(ui, "map", pos2(x + 8., y), 15., c.accent);
        }
        let title = x + if icon { 21. } else { 0. };
        let size = if w < 185. {
            9.
        } else if summary && w < 240. {
            10.
        } else {
            11.
        };
        tracked(
            ui,
            pos2(title, y),
            "CURRENT SYSTEM",
            bold(size),
            0.35,
            c.text,
        );
        let end = title + widgets::line_width(ui, "CURRENT SYSTEM", bold(size)) + 7.;
        let action_width = if summary { 57. } else { 70. };
        if right - end >= action_width {
            let button = |key: &str, label: &str, edge: f32, width: f32| {
                let rect =
                    Rect::from_center_size(pos2(edge - width / 2., y), vec2(width, head - 2.));
                let res = hit(ui, rect, key, label, None, true);
                if res.hovered() {
                    ui.painter().rect_filled(rect, 3., c.hover);
                }
                focus(ui, &res, c);
                tracked(
                    ui,
                    rect.left_center() + vec2(3., 0.),
                    label,
                    FontId::proportional(10.),
                    0.,
                    c.muted,
                );
                icons::paint(ui, "expand", pos2(edge - 7., y), 11., c.muted);
                res.clicked()
            };
            opened |= button(
                "overview",
                if summary { "Details" } else { "Overview" },
                right,
                action_width,
            );
            if right - end > 141. && button("explore", "Explore", right - 73., 65.) {
                *dest = Some(Action::Open(Page::Exploration));
            }
        }
        ui.painter()
            .hline(r.x_range(), r.top() + head, Stroke::new(1., c.border));
        let start = r.top()
            + head
            + if full {
                10.
            } else if compact || summary {
                6.
            } else {
                1.
            };
        let size = if full {
            52.
        } else if compact {
            40.
        } else {
            0.
        };
        let tx = if size > 0. {
            x + size + if full { 10. } else { 8. }
        } else {
            x
        };
        let tint = if self.scope == Scope::Current
            && self.class.and_then(class_fuel_evidence) == Some(true)
        {
            c.green
        } else {
            c.warn
        };
        if size > 0. {
            Symbol::star(self.class).paint(
                ui,
                pos2(x + size / 2., start + if full { 27. } else { 23. }),
                size,
            );
        }
        let star = if self.class.is_none() && !full {
            "Class & scoopability unknown".to_owned()
        } else {
            star
        };
        if !full && !compact && !summary {
            let row = (r.bottom() - start - 2.) / 3.;
            let font = (row * 0.81).clamp(8., 12.);
            let place = format!("{} · {place}", self.scope.short());
            if row >= 9.5 {
                line_at(
                    ui,
                    pos2(x, start + row * 0.5),
                    right - x,
                    self.name(),
                    display(font + 1.),
                    c.text,
                );
                line_at(
                    ui,
                    pos2(x, start + row * 1.5),
                    right - x,
                    &place,
                    FontId::proportional(font),
                    c.muted,
                );
                line_at(
                    ui,
                    pos2(x, start + row * 2.5),
                    right - x,
                    &star,
                    FontId::proportional(font),
                    tint,
                );
            } else {
                line_at(
                    ui,
                    pos2(x, start + row * 0.75),
                    right - x,
                    &format!("{} · {place}", self.name()),
                    display(9.),
                    c.text,
                );
                line_at(
                    ui,
                    pos2(x, start + row * 2.25),
                    right - x,
                    &star,
                    display(9.),
                    tint,
                );
            }
            return opened;
        }
        let place = if !full && self.scope != Scope::Current {
            format!("{} · {place}", self.scope.short())
        } else {
            place
        };
        let line = if full {
            19.
        } else if compact {
            16.
        } else {
            15.
        };
        line_at(
            ui,
            pos2(tx, start + line * 0.5),
            right - tx,
            self.name(),
            bold(if full { 16. } else { 14. }),
            c.text,
        );
        line_at(
            ui,
            pos2(tx, start + line * 1.5),
            right - tx,
            &place,
            if summary {
                FontId::proportional(11.)
            } else {
                display(if full { 12. } else { 11. })
            },
            if summary { c.muted } else { c.text },
        );
        line_at(
            ui,
            pos2(tx, start + line * 2.5),
            right - tx,
            &star,
            FontId::proportional(11.),
            tint,
        );
        let fy = start + line * 3. + if full { 7. } else { 4. };
        let footer = r.bottom() - if full { 15. } else { 10. };
        let cw = (right - x - 10.) / 2.;
        let pairs = if summary { 2 } else { 4 };
        let mut facts = facts;
        if summary && !self.survey {
            facts.swap(1, 2);
        }
        let step = if full { 36. } else { 29. };
        for (i, (label, v)) in facts.iter().take(pairs).enumerate() {
            let xx = x + (cw + 10.) * (i % 2) as f32;
            let yy = fy + (i / 2) as f32 * step;
            let label = if summary {
                label.to_uppercase()
            } else {
                label.to_string()
            };
            line_at(
                ui,
                pos2(xx, yy + 6.),
                cw,
                &label,
                FontId::proportional(10.),
                c.muted,
            );
            line_at(
                ui,
                pos2(xx, yy + if full { 22. } else { 19. }),
                cw,
                v,
                display(11.),
                c.text,
            );
        }
        if footer - fy - 2. * step > 25. {
            line_at(
                ui,
                pos2(x, fy + 2. * step + 7.),
                right - x,
                &self.situation(),
                FontId::proportional(10.),
                c.muted,
            );
        }
        if footer - fy > if summary { 32. } else { 61. } {
            ui.painter().circle_filled(
                pos2(x + 3., footer),
                2.5,
                if self.scope == Scope::Current {
                    c.green
                } else {
                    c.warn
                },
            );
            line_at(
                ui,
                pos2(x + 11., footer),
                right - x - if summary { 79. } else { 11. },
                if summary && self.scope == Scope::Replay {
                    "Replay · recorded"
                } else if summary {
                    self.scope.label()
                } else {
                    &source
                },
                FontId::proportional(10.),
                c.dim,
            );
        }
        if summary && w > 190. && footer - fy > 32. {
            let rect = Rect::from_center_size(pos2(right - 32., footer - 1.), vec2(64., 19.));
            let open = hit(
                ui,
                rect,
                "summary-overview",
                "Open system overview",
                None,
                true,
            );
            tracked(
                ui,
                rect.left_center(),
                "Overview ↗",
                display(10.),
                0.,
                c.accent,
            );
            focus(ui, &open, c);
            opened |= open.clicked();
        }
        opened
    }
}

pub(super) fn links(ui: &mut Ui, dest: &mut Option<Action>) {
    for (title, page) in [
        ("Open navigation", Page::Navigation),
        ("Exploration", Page::Exploration),
        ("Exobiology", Page::Exobiology),
        ("BGS", Page::Bgs),
        ("Market", Page::Market),
    ] {
        if link(ui, title).clicked() {
            *dest = Some(Action::Open(page));
        }
    }
}

pub(super) fn note(ui: &mut Ui, c: Colors, text: impl Into<String>) {
    ui.with_layout(Layout::top_down(Align::Min), |ui| {
        ui.add(egui::Label::new(RichText::new(text.into()).size(12.).color(c.muted)).wrap());
    });
}

pub(super) fn grid(ui: &mut Ui, n: usize, mut draw: impl FnMut(&mut Ui, usize)) {
    if ui.ctx().content_rect().width() <= 800. {
        for i in 0..n {
            if i > 0 {
                ui.add_space(10.);
            }
            draw(ui, i);
        }
    } else {
        for start in (0..n).step_by(2) {
            if start > 0 {
                ui.add_space(10.);
            }
            ui.columns(2, |cols| {
                draw(&mut cols[0], start);
                if start + 1 < n {
                    draw(&mut cols[1], start + 1);
                }
            });
        }
    }
}

impl View<'_> {
    fn summary(&self, ui: &mut Ui, l: LayoutSpec) {
        let c = l.0;
        let w = ui.available_width();
        let stacked = w < 615.;
        let width = if stacked { w } else { w * 0.6 };
        let subtitle = format!(
            "{} · {} · {}",
            self.place(),
            self.class_name(),
            self.scoop()
        );
        let name = ui
            .painter()
            .layout(self.name().into(), bold(24.), c.text, width - 91.);
        let detail = ui.painter().layout(
            subtitle.clone(),
            FontId::proportional(11.),
            c.muted,
            width - 91.,
        );
        let meta = format!(
            "{} · Journal arrival {}",
            self.source(),
            stamp(self.gs.location.last_arrival)
        );
        let h = 16. + name.size().y + detail.size().y;
        let (_, r) = ui.allocate_space(vec2(w, h.max(76.)));
        describe(
            ui,
            r,
            &format!(
                "{} · {} · {subtitle} · {meta}",
                self.scope.label(),
                self.name()
            ),
        );
        Symbol::star(self.class).paint(ui, r.left_center() + vec2(38., 0.), 76.);
        let at = r.left_center() + vec2(91., -h / 2.);
        tracked(
            ui,
            at + vec2(0., 6.),
            &self.scope.label().to_uppercase(),
            bold(9.),
            0.65,
            c.dim,
        );
        ui.painter()
            .galley(at + vec2(0., 16. + name.size().y), detail, c.muted);
        ui.painter().galley(at + vec2(0., 14.), name, c.text);
        if stacked {
            note(ui, c, meta);
        } else {
            let g = ui
                .painter()
                .layout(meta, FontId::proportional(11.), c.muted, w - width - 10.);
            ui.painter().galley(
                r.right_center() - vec2(g.size().x, g.size().y / 2.),
                g,
                c.muted,
            );
        }
        ui.add_space(13.);
        l.rule(ui);
        ui.add_space(13.);
        let info = &self.gs.location.info;
        let coverage = [
            ("BODIES", self.coverage(), "Scanned / expected"),
            (
                "STATIONS",
                count(usize::from(self.station.is_some())),
                "Partial directory",
            ),
            ("FACTIONS", count(info.factions.len()), "Journal records"),
            ("CONFLICTS", count(info.conflicts.len()), "Partial coverage"),
        ];
        let n = if ui.ctx().content_rect().width() <= 800. {
            2
        } else {
            4
        };
        ui.spacing_mut().item_spacing.x = 8.;
        for (i, row) in coverage.chunks(n).enumerate() {
            if i > 0 {
                ui.add_space(8.);
            }
            ui.columns(n, |cols| {
                for (ui, (key, val, desc)) in cols.iter_mut().zip(row) {
                    Frame::new()
                        .stroke(Stroke::new(1., c.divider))
                        .corner_radius(5)
                        .inner_margin(9)
                        .show(ui, |ui| {
                            let (_, r) = ui.allocate_space(vec2(ui.available_width(), 71.));
                            describe(ui, r, &format!("{key} · {val} · {desc}"));
                            tracked(ui, r.left_top() + vec2(0., 10.), key, bold(9.), 0.65, c.dim);
                            line_at(ui, r.left_center(), r.width(), val, bold(18.), c.text);
                            line_at(
                                ui,
                                r.left_bottom() - vec2(0., 9.),
                                r.width(),
                                desc,
                                FontId::proportional(10.),
                                c.muted,
                            );
                        });
                }
            });
        }
    }
    pub(super) fn inspect(
        &self,
        ui: &mut Ui,
        l: LayoutSpec,
        state: &mut Selection,
        next: &mut Section,
        dest: &mut Option<Action>,
        footer_links: bool,
    ) {
        let c = l.0;
        ui.add_space(8.);
        if action(ui, c, "Explain relevant terminology") {
            state.explain = !state.explain;
        }
        if state.explain {
            note(
                ui,
                c,
                "FSS is the Full Spectrum System Scanner. DSS is the Detailed Surface Scanner. Scans, mappings and recorded signals measure different things. A partial catalog cannot establish absence.",
            );
        }
        self.summary(ui, l);
        ui.add_space(12.);
        match state.tab {
            0 => grid(ui, 4, |ui, i| match i {
                0 => self.local(ui, l),
                1 => self.politics(ui, l),
                2 => self.directory(ui, l),
                _ => self.activity(ui, l, next),
            }),
            1 => self.catalog(ui, l, state),
            2 => {
                self.directory(ui, l);
                ui.add_space(10.);
                grid(ui, 1, |ui, _| self.services(ui, l));
            }
            3 => self.factions(ui, l),
            4 => grid(ui, 2, |ui, i| {
                if i == 0 {
                    self.activity(ui, l, next)
                } else {
                    self.signals(ui, l)
                }
            }),
            _ => self.evidence(ui, l),
        }
        ui.add_space(8.);
        l.rule(ui);
        ui.add_space(7.);
        if action(ui, c, "Open Exploration workspace →") {
            *dest = Some(Action::Open(Page::Exploration));
        }
        if !footer_links {
            ui.horizontal_wrapped(|ui| links(ui, dest));
        }
        #[cfg(debug_assertions)]
        if state.bottom {
            ui.scroll_to_cursor(Some(Align::BOTTOM));
        }
    }
}

impl View<'_> {
    fn local(&self, ui: &mut Ui, l: LayoutSpec) {
        let loc = &self.gs.location;
        l.group(ui, "Local environment", |ui| {
            l.facts(
                ui,
                &[
                    ("Location", self.place()),
                    ("Situation", self.situation()),
                    ("Primary star", self.class_name()),
                    ("Fuel scoop", self.scoop().into()),
                    ("Population", self.population()),
                    ("Scope", self.scope.label().into()),
                ],
            );
            let mut details = Vec::new();
            if let Some(name) = &loc.body {
                details.push(format!("Body · {name}"));
            }
            if let Some(pos) = loc.star_pos {
                details.push(format!("{:.1} ly from Sol", distance(pos, [0.; 3])));
            }
            if let Some(t) = &loc.fsd_target {
                let jumps = t
                    .remaining_jumps
                    .map_or(String::new(), |n| format!(" · {n} jumps left"));
                details.push(format!(
                    "Recorded target · {} · {}{jumps}",
                    t.name,
                    known(&t.star_class)
                ));
            }
            let route = self.gs.route_remaining();
            if let Some(dest) = route.last() {
                details.push(format!(
                    "Recorded route · {} jumps to {}",
                    route.len(),
                    dest.star_system
                ));
            }
            if !details.is_empty() {
                ui.add_space(7.);
                note(ui, l.0, details.join(" · "));
            }
        });
    }
    fn politics(&self, ui: &mut Ui, l: LayoutSpec) {
        let i = &self.gs.location.info;
        let economy = self.economy();
        l.group(ui, "Political & economic summary", |ui| {
            l.facts(
                ui,
                &[
                    ("Security", value(&i.security)),
                    ("Government", value(&i.government)),
                    ("Economy", economy),
                    ("Allegiance", value(&i.allegiance)),
                    ("Population", self.population()),
                    (
                        "Controlling faction",
                        i.controlling_faction.clone().unwrap_or(UNK.into()),
                    ),
                ],
            );
        });
    }
    fn directory(&self, ui: &mut Ui, l: LayoutSpec) {
        l.group(ui, "Station directory", |ui| {
            if let Some(s) = self.station {
                let pads = s.pads.as_ref().map_or_else(
                    || UNK.into(),
                    |p| format!("L{} M{} S{}", p.large, p.medium, p.small),
                );
                let rows = [vec![
                    s.display_name().into(),
                    value(&s.station_type),
                    pads,
                    list(&s.services),
                    if self.scope == Scope::Current && self.docked_station().is_some() {
                        "Journal · docked"
                    } else {
                        "Last observed"
                    }
                    .into(),
                ]];
                l.columns_table(
                    ui,
                    &["Station", "Type", "Pads", "Service evidence", "Source"],
                    &rows,
                    false,
                    &[0.27, 0.20, 0.12, 0.25, 0.16],
                );
                ui.add_space(6.);
                note(
                    ui,
                    l.0,
                    format!(
                        "Partial directory · {}. Confirm service availability at the station.",
                        if s.market_id == 0 {
                            "Market ID unknown".into()
                        } else {
                            format!("Market ID {}", s.market_id)
                        }
                    ),
                );
            } else {
                note(
                    ui,
                    l.0,
                    "No matching station record. Directory coverage and services are unknown.",
                );
            }
        });
    }
    fn services(&self, ui: &mut Ui, l: LayoutSpec) {
        let check = |name| {
            if self.station.is_some_and(|s| s.has_service(name)) {
                "Recorded"
            } else {
                UNK
            }
        };
        let approach = self
            .station
            .and_then(|s| s.dist_ls)
            .map_or_else(|| UNK.into(), |n| format!("{n:.1} ls · recorded"));
        l.group(ui, "Service verification", |ui| {
            l.facts(
                ui,
                &[
                    (
                        "Refuel / repair",
                        format!("{} / {}", check("refuel"), check("repair")),
                    ),
                    ("Restock", check("rearm").into()),
                    ("Vista Genomics", check("vistagenomics").into()),
                    ("Commodity market", check("commodities").into()),
                    ("Pad compatibility", "Verify with station".into()),
                    ("Distance / approach", approach),
                ],
            );
        });
    }
    fn factions(&self, ui: &mut Ui, l: LayoutSpec) {
        let i = &self.gs.location.info;
        l.group(ui, "Faction records", |ui| {
            if i.factions.is_empty() {
                note(ui, l.0, "Faction coverage unavailable for this system.");
            } else {
                let rows = i
                    .factions
                    .iter()
                    .map(|f| {
                        let mut states = vec![value(&f.state)];
                        for (label, items) in [
                            ("Active", &f.active_states),
                            ("Pending", &f.pending_states),
                            ("Recovering", &f.recovering_states),
                        ] {
                            if !items.is_empty() {
                                states.push(format!("{label} · {}", list(items)));
                            }
                        }
                        vec![
                            value(&f.name),
                            value(&f.government),
                            value(&f.allegiance),
                            if f.influence > 0. {
                                format!("{:.1}%", f.influence * 100.)
                            } else {
                                "Unverified".into()
                            },
                            states.join("\n"),
                        ]
                    })
                    .collect::<Vec<_>>();
                l.columns_table(
                    ui,
                    &["Faction", "Government", "Allegiance", "Influence", "State"],
                    &rows,
                    false,
                    &[0.29, 0.20, 0.19, 0.14, 0.18],
                );
                ui.add_space(6.);
                note(
                    ui,
                    l.0,
                    format!(
                        "Journal records · {} · unreported states remain unknown",
                        stamp(i.updated)
                    ),
                );
            }
        });
        ui.add_space(10.);
        grid(ui, 1, |ui, _| {
            l.group(ui, "Conflicts & Powerplay", |ui| {
                if i.conflicts.is_empty() {
                    note(
                        ui,
                        l.0,
                        "Conflict coverage unknown. Missing records do not rule out conflict.",
                    );
                }
                for conflict in &i.conflicts {
                    l.facts(
                        ui,
                        &[
                            (
                                "Conflict participants",
                                format!("{} / {}", conflict.faction1.name, conflict.faction2.name),
                            ),
                            (
                                "Conflict status",
                                format!(
                                    "{} · {}",
                                    known(&conflict.war_type),
                                    known(&conflict.status)
                                ),
                            ),
                        ],
                    );
                    ui.add_space(8.);
                }
                l.facts(
                    ui,
                    &[
                        (
                            "Controlling power",
                            i.controlling_power.clone().unwrap_or(UNK.into()),
                        ),
                        (
                            "Powerplay state",
                            i.powerplay_state.clone().unwrap_or(UNK.into()),
                        ),
                        ("Powers", list(&i.powers)),
                        (
                            "Controlling faction state",
                            i.controlling_faction_state.clone().unwrap_or(UNK.into()),
                        ),
                    ],
                );
            })
        });
    }
    fn activity(&self, ui: &mut Ui, l: LayoutSpec, next: &mut Section) {
        let content = |ui: &mut Ui| {
            let current = self.scope == Scope::Current;
            let rows = self
                .scan
                .into_iter()
                .flat_map(|s| {
                    s.bodies.values().filter_map(move |b| {
                        let (reason, step) = if b.bio_signals > 0 {
                            (
                                format!("{} biological signals", b.bio_signals),
                                if b.mapped {
                                    "Verify locally"
                                } else {
                                    "Map / verify"
                                },
                            )
                        } else if b.geo_signals > 0 {
                            (
                                format!("{} geological signals", b.geo_signals),
                                "Review signals",
                            )
                        } else if !b.has_scan {
                            ("Partial record".into(), "Resolve FSS")
                        } else if b.is_mappable() && !b.mapped && b.value.mapped > b.value.current {
                            (
                                format!(
                                    "Mapping estimate +{}",
                                    credits(b.value.mapped - b.value.current)
                                ),
                                "Review mapping",
                            )
                        } else {
                            return None;
                        };
                        Some(vec![
                            body_name(s, b),
                            reason,
                            if current {
                                step
                            } else {
                                "Verify current scope"
                            }
                            .into(),
                        ])
                    })
                })
                .collect::<Vec<_>>();
            if !rows.is_empty() {
                l.columns_table(
                    ui,
                    &["Candidate", "Evidence", "Suggested next step"],
                    &rows,
                    false,
                    &[0.26, 0.38, 0.36],
                );
                ui.add_space(6.);
            }
            note(
                ui,
                l.0,
                if !current {
                    "Current recommendations unavailable. Recorded signals do not establish a live opportunity."
                } else if rows.is_empty() {
                    "No verified local opportunity supplied. Station mission offers are unknown."
                } else {
                    "Signals do not establish species, first footfall or payouts."
                },
            );
            ui.add_space(6.);
            if action(ui, l.0, "Activity intelligence ↗") {
                *next = Section::Current;
            }
        };
        l.group(ui, "Relevant activity", content);
    }
    fn signals(&self, ui: &mut Ui, l: LayoutSpec) {
        let total = |bio: bool| {
            let Some(s) = self.scan else {
                return UNK.into();
            };
            let signals = |b: &Body| if bio { b.bio_signals } else { b.geo_signals };
            let n = s.bodies.values().filter(|b| signals(b) > 0).count();
            if n == 0 {
                return UNK.into();
            }
            let count = if bio {
                u64::from(s.bio_signal_total())
            } else {
                s.bodies.values().map(|b| u64::from(signals(b))).sum()
            };
            format!("{count} reported across {n} bodies")
        };
        l.group(ui, "Signal coverage", |ui| {
            l.facts(
                ui,
                &[
                    ("Biological signals", total(true)),
                    ("Geological signals", total(false)),
                    (
                        "Other signals",
                        count(self.scan.map_or(0, |s| s.signals.len())),
                    ),
                    ("Community goals", "Not queried".into()),
                ],
            );
            if let Some(s) = self.scan {
                for record in &s.signals {
                    ui.add_space(6.);
                    note(
                        ui,
                        l.0,
                        format!(
                            "{} · {} · {}",
                            record.name,
                            record.kind.as_deref().unwrap_or("FSS"),
                            stamp(record.ts)
                        ),
                    );
                }
            }
        });
    }
    fn evidence(&self, ui: &mut Ui, l: LayoutSpec) {
        let loc = &self.gs.location;
        grid(ui, 2, |ui, i| {
            if i == 0 {
                l.group(ui, "Source coverage & freshness", |ui| {
                    let scan = self.scan.map_or_else(
                        || "No matching scan".into(),
                        |s| {
                            format!(
                                "{} scanned · last visit {}",
                                self.coverage(),
                                stamp(s.last_visit)
                            )
                        },
                    );
                    let identity = format!(
                        "{} · {} · {}",
                        self.scope.label(),
                        if self.address() == 0 {
                            "address unknown".into()
                        } else {
                            self.address().to_string()
                        },
                        stamp(loc.last_arrival)
                    );
                    l.columns_table(
                        ui,
                        &["Category", "Evidence status"],
                        &[
                            vec!["Identity / location".into(), identity],
                            vec![
                                "Star classification".into(),
                                format!("{} · {}", self.class_source, self.class_name()),
                            ],
                            vec!["Body scan / signals".into(), scan],
                            vec![
                                "Station / services".into(),
                                self.station.map_or("No matching record".into(), |s| {
                                    format!("{} · partial journal record", s.display_name())
                                }),
                            ],
                            vec![
                                "Faction / conflict".into(),
                                format!("Partial · {}", stamp(loc.info.updated)),
                            ],
                            vec![
                                "External providers".into(),
                                "No lookup by this inspector".into(),
                            ],
                        ],
                        false,
                        &[0.42, 0.58],
                    );
                    ui.add_space(8.);
                    note(
                        ui,
                        l.0,
                        format!(
                            "Session start {} · last journal event {}",
                            stamp(self.gs.session.start),
                            stamp(self.gs.last_event)
                        ),
                    );
                });
            } else {
                l.group(ui,"Interpretation rules",|ui|note(ui,l.0,"Unknown values do not establish zero. A missing catalog entry does not mean undiscovered. The last observed system can differ from your destination. Estimates do not establish a payout. This view initiates no game actions or uploads."));
            }
        });
    }
}

fn body_name(s: &SystemScan, b: &Body) -> String {
    if b.name.is_empty() {
        format!("Body {}", b.id)
    } else {
        b.short_name(&s.name).to_owned()
    }
}
fn classification(b: &Body) -> String {
    match b.kind {
        BodyKind::Star => b
            .star_type
            .as_ref()
            .map_or("Star · class unknown".into(), |t| {
                format!("{t}-class star")
            }),
        BodyKind::Planet => b
            .planet_class
            .clone()
            .unwrap_or("Planet · class unknown".into()),
        BodyKind::Ring => "Ring".into(),
        BodyKind::BeltCluster => "Belt cluster".into(),
        BodyKind::Barycentre => "Barycentre".into(),
        BodyKind::Unknown => UNK.into(),
    }
}
fn biological(b: &Body) -> String {
    if b.bio_signals > 0 {
        b.bio_signals.to_string()
    } else {
        UNK.into()
    }
}
fn scan_evidence(b: &Body) -> String {
    let mut evidence = if b.has_scan {
        if b.scan_type.is_empty() {
            "Scanned".into()
        } else {
            b.scan_type.clone()
        }
    } else {
        "Partial record".into()
    };
    if b.mapped {
        evidence.push_str(" · DSS mapped");
    } else if b.is_mappable() {
        evidence.push_str(" · DSS unverified");
    }
    evidence
}
fn body_details(ui: &mut Ui, l: LayoutSpec, s: &SystemScan, b: &Body) {
    let top = ui.next_widget_position();
    let c = l.0;
    Frame::new()
        .inner_margin(Margin {
            left: 12,
            ..Default::default()
        })
        .show(ui, |ui| {
            ui.label(
                RichText::new(format!("{} · {}", body_name(s, b), classification(b)))
                    .font(bold(13.)),
            );
            ui.add_space(4.);
            let mut conditions = Vec::new();
            if let Some(n) = b.gravity_ms2 {
                conditions.push(format!("{n:.2} m/s²"));
            }
            if let Some(n) = b.temperature_k {
                conditions.push(format!("{n:.1} K"));
            }
            if let Some(a) = b
                .atmosphere
                .as_ref()
                .or(b.atmosphere_type.as_ref())
                .filter(|a| !a.is_empty())
            {
                conditions.push(a.clone());
            }
            conditions.push(
                if b.landable {
                    "Landable recorded"
                } else {
                    "Landing unverified"
                }
                .into(),
            );
            let reward = if b.has_scan && (b.value.current > 0 || b.value.mapped > 0) {
                let mut est = credits(b.value.current);
                if b.is_mappable() {
                    est.push_str(&format!(" · {} if mapped", credits(b.value.mapped)));
                }
                est
            } else {
                UNK.into()
            };
            l.facts(
                ui,
                &[
                    ("Bio signals", biological(b)),
                    (
                        "Survey state",
                        format!("{} · {}", scan_evidence(b), stamp(b.scanned)),
                    ),
                    ("Physical conditions", conditions.join(" · ")),
                    ("Reward estimate", reward),
                ],
            );
            let mut details = Vec::new();
            if b.has_scan && b.distance_ls > 0. {
                details.push(format!("{:.1} ls from arrival", b.distance_ls));
            }
            if let Some(radius) = b.radius_m {
                details.push(format!("Radius {:.0} km", radius / 1000.));
            }
            if let Some(mass) = b.stellar_mass {
                details.push(format!("Mass {mass:.2} solar"));
            }
            if let Some(mass) = b.mass_em {
                details.push(format!("Mass {mass:.2} Earth"));
            }
            for (name, n) in &b.signals {
                details.push(format!("{name} × {n}"));
            }
            if !b.genuses.is_empty() {
                details.push(format!("Genera · {}", list(&b.genuses)));
            }
            for o in &b.organics {
                details.push(format!(
                    "{} · {} samples{}",
                    o.species,
                    o.samples,
                    if o.analysed { " · analysed" } else { "" }
                ));
            }
            for ring in &b.rings {
                details.push(format!("{} · {}", ring.name, ring.class));
                for (signal, n) in &ring.signals {
                    details.push(format!("{signal} × {n}"));
                }
            }
            if !details.is_empty() {
                ui.add_space(5.);
                note(ui, c, details.join(" · "));
            }
        });
    ui.painter().vline(
        top.x + 1.,
        top.y..=ui.next_widget_position().y,
        Stroke::new(2., c.accent),
    );
}

fn selector(ui: &mut Ui, c: Colors, s: &SystemScan, state: &mut Selection) {
    let cols = if ui.available_width() < 460. { 2 } else { 4 };
    let width = (ui.available_width() - 8. * (cols - 1) as f32) / cols as f32;
    let mut bodies = s.bodies.values().peekable();
    while bodies.peek().is_some() {
        let row = bodies
            .by_ref()
            .take(cols)
            .map(|b| {
                let name = body_name(s, b);
                let class = classification(b);
                let title = ui.painter().layout(name, display(12.), c.text, width - 10.);
                let desc =
                    ui.painter()
                        .layout(class, FontId::proportional(10.), c.muted, width - 10.);
                (b, title, desc)
            })
            .collect::<Vec<_>>();
        let h = row
            .iter()
            .map(|(_, title, desc)| title.size().y + desc.size().y + 50.)
            .fold(82., f32::max);
        let (_, line) = ui.allocate_space(vec2(ui.available_width(), h));
        for (i, (b, title, desc)) in row.into_iter().enumerate() {
            let key = (s.address, b.id);
            let r =
                Rect::from_min_size(line.min + vec2((width + 8.) * i as f32, 0.), vec2(width, h));
            let active = state.body == Some(key);
            let res = hit(
                ui,
                r,
                ("system-body", key),
                &format!("{} · {}", title.text(), desc.text()),
                Some(active),
                true,
            );
            if res.clicked() {
                state.body = Some(key);
            }
            if res.gained_focus() {
                res.scroll_to_me(None);
            }
            if !ui.is_rect_visible(r) {
                continue;
            }
            ui.painter().rect_stroke(
                r,
                6.,
                Stroke::new(
                    1.,
                    if active || res.hovered() {
                        c.accent
                    } else {
                        c.control
                    },
                ),
                StrokeKind::Inside,
            );
            focus(ui, &res, c);
            Symbol::body(b).paint(ui, r.center_top() + vec2(0., 21.), 22.);
            let at = r.center_top() + vec2(0., 39.);
            ui.painter().galley(
                at + vec2(-desc.size().x / 2., title.size().y + 2.),
                desc,
                c.muted,
            );
            ui.painter()
                .galley(at - vec2(title.size().x / 2., 0.), title, c.text);
        }
        if bodies.peek().is_some() {
            ui.add_space(8.);
        }
    }
}

impl View<'_> {
    fn catalog(&self, ui: &mut Ui, l: LayoutSpec, state: &mut Selection) {
        grid(ui, 1, |ui, _| {
            let stellar = |ui: &mut Ui| {
                let others = self
                    .scan
                    .into_iter()
                    .flat_map(|s| s.bodies.values())
                    .filter(|b| {
                        b.kind == BodyKind::Star && self.primary.is_none_or(|a| b.id != a.id)
                    })
                    .map(|b| format!("{} · {}", b.name, classification(b)))
                    .collect::<Vec<_>>();
                let physical = self.primary.map_or_else(
                    || UNK.into(),
                    |b| {
                        format!(
                            "{} / {}",
                            quantity(b.stellar_mass, "solar"),
                            quantity(b.radius_m.map(|v| v / 1000.), "km")
                        )
                    },
                );
                l.facts(
                    ui,
                    &[
                        ("Primary class", self.class_name()),
                        ("Scoopability", self.scoop().into()),
                        ("Other stars", list(&others)),
                        ("Mass / radius", physical),
                    ],
                );
                ui.add_space(8.);
                note(
                    ui,
                    l.0,
                    "The star symbol represents a class. It does not show measured size or position.",
                );
            };
            l.group(ui, "Stellar classification", stellar);
        });
        ui.add_space(10.);
        let catalog = |ui: &mut Ui| {
            let Some(s) = self.scan.filter(|s| !s.bodies.is_empty()) else {
                note(
                    ui,
                    l.0,
                    "No matching catalog records. Scan coverage is unknown.",
                );
                return;
            };
            note(
                ui,
                l.0,
                "Schematic selection · positions and distances are not shown",
            );
            ui.add_space(12.);
            selector(ui, l.0, s, state);
            ui.add_space(12.);
            if let Some(b) = state.selected(self) {
                body_details(ui, l, s, b);
            }
            ui.add_space(8.);
            let rows = s
                .bodies
                .values()
                .map(|b| {
                    vec![
                        body_name(s, b),
                        classification(b),
                        biological(b),
                        scan_evidence(b),
                    ]
                })
                .collect::<Vec<_>>();
            l.columns_table(
                ui,
                &["Body", "Classification", "Bio signals", "Scan evidence"],
                &rows,
                false,
                &[0.18, 0.34, 0.18, 0.30],
            );
            ui.add_space(6.);
            note(
                ui,
                l.0,
                format!(
                    "{} catalog entries · {} stars and planets scanned / expected · missing scans can hide signals",
                    rows.len(),
                    self.coverage()
                ),
            );
            if s.scanned_bodies() > 0 {
                let (mapped, gain) = mapping_estimate(s);
                let best = s
                    .bodies
                    .values()
                    .filter(|b| {
                        b.has_scan
                            && b.is_mappable()
                            && !b.mapped
                            && b.value.mapped > b.value.current
                    })
                    .max_by_key(|b| b.value.mapped - b.value.current);
                let best = best.map_or_else(String::new, |b| {
                    format!(
                        " · Highest increase {} +{}",
                        body_name(s, b),
                        credits(b.value.mapped - b.value.current)
                    )
                });
                note(
                    ui,
                    l.0,
                    format!(
                        "Estimates · {} now · {} mapped · +{} potential{best}. Includes earned system bonuses only. Payout unverified.",
                        credits(s.value()),
                        credits(mapped),
                        credits(gain)
                    ),
                );
                for b in s.bodies.values().filter(|b| b.has_scan) {
                    let tags = interesting(b, s)
                        .into_iter()
                        .map(|t| t.label())
                        .collect::<Vec<_>>();
                    if !tags.is_empty() || b.value.mapped >= 300_000 {
                        note(
                            ui,
                            l.0,
                            format!(
                                "{} · {} mapped estimate · {}",
                                body_name(s, b),
                                credits(b.value.mapped),
                                tags.join(", ")
                            ),
                        );
                    }
                }
            }
        };
        l.group(ui, "Body catalog", catalog);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interaction::Screen;
    fn fixture() -> GameState {
        let mut gs = GameState::default();
        gs.session.start = Timestamp(10);
        gs.location.last_arrival = Timestamp(12);
        gs.journal_arrival_in_session = true;
        gs.location.system = "Fixture".into();
        gs.location.system_address = 17;
        let mut station = StationInfo::default();
        station.system_address = 18;
        gs.location.station = Some(station);
        gs.exploration.current = Some(17);
        let s = gs.exploration.system_mut(17, "Fixture", Timestamp(12));
        let a = s.body_mut(0, "Fixture A");
        a.kind = BodyKind::Star;
        a.star_type = Some("K".into());
        a.has_scan = true;
        for id in 1..=6 {
            let b = s.body_mut(id, &format!("Fixture {id}"));
            b.kind = BodyKind::Planet;
            b.has_scan = true;
            b.planet_class = Some(format!("Rocky {id}"));
        }
        gs
    }
    #[test]
    fn retained_station_is_not_a_current_docking() {
        let mut gs = fixture();
        gs.location.docked = true;
        gs.journal_login_in_session = true;
        let station = gs.location.station.as_mut().unwrap();
        station.system_address = 17;
        station.system = "Fixture".into();
        station.name = "Former port".into();
        let v = View::new(&gs, true, false, true);
        assert!(v.station.is_some());
        assert_eq!(v.situation(), "Docking location unverified");
        assert_ne!(v.place(), "Former port");
    }

    #[test]
    fn system_scope_and_selection() {
        let mut gs = fixture();
        let mut state = Selection::default();
        let v = View::new(&gs, true, false, true);
        assert_eq!(v.scope, Scope::Current);
        assert_eq!(v.class, Some("K"));
        assert_eq!(v.scoop(), "Scoopable");
        assert_eq!(v.coverage(), "7 / ?");
        assert_eq!(v.population(), UNK);
        assert!(v.station.is_none());
        assert_eq!(biological(&v.scan.unwrap().bodies[&1]), UNK);
        state.bind(&v);
        state.tab = 1;
        state.body = Some((17, 5));
        gs.exploration
            .systems
            .get_mut(&17)
            .unwrap()
            .body_mut(9, "Fixture 9");
        let v = View::new(&gs, true, true, true);
        state.bind(&v);
        assert_eq!(v.scope, Scope::Replay);
        assert_eq!(state.selected(&v).unwrap().id, 5);
        assert_eq!(state.tab, 1);
        gs.exploration
            .systems
            .get_mut(&17)
            .unwrap()
            .bodies
            .remove(&5);
        gs.location.hyperspace = true;
        let v = View::new(&gs, true, false, false);
        state.bind(&v);
        assert_eq!(v.scope, Scope::Transit);
        assert_eq!(state.body, Some((17, 0)));
        gs.location.hyperspace = false;
        gs.game_closed = true;
        assert_eq!(View::new(&gs, true, false, false).scope, Scope::Retained);
        gs.location.system_address = 18;
        let v = View::new(&gs, true, false, false);
        state.bind(&v);
        assert!(v.scan.is_none() && v.class.is_none() && state.body.is_none());
        assert_eq!(state.tab, 0);
        gs.location.system_address = 0;
        assert_eq!(View::new(&gs, true, false, false).scope, Scope::Unknown);
        gs.location.system_address = 18;
        gs.game_closed = false;
        gs.nav_route.push(nexus_journal::companion::RouteHop {
            system_address: 19,
            star_system: "Next".into(),
            star_class: "K".into(),
            ..Default::default()
        });
        assert_eq!(View::new(&gs, true, false, false).class, None);
        gs.nav_route.push(nexus_journal::companion::RouteHop {
            system_address: 18,
            star_system: "Fixture".into(),
            star_class: "N".into(),
            ..Default::default()
        });
        assert_eq!(View::new(&gs, true, false, false).scoop(), "Non-scoopable");
        gs.nav_route.push(nexus_journal::companion::RouteHop {
            system_address: 18, star_system: "Fixture".into(), star_class: "K".into(),
            ..Default::default()
        });
        let conflict = View::new(&gs, true, false, false);
        assert_eq!(conflict.scoop(), "Scoopability unknown");
        assert_eq!(conflict.class_source, "Conflicting route classes");
    }
    #[test]
    fn system_card_densities_and_keyboard() {
        let mut gs = fixture();
        let mut screen = Screen::new(960., 570.);
        let c = Colors::new(screen.ctx.theme(), Default::default(), false);
        for (width, height, level) in [
            (335., 223., Level::Full),
            (264., 190., Level::Compact),
            (255., 155., Level::Summary),
            (184., 69., Level::Minimal),
        ] {
            let v = View::new(&gs, true, false, true);
            let opened = std::cell::Cell::new(false);
            let mut draw = |ui: &mut Ui| {
                if v.card(
                    ui,
                    Rect::from_min_size(pos2(12., 12.), vec2(width, height)),
                    level,
                    c,
                    &mut None,
                ) {
                    opened.set(true);
                }
            };
            screen.settle(&mut draw);
            screen.whole("CURRENT SYSTEM");
            screen.whole("Fixture");
            screen.whole("Scoopable");
            screen.click("Fixture", &mut draw);
            assert!(opened.get());
        }
        gs.location.system_address = 0;
        let v = View::new(&gs, true, false, false);
        let id = std::cell::Cell::new(Id::NULL);
        let opened = std::cell::Cell::new(false);
        let mut draw = |ui: &mut Ui| {
            id.set(ui.id().with("Current system"));
            if v.card(
                ui,
                Rect::from_min_size(pos2(12., 12.), vec2(300., 160.)),
                Level::Summary,
                c,
                &mut None,
            ) {
                opened.set(true);
            }
        };
        screen.settle(&mut draw);
        screen.ctx.memory_mut(|m| m.request_focus(id.get()));
        screen.key(Key::Enter, &mut draw);
        assert!(opened.get());
    }
    #[test]
    fn short_system_records_keep_tabs_and_footer_in_view() {
        let gs = fixture();
        let view = View::new(&gs, true, false, true);
        let services = Connections::default();
        let long_watch = "Before action · ".to_owned() + &"Review current navigation evidence ".repeat(8);
        let data = Records {
            gs: Some(&gs), hidden_depots: &[], objective: None, mission: None,
            live: true, status: "", observed: false, services: &services,
            watch: Some((&long_watch, Color32::GRAY)), activity: None,
        };
        for width in [410., 700., 890., 1230.] {
            let mut screen = Screen::new(width, 490.);
            screen.ctx.enable_accesskit();
            let mut state = Selection::default();
            state.bind(&view);
            let mut section = Section::System;
            let mut expanded = false;
            let mut dest = None;
            let mut closed = false;
            let mut draw = |ui: &mut Ui| {
                closed |= data.show(ui.ctx(), &mut section, &mut expanded, &mut dest,
                    Some((&view, &mut state)), None, None, None);
            };
            screen.settle(&mut draw);
            screen.click("Stars & bodies", &mut draw);
            let y = screen.rect("Stars & bodies").top();
            screen.key(egui::Key::PageDown, &mut draw);
            assert!((screen.rect("Stars & bodies").top() - y).abs() < 1.);
            for title in TABS { screen.whole(title); }
            assert!(screen.rect("Watch").right() < screen.rect("Close").left());
            assert!(screen.names.iter().any(|name| name.contains(&long_watch)));
            screen.click("Close", &mut draw);
            assert!(closed);
        }
    }

    #[test]
    fn system_inspector_actions() {
        let gs = fixture();
        let v = View::new(&gs, true, false, true);
        let mut screen = Screen::new(1440., 1190.);
        screen.ctx.enable_accesskit();
        let services = Connections::default();
        let data = Records {
            gs: Some(&gs),
            hidden_depots: &[],
            objective: None,
            mission: None,
            live: true,
            status: "",
            observed: false,
            services: &services,
            watch: Some(("No current alert", Color32::GRAY)),
            activity: None,
        };
        let mut state = Selection::default();
        state.bind(&v);
        let mut section = Section::System;
        let mut expanded = false;
        let mut dest = None;
        let mut draw = |ui: &mut Ui| {
            data.show(
                ui.ctx(),
                &mut section,
                &mut expanded,
                &mut dest,
                Some((&v, &mut state)),
                None,
                None,
                None,
            );
        };
        screen.settle(&mut draw);
        for (tab, label) in [
            (2, "SERVICE VERIFICATION"),
            (3, "FACTION RECORDS"),
            (4, "SIGNAL COVERAGE"),
            (5, "INTERPRETATION RULES"),
            (0, "LOCAL ENVIRONMENT"),
            (1, "BODY CATALOG"),
        ] {
            screen.click(TABS[tab], &mut draw);
            screen.whole(label);
        }
        screen.click("Rocky 6", &mut draw);
        assert!(screen.names.iter().any(|s| s.contains("Rocky 6")));
        let title = screen.rect("System overview");
        screen.click_at(
            pos2(1440. - title.left() - 51., title.center().y + 10.),
            &mut draw,
        );
        assert!(screen.rect("System overview").left() < title.left() - 75.);
        assert_eq!(state.body, Some((17, 6)));
        assert_eq!(state.tab, 1);
    }
}
