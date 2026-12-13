use crate::game_media::{Catalogue, Subject};
use crate::theme::{display, pal, size};
use crate::widgets::{self, GAP, badge, bar, credits, duration, kv, short_credits};
use egui::{Align, Color32, Frame, Grid, Layout, RichText, Stroke, Ui, Vec2};
use egui_phosphor::regular as icon;
use nexus_data::ranks::RankKind;
use nexus_journal::Timestamp;
use nexus_model::carrier::CarrierKind;
use nexus_model::GameState;

pub enum Action {
    Open(super::Page),
    Ask(String),
    OpenConversation,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Section { Commander, Location, System, Session, Holdings, Objective, Ship }

fn jump(ui: &Ui, section: Section) {
    ui.ctx().data_mut(|data| data.insert_temp(egui::Id::new("dashboard-section"), Some(section)));
    ui.ctx().request_repaint();
}

fn anchor(ui: &mut Ui, section: Section, target: Option<Section>) {
    if target == Some(section) {
        ui.scroll_to_cursor(Some(Align::TOP));
    }
}

pub fn show(
    ui: &mut Ui,
    gs: &GameState,
    hidden_depots: &[u64],
    objective: Option<&crate::objectives::Objective>,
    memory: Option<&crate::objectives::Memory>,
    live: bool,
    input: &mut String,
    busy: bool,
    media: &Catalogue,
    planned: Option<&super::navigation::PlannedRoute>,
) -> Option<Action> {
    use super::Page;
    let id = ui.id().with("dashboard-details");
    let mut selected = ui.data_mut(|d| d.get_temp::<Section>(id));
    let mut destination = None;
    let mission = objective.and_then(|item| memory?.mission_view(item.id));
    let mut bounds = ui.available_rect_before_wrap();
    if bounds.height() >= 530.0 { bounds.max.y -= 10.0; }
    let [profile, place, funds, assets, goal, vessel, route, local, ask] = layout(bounds);
    ui.advance_cursor_after_rect(bounds);
    let mut tile = |rect, section, glyph, title, content: &mut dyn FnMut(&mut Ui)| {
        if card(ui, rect, glyph, title, content) { selected = Some(section); }
    };
    tile(profile, Section::Commander, icon::USER_CIRCLE, "Profile", &mut |ui| {
        line(ui, &gs.cmdr.name, 15.0, pal::text());
        caption(ui, &gs.cmdr.game_mode);
    });
    tile(place, Section::Location, icon::MAP_PIN, "Current location", &mut |ui| {
        let system = &gs.location.system;
        line(ui, if system.is_empty() { "Unknown" } else { system }, 17.0, pal::text());
        let situation = gs.location.situation();
        if situation != *system { caption(ui, situation); }
    });
    tile(funds, Section::Session, icon::WALLET, "Finances & session", &mut |ui| {
        let session = &gs.session;
        let now = if session.active() { Timestamp::now() } else { session.end.unwrap_or(gs.last_event) };
        if session.start.is_zero() {
            line(ui, "Session unavailable", 14.0, pal::dim());
        } else {
            let delta = gs.cmdr.credits - session.start_credits;
            line(ui, format!("{} change", short_credits(delta)), 17.0, pal::text());
            caption(ui, format!("{} elapsed", duration(session.duration_secs(now))));
        }
    });
    tile(assets, Section::Holdings, icon::VAULT, "Holdings", &mut |ui| {
        line(ui, format!("{} ship{}", gs.fleet.ships.len(), if gs.fleet.ships.len() == 1 { "" } else { "s" }), 17.0, pal::text());
        caption(ui, format!("{} fleet value", short_credits(gs.fleet.total_value())));
    });
    tile(goal, Section::Objective, icon::TARGET, "Active objective", &mut |ui| {
        let large = ui.available_height() >= 185.0;
        let title = objective.map_or(if memory.is_some() { "No active objective" } else { "Objective records unavailable" },
            |o| o.draft.title.as_str());
        let spacious = ui.available_height() >= 245.0;
        headline(ui, title, if spacious { 25.0 } else { 18.0 }, spacious);
        if let Some(o) = objective {
            if spacious { caption(ui, o.draft.criterion.summary()); }
            if let Some(progress) = o.current_progress(live.then_some(gs)) {
                let c = &o.draft.criterion;
                let target = c.target();
                if target > 0 {
                    line(ui, format!("{} of {}", c.amount(progress.confirmed), c.amount(target)), 16.0, pal::text());
                    bar(ui, progress.confirmed.min(target) as f32 / target as f32, pal::accent(), 6.0, None);
                }
                let at = progress.observed_at.map(|t| format!(" · {}", t.to_local_string("%d %b %Y %H:%M:%S"))).unwrap_or_default();
                caption(ui, format!("{}{at}", progress.source.label()));
            } else { caption(ui, "Current progress unavailable"); }
        }
        if !live { caption(ui, "Journal offline · recorded data"); }
        ui.add_space(5.0);
        let next = mission.as_ref().and_then(|m| m.action.as_deref());
        let step = objective.and_then(|o| o.draft.steps.iter().find(|s| !s.done));
        let (label, text) = if let Some(action) = next { ("Recommended next", action) }
            else if let Some(step) = step { ("Commander checklist", step.text.as_str()) }
            else { ("Next action", "No recorded next action") };
        if ui.available_height() >= 90.0 {
            Frame::new().fill(pal::accent_bg()).corner_radius(12).inner_margin(10).show(ui, |ui| {
                ui.set_width(ui.available_width());
                line(ui, format!("{}  {label}", icon::SPARKLE), 14.0, pal::accent());
                headline(ui, text, 15.0, true);
            });
        } else if large {
            line(ui, label, 14.0, pal::accent());
            headline(ui, text, 15.0, true);
        } else {
            line(ui, format!("{label} ? {text}"), 14.0, pal::accent());
        }
        if ui.available_height() > 24.0 && !gs.missions.active.is_empty() {
            caption(ui, format!("Journal missions · {}", gs.missions.active.len()));
        }
    });
    tile(vessel, Section::Ship, icon::ROCKET_LAUNCH, "Active ship", &mut |ui| {
        let Some(s) = gs.fleet.current() else { caption(ui, "No ship information yet"); return };
        let wide = ui.available_height() > 180.0;
        let height = if wide { (ui.available_height() - 96.0).clamp(88.0, 152.0) } else { 65.0 };
        let rect = ui.allocate_space(Vec2::new(ui.available_width(), height)).1;
        let mut info = rect;
        if let Some(texture) = media.image(Subject::Ship, &s.ship_type) {
            let image = rect.split_left_right_at_fraction(0.59);
            info = image.0; info.max.x -= 8.0;
            ui.put(image.1, egui::Image::new((texture.id(), texture.size_vec2())).max_size(image.1.size())
                .corner_radius(8.0).alt_text(&s.type_name)).on_hover_text(crate::game_media::ATTRIBUTION);
        }
        let mut identity = child(ui, info);
        line(&mut identity, if s.name.trim().is_empty() { &s.type_name } else { &s.name }, if info.width() > 230.0 { 22.0 } else { 16.0 }, pal::text());
        caption(&mut identity, format!("{} · {}", s.type_name, s.ident));
        caption(&mut identity, format!("{:.1} ly max jump", s.max_jump_range));
        if wide { caption(&mut identity, format!("{} rebuy", short_credits(s.rebuy))); }
        if ui.available_height() > 77.0 && media.image(Subject::Ship, &s.ship_type).is_some() {
            caption(ui, crate::game_media::ATTRIBUTION);
        }
        ui.separator();
        let values = readings(gs);
        if ui.available_width() > 460.0 && ui.available_height() >= 52.0 {
            ui.columns(3, |cols| {
                for (col, (label, (value, meter))) in cols.iter_mut().zip(values) {
                    caption(col, label);
                    line(col, value, 13.0, pal::text());
                    if let Some((fraction, tint)) = meter { bar(col, fraction, tint, 5.0, None); }
                }
            });
        } else {
            for (label, (value, _)) in values {
                line(ui, format!("{label}   {value}"), 13.0, pal::text());
            }
        }
    });
    let plan = planned.filter(|p| !p.complete());
    let hops = gs.route_remaining();
    let (source, next, count) = if let Some(p) = plan {
        ("Planner", p.remaining().first().map(|w| &w.system), p.remaining().len())
    } else { ("Journal", hops.first().map(|w| &w.star_system), hops.len()) };
    if card(ui, route, icon::COMPASS, "Navigation intelligence", &mut |ui| {
        line(ui, next.map_or("No active route", String::as_str), 18.0, pal::text());
        caption(ui, if count == 0 { "Open Navigation".into() } else { format!("{source} · {count} waypoints remaining") });
    }) { destination = Some(Action::Open(Page::Navigation)); }
    if card(ui, local, icon::SPARKLE, "Local opportunities", &mut |ui| {
        let services = gs.location.station.as_ref().filter(|_| gs.location.docked)
            .map(|station| services(|key| station.has_service(key))).unwrap_or_default();
        headline(ui, if services.is_empty() { "No local services recorded" } else { &services }, 16.0, ui.available_height() > 65.0);
        caption(ui, if live { "Station services · journal" } else { "Recorded station services · offline" });
    }) { selected = Some(Section::Location); }
    let mut footer = child(ui, ask);
    if let Some(action) = composer(&mut footer, objective.map(|o| o.draft.title.as_str()), input, busy) {
        destination = Some(action);
    }
    if let Some(section) = selected {
        let target = ui.data_mut(|data| data.remove_temp::<Option<Section>>(egui::Id::new("dashboard-section")).flatten());
        let mut close = false;
        let popup = egui::Modal::new(id).show(ui.ctx(), |ui| {
            ui.set_width(bounds.width().min(if section == Section::Commander { 440.0 } else { 800.0 }) - 32.0);
            close = ui.button("Close").clicked();
            egui::ScrollArea::vertical().id_salt(section as u8).max_height(bounds.height() - 80.0).show(ui, |ui| {
                match section {
                    Section::Commander => commander(ui, gs),
                    Section::Session => {
                        session(ui, gs);
                        anchor(ui, Section::Session, target);
        detail(ui, icon::TIMER, "Session balance observations", |ui| {
            let samples = balance_samples(gs);
            if samples.is_empty() {
                meta(ui, "No balance observations recorded in this session.");
            }
            for &(at, balance) in &samples {
                ui.label(format!("{}  ·  {}", at.to_local_string("%d %b %H:%M:%S"), credits(balance)));
            }
        });

                    }
                    Section::Holdings => holdings(ui, gs, hidden_depots),
                    Section::Ship => {
                        if link(ui, "Fleet & inventory").clicked() { destination = Some(Action::Open(Page::Fleet)); }
                        ship(ui, gs, media);
                    }
                    Section::Location | Section::System => {
                        let mut open = None;
                        location(ui, gs, media, target, &mut open);
                        destination = open.map(Action::Open);
                    }
                    Section::Objective => {
                        objective_card(ui, gs, objective, memory.is_some(), mission.as_ref(), live, &mut destination);
                        contract(ui, gs, &mut destination);
                    }
                }
            });
        });
        if close || popup.should_close() || destination.is_some() { selected = None; }
    }
    ui.data_mut(|d| {
        if let Some(section) = selected { d.insert_temp(id, section); }
        else { d.remove::<Section>(id); }
    });
    destination
}

fn gap(ui: &mut Ui) {
    ui.add_space(GAP - 2.0 - ui.spacing().item_spacing.y);
}

fn frame(inset: i8) -> Frame {
    Frame::new().fill(pal::card()).corner_radius(16).inner_margin(inset)
        .stroke(Stroke::new(1.0, pal::separator()))
}

fn panel(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    let width = (ui.available_width() - 34.0).max(0.0);
    let inset = if ui.clip_rect().height() < 560.0 { 8 } else { 16 };
    frame(16).inner_margin(egui::Margin::symmetric(16, inset)).show(ui, |ui| {
        ui.set_min_width(width);
        ui.spacing_mut().item_spacing.y = 2.0;
        add(ui);
    });
}

fn detail(ui: &mut Ui, glyph: &str, title: &str, add: impl FnOnce(&mut Ui)) {
    panel(ui, |ui| {
        header(ui, glyph, title, |_| {});
        ui.add_space(4.0);
        add(ui);
    });
}

fn header(ui: &mut Ui, glyph: &str, title: &str, actions: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(glyph).size(16.0).color(pal::dim()));
        ui.label(RichText::new(title).font(display(14.0)).color(pal::dim()));
        ui.with_layout(Layout::right_to_left(Align::Center), actions);
    });
}

