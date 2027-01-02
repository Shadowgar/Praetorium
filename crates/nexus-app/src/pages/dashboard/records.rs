//! R12 record windows. Layout is shared, provenance stays with each native source.
use super::super::Page;
use super::*;
use crate::app::shell::{focus, foundation::Colors, hit, icons, tracked};
use crate::theme::bold;
use egui::{FontId, Id, Margin, Rect, pos2, vec2};
use facts::stamp;
#[cfg(test)]
use egui::Key;
pub(super) mod system;
pub(super) mod route;
pub(super) mod environment;
pub(super) mod objective;
pub(super) mod instruments;
mod financial;

pub(super) fn tabs(ui: &mut Ui, c: Colors, titles: &[&str], tab: &mut usize) {
    record_tabs(ui, c, titles, tab, None);
}

fn record_tabs(ui: &mut Ui, c: Colors, titles: &[&str], tab: &mut usize, explain: Option<&mut bool>) {
        ui.spacing_mut().item_spacing = vec2(6., 6.);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().button_padding = vec2(10., 7.);
            for (i, title) in titles.iter().enumerate() {
                let active = *tab == i;
                let button = egui::Button::new(RichText::new(*title).size(12.).color(if active {
                    c.accent
                } else {
                    c.text
                }))
                .selected(active)
                .fill(if active {
                    c.selected
                } else {
                    Color32::TRANSPARENT
                })
                .corner_radius(5)
                .stroke(Stroke::new(1., if active { c.accent } else { c.divider }))
                .min_size(vec2(0., 33.));
                if ui.add(button).clicked() {
                    *tab = i;
                }
            }
            if let Some(show) = explain && action(ui, c, "Explain relevant terminology") {
                *show = !*show;
            }
        });
        ui.spacing_mut().item_spacing = vec2(10., 0.);
        ui.add_space(12.);
}

const UNKNOWN: &str = "Unavailable";

pub(super) fn handles(section: Section) -> bool {
    matches!(
        section,
        Section::Commander | Section::Session | Section::Holdings | Section::Connections | Section::Location | Section::System | Section::Route | Section::Environment | Section::Objective
    )
}

pub(super) struct Records<'a> {
    pub gs: Option<&'a GameState>,
    pub hidden_depots: &'a [u64],
    pub objective: Option<&'a Objective>,
    pub mission: Option<&'a MissionView>,
    pub live: bool,
    pub status: &'a str,
    pub observed: bool,
    pub services: &'a Connections,
    pub watch: Option<(&'a str, Color32)>,
    pub activity: Option<&'a str>,
}

fn connection_target(page: Page, services: &Connections, has_commander: bool) -> Action {
    use crate::pages::navigation::Reveal;
    match page {
        Page::Settings if !has_commander => Action::JournalSettings,
        Page::Navigation if services.failed_request.is_some() => Action::InspectNavigation(Reveal::Failure),
        Page::Navigation if services.itinerary_issue.is_some() => Action::InspectNavigation(Reveal::Recovery),
        _ => Action::Open(page),
    }
}

pub(crate) fn toolbar_open(ui: &Ui) -> bool {
    ui.data(|d| d.get_temp::<Section>(Id::new("dashboard-details")))
        .is_some_and(|s| matches!(s, Section::Commander | Section::Session | Section::Holdings | Section::Connections))
}

pub(crate) fn toolbar_record(ui: &Ui, services: &Connections, status: &str,
    gs: Option<&GameState>, hidden_depots: &[u64], memory: Option<&crate::objectives::Memory>, live: bool, source: &Source,
) -> Option<Action> {
    let id = Id::new("dashboard-details");
    let Some(mut section) = ui
        .data(|d| d.get_temp::<Section>(id))
        .filter(|s| handles(*s) && !matches!(s, Section::Location | Section::System))
    else {
        return None;
    };
    let mut expanded = ui
        .data(|d| d.get_temp(id.with("expanded")))
        .unwrap_or(false);
    let mut action = None;
    let objective = memory.and_then(|m| m.objective(m.active?));
    let mission = objective.and_then(|o| memory?.current_mission(o.id));
    let (_, detail, observed) = monitor::watch(source);
    let data = Records {
        gs, hidden_depots, objective, mission: mission.as_ref(), live,
        status: if gs.is_some() { &detail } else { status },
        observed: gs.is_some() && observed,
        services,
        watch: None,
        activity: None,
    };
    let close = data.show(ui.ctx(), &mut section, &mut expanded, &mut action, None, None, None, None);
    if section == Section::Objective { action = Some(Action::Open(Page::Objectives)); }
    ui.data_mut(|d| {
        d.insert_temp(id, section);
        d.insert_temp(id.with("expanded"), expanded && !close && action.is_none());
    });
    if close || action.is_some() {
        let target = ui.data_mut(|d| {
            d.remove::<Section>(id);
            d.remove_temp::<Option<Id>>(id.with("opener")).flatten()
        });
        if let Some(target) = target {
            ui.memory_mut(|m| m.request_focus(target));
        }
    }
    action
}

// Custom painted rows retain their full readings in the native accessibility tree.
fn describe(ui: &Ui, rect: Rect, text: &str) {
    ui.interact(
        rect,
        ui.next_auto_id().with("reading"),
        egui::Sense::hover(),
    )
    .widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, text));
}

fn action(ui: &mut Ui, c: Colors, label: &str) -> bool {
    ui.add(
        egui::Button::new(RichText::new(label).font(display(11.)).color(c.text))
            .fill(c.action)
            .stroke(Stroke::new(1., c.outline))
            .corner_radius(4)
            .min_size(vec2(0., 28.)),
    )
    .clicked()
}

