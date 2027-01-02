use crate::game_media::{Catalogue, Subject};
use crate::theme::{display, pal, size};
use crate::widgets::{self, GAP, badge, bar, credits, duration, kv, short_credits};
use egui::{Align, Color32, Frame, Grid, Layout, RichText, Stroke, Ui, Vec2};
use egui_phosphor::regular as icon;
use nexus_data::ranks::RankKind;
use nexus_journal::Timestamp;
use nexus_model::carrier::CarrierKind;
use nexus_model::GameState;

mod monitor;
mod board;
mod records;
pub(crate) use records::{toolbar_open, toolbar_record};
mod facts;
pub(crate) use board::{Board, Connections, Preferences, render, toolbar};
pub(crate) use monitor::Source;

pub(crate) fn commander_location(gs: &GameState, live: bool) -> &'static str {
    records::system::location_label(gs, live)
}

pub(crate) fn recorded_fuel(gs: &GameState) -> Option<(f32, String)> {
    let tank = monitor::tank(gs, &Source::Offline, false);
    Some((tank.ratio()?, format!("{:.1} / {:.0} t fuel · recorded {}", tank.main?, tank.capacity?, facts::stamp(tank.at))))
}

pub(crate) fn navigation_heat(source: &Source) -> Option<bool> {
    monitor::observed_status(source).map(|s| s.has(nexus_journal::companion::flags::OVER_HEATING))
}

pub(crate) fn navigation_fuel(gs: &GameState, source: &Source, live: bool) -> Option<(f64, nexus_journal::Timestamp)> {
    let tank = monitor::tank(gs, source, live);
    tank.ratio()?;
    let age = Timestamp::now().0.saturating_sub(tank.at.0);
    if !(0..=crate::core::cockpit::RECENT_SECONDS).contains(&age) || !live || tank.at < gs.location.last_arrival || tank.at < gs.cmdr.last_login
        || (!tank.observed && !gs.fleet.measurements.fuel_current)
    { return None; }
    Some((tank.main?, tank.at))
}
use crate::objectives::{Objective, Status as GoalStatus, mission::MissionView};

pub(crate) struct Guidance {
    pub label: &'static str,
    pub action: String,
    pub target: String,
    pub reason: String,
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Access {
    Loading, Unbound, Unavailable, ReadOnly, Editable,
    #[cfg(debug_assertions)]
    SavedReview,
}

impl Access {
    fn record(self, memory: &crate::objectives::Memory) -> Option<&Objective> {
        // The isolated review can inspect a saved, inactive record without
        // selecting it for tracking, Ask or any mission command.
        #[cfg(debug_assertions)]
        if self == Self::SavedReview {
            return memory.objectives.first().filter(|o| o.status != GoalStatus::Running);
        }
        memory.objective(memory.active?)
    }
}

pub(crate) struct Context {
    pub access: Access,
    pub guidance: Option<Guidance>,
    pub source: Source,
}

pub(crate) fn request_profile(ctx: &egui::Context) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::new("dashboard-details"), Section::Commander));
}

pub(crate) fn retire_inspector(ctx: &egui::Context) {
    let id = egui::Id::new("dashboard-details");
    ctx.data_mut(|data| {
        data.remove::<Section>(id);
        data.remove::<bool>(id.with("expanded"));
    });
}

fn guidance(o: &Objective, mission: Option<&MissionView>, cached: Option<&Guidance>) -> Guidance {
    let review = |label, action: &str, reason: &str| Guidance {
        label,
        action: action.to_owned(),
        reason: reason.to_owned(),
        target: String::new(),
    };
    if o.status != GoalStatus::Running {
        return review(
            o.status.label(),
            "Review this objective in Objectives.",
            "No active instructions.",
        );
    }
    if let Some(m) = mission.filter(|m| !m.historical) {
        if m.blocked {
            return review(
                "Mission needs review",
                m.action.as_deref().unwrap_or("Check journal coverage in Objectives."),
                "The journal cannot verify the next step. Review recovery options before continuing. Earlier verified evidence is retained.",
            );
        }
        if m.suspended {
            return review(
                "Mission suspended",
                "Review the mission in Objectives.",
                "Check its evidence before resuming.",
            );
        }
        return Guidance {
            label: "Accepted mission",
            action: m
                .action
                .clone()
                .unwrap_or_else(|| "Review the next step in Objectives.".into()),
            target: m
                .leg
                .as_ref()
                .map_or_else(|| m.destination.clone(), |leg| leg.target()),
            reason: m.collection.clone().unwrap_or_default(),
        };
    }
    if let Some(g) = cached {
        return Guidance {
            label: g.label,
            action: g.action.clone(),
            target: g.target.clone(),
            reason: g.reason.clone(),
        };
    }
    if let Some(step) = o.draft.steps.iter().find(|s| !s.done) {
        return review(
            if o.author == crate::objectives::Author::Commander {
                "Your checklist"
            } else {
                "Saved checklist"
            },
            &step.text,
            "First unchecked step. Review recommendations in Objectives.",
        );
    }
    review(
        "No current recommendation",
        "Open Objectives to review your options.",
        "Check available evidence and any preparation needed before accepting a mission.",
    )
}

fn navigation(
    ui: &mut Ui,
    gs: &GameState,
    planned: Option<&super::navigation::PlannedRoute>,
    advice: Option<&Guidance>,
    mission: Option<&MissionView>,
) {
    let target = advice.filter(|g| !g.target.is_empty());
    if let Some(goal) = target {
        let kind = if mission.is_some_and(|m| !m.historical) {
            "Mission"
        } else {
            "Suggested"
        };
        line(ui, format!("{kind} · {}", goal.target), 15.0, pal::text());
    }
    let plan = planned.filter(|p| !p.complete());
    let hops = records::route::journal(gs);
    if let Some(p) = plan {
        let waypoints = p.remaining();
        if let Some(next) = waypoints.first() {
            line(ui, format!("Plan · next waypoint {}", next.system), 13.0, pal::text());
        }
        if let Some(end) = waypoints.last() {
            caption(
                ui,
                format!("Plan to {} · {} waypoints left", end.system, waypoints.len()),
            );
        }
    }
    if let (Some(next), Some(end)) = (hops.first(), hops.last()) {
        line(
            ui,
            format!("Journal · next jump {}", next.star_system),
            14.0,
            pal::text(),
        );
        if ui.available_height() >= 17.0 {
            caption(ui, format!("To {} · {} jumps left", end.star_system, hops.len()));
        }
    } else {
        if ui.available_height() >= 17.0 { line(ui, "No plotted route recorded", 14.0, pal::text()); }
        if ui.available_height() >= 18.0 {
            caption(
                ui,
                if target.is_some() || plan.is_some() {
                    "Plot the route in the game before departure."
                } else {
                    "Choose a destination in Navigation."
                },
            );
        }
        if ui.available_height() >= 21.0 && !gs.session.start.is_zero() {
            caption(
                ui,
                format!(
                    "Session · {} jumps · {:.1} ly travelled",
                    gs.session.jumps, gs.session.distance_ly
                ),
            );
        }
    }
}

// Keep earned system bonuses in both totals. Only uncompleted per-body
// mapping work can add value. Do not assume any future completion bonus.
fn matching_scan(gs: &GameState) -> Option<&nexus_model::exploration::SystemScan> {
    let location = &gs.location;
    gs.exploration.current_system().filter(|sys| {
        location.system_address != 0 && sys.address == location.system_address
            && (sys.name.is_empty() || location.system.eq_ignore_ascii_case(&sys.name))
    })
}

fn mapping_targets(sys: &nexus_model::exploration::SystemScan) -> Vec<(&nexus_model::exploration::Body, i64)> {
    let mut targets: Vec<_> = sys.bodies.values()
        .filter(|body| body.has_scan && body.is_mappable() && !body.mapped)
        .map(|body| (body, body.value.mapped.saturating_sub(body.value.current)))
        .filter(|(_, gain)| *gain > 0)
        .collect();
    targets.sort_by_key(|(_, gain)| std::cmp::Reverse(*gain));
    targets
}

fn mapping_estimate(sys: &nexus_model::exploration::SystemScan) -> (i64, i64) {
    let gain = sys.bodies.values()
        .filter(|body| body.has_scan && body.is_mappable() && !body.mapped)
        .map(|body| body.value.mapped.saturating_sub(body.value.current).max(0))
        .fold(0_i64, i64::saturating_add);
    (sys.value().saturating_add(gain), gain)
}