fn link(ui: &mut Ui, text: &str) -> egui::Response {
    ui.add(egui::Button::new(RichText::new(format!("{text}  {}", icon::CARET_RIGHT)).size(13.0).color(pal::dim())).frame(false))
}

fn meta(ui: &mut Ui, text: impl Into<String>) {
    ui.add(egui::Label::new(RichText::new(text.into()).size(12.0).color(pal::faint())).wrap());
}

fn objective_card(
    ui: &mut Ui, gs: &GameState, objective: Option<&crate::objectives::Objective>,
    has_memory: bool, mission: Option<&crate::objectives::mission::MissionView>, live: bool, action: &mut Option<Action>,
) {
    use super::Page;
    panel(ui, |ui| {
        header(ui, icon::TARGET, "Active objective", |ui| {
            if link(ui, "All objectives").clicked() { *action = Some(Action::Open(Page::Objectives)); }
        });
        ui.add_space(3.0);
        widgets::split_min(ui, 0.59, 250.0, 220.0, |ui| {
            if let Some(objective) = objective {
                hero(ui, &objective.draft.title);
                sub(ui, objective.draft.criterion.summary(), pal::dim());
                ui.add_space(4.0);
                if let Some(progress) = objective.current_progress(live.then_some(gs)) {
                    let criterion = &objective.draft.criterion;
                    let target = criterion.target();
                    if target > 0 {
                        let confirmed = criterion.amount(progress.confirmed);
                        let goal = criterion.amount(target);
                        let amount = format!("{confirmed} of {goal}");
                        if widgets::line_width(ui, &amount, display(28.0)) <= ui.available_width() {
                            ui.label(RichText::new(amount).font(display(28.0)));
                        } else {
                            ui.label(RichText::new(confirmed).font(display(28.0)));
                            ui.label(RichText::new(format!("of {goal}")).font(display(28.0)));
                        }
                        let fraction = progress.confirmed.min(target) as f32 / target as f32;
                        if target <= 10 && ui.available_width() >= 220.0 {
                            ui.columns(target as usize, |columns| {
                                for (i, ui) in columns.iter_mut().enumerate() {
                                    bar(ui, if (i as u64) < progress.confirmed { 1.0 } else { 0.0 }, pal::accent(), 7.0, None);
                                }
                            });
                        } else {
                            bar(ui, fraction, pal::accent(), 7.0, None);
                        }
                    }
                    let mut source = progress.source.label().to_owned();
                    if let Some(at) = progress.observed_at {
                        source.push_str(&format!(" · {}", at.to_local_string("%d %b %Y, %H:%M:%S")));
                    }
                    meta(ui, source);
                } else {
                    meta(ui, "Current progress unavailable.");
                }
            } else {
                hero(ui, if has_memory { "No active objective" } else { "Objective records unavailable" });
            }
            if !live { meta(ui, "Journal offline · showing available recorded data"); }
        }, |ui| {
            let width = (ui.available_width() - 24.0).max(0.0);
            ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                Frame::new().fill(pal::accent_bg()).corner_radius(12).inner_margin(12).show(ui, |ui| {
                    ui.allocate_ui_with_layout(Vec2::new(width, 82.0), Layout::top_down(Align::Min), |ui| {
                        ui.set_width(width);
                        let next = mission.and_then(|mission| mission.action.as_deref());
                        let checklist = objective.and_then(|objective| objective.draft.steps.iter().find(|step| !step.done));
                        let label = if next.is_some() { "Recommended next" } else if checklist.is_some() { "Commander checklist" } else { "Objective workspace" };
                        ui.label(RichText::new(format!("{}  {label}", icon::SPARKLE)).color(pal::accent()).font(display(14.0)));
                        if let Some(next) = next {
                            ui.add(egui::Label::new(RichText::new(next).font(display(16.0))).wrap());
                            meta(ui, "From the accepted mission plan");
                        } else if let Some(step) = checklist {
                            ui.add(egui::Label::new(RichText::new(step.text.as_str()).font(display(16.0))).wrap());
                            meta(ui, "Next unchecked step");
                        } else {
                            meta(ui, "No recorded next action.");
                        }
                        ui.add_space(3.0);
                        if crate::widgets::primary_button(ui, "Open Objectives").clicked() {
                            *action = Some(Action::Open(Page::Objectives));
                        }
                    });
                });
            });
        });
        if let Some(mission) = mission {
            ui.separator();
            ui.strong(mission.status.as_str());
        }
    });
}