impl Records<'_> {
    fn scope(&self) -> &str {
        if self.gs.is_none() {
            self.status
        } else if crate::launch::isolated() {
            "Replay · isolated test mode"
        } else if self.live {
            "Live journal"
        } else {
            "Offline · retained records"
        }
    }
    pub(super) fn show(
        &self,
        ctx: &egui::Context,
        next: &mut Section,
        expanded: &mut bool,
        destination: &mut Option<Action>,
        mut system: Option<(&system::View<'_>, &mut system::Selection)>,
        mut route: Option<(&route::View<'_>, &mut route::Selection, Option<&Guidance>)>,
        environment: Option<environment::Panel<'_, '_>>,
        mut goal: Option<(&objective::View<'_>, &mut objective::Selection)>,
    ) -> bool {
        let section = *next;
        let c = self
            .services
            .colors
            .unwrap_or_else(|| Colors::new(ctx.theme(), Default::default(), false));
        let id = Id::new("dashboard-details");
        let screen = ctx.content_rect().size();
        let small = screen.x <= 700.;
        let width = (if small {
            screen.x - 20.
        } else if *expanded {
            screen.x - 48.
        } else if screen.x >= 1600. {
            screen.x - 160.
        } else {
            (screen.x - 48.).min(1200.)
        }) - 2.;
        let max_height = if small {
            screen.y * 0.94
        } else {
            screen.y - 48.
        };
        let title = match section {
            Section::Location | Section::System => "System overview",
            Section::Route => "Route & navigation",
            Section::Environment => "Contextual environment",
            Section::Objective => "Objective & mission",
            Section::Commander => "Commander profile",
            Section::Connections => "Connections & services",
            _ => "Credits, session & holdings",
        };
        let system_links = system.is_some() && width >= 815.;
        let finance = matches!(section, Section::Session | Section::Holdings);
        let mut close = false;
        let frame = Frame::new()
            .fill(c.dialog)
            .corner_radius(9)
            .stroke(Stroke::new(1., c.outline))
            .shadow(egui::Shadow {
                offset: [0, 22],
                blur: 80,
                spread: 0,
                color: Color32::from_black_alpha(204),
            });
        let modal = egui::Modal::new(id)
            .frame(frame)
            .backdrop_color(Color32::from_rgba_unmultiplied(3, 7, 11, 200));
        let body = |ui: &mut Ui| {
            ui.set_width(width);
            // A previous, shorter inspector must not cap this body's viewport.
            ui.set_max_height(max_height - 2.);
            ui.style_mut().scroll_animation = egui::style::ScrollAnimation::none();
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            ui.visuals_mut().override_text_color = Some(c.text);
            let dense = max_height <= 740. && (goal.is_some() || route.is_some());
            let inset = if dense { 8. } else { 0. };
            let (_, head) = ui.allocate_space(vec2(width, 68. - inset * 2.));
            describe(ui, head, title);
            let margin = if small { 10. } else { 18. };
            let x = head.left() + margin;
            tracked(
                ui,
                pos2(x, head.top() + 24. - inset),
                title,
                bold(if small { 15. } else { 19. }),
                -0.3,
                c.text,
            );
            let mut sub = self.scope().to_owned();
            if !small && let Some(g) = self.gs {
                sub.push_str(&format!(" · Last event {}", stamp(g.last_event)));
            }
            if !small && let Some(mode) = self.activity {
                sub.push_str(&format!(" · Current activity · {mode}"));
            }
            let text_width = (width - 2. * margin - 76.).max(1.);
            system::line_at(ui, pos2(x, head.top() + 48. - inset), text_width, &sub,
                FontId::proportional(11.), c.muted);
            if widgets::line_width(ui, &sub, FontId::proportional(11.)) > text_width {
                let bounds = Rect::from_min_size(pos2(x, head.top() + 39. - inset), vec2(text_width, 18.));
                ui.interact(bounds, id.with("scope"), egui::Sense::hover()).on_hover_text(&sub);
            }
            ui.painter()
                .hline(head.x_range(), head.bottom(), Stroke::new(1., c.rule));
            let initial = ui.data_mut(|d| {
                let key = id.with("record-focus");
                let old = d.get_temp::<u8>(key);
                d.insert_temp(key, section as u8);
                old != Some(section as u8)
            });
            for (icon, tip, offset) in [
                ("expand", if *expanded { "Restore" } else { "Expand" }, 36.),
                ("x", "Close", 0.),
            ] {
                let rect = Rect::from_center_size(
                    pos2(head.right() - margin - 15. - offset, head.center().y),
                    Vec2::splat(30.),
                );
                let response = hit(ui, rect, ("detail", icon), tip, None, true).on_hover_text(tip);
                ui.painter().rect_filled(
                    rect,
                    4.,
                    if response.hovered() {
                        c.tool_hover
                    } else {
                        c.control
                    },
                );
                icons::paint(ui, icon, rect.center(), 15., c.text);
                if initial && icon == "x" {
                    response.request_focus();
                }
                focus(ui, &response, c);
                if response.clicked() {
                    if icon == "x" {
                        close = true;
                    } else {
                        *expanded = !*expanded;
                    }
                }
            }
            let footer = if width < 410. && finance { 78. } else { 43. };
            let urgent = self.watch.filter(|(label, _)| label.starts_with("Immediate"));
            if let Some((label, _)) = urgent && super::board::watch::banner(ui, c, label) {
                *next = Section::Watch;
            }
            let before_tabs = ui.cursor().top();
            let fixed_summary = max_height >= 450.
                && width >= 640.
                && goal
                    .as_ref()
                    .is_some_and(|(view, _)| view.item.is_some_and(|o| o.draft.title.len() <= 100));
            if let Some((view, state)) = &mut goal && view.item.is_none() {
                ui.add_space(if dense { 3. } else { 8. });
                Frame::new().inner_margin(Margin::symmetric(margin as i8, 0)).show(ui, |ui| {
                    if action(ui, c, "Explain relevant terminology") {
                        state.explain = !state.explain;
                    }
                });
                ui.add_space(4.);
            }
            if fixed_summary && let Some((view, _)) = &goal {
                Frame::new()
                    .inner_margin(Margin::symmetric(margin as i8, 0))
                    .show(ui, |ui| view.summary(ui, LayoutSpec(c)));
            }
            // Measure the wrapped controls before sizing the scrollable record.
            let mut explain = None;
            let tab_row: Option<(&[&str], &mut usize)> = if let Some((_, state)) = &mut system {
                Some((&system::TABS, &mut state.tab))
            } else if let Some((_, state, _)) = &mut route {
                Some((&route::TABS, &mut state.tab))
            } else if let Some((view, state)) = &mut goal && view.item.is_some() {
                explain = Some(&mut state.explain);
                Some((objective::TABS, &mut state.tab))
            } else {
                None
            };
            if let Some((titles, tab)) = tab_row {
                ui.add_space(if dense { 1. } else { 5. });
                Frame::new().inner_margin(Margin::symmetric(margin as i8, 0))
                    .show(ui, |ui| record_tabs(ui, c, titles, tab, explain));
            }
            let tabs_height = ui.cursor().top() - before_tabs;
            let height = (max_height - head.height() - tabs_height - footer - 3.
                - if urgent.is_some() { 40. } else { 0. }).max(1.);
            let mut area = egui::ScrollArea::vertical()
                .id_salt(("records", section as u8))
                .max_height(height)
                .min_scrolled_height(0.)
                .auto_shrink([false, true]);
            if let Some((view, state)) = &system {
                area = area.id_salt(("system",view.address(),state.tab));
            }
            if let Some((_, state, _)) = &route {
                area = area.id_salt(("route", state.scroll_id()));
            }
            if let Some((view, state)) = &goal {
                area = area.id_salt(("objective", view.identity, state.tab));
                let changed = ctx.data_mut(|d| {
                    let key = id.with("objective-tab");
                    let old = d.get_temp::<usize>(key);
                    d.insert_temp(key, state.tab);
                    old != Some(state.tab)
                });
                if initial || changed {
                    area = area.vertical_scroll_offset(0.);
                }
            }
            let environment_links = environment.as_ref().filter(|_| width >= 900.)
                .map(|panel| panel.view.workspace());
            if let Some(panel) = &environment {
                area = area.id_salt(("environment", panel.view.identity));
            }
            let content = |ui: &mut Ui| {
                page_detail(ui, height);
                let pad = if fixed_summary {
                    Margin::symmetric(margin as i8, 1)
                } else if small {
                    Margin::symmetric(10, 12)
                } else if *expanded {
                    Margin::symmetric(22, 18)
                } else {
                    Margin::symmetric(18, 14)
                };
                Frame::new().inner_margin(pad).show(ui,|ui|{
                    ui.set_min_width(ui.available_width());
                    ui.spacing_mut().item_spacing=vec2(12.,0.);
                    let layout=LayoutSpec(c);
                    if matches!(section, Section::Route | Section::Environment)
                        && let Some(stop) = &self.services.station
                        && stop.show(ui, true)
                    {
                        *destination = Some(Action::InspectStop);
                    }
                    if let Some((view, state)) = system {
                        view.inspect(ui,layout,state,next,destination,system_links);
                        return;
                    }
                    if let Some((view, state, advice)) = route {
                        view.inspect(ui,layout,state,advice,self.mission,destination,width >= 735.);
                        return;
                    }
                    if let Some((view, state)) = goal {
                        view.inspect(fixed_summary, ui, layout, state, next, destination);
                        return;
                    }
                    if let Some(panel) = environment {
                        panel.inspect(ui, layout, next, destination, environment_links.is_some());
                        return;
                    }
                    match (section,self.gs){
                        (Section::Connections,_)=>self.connections(ui,layout,destination),
                        (Section::Commander,Some(gs))=>self.commander(ui,layout,gs,next),
                        (Section::Session,Some(gs))=>self.finance(ui,layout,gs,destination),
                        (Section::Holdings,Some(gs))=>self.holdings_record(ui,layout,gs,destination),
                        _=>{
                            layout.group(ui,"Journal coverage",|ui|{
                                ui.label("No active commander record is available. Check the journal source in Settings.");
                                if action(ui,c,"Open Settings"){*destination=Some(Action::JournalSettings);}
                            });
                        }
                    }
                });
            };
            area.show(ui, content);
            let (_, foot) = ui.allocate_space(vec2(width, footer));
            ui.painter()
                .hline(foot.x_range(), foot.top(), Stroke::new(1., c.rule));
            let mut links = foot.shrink2(vec2(margin, 7.));
            let close_rect = links.split_left_right_at_x(links.right() - 62.).1;
            links.max.x = close_rect.left() - 8.;
            let mut row = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(links)
                    .layout(Layout::left_to_right(Align::Center).with_main_wrap(true)),
            );
            row.spacing_mut().item_spacing = vec2(7., 5.);
            if let Some((label, tint)) = self.watch.filter(|_| urgent.is_none()) {
                let reserve = if environment_links.is_some() { 690. } else if system_links { 520. } else if section == Section::Route && width >= 735. {
                    240.
                } else if finance { 216. } else { 0. };
                let long = format!("Watch · {label}");
                let text = if small || widgets::line_width(ui, &long, FontId::proportional(11.))
                    + 26. + reserve > links.width() {
                    "Watch".into()
                } else {
                    long
                };
                let watch = row.add(
                        egui::Button::new(RichText::new(text).size(11.).color(tint))
                            .truncate()
                            .min_size(vec2(0., 28.)),
                    ).on_hover_text(label);
                watch.ctx.accesskit_node_builder(watch.id, |node| node.set_label(format!("Watch · {label}")));
                if watch.clicked() {
                    *next = Section::Watch;
                }
            }
            if section == Section::Route && width >= 735. {
                route::links(&mut row, destination);
            }
            if let Some(primary) = environment_links {
                environment::links(&mut row, c, primary, destination);
            }
            if system_links {
                system::links(&mut row,destination);
            }
            if finance && self.gs.is_some() {
                for (key, title) in [
                    (Section::Session, "Session finances"),
                    (Section::Holdings, "Holdings"),
                ] {
                    if row
                        .selectable_label(key == section, RichText::new(title).size(11.))
                        .clicked()
                    {
                        *next = key;
                    }
                }
            }
            let mut dismiss = ui.new_child(egui::UiBuilder::new()
                .max_rect(close_rect).layout(Layout::right_to_left(Align::Center)));
            close |= action(&mut dismiss, c, "Close");
        };
        close |= modal.show(ctx, body).should_close();
        if close || destination.is_some() || *next != section {
            ctx.data_mut(|d| d.remove::<u8>(id.with("record-focus")));
            ctx.request_repaint();
        }
        close
    }
}

#[derive(Clone, Copy)]
struct LayoutSpec(Colors);

impl LayoutSpec {
    fn rule(self, ui: &mut Ui) {
        let area = ui.available_rect_before_wrap();
        ui.painter()
            .hline(area.x_range(), area.top(), Stroke::new(1., self.0.rule));
        ui.add_space(1.);
    }
    fn group(self, ui: &mut Ui, title: &str, body: impl FnOnce(&mut Ui)) {
        let c = self.0;
        Frame::new()
            .stroke(Stroke::new(1., c.divider))
            .corner_radius(5)
            .inner_margin(12)
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                let (_, r) = ui.allocate_space(vec2(ui.available_width(), 15.));
                tracked(
                    ui,
                    r.left_center(),
                    &title.to_uppercase(),
                    bold(10.5),
                    0.65,
                    c.text,
                );
                ui.add_space(10.);
                body(ui);
            });
    }
    fn grid(self, ui: &mut Ui, count: usize, mut draw: impl FnMut(&mut Ui, usize)) {
        let w = ui.ctx().content_rect().width();
        let cols = if w <= 700. {
            1
        } else if w <= 1100. {
            count.min(2)
        } else {
            count
        };
        for start in (0..count).step_by(cols) {
            if start > 0 {
                ui.add_space(12.);
            }
            ui.columns(cols, |columns| {
                for (i, col) in columns.iter_mut().enumerate() {
                    if start + i < count {
                        draw(col, start + i);
                    }
                }
            });
        }
    }
    fn facts(self, ui: &mut Ui, pairs: &[(&str, String)]) {
        let c = self.0;
        let cols = if ui.available_width() < 242. { 1 } else { 2 };
        for (i, row) in pairs.chunks(cols).enumerate() {
            if i > 0 {
                ui.add_space(10.);
            }
            ui.columns(cols, |columns| {
                for (ui, (key, value)) in columns.iter_mut().zip(row) {
                    let (_, r) = ui.allocate_space(vec2(ui.available_width(), 14.));
                    describe(ui, r, key);
                    tracked(
                        ui,
                        r.left_center(),
                        &key.to_uppercase(),
                        FontId::proportional(9.),
                        0.55,
                        c.dim,
                    );
                    ui.add_space(2.);
                    ui.with_layout(Layout::top_down(Align::Min), |ui| {
                        ui.add(
                            egui::Label::new(RichText::new(value).font(display(13.)).color(c.text))
                                .wrap(),
                        );
                    });
                    ui.add_space(2.);
                }
            });
        }
    }
    fn table(self, ui: &mut Ui, head: &[&str], rows: &[Vec<String>], mono: bool) {
        let widths:&[f32]=if head.len()==2 { &[0.4,0.6] }else{ &[0.32,0.28,0.4] };
        self.columns_table(ui,head,rows,mono,widths);
    }
    fn columns_table(self,ui:&mut Ui,head:&[&str],rows:&[Vec<String>],mono:bool,widths:&[f32]){
        let c = self.0;
        for i in 0..=rows.len() {
            if i > 0 {
                self.rule(ui);
            }
            let n = head.len();
            let w = ui.available_width();
            let mut x = 0.;
            let mut h: f32 = 0.;
            let mut cells = Vec::new();
            for j in 0..n {
                let cw = w * widths[j];
                let font = if i == 0 {
                    FontId::proportional(10.)
                } else if j == 1 && mono {
                    FontId::monospace(11.)
                } else {
                    FontId::proportional(12.)
                };
                let color = if i == 0 {
                    c.muted
                } else if rows[i - 1][j] == "Unknown" {
                    c.warn
                } else {
                    c.text
                };
                let value = if i == 0 {
                    head[j].to_uppercase()
                } else {
                    rows[i - 1][j].clone()
                };
                let galley = ui.painter().layout(value, font, color, cw - 6.);
                h = h.max(galley.size().y);
                cells.push((
                    if j == n - 1 { w - galley.size().x } else { x },
                    galley,
                    color,
                ));
                x += cw;
            }
            let (_, r) = ui.allocate_space(vec2(w, h + if i == 0 { 8. } else { 11. }));
            describe(
                ui,
                r,
                &if i == 0 {
                    head.join(" · ")
                } else {
                    rows[i - 1].join(" · ")
                },
            );
            for (x, g, col) in cells {
                ui.painter()
                    .galley(r.left_center() + vec2(x, -g.size().y / 2.), g, col);
            }
        }
    }
    fn summary(
        self,
        ui: &mut Ui,
        image: Option<&'static str>,
        label: &str,
        value: &str,
        sub: &str,
        note: &str,
    ) {
        let c = self.0;
        let w = ui.available_width();
        let small = w < 600.;
        let indent = if image.is_some() { 70. } else { 0. };
        let font = match image {
            Some("user") => bold(22.),
            Some(_) => bold(18.),
            None => FontId::monospace(26.),
        };
        let max = if small { w } else { w * 0.55 } - indent;
        let name = ui.painter().layout(value.into(), font, c.text, max);
        let detail = ui
            .painter()
            .layout(sub.into(), FontId::proportional(11.), c.muted, max);
        let meta = ui.painter().layout(
            note.into(),
            FontId::proportional(11.),
            c.muted,
            if small { w } else { w * 0.45 },
        );
        let top = if label.is_empty() { 0. } else { 14. };
        let h = (top + name.size().y + detail.size().y + 2.)
            .max(50.)
            .max(if small { 0. } else { meta.size().y });
        let (_, r) = ui.allocate_space(vec2(w, h));
        describe(ui, r, &format!("{label} {value} · {sub} · {note}"));
        if let Some(icon) = image {
            let tile = Rect::from_center_size(r.left_center() + vec2(25., 0.), Vec2::splat(50.));
            let dark = ui.visuals().dark_mode && !c.contrast;
            ui.painter().rect_filled(
                tile,
                6.,
                if dark {
                    Color32::from_rgb(46, 38, 30)
                } else {
                    c.selected
                },
            );
            ui.painter().rect_stroke(
                tile,
                6.,
                Stroke::new(
                    1.,
                    if dark {
                        Color32::from_rgb(121, 91, 62)
                    } else {
                        c.accent
                    },
                ),
                egui::StrokeKind::Inside,
            );
            icons::paint(ui, icon, tile.center(), 28., c.accent);
        }
        let at = r.left_center() + vec2(indent, -(top + name.size().y + detail.size().y + 2.) / 2.);
        if !label.is_empty() {
            tracked(ui, at + vec2(0., 6.), label, bold(9.), 0.65, c.dim);
        }
        ui.painter()
            .galley(at + vec2(0., top + name.size().y + 2.), detail, c.muted);
        ui.painter().galley(at + vec2(0., top), name, c.text);
        if small {
            ui.add_space(6.);
            ui.label(RichText::new(note).size(11.).color(c.muted));
        } else {
            ui.painter().galley(
                r.right_center() - vec2(meta.size().x, meta.size().y / 2.),
                meta,
                c.muted,
            );
        }
        ui.add_space(13.);
        self.rule(ui);
        ui.add_space(13.);
    }
}

