use super::super::Page;
use super::*;
use Activity::*;
use egui::{Key, Modifiers, Rect};
use facts::Activity;

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub(crate) struct Preferences {
    pub favorites: Vec<Page>,
    pub about_pinned: bool,
    pub contrast: bool,
    hints: bool,
    locked: Option<Activity>,
    pin: Option<Activity>,
}

#[derive(Default)]
pub(crate) struct Board {
    pub general: bool,
    pub reset_rail: bool,
    thread: bool,
    layout: Option<Activity>,
    query: String,
    acknowledged: Vec<&'static str>,
    inspection: Option<(Activity, Vec<String>)>,
    previous: Option<Section>,
    expanded: bool,
    selected_record: Option<String>,
    retained: Option<(Activity, String, Vec<String>)>,
    environment: bool,
}
#[derive(Default)]
pub(crate) struct Connections {
    pub request: &'static str,
    pub ai: bool,
    pub feed: Option<String>,
    pub sync: bool,
    pub voice: bool,
    pub notices: usize,
    pub save_failed: bool,
}

pub(crate) fn toolbar(ctx: &egui::Context, finance: bool, services: bool) {
    let section = if finance {
        Section::Session
    } else if services {
        Section::Connections
    } else {
        Section::Commander
    };
    ctx.data_mut(|d| d.insert_temp(egui::Id::new("dashboard-details"), section));
}