fn contract(ui: &mut Ui, gs: &GameState, action: &mut Option<Action>) {
    use super::Page;
    if let Some(tracked) = gs.missions.active.values().max_by_key(|mission| mission.accepted) {
        panel(ui, |ui| {
            let count = if let Some(total) = tracked.kill_count {
                format!("{} / {total} targets", tracked.kills)
            } else if tracked.cargo_total > 0 {
                format!("{} / {} delivered", tracked.cargo_delivered, tracked.cargo_total)
            } else { String::new() };
            let reserve = widgets::line_width(ui, &count, egui::FontId::proportional(12.0)).max(90.0);
            widgets::split_min(ui, 1.0, 165.0, reserve, |ui| {
                    ui.strong(format!("{}  {}", icon::PACKAGE, tracked.title));
                    let status = if tracked.redirected {
                        "Journal mission · redirected"
                    } else if tracked.details_unknown {
                        "Journal mission · details unavailable"
                    } else {
                        "Journal mission · active"
                    };
                    meta(ui, status);
            }, |ui| {
                ui.with_layout(Layout::top_down(Align::Max), |ui| {
                    if !count.is_empty() { meta(ui, count); }
                    if link(ui, "Mission").clicked() { *action = Some(Action::Open(Page::Missions)); }
                });
            });
        });
        gap(ui);
    }
}


fn services(has: impl Fn(&str) -> bool) -> String {
let services = [("shipyard", "Shipyard"), ("outfitting", "Outfitting"), ("commodities", "Market"),
                    ("engineer", "Engineer"), ("vistagenomics", "Vista Genomics"), ("exploration", "Cartographics")];
                services.into_iter().filter_map(|(key, name)| has(key).then_some(name))
                    .collect::<Vec<_>>().join(" · ")
}