fn known(s: &str) -> &str {
    if s.trim().is_empty() { UNKNOWN } else { s }
}
fn ship(gs: &GameState) -> &str {
    gs.fleet.current().map_or(UNKNOWN, |s| {
        if s.name.trim().is_empty() {
            known(&s.type_name)
        } else {
            &s.name
        }
    })
}
pub(super) fn estimate(n: i64) -> String {
    if n > 0 {
        format!("≈ {}", credits(n))
    } else {
        "None recorded".into()
    }
}

impl Records<'_> {
    fn cash(&self, gs: &GameState) -> (&'static str, String, String) {
        let Some(b) = self.services.balance else {
            return ("UNVERIFIED", UNKNOWN.into(), UNKNOWN.into());
        };
        let (basis, value) = if let Some((n, _)) = b.tracked {
            ("TRACKED ESTIMATE", n)
        } else if b.fresh {
            ("CONFIRMED", b.confirmed)
        } else {
            ("RETAINED", b.confirmed)
        };
        let delta = if gs.session.start.is_zero() || gs.financial.opening.is_none() || b.confirmed_at < gs.session.start {
            UNKNOWN.into()
        } else {
            let n = value.saturating_sub(gs.financial.opening.unwrap_or_default());
            format!(
                "{}{}{}",
                if b.tracked.is_some() { "≈ " } else { "" },
                if n >= 0 { "+" } else { "" },
                credits(n)
            )
        };
        (basis, credits(value), delta)
    }
    fn commander(&self, ui: &mut Ui, l: LayoutSpec, gs: &GameState, next: &mut Section) {
        let c = &gs.cmdr;
        let loc = &gs.location;
        let location = commander_location(gs, self.live);
        let ship_label = if self.live && gs.in_own_main_ship() { "Ship" } else { "Last recorded ship" };
        let context = format!("{ship_label} · {} / {location} · {}", ship(gs), known(&loc.system));
        let (basis, amount, delta) = self.cash(gs);
        let legal = gs.legal_state.as_deref().unwrap_or(UNKNOWN);
        let verified = self.services.verified;
        let scope = if !verified {
            "Identity unverified"
        } else {
            self.scope()
        };
        l.summary(
            ui,
            Some("user"),
            if self.live {
                "COMMANDER PROFILE"
            } else {
                "LAST RECORDED IDENTITY"
            },
            &format!("CMDR {}", known(&c.name)),
            &context,
            &format!("{scope} · {} · Legal status · {legal}", known(&c.game_mode)),
        );
        let rank = |kind: RankKind| {
            let mut name = c
                .reported_rank(kind)
                .map_or("Unknown", |_| c.rank_name(kind))
                .to_string();
            if let Some(progress) = c.reported_rank_progress(kind) {
                name.push_str(&format!(" · {progress}%"));
            } else if c.reported_rank(kind).is_some() {
                name.push_str(" · progress unknown");
            }
            name
        };
        l.grid(ui, 3, |ui, index| match index {
            0 => l.group(ui, "Current command", |ui| {
                l.facts(
                    ui,
                    &[
                        (ship_label, ship(gs).into()),
                        (location, known(&loc.system).into()),
                        (
                            "Station / body",
                            loc.station
                                .as_ref()
                                .filter(|s| crate::station::station_time(gs, s).is_some())
                                .map(|s| s.display_name())
                                .or(loc.body.as_deref().filter(|_| !loc.hyperspace && gs.journal_arrival_in_session))
                                .unwrap_or(UNKNOWN)
                                .into(),
                        ),
                        (
                            "Situation",
                            if loc.hyperspace {
                                "In hyperspace".into()
                            } else if loc.system.is_empty() || !gs.journal_arrival_in_session {
                                UNKNOWN.into()
                            } else {
                                if loc.docked {
                                    "Docked".into()
                                } else if loc.landed {
                                    "Landed".into()
                                } else {
                                    loc.situation()
                                }
                            },
                        ),
                        (
                            "Active objective",
                            self.objective
                                .map_or("None recorded", |o| o.draft.title.as_str())
                                .into(),
                        ),
                        ("Scope", scope.into()),
                    ],
                )
            }),
            1 => l.group(ui, "Pilot ranks", |ui| {
                let rows = [
                    RankKind::Combat,
                    RankKind::Trade,
                    RankKind::Explore,
                    RankKind::Soldier,
                    RankKind::Exobiologist,
                    RankKind::Cqc,
                ]
                .map(|k| vec![k.label().into(), rank(k)]);
                l.table(ui, &["Career", "Rank"], &rows, true);
            }),
            _ => l.group(ui, "Affiliations & permissions", |ui| {
                let power = c.powerplay.as_ref().map_or_else(
                    || {
                        if c.powerplay_observed {
                            "No pledge".into()
                        } else {
                            UNKNOWN.into()
                        }
                    },
                    |pp| format!("{} · rank {} · {} merits", pp.power, pp.rank, pp.merits),
                );
                let rep = loc
                    .info
                    .factions
                    .iter()
                    .find(|f| Some(&f.name) == loc.info.controlling_faction.as_ref())
                    .and_then(|f| Some(format!("{} · {:.1}", f.name, f.my_reputation?)))
                    .unwrap_or_else(|| "Not verified".into());
                l.table(
                    ui,
                    &["Record", "Value"],
                    &[
                        vec!["Federation".into(), rank(RankKind::Federation)],
                        vec!["Empire".into(), rank(RankKind::Empire)],
                        vec!["Power pledge".into(), power],
                        vec!["Permits".into(), "Not itemized".into()],
                        vec!["Local reputation".into(), rep],
                    ],
                    false,
                );
            }),
        });
        ui.add_space(12.);
        l.group(ui, "Career & records", |ui| {
            let squad = c.squadron.as_ref().map_or(
                if c.squadron_observed {
                    "No squadron"
                } else {
                    UNKNOWN
                },
                |s| s.name.as_str(),
            );
            let applications = if c.squadron_applications.is_empty() {
                String::new()
            } else {
                format!(" · Applied to {}", c.squadron_applications.join(", "))
            };
            l.facts(
                ui,
                &[
                    ("Credits", format!("{amount} · {}", basis.to_lowercase())),
                    ("Session balance change", delta),
                    (
                        "Career statistics",
                        if c.statistics.is_some() {
                            stamp(c.statistics_at)
                        } else {
                            "Not loaded".into()
                        },
                    ),
                    ("Journal history", stamp(gs.last_event)),
                    (
                        "Engineers unlocked",
                        if c.engineers.is_empty() {
                            UNKNOWN.into()
                        } else {
                            c.unlocked_engineers().count().to_string()
                        },
                    ),
                    ("Squadron", format!("{squad}{applications}")),
                ],
            );
            ui.add_space(10.);
            ui.horizontal_wrapped(|ui| {
                for (title, key) in [
                    ("Credits & holdings ↗", Section::Session),
                    ("Active objective ↗", Section::Objective),
                    ("Connections ↗", Section::Connections),
                ] {
                    if action(ui, l.0, title) {
                        *next = key;
                    }
                }
            });
        });
    }
    fn finance(
        &self,
        ui: &mut Ui,
        l: LayoutSpec,
        gs: &GameState,
        destination: &mut Option<Action>,
    ) {
        let s = &gs.session;
        let (basis, cash, change) = self.cash(gs);
        let flow = gs.cash_flow();
        // A correction changes the observed balance without becoming a receipt.
        let difference = flow.unexplained.filter(|v| *v != 0);
        let delta = if difference.is_some() { credits(flow.movement) } else { change.clone() };
        let balance = self.services.balance;
        let elapsed = if s.start.is_zero() {
            UNKNOWN.into()
        } else {
            duration(s.duration_secs(if self.live {
                Timestamp::now()
            } else {
                s.end.unwrap_or(gs.last_event)
            }))
        };
        let mut note =
            "Cash movement can include transfers. Held assets are separate from realized earnings."
                .to_owned();
        if let Some(b) = balance {
            note.push_str(&format!(
                "\n{} · {}",
                b.confirmed_text(),
                stamp(b.confirmed_at)
            ));
            if let Some((_, at)) = b.tracked {
                note.push_str(&format!(" · Estimate through {}", stamp(at)));
            }
        }
        l.summary(
            ui,
            None,
            &if basis == "RETAINED" {
                "LAST RECORDED CASH BALANCE".into()
            } else {
                format!("CASH BALANCE · {basis}")
            },
            &cash,
            &format!("Session net cash flow · {delta}"),
            &note,
        );
        financial::reconciliation(ui, l, gs, &flow);
        let exo = gs.objective_sample_estimate().map_or_else(|| "Unverified".into(), estimate);
        let mapping = financial::mapping(gs);
        let rewards = self.mission.map_or(&[][..], |m| m.reward_rows.as_slice());
        let market_gross = self.mission.filter(|m| m.trade)
            .and_then(|m| m.gross_sale)
            .map(|gross| format!("{} Cr", nexus_data::names::group_unsigned(gross)));
        let proceeds = market_gross.as_deref().or_else(|| rewards
            .iter()
            .find(|r| r.label == "Objective-attributed Vista payout")
            .map(|r| r.value.as_str())).unwrap_or(UNKNOWN);
        let cargo_cost = self.mission.and_then(|m| m.held_cost).map(|(qty,cost)| {
            format!("{} Cr · {} t unsold by receipts",nexus_data::names::group_unsigned(cost),qty)
        });
        let held = cargo_cost.as_deref().unwrap_or_else(|| rewards
            .iter()
            .find(|r| r.label == "Held biological data estimate")
            .map_or(UNKNOWN, |r| r.value.as_str()));
        let cargo = &gs.inventory.cargo;
        let capacity = gs.fleet.measurements.cargo_capacity.or_else(|| {
            gs.fleet
                .current()
                .map(|s| s.cargo_capacity)
                .filter(|v| *v > 0)
        });
        let occupancy = if cargo.updated.is_zero() {
            UNKNOWN.into()
        } else {
            format!(
                "{} / {} t",
                cargo.total(),
                capacity.map_or("?".into(), |n| n.to_string())
            )
        };
        let carrier = gs
            .carriers(Timestamp::now())
            .into_iter()
            .find(|(k, _)| *k != CarrierKind::Squadron)
            .map_or_else(
                || "None recorded".into(),
                |(_, c)| format!("{} · {}", c.callsign, if c.balance_updated.is_zero(){UNKNOWN.into()}else{credits(c.finance.carrier_balance)}),
            );
        l.grid(ui, 3, |ui, i| match i {
            0 => l.group(ui, "Cash & settlement", |ui| {
                l.facts(
                    ui,
                    &[
                        ("Session net cash flow", delta.clone()),
                        (if market_gross.is_some() { "Mission sale proceeds · gross" } else { "Mission realized proceeds" }, proceeds.into()),
                        (
                            "Receipts / attribution",
                            if market_gross.is_some() {
                                "Journal market sale"
                            } else if rewards.is_empty() {
                                "Not established"
                            } else {
                                "See activity records"
                            }
                            .into(),
                        ),
                        ("Session duration", elapsed.clone()),
                    ],
                )
            }),
            1 => l.group(ui, "Held / exposed value", |ui| {
                l.facts(
                    ui,
                    &[
                        ("Cargo occupancy", occupancy.clone()),
                        ("Held estimate / cost", held.into()),
                        ("Biological data", exo.clone()),
                        ("Mapping data", mapping.clone()),
                    ],
                )
            }),
            _ => l.group(ui, "Assets & obligations", |ui| {
                l.facts(
                    ui,
                    &[
                        (if self.live && gs.in_own_main_ship() { "Current ship" } else { "Last recorded ship" }, ship(gs).into()),
                        (
                            "Ships on record",
                            if gs.fleet.ships.is_empty() {
                                UNKNOWN.into()
                            } else {
                                gs.fleet.ships.len().to_string()
                            },
                        ),
                        ("Carrier / bank", carrier.clone()),
                        (
                            "Rebuy",
                            gs.fleet
                                .current()
                                .filter(|v| v.rebuy > 0)
                                .map_or_else(|| UNKNOWN.into(), |v| credits(v.rebuy)),
                        ),
                    ],
                )
            }),
        });
        ui.add_space(12.);
        l.group(ui, "Current activity accounting", |ui| {
            let mut rows = vec![
                vec!["Commander cash".into(), cash, basis.to_lowercase()],
                vec![
                    "Session cash flow".into(),
                    delta,
                    "Net cash movement".into(),
                ],
            ];
            if let Some(gap) = difference {
                rows.push(vec!["Balance change".into(), change, format!("{} unexplained · excluded from cash flow",credits(gap))]);
            }
            if let Some(cost) = &cargo_cost {
                rows.push(vec!["Open purchase basis".into(),cost.clone(),"Verify cargo still aboard".into()]);
            }
            if rewards.is_empty() {
                rows.push(vec![
                    "Mission realized".into(),
                    UNKNOWN.into(),
                    "No attributed receipt".into(),
                ]);
                rows.push(vec![
                    "Relevant exposure".into(),
                    UNKNOWN.into(),
                    "No linked estimate".into(),
                ]);
            } else {
                rows.extend(
                    rewards
                        .iter()
                        .map(|r| vec![r.label.into(), r.value.clone(), r.basis.clone()]),
                );
            }
            l.table(ui, &["Record", "Value", "Treatment"], &rows, true);
        });
        ui.add_space(12.);
        let coverage = |ui: &mut Ui| {
            let mut summary = if s.start.is_zero() {
                "Session unavailable · no session start recorded".into()
            } else {
                format!(
                    concat!(
                        "Ledger movement {} · Operating costs {} · {} jumps · {:.0} ly · ",
                        "{} scanned / {} mapped · {} organics analysed · {} missions completed"
                    ),
                    credits(flow.movement),
                    credits(flow.operating()),
                    s.jumps,
                    s.distance_ly,
                    s.bodies_scanned,
                    s.bodies_mapped,
                    s.organics_analysed,
                    s.missions_completed
                )
            };
            if !s.start.is_zero() {
                summary.push_str(&format!(" · Realized cargo margin {} · Unexplained difference {}",
                    financial::margin(&flow), financial::difference(&flow)));
            }
            if gs.exobio.doubtful_sales().next().is_some() {
                summary.push_str(
                    " · Some biological samples may already have sold. Estimate may be overstated.",
                );
            }
            ui.label(RichText::new(summary).size(12.).color(l.0.muted));
            ui.add_space(4.);
            ui.label(RichText::new("Mapping and biological data are unredeemed estimates. Missing records do not establish a zero balance.").size(12.).color(l.0.muted));
        };
        l.group(ui, "Financial coverage", coverage);
        ui.add_space(7.);
        l.rule(ui);
        ui.add_space(7.);
        let history = ui
            .horizontal_wrapped(|ui| {
                if action(ui, l.0, "Open Statistics workspace →") {
                    *destination = Some(Action::Open(Page::Statistics));
                }
                if action(ui, l.0, "Credits ledger") {
                    *destination = Some(Action::Holdings(Page::Logbook));
                }
                let key = ui.make_persistent_id("balance-history");
                let mut open = ui.data(|d| d.get_temp::<bool>(key)).unwrap_or(false);
                if action(
                    ui,
                    l.0,
                    if open {
                        "Hide balance history"
                    } else {
                        "Balance history"
                    },
                ) {
                    open = !open;
                    ui.data_mut(|d| d.insert_temp(key, open));
                }
                open
            })
            .inner;
        if history {
            ui.add_space(12.);
            l.group(ui, "Session balance observations", |ui| {
                session_balance(ui, gs);
                for (at, n) in balance_samples(gs) {
                    ui.label(format!("{}   {}", stamp(at), credits(n)));
                }
            });
        }
    }
}