fn survey(ui: &mut Ui, gs: &GameState, details: bool) {
    let services = gs
        .location
        .station
        .as_ref()
        .filter(|station| crate::station::station_time(gs, station).is_some())
        .map(|station| services(|key| station.has_service(key)))
        .unwrap_or_default();
    if let Some(sys) = matching_scan(gs) {
        let count = sys.scanned_bodies();
        let coverage = match sys.fss_body_count.filter(|n| *n > 0) {
            Some(total) if count < total as usize => format!("{count}/{total} scanned · partial"),
            Some(total) => format!("{count}/{total} scanned"),
            None => format!("{count} scanned · total unknown"),
        };
        let signals = sys.bio_signal_total();
        let headline = format!("{coverage} · {signals} bio signals logged");
        let (total, gain) = mapping_estimate(sys);
        let estimate = format!(
            "Mapping est. {} total · +{} potential",
            short_credits(total),
            short_credits(gain)
        );
        if details {
            ui.label(headline);
            ui.label(format!(
                "Estimated mapped total {} · potential increase {}",
                credits(total),
                credits(gain)
            ));
            meta(
                ui,
                "Estimates compare scanned bodies with their mapped values. Totals include earned system bonuses only. They do not guarantee a payout. Missing scans can hide signals.",
            );
        } else {
            line(ui, headline, 13.0, pal::text());
            caption(ui, estimate);
        }
        if (details || ui.available_height() >= 40.0)
            && let Some((body, increase)) = mapping_targets(sys).first().copied()
        {
            let text = format!(
                "Body {} · est. +{} from mapping",
                body.short_name(&sys.name),
                short_credits(increase)
            );
            if details {
                ui.label(text);
            } else {
                line(ui, text, 13.0, pal::accent());
            }
        }
    } else {
        caption(ui, "Survey unavailable · no scans recorded here");
    }
    let text = if services.is_empty() {
        "No dock services recorded".into()
    } else {
        format!("Dock services · {services}")
    };
    if details {
        ui.label(text);
    } else if ui.available_height() >= 16.0 {
        wrapped(
            ui,
            &text,
            12.0,
            if ui.available_height() >= 34.0 { 2 } else { 1 },
            pal::dim(),
        );
    }
}

#[cfg(debug_assertions)]
mod objective_review;
#[cfg(debug_assertions)]
pub(crate) use objective_review::ObjectiveReview;

/// Isolated screenshot data only. Never applied to GameState, journal storage or the assistant.
#[cfg(debug_assertions)]
pub(crate) fn preview_panel(ctx: &egui::Context, tab: Option<&str>) {
    // Allow the isolated screenshot driver to keep the scenario tab and inspect its activity.
    if std::env::var_os("PRAETORIUM_ACTIVITY_DETAIL").is_some() {
        ctx.data_mut(|d| d.insert_temp(egui::Id::new("activity-preview"), true));
    }
    match tab {
        Some("dashboard-r12-preferences") => {
            ctx.data_mut(|d| d.insert_temp(egui::Id::new("dashboard-details"), Section::Display));
        }
        Some("dashboard-r12-environment") => {
            ctx.data_mut(|d| d.insert_temp(egui::Id::new("dashboard-details"), Section::Environment));
        }
        Some(tab) if tab.starts_with("dashboard-r12-route-") => {
            ctx.data_mut(|d| {
                d.insert_temp(egui::Id::new("dashboard-details"),Section::Route);
                d.insert_temp(egui::Id::new("route-preview"),tab["dashboard-r12-route-".len()..].to_owned());
            });
        }
        Some(tab) if tab.starts_with("dashboard-r12-system-") => {
            let mode=tab.trim_start_matches("dashboard-r12-system-");
            ctx.data_mut(|d| {
                d.insert_temp(egui::Id::new("dashboard-details"),Section::Location);
                d.insert_temp(egui::Id::new("system-preview"),mode.to_owned());
            });
        }
        Some("dashboard-r12-commander") => toolbar(ctx, false, false),
        Some("dashboard-r12-connections") => toolbar(ctx, false, true),
        Some("dashboard-r12-finances") => toolbar(ctx, true, false),
        Some("dashboard-r4-credits") => crate::credits::open(ctx),
        Some("dashboard-r4-details" | "dashboard-r4-history") => {
            ctx.data_mut(|d| d.insert_temp(egui::Id::new("dashboard-details"), Section::Ship));
        }
        _ => {}
    }
}

#[cfg(debug_assertions)]
pub(crate) fn preview(mut context: Context, tab: Option<&str>, draft: &mut String) -> Context {
    use nexus_journal::companion::{Status, flags as f, flags2 as g};
    let Some(mode) = tab.and_then(|t| {
        t.strip_prefix("dashboard-r4-")
            .or_else(|| t.strip_prefix("dashboard-r3-"))
    }) else {
        return context;
    };
    let mode = match mode {
        "details" => "ship",
        "history" => "stale",
        other => other,
    };
    if mode == "draft" {
        if draft.is_empty() {
            *draft = "Which part of my survey is still unfinished?\nCompare the recorded scans with my goal, then explain what to check before I leave.\nKeep estimated mapping values separate from confirmed sales.".into();
        }
        return context;
    }
    if !matches!(
        mode,
        "cruise" | "landed" | "ship" | "warning" | "foot" | "stale" | "srv" | "missing"
    ) {
        return context;
    }
    let mut st = Status {
        timestamp: Timestamp::now(),
        flags: f::IN_MAIN_SHIP
            | f::DOCKED
            | f::LANDING_GEAR_DOWN
            | f::SHIELDS_UP
            | f::LIGHTS_ON
            | f::NIGHT_VISION
            | f::HUD_ANALYSIS_MODE
            | f::IN_WING,
        flags2: g::NPC_CREW_ACTIVE,
        flags2_reported: true,
        pips: Some([5, 4, 3]),
        fire_group: Some(1),
        legal_state: Some("Clean".into()),
        fuel: Some(nexus_journal::companion::StatusFuel {
            main: Some(28.4),
            reservoir: 0.32,
        }),
        cargo: Some(12.),
        ..Default::default()
    };
    match mode {
        "cruise" | "landed" => {
            st.flags &= !f::DOCKED;
            if mode == "cruise" {
                st.flags &= !f::LANDING_GEAR_DOWN;
                st.flags |= f::SUPERCRUISE;
            } else {
                st.flags |= f::LANDED | f::FSD_MASS_LOCKED;
            }
        }
        "warning" => {
            st.flags &= !(f::DOCKED | f::LANDING_GEAR_DOWN);
            st.flags |= f::LOW_FUEL | f::OVER_HEATING | f::IS_IN_DANGER | f::BEING_INTERDICTED | f::FSD_MASS_LOCKED;
            st.fuel = Some(nexus_journal::companion::StatusFuel {
                main: Some(1.2),
                reservoir: 0.3,
            });
        }
        "foot" => {
            st.flags = 0;
            st.flags2 = g::ON_FOOT;
        }
        "srv" => st.flags = f::IN_SRV,
        "missing" => {
            context.source = Source::Unavailable("Status file missing");
            return context;
        }
        "stale" => {
            st.timestamp.0 -= 90;
            st.flags |= f::OVER_HEATING | f::LOW_FUEL;
        }
        _ => {}
    }
    context.source = Source::Fixture(Box::new(st));
    context
}

pub enum Action {
    Receipt(super::Page, nexus_journal::Timestamp, i64),
    Holdings(super::Page),
    Outlet(super::Page, u64, String, bool),
    CombatClaims(Option<bool>),
    SurveyBody(u64, u32),
    SampleBody(u64, u32),
    SampleRecord(u64, u32, super::exobio::SampleReview),
    MarketGood(u64, String),
    ReviewDestination(String),
    ReviewRing(u64, String, String, String),
    Resource(String),
    InspectStop,
    LegalRecords,
    MissionEvidence,
    JournalSettings,
    InspectNavigation(super::navigation::Reveal),
    Create,
    Open(super::Page),
    Ask(String),
    OpenConversation,
    Review(crate::objectives::Id),
    PrepareLeg(crate::objectives::mission::MissionLeg),
    Preview(crate::objectives::Id, crate::objectives::mission::Choice),
    Context,
    Voice,
    VoiceSettings,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Section {
    Route, Environment, ActivityView, Current, Connections, Display, Help, Watch, Voice, Context,
    Commander,
    Location,
    System,
    Session,
    Holdings,
    Objective,
    Ship,
}

pub(crate) struct DashboardData<'a> {
    pub gs: &'a GameState,
    pub hidden_depots: &'a [u64],
    pub memory: Option<&'a crate::objectives::Memory>,
    pub live: bool,
    pub media: &'a Catalogue,
    pub planned: Option<&'a super::navigation::PlannedRoute>,
}