type Reading = (&'static str, (String, Option<(f32, Color32)>));
fn readings(gs: &GameState) -> [Reading; 3] {
let evidence = &gs.fleet.measurements;
        let unknown = || ("Not known yet".to_owned(), None);
        let fuel = match (evidence.fuel_capacity, evidence.fuel, evidence.fuel_current) {
            (Some(0.0), _, _) => ("0 t capacity".to_owned(), None),
            (Some(cap), Some(level), true) => {
                let fraction = (level / cap) as f32;
                let color = if fraction < 0.25 { pal::bad() } else if fraction < 0.5 { pal::warn() } else { pal::accent() };
                (format!("{level:.1} / {cap:.0} t"), Some((fraction, color)))
            }
            (Some(cap), Some(level), false) => (format!("Last known {level:.1} / {cap:.0} t"), None),
            (Some(cap), None, _) => (format!("{cap:.0} t capacity"), None),
            (None, _, _) => unknown(),
        };
        let hull = evidence.hull_health.map_or_else(unknown, |health| {
            let color = if health < 0.5 { pal::bad() } else { pal::accent() };
            (format!("{:.0}%", health * 100.0), Some((health as f32, color)))
        });
        let hold = &gs.inventory.cargo;
        let cargo = match evidence.cargo_capacity {
            Some(0) => ("No cargo racks".to_owned(), None),
            Some(cap) if !hold.updated.is_zero() && hold.updated >= evidence.since => {
                let used = hold.total();
                (format!("{used} / {cap} t"), Some((used as f32 / cap as f32, pal::accent())))
            }
            Some(cap) => (format!("{cap} t capacity"), None),
            None => unknown(),
        };
        [("Fuel", fuel), ("Hull", hull), ("Cargo", cargo)]
}

fn layout(bounds: egui::Rect) -> [egui::Rect; 9] {
    let gap = if bounds.height() < 540.0 { 8.0 } else { 12.0 };
    let mut rest = bounds;
    let mut take = |height| {
        let mut row = rest;
        row.max.y = row.min.y + height;
        rest.min.y = row.max.y + gap;
        row
    };
    let top = (bounds.height() * 0.16).clamp(78.0, 106.0);
    let lower = (bounds.height() * 0.20).clamp(86.0, 144.0);
    let footer = (bounds.height() * 0.14).clamp(74.0, 112.0);
    let primary = (bounds.height() - top - lower - footer - 3.0 * gap).max(1.0);
    let split = |r: egui::Rect, fraction| {
        let (mut a, mut b) = r.split_left_right_at_fraction(fraction);
        a.max.x -= gap / 2.0;
        b.min.x += gap / 2.0;
        (a,b)
    };
    let (profile, summaries) = split(take(top), 0.19);
    let (location, pair) = split(summaries, 0.37);
    let (funds, holdings) = split(pair, 0.55);
    let (objective, ship) = split(take(primary), 0.58);
    let (route, local) = split(take(lower), 0.50);
    [profile, location, funds, holdings, objective, ship, route, local, rest]
}

fn child(ui: &mut Ui, rect: egui::Rect) -> Ui {
    let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(Layout::top_down(Align::Min)));
    inner.shrink_clip_rect(rect.expand(2.0));
    inner.spacing_mut().item_spacing.y = 2.0;
    inner
}

fn headline(ui: &mut Ui, text: &str, size: f32, wrap: bool) {
    if wrap && widgets::line_width(ui, text, display(size)) < ui.available_width() * 1.75 {
        ui.add(egui::Label::new(RichText::new(text).font(display(size))).wrap().selectable(false));
    } else { line(ui, text, size, pal::text()); }
}

fn line(ui: &mut Ui, text: impl Into<String>, size: f32, color: Color32) {
    ui.add(egui::Label::new(RichText::new(text.into()).font(display(size)).color(color)).truncate().selectable(false));
}

fn caption(ui: &mut Ui, text: impl Into<String>) {
    ui.add(egui::Label::new(RichText::new(text.into()).size(12.0).color(pal::dim())).truncate().selectable(false));
}

fn card(ui: &mut Ui, rect: egui::Rect, glyph: &str, title: &str, add: &mut dyn FnMut(&mut Ui)) -> bool {
    let response = ui.interact(rect, ui.id().with(title), egui::Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, title));
    let border = if response.hovered() || response.has_focus() { pal::accent() } else { pal::separator() };
    ui.painter().rect(rect, 15, pal::card(), Stroke::new(1.0, border), egui::StrokeKind::Inside);
    let margin = if rect.height() < 102.0 { 7.0 } else { 13.0 };
    let mut inner = child(ui, rect.shrink(margin));
    line(&mut inner, format!("{glyph}  {title}  {}", icon::CARET_RIGHT), 13.0, pal::dim());
    inner.add_space(if rect.height() > 110.0 { 7.0 } else { 1.0 });
    add(&mut inner);
    response.clicked()
}

fn composer(ui: &mut Ui, objective: Option<&str>, input: &mut String, busy: bool) -> Option<Action> {
    let mut action = None;
    let rect = ui.available_rect_before_wrap();
    ui.painter().rect(rect, 24, pal::field(), Stroke::new(1.0, pal::separator()), egui::StrokeKind::Inside);
    let mut row = child(ui, rect.shrink(10.0));
    row.horizontal_centered(|ui| {
        ui.spacing_mut().interact_size = Vec2::splat(38.0);
        let plus = ui.button(RichText::new(icon::PLUS).size(19.0)).on_hover_text("Quick questions and conversation");
        egui::Popup::menu(&plus).show(|ui| {
            if objective.is_some() && ui.button("Open objective conversation").clicked() {
                action = Some(Action::OpenConversation);
            }
            let prompts = if objective.is_some() {
                ["How far along is my objective?", "What should I do next?", "Explain session earnings"]
            } else {
                ["What ship am I flying?", "Where am I?", "Explain session earnings"]
            };
            for prompt in prompts {
                if ui.add_enabled(!busy, egui::Button::new(prompt)).clicked() {
                    action = Some(Action::Ask(prompt.to_owned()));
                }
            }
        });
        let width = (ui.available_width() - 2.0 * (38.0 + ui.spacing().item_spacing.x)).max(1.0);
        let height = ui.available_height();
        let mut enter_pressed = false;
        ui.allocate_ui_with_layout(Vec2::new(width, height), Layout::top_down(Align::Min), |ui| {
            ui.set_width(width);
            let context = if busy { "Ask in progress · open Ask for status" } else { objective.unwrap_or("Commander and journal") };
            caption(ui, format!("Ask Praetorium  ·  {context}"));
            let id = ui.id().with("dashboard-composer");
            let mut composing = ui.data_mut(|d| d.get_temp::<bool>(id).unwrap_or_default());
            let focused = ui.memory(|memory| memory.has_focus(id));
            let enter = focused && ui.input_mut(|input| {
                // IME Enter commits the composition first. A subsequent Enter submits.
                let mut used_ime = composing;
                for event in &input.events {
                    if let egui::Event::Ime(event) = event {
                        used_ime = true;
                        composing = matches!(event, egui::ImeEvent::Preedit { text, .. } if !text.is_empty());
                    }
                }
                if used_ime || busy {
                    return false;
                }
                let mut send = false;
                input.events.retain(|event| {
                    let submit = matches!(event, egui::Event::Key {
                        key: egui::Key::Enter, pressed: true, modifiers, ..
                    } if *modifiers == egui::Modifiers::NONE);
                    send |= submit;
                    !submit
                });
                send
            });
            if !focused {
                composing = false;
            }

            ui.data_mut(|d| d.insert_temp(id, composing));
            enter_pressed = enter;
            egui::ScrollArea::vertical().min_scrolled_height(16.0).max_height(ui.available_height())
                .auto_shrink([false, true]).show(ui, |ui| {
                ui.add(egui::TextEdit::multiline(input).id(id).desired_width(ui.available_width()).desired_rows(2)
                    .return_key(egui::KeyboardShortcut::new(egui::Modifiers::SHIFT, egui::Key::Enter))
                    .char_limit(nexus_ai::agent::MAX_QUESTION_BYTES).hint_text("Ask a question…").frame(Frame::new()));
            });
        });
        ui.add_enabled(false, egui::Button::new(icon::MICROPHONE_SLASH).min_size(Vec2::splat(38.0)))
            .on_disabled_hover_text("Voice dictation unavailable");
        let enabled = !busy && !input.trim().is_empty();
        let send = ui.add_enabled(enabled, egui::Button::new(RichText::new(icon::ARROW_UP).color(pal::on_accent()))
            .fill(pal::accent()).corner_radius(19).min_size(Vec2::splat(38.0))).on_hover_text("Send · Enter (Shift+Enter for a new line)");
        if enabled && (send.clicked() || enter_pressed) { action = Some(Action::Ask(std::mem::take(input))); }
    });
    action
}