impl LayoutSpec {
    fn services(self, ui: &mut Ui, rows: &[(&str, &str, &str, &str, bool)]) {
        let c = self.0;
        for (i, &(name, mode, state, reason, good)) in rows.iter().enumerate() {
            if i > 0 {
                self.rule(ui);
            }
            let w = ui.available_width();
            let widths = [
                (w - 16.) * 1.05 / 3.55,
                (w - 16.) * 0.9 / 3.55,
                (w - 16.) * 1.6 / 3.55,
            ];
            let name = ui
                .painter()
                .layout(name.into(), display(12.), c.text, widths[0]);
            let mode =
                ui.painter()
                    .layout(mode.into(), FontId::proportional(11.), c.muted, widths[0]);
            let state = ui.painter().layout(
                known(state).into(),
                display(11.),
                if good { c.green } else { c.muted },
                widths[1],
            );
            let reason =
                ui.painter()
                    .layout(reason.into(), FontId::proportional(11.), c.muted, widths[2]);
            let h = (name.size().y + mode.size().y + 3.)
                .max(state.size().y)
                .max(reason.size().y);
            let (_, r) = ui.allocate_space(vec2(w, h + 17.));
            describe(
                ui,
                r,
                &format!(
                    "{} · {} · {} · {}",
                    name.text(),
                    mode.text(),
                    state.text(),
                    reason.text()
                ),
            );
            let at = r.left_top() + vec2(0., 8.5);
            ui.painter()
                .galley(at + vec2(0., name.size().y + 3.), mode, c.muted);
            ui.painter().galley(at, name, c.text);
            ui.painter()
                .galley(at + vec2(widths[0] + 8., 0.), state, c.muted);
            ui.painter()
                .galley(at + vec2(w - widths[2], 0.), reason, c.muted);
        }
    }
}
impl Records<'_> {
    fn connections(&self, ui: &mut Ui, l: LayoutSpec, dest: &mut Option<Action>) {
        let svc = self.services;
        let local = crate::launch::local_only();
        let limitation = if local {
            "Local only · external requests disabled"
        } else {
            "Service configuration does not establish a live connection."
        };
        let journal = self.gs.map_or_else(
            || self.status.to_owned(),
            |g| format!("Last event · {}", stamp(g.last_event)),
        );
        let process = match svc.process {
            Some(true) => "Running",
            Some(false) => "Not running",
            None => "Not verified",
        };
        let route = svc
            .route
            .map_or_else(|| "Not checked".into(), |r| format!("{r:?}"));
        let feed = svc.feed.as_deref().unwrap_or("No feed report");
        let [eddn, edsm, inara, edastro] = svc.uploads;
        let coverage = if self.live {
            "Local journal observed"
        } else if self.gs.is_some() {
            "Retained local records"
        } else {
            "Limited local evidence"
        };
        l.summary(ui, Some("net"), "", coverage, &journal, limitation);
        l.grid(ui, 2, |ui, col| {
            if col == 0 {
                l.group(ui, "Game and local ingestion", |ui| {
                    l.services(
                        ui,
                        &[
                            (
                                "Game process",
                                "Process observation",
                                process,
                                if svc.process.is_some() {
                                    "Local process monitor"
                                } else {
                                    "Process observation unavailable"
                                },
                                svc.process == Some(true),
                            ),
                            (
                                "Journal",
                                "Local event feed",
                                if self.gs.is_some() && crate::launch::isolated() {
                                    "Replay"
                                } else {
                                    self.scope()
                                },
                                &journal,
                                self.live,
                            ),
                            (
                                "Status / telemetry",
                                "Local snapshot",
                                if self.observed {
                                    "Current"
                                } else {
                                    "Unverified"
                                },
                                self.status,
                                self.observed,
                            ),
                            (
                                "Route / companion files",
                                "Local files",
                                &route,
                                "NavRoute snapshot",
                                self.live && route == "Current",
                            ),
                        ],
                    );
                });
                ui.add_space(12.);
                l.group(ui, "Permissions & diagnostics", |ui| {
                    l.facts(
                        ui,
                        &[
                            (
                                "Network consent",
                                if local {
                                    "Requests disabled"
                                } else {
                                    "Per service"
                                }
                                .into(),
                            ),
                            (
                                "Upload permission",
                                if svc.sync {
                                    "See individual services"
                                } else {
                                    "No active sharing reported"
                                }
                                .into(),
                            ),
                            (
                                "Local diagnostics",
                                if crate::launch::tracing_cockpit() {
                                    "Active"
                                } else {
                                    "Inactive"
                                }
                                .into(),
                            ),
                            (
                                "Replay isolation",
                                if crate::launch::isolated() {
                                    "Isolated test mode"
                                } else {
                                    "Standard run"
                                }
                                .into(),
                            ),
                        ],
                    );
                    ui.add_space(10.);
                    ui.label(RichText::new(&svc.totals).size(12.).color(l.0.muted));
                });
            } else {
                l.group(ui, "External integrations", |ui| {
                    l.services(
                        ui,
                        &[
                            (
                                "Spansh",
                                "Request-based",
                                if local { "Disabled" } else { "On request" },
                                svc.request,
                                false,
                            ),
                            (
                                "EDSM",
                                "Request / upload",
                                edsm,
                                "Upload policy · lookups on request",
                                false,
                            ),
                            (
                                "Inara",
                                "Request / account",
                                inara,
                                "Account sharing policy",
                                false,
                            ),
                            (
                                "Frontier CAPI",
                                "Authenticated",
                                svc.frontier,
                                "Sign-in state · see Accounts & sync",
                                false,
                            ),
                            (
                                "EDDN",
                                "Feed / uploads",
                                feed,
                                &format!("Upload · {eddn}"),
                                feed.starts_with("Receiving"),
                            ),
                            (
                                "EDAstro",
                                "Upload",
                                edastro,
                                "Journal sharing policy",
                                false,
                            ),
                            (
                                "AI provider",
                                "Authorized requests",
                                if svc.ai { "Configured" } else { "Not ready" },
                                "Authorization and budget apply per request",
                                false,
                            ),
                        ],
                    );
                });
            }
        });
        ui.add_space(7.);
        l.rule(ui);
        ui.add_space(7.);
        ui.horizontal_wrapped(|ui| {
            for page in [
                Page::Accounts,
                Page::Navigation,
                Page::Market,
                Page::Ask,
                Page::Settings,
            ] {
                if self.gs.is_none() && !matches!(page, Page::Accounts | Page::Settings) {
                    continue;
                }
                if action(
                    ui,
                    l.0,
                    if page == Page::Accounts {
                        "Open Accounts & sync workspace →"
                    } else {
                        page.label()
                    },
                ) {
                    *dest = Some(connection_target(page, svc, self.gs.is_some()));
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interaction::Screen;
    use crate::objectives::assessment::BalanceEvidence;

    #[test]
    fn holdings_doubtful_sale_and_market_dispatch() {
        use nexus_journal::events::{ScanOrganic,SellOrganicData};
        let mut gs=GameState::default();
        gs.exobio.on_scan_organic(&ScanOrganic{
            system_address:100, body:2, species:"$Codex_Ent_Stratum_07_Name;".into(),
            scan_type:"Analyse".into(), ..Default::default()
        }, Timestamp(10),None,"Alpha","Alpha 2",true);
        assert_eq!(gs.objective_sample_estimate(),Some(95_054_000));
        gs.exobio.on_sell(&SellOrganicData::default(), Timestamp(12));
        let services=Connections::default();
        let records=Records{
            gs:Some(&gs),mission:None,hidden_depots:&[],objective:None,live:false,
            status:"Retained",observed:false,services:&services,watch:None,activity:None
        };
        let mut screen=Screen::new(1040.,680.);
        let mut destination=None;
        let mut expanded=false;
        let mut section=Section::Holdings;
        let mut draw=|ui:&mut Ui|{
            records.show(ui.ctx(),&mut section,&mut expanded,&mut destination,None,None,None,None);
        };
        screen.settle(&mut draw);
        screen.rect("A sale omitted its samples");
        assert!(screen.find("95,054,000").is_none());
        screen.click("Market",&mut draw);
        assert!(matches!(destination,Some(Action::Open(Page::Market))));
        for (label, expected) in [("Exploration", Page::Exploration), ("Exobiology", Page::Exobiology), ("Missions", Page::Missions)] {
            let mut target = None;
            let mut draw = |ui: &mut Ui| {
                records.show(ui.ctx(), &mut section, &mut expanded, &mut target, None, None, None, None);
            };
            screen.settle(&mut draw);
            screen.click(label, &mut draw);
            assert!(matches!(target, Some(Action::Holdings(page)) if page == expected));
        }
    }

    #[test]
    fn connections_reveal_the_reported_navigation_error_and_journal_setup() {
        use crate::pages::navigation::Reveal;
        let mut svc = Connections::default();
        assert!(matches!(connection_target(Page::Settings, &svc, false), Action::JournalSettings));
        assert!(matches!(connection_target(Page::Settings, &svc, true), Action::Open(Page::Settings)));
        svc.itinerary_issue = Some("Itinerary not restored");
        assert!(matches!(connection_target(Page::Navigation, &svc, true), Action::InspectNavigation(Reveal::Recovery)));
        svc.failed_request = Some(1);
        assert!(matches!(connection_target(Page::Navigation, &svc, true), Action::InspectNavigation(Reveal::Failure)));
    }

    #[test]
    fn toolbar_record_transitions() {
        let mut screen = Screen::new(1440., 760.);
        let mut gs = GameState::default();
        gs.cmdr.name = "Test".into();
        gs.session.start = Timestamp(100);
        gs.session.start_credits = 900;
        gs.financial.opening = Some(900);
        gs.history.credit_samples.push((Timestamp(101), 1000));
        let services = Connections {
            verified: true,
            balance: Some(BalanceEvidence {
                confirmed: 1000,
                confirmed_at: Timestamp(101),
                tracked: Some((1250, Timestamp(102))),
                fresh: false,
            }),
            ..Default::default()
        };
        let records = Records {
            gs: Some(&gs),
            mission: None,
            hidden_depots: &[],
            objective: None,
            live: false,
            status: "Retained",
            observed: false,
            services: &services,
            watch: Some(("No current alert", Color32::GRAY)),
            activity: None,
        };
        assert_eq!(
            records.cash(&gs),
            ("TRACKED ESTIMATE", "1,250 Cr".into(), "≈ +350 Cr".into())
        );
        let mut section = Section::Commander;
        let mut expanded = false;
        let mut destination = None;
        let mut draw = |ui: &mut Ui| {
            records.show(ui.ctx(), &mut section, &mut expanded, &mut destination, None, None, None, None);
        };
        screen.settle(&mut draw);
        screen.whole("CMDR Test");
        let title = screen.rect("Commander profile");
        let toggle = |title: Rect| pos2(1440. - title.left() - 51., title.center().y + 10.);
        screen.click_at(toggle(title), &mut draw);
        let expanded_title = screen.rect("Commander profile");
        assert!(expanded_title.left() < title.left() - 80.);
        screen.click_at(toggle(expanded_title), &mut draw);
        assert!((screen.rect("Commander profile").left() - title.left()).abs() < 1.);
        screen.key(Key::PageDown, &mut draw);
        screen.click("Credits & holdings", &mut draw);
        screen.whole("CASH BALANCE · TRACKED ESTIMATE");
        screen.click("Holdings", &mut draw);
        screen.settle(&mut draw);
        screen.whole("COMMANDER CASH · TRACKED ESTIMATE");
        screen.rect("OUTSTANDING DATA");
        screen.rect("CLAIMS & INVENTORY");
        screen.click("Session finances", &mut draw);
        screen.settle(&mut draw);
        screen.click("Reconcile cash", &mut draw);
        screen.settle(&mut draw);
        screen.rect("BALANCE RECONCILIATION");
        screen.click("Transactions", &mut draw);
        screen.settle(&mut draw);
        screen.rect("No cash receipts");
        screen.click("Cargo margin", &mut draw);
        screen.settle(&mut draw);
        screen.rect("SESSION CARGO RECEIPTS");
        screen.click("Overview", &mut draw);
        screen.settle(&mut draw);
        screen.key(Key::PageDown, &mut draw);
        screen.click("Balance history", &mut draw);
        screen.key(Key::PageDown, &mut draw);
        screen.settle(&mut draw);
        screen.whole("Recorded session balance change");
        screen.key(Key::PageUp, &mut draw);
        screen.settle(&mut draw);
        screen.whole("CASH BALANCE · TRACKED ESTIMATE");
        screen.key(Key::PageDown, &mut draw);
        screen.click("Open Statistics workspace", &mut draw);
        assert!(matches!(destination, Some(Action::Open(Page::Statistics))));
    }
}