#[cfg(test)]
fn show(ui: &mut Ui, data: DashboardData<'_>, input: &mut String, _busy: bool, context: Context) -> Option<Action> {
    render(ui, data, input, context, &mut Board::default(), &mut Preferences::default(),
        &mut crate::assistant::AssistantService::default(), None, Connections::default())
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

fn link(ui: &mut Ui, text: &str) -> egui::Response {
    ui.add(egui::Button::new(RichText::new(format!("{text}  {}", icon::CARET_RIGHT)).size(13.0).color(pal::dim())).frame(false))
}

fn meta(ui: &mut Ui, text: impl Into<String>) {
    ui.add(egui::Label::new(RichText::new(text.into()).size(12.0).color(pal::faint())).wrap());
}

fn contract(ui: &mut Ui, gs: &GameState, action: &mut Option<Action>) {
    use super::Page;
    let now = Timestamp::now();
    let expired = |mission: &nexus_model::missions::Mission| mission.expiry.is_some_and(|at| at <= now);
    if let Some(tracked) = gs.missions.active.values().max_by_key(|mission| (!expired(mission), mission.accepted)) {
        panel(ui, |ui| {
            let count = if let Some(total) = tracked.kill_count {
                format!("{} / {total} targets", tracked.kills)
            } else if tracked.cargo_total > 0 {
                format!("{} / {} delivered", tracked.cargo_delivered, tracked.cargo_total)
            } else { String::new() };
            let reserve = widgets::line_width(ui, &count, egui::FontId::proportional(12.0)).max(90.0);
            widgets::split_min(ui, 1.0, 165.0, reserve, |ui| {
                    ui.strong(format!("{}  {}", icon::PACKAGE, tracked.title));
                    let status = if expired(tracked) {
                        "Journal mission · deadline passed"
                    } else if tracked.redirected {
                        "Journal mission · redirected"
                    } else if tracked.details_unknown {
                        "Journal mission · details unavailable"
                    } else {
                        if tracked.expiry.is_none() { "Journal mission · deadline unknown" } else { "Journal mission · active" }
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
        (Some(cap), Some(level), _) if !cap.is_finite() || level > cap =>
            (format!("Last known {level:.1} t · verify capacity"), None),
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
        Some(cap) if !hold.updated.is_zero() && hold.updated >= evidence.since && hold.total() > i64::from(cap) =>
            (format!("{} t · verify capacity", hold.total()), None),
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

#[cfg(test)]
fn layout(bounds: egui::Rect, requested:f32) -> Vec<egui::Rect> {
    board::geometry(bounds,requested)
}

fn child(ui: &mut Ui, rect: egui::Rect) -> Ui {
    let mut inner = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect)
            .layout(Layout::top_down(Align::Min)),
    );
    inner.shrink_clip_rect(rect.expand(2.0));
    inner.spacing_mut().item_spacing.y = 2.0;
    inner
}

fn wrapped(ui: &mut Ui, text: &str, size: f32, rows: usize, color: Color32) {
    let mut job = egui::text::LayoutJob::simple(text.into(), display(size), color, ui.available_width());
    job.wrap.max_rows = rows;
    let galley = ui.painter().layout_job(job);
    let (id, rect) = ui.allocate_space(galley.size());
    if galley.elided {
        ui.interact(rect, id, egui::Sense::hover()).on_hover_text(text);
    }
    ui.painter().galley(rect.min, galley, color);
}

fn line(ui: &mut Ui, text: impl Into<String>, size: f32, color: Color32) {
    ui.add(
        egui::Label::new(RichText::new(text.into()).font(display(size)).color(color))
            .truncate()
            .selectable(false),
    );
}

fn caption(ui: &mut Ui, text: impl Into<String>) {
    ui.add(
        egui::Label::new(RichText::new(text.into()).size(12.0).color(pal::dim()))
            .truncate()
            .selectable(false),
    );
}

fn card(
    ui: &mut Ui,
    id: egui::Id,
    rect: egui::Rect,
    (glyph, title): (&str, &str),
    colors: crate::app::shell::foundation::Colors,
    help: &str,
    buttons: &[(&str, super::Page)],
    destination: &mut Option<Action>,
) -> (Ui, bool) {
    let response = ui
        .interact(rect, id, egui::Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    let name = format!("{title} details");
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name.clone()));
    let c = colors;
    let border = if response.has_focus() { c.focus } else if response.hovered() { c.accent } else { c.border };
    ui.painter().rect(rect, 6, c.panel, Stroke::new(1., border), egui::StrokeKind::Inside);
    let head = if rect.height() < 120. { 22. } else { 29. };
    let mut inner = child(ui, rect.shrink2(egui::vec2(9., 1.)));
    inner.spacing_mut().item_spacing.y = 4.;
    let mut strip = inner.allocate_space(Vec2::new(inner.available_width(), head)).1;
    for &(label, page) in buttons.iter().rev() {
        let text = format!("{label} {}", icon::ARROW_UP_RIGHT);
        let width = widgets::line_width(&inner, &text, display(11.)) + 10.;
        if strip.width() < width + 95. { break; }
        let mut button = strip;
        button.min.x = button.right() - width;
        strip.max.x = button.left() - 4.;
        if inner.put(button, egui::Button::new(RichText::new(text).size(11.).color(c.muted)).frame(false))
            .on_hover_text(format!("Open {} workspace", page.label())).clicked() {
            *destination = Some(Action::Open(page));
        }
    }
    let mut heading = child(&mut inner, strip.translate(egui::vec2(0., (head - 15.) / 2.)));
    let heading_text = if strip.width() > widgets::line_width(&heading, title, display(12.)) + 25. {
        format!("{glyph}  {title}")
    } else { title.to_owned() };
    line(&mut heading, heading_text, 12., c.text);
    inner.painter().hline(rect.x_range().shrink(1.), strip.bottom(), Stroke::new(1., c.rule));
    inner.add_space(3.);
    let clicked = response.clicked();
    response.on_hover_text(format!("{title} · {help}"));
    (inner, clicked)
}

const CONTROL: f32 = 29.0;
const GUTTER: f32 = 9.0;

pub(super) fn draft_height(ui: &Ui, input: &str, width: f32) -> f32 {
    let measured = ui.painter().layout(input.into(), egui::FontId::proportional(13.), pal::text(), (width - 140.).max(1.));
    62. + ((measured.rows.len().saturating_sub(1)) as f32 * 19.).min(55.)
}

fn name_control(response: &egui::Response, name: &'static str) {
    response
        .ctx
        .accesskit_node_builder(response.id, |node| node.set_label(name));
    if response.has_focus() {
        response.ctx.layer_painter(response.layer_id).rect_stroke(
            response.rect.expand(2.0),
            22,
            Stroke::new(1.5, pal::accent()),
            egui::StrokeKind::Inside,
        );
    }
}

/// Full Ask opens the same inspectors as the Dashboard without changing the draft.
/// Both context dialogs share the inspection target, hit area and wrapping behavior.
/// A snapshot is display-only. The inspector always opens the current record.
fn context_card(ui: &mut Ui, name: &str, value: &str,
    colors: crate::app::shell::foundation::Colors) -> Option<Section> {
    let (section, label) = match name {
        "Current system" => (Section::Location, "Inspect system"),
        "Active objective" => (Section::Objective, "Inspect objective"),
        "Navigation" => (Section::Route, "Inspect route"),
        "Active ship" => (Section::Ship, "Inspect ship"),
        "Activity intelligence" => (Section::Current, "Inspect current activity"),
        "Operational Watch" => (Section::Watch, "Inspect Watch"),
        _ => return None,
    };
    let mut card = egui::text::LayoutJob::default();
    card.append(name, 0., egui::TextFormat { font_id: crate::theme::bold(13.), color: colors.text, ..Default::default() });
    card.append(&format!("   {label} ↗"), 0., egui::TextFormat {
        font_id: crate::theme::bold(11.), color: colors.accent, ..Default::default()
    });
    card.append(&format!("\n{value}"), 0., egui::TextFormat {
        font_id: crate::theme::display(12.), color: colors.muted, ..Default::default()
    });
    let button = egui::Button::new(card).fill(colors.secondary)
        .stroke(egui::Stroke::new(1., colors.control)).wrap()
        .min_size(egui::vec2(ui.available_width(), 78.));
    ui.add(button).on_hover_text("Open the current Dashboard record. Your draft and selected copies stay unchanged.")
        .clicked().then_some(section)
}

pub(super) fn inspect_record(ui: &mut Ui, name: &str, value: &str,
    colors: crate::app::shell::foundation::Colors) -> bool {
    let Some(section) = context_card(ui, name, value, colors) else { return false };
    ui.data_mut(|d| d.insert_temp(egui::Id::new("dashboard-details"), section));
    true
}

pub(super) fn context_records<'a>(gs: &'a GameState, objective: Option<&'a str>,
    planned: Option<&'a super::navigation::PlannedRoute>) -> [(&'static str, &'a str, Timestamp); 4] {
    let destination = if gs.location.hyperspace {
        gs.jumping_to().map(|(system, _)| (system, Timestamp::default()))
    } else if let Some(plan) = planned.filter(|p| !p.complete()) {
        plan.remaining().last().map(|w| (w.system.as_str(), Timestamp::default()))
    } else {
        let at = gs.route_record.as_ref().map(|record| record.timestamp).unwrap_or_default();
        gs.route_remaining().last().map(|r| (r.star_system.as_str(), at))
    };
    let loc = &gs.location;
    let arrival = loc.station.as_ref().and_then(|s| crate::station::station_time(gs, s))
        .or_else(|| gs.journal_arrival_in_session.then_some(loc.last_arrival))
        .filter(|at| *at >= gs.session.start);
    let system = if loc.hyperspace || loc.system.trim().is_empty() || arrival.is_none() {
        "Unavailable"
    } else {
        &loc.system
    };
    let ship = gs.aboard().and_then(|_| gs.fleet.current());
    let (target, plotted) = destination.unwrap_or((
        if loc.hyperspace || gs.route_pending_at.is_some() { "Unavailable" } else { "No plotted route" }, Timestamp::default()
    ));
    [
        ("Current system", system, arrival.unwrap_or_default()),
        ("Active objective", objective.unwrap_or("None active"), Timestamp::default()),
        ("Navigation", target, plotted),
        ("Active ship", ship.map_or("Unavailable", |s| if s.name.is_empty() { &s.type_name } else { &s.name }),
            gs.fleet.measurements.since),
    ]
}

pub(super) fn attach(ui: &mut Ui, svc: &mut crate::assistant::AssistantService, name: &'static str, value: &str, observed: Timestamp, active: Option<crate::objectives::Id>) {
    ui.push_id(name, |ui| {
        if let Some(i) = svc.selections.iter().position(|r| r.name == name) {
            let selected = &svc.selections[i];
            if selected.value != value || selected.objective.is_some_and(|id| Some(id) != active)
                || (selected.observed != observed.0 && matches!(name, "Current system" | "Navigation" | "Active ship"))
            {
                ui.label(RichText::new("Selected copy differs from the current record").color(pal::warn()));
            }
            selected_time(ui, selected.observed);
            if ui.add(egui::Button::new(format!("Remove · {}", selected.value)).small().wrap()).clicked() {
                svc.selections.remove(i);
            }
        } else if !value.trim().is_empty() && !matches!(value, "Unavailable" | "None active" | "No plotted route") && ui.small_button(format!("Attach {name}")).clicked() {
            svc.selections.push(crate::assistant::Snapshot {
                name, value: value.into(), observed: observed.0,
                objective: active.filter(|_| name == "Active objective"),
            });
        }
    });
}

pub(super) fn selected_time(ui: &mut Ui, observed: i64) {
    ui.small(format!("Selected · {}", facts::stamp(nexus_journal::Timestamp(observed))));
}

/// Page through the body only. Measure the viewport after fixed headers and actions.
pub(super) fn page_detail(ui: &mut Ui, height: f32) {
    let direction = ui.input_mut(|input| {
        if input.consume_key(egui::Modifiers::NONE, egui::Key::PageDown) {
            -1.
        } else if input.consume_key(egui::Modifiers::NONE, egui::Key::PageUp) {
            1.
        } else {
            0.
        }
    });
    if direction != 0. {
        ui.scroll_with_delta(egui::vec2(0., direction * (height - 32.).max(1.)));
    }
}

pub(super) fn context_spacing(ui:&mut Ui) {
    let gap=if ui.ctx().content_rect().width()<=1280. {7.} else {10.};
    ui.spacing_mut().item_spacing=egui::Vec2::splat(gap);
    ui.add_space(10.);
}

pub(super) fn context_heading(ui: &mut Ui) {
    ui.label(RichText::new("Context for your next message").font(crate::theme::bold(19.)));
    ui.label("Attach records to your next draft. Selected copies stay local and show the observation time when available.");
}

pub(super) fn composer(
    ui: &mut Ui,
    scope: &str,
    input: &mut String,
    busy: bool,
) -> Option<Action> {
    let mut action = None;
    let rect = ui.available_rect_before_wrap();
    let id = egui::Id::new("dashboard-composer");
    let focused = ui.memory(|m| m.has_focus(id));
    let colors = crate::app::shell::foundation::Colors::new(ui.ctx().theme(), Default::default(), false);
    ui.painter().rect(rect, 11, colors.panel,
        Stroke::new(1., if focused { pal::accent() } else { colors.control }), egui::StrokeKind::Inside);
    let center = rect.bottom() - 39.;
    let button = |x| egui::Rect::from_center_size(egui::pos2(x, center), Vec2::splat(CONTROL));
    let left = button(rect.left() + 25.);
    let right = button(rect.right() - 25.);
    let mic = right.translate(egui::vec2(-CONTROL - GUTTER, 0.));
    ui.spacing_mut().button_padding = Vec2::ZERO;
    ui.spacing_mut().interact_size = Vec2::splat(20.);
    let round = |ui: &mut Ui, r, symbol, size| {
        let response = ui.put(r, egui::Button::new(RichText::new(symbol).size(size))
            .corner_radius(15).fill(colors.secondary).stroke(Stroke::new(1., colors.control)));
        if response.hovered() {
            ui.painter().circle_stroke(r.center(), 14., Stroke::new(1., pal::accent()));
        }
        response
    };
    let plus = round(ui, left, icon::PLUS, 18.).on_hover_text("Inspect context");
    name_control(&plus, "Inspect context");
    if plus.clicked() { action = Some(Action::Context); }
    let line_height = 19.;
    let field = egui::Rect::from_min_max(
        egui::pos2(left.right() + GUTTER, rect.top() + 12.),
        egui::pos2(mic.left() - GUTTER, center + 11.),
    );
    let (enter_pressed, ime_active) = {
        let mut editor = child(ui, field);
        let ui = &mut editor;
        let band = egui::Rect::from_min_max(
            egui::pos2(field.left(), rect.top()),
            egui::pos2(field.right(), field.bottom()),
        );
        if ui
            .interact(band, id.with("padding"), egui::Sense::CLICK)
            .clicked()
        {
            ui.memory_mut(|mem| mem.request_focus(id));
        }
        let mut composing = ui.data_mut(|d| d.get_temp::<bool>(id).unwrap_or_default());
        let focused = ui.memory(|memory| memory.has_focus(id));
        let enter = focused && ui.input_mut(|input| {
            // IME Enter commits the composition first. A subsequent Enter submits.
            let mut used_ime = composing;
            for event in &input.events {
                if let egui::Event::Ime(event) = event {
                    used_ime = true;
                    composing =
                        matches!(event, egui::ImeEvent::Preedit { text, .. } if !text.is_empty());
                }
            }
            if used_ime || busy {
                return false;
            }
            let mut send = false;
            input.events.retain(|event| {
                let submit = matches!(event, egui::Event::Key {
                    key: egui::Key::Enter, pressed: true, repeat: false, modifiers, ..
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

        egui::ScrollArea::vertical()
            .id_salt("dashboard-draft-scroll")
            .min_scrolled_height(16.0)
            .max_height(ui.available_height())
            .auto_shrink([false, true])
            .show(ui, |ui| {
                let mut layout = |ui: &Ui, text: &dyn egui::TextBuffer, width: f32| {
                    let mut job = egui::text::LayoutJob::default();
                    job.wrap.max_width = width;
                    job.keep_trailing_whitespace = true;
                    job.append(text.as_str(), 0., egui::TextFormat {
                        font_id: egui::FontId::proportional(13.),
                        line_height: Some(19.),
                        color: colors.text,
                        ..Default::default()
                    });
                    ui.fonts_mut(|fonts| fonts.layout_job(job))
                };
                // egui collapses an unfocused selection to its active end. Keep
                // both ends while the user operates the surrounding Dashboard.
                let selection = if !focused {
                    egui::TextEdit::load_state(ui.ctx(), id)
                        .and_then(|state| state.cursor.char_range())
                        .filter(|range| !range.is_empty())
                } else {
                    None
                };
                let edit = ui.add(
                    egui::TextEdit::multiline(input)
                        .layouter(&mut layout)
                        .id(id)
                        .font(egui::FontId::proportional(13.))
                        .desired_width(ui.available_width())
                        .desired_rows(1)
                        .margin(0)
                        .min_size(Vec2::new(0.0, line_height))
                        .vertical_align(Align::Center)
                        .return_key(egui::KeyboardShortcut::new(
                            egui::Modifiers::SHIFT,
                            egui::Key::Enter,
                        ))
                        .char_limit(nexus_ai::agent::MAX_QUESTION_BYTES)
                        .hint_text(if busy {
                            "Ask in progress · draft a follow-up"
                        } else {
                            "Ask Praetorium anything about your session…"
                        })
                        .frame(Frame::new()),
                );
                if !edit.has_focus() && !edit.changed()
                    && let Some(range) = selection
                    && range.as_sorted_char_range().end.0 <= input.chars().count()
                    && let Some(mut state) = egui::TextEdit::load_state(ui.ctx(), id)
                {
                    state.cursor.set_char_range(Some(range));
                    state.store(ui.ctx(), id);
                }
                edit.ctx
                    .accesskit_node_builder(edit.id, |node| node.set_label("Ask Praetorium"));
            });
        (enter, composing)
    };
    let voice = round(ui, mic, icon::MICROPHONE, 17.)
        .on_hover_text("Voice options · dictation unavailable");
    name_control(&voice, "Voice options");
    if voice.clicked() { action = Some(Action::Voice); }
    let enabled = !busy && !ime_active && !input.trim().is_empty();
    let clicked = ui
        .add_enabled_ui(enabled, |ui| {
            let send = ui
                .put(
                    right,
                    egui::Button::new(
                        RichText::new(icon::ARROW_UP)
                            .size(17.)
                            .color(if enabled { pal::on_accent() } else { colors.text }),
                    )
                    .fill(if enabled { pal::accent() } else { colors.outline })
                    .stroke(Stroke::NONE)
                    .corner_radius(20)
                    .min_size(Vec2::splat(CONTROL)),
                )
                .on_hover_text("Send · Enter (Shift+Enter for a new line)");
            name_control(&send, "Send");
            send.clicked()
        })
        .inner;
    let meta = egui::Rect::from_min_size(egui::pos2(field.left(), rect.bottom()-22.),
        Vec2::new((rect.width()-190.).max(1.), 17.));
    if child(ui, meta).add(egui::Button::new(RichText::new(scope).size(10.).color(colors.muted))
        .frame(false).truncate()).on_hover_text(scope).clicked() {
        action = Some(Action::Context);
    }
    if enabled && (clicked || enter_pressed) {
        ui.memory_mut(|m| m.request_focus(id));
        action = Some(Action::Ask(std::mem::take(input)));
    }
    action
}

/// Headline figure of a card.
fn sub(ui: &mut Ui, text: impl Into<String>, color: egui::Color32) {
    ui.add(egui::Label::new(RichText::new(text.into()).size(size::CALLOUT).color(color)).wrap());
}

fn media_tile(ui: &mut Ui, texture: &egui::TextureHandle, height: f32, subject: &str) {
    let image = egui::Image::new((texture.id(), texture.size_vec2()))
        .max_size(Vec2::new(ui.available_width(), height)).corner_radius(8.0).alt_text(subject);
    ui.with_layout(Layout::top_down(Align::Max), |ui| {
        ui.add(image).on_hover_text(crate::game_media::ATTRIBUTION);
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
        ("If mapped", short_credits(mapping_estimate(sys).0), pal::accent()),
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
    ui.vertical(|ui| {
        Grid::new("holdgrid").max_col_width((ui.available_width() - 96.0).max(86.0)).num_columns(2).min_row_height(18.0).spacing([8.0, 2.0]).show(ui, |ui| {
            kv(ui, "Ships owned", if gs.fleet.ships.is_empty() { "None recorded".into() } else { format!("{} ({} recorded value)", gs.fleet.ships.len(), if gs.fleet.total_value()>0 { credits(gs.fleet.total_value()) } else { "Unknown".into() }) });
            let m = &gs.inventory.materials;
            kv(
                ui,
                "Materials",
                if m.updated.is_zero() { "Unavailable".into() } else { format!(
                    "{} raw · {} mfd · {} enc",
                    m.total(nexus_model::inventory::MaterialCategory::Raw),
                    m.total(nexus_model::inventory::MaterialCategory::Manufactured),
                    m.total(nexus_model::inventory::MaterialCategory::Encoded)
                ) },
            );
            kv(ui, "Ship locker", if gs.inventory.ship_locker.updated.is_zero() { "Unavailable".into() } else { format!("{} items", gs.inventory.ship_locker.total()) });
            kv(ui, "Active missions", gs.missions.active.len().to_string());
        });
        // The commander's own carrier and their squadron's; a scrapped one isn't a holding any more.
        let now = Timestamp::now();
        for (kind, c) in gs.carriers(now) {
            ui.add_space(10.0);
            let glyph = if kind == CarrierKind::Squadron { icon::USERS_THREE } else { icon::ANCHOR };
            ui.label(RichText::new(format!("{glyph} {}", crate::pages::carrier::carrier_name(kind, c))).font(display(size::HEADLINE)).color(pal::text()));
            let what = if kind == CarrierKind::Squadron { "Squadron carrier · " } else { "" };
            sub(ui, format!("{what}{} · Last confirmed: {} · {} t tritium · {}", c.callsign, c.system.as_deref().unwrap_or("unknown"), c.fuel, if c.balance_updated.is_zero() { "Bank unavailable".into() } else { short_credits(c.finance.carrier_balance) }), pal::dim());
            if let Some(line) = crate::pages::carrier::decommission_line(c) {
                sub(ui, line, pal::bad());
            }
            if let Some((line, colr)) = crate::pages::carrier::jump_timer_line(c, now) {
                sub(ui, line, colr);
                ui.ctx().request_repaint_after(std::time::Duration::from_secs(1));
            }
        }
        for d in gs.colonisation.active_depots(nexus_journal::Timestamp::now()).filter(|d| !hidden_depots.contains(&d.market_id)) {
            ui.add_space(6.0);
            sub(ui, format!("{} {} · {:.0}%", icon::BUILDINGS, d.station.clone().unwrap_or_else(|| d.system.clone()), d.progress * 100.0), pal::text());
            bar(ui, d.progress as f32, pal::good(), 6.0, None);
        }
    });
}

fn balance_samples(gs: &GameState) -> Vec<(Timestamp, i64)> {
    let start = gs.session.start;
    let end = gs.session.end.unwrap_or(gs.last_event.max(gs.history.credit_observed_at));
    let mut samples = Vec::new();
    if start.is_zero() { return samples; }
    if let Some(opening) = gs.financial.opening { samples.push((start, opening)); }
    for point in gs.history.credit_samples.iter().copied().filter(|(at, _)| (start..=end).contains(at)) {
        if samples.last() != Some(&point) { samples.push(point); }
    }
    if let Some((_, value)) = gs.history.credit_samples.last() {
        let point = (gs.history.credit_observed_at, *value);
        if (start..=end).contains(&point.0) && samples.last() != Some(&point) { samples.push(point); }
    }
    samples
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
    fn commander_menu_rejects_missing_or_inconsistent_fuel_and_marks_transit() {
        let mut gs = GameState::default();
        gs.location.system_address = 7;
        gs.location.system = "Sol".into();
        gs.location.hyperspace = true;
        assert_eq!(commander_location(&gs, true), "In hyperspace · last system");
        gs.fleet.measurements.fuel_capacity = Some(10.);
        assert!(recorded_fuel(&gs).is_none());
        gs.fleet.measurements.fuel = Some(11.);
        assert!(recorded_fuel(&gs).is_none());
        gs.fleet.measurements.fuel = Some(0.);
        assert_eq!(recorded_fuel(&gs).unwrap().0, 0.);
    }

    #[test]
    fn attached_context_uses_its_own_observation_and_requires_current_gameplay() {
        let mut g = GameState::default();
        g.last_event = Timestamp(100);
        g.location.system = "Prior system".into();
        g.location.last_arrival = Timestamp(11);
        g.journal_login_in_session = true;
        g.fleet.current_ship_id = Some(7);
        g.fleet.ships.insert(7, nexus_model::fleet::Ship::new(7, "cutter"));
        g.fleet.measurements.since = Timestamp(21);
        assert_eq!(context_records(&g, None, None)[0].1, "Unavailable");
        g.journal_arrival_in_session = true;
        g.session.start = Timestamp(12);
        assert_eq!(context_records(&g, None, None)[0].1, "Unavailable");
        g.session.start = Timestamp(10);
        let [system, goal, _, ship] = context_records(&g, Some("Survey"), None);
        assert_eq!(system, ("Current system", "Prior system", Timestamp(11)));
        assert!(goal.2.is_zero());
        assert_eq!(ship.2, Timestamp(21));
        g.location.on_foot = true;
        assert_eq!(context_records(&g, None, None)[3].1, "Unavailable");
    }

    #[test]
    fn holdings_carriers_timer_depot_and_empty_assets() {
        use nexus_model::{carrier::PendingJump,colonisation::Depot};
        let mut g=GameState::default();
        let now=Timestamp::now();
        g.inventory.materials.updated=now;
        g.inventory.materials.raw.insert("iron".into(),11);
        g.inventory.ship_locker.updated=now;
        g.inventory.ship_locker.items.insert("sample".into(),nexus_model::inventory::LockerItem{name:"sample".into(),count:7});
        g.fleet.ships.insert(12,nexus_model::fleet::Ship::new(12,"cutter"));
        for (id,c) in [(1,&mut g.carrier),(2,&mut g.squadron_carrier)] {
            c.id=Some(id);
            c.name=format!("Vessel {id}");
            c.callsign=format!("ABC-00{id}");
            c.pending_jump=Some(PendingJump{system:format!("Jump {id}"),system_address:10+id,body:None,body_id:None,
                departure:Some(Timestamp(now.0+500)),requested:now});
        }
        for id in 1..=5 {
            let mut d=Depot{market_id:id,system:format!("Site {id}"),updated:now,progress:0.5,..Default::default()};
            if id!=5 { d.my_contributions.insert("Gold".into(),2); }
            g.colonisation.depots.insert(id,d);
        }
        let mut screen=Screen::new(820.,1000.);
        screen.settle(|ui|holdings(ui,&g,&[1]));
        for label in ["Ships owned","Materials","11 raw","Ship locker","7 items","Active missions","Vessel 1","Vessel 2","Jump 1","Jump 2","Site 2","Site 3","Site 4"] {
            screen.rect(label);
        }
        assert!(screen.find("Site 1").is_none() && screen.find("Site 5").is_none());
        g.carrier.decommission=Some(nexus_model::carrier::Decommission {requested:now,scrap_time:now,refund:100});
        screen.settle(|ui|holdings(ui,&g,&[]));
        assert!(screen.find("Vessel 1").is_none());
        screen.rect("Vessel 2");
        screen.rect("Site 1");
    }

    #[test]
    fn fixed_dashboard_keyboard_details() {
        let mut screen = Screen::new(705., 409.);
        screen.ctx.enable_accesskit();
        let media = Catalogue::load(&screen.ctx);
        let mut gs = GameState::default();
        gs.fleet.current_ship_id = Some(7);
        gs.fleet
            .ships
            .insert(7, nexus_model::fleet::Ship::new(7, "krait_light"));
        let mut draft = String::new();
        let mut board = Board::default();
        let mut prefs = Preferences::default();
        let mut service = crate::assistant::AssistantService::default();
        let ship = std::cell::Cell::new(egui::Id::NULL);
        let mut draw = |ui: &mut Ui| {
            ship.set(ui.id().with("Active ship"));
            let _ = render(
                ui,
                DashboardData {
                    gs: &gs,
                    hidden_depots: &[],
                    memory: None,
                    live: false,
                    media: &media,
                    planned: None,
                },
                &mut draft,
                Context {
                    access: Access::Unavailable,
                    guidance: None,
                    source: Source::Reading {
                        data: std::sync::Arc::new(Default::default()),
                        received: nexus_journal::Timestamp::now(),
                        process: Some(true),
                        retained: None,
                    },
                },
                &mut board, &mut prefs, &mut service, None, Connections::default(),
            );
        };
        screen.settle(&mut draw);
        assert!(
            screen
                .names
                .iter()
                .any(|name| name == "Active ship details")
        );
        for _ in 0..24 {
            screen.key(egui::Key::Tab, &mut draw);
            if screen.ctx.memory(|m| m.has_focus(ship.get())) {
                break;
            }
        }
        assert!(screen.ctx.memory(|m| m.has_focus(ship.get())));
        screen.key(egui::Key::Enter, &mut draw);
        screen.whole("Close");
        screen.whole("CONDITION MONITOR");
        assert!(screen.find("Open Fleet").is_none());
        screen.key(egui::Key::PageDown, &mut draw);
        screen.settle(&mut draw);
        screen.settle(&mut draw);
        screen.whole("Open Fleet");
        screen.key(egui::Key::PageUp, &mut draw);
        screen.settle(&mut draw);
        screen.settle(&mut draw);
        screen.whole("CONDITION MONITOR");
        screen.click("Flight systems", &mut draw);
        screen.whole("POWER & PROTECTION");
        screen.key(egui::Key::Escape, &mut draw);
        assert!(screen.find("Close").is_none());
        assert!(
            screen.ctx.memory(|m| m.has_focus(ship.get())),
            "return focus to card"
        );
    }

    #[test]
    fn fixed_dashboard_keyboard_composer() {
        let mut screen = Screen::new(705., 300.);
        screen.ctx.enable_accesskit();
        let mut draft = String::new();
        let mut sent = Vec::new();
        let mut draw = |ui: &mut Ui| {
            if let Some(Action::Ask(text)) = composer(
                &mut child(
                    ui,
                    egui::Rect::from_min_size(egui::pos2(0., 238.), Vec2::new(705., 62.)),
                ),
                "General Ask",
                &mut draft,
                false,
            ) {
                sent.push(text);
            }
        };
        screen.settle(&mut draw);
        screen.key(egui::Key::Tab, &mut draw);
        screen.key(egui::Key::Enter, &mut draw);
        screen.key(egui::Key::Tab, &mut draw);
        assert!(
            screen
                .ctx
                .memory(|m| m.has_focus(egui::Id::new("dashboard-composer")))
        );
        screen.frame(vec![egui::Event::Text("Local draft".into())], &mut draw);
        screen.key(egui::Key::Tab, &mut draw);
        // Voice options now have their own keyboard stop before Send.
        screen.key(egui::Key::Tab, &mut draw);
        screen.key(egui::Key::Space, &mut draw);
        assert_eq!(sent, ["Local draft"]);
        for name in [
            "Inspect context",
            "Ask Praetorium",
            "Voice options",
            "Send",
        ] {
            assert!(
                screen.names.iter().any(|n| n == name),
                "{name} missing in {:?}",
                screen.names
            );
        }
    }

    #[test]
    fn fixed_dashboard_geometry() {
        for (w,h) in [(720.,480.), (820.,1000.), (1000.,550.), (1300.,700.), (1700.,1000.)] {
            let body = egui::Rect::from_min_size(egui::pos2(30.,70.), Vec2::new(w,h));
            let boxes = layout(body, 56.0);
            assert_eq!(boxes.last().unwrap().bottom(), body.bottom());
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
        use super::super::Page;
        let moved = std::cell::Cell::new(None);
        let navigation_id = std::cell::Cell::new(egui::Id::NULL);
        let mut board = Board::default();
        let mut prefs = Preferences::default();
        let mut service = crate::assistant::AssistantService::default();
        let mut draw = |ui: &mut Ui| {
            navigation_id.set(ui.id().with("Navigation"));
            if let Some(Action::Open(page)) = render(
                ui,
                DashboardData {
                    gs: &gs,
                    hidden_depots: &[],
                    memory: None,
                    live: false,
                    media: &media,
                    planned: None,
                },
                &mut draft,
                Context {
                    access: Access::Unavailable,
                    guidance: None,
                    source: Source::Offline,
                },
                &mut board, &mut prefs, &mut service, None, Connections::default(),
            ) {
                moved.set(Some(page));
            }
        };
        screen.settle(&mut draw);
        screen
            .ctx
            .memory_mut(|memory| memory.request_focus(navigation_id.get()));
        screen.settle(&mut draw);
        assert!(screen.ctx.memory(|memory| memory.has_focus(navigation_id.get())));
        screen.key(egui::Key::Enter, &mut draw);
        screen.whole("Close");
        screen.key(egui::Key::Escape, &mut draw);
        screen.whole("Ship identity unavailable");
        screen.whole("Objective storage unavailable");
        toolbar(&screen.ctx, false, false);
        screen.settle(&mut draw);
        screen.whole("Close");
        screen.click("Close", &mut draw);
        toolbar(&screen.ctx, true, false);
        screen.settle(&mut draw);
        screen.whole("Session finances");
        screen.click("Holdings", &mut draw);
        screen.click("Fleet & storage", &mut draw);
        screen.settle(&mut draw);
        screen.whole("Ships owned");
        screen.key(egui::Key::Escape, &mut draw);
        for (tile, detail) in [
            ("Active ship", "No ship identity or loadout recorded."),
            ("ACTIVE OBJECTIVE", "All objectives"),
            ("CURRENT SYSTEM", "Open navigation"),
            ("Full view", "Logbook"),
        ] {
            screen.click(tile, &mut draw);
            screen.whole(detail);
            screen.key(egui::Key::Escape, &mut draw);
            assert!(screen.find("Close").is_none());
        }
        for (tile, label, page) in [
            ("CURRENT SYSTEM", "Exploration", Page::Exploration),
            ("CURRENT SYSTEM", "Exobiology", Page::Exobiology),
            ("CURRENT SYSTEM", "BGS", Page::Bgs),
            ("CURRENT SYSTEM", "Market", Page::Market),
            ("Active ship", "Open Fleet", Page::Fleet),
            ("ACTIVE OBJECTIVE", "All objectives", Page::Objectives),
            ("CURRENT SYSTEM", "Open navigation", Page::Navigation),
            ("NAVIGATION", "Navigation", Page::Navigation),
            ("NAVIGATION", "Galaxy map", Page::GalaxyMap),
        ] {
            screen.click(tile, &mut draw);
            if page == Page::Fleet {
                screen.click(label, &mut draw);
            } else {
                screen.click(&format!("{label}  {}", icon::CARET_RIGHT), &mut draw);
            }
            assert!(moved.take() == Some(page), "{label}");
        }
    }

    #[test]
    fn fixed_dashboard_composer() {
        for busy in [true,false] {
            let mut screen = Screen::new(800.,62.);
            let mut input = "Check my ship".to_string();
            let mut submitted = Vec::new();
            let mut draw = |ui: &mut Ui| {
                if let Some(Action::Ask(question)) = composer(ui, "General Ask", &mut input, busy) {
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

    #[test]
    fn ask10_paste_composition_and_duplicate_enter() {
        use egui::{Event, ImeEvent, Key, Modifiers};
        let mut screen = Screen::new(800., 320.);
        let mut draft = String::new();
        let mut sent = Vec::new();
        let expanded = std::cell::Cell::new(false);
        let count = std::cell::Cell::new(0);
        let mut draw = |ui: &mut Ui| {
            let h = draft_height(ui, &draft, 800.);
            expanded.set(h == 117.);
            let rect = egui::Rect::from_min_size(egui::pos2(0., 320.-h), Vec2::new(800., h));
            if let Some(Action::Ask(q)) = composer(&mut child(ui, rect), "General Ask", &mut draft, false) {
                sent.push(q);
                count.set(sent.len());
            }
        };
        let enter = |pressed| Event::Key { key: Key::Enter, physical_key: None, pressed,
            repeat: false, modifiers: Modifiers::NONE };
        screen.settle(&mut draw);
        screen.click("Ask Praetorium anything", &mut draw);
        let message = "Review the previous system.\n".repeat(18);
        screen.frame(vec![Event::Paste(message.clone())], &mut draw);
        screen.settle(&mut draw);
        assert!(expanded.get());
        screen.frame(vec![Event::Ime(ImeEvent::Preedit {
            text: "a".into(), active_range_chars: None,
        }), enter(true), enter(false)], &mut draw);
        screen.frame(vec![Event::Ime(ImeEvent::Commit("a".into())), enter(true), enter(false)], &mut draw);
        assert_eq!(count.get(), 0);
        screen.settle(&mut draw);
        screen.frame(vec![enter(true), enter(true), enter(false)], &mut draw);
        assert_eq!(sent.len(), 1);
        assert!(sent[0].contains(&message));
    }

    #[test]
    fn fixed_dashboard_pill() {
        let mut screen = Screen::new(800., 320.);
        let mut draft = String::new();
        let mut sent = Vec::new();
        let draft_rows = std::cell::Cell::new(0);
        let sent_count = std::cell::Cell::new(0);
        let mut draw = |ui: &mut Ui| {
            let height = draft_height(ui, &draft, 800.);
            draft_rows.set(if height > 62.0 { 2 } else { 1 });
            assert_eq!(draft_height(ui, "", 800.), 62.);
            assert!(draft_height(ui, &"long ".repeat(250), 800.) == 117.);
            let rect = egui::Rect::from_min_size(egui::pos2(0., 320.-height), Vec2::new(800.,height));
            if let Some(Action::Ask(q)) = composer(&mut child(ui, rect), "General Ask", &mut draft, false) {
                sent.push(q);
                sent_count.set(sent.len());
            }
        };
        screen.settle(&mut draw);
        screen.click("Ask Praetorium anything about your session…", &mut draw);
        screen.frame(vec![egui::Event::Text("   ".into())], &mut draw);
        screen.key(egui::Key::Enter, &mut draw);
        assert_eq!(sent_count.get(), 0);
        screen.frame(vec![egui::Event::Text("First".into())], &mut draw);
        let enter = |modifiers| egui::Event::Key { key: egui::Key::Enter, physical_key: None, pressed: true, repeat: false, modifiers };
        screen.frame(vec![enter(egui::Modifiers::SHIFT), egui::Event::Text("Second".into())], &mut draw);
        screen.settle(&mut draw);
        assert_eq!(draft_rows.get(), 2);
        screen.frame(vec![egui::Event::Ime(egui::ImeEvent::Preedit { text: String::new(), active_range_chars: None }),
            enter(egui::Modifiers::NONE)], &mut draw);
        assert_eq!(sent_count.get(), 0);
        screen.click(icon::ARROW_UP, &mut draw);
        screen.whole("Ask Praetorium anything about your session…");
        assert_eq!(draft_rows.get(), 1);
        assert_eq!(sent, ["   First\nSecond"]);
        assert!(draft.is_empty());
    }

    #[test]
    fn fixed_dashboard_decision_sources() {
        let (_, mut memory) = crate::objectives::plan::mapping_fixture();
        crate::objectives::populate_mission_fixture(&mut memory, false);
        let id = memory.active.unwrap();
        let mut view = memory.mission_view(id).unwrap();
        let mut o = memory.objective(id).unwrap().clone();
        let cached = Guidance {
            label: "Local recommendation",
            action: "Check".into(),
            target: "Elsewhere".into(),
            reason: "Verify".into(),
        };
        let active = guidance(&o, Some(&view), Some(&cached));
        assert_eq!(active.label, "Accepted mission");
        assert_eq!(active.target, view.destination);
        view.blocked = true;
        let blocked = guidance(&o, Some(&view), Some(&cached));
        assert_eq!(blocked.label, "Mission needs review");
        assert!(blocked.target.is_empty());
        view.blocked = false;
        view.suspended = true;
        assert_eq!(guidance(&o, Some(&view), None).label, "Mission suspended");
        view.historical = true;
        assert_eq!(guidance(&o, Some(&view), Some(&cached)).target, "Elsewhere");
        o.draft.steps.clear();
        assert_eq!(guidance(&o, Some(&view), None).label, "No current recommendation");
        o.status = GoalStatus::Completed;
        assert!(guidance(&o, Some(&view), Some(&cached)).target.is_empty());
    }

    #[test]
    fn fixed_dashboard_create_and_access() {
        let mut screen = Screen::new(960., 570.);
        let media = Catalogue::load(&screen.ctx);
        let gs = GameState::default();
        let memory = crate::objectives::Memory::default();
        for (access, label) in [
            (Access::Loading, "Loading objectives"),
            (Access::Unbound, "Commander connection unavailable"),
            (Access::ReadOnly, "Objectives are read-only"),
            (Access::Unavailable, "Objective storage unavailable"),
            (Access::Editable, "Create objective"),
        ] {
            let mut draft = "Preserve my question".to_owned();
            let created = std::cell::Cell::new(false);
            let mut draw = |ui: &mut Ui| {
                let result = show(
                    ui,
                    DashboardData {
                        gs: &gs,
                        hidden_depots: &[],
                        memory: Some(&memory),
                        live: false,
                        media: &media,
                        planned: None,
                    },
                    &mut draft,
                    false,
                    Context {
                        access,
                        guidance: None,
                        source: Source::Offline,
                    },
                );
                if matches!(result, Some(Action::Create)) {
                    created.set(true);
                }
            };
            screen.settle(&mut draw);
            screen.whole(label);
            if access == Access::Editable {
                screen.click(label, &mut draw);
                assert!(created.get());
            } else {
                assert!(screen.find("Create objective").is_none());
            }
            assert_eq!(draft, "Preserve my question");
            assert!(memory.objectives.is_empty());
        }
    }

    #[test]
    fn fixed_dashboard_mapping_preserves_earned_bonuses() {
        use nexus_model::exploration::BodyKind;
        let mut gs = GameState::default();
        let sys = gs.exploration.system_mut(1, "Test", Timestamp(1));
        sys.all_bodies_found = true;
        sys.fss_body_count = Some(2);
        sys.body_mut(1, "Star").kind = BodyKind::Star;
        let planet = sys.body_mut(2, "Planet");
        planet.kind = BodyKind::Planet;
        planet.has_scan = true;
        planet.value.current = 500;
        planet.value.mapped = 1500;
        assert!(sys.value() > 500);
        assert_eq!(mapping_estimate(sys), (sys.value() + 1000, 1000));
        let planet = sys.body_mut(2, "Planet");
        planet.mapped = true;
        planet.value.current = 1500;
        assert!(sys.value() > 1500);
        assert_eq!(mapping_estimate(sys), (sys.value(), 0));
    }

    #[test]
    fn fixed_dashboard_route_sources() {
        use super::super::navigation::{PlannedRoute, Waypoint};
        let mut gs = GameState::default();
        let mut screen = Screen::new(600., 200.);
        let advice = Guidance {
            label: "Conditional",
            action: "Check".into(),
            target: "Alpha".into(),
            reason: String::new(),
        };
        let waypoints = ["Beta", "Gamma"].map(|system| Waypoint {
            system: system.into(),
            pos: None,
            star_class: None,
            jumps: 2,
            neutron: false,
            refuel: false,
            scoopable: None,
            value: None,
            note: String::new(),
        });
        let plan = PlannedRoute::new("Fixture", String::new(), String::new(), waypoints.to_vec());
        screen.settle(|ui| navigation(ui, &gs, Some(&plan), Some(&advice), None));
        for label in [
            "Suggested · Alpha",
            "next waypoint Beta",
            "Plan to Gamma",
            "No plotted route recorded",
        ] {
            screen.whole(label);
        }
        gs.location.system_address = 1;
        gs.location.system = "Here".into();
        gs.nav_route = ["Here", "Delta", "Omega"]
            .map(|name| nexus_journal::companion::RouteHop {
                star_system: name.into(),
                system_address: if name=="Here" {1} else {2},
                ..Default::default()
            })
            .to_vec();
        gs.location.system = "Here".into();
        screen.settle(|ui| navigation(ui, &gs, Some(&plan), Some(&advice), None));
        screen.whole("Journal · next jump Delta");
        screen.whole("To Omega");
    }

    #[test]
    fn fixed_dashboard_g1_boundaries() {
        for pivot in [548., 698., 800., 838., 930., 1018., 1100., 1440.] {
            for offset in [-1., 0., 1.] {
                for height in [390., 459., 460., 461., 480., 529., 530., 539., 540., 541., 599., 600., 601., 700.] {
                    let body = egui::Rect::from_min_size(egui::pos2(22., 30.), Vec2::new(pivot + offset, height));
                    for desired in [56., 132.] {
                        let cells = layout(body, desired);
                        assert_eq!(cells.last().unwrap().bottom(), body.bottom());
                        assert!(cells.last().unwrap().height() >= 55.9);
                        for (i, r) in cells.iter().enumerate() {
                            assert!(r.is_positive() && body.contains_rect(*r));
                            assert!(cells[..i].iter().all(|prev| !prev.intersects(*r)));
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn fixed_dashboard_rendered_g1() {
        let mut screen = Screen::new(960., 570.);
        let media = Catalogue::load(&screen.ctx);
        let mut gs = GameState::default();
        gs.fleet.current_ship_id = Some(7);
        gs.fleet
            .ships
            .insert(7, nexus_model::fleet::Ship::new(7, "krait_light"));
        gs.fleet.measurements.fuel_capacity = Some(32.0);
        gs.fleet.measurements.cargo_capacity = Some(64);
        gs.fleet.measurements.hull_health = Some(0.98);
        gs.inventory.cargo.updated = Timestamp(100);
        gs.cmdr.credits = 123_456_789_012;
        gs.session.start = Timestamp(100);
        gs.location.system = "A long system name ".repeat(6);
        let memory = crate::objectives::Memory::default();
        let mut draft = String::new();
        for (w, h) in [(705., 409.), (920., 514.), (700., 690.), (830., 548.), (1190., 698.), (1350., 710.)] {
            screen.size = Vec2::new(w, h);
            screen.settle(|ui| {
                let mut context = Context {
                    access: Access::Editable,
                    guidance: None,
                    source: Source::Offline,
                };
                #[cfg(debug_assertions)]
                {
                    context = preview(context, Some("dashboard-r3-warning"), &mut draft);
                }
                show(
                    ui,
                    DashboardData {
                        gs: &gs,
                        hidden_depots: &[],
                        memory: Some(&memory),
                        live: false,
                        media: &media,
                        planned: None,
                    },
                    &mut draft,
                    false,
                    context,
                );
            });
            for label in [
                "Create objective",
                if w >= 900. && h >= 625. { "WATCH" } else { "Watch" },
                "Active ship",
                "NAVIGATION",
                "Ask Praetorium",
                "CURRENT SYSTEM",
                if screen.find("SHIELD ACTIVATION").is_some() { "SHIELD ACTIVATION" } else { "Shields" },
                "Hull",
                "Cargo",
            ] {
                screen.whole(label);
            }
            #[cfg(debug_assertions)]
            for alert in ["Overheating", "Low fuel", "Interdiction", "Danger"] {
                screen.rect(alert);
            }
            for (text, r, clip, _) in &screen.text {
                if !text.is_empty() {
                    assert!(clip.expand(1.).contains_rect(*r), "{w} {h} {text} {r:?} {clip:?}");
                }
            }
        }
    }
}

#[cfg(debug_assertions)]
pub(crate) fn ask_review(ui: &Ui, n: u8, board: &mut Board, draft: &mut String, svc: &mut crate::assistant::AssistantService) {
    if n >= 7 { board.preview_thread(); }
    if draft.is_empty() && matches!(n, 2..=6 | 10 | 14 | 15) {
        *draft = "What should I do next?".into();
        if n == 3 {
            draft.push_str("\nCompare alternatives.\nExplain the evidence.\nList the risks.\nKeep it brief.\nInclude travel time.");
        }
    }
    if n == 4 || n == 6 {
        ui.data_mut(|d| d.insert_temp(egui::Id::new("dashboard-details"), if n == 4 { Section::Context } else { Section::Voice }));
    }
    if n == 15 {
        *svc = crate::assistant::AssistantService::screenshot_pending(true);
    } else if n == 11 {
        *svc = crate::assistant::AssistantService::screenshot_pending(false);
    } else if matches!(n, 8..=10 | 12 | 13 | 14) {
        let mut answer = String::from("Review the current route before departure. Compare the next jump with your remaining range.");
        if n == 13 {
            answer = "Inspect the immediate Watch warning before continuing. Check ship condition in the cockpit.".into();
        }
        if n == 9 {
            answer.push_str("\n\nCheck the evidence before making a decision.\n\n• Inspect the next system in Navigation.\n• Check fuel and hull in the ship panel.\n• Review Watch again before jumping.\n\nThe recorded destination is a plan. It cannot establish whether the approach is safe. If the cockpit and journal disagree, verify the current state in game.");
        }
        svc.exchanges.push(crate::assistant::Exchange {
            question: "What should I do next?".into(),
            mission: Some("Isolated review · scripted example".into()),
            answer: Some(if n == 12 { Err("Model connections are unavailable in local-only mode.".into()) } else { Ok(answer) }),
            tools: vec![], usage: (n != 12).then(Default::default), usage_open: n == 9,
            native_evidence: vec!["Review fixture · Colonia · replay journal · no live cockpit evidence".into()],
            presentation: Default::default(), stopped: false,
        });
    }
}

#[cfg(test)]
pub(crate) fn trade_results_for_test(
    gs: &GameState,
    memory: &crate::objectives::Memory,
    expected: &str,
) {
    let mut screen = crate::interaction::Screen::new(1440., 960.);
    let media = Catalogue::load(&screen.ctx);
    let mut board = Board::default();
    let mut prefs = Preferences::default();
    let mut svc = crate::assistant::AssistantService::default();
    let mut input = String::new();
    let mut draw = |ui: &mut Ui| {
        render(
            ui,
            DashboardData {
                gs,
                hidden_depots: &[],
                memory: Some(memory),
                live: true,
                media: &media,
                planned: None,
            },
            &mut input,
            Context {
                access: Access::Editable,
                guidance: None,
                source: Source::Offline,
            },
            &mut board,
            &mut prefs,
            &mut svc,
            None,
            Connections::default(),
        );
    };
    screen.settle(&mut draw);
    screen.click("ACTIVE OBJECTIVE", &mut draw);
    screen.click("Evidence & results", &mut draw);
    screen.whole("OUTCOME ACCOUNTING");
    screen.rect(expected);
    screen.rect("Cargo acquisition cost".to_uppercase().as_str());
    screen.rect("Ordinary trade");
}

#[cfg(test)]
pub(crate) fn mission_state_for_test(
    game: &GameState,
    memory: &crate::objectives::Memory,
) -> String {
    let mission = memory.mission_view(memory.active.unwrap());
    records::objective::View::new(
        game,
        Some(memory),
        mission.as_ref(),
        None,
        None,
        true,
        Access::Editable,
    )
    .state()
    .into()
}