/// Headline figure of a card.
fn hero(ui: &mut Ui, text: &str) {
    ui.add(egui::Label::new(RichText::new(text).font(display(30.0)).color(pal::text())).wrap());
}

fn sub(ui: &mut Ui, text: impl Into<String>, color: egui::Color32) {
    ui.add(egui::Label::new(RichText::new(text.into()).size(size::CALLOUT).color(color)).wrap());
}

fn commander(ui: &mut Ui, gs: &GameState) {
    let c = &gs.cmdr;
    detail(ui, icon::USER_CIRCLE, "Commander", |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(format!("CMDR {}", c.name)).font(display(18.0)));
            ui.label(RichText::new(credits(c.credits)).font(display(14.0)).color(pal::gold()));
            if let Some(l) = &gs.legal_state {
                badge(ui, l, if l == "Clean" { pal::good() } else { pal::bad() });
            }
            if !c.game_mode.is_empty() {
                badge(ui, &c.game_mode, pal::cyan());
            }
        });
        let ranks = [RankKind::Combat, RankKind::Trade, RankKind::Explore, RankKind::Soldier,
            RankKind::Exobiologist, RankKind::Empire, RankKind::Federation];
        let rank_rows = |ui: &mut Ui, ranks: &[RankKind], id: &str| {
            Grid::new(id).max_col_width(ui.available_width()).num_columns(3).min_row_height(17.0).spacing([8.0, 2.0]).show(ui, |ui| {
                for &kind in ranks {
                    ui.label(RichText::new(kind.label()).size(13.0).color(pal::dim()));
                    ui.label(RichText::new(c.rank_name(kind)).size(13.0).color(pal::text()));
                    ui.scope(|ui| {
                        ui.set_width(56.0);
                        ui.add_space(3.0);
                        match c.rank_progress(kind) {
                            Some(p) => bar(ui, p as f32 / 100.0, pal::accent(), 5.0, None).on_hover_text(format!("{p}% to the next rank")),
                            None => bar(ui, 0.0, pal::faint(), 5.0, None).on_hover_text("Promoted since the game last reported your progress: it does again when you next log in."),
                        };
                    });
                    ui.end_row();
                }
            });
        };
        ui.add_space(3.0);
        if ui.available_width() >= 548.0 {
            ui.columns(2, |columns| {
                rank_rows(&mut columns[0], &ranks[..4], "ranks-first");
                rank_rows(&mut columns[1], &ranks[4..], "ranks-second");
            });
        } else {
            rank_rows(ui, &ranks, "ranks-all");
        }
        ui.add_space(3.0);
        ui.horizontal_wrapped(|ui| {
            let unlocked = c.unlocked_engineers().count();
            sub(ui, format!("{} {} engineers unlocked", icon::WRENCH, unlocked), pal::dim());
            if let Some(sq) = &c.squadron {
                sub(ui, format!("{} Squadron: {}", icon::USERS_THREE, sq.name), pal::dim());
            } else if !c.squadron_applications.is_empty() {
                sub(ui, format!("{} Applied to {}", icon::USERS_THREE, c.squadron_applications.join(", ")), pal::dim());
            }
            if let Some(pp) = &c.powerplay {
                sub(ui, format!("{} {} · rank {} · {} merits", icon::CROWN, pp.power, pp.rank, pp.merits), pal::purple());
            }
        });
    });
}

fn ship(ui: &mut Ui, gs: &GameState, media: &Catalogue) {
    panel(ui, |ui| {
        header(ui, icon::ROCKET_LAUNCH, "Active ship", |_| {});
        let Some(s) = gs.fleet.current() else {
            sub(ui, "No ship information yet", pal::dim());
            return;
        };
        let name = if s.name.trim().is_empty() { &s.type_name } else { &s.name };
        let identity = |ui: &mut Ui| {
            hero(ui, name);
            sub(ui, format!("{} · {}", s.type_name, s.ident), pal::dim());
            figures(ui, &[
                ("Max jump range", format!("{:.1} ly", s.max_jump_range), pal::text()),
                ("Rebuy", short_credits(s.rebuy), pal::text()),
            ]);
        };
        if let Some(texture) = media.image(Subject::Ship, &s.ship_type) {
            let required = widgets::line_width(ui, name, display(30.0));
            let image = (ui.available_width() - required - GAP).clamp(118.0, 208.0);
            widgets::split_min(ui, 1.0, 240.0, image, identity, |ui| {
                media_tile(ui, texture, 104.0, &s.type_name);
            });
        } else {
            identity(ui);
        }
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            ui.strong("Flight readiness");
            meta(ui, format!("{} engineered modules · {} ship value", s.engineered_modules(), short_credits(s.total_value())));
        });
        let readiness = readings(gs);
        let widths = readiness.each_ref().map(|(label, (text, _))| {
            widgets::line_width(ui, label, egui::FontId::proportional(12.0))
                + ui.spacing().item_spacing.x + widgets::line_width(ui, text, display(13.0))
        });
        widgets::measured_rows(ui, &widths, |ui, i| {
            let (label, (text, meter)) = &readiness[i];
            ui.horizontal_wrapped(|ui| {
                meta(ui, *label);
                ui.label(RichText::new(text).font(display(13.0)));
            });
            if let Some((fraction, color)) = *meter {
                bar(ui, fraction, color, 6.0, None);
            }
        });
    });
}