struct Notice {
    severity: &'static str,
    text: &'static str,
    response: &'static str,
    page: Page,
}
fn queue(
    gs: &GameState,
    source: &Source,
    live: bool,
    links: &Connections,
    mission: Option<&MissionView>,
) -> Vec<Notice> {
    let (current, _, verified) = monitor::watch(source);
    let mut items = Vec::new();
    let mut add = |severity, text, response, page| {
        items.push(Notice {
            severity,
            text,
            response,
            page,
        })
    };
    for text in current {
        let (response, page) = match text {
            "Low fuel" => (
                "Check recorded fuel and refuelling options before continuing.",
                Page::Navigation,
            ),
            "Overheating" => ("Check heat and flight systems in the game.", Page::Fleet),
            _ => (
                "Check the encounter in the game. Plans may need to wait.",
                Page::Combat,
            ),
        };
        add("Immediate", text, response, page);
    }
    if !live || !verified {
        add(
            "Before action",
            if !live {
                "Journal not live"
            } else {
                "Ship telemetry unverified"
            },
            "Verify the game and journal source. Earlier readings cannot confirm safety.",
            Page::Settings,
        );
    }
    if links.save_failed {
        add(
            "Before action",
            "Settings not saved",
            "Review the save notice before exiting.",
            Page::Settings,
        );
    }
    if mission.is_some_and(|m| m.blocked && !m.historical) {
        add(
            "Before action",
            "Mission blocked",
            "Review the cause and next action before continuing.",
            Page::Objectives,
        );
    }
    if links.request.contains("failed") {
        add(
            "Before action",
            "Route request failed",
            "Inspect the last request in Navigation.",
            Page::Navigation,
        );
    }
    if links.notices > 0 {
        add(
            "Information",
            "Application notices",
            "Check the application notices for recovery actions.",
            Page::Settings,
        );
    }
    if gs.location.docked
        && gs
            .location
            .station
            .as_ref()
            .is_some_and(|st| st.has_service("exploration"))
        && gs.exploration.unsold_value() > 0
    {
        add(
            "Opportunity",
            "Cartography held",
            "Review the recorded service and unsold estimates. Confirm eligibility at the station.",
            Page::Exploration,
        );
    }
    items
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Level {
    Full,
    Compact,
    Summary,
    Minimal,
}
fn level(r: Rect) -> Level {
    if r.height() < 73. || r.width() < 150. {
        Level::Minimal
    } else if r.height() < 135. || r.width() < 202. {
        Level::Summary
    } else if r.height() < 224. || r.width() < 285. {
        Level::Compact
    } else {
        Level::Full
    }
}

struct LayoutPlan {
    watch: Rect,
    ask: Rect,
    thread: Option<Rect>,
    tiles: Vec<(Section, Rect)>,
}
fn split(r: Rect, frac: f32, horizontal: bool) -> (Rect, Rect) {
    let mut a = r;
    let mut b = r;
    let axis = if horizontal { 0 } else { 1 };
    let gap = if r.size()[axis] < 350. { 6. } else { 9. };
    a.max[axis] = r.min[axis] + ((r.size()[axis] - gap) * frac).round();
    b.min[axis] = a.max[axis] + gap;
    (a, b)
}
fn layout(
    bounds: Rect,
    draft: f32,
    thread: bool,
    mode: Activity,
    environment: bool,
    goal: f32,
    system: f32,
) -> LayoutPlan {
    let mut watch = bounds;
    watch.max.y = watch.top() + if bounds.height() > 640. { 46. } else { 36. };
    let mut ask = bounds;
    ask.min.y = ask.bottom() - draft.min((bounds.height() * 0.30).max(56.));
    let body = Rect::from_min_max(
        egui::pos2(bounds.left(), watch.bottom() + 7.),
        egui::pos2(bounds.right(), ask.top() - 9.),
    );
    let (r, thread) = if thread {
        let width = (body.width() * 0.30)
            .clamp(228., 455.)
            .min(body.width() * 0.41);
        let (r, t) = split(body, 1. - width / body.width(), true);
        (r, Some(t))
    } else {
        (body, None)
    };
    let mut tiles = Vec::new();
    use Section::*;
    let short = r.height() < 340.;
    let environment = environment && !short && r.width() >= 725.;
    let goal = (goal / r.height()).clamp(0.26, 0.57);
    if r.width() < 705. {
        let (left, right) = split(r, 0.45, true);
        let (sys, ship) = split(left, 0.29, false);
        let (route, rest) = split(right, if mode == Travel { 0.35 } else { 0.23 }, false);
        let (obj, act) = split(rest, goal, false);
        tiles.extend([
            (Location, sys),
            (Route, route),
            (Objective, obj),
            (ActivityView, act),
            (Ship, ship),
        ]);
    } else {
        let (left, rest) = split(
            r,
            match mode {
                Travel => 0.35,
                Survey | Sampling => 0.30,
                Combat | Degraded => 0.26,
                _ => 0.28,
            },
            true,
        );
        let (middle, right) = split(
            rest,
            match mode {
                Combat => 0.57,
                Trade | Redemption => 0.58,
                Mining => 0.51,
                _ => 0.54,
            },
            true,
        );
        let (focus, ship) = if mode == Combat {
            (right, middle)
        } else {
            (middle, right)
        };
        let (sys, secondary) = split(
            left,
            (system / r.height()).clamp(0.29, if environment { 0.43 } else { 0.58 }),
            false,
        );
        tiles.push((Location, sys));
        if environment {
            let (a, b) = split(
                secondary,
                match mode {
                    Travel => 0.61,
                    Sampling => 0.37,
                    Mining => 0.63,
                    Trade | Redemption => 0.56,
                    _ => 0.50,
                },
                false,
            );
            if matches!(mode, Travel | Survey | Sampling) {
                tiles.extend([(Route, a), (Environment, b)]);
            } else {
                tiles.extend([(Environment, a), (Route, b)]);
            }
        } else {
            tiles.push((Route, secondary));
        }
        let (a, b) = split(focus, if mode == Docked { goal } else { 1. - goal }, false);
        if mode == Docked {
            tiles.extend([(Objective, a), (ActivityView, b)]);
        } else {
            tiles.extend([(ActivityView, a), (Objective, b)]);
        }
        tiles.push((Ship, ship));
    }
    LayoutPlan {
        watch,
        ask,
        thread,
        tiles,
    }
}

fn lines(ui: &mut Ui, rows: &[String], hints: bool, mode: Activity) {
    for (i, row) in rows.iter().enumerate() {
        let room = ui.available_height();
        let size = if i == 0 && room >= 25. { 16. } else { 13. };
        let height = ui
            .painter()
            .layout_no_wrap("Mg".into(), display(size), pal::text())
            .size()
            .y;
        if room < height {
            break;
        }
        let n = ((room + 0.5) / height)
            .floor()
            .min(if i == 0 { 2. } else { 3. }) as usize;
        wrapped(
            ui,
            row,
            size,
            n,
            if i == 0 {
                pal::text()
            } else if i == 1 {
                pal::accent_soft()
            } else {
                pal::dim()
            },
        );
        if room > 160. {
            ui.add_space(3.);
        }
    }
    if hints && ui.available_height() > 45. {
        let hint = match mode {
            Travel => "A scoopable star can supply fuel if your ship has a fuel scoop.",
            Survey => "Mapping estimates are potential proceeds. Sell the data to receive credits.",
            Sampling => "A complete biological record requires three samples of the same species.",
            Mining => "Refined tonnage and cargo still held can differ.",
            Trade => "Demand is how much the station was willing to buy at the recorded time.",
            Combat => "Shield activation does not measure remaining strength.",
            Redemption => "A balance change can include transfers.",
            Docked => "Review a proposal before accepting a mission in Objectives.",
            Degraded => "Recorded data can remain visible while the game is closed.",
        };
        wrapped(ui, hint, 13., 2, pal::dim());
    }
}

fn shortcuts(ui: &mut Ui, choices: &[Page], destination: &mut Option<Action>) {
    ui.horizontal_wrapped(|ui| {
        for &p in choices {
            if link(ui, p.label()).clicked() {
                *destination = Some(Action::Open(p));
            }
        }
    });
}

fn preferences(ui: &mut Ui, p: &mut Preferences, b: &mut Board) {
    ui.checkbox(&mut p.hints, "Contextual beginner help");
    ui.checkbox(&mut p.contrast, "Enhanced contrast");
    ui.label("Pin an activity independently of the layout");
    ui.horizontal_wrapped(|ui| {
        ui.selectable_value(&mut p.pin, None, "Follow activity");
        for a in Activity::ALL {
            ui.selectable_value(&mut p.pin, Some(a), a.label());
        }
    });
    ui.separator();
    ui.strong("Favorite workspaces");
    ui.columns(3, |columns| {
        for (i, page) in Page::GROUPS
            .iter()
            .flat_map(|(_, pages)| pages.iter().copied())
            .enumerate()
        {
            let mut favorite = p.favorites.contains(&page);
            if columns[i % 3]
                .checkbox(&mut favorite, page.label())
                .changed()
            {
                if favorite {
                    p.favorites.push(page);
                } else {
                    p.favorites.retain(|v| *v != page);
                }
            }
        }
    });
    ui.separator();
    if ui.button("Reset Dashboard display preferences").clicked() {
        *p = Preferences::default();
        b.reset_rail = true;
    }
    meta(
        ui,
        "Resets sidebar, favorites, layout, pin, contrast and help. Your data and account settings stay intact.",
    );
}
fn glossary(ui: &mut Ui, b: &mut Board, destination: &mut Option<Action>) {
    ui.label(
        "Ctrl+K   Find workspace     Alt+D   Dashboard content     Alt+H   Help     Esc   Close",
    );
    ui.add(egui::TextEdit::singleline(&mut b.query).hint_text("Search terms"));
    let query = b.query.trim().to_lowercase();
    for (term, text, page) in [
        (
            "Scoopable",
            "A fuel scoop can gather fuel from O, B, A, F, G, K and M stars.",
            Page::Navigation,
        ),
        (
            "FSD",
            "The frame shift drive enables supercruise and hyperspace. Mass lock can prevent a jump.",
            Page::Navigation,
        ),
        (
            "Pips",
            "Power distribution between systems, engines and weapons. A half block is half a pip.",
            Page::Fleet,
        ),
        (
            "Held value",
            "An estimate for unsold data. A sale and mission attribution need separate evidence.",
            Page::Objectives,
        ),
        (
            "Mapping",
            "Use the detailed surface scanner to map a body. Potential values are estimates.",
            Page::Exploration,
        ),
        (
            "Samples",
            "Collect separated specimens of a species. Missing observations cannot confirm a bonus.",
            Page::Exobiology,
        ),
        (
            "Retained",
            "An earlier observation, not confirmation of the current state.",
            Page::Logbook,
        ),
    ] {
        if format!("{term} {text}").to_lowercase().contains(&query) {
            ui.strong(term);
            ui.label(text);
            shortcuts(ui, &[page], destination);
        }
    }
}

pub(crate) fn render(
    ui: &mut Ui,
    data: DashboardData<'_>,
    input: &mut String,
    context: Context,
    b: &mut Board,
    p: &mut Preferences,
    svc: &mut crate::assistant::AssistantService,
    options: &[String],
    connections: Connections,
) -> Option<Action> {
    let DashboardData {
        gs,
        hidden_depots,
        memory,
        live,
        media,
        planned,
    } = data;
    let objective = memory.and_then(|m| m.objectives.iter().find(|o| Some(o.id) == m.active));
    let mission = objective.and_then(|o| memory?.mission_view(o.id));
    let advice = objective.map(|o| guidance(o, mission.as_ref(), context.guidance.as_ref()));
    let panel = ObjectivePanel {
        objective,
        memory,
        mission: mission.as_ref(),
        advice: advice.as_ref(),
        live,
        access: context.access,
    };
    let source = &context.source;
    let id = egui::Id::new("dashboard-details");
    let opener = id.with("opener");
    let mut selected = ui.data_mut(|d| d.get_temp::<Section>(id));
    let was_closed = selected.is_none();
    let mut destination = None;
    if was_closed && ui.memory(|m| m.allows_interaction(ui.layer_id())) {
        if let Some(target) = ui.data_mut(|d| d.remove_temp::<Option<egui::Id>>(opener).flatten()) {
            ui.memory_mut(|m| m.request_focus(target));
        }
        if ui.input_mut(|i| i.consume_key(Modifiers::ALT, Key::H)) {
            selected = Some(Section::Help);
        }
        if ui.input_mut(|i| i.consume_key(Modifiers::ALT, Key::D)) {
            let main = ui.id().with("Current system");
            ui.memory_mut(|m| m.request_focus(main));
        }
    }
    let alerts = queue(gs, source, live, &connections, mission.as_ref());
    b.acknowledged
        .retain(|name| alerts.iter().any(|a| a.text == *name));
    let (warnings, status, observed) = monitor::watch(source);
    let replay = crate::launch::isolated() && !gs.game_closed && !gs.last_event.is_zero();
    let mode = facts::activity(gs, live || replay, &warnings);
    let shown = p.pin.unwrap_or(mode);
    let interacting = selected.is_some()
        || ui.memory(|m| m.has_focus(egui::Id::new("dashboard-composer")))
        || ui.input(|i| i.pointer.any_down())
        || egui::Popup::is_any_open(ui.ctx());
    if !interacting || b.layout.is_none() {
        b.layout = Some(p.locked.unwrap_or(mode));
    }
    let arrangement = b.layout.unwrap_or(mode);
    let sys = facts::system(gs);
    let env = facts::environment(gs, mode);
    if !interacting && (p.locked.is_none() || !env.is_empty()) {
        b.environment = !env.is_empty() && mode != Degraded;
    }
    let bounds = ui.available_rect_before_wrap();
    let measured = advice.as_ref().map_or(162., |g| {
        let galley = ui.painter().layout(
            format!("{} {}", g.action, g.reason),
            display(15.),
            pal::text(),
            (bounds.width() * 0.34).max(100.),
        );
        170. + galley.size().y
    });
    let plan = layout(
        bounds,
        draft_height(ui, input, bounds.width()),
        b.thread,
        arrangement,
        b.environment && !env.is_empty(),
        measured,
        78. + sys.len() as f32 * 20.,
    );
    ui.advance_cursor_after_rect(bounds);
    let primary = alerts
        .iter()
        .find(|a| a.severity == "Immediate" || !b.acknowledged.contains(&a.text))
        .or(alerts.first());
    let label = primary.map_or("No current alert".to_owned(), |a| {
        format!("{} · {}", a.severity, a.text)
    });
    let tint = match primary.map(|a| a.severity) {
        Some("Immediate") => pal::bad(),
        Some("Before action") => pal::warn(),
        _ => pal::accent_soft(),
    };
    let mut strip = child(ui, plan.watch);
    strip.painter().rect_filled(plan.watch, 8, pal::card());
    let wide = plan.watch.width() >= 915.;
    strip.allocate_ui_with_layout(
        plan.watch.size(),
        Layout::right_to_left(Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = 5.;
            ui.add_space(4.);
            if ui
                .button(if b.thread {
                    "Hide chat"
                } else if wide {
                    "Conversation"
                } else {
                    "Chat"
                })
                .clicked()
            {
                b.thread = !b.thread;
            }
            if ui
                .button(if wide { "Preferences" } else { "Prefs" })
                .clicked()
            {
                selected = Some(Section::Display);
            }
            if ui
                .button("Help")
                .on_hover_text("Terminology · Alt+H")
                .clicked()
            {
                selected = Some(Section::Help);
            }
            if ui
                .button(if p.locked.is_some() {
                    "Unlock"
                } else if wide {
                    "Lock layout"
                } else {
                    "Lock"
                })
                .on_hover_text(format!("{} layout · placement only", arrangement.label()))
                .clicked()
            {
                p.locked = if p.locked.is_some() {
                    None
                } else {
                    Some(arrangement)
                };
            }
            if ui
                .button(if p.pin.is_some() { "Unpin" } else { "Pin" })
                .on_hover_text("Keep this activity view as the session changes")
                .clicked()
            {
                p.pin = if p.pin.is_some() { None } else { Some(mode) };
            }
            if p.pin.is_some() && shown != mode {
                if ui.button("Current").clicked() {
                    selected = Some(Section::Current);
                }
            } else if wide {
                ui.strong(mode.label());
            }
            let text = if ui.available_width() < 270. {
                primary.map_or("No alert", |a| a.text)
            } else {
                &label
            };
            let watch = ui.add_sized(
                [ui.available_width(), 29.],
                egui::Button::new(
                    RichText::new(format!("Watch {}   {text}", alerts.len()))
                        .color(tint)
                        .strong(),
                )
                .truncate()
                .frame(false),
            );
            if watch.on_hover_text(&label).clicked() {
                selected = Some(Section::Watch);
            }
        },
    );
    let mut activity = facts::intelligence(gs, shown, options, source, &connections);
    if p.pin.is_none() {
        b.retained = None;
    } else if shown == mode {
        let identity = format!(
            "{} · journal {}",
            gs.location.system,
            facts::stamp(gs.last_event)
        );
        b.retained = Some((shown, identity, activity.clone()));
    } else if let Some((_, identity, rows)) = b.retained.as_ref().filter(|(a, _, _)| *a == shown) {
        activity.clone_from(rows);
        activity.insert(0, format!("Pinned · retained · {identity}"));
    } else {
        activity.insert(
            0,
            format!("Pinned · records only · {}", facts::stamp(gs.last_event)),
        );
    }
    let route = facts::route(gs, planned, source, None);
    for (section, rect) in plan.tiles {
        let (title, glyph, links): (&str, &str, &[(&str, Page)]) = match section {
            Section::Location => (
                "Current system",
                icon::MAP_PIN,
                &[("Explore", Page::Exploration)],
            ),
            Section::Route => ("Navigation", icon::COMPASS, &[("Open", Page::Navigation)]),
            Section::Environment => (mode.environment(), icon::PLANET, &[]),
            Section::Objective => (
                "Active objective",
                icon::TARGET,
                &[("Objectives", Page::Objectives)],
            ),
            Section::Ship => (
                "Active ship",
                icon::ROCKET_LAUNCH,
                &[("Fleet", Page::Fleet)],
            ),
            _ => (
                shown.title(),
                shown.page().icon(),
                &[("Open", shown.page())],
            ),
        };
        let variant = level(rect);
        let direct = if variant != Level::Minimal
            && rect.width() > 235.
            && (section != Section::Objective || rect.width() > 270.)
        {
            links
        } else {
            &[]
        };
        let (mut inner, clicked) = card(
            ui,
            rect,
            (glyph, title),
            "Inspect records and related workspaces",
            direct,
            &mut destination,
        );
        if clicked {
            selected = Some(section);
        }
        if inner.available_height() < 16. {
            continue;
        }
        let ui = &mut inner;
        match section {
            Section::Location => {
                lines(ui, &sys, false, mode);
                if ui.available_height() > 52.
                    && !env.is_empty()
                    && (mode == Degraded || !b.environment)
                {
                    caption(ui, "Recorded environment");
                    lines(ui, &env, false, mode);
                }
            }
            Section::Route => {
                lines(ui, &route, false, mode);
                if ui.available_height() > 78. && !gs.session.start.is_zero() && shown != Travel {
                    ui.separator();
                    caption(ui, "Session travel");
                    line(
                        ui,
                        format!(
                            "{} jumps · {:.1} ly",
                            gs.session.jumps, gs.session.distance_ly
                        ),
                        14.,
                        pal::text(),
                    );
                    if ui.available_height() > 24. {
                        caption(
                            ui,
                            format!("{} systems visited", gs.session.systems_visited),
                        );
                    }
                }
            }
            Section::Environment => lines(ui, &env, false, mode),
            Section::Ship if ui.available_height() < 126. || ui.available_width() < 207. => {
                monitor::compact(ui, gs, source);
            }
            Section::Ship => monitor::summary(ui, gs, source, media),
            Section::Objective => {
                if ui.available_height() < 80. {
                    if let Some(g) = &advice {
                        lines(ui, std::slice::from_ref(&g.action), false, mode);
                    } else if context.access == Access::Editable
                        && memory.is_some_and(|m| m.objectives.is_empty())
                        && ui.available_height() >= 32.
                    {
                        if widgets::primary_button(ui, "Create objective").clicked() {
                            destination = Some(Action::Create);
                        }
                    } else {
                        caption(ui, "Review objectives");
                    }
                } else {
                    objective_summary(ui, gs, panel, &mut destination);
                }
            }
            _ => {
                if shown == mode
                    && shown == Sampling
                    && let Some(sample) = &gs.exobio.current
                    && ui.available_height() > 65.
                {
                    ui.columns(3, |cols| {
                        for (i, u) in cols.iter_mut().enumerate() {
                            bar(
                                u,
                                if i < sample.stage as usize { 1. } else { 0. },
                                pal::accent(),
                                6.,
                                None,
                            );
                        }
                    });
                }
                lines(ui, &activity, p.hints, shown);
                if ui.available_height() > 86. && !gs.feed.is_empty() {
                    ui.separator();
                    caption(ui, "Recent journal");
                    for e in gs.feed.iter().rev().take(12) {
                        if ui.available_height() < 21. {
                            break;
                        }
                        caption(
                            ui,
                            format!("{}   {}", e.ts.to_local_string("%H:%M"), e.text),
                        );
                    }
                }
            }
        }
    }
    if let Some(rect) = plan.thread {
        let mut thread = child(ui, rect.shrink(8.));
        thread.painter().rect_filled(rect, 10, pal::card());
        thread.horizontal_wrapped(|ui| {
            if ui.button("Full Ask").clicked() {
                destination = Some(Action::Open(Page::Ask));
            }
            if svc.busy() && ui.button("Stop").clicked() {
                svc.stop();
            }
        });
        if objective.is_some() {
            thread.horizontal_wrapped(|ui| {
                ui.selectable_value(&mut b.general, true, "General");
                ui.selectable_value(&mut b.general, false, "Active objective");
            });
        }
        let mut action = super::super::ask::AskAction::None;
        let area = egui::ScrollArea::vertical()
            .id_salt("dashboard-thread")
            .stick_to_bottom(true)
            .min_scrolled_height(0.);
        area.show(&mut thread, |ui| {
            if svc.exchanges.is_empty(){ui.label("Ask about your session, ship or next action. Responses appear here and in Ask.");}
            super::super::ask::render_exchanges(ui,svc,media,true,&mut action);
        });
        if let super::super::ask::AskAction::Presentation(
            crate::presentation::Action::OpenObjective(id),
        ) = action
        {
            destination = Some(Action::Review(id));
        }
    }
    if let Some(action) = composer(
        &mut child(ui, plan.ask),
        objective.map(|o| o.draft.title.as_str()),
        input,
        svc.busy() || svc.draining(),
    ) {
        if matches!(action, Action::Ask(_)) {
            b.thread = true;
        }
        match action {
            Action::ToggleThread => b.thread = !b.thread,
            Action::Voice => selected = Some(Section::Voice),
            Action::General(value) => b.general = value,
            _ => destination = Some(action),
        }
    }

    if destination.is_some() {
        selected = None;
    }
    if let Some(section) = selected {
        let target = ui.data_mut(|d| {
            d.remove_temp::<Option<Section>>(egui::Id::new("dashboard-section"))
                .flatten()
        });
        if was_closed {
            let focused = ui.memory(|m| m.focused());
            ui.data_mut(|d| d.insert_temp(opener, focused));
        }
        if matches!(section, Section::Current | Section::ActivityView) && b.inspection.is_none() {
            let a = if section == Section::Current {
                mode
            } else {
                shown
            };
            let rows = if section == Section::Current {
                facts::intelligence(gs, a, options, source, &connections)
            } else {
                activity.clone()
            };
            b.inspection = Some((a, rows));
        }
        let mut close = false;
        let mut next = section;
        let dialog = egui::Modal::new(id);
        let draw_details = |ui: &mut Ui| {
            let available = ui.ctx().content_rect().size() - Vec2::splat(56.);
            let width = if b.expanded {
                available.x
            } else {
                match section {
                    Section::Commander | Section::Voice => 560.,
                    Section::Help | Section::Display | Section::Watch | Section::Connections => {
                        760.
                    }
                    _ => 1050.,
                }
            };
            ui.set_width(available.x.min(width));
            ui.horizontal_wrapped(|ui| {
                let dismiss = ui.button("Close");
                if was_closed {
                    dismiss.request_focus();
                }
                close = dismiss.clicked();
                if ui
                    .button(if b.expanded { "Restore" } else { "Expand" })
                    .clicked()
                {
                    b.expanded = !b.expanded;
                }
                if section == Section::Watch
                    && let Some(old) = b.previous
                    && ui.button("Back to details").clicked()
                {
                    next = old;
                }
                if section != Section::Watch
                    && ui
                        .button(RichText::new(format!("Watch · {label}")).color(tint))
                        .clicked()
                {
                    b.previous = Some(section);
                    next = Section::Watch;
                }
                if mode != arrangement {
                    ui.label(format!("Current activity · {}", mode.label()));
                }
            });
            let area = egui::ScrollArea::vertical()
                .id_salt(section as u8)
                .max_height(available.y - 52.);
            let content = |ui: &mut Ui| {
                let direction = ui.input_mut(|i| {
                    if i.consume_key(Modifiers::NONE, Key::PageDown) {
                        -1.
                    } else if i.consume_key(Modifiers::NONE, Key::PageUp) {
                        1.
                    } else {
                        0.
                    }
                });
                if direction != 0. {
                    ui.scroll_with_delta(egui::vec2(0., direction * (available.y - 98.)));
                }
                if matches!(
                    section,
                    Section::Route | Section::Location | Section::Environment
                ) && let Some(record) = &b.selected_record
                {
                    ui.label(format!("Selected record at opening · {record}"));
                }
                match section {
                    Section::Commander => commander(ui, gs),
                    Section::Session | Section::Holdings => {
                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .selectable_label(section == Section::Session, "Session finances")
                                .clicked()
                            {
                                next = Section::Session;
                            }
                            if ui
                                .selectable_label(section == Section::Holdings, "Holdings")
                                .clicked()
                            {
                                next = Section::Holdings;
                            }
                            shortcuts(ui, &[Page::Statistics], &mut destination);
                        });
                        if section == Section::Holdings {
                            holdings(ui, gs, hidden_depots);
                        } else {
                            session(ui, gs);
                            anchor(ui, Section::Session, target);
                            detail(ui, icon::TIMER, "Session balance observations", |ui| {
                                let samples = balance_samples(gs);
                                if samples.is_empty() {
                                    meta(ui, "No balance observations recorded in this session.");
                                }
                                for (at, n) in samples {
                                    ui.label(format!("{}   {}", facts::stamp(at), credits(n)));
                                }
                            });
                        }
                    }
                    Section::Ship => {
                        ui.horizontal_wrapped(|ui| {
                            if link(ui, "Fleet & inventory").clicked() {
                                destination = Some(Action::Open(Page::Fleet));
                            }
                            shortcuts(ui, &[Page::Engineering], &mut destination);
                        });
                        monitor::inspect(ui, gs, source, media);
                    }
                    Section::Location | Section::System | Section::Environment => {
                        shortcuts(
                            ui,
                            &[Page::Exploration, Page::Exobiology, Page::Bgs, Page::Market],
                            &mut destination,
                        );
                        if section == Section::Environment {
                            for row in &env {
                                ui.label(row);
                            }
                        }
                        let mut open = None;
                        location(ui, gs, media, target, &mut open);
                        if let Some(page) = open {
                            destination = Some(Action::Open(page));
                        }
                        survey(ui, gs, true);
                        facts::records(ui, gs, &mut b.selected_record);
                    }
                    Section::Route => {
                        shortcuts(ui, &[Page::Navigation, Page::GalaxyMap], &mut destination);
                        if !live {
                            ui.label("Retained route · journal not live");
                        }
                        navigation(ui, gs, planned, advice.as_ref(), mission.as_ref());
                        ui.separator();
                        facts::route(gs, planned, source, Some((ui, &mut b.selected_record)));
                    }
                    Section::Objective => {
                        objective_card(ui, gs, panel, &mut destination);
                        if let Some(m) = mission.as_ref() {
                            use crate::presentation::StepState;
                            ui.strong(if m.historical {
                                "Mission history"
                            } else {
                                "Accepted plan"
                            });
                            for text in &m.progress {
                                ui.label(text);
                            }
                            for step in &m.timeline {
                                let phase = match step.state {
                                    StepState::Completed => "Done",
                                    StepState::Current => "Next",
                                    StepState::Blocked => "Blocked",
                                    StepState::Pending => "Pending",
                                };
                                ui.label(format!("{phase} · {}", step.title));
                                for text in &step.evidence {
                                    meta(ui, text);
                                }
                            }
                            for row in &m.reward_rows {
                                ui.label(format!("{} · {} · {}", row.label, row.value, row.basis));
                            }
                        }
                        if !options.is_empty() {
                            ui.strong("Proposed options · review in Objectives before accepting");
                            for value in options {
                                ui.label(value);
                            }
                        }
                        contract(ui, gs, &mut destination);
                    }
                    Section::ActivityView | Section::Current => {
                        if let Some((a, rows)) = &b.inspection {
                            ui.strong(format!("{} · recorded at opening", a.title()));
                            shortcuts(ui, &[a.page(), Page::Logbook], &mut destination);
                            for row in rows {
                                ui.label(row);
                            }
                            if *a == Survey {
                                survey(ui, gs, true);
                            }
                        }
                        ui.separator();
                        ui.strong("Recent activity · journal");
                        if gs.feed.is_empty() {
                            ui.label("No recent events");
                        }
                        for e in gs.feed.iter().rev().take(40) {
                            ui.label(format!("{}   {}   {}", facts::stamp(e.ts), e.event, e.text));
                        }
                    }
                    Section::Watch => {
                        ui.heading("Operational Watch");
                        ui.label(&status);
                        ui.label(format!("Journal · {}", facts::stamp(gs.last_event)));
                        if alerts.is_empty() {
                            ui.label("No reported conditions. Coverage is limited to available observations.");
                        }
                        for notice in &alerts {
                            ui.separator();
                            ui.strong(format!("{} · {}", notice.severity, notice.text));
                            ui.label(notice.response);
                            ui.horizontal_wrapped(|ui| {
                                if b.acknowledged.contains(&notice.text) {
                                    ui.label("Acknowledged · unresolved");
                                } else if ui.button("Acknowledge").clicked() {
                                    b.acknowledged.push(notice.text);
                                }
                                if link(ui, notice.page.label()).clicked() {
                                    destination = Some(Action::Open(notice.page));
                                }
                            });
                        }
                    }
                    Section::Connections => {
                        ui.heading("Game and services");
                        ui.label(format!(
                            "Journal · {} · last event {}",
                            if live {
                                "Live"
                            } else if crate::launch::isolated() {
                                "Replay"
                            } else {
                                "Offline"
                            },
                            facts::stamp(gs.last_event)
                        ));
                        ui.label(format!(
                            "Telemetry · {} · {status}",
                            if observed { "Current" } else { "Unverified" }
                        ));
                        ui.label(format!(
                            "EDDN feed · {}",
                            connections.feed.as_deref().unwrap_or("No feed report")
                        ));
                        ui.label(format!(
                            "Sharing · {}",
                            if connections.sync {
                                "Services enabled · check individual permissions and failures"
                            } else {
                                "No enabled service reported"
                            }
                        ));
                        ui.label(format!("Spansh · on request · {}", connections.request));
                        ui.label(format!(
                            "Ask provider · {} · authorization and limits apply per request",
                            if connections.ai {
                                "configured"
                            } else {
                                "not ready"
                            }
                        ));
                        ui.label("Frontier · check authorization and synchronization results in Accounts & sync");
                        if crate::launch::local_only() {
                            ui.label("Local only · external requests disabled");
                        }
                        shortcuts(
                            ui,
                            &[
                                Page::Accounts,
                                Page::Navigation,
                                Page::Market,
                                Page::Ask,
                                Page::Settings,
                            ],
                            &mut destination,
                        );
                    }
                    Section::Display => preferences(ui, p, b),
                    Section::Help => glossary(ui, b, &mut destination),
                    Section::Voice => {
                        ui.strong("Voice options");
                        ui.label("Microphone dictation is unavailable. Use the keyboard to ask a question.");
                        ui.label(if connections.voice {
                            "Spoken alerts enabled in settings"
                        } else {
                            "Spoken alerts disabled in settings"
                        });
                        shortcuts(ui, &[Page::Settings], &mut destination);
                    }
                }
            };
            area.show(ui, content);
        };
        let popup = dialog.show(ui.ctx(), draw_details);
        selected = Some(next);
        if close || popup.should_close() || destination.is_some() {
            b.expanded = false;
            selected = None;
            b.inspection = None;
            b.selected_record = None;
            b.previous = None;
            if destination.is_some() {
                ui.data_mut(|d| d.remove::<Option<egui::Id>>(opener));
            }
            ui.ctx().request_repaint();
        }
    }
    ui.data_mut(|d| {
        if let Some(section) = selected {
            d.insert_temp(id, section);
        } else {
            d.remove::<Section>(id);
        }
    });
    destination
}