fn media_tile(ui: &mut Ui, texture: &egui::TextureHandle, height: f32, subject: &str) {
    let image = egui::Image::new((texture.id(), texture.size_vec2()))
        .max_size(Vec2::new(ui.available_width(), height)).corner_radius(8.0).alt_text(subject);
    ui.with_layout(Layout::top_down(Align::Max), |ui| {
        ui.add(image);
        meta(ui, crate::game_media::ATTRIBUTION);
    });
}

fn location(
    ui: &mut Ui, gs: &GameState, media: &Catalogue, section: Option<Section>, open: &mut Option<super::Page>,
) {
    let l = &gs.location;
    let system = gs.exploration.current_system();
    panel(ui, |ui| {
        let inline_links = ui.available_width() >= 492.0;
        let nav_links = |ui: &mut Ui| {
            if link(ui, "System details").clicked() { jump(ui, Section::System); }
            if link(ui, "Location details").clicked() { jump(ui, Section::Location); }
        };
        header(ui, icon::MAP_PIN, "Current location", |ui| {
            if link(ui, "Open navigation").clicked() { *open = Some(super::Page::Navigation); }
            if inline_links { nav_links(ui); }
        });
        crate::widgets::split(ui, 0.53, 145.0, |ui| {
            hero(ui, if l.system.is_empty() { "Unknown" } else { &l.system });
            if let Some(station) = l.station.as_ref().filter(|_| l.docked) {
                ui.strong(&station.name);
                meta(ui, format!("Docked · {}", station.station_type));
                if let Some(texture) = media.image(Subject::StationClass, &station.station_type) {
                    media_tile(ui, texture, 62.0, "Representative station class");
                    meta(ui, "Representative station class");
                }
                if let Some(p) = &station.pads {
                    meta(ui, format!("Pads L{} M{} S{}", p.large, p.medium, p.small));
                }
                let available = services(|key| station.has_service(key));
                if !available.is_empty() { sub(ui, available, pal::dim()); }
            } else {
                sub(ui, l.situation(), pal::accent_soft());
            }
            if let Some(b) = &l.body
                && !b.is_empty()
                && l.station.as_ref().is_none_or(|s| !l.docked || (s.name != *b && s.journal_name != *b))
            {
                sub(ui, format!("{} {}", icon::PLANET, b), pal::dim());
            }
        }, |ui| {
            anchor(ui, Section::System, section);
            if let Some(target) = &l.fsd_target {
                ui.strong("Navigation target");
                ui.label(RichText::new(&target.name).font(display(18.0)));
                meta(ui, format!("{}{}", target.star_class,
                    target.remaining_jumps.map(|jumps| format!(" · {jumps} jumps left")).unwrap_or_default()));
            } else if let Some(body) = system.and_then(|survey| {
                survey.bodies.values().filter(|body| body.has_scan && body.planet_class.is_some())
                    .max_by_key(|body| (l.body.as_deref() == Some(body.name.as_str()), body.mapped, body.value.mapped, &body.name))
            }) {
                let class = body.planet_class.as_deref().unwrap_or_default();
                ui.label(RichText::new(&body.name).font(display(18.0)));
                meta(ui, if body.mapped { format!("Mapped · {class}") } else { class.to_owned() });
                if let Some(texture) = media.image(Subject::BodyClass, class) {
                    media_tile(ui, texture, 62.0, "Representative body class");
                    meta(ui, "Representative body class");
                }
            } else {
                meta(ui, "No planetary scan recorded in this system.");
            }
        });
        system_readings(ui, system);
        let route = gs.route_remaining();
        if let Some(dest) = route.last() {
            let jumps = if route.len() == 1 { "1 jump".to_string() } else { format!("{} jumps", route.len()) };
            sub(ui, format!("{} Route: {jumps} to {}", icon::PATH, dest.star_system), pal::dim());
        }
        ui.separator();
        anchor(ui, Section::Location, section);
        let i = &l.info;
        let mut facts = Vec::new();
        if i.population > 0 {
            facts.push(("Population", nexus_data::names::compact_credits(i.population as i64)));
            facts.push(("Allegiance", i.allegiance.clone()));
            facts.push(("Government", i.government.clone()));
            let economy = if i.second_economy.is_empty() || i.second_economy == "None" {
                i.economy.clone()
            } else {
                format!("{} / {}", i.economy, i.second_economy)
            };
            facts.push(("Economy", economy));
            facts.push(("Security", i.security.clone()));
            if let Some(f) = &i.controlling_faction { facts.push(("Controlled by", f.clone())); }
        } else if !l.system.is_empty() {
            facts.push(("Population", "Unpopulated".to_owned()));
        }
        if let Some(p) = &i.controlling_power {
            facts.push(("Power", format!("{} ({})", p, i.powerplay_state.as_deref().unwrap_or_default())));
        }
        if let Some(pos) = l.star_pos {
            facts.push(("From Sol", format!("{:.1} ly", nexus_model::location::distance(pos, [0.0, 0.0, 0.0]))));
        }
        let render_facts = |ui: &mut Ui, id: &str, rows: &[(&str, String)]| {
            Grid::new(id).num_columns(2).max_col_width((ui.available_width() - 75.0).max(82.0))
                .min_row_height(18.0).spacing([8.0, 1.0]).show(ui, |ui| {
                    for (label, value) in rows {
                        kv(ui, label, egui::RichText::new(value).size(13.0));
                    }
                });
        };
        if facts.len() > 1 && ui.available_width() >= 425.0 {
            let (left, right) = facts.split_at(facts.len().div_ceil(2));
            ui.columns(2, |columns| {
                render_facts(&mut columns[0], "location-facts-left", left);
                render_facts(&mut columns[1], "location-facts-right", right);
            });
        } else {
            render_facts(ui, "location-facts", &facts);
        }
        if !inline_links { ui.horizontal(nav_links); }
    });
}

fn figures(ui: &mut Ui, items: &[(&str, String, Color32)]) {
    let widths: Vec<_> = items.iter().map(|(title, value, _)| {
        widgets::line_width(ui, value, display(19.0))
            .max(widgets::line_width(ui, title, egui::FontId::proportional(12.0)))
    }).collect();
    widgets::measured_rows(ui, &widths, |ui, i| {
        let (title, value, color) = &items[i];
        figure(ui, title, value.clone(), *color);
    });
}

fn figure(ui: &mut Ui, title: &str, value: String, color: Color32) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 1.0;
        ui.label(RichText::new(value).font(display(19.0)).color(color));
        meta(ui, title);
    });
}

fn session(ui: &mut Ui, gs: &GameState) {
    let s = &gs.session;
    panel(ui, |ui| {
        header(ui, icon::WALLET, "Finances & session", |ui| {
            if link(ui, "Session details").clicked() { jump(ui, Section::Session); }
        });
        ui.add_space(3.0);
        let delta = gs.cmdr.credits - s.start_credits;
        let balance = credits(gs.cmdr.credits);
        let required = widgets::line_width(ui, &balance, display(29.0));
        let change = short_credits(delta);
        let change_width = widgets::line_width(ui, &change, display(19.0)).max(108.0);
        widgets::split_min(ui, 0.58, required.max(240.0), 240.0, |ui| {
            widgets::split_min(ui, 1.0, required, change_width, |ui| {
                meta(ui, "Credit balance");
                ui.label(RichText::new(balance).font(display(29.0)));
            }, |ui| {
                figure(ui, "Balance change", change, if delta >= 0 { pal::good() } else { pal::bad() });
            });
            ui.add_space(3.0);
            session_balance(ui, gs);
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                money(ui, "Income", s.income, pal::good());
                money(ui, "Spent", -s.expenses, pal::bad());
            });
        }, |ui| {
            meta(ui, "Flight activity");
            let now = if s.active() { Timestamp::now() } else { s.end.unwrap_or(gs.last_event) };
            figures(ui, &[
                ("Elapsed", duration(s.duration_secs(now)), pal::text()),
                ("Jumps", s.jumps.to_string(), pal::text()),
                ("Distance", format!("{:.0} ly", s.distance_ly), pal::text()),
            ]);
            ui.separator();
            metric(ui, "Bodies scanned / mapped", format!("{} / {}", s.bodies_scanned, s.bodies_mapped));
            metric(ui, "Organics analysed", s.organics_analysed.to_string());
            metric(ui, "Missions completed", s.missions_completed.to_string());
            ui.add_space(4.0);
            let width = (ui.available_width() - 12.0).max(0.0);
            Frame::new().fill(pal::field()).corner_radius(10).inner_margin(6).show(ui, |ui| {
                ui.set_min_width(width);
                meta(ui, "Unredeemed data · estimates");
                metric(ui, "Cartographics", short_credits(gs.exploration.unsold_value()));
                metric(ui, "Exobiology", short_credits(gs.exobio.unsold_value()));
            });
        });
    });
}

fn metric(ui: &mut Ui, label: &str, value: String) {
    let reserve = widgets::line_width(ui, &value, display(13.0));
    widgets::split_min(ui, 1.0, 108.0, reserve, |ui| {
        ui.label(RichText::new(label).size(13.0).color(pal::dim()));
    }, |ui| {
        ui.label(RichText::new(value).font(display(13.0)));
    });
}

fn money(ui: &mut Ui, label: &str, value: i64, tint: Color32) {
    ui.label(RichText::new(format!("{label}  {}", short_credits(value))).size(13.0).color(tint))
        .on_hover_text(credits(value));
}

fn system_readings(ui: &mut Ui, system: Option<&nexus_model::exploration::SystemScan>) {
    let Some(sys) = system else {
        sub(ui, "No scan data for this system yet.", pal::dim());
        return;
    };
    let scanned = sys.scanned_bodies();
    let total = sys.fss_body_count.unwrap_or(0) as usize;
    let scan = if total > 0 { format!("{scanned}/{total}") } else { scanned.to_string() };
    figures(ui, &[
        ("Bodies scanned", scan, pal::text()),
        ("Value now", short_credits(sys.value()), pal::gold()),
        ("If mapped", short_credits(sys.potential_value()), pal::accent()),
    ]);
    if total > 0 {
        bar(ui, scanned as f32 / total as f32, pal::mint(), 6.0, None);
    }
    let bio = sys.bio_signal_total();
    if bio > 0 {
        sub(ui, format!("{} {} biological signals", icon::PLANT, bio), pal::good());
    }
    let mut notable: Vec<_> = sys.bodies.values().filter(|b| b.has_scan).collect();
    notable.sort_by_key(|b| std::cmp::Reverse(b.value.mapped));
    for b in notable.iter().take(4) {
        let tags = nexus_model::exploration::interesting(b, sys);
        if tags.is_empty() && b.value.mapped < 300_000 {
            continue;
        }
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(b.short_name(&sys.name)).color(pal::text()));
            ui.label(RichText::new(short_credits(b.value.mapped)).color(pal::gold()));
            for t in tags.iter().take(2) {
                badge(ui, t.label(), pal::accent());
            }
        });
    }
}