#[cfg(test)]
pub(super) fn geometry(bounds: Rect, draft: f32) -> Vec<Rect> {
    let plan = layout(bounds, draft, false, Docked, true, 180., 180.);
    let mut rects = vec![plan.watch];
    rects.extend(plan.tiles.into_iter().map(|(_, r)| r));
    rects.push(plan.ask);
    rects
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interaction::Screen;
    use crate::settings::Settings;
    #[test]
    fn dashboard_preferences_reopen() {
        let original = Settings::default();
        let mut settings = original.clone();
        settings.dashboard = Preferences {
            pin: Some(Trade),
            locked: Some(Combat),
            favorites: vec![Page::Ask, Page::Accounts],
            about_pinned: true,
            hints: true,
            contrast: true,
        };
        // Verify the persisted bytes in a fresh process without egui memory.
        const REOPEN: &str = "PRAETORIUM_R12_TEST_REOPEN";
        if let Some(dir) = std::env::var_os(REOPEN) {
            let (loaded, issue) = Settings::load(std::path::Path::new(&dir));
            assert!(issue.is_none());
            assert_eq!(loaded.dashboard, settings.dashboard);
            return;
        }
        let dir =
            std::env::temp_dir().join(format!("praetorium-r12-display-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        settings.save(&dir).unwrap();
        let reopened = std::process::Command::new(std::env::current_exe().unwrap())
            .arg("dashboard_preferences_reopen")
            .env(REOPEN, &dir)
            .output()
            .unwrap();
        assert!(
            reopened.status.success(),
            "{}",
            String::from_utf8_lossy(&reopened.stdout)
        );
        let old: Settings = serde_json::from_str(r#"{"tts_enabled":false}"#).unwrap();
        assert_eq!(old.dashboard, original.dashboard);
        let broken: Settings =
            serde_json::from_str(r#"{"dashboard":{"pin":"future"},"tts_enabled":false}"#).unwrap();
        assert_eq!(broken.dashboard, original.dashboard);
        assert!(!broken.tts_enabled);
        std::fs::remove_file(dir.join("settings.json")).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn dashboard_workspaces_and_all_layouts() {
        let pages: Vec<_> = Page::GROUPS
            .iter()
            .flat_map(|(_, group)| group.iter().copied())
            .collect();
        assert_eq!(pages.len(), 22);
        for (i, p) in pages.iter().enumerate() {
            assert!(
                !pages[..i]
                    .iter()
                    .any(|q| p.label() == q.label() || p.icon() == q.icon())
            );
            assert_eq!(
                serde_json::from_str::<Page>(&serde_json::to_string(p).unwrap()).unwrap(),
                *p
            );
        }
        for mode in Activity::ALL {
            for (w, h) in [
                (1590., 960.),
                (1135., 780.),
                (974., 680.),
                (920., 534.),
                (705., 409.),
                (548., 390.),
            ] {
                let bounds = Rect::from_min_size(egui::pos2(20., 50.), egui::vec2(w, h));
                for (thread, draft) in [(false, 56.), (true, 130.)] {
                    let p = layout(bounds, draft, thread, mode, mode != Degraded, 210., 220.);
                    let mut all = vec![p.watch, p.ask];
                    assert_eq!(p.watch.top(), bounds.top());
                    assert_eq!(p.ask.bottom(), bounds.bottom());
                    all.extend(p.thread);
                    all.extend(p.tiles.iter().map(|(_, r)| *r));
                    for (i, r) in all.iter().enumerate() {
                        assert!(
                            bounds.contains_rect(*r)
                                && r.is_positive()
                                && !all[..i].iter().any(|o| o.intersects(*r)),
                            "{mode:?} {all:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn dashboard_native_variants_and_multiline() {
        let mut screen = Screen::new(910., 508.);
        let media = Catalogue::load(&screen.ctx);
        let mut gs = GameState::default();
        gs.location.system = "Test system".into();
        gs.fleet.current_ship_id = Some(8);
        gs.fleet
            .ships
            .insert(8, nexus_model::fleet::Ship::new(8, "krait_light"));
        let mut svc = crate::assistant::AssistantService::default();
        let mut draft = String::from("First\nSecond\nThird");
        for mode in Activity::ALL {
            let mut prefs = Preferences {
                locked: Some(mode),
                pin: Some(mode),
                ..Default::default()
            };
            let mut board = Board {
                thread: mode == Combat,
                ..Default::default()
            };
            for (width, height) in [(1200., 705.), (955., 610.), (910., 508.)] {
                screen.size = egui::vec2(width, height);
                screen.settle(|ui| {
                    let mut st = nexus_journal::companion::Status {
                        timestamp: Timestamp::now(),
                        ..Default::default()
                    };
                    if mode == Combat {
                        st.flags |= nexus_journal::companion::flags::IS_IN_DANGER;
                    }
                    let source = Source::Reading {
                        data: std::sync::Arc::new(st),
                        received: Timestamp::now(),
                        process: Some(true),
                        retained: None,
                    };
                    let _ = render(
                        ui,
                        DashboardData {
                            gs: &gs,
                            hidden_depots: &[],
                            memory: None,
                            live: true,
                            media: &media,
                            planned: None,
                        },
                        &mut draft,
                        Context {
                            access: Access::Loading,
                            guidance: None,
                            source,
                        },
                        &mut board,
                        &mut prefs,
                        &mut svc,
                        &[],
                        Connections::default(),
                    );
                });
                screen.whole("Watch");
                screen.whole("Active ship");
                screen.rect("Third");
                if mode == Combat {
                    screen.whole("Danger");
                    screen.whole("Full Ask");
                    screen.whole("Hull");
                }
                assert_eq!(board.layout, Some(mode));
            }
        }
    }

    #[test]
    fn dashboard_warning_while_inspecting() {
        let mut screen = Screen::new(915., 525.);
        let gs = GameState::default();
        let media = Catalogue::load(&screen.ctx);
        let mut board = Board {
            thread: true,
            ..Default::default()
        };
        let mut prefs = Preferences {
            pin: Some(Trade),
            locked: Some(Survey),
            ..Default::default()
        };
        let mut draft = String::from("First\nSecond\nThird");
        let mut service = crate::assistant::AssistantService::default();
        let alarm = std::cell::Cell::new(false);
        let mut draw = |ui: &mut Ui| {
            let mut st = nexus_journal::companion::Status {
                timestamp: Timestamp::now(),
                ..Default::default()
            };
            if alarm.get() {
                st.flags |= nexus_journal::companion::flags::LOW_FUEL;
            }
            let source = Source::Reading {
                data: std::sync::Arc::new(st),
                received: Timestamp::now(),
                process: Some(true),
                retained: None,
            };
            render(
                ui,
                DashboardData {
                    gs: &gs,
                    hidden_depots: &[],
                    memory: None,
                    live: true,
                    media: &media,
                    planned: None,
                },
                &mut draft,
                Context {
                    access: Access::Loading,
                    guidance: None,
                    source,
                },
                &mut board,
                &mut prefs,
                &mut service,
                &[],
                Connections::default(),
            );
        };
        screen.settle(&mut draw);
        screen.click("Demand", &mut draw);
        alarm.set(true);
        screen.settle(&mut draw);
        screen.whole("Watch · Immediate · Low fuel");
        screen.click("Watch · Immediate · Low fuel", &mut draw);
        screen.click("Acknowledge", &mut draw);
        screen.whole("Acknowledged · unresolved");
        screen.click("Back to details", &mut draw);
        screen.whole("Demand · recorded at opening");
        screen.key(Key::Escape, &mut draw);
        assert_eq!(draft, "First\nSecond\nThird");
        assert_eq!(prefs.pin, Some(Trade));
        assert_eq!(board.layout, Some(Survey));
    }
}

#[cfg(debug_assertions)]
impl Board {
    pub(crate) fn preview_thread(&mut self) {
        self.thread = true;
    }
}