fn holdings(ui: &mut Ui, gs: &GameState, hidden_depots: &[u64]) {
    detail(ui, icon::VAULT, "Holdings", |ui| {
        Grid::new("holdgrid").max_col_width((ui.available_width() - 96.0).max(86.0)).num_columns(2).min_row_height(18.0).spacing([8.0, 2.0]).show(ui, |ui| {
            kv(ui, "Ships owned", format!("{} ({})", gs.fleet.ships.len(), short_credits(gs.fleet.total_value())));
            let m = &gs.inventory.materials;
            kv(
                ui,
                "Materials",
                format!(
                    "{} raw · {} mfd · {} enc",
                    m.total(nexus_model::inventory::MaterialCategory::Raw),
                    m.total(nexus_model::inventory::MaterialCategory::Manufactured),
                    m.total(nexus_model::inventory::MaterialCategory::Encoded)
                ),
            );
            kv(ui, "Ship locker", format!("{} items", gs.inventory.ship_locker.total()));
            kv(ui, "Active missions", gs.missions.active.len().to_string());
        });
        // The commander's own carrier and their squadron's; a scrapped one isn't a holding any more.
        let now = Timestamp::now();
        for (kind, c) in gs.carriers(now) {
            ui.add_space(10.0);
            let glyph = if kind == CarrierKind::Squadron { icon::USERS_THREE } else { icon::ANCHOR };
            ui.label(RichText::new(format!("{glyph} {}", crate::pages::carrier::carrier_name(kind, c))).font(display(size::HEADLINE)).color(pal::text()));
            let what = if kind == CarrierKind::Squadron { "Squadron carrier · " } else { "" };
            sub(ui, format!("{what}{} · Last confirmed: {} · {} t tritium · {}", c.callsign, c.system.as_deref().unwrap_or("unknown"), c.fuel, short_credits(c.finance.carrier_balance)), pal::dim());
            if let Some(line) = crate::pages::carrier::decommission_line(c) {
                sub(ui, line, pal::bad());
            }
            if let Some((line, colr)) = crate::pages::carrier::jump_timer_line(c, now) {
                sub(ui, line, colr);
                ui.ctx().request_repaint_after(std::time::Duration::from_secs(1));
            }
        }
        for d in gs.colonisation.active_depots(nexus_journal::Timestamp::now()).filter(|d| !hidden_depots.contains(&d.market_id)).take(2) {
            ui.add_space(6.0);
            sub(ui, format!("{} {} · {:.0}%", icon::BUILDINGS, d.station.clone().unwrap_or_else(|| d.system.clone()), d.progress * 100.0), pal::text());
            bar(ui, d.progress as f32, pal::good(), 6.0, None);
        }
    });
}

fn balance_samples(gs: &GameState) -> Vec<(Timestamp, i64)> {
    let start = gs.session.start;
    let end = gs.session.end.unwrap_or(gs.last_event);
    gs.history.credit_samples.iter().copied()
        .filter(|(at, _)| !start.is_zero() && (start..=end).contains(at))
        .collect()
}

fn session_balance(ui: &mut Ui, gs: &GameState) {
    use egui_plot::{AxisHints, Line, Plot, Points, log_grid_spacer};
    ui.label(RichText::new("Recorded session balance change").font(display(12.0)).color(pal::dim()));
    let samples = balance_samples(gs);
    let Some(&(_, first)) = samples.first() else {
        meta(ui, "No balance observations recorded in this session.");
        return;
    };
    let last = samples.last().map_or(first, |point| point.1);
    let points: Vec<_> = samples.iter().map(|(at, balance)| {
        [((at.0 - gs.session.start.0) as f64) / 60.0, (balance - first) as f64]
    }).collect();
    Plot::new("dashboard-session-balance")
        .height(72.0)
        .include_y(0.0)
        .show_background(false)
        .show_grid([false, true])
        .allow_drag(false)
        .allow_scroll(false)
        .allow_zoom(false)
        .x_grid_spacer(log_grid_spacer(2))
        .y_grid_spacer(log_grid_spacer(2))
        .custom_x_axes(vec![AxisHints::new_x().label_spacing(42.0..=65.0)
            .tick_label_font(egui::FontId::proportional(11.0)).tick_label_color(pal::faint())
            .formatter(|mark, _| format!("{:.0} min", mark.value))])
        .custom_y_axes(vec![AxisHints::new_y().label_spacing(17.0..=24.0)
            .tick_label_font(egui::FontId::proportional(11.0)).tick_label_color(pal::faint())
            .formatter(|mark, _| short_credits(mark.value as i64))])
        .label_formatter(move |hover| {
            let (minutes, value) = crate::widgets::hover_xy(hover);
            Some(format!("{minutes:.1} min · {}", credits(first + value as i64)))
        })
        .show(ui, |plot| {
            if points.len() > 1 {
                plot.line(Line::new("Session balance", points.clone()).color(pal::accent()).width(2.0).fill(0.0).fill_alpha(0.14));
            }
            plot.points(Points::new("Recorded balances", points).color(pal::accent()).radius(3.5));
        });
    meta(ui, format!("First {} · Latest {}", credits(first), credits(last)));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interaction::Screen;

    #[test]
    fn fixed_dashboard_geometry() {
        for (w,h) in [(720.,480.), (820.,1000.), (1000.,550.), (1300.,700.), (1700.,1000.)] {
            let body = egui::Rect::from_min_size(egui::pos2(30.,70.), Vec2::new(w,h));
            let boxes = layout(body);
            assert_eq!(boxes[8].bottom(), body.bottom());
            for (i, r) in boxes.iter().enumerate() {
                assert!(body.contains_rect(*r) && r.is_positive());
                assert!(boxes[..i].iter().all(|prev| !prev.intersects(*r)));
            }
        }
    }

    #[test]
    fn fixed_dashboard_routes() {
        let mut screen = Screen::new(960., 570.);
        let media = Catalogue::load(&screen.ctx);
        let mut gs = GameState::default();
        gs.cmdr.name = "Long commander name ".repeat(8);
        gs.location.system = "Long system ".repeat(12);
        let mut draft = String::new();
        let moved = std::cell::Cell::new(false);
        let mut draw = |ui: &mut Ui| {
            if let Some(Action::Open(super::super::Page::Navigation)) =
                show(ui, &gs, &[], None, None, false, &mut draft, false, &media, None) {
                moved.set(true);
            }
        };
        screen.settle(&mut draw);
        screen.whole("No ship information");
        screen.whole("Journal offline");
        screen.click("Profile", &mut draw);
        screen.whole("Close");
        screen.click("Close", &mut draw);
        assert!(screen.find("Close").is_none());
        screen.click("Navigation intelligence", &mut draw);
        assert!(moved.get());
    }

    #[test]
    fn fixed_dashboard_composer() {
        for busy in [true,false] {
            let mut screen = Screen::new(800.,90.);
            let mut input = "Check my ship".to_string();
            let mut submitted = Vec::new();
            let mut draw = |ui: &mut Ui| {
                if let Some(Action::Ask(question)) = composer(ui, None, &mut input, busy) {
                    submitted.push(question);
                }
            };
            screen.settle(&mut draw);
            screen.click("Check my ship", &mut draw);
            screen.key(egui::Key::Enter, &mut draw);
            if busy { assert!(submitted.is_empty()); assert_eq!(input,"Check my ship"); }
            else { assert_eq!(submitted, ["Check my ship"]); assert!(input.is_empty()); }
        }
    }
}
