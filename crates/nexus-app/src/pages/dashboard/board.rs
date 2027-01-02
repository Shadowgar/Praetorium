pub(super) mod watch;
use super::super::Page;
use super::*;
use Activity::*;
use egui::{Key, Modifiers, Rect};
use facts::Activity;
use crate::theme::bold;
use records::{instruments, environment, objective as goal, route, system};

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub(crate) struct Preferences {
    pub favorites: Vec<Page>,
    pub about_pinned: bool,
    pub contrast: bool,
    hints: bool,
    locked: Option<Activity>,
    #[serde(skip_serializing_if = "Option::is_none")]
    placement: Option<Placement>,
    pin: Option<Activity>,
}

#[derive(Default)]
pub(crate) struct Board {
    pub general: bool,
    pub(crate) pending_review: bool,
    // Frame-local edit of the shell's appearance preference.
    pub sidebar_collapsed: Option<bool>,
    pub reset_navigation_groups: bool,
    managing_favorites: bool,
    thread: bool,
    voice_tab: usize,
    layout: Option<Activity>,
    last_fit: Option<Placement>,
    #[cfg(test)]
    rendered: Vec<(Section, Rect)>,
    query: String,
    focus_search: bool,
    help_return: Option<Section>,
    jump_identity: Option<egui::Id>,
    watch_scope: Option<egui::Id>,
    debt_identity: [Option<egui::Id>; 2],
    legal_identity: Option<egui::Id>,
    blocked_identity: Option<egui::Id>,
    sale_identity: Option<egui::Id>,
    failure_identity: Option<egui::Id>,
    acknowledged: Vec<&'static str>,
    activity_row: usize,
    ship_tab: usize,
    ship_row: usize,
    watch_tab: usize,
    watch_key: Option<&'static str>,
    #[cfg(debug_assertions)]
    watch_preview: bool,
    inspection: Option<instruments::Instrument>,
    previous: Option<Section>,
    expanded: bool,
    system: system::Selection,
    route: route::Selection,
    pub(super) goal: goal::Selection,
    retained: Option<instruments::Instrument>,
}
#[derive(Default)]
pub(crate) struct Connections {
    pub catalog: Option<nexus_galaxy::GalaxyDb>,
    pub station: Option<crate::station::Brief>,
    pub buyers: Vec<crate::finder::Buyer>,
    pub colors: Option<crate::app::shell::foundation::Colors>,
    pub balance: Option<crate::objectives::assessment::BalanceEvidence>,
    pub process: Option<bool>,
    pub route: Option<crate::core::SnapshotStatus>,
    pub frontier: &'static str,
    pub verified: bool,
    pub uploads: [&'static str; 4],
    pub totals: String,
    pub request: &'static str,
    pub failed_request: Option<u64>,
    pub itinerary_issue: Option<&'static str>,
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
fn reconcile_watch(b: &mut Board, gs: &GameState, blocked: Option<egui::Id>, failed_request: Option<u64>) {
    let scope = egui::Id::new((
        &gs.cmdr.fid, &gs.cmdr.name, gs.session.start.0, gs.fleet.current_ship_id,
    ));
    if b.watch_scope != Some(scope) {
        b.acknowledged.clear();
        b.watch_key = None;
        b.watch_scope = Some(scope);
    }
    let mut debts = [None; 2];
    for debt in &gs.liabilities {
        let key = &mut debts[usize::from(debt.bounty)];
        *key = Some(egui::Id::new((*key, debt.at.0, &debt.faction, &debt.offense,
            &debt.location, debt.incurred, debt.remaining)));
    }
    for (i, title) in ["Outstanding fine", "Outstanding bounty"].into_iter().enumerate() {
        if b.debt_identity[i] != debts[i] {
            b.acknowledged.retain(|name| *name != title);
        }
    }
    b.debt_identity = debts;
    let sale = gs.location.station.as_ref().and_then(|station| {
        let docked_at = crate::station::station_time(gs, station)?;
        Some(egui::Id::new((gs.location.system_address, station.market_id, &station.name,
            docked_at.0, gs.exploration.unsold_value())))
    });
    for (key, previous, current) in [
        ("Mission blocked", &mut b.blocked_identity, blocked),
        ("Route request failed", &mut b.failure_identity, failed_request.map(egui::Id::new)),
        ("Cartography held", &mut b.sale_identity, sale),
    ] {
        if *previous != current {
            b.acknowledged.retain(|name| *name != key);
            *previous = current;
        }
    }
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
    for (bounty, title) in [(false, "Outstanding fine"), (true, "Outstanding bounty")] {
        if gs.liabilities.iter().any(|debt| debt.bounty == bounty) {
            add("Immediate", title, "Check Transactions and the issuing faction’s authority contact before docking.", Page::Logbook);
        }
    }
    if monitor::observed_status(source).and_then(|s| s.legal_state.as_deref())
        .is_some_and(|s| matches!(s.to_ascii_lowercase().as_str(), "wanted" | "hostile" | "illicitcargo" | "speeding" | "reckless")) {
        add("Immediate", "Check legal status", "Review the cockpit legal state and local restrictions.", Page::Logbook);
    }
    if gs.neutron_warning().is_some() {
        add("Immediate", if live { "Neutron star ahead" } else { "Recorded neutron transit" },
            "Check the jump destination and approach in Navigation.", Page::Navigation);
    }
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
    let quiet_snapshot = matches!(source, Source::Reading {
        retained: Some("No recent update"), process: Some(true), ..
    });
    if !live || (!verified && !quiet_snapshot) {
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
    if let Some(issue) = links.itinerary_issue {
        add("Before action", issue, "Check the local itinerary notice in Navigation before continuing.", Page::Navigation);
    }
    if links.failed_request.is_some() {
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
    if gs.location.station.as_ref()
        .is_some_and(|st| crate::station::station_time(gs, st).is_some() && st.has_service("exploration"))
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
pub(super) enum Level {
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
fn split(r: Rect, frac: f32, horizontal: bool, gap: f32) -> (Rect, Rect) {
    let mut a = r;
    let mut b = r;
    let axis = if horizontal { 0 } else { 1 };
    a.max[axis] = r.min[axis] + ((r.size()[axis] - gap) * frac).round();
    b.min[axis] = a.max[axis] + gap;
    (a, b)
}
fn watch_bounds(bounds: Rect, tight: bool) -> Rect {
    let mut watch = bounds;
    let session = bounds.width() >= 900. && bounds.height() >= 617.;
    watch.max.y = watch.top() + if !session { 36. } else if tight { 84. } else { 92. };
    watch
}

fn layout(
    bounds: Rect,
    draft: f32,
    thread: bool,
    mode: Activity,
    environment: bool,
    goal: f32,
    system: f32,
    tight: bool,
    compact_order: bool,
) -> LayoutPlan {
    let watch = watch_bounds(bounds, tight);
    let mut ask = bounds;
    ask.min.y = ask.bottom() - draft.min((bounds.height() * 0.30).max(56.));
    let body = Rect::from_min_max(
        egui::pos2(bounds.left(), watch.bottom() + 7.),
        egui::pos2(bounds.right(), ask.top() - 9.),
    );
    use Section::*;
    let mut tiles = Vec::new();
    // R11 columns in reading order. The measured system and goal share surplus
    // with the main instrument; compact layouts retain the same detail openers.
    let gap = if tight { 6. } else { 8. };
    let row_gap = if tight && thread { 5. } else { gap };
    let environment = environment && body.height() >= 340. && body.width() >= 725.;
    let mut column = |r: Rect, order: &[Section]| {
        let mut rest = r;
        for (i, &section) in order.iter().enumerate() {
            let remaining = order.len() - i;
            let tile = if remaining == 1 {
                rest
            } else {
                let desired = match section {
                    Location => system.min(if thread { 195. } else { 225. }),
                    Objective => goal,
                    Route => if mode == Travel { 323. } else { 185. },
                    Environment => 161.,
                    Ship => if remaining == 3 { 255. } else { 373. },
                    ActivityView if mode == Trade && remaining == 2 && order[i+1] == Objective =>
                        (rest.height() - 94. - row_gap).max(170.),
                    ActivityView => (rest.height() - if order[i+1] == Objective { goal.max(243.) + row_gap } else { 161. + row_gap }).max(170.),
                    _ => unreachable!(),
                };
                let (lo,hi) = match (section, remaining) {
                    (Ship, 3) => (0.38,0.54),
                    (_, 4) => (0.21,0.27),
                    (_, 3) => (0.26,0.40),
                    (Environment, _) => (0.27,0.43),
                    (ActivityView, 2) if mode == Trade => (0.46,0.88),
                    (ActivityView, _) => (0.46,0.76),
                    (Objective, _) if goal <= 162. => (0.20,0.42),
                    (Route, _) if mode == Travel => (0.44,0.62),
                    (Location, _) if mode != Travel => (0.39,0.62),
                    _ => (0.32,0.58),
                };
                let (head,tail) = split(rest,(desired/(rest.height()-row_gap).max(1.)).clamp(lo,hi),false,row_gap);
                rest = tail;
                head
            };
            tiles.push((section, tile));
        }
    };
    let thread = if body.width() < 795. {
        let (work, chat) = if thread {
            let (work, chat) = split(body, 0.63, true,gap);
            (work, Some(chat))
        } else { (body, None) };
        let (left,right) = split(work,0.46,true,gap);
        column(left,&[Location,Ship]);
        if environment { column(right,&[Route,Environment,Objective,ActivityView]); }
        else { column(right,&[Route,Objective,ActivityView]); }
        chat
    } else {
        // CSS fr tracks divide the space left after both gutters.
        let (middle, end) = if thread && tight {
            (1.48, 1.)
        } else if mode == Combat && !thread {
            (1.42, 1.18)
        } else if tight {
            (1.43, 1.03)
        } else {
            (1.55, 1.05)
        };
        let unit = (body.width() - 2. * gap) / (1. + middle + end);
        let (left, rest) = split(body, unit / (body.width() - gap), true, gap);
        let (center,right) = split(rest, middle / (middle + end), true, gap);
        if thread {
            column(left,&[Location,Objective,Route]);
            if environment {column(right,&[Ship,Environment,ActivityView]);}
            else {column(right,&[Ship,ActivityView]);}
            Some(center)
        } else {
            match mode {
                Travel => {
                    column(left,&[Location,Objective]);
                    column(center,&[Route,ActivityView]);
                    if environment {column(right,&[Ship,Environment]);} else {column(right,&[Ship]);}
                }
                Combat => {
                    if environment {column(left,&[Location,Route,Environment]);} else {column(left,&[Location,Route]);}
                    column(center,&[Ship]);
                    column(right,&[Objective,ActivityView]);
                }
                Docked | Redemption | Mining | Degraded if compact_order => {
                    if environment {column(left,&[Location,Route,Environment]);} else {column(left,&[Location,Route]);}
                    column(center,&[ActivityView]);
                    column(right,&[Objective,Ship]);
                }
                Survey if compact_order => {
                    column(left,&[Location,Route]);
                    if environment {column(center,&[ActivityView,Environment]);} else {column(center,&[ActivityView]);}
                    column(right,&[Objective,Ship]);
                }
                Survey | Sampling | Trade | Mining => {
                    column(left,&[Location,Route]);
                    column(center,&[ActivityView,Objective]);
                    if environment {column(right,&[Environment,Ship]);} else {column(right,&[Ship]);}
                }
                Docked | Redemption | Degraded => {
                    if !environment {column(left,&[Location,Route]);}
                    else if mode == Docked {column(left,&[Location,Environment,Route]);}
                    else {column(left,&[Location,Route,Environment]);}
                    if mode == Redemption {column(center,&[ActivityView,Objective]);}
                    else {column(center,&[Objective,ActivityView]);}
                    column(right,&[Ship]);
                }
            }
            None
        }
    };
    LayoutPlan {
        watch,
        ask,
        thread,
        tiles,
    }
}

// The responsive solver takes logical measurements, never a persisted viewport
// or a copy of commander data. Both adaptive and locked boards use the same fit.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
struct Placement {
    mode: Activity,
    environment: bool,
    compact_order: bool,
    goal: f32,
    system: f32,
    activity: f32,
    route: f32,
    status: bool,
}

impl LayoutPlan {
    // Only use free space below the market/mission pair. Short boards keep
    // the compact summary. Never displace the market, watch or composer.
    fn trade_decision(&mut self) {
        for pair in self.tiles.windows(2) {
            let [(Section::ActivityView, market), (Section::Objective, card)] = pair else { continue };
            if market.left() != card.left() || market.bottom() >= card.top() { continue; }
            let height = (self.ask.top() - 9. - card.top()).min(244.).min(market.height() - 1.);
            if height >= 210. && height > card.height() {
                let mut expanded = *card;
                expanded.set_height(height);
                if self.tiles.iter().all(|(s, r)| *s == Section::Objective || !expanded.intersects(*r))
                    && let Some((_, rect)) = self.tiles.iter_mut().find(|(s, _)| *s == Section::Objective)
                {
                    *rect = expanded;
                }
            }
            break;
        }
    }
}

impl Placement {
    fn valid_for(self, mode: Activity) -> bool {
        self.mode == mode && [self.goal, self.system, self.activity, self.route]
            .into_iter().all(|n| (1.0..=10000.0).contains(&n))
    }

    fn compose(self, bounds: Rect, draft: f32, thread: bool, tight: bool) -> LayoutPlan {
        let mut plan = layout(bounds, draft, thread, self.mode, self.environment,
            self.goal, self.system, tight, self.compact_order);
        let lower_edge = plan.ask.top() - 9.;
        for i in 0..plan.tiles.len() {
            let (section, rect) = plan.tiles[i];
            let last = rect.bottom() >= lower_edge - 1.;
            let limit = match section {
                Section::ActivityView if last && self.mode == Travel => continue,
                Section::ActivityView
                    if self.mode == Trade
                        && plan.tiles.get(i + 1).is_some_and(|(next, r)| {
                            *next == Section::Objective && r.left() == rect.left()
                        }) =>
                {
                    self.activity.max(265.)
                }
                Section::ActivityView => self.activity,
                Section::Route => self.route,
                Section::Environment if last && self.mode == Travel => continue,
                Section::Environment if last => 168.,
                Section::Ship if last && self.mode == Combat => 549.,
                Section::Ship if last && !self.status => 425.,
                Section::Ship if last => 563.,
                Section::Ship if self.mode == Docked => 373.,
                Section::Objective if last && self.mode == Travel => continue,
                Section::Objective
                    if last
                        && self.mode == Trade
                        && i > 0
                        && plan.tiles[i - 1].0 == Section::ActivityView =>
                {
                    94.
                }
                Section::Objective if last => self.goal.max(162.),
                _ => continue,
            };
            if rect.height() <= limit { continue; }
            if !last {
                // Pass surplus to the adjacent record without moving Watch or Ask.
                let Some((_, next)) = plan.tiles.get_mut(i+1) else { continue };
                if next.left() != rect.left() { continue; }
                next.min.y -= rect.height() - limit;
            }
            plan.tiles[i].1.set_height(limit);
        }
        plan
    }
}

fn hint(ui: &mut Ui, hints: bool, mode: Activity) {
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

impl Board {
    fn open_guide(&mut self, topic: Option<Activity>, from: Option<Section>) {
        self.query = match topic {
            Some(Travel) => "FSD",
            Some(Survey) => "DSS",
            Some(Sampling) => "Samples",
            Some(Mining) => "Refinery",
            Some(Trade) => "Demand",
            Some(Combat) => "Shields",
            Some(Redemption) => "Redemption",
            Some(Docked) => "Objective",
            Some(Degraded) => "Retained",
            None => "",
        }.into();
        self.focus_search = true;
        self.help_return = from;
    }

    fn reset_display(&mut self, p: &mut Preferences) {
        *p = Preferences::default();
        self.last_fit = None;
        self.retained = None;
        self.sidebar_collapsed = None;
        self.reset_navigation_groups = true;
        self.managing_favorites = false;
    }
}

fn preferences(ui: &mut Ui, p: &mut Preferences, b: &mut Board, next: &mut Section, mode: Activity) {
    ui.spacing_mut().item_spacing = egui::vec2(12., 8.);
    let mut reveal_favorites = false;
    let wide = ui.available_width() >= 660.;
    ui.columns(if wide { 2 } else { 1 }, |columns| {
        columns[0].group(|ui| {
            ui.set_width(ui.available_width());
            if wide && ui.ctx().content_rect().height() >= 680. { ui.set_min_height(174.); }
            ui.strong("PERSONALIZATION");
            let mut collapsed = b.sidebar_collapsed.unwrap_or_default();
            if ui.checkbox(&mut collapsed, "Collapsed sidebar").changed() {
                b.sidebar_collapsed = Some(collapsed);
            }
            ui.checkbox(&mut p.hints, "Show contextual beginner help");
            ui.checkbox(&mut p.contrast, "Enhanced contrast");
            ui.horizontal_wrapped(|ui| {
                let label = ui.label("Activity view");
                egui::ComboBox::from_id_salt("activity-view").width(165.)
                .selected_text(p.pin.map_or("Follow current activity", Activity::label))
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut p.pin, None, "Follow current activity");
                    for a in Activity::ALL {
                        ui.selectable_value(&mut p.pin, Some(a), a.label());
                    }
                }).response.labelled_by(label.id);
            });
            ui.label("Pin keeps the activity view. Watch and ship readings continue to update.");
        });
        columns[usize::from(wide)].group(|ui| {
            ui.set_width(ui.available_width());
            if wide && ui.ctx().content_rect().height() >= 680. { ui.set_min_height(174.); }
            ui.strong("LAYOUT & NAVIGATION");
            ui.label(match p.locked {
                Some(mode) => format!("Layout: {} · locked", mode.label()),
                None => "Layout: Automatic".to_owned(),
            });
            ui.label(format!("Saved workspace favorites: {}", p.favorites.len() + usize::from(p.about_pinned)));
            ui.horizontal_wrapped(|ui| {
                reveal_favorites = ui.toggle_value(&mut b.managing_favorites, "Manage favorites").changed();
                if ui.button("Reset display preferences").clicked() {
                    b.reset_display(p);
                }
            });
            meta(
                ui,
                "Resets sidebar, favorites, layout, pin, contrast and help. Your data and account settings stay intact.",
            );
        });
    });
    ui.add_space(8.);
    ui.columns(if wide { 2 } else { 1 }, |columns| {
        columns[0].group(|ui| {
            ui.set_width(ui.available_width());
            if wide && ui.ctx().content_rect().height() >= 680. { ui.set_min_height(126.); }
            ui.strong("ACTIVITY TRANSITIONS");
            ui.label(format!("Current activity: {}", mode.label()));
            ui.label(if p.locked.is_some() {
                "Layout locked. Watch continues to show current warnings."
            } else if b.layout.is_some_and(|layout| layout != mode) {
                "Layout change pending. Close the detail to resume automatic layout."
            } else {
                "No layout change pending."
            });
            ui.label("While you inspect details, the layout stays in place. Immediate warnings remain accessible.");
        });
        columns[usize::from(wide)].group(|ui| {
            ui.set_width(ui.available_width());
            if wide && ui.ctx().content_rect().height() >= 680. { ui.set_min_height(126.); }
            ui.strong("KEYBOARD AND ACCESSIBILITY");
            ui.label("Ctrl+K finds a workspace. Alt+D focuses Dashboard content. Alt+H opens terminology help.");
            ui.label("Use Tab and Shift+Tab to move between controls. Escape closes the current detail.");
            ui.horizontal(|ui| {
                if ui.button("Open terminology guide").clicked() {
                    b.open_guide(None, Some(Section::Display));
                    *next = Section::Help;
                }
            });
        });
    });
    if b.managing_favorites {
        ui.add_space(8.);
        ui.group(|ui| {
            ui.set_width(ui.available_width());
            let header = ui.strong("Favorite workspaces");
            if reveal_favorites && header.rect.bottom() + 48. > ui.clip_rect().bottom() {
                header.scroll_to_me(Some(egui::Align::TOP));
            }
            ui.checkbox(&mut p.about_pinned, "Welcome / About");
            let count = (ui.available_width() / 200.).floor().clamp(1., 4.) as usize;
            ui.columns(count, |columns| {
                for (i, page) in Page::GROUPS.iter().flat_map(|(_, pages)| pages.iter().copied()).enumerate() {
                    let mut favorite = p.favorites.contains(&page);
                    if columns[i % count]
                        .checkbox(&mut favorite, format!("{}  {}", page.icon(), page.label()))
                        .on_hover_text(format!("Favorite · {}", page.label()))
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
        });
    }
}

fn guide_search(ui: &mut Ui, b: &mut Board) -> bool {
    ui.label(RichText::new("Commander terminology").font(bold(19.)));
    ui.add_space(4.);
    let shortcuts = |ui: &mut Ui| {
        ui.label("Ctrl+K   Find workspace     Alt+D   Dashboard content     Alt+H   Help     Esc   Close");
        ui.label("Enter sends a question. Shift+Enter adds a line. Page Up and Page Down move through details.");
    };
    if ui.available_height() < 360. {
        ui.collapsing("Keyboard shortcuts", shortcuts);
    } else {
        shortcuts(ui);
    }
    let mut cleared = false;
    let search = ui.horizontal(|ui| {
        ui.label(icon::MAGNIFYING_GLASS);
        let width = (ui.available_width() - 70.).max(1.);
        let response = ui.add(egui::TextEdit::singleline(&mut b.query).hint_text("Search terms").desired_width(width));
        if ui.add_enabled(!b.query.is_empty(), egui::Button::new("Clear")).clicked() {
            b.query.clear();
            cleared = true;
            response.request_focus();
        }
        response
    }).inner;
    if std::mem::take(&mut b.focus_search) { search.request_focus(); }
    search.ctx.accesskit_node_builder(search.id, |node| node.set_label("Search Dashboard terminology"));
    cleared || search.changed() || search.gained_focus()
}

#[cfg(test)]
fn glossary(ui: &mut Ui, b: &mut Board, destination: &mut Option<Action>) {
    guide_search(ui, b);
    guide_records(ui, b, destination, &mut Section::Help);
}

fn guide_records(ui: &mut Ui, b: &mut Board, destination: &mut Option<Action>, next: &mut Section) {
    let query = b.query.trim().to_lowercase();
    let terms = [
        (
            "Scoopable star",
            "A fuel scoop can gather fuel from O, B, A, F, G, K and M stars.",
            Page::Navigation,
        ),
        (
            "FSD / supercruise",
            "The frame shift drive enables supercruise and hyperspace. Mass lock can prevent a jump.",
            Page::Navigation,
        ),
        ("FSS / DSS", "The Full Spectrum System Scanner identifies bodies and signals. The Detailed Surface Scanner maps bodies with probes.", Page::Exploration),
        ("Security / allegiance", "Security describes local law enforcement. Allegiance describes political ties. Unknown security does not imply anarchy.", Page::Exploration),
        ("Neutron boost", "A stellar jet can extend FSD range temporarily. A route marker cannot confirm a successful boost.", Page::Navigation),
        ("Biological signals / genetic diversity", "Signals suggest life. Samples must match the species and meet its separation requirement.", Page::Exobiology),
        ("First footfall", "Landing on foot first differs from first biological discovery. A bonus estimate is unpaid until redemption.", Page::Exobiology),
        ("Rebuy / reserve", "Rebuy is the last recorded insurance amount. A projected fit uses a catalogue estimate. Leave a reserve after purchases.", Page::Fleet),
        ("Journal / retained evidence", "A recorded loadout describes installed modules at the time of observation. Refresh it after outfitting.", Page::Logbook),
        ("Quarantined reports", "Inspect uncertain delivery in Accounts & sync. Local closure permanently discards the payload without sending it.", Page::Accounts),
        ("Purchase review / outfitting", "Review a proposed fitting in Fleet. A station listing is a lead. Only journal equipment evidence can confirm installation.", Page::Fleet),
        ("Workshop / blueprint", "Look up an engineer with Codex in Ask. Check invitation, access, rank and each grade’s materials before travelling.", Page::Engineering),
        ("Construction depot / supply", "Compare remaining demand with free cargo space and your rebuy reserve. Confirm the depot is still open before loading.", Page::Colonisation),
        ("Tritium / carrier jump", "The tank and cargo hold are separate. After a deposit refresh Carrier Management to check range.", Page::Carrier),
        ("Combat bonds / bounties", "A voucher is a claim. Review recorded redemptions before counting spending money.", Page::Combat),
        ("Net proceeds", "Subtract acquisition and other costs from sales. Check demand before valuing a full load.", Page::Market),
        ("Refinery / limpets", "A refinery processes fragments into commodities. Limpets are expendable drones. Check free cargo space.", Page::Mining),
        ("Silent running / heat", "Silent running changes heat dissipation and signature. Missing heat readings do not mean zero heat.", Page::Fleet),
        ("Objective / mission / next action", "An objective is the goal. A mission is an accepted plan. The next action is its immediate step. Comparing plans leaves the goal intact.", Page::Objectives),
        ("After mapping", "For a sampling mission, select the biological filter on the DSS map. Check landing conditions, then use the Artemis Genetic Sampler. For mapping alone, check eligible data at Universal Cartographics.", Page::Exploration),
        ("Credits per hour", "Divide net proceeds by total time including preparation, travel and sale. Estimates differ from receipts.", Page::Objectives),
        ("Layout lock", "Keeps panel positions as readings change. Unlock to follow the current activity again.", Page::Dashboard),
        ("Activity pin", "Keeps one activity in view. Current opens the active one. Watch, route and ship readings still update.", Page::Dashboard),
        ("Shields", "A shield switch reports whether shields are active. Remaining strength may be unknown.", Page::Fleet),
        ("Refined cargo", "Refined tonnage counts production. Cargo shows what is still aboard.", Page::Mining),
        ("Carrier staging", "Compare selling refined cargo here with moving it through a carrier. The comparison uses matching tonnage and excludes time already spent mining.", Page::Carrier),
        ("Depot reservations", "Select projects in delivery order. Each clean tonne aboard reduces one shopping list. Mission cargo and stolen goods stay out.", Page::Colonisation),
        ("Boxel sweep", "A boxel groups systems by galactic coordinates and mass code. A timed sweep skips known visits and scans. An unvisited system may already be discovered.", Page::Exobiology),
        ("What-if load", "Route estimates normally use free cargo space. A manual payload can model another ship. Check pad size and funds before buying.", Page::Market),
        ("Survey earnings", "Recorded payouts can include data gathered before login. Session rates include other activities. Unsold data remains at risk.", Page::Exploration),
        ("Redemption", "A sale records proceeds. Transfers can also change your balance.", Page::Logbook),
        ("Mission history", "A completed mission belongs to its recorded destination. An ongoing objective can remain active between missions.", Page::Objectives),
        ("Watch · acknowledged / resolved", "Acknowledgement records that you saw a condition. Urgent warnings remain visible until the condition clears.", Page::Dashboard),
        ("Demand", "The amount a buyer reported wanting at the time of a market observation. Check again before selling.", Page::Market),
        ("Power allocation", "SYS, ENG and WEP show how power is distributed. Capacitor charge is separate.", Page::Fleet),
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
    ];
    let matches: Vec<_> = terms.into_iter().filter(|(term, text, page)| {
        query.is_empty() || format!("{term} {text} {}", page.label()).to_lowercase().contains(&query)
    }).collect();
    if matches.is_empty() { ui.label("No matching term. Try a shorter search."); }
    let columns = if ui.available_width() >= 740. && matches.len() > 1 { 2 } else { 1 };
    for row in matches.chunks(columns) {
        ui.columns(columns, |cols| {
            for (col, &(term, text, page)) in cols.iter_mut().zip(row) {
                col.group(|ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(term).font(bold(13.)).color(pal::accent()));
                    ui.label(text);
                    if page != Page::Dashboard {
                        shortcuts(ui, &[page], destination);
                    } else if term.starts_with("Watch ·") {
                        if ui.button("Open Operational Watch").clicked() {
                            b.watch_key = None;
                            b.watch_tab = 0;
                            b.previous = Some(Section::Help);
                            *next = Section::Watch;
                        }
                    } else if ui.button("Open display preferences").clicked() {
                        *next = Section::Display;
                    }
                });
            }
        });
        ui.add_space(5.);
    }
}

fn watch_summary(alerts: &[Notice], primary: Option<&Notice>) -> (String, String) {
    let urgent_names = alerts.iter().filter(|a| a.severity == "Immediate")
        .map(|a| a.text).collect::<Vec<_>>().join(" · ");
    let headline = match primary {
        Some(a) if a.severity == "Immediate" => urgent_names.as_str(),
        Some(a) => a.text,
        None => "Review observations · No verified all-clear",
    };
    let label = primary.map_or_else(|| headline.to_owned(), |a| format!("{} · {headline}", a.severity));
    (headline.to_owned(), label)
}

impl Board {
    fn observations(&mut self, gs: &GameState, source: &Source, live: bool, connections: &Connections,
        current: Option<&MissionView>, objective: Option<crate::objectives::Id>) -> Vec<Notice> {
        let blocked = current.filter(|m| m.blocked).map(|m| egui::Id::new((
            objective, &m.destination, &m.status, &m.action, m.confirmed,
        )));
        reconcile_watch(self, gs, blocked, connections.failed_request);
        let legal = monitor::observed_status(source).and_then(|s| s.legal_state.as_ref())
            .map(|state| egui::Id::new((gs.location.system_address, state)));
        if self.legal_identity != legal {
            self.acknowledged.retain(|name| *name != "Check legal status");
            self.legal_identity = legal;
        }
        let alerts = queue(gs, source, live, connections, current);
        let jump = gs.neutron_warning().map(|(name, at)| egui::Id::new((
            &gs.cmdr.fid, &gs.cmdr.name, gs.session.start.0, name, at.0,
        )));
        if self.jump_identity != jump {
            self.acknowledged.retain(|s| !matches!(*s, "Neutron star ahead" | "Recorded neutron transit"));
            self.jump_identity = jump;
        }
        alerts
    }

    pub(crate) fn ask_records(&mut self, gs: &GameState, source: &Source, live: bool,
        links: &Connections, memory: Option<&crate::objectives::Memory>) -> [String; 2] {
        let objective = memory.and_then(|m| m.active);
        let current = objective.and_then(|id| memory?.current_mission(id));
        let alerts = watch::ordered(self.observations(gs, source, live, links, current.as_ref(), objective));
        self.acknowledged.retain(|name| alerts.iter().any(|a| a.text == *name));
        let visible = watch::visible(&alerts, &self.acknowledged);
        let (_, label) = watch_summary(&alerts, visible.first().copied());
        let replay = crate::launch::isolated() && !gs.game_closed && !gs.last_event.is_zero();
        let mode = facts::activity(gs, live || replay, &monitor::watch(source).0);
        [mode.label().to_owned(), label]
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
    proposal: Option<&std::sync::Arc<crate::objectives::plan::PlanProposal>>,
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
    // Only the objective inspector owns history. Activity, navigation and cash
    // instruments must never inherit a terminal plan from the latest record.
    let current = mission.as_ref().filter(|m| !m.historical);
    let proposal = proposal.filter(|p| objective.is_some_and(|o| o.status == GoalStatus::Running
        && p.objective_id() == o.id && p.goal() == &o.draft && current.is_none())
        && matches!(context.access, Access::Editable | Access::ReadOnly));
    let cached = proposal.and(context.guidance.as_ref());
    let pending = objective.filter(|o| o.status == GoalStatus::Running)
        .and_then(|o| memory?.pending_sale(o.id));
    let advice = objective.map(|o| {
        if let Some(action) = pending {
            Guidance { label: "Check redemption", action: action.into(), target: String::new(),
                reason: "Further opportunities require separate acceptance.".into() }
        } else { guidance(o, current, cached) }
    });
    #[cfg(debug_assertions)]
    let saved = memory.and_then(|m| context.access.record(m)).filter(|_| objective.is_none())
        .map(|o| guidance(o, None, None));
    let panel_advice = advice.as_ref();
    #[cfg(debug_assertions)]
    let panel_advice = panel_advice.or(saved.as_ref());
    let mut panel = goal::View::new(gs, memory, mission.as_ref(), panel_advice, proposal, live, context.access);
    panel.income = svc.income_recommendation(gs);
    b.goal.bind(&panel);
    #[cfg(debug_assertions)]
    if let Some(tab) = ui.data(|d| d.get_temp::<usize>(egui::Id::new("objective-preview"))) {
        b.goal.tab = tab;
    }
    let offers = panel.options();
    let activity_options = goal::activity_options(&offers);
    let options = activity_options.as_slice();
    // Interactive isolated review shares the screenshot driver's synthetic readings.
    // Keep real cockpit observations and the application model untouched.
    #[cfg(debug_assertions)]
    let context = if crate::launch::isolated() && gs.cmdr.name == "Mara Voss (Fixture)" && gs.cmdr.fid == "F2002A" {
        match std::env::var("PRAETORIUM_ACTIVITY_FIXTURE").as_deref() {
            Ok(tab @ ("dashboard-r4-ship" | "dashboard-r4-cruise" | "dashboard-r4-landed" | "dashboard-r4-srv" |
                      "dashboard-r4-warning" | "dashboard-r4-foot" | "dashboard-r4-stale")) =>
                watch::sample(preview(context, Some(tab), &mut String::new())),
            _ => context,
        }
    } else { context };
    let source = &context.source;
    let id = egui::Id::new("dashboard-details");
    let opener = id.with("opener");
    let mut selected = ui.data_mut(|d| d.get_temp::<Section>(id));
    #[cfg(debug_assertions)]
    if !gs.last_event.is_zero() && ui.data(|d| d.get_temp::<bool>(egui::Id::new("activity-preview")).unwrap_or(false)) {
        selected = Some(Section::ActivityView);
    }
    #[cfg(debug_assertions)]
    if crate::launch::isolated() && gs.cmdr.fid == "F2002A"
        && let Some(tab) = std::env::var("PRAETORIUM_SHIP_DETAIL").ok().and_then(|t| t.parse::<usize>().ok()).filter(|t| *t < 4)
    {
        selected = Some(Section::Ship);
        b.ship_tab = tab;
    }
    let was_closed = selected.is_none();
    let mut destination = None;
    if was_closed && ui.memory(|m| m.allows_interaction(ui.layer_id())) {
        if let Some(target) = ui.data_mut(|d| d.remove_temp::<Option<egui::Id>>(opener).flatten()) {
            ui.memory_mut(|m| m.request_focus(target));
        }
        if ui.input_mut(|i| i.consume_key(Modifiers::ALT, Key::H)) {
            b.open_guide(None, None);
            selected = Some(Section::Help);
        }
        if ui.input_mut(|i| i.consume_key(Modifiers::ALT, Key::D)) {
            let main = ui.id().with("Current system");
            ui.memory_mut(|m| m.request_focus(main));
        }
    }
    let alerts = b.observations(gs, source, live, &connections, current, objective.map(|o| o.id));
    #[cfg(debug_assertions)]
    let alerts = watch::preview(gs, alerts, b, &mut selected);
    let alerts = watch::ordered(alerts);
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
    panel.trade_summary = arrangement == Trade;
    panel.pending = b.pending_review && memory.is_some_and(|m|m.pending_plan.is_some());
    let sys = system::View::new(gs, live, crate::launch::isolated(), matches!(mode, Survey | Sampling));
    let colors = connections.colors.unwrap_or_else(||crate::app::shell::foundation::Colors::new(ui.ctx().theme(),Default::default(),p.contrast));
    let mut env = environment::View::new(gs, &sys, mode, live, replay, source);
    if let Some(stop) = &connections.station {
        env.accepted_stop(stop);
    }
    let mut bounds = ui.available_rect_before_wrap();
    bounds.max.y -= 8.;
    let measured = advice.as_ref().map_or(162., |g| {
        let galley = ui.painter().layout(
            format!("{} {}", g.action, g.reason),
            display(15.),
            pal::text(),
            (bounds.width() * 0.34).max(100.),
        );
        246. + galley.size().y.min(62.)
    });
    let draft = draft_height(ui, input, bounds.width());
    let viewport=ui.ctx().content_rect();
    let tight = viewport.width()>1100. && viewport.height() <= 850.;
    let watch_rect = watch_bounds(bounds, tight);
    ui.advance_cursor_after_rect(bounds);
    let visible = watch::visible(&alerts, &b.acknowledged);
    let primary = visible.first().copied();
    let (headline, label) = watch_summary(&alerts, primary);
    let tint = primary.map_or(colors.muted, |a| watch::tone(a, colors));
    let mut band = watch_rect;
    let roomy = band.height() > 60.;
    let mut controls = band;
    if roomy {
        band.min.y += if tight { 32. } else { 34. };
        controls.max.y = band.top() - 4.;
    }
    let mut strip = child(ui, controls);
    let urgent = primary.is_some_and(|a| a.severity == "Immediate");
    if !roomy {
        ui.painter().rect(band, 6, colors.panel, Stroke::new(1., tint), egui::StrokeKind::Inside);
    }
    let wide = watch_rect.width() >= 915.;
    strip.allocate_ui_with_layout(
        controls.size(),
        Layout::right_to_left(Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = 5.;
            ui.spacing_mut().button_padding = egui::vec2(6.,4.);
            ui.style_mut().override_font_id = Some(egui::FontId::proportional(11.));
            ui.visuals_mut().widgets.inactive.weak_bg_fill = colors.secondary;
            ui.add_space(6.);
            if ui
                .button(if wide { "Preferences" } else { "Prefs" })
                .on_hover_text("Display preferences, activity pin and favorites")
                .clicked()
            {
                selected = Some(Section::Display);
            }
            if ui
                .button("Help")
                .on_hover_text("Terminology · Alt+H")
                .clicked()
            {
                b.open_guide(None, None);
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
                p.placement = None;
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
                let label = if p.locked.is_some() && mode != arrangement {
                    format!("{} · {} layout", mode.label(), arrangement.label())
                } else if roomy { format!("{} layout", arrangement.label()) } else { mode.label().to_owned() };
                ui.label(RichText::new(label).strong().color(colors.muted));
            }
            if roomy {
                let slot = ui.available_rect_before_wrap();
                let row = child(ui,slot);
                let title = objective.map_or_else(|| panel.state().to_owned(),
                    |o| format!("{}   /   {}", o.draft.title, panel.state()));
                let label = mode.label().to_uppercase();
                let w = widgets::line_width(&row, &label, bold(11.)) + 16.;
                let badge = Rect::from_min_size(slot.min, egui::vec2(w.min(slot.width()), 21.));
                row.painter().rect(badge, 4, colors.selected, Stroke::new(1.,colors.rule), egui::StrokeKind::Inside);
                system::line_at(&row, badge.left_center()+egui::vec2(8.,0.), badge.width()-12., &label, bold(11.), colors.accent);
                system::line_at(&row, badge.right_center()+egui::vec2(8.,0.), slot.width()-w-8., &title, display(12.), colors.text);
                return;
            }
            let width = ui.available_width().max(1.);
            let symbol = match primary.map(|a| a.severity) {
                Some("Immediate" | "Before action") => icon::WARNING,
                Some("Opportunity") => icon::TARGET,
                _ => icon::INFO,
            };
            let full = format!("Watch · {}   {symbol}   {label}", watch::count(&visible, alerts.len()));
            let mut text = if widgets::line_width(ui, &full, display(12.)) + 32. <= width {
                full
            } else if urgent {
                format!("Watch · {label}")
            } else {
                format!("Watch   {symbol}   {headline}")
            };
            let wrap = (urgent || primary.is_none()) && widgets::line_width(ui, &text, display(12.)) + 20. > width;
            if wrap {
                let layout = ui.painter().layout(text.clone(), display(11.), tint, (width - 16.).max(1.));
                if layout.rows.len() > 2 {
                    text = if urgent {
                        let count = visible.iter().filter(|a| a.severity == "Immediate").count();
                        format!("Watch · {count} immediate")
                    } else {
                        "Watch · No verified all-clear".into()
                    };
                }
            }
            let button = egui::Button::new(RichText::new(text).font(display(if wrap { 11. } else { 12. })).color(tint))
                .frame(false);
            if wrap { ui.spacing_mut().button_padding.y = 0.; }
            let watch = ui.add_sized([width, 30.], if wrap { button.wrap() } else { button.truncate() });
            watch.ctx.accesskit_node_builder(watch.id, |node| node.set_label(format!("Watch · {label}")));
            if watch.on_hover_text(&label).clicked() {
                selected = Some(Section::Watch);
            }
        },
    );
    if roomy && let Some(key) = watch::strip(ui, band, colors, &visible, &alerts, &b.acknowledged) {
        b.watch_key = key;
        selected = Some(Section::Watch);
    }
    let commitment = current.map(|m| m.action.as_ref().map_or_else(|| m.status.clone(),
        |action| if m.trade && m.leg.is_some() {
            action.lines().next().unwrap_or(action).to_owned()
        } else { format!("{} / {action}", m.status) })).or_else(|| pending.map(str::to_owned));
    // Both the tile and Current must project the same active evidence. A pin
    // changes the tile only, including when coverage drops or a leg is pending.
    let activity_rows = |kind| {
        let docked = commitment.as_ref().filter(|_| kind == Docked && offers.is_empty()).map(std::slice::from_ref);
        let mut rows = facts::intelligence(gs, kind, docked.unwrap_or(options), source, &connections);
        if kind == Degraded {
            rows.push(format!("Frontier · {}", connections.frontier));
            rows.push(format!("NavRoute · {}", connections.route.map_or_else(|| "Not checked".into(), |r| format!("{r:?}"))));
            rows.push(format!("Feed · {}", connections.feed.as_deref().unwrap_or("No feed report")));
        }
        rows
    };
    let route = route::View::new(gs, planned, source, live, crate::launch::isolated(),
        matches!(mode, Survey | Sampling), connections.route).with_mission(current).with_catalog(connections.catalog.as_ref());
    b.route.bind(&route);
    let evaluations = if mode == Docked && offers.is_empty() {
        proposal.and_then(|p| p.mission.as_ref()).map(|m| m.candidate_records()).unwrap_or_default()
    } else { Vec::new() };
    let scope = if p.pin.is_some() {
        format!("Pinned {} · {}", shown.label(), panel.activity_scope())
    } else { panel.activity_scope() };
    // Pin the presentation only. Watch, ship, route and active mode still follow the live frame.
    if p.pin.is_none() { b.retained = None; }
    let instrument = if shown == mode {
        let view = instruments::Instrument::new(shown, panel.identity, scope, &activity_rows(shown),
            Some(gs), &offers, &evaluations, &warnings)
            .comparison(proposal.map(|p| p.as_ref()), &connections.buyers)
            .priority(commitment.as_deref());
        if p.pin.is_some() {
            b.retained = Some(view.retained(gs));
        }
        view
    } else if let Some(view) = b.retained.as_ref().filter(|view| view.mode == shown) {
        view.clone()
    } else {
        let mut activity = activity_rows(shown);
        activity.insert(0, format!("Pinned · records only · {}", facts::stamp(gs.last_event)));
        instruments::Instrument::new(shown, panel.identity, scope, &activity, None, &[], &[], &[])
    };
    let activity_id = ui.id().with("dashboard-activity");
    // Reuse sizing inputs only. Every card still reads this frame's evidence.
    let measured_fit = Placement {
        mode: arrangement,
        environment: env.visible(),
        compact_order: tight,
        goal: measured,
        system: sys.height(ui),
        activity: instrument.height() + if p.hints { 50. } else { 0. },
        route: route.summary_limit().min(337.),
        status: matches!(source, Source::Reading { .. }) || monitor::observed_status(source).is_some(),
    };
    let fit = if p.locked == Some(arrangement) {
        // Older preferences only stored an activity. Seed them on first display.
        let saved = p.placement.filter(|v| v.valid_for(arrangement))
            .or_else(|| b.last_fit.filter(|v| v.mode == arrangement))
            .unwrap_or(measured_fit);
        p.placement = Some(saved);
        saved
    } else if interacting && arrangement != mode {
        // Defer the entire noncritical reflow until the interaction ends.
        b.last_fit.filter(|v| v.mode == arrangement).unwrap_or(measured_fit)
    } else {
        measured_fit
    };
    b.last_fit = Some(fit);
    let mut plan = fit.compose(bounds, draft, b.thread, tight);
    if arrangement == Trade && current.is_some_and(|m| m.trade) {
        plan.trade_decision();
    }
    #[cfg(test)]
    { b.rendered = plan.tiles.clone(); }
    for (section, rect) in plan.tiles {
        if section == Section::Location {
            if sys.card(ui,rect,level(rect),colors,&mut destination) {
                selected=Some(Section::Location);
            }
            continue;
        }
        if section == Section::Route {
            if route.card(ui, rect, colors, &mut b.route, &mut destination) {
                selected = Some(section);
            }
            continue;
        }
        if section == Section::Environment {
            if env.card(ui, rect, colors) {
                selected = Some(section);
            }
            continue;
        }
        if section == Section::Objective {
            #[cfg(debug_assertions)]
            if ui.data_mut(|d| d.remove_temp::<bool>(egui::Id::new("objective-review-ready"))).is_some() {
                tracing::info!(state = panel.state(), "Interactive objective card");
            }
            if let Some(open) = panel.card(ui, rect, colors, &mut b.goal, &mut destination) {
                selected = Some(open);
            }
            continue;
        }
        let (title, glyph, links): (&str, &str, &[(&str, Page)]) = match section {
            Section::Ship => (
                "Active ship",
                icon::ROCKET_LAUNCH,
                &[("Fleet", Page::Fleet)],
            ),
            _ => (
                if shown == Travel && gs.approaching().is_none() && crate::station::departure(gs).is_some() { "LOCAL FLIGHT" } else { instruments::title(shown, rect.width()) },
                instruments::glyph(shown),
                &[(shown.page().label(), shown.page())],
            ),
        };
        let card_id = if section == Section::ActivityView { activity_id } else { ui.id().with(title) };
        let variant = level(rect);
        let direct = if variant != Level::Minimal
            && rect.width() > 235.
        {
            links
        } else {
            &[]
        };
        let controls = section == Section::ActivityView && rect.width() >= 370. && rect.height() >= 120.;
        let (mut inner, clicked) = if controls {
            let (body, open, toggle) = instruments::card_frame(ui, rect, colors, shown, title, p.pin.is_some());
            if toggle { p.pin = if p.pin.is_some() { None } else { Some(mode) }; }
            (body, open)
        } else {
            card(ui, card_id, rect, (glyph, title), colors, "Inspect records and related workspaces", direct, &mut destination)
        };
        if clicked {
            selected = Some(section);
        }
        if inner.available_height() < 16. {
            continue;
        }
        let ui = &mut inner;
        match section {
            Section::Ship => {
                if monitor::summary(ui, gs, source, media) {
                    b.ship_tab = 3;
                    selected = Some(Section::Ship);
                }
            }
            _ => {
                if shown != mode && ui.available_height() <= 72. {
                    caption(ui, format!("Retained · {}", shown.label()));
                }
                if let Some(index) = instrument.draw(ui, colors, None) {
                    b.activity_row = index;
                    selected = Some(section);
                }
                hint(ui, p.hints, shown);
                if ui.available_height() >= 18. && ui.available_width() >= 230. {
                    ui.horizontal(|ui| {
                        if ui.add(egui::Button::new(RichText::new(format!("{} ↗",instruments::action(shown))).font(bold(11.)).color(colors.accent)).frame(false)).clicked() {
                            selected = Some(section);
                        }
                        if p.pin.is_some() {
                            caption(ui, format!("Pinned {} · current {}", shown.label(), mode.label()));
                        }
                    });
                }
                if ui.available_height() >= 23. && ui.available_width() >= 260. && shown != Travel {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().button_padding = egui::vec2(6.,3.);
                        ui.visuals_mut().widgets.inactive.corner_radius = egui::CornerRadius::same(3);
                        let workspace = if shown == Redemption { Page::Exobiology } else { shown.page() };
                        if controls && ui.button(RichText::new(format!("{} workspace ↗",workspace.label())).size(11.)).clicked() {
                            destination=Some(Action::Open(workspace));
                        }
                        if ui.button(RichText::new("Explain terms").size(11.)).clicked() { b.open_guide(Some(shown), None); selected = Some(Section::Help); }
                    });
                }
            }
        }
    }
    if let Some(rect) = plan.thread {
        ui.painter().rect(rect, 9, colors.dialog, Stroke::new(1., colors.outline), egui::StrokeKind::Inside);
        let mut thread = child(ui, rect.shrink2(egui::vec2(12., 9.)));
        thread.spacing_mut().button_padding = egui::vec2(5., 3.);
        thread.visuals_mut().override_text_color = Some(colors.text);
        thread.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Ask Praetorium").font(bold(13.)));
            ui.add_space((ui.available_size_before_wrap().x - 155.).max(0.));
            if ui.add(egui::Button::new(RichText::new("Open workspace ↗").size(11.).color(colors.blue)).frame(false)).clicked() {
                destination = Some(Action::Open(Page::Ask));
            }
            let close = ui.add(egui::Button::new(RichText::new("×").size(18.)).frame(false)).on_hover_text("Close conversation");
            name_control(&close, "Close conversation");
            if close.clicked() || (was_closed && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))) {
                b.thread = false;
                ui.memory_mut(|m| m.request_focus(egui::Id::new("dashboard-composer")));
            }
        });
        thread.separator();
        let mut action = super::super::ask::AskAction::None;
        let area = egui::ScrollArea::vertical()
            .id_salt("dashboard-thread")
            .stick_to_bottom(true)
            .min_scrolled_height(0.);
        area.show(&mut thread, |ui| {
            if svc.exchanges.is_empty() {
                ui.add_space(14.);
                ui.label(RichText::new("COMMAND INTELLIGENCE").font(bold(11.)).color(colors.accent));
                ui.add_space(6.);
                ui.label(RichText::new("What would you like to accomplish?").font(bold(19.)));
                ui.add_space(6.);
                ui.label(RichText::new("Ask about your current activity, compare opportunities, or get help with your next decision. Your objective remains unchanged unless you explicitly accept a new one.").size(13.).color(colors.muted));
                ui.add_space(12.);
                for (prompt, note) in [
                    ("Could I make more money doing something else?", "Explore a decision"),
                    ("What should I do next?", "Inspect current evidence"),
                ] {
                    let starter = egui::Button::new(RichText::new(format!("{prompt}\n{note}")).size(12.))
                        .wrap().fill(colors.secondary).stroke(Stroke::new(1., colors.control))
                        .min_size(Vec2::new(ui.available_width(), 58.));
                    if ui.add_enabled(input.is_empty(), starter).clicked() {
                        *input = prompt.into();
                        ui.memory_mut(|m| m.request_focus(egui::Id::new("dashboard-composer")));
                    }
                    ui.add_space(5.);
                }
            }
            super::super::ask::render_exchanges(ui,svc,media,true,&mut action);
            if !svc.exchanges.is_empty() {
                shortcuts(ui, &[Page::Navigation, Page::Objectives], &mut destination);
            }
        });
        if let super::super::ask::AskAction::Presentation(
            crate::presentation::Action::OpenObjective(id),
        ) = action
        {
            destination = Some(Action::Review(id));
        }
    }
    let scope = objective.filter(|_| !b.general)
        .map_or_else(|| "General Ask".to_owned(), |o| format!("Active objective · {}", o.draft.title));
    let scope = format!("●  Current commander · {scope}{} · {}", svc.selection_label(), gs.location.system);
    if let Some(action) = composer(
        &mut child(ui, plan.ask),
        &scope,
        input,
        svc.busy() || svc.draining(),
    ) {
        if matches!(action, Action::Ask(_)) {
            svc.sending_draft = true;
            b.thread = true;
        }
        match action {
            Action::Context => selected = Some(Section::Context),
            Action::Voice => selected = Some(Section::Voice),
            _ => destination = Some(action),
        }
    }

    let meta = Rect::from_min_size(plan.ask.right_bottom() - egui::vec2(139., 23.), egui::vec2(129., 21.));
    let mut controls = child(ui, meta);
    controls.spacing_mut().button_padding = Vec2::ZERO;
    controls.spacing_mut().interact_size = egui::vec2(18., 16.);
    controls.with_layout(Layout::right_to_left(Align::Center), |ui| {
        let toggle = if b.thread {
            "Hide conversation".to_owned()
        } else if svc.exchanges.is_empty() || svc.busy() {
            "Conversation".to_owned()
        } else {
            format!("Conversation ({})", svc.exchanges.len())
        };
        if ui.add(egui::Button::new(RichText::new(toggle).size(11.).color(colors.blue)).frame(false)).clicked() {
            b.thread = !b.thread;
        }
        if svc.busy() && ui.button(RichText::new("Stop").size(11.)).clicked() { svc.stop(); }
    });
    if destination.is_some() {
        selected = None;
    }
    if let Some(section) = selected {
        if was_closed {
            let focused = match section {
                Section::Voice | Section::Context => Some(egui::Id::new("dashboard-composer")),
                Section::Ship => Some(ui.id().with("Active ship")),
                Section::ActivityView => Some(activity_id),
                Section::Location => Some(ui.id().with("Current system")),
                Section::Environment => Some(ui.id().with("Environment")),
                Section::Objective => Some(ui.id().with("Active objective")),
                _ => ui.memory(|m| m.focused()),
            };
            ui.data_mut(|d| d.insert_temp(opener, focused));
        }
        let inspecting_activity = matches!(section, Section::Current | Section::ActivityView);
        // Validate both inspectors against the active frame, including when the tile is pinned.
        let build_active = || {
            let rows = activity_rows(mode);
            instruments::Instrument::new(mode, panel.identity, panel.activity_scope(), &rows, Some(gs), &offers, &evaluations, &warnings)
                .comparison(proposal.map(|p| p.as_ref()), &connections.buyers)
                .priority(commitment.as_deref())
        };
        let active = (inspecting_activity && shown != mode).then(&build_active);
        let live_view = active.as_ref().unwrap_or(&instrument);
        if inspecting_activity && b.inspection.is_none() {
            b.inspection = Some(if section == Section::Current { live_view } else { &instrument }.clone());
        }
        let mut close = false;
        let mut next = section;
        let dismissed = if records::handles(section) {
            let data = records::Records {
                gs: Some(gs), hidden_depots, objective, mission: current, live, status: &status, observed,
                services: &connections, watch: Some((&label, tint)),
                activity: (mode != arrangement).then(|| mode.label()),
            };
            let (system, environment) = match section {
                Section::Location | Section::System => {
                    b.system.bind(&sys);
                    #[cfg(debug_assertions)]
                    b.system.preview(ui.ctx(), &sys);
                    (Some((&sys, &mut b.system)), None)
                }
                Section::Environment => (None, Some(environment::Panel {
                    view: &env, system: &sys, selection: &mut b.system, media,
                })),
                _ => (None, None),
            };
            let navigation = (section == Section::Route).then(|| {
                #[cfg(debug_assertions)]
                b.route.preview(ui.ctx(), &route);
                (&route, &mut b.route, advice.as_ref())
            });
            let dismissed = data.show(ui.ctx(), &mut next, &mut b.expanded, &mut destination, system, navigation, environment,
                (section == Section::Objective).then_some((&panel, &mut b.goal)));
            if next == Section::Current {
                // Never reuse the pinned inspector when returning from another record.
                // Capture this frame so a subsequent proposal refresh must match the reviewed row.
                let view = if shown == mode { instrument.clone() } else { build_active() };
                let choice = if section == Section::Objective { b.goal.activity_choice() } else { None };
                b.activity_row = view.activity_row(choice);
                b.inspection = Some(view);
            }
            if next == Section::Watch { b.previous = Some(section); b.watch_key = None; }
            dismissed
        } else {
            let dialog = egui::Modal::new(id).frame(Frame::new().fill(colors.dialog)
                .stroke(Stroke::new(1., colors.border)).corner_radius(8).inner_margin(15));
            let dialog = if matches!(section, Section::Watch | Section::Voice | Section::Context) {
                dialog.backdrop_color(Color32::from_black_alpha(175))
            } else { dialog };
            let draw_details = |ui: &mut Ui| {
                let available = ui.ctx().content_rect().size() - Vec2::splat(56.);
                let width = if b.expanded {
                    available.x
                } else {
                    match section {
                        Section::Ship => 1010.,
                        Section::ActivityView | Section::Current => 1170.,
                        Section::Voice => 640.,
                        Section::Context => 1168.,
                        Section::Watch => 1160.,
                        Section::Help => 1168.,
                        Section::Display => 1168.,
                        _ => 1050.,
                    }
                };
                ui.set_width(available.x.min(width));
                ui.set_max_height(available.y);
                ui.style_mut().scroll_animation = egui::style::ScrollAnimation::none();
                ui.visuals_mut().override_text_color = Some(colors.text);
                ui.spacing_mut().button_padding = egui::vec2(8., 5.);
                let inspecting = matches!(section, Section::ActivityView | Section::Current);
                if section == Section::Watch {
                    watch::detail(ui, colors, gs, source, b, &alerts, &status, &mut destination, &mut next, &mut close, was_closed);
                    // Back restores the detail's scroll ID and starts the next Watch visit on the queue.
                    if next != section {
                        b.watch_tab = 0;
                    }
                    return;
                }
                if section == Section::Display {
                    // Reserve the actual button widths before wrapping the title.
                    ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), 40.), Layout::right_to_left(Align::Center), |ui| {
                        let dismiss = ui.button("Close");
                        if was_closed { dismiss.request_focus(); }
                        close = dismiss.clicked();
                        if ui.button(if b.expanded { "Restore" } else { "Expand" }).clicked() {
                            b.expanded = !b.expanded;
                        }
                        ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), 24.), Layout::top_down(Align::Min), |ui| {
                            ui.add(egui::Label::new(RichText::new("Dashboard preferences").font(bold(19.))).wrap());
                        });
                    });
                    ui.separator();
                }
                if inspecting && let Some(view) = &b.inspection {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.set_width((ui.available_width()-156.).max(90.));
                            ui.label(RichText::new(instruments::title(view.mode, ui.available_width())).font(bold(18.)));
                            ui.label(RichText::new(format!("{} · recorded at opening", view.mode.title())).size(12.).color(colors.muted));
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let dismiss=ui.button("Close");
                            if was_closed { dismiss.request_focus(); }
                            close=dismiss.clicked();
                            if ui.button(if b.expanded { "Restore" } else { "Expand" }).clicked() { b.expanded=!b.expanded; }
                        });
                    });
                    ui.separator();
                }
                ui.horizontal_wrapped(|ui| {
                    if section == Section::Ship {
                        ui.label(RichText::new("Active ship details").font(bold(19.)));
                    }
                    if inspecting && ui.small_button("Explain relevant terminology").clicked() {
                        b.open_guide(b.inspection.as_ref().map(|view| view.mode), Some(section));
                        next = Section::Help;
                    }
                    if section == Section::Help && let Some(back) = b.help_return
                        && ui.button(if back == Section::Display { "Back to preferences" } else { "Back to activity" }).clicked() {
                        next = back;
                        b.help_return = None;
                    }
                    if !inspecting && section != Section::Display {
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
                    }
                    if inspecting { ui.spacing_mut().button_padding = egui::vec2(6.,2.); }
                    if !urgent
                        && ui
                            .button(RichText::new(format!("Watch · {label}")).color(tint))
                            .clicked()
                    {
                        b.watch_key = None;
                        b.previous = Some(section);
                        next = Section::Watch;
                    }
                    if mode != arrangement {
                        ui.label(format!("Current activity · {}", mode.label()));
                    }
                });
                if urgent && watch::banner(ui, colors, &label) {
                    b.watch_key = None;
                    b.previous = Some(section);
                    next = Section::Watch;
                }
                if section == Section::Ship {
                    ui.separator();
                    records::tabs(ui, colors, &["Condition", "Flight systems", "Loadout & readiness", "Evidence & limits"], &mut b.ship_tab);
                    ui.add_space(6.);
                }
                if section == Section::Voice {
                    ui.label(RichText::new("Voice & speech options").font(bold(19.)));
                    records::tabs(ui, colors, &["Voice input", "Spoken alerts"], &mut b.voice_tab);
                }
                if section == Section::Context {
                    ui.horizontal_wrapped(|ui| {
                        if ui.button("Return to composer").clicked() { close = true; }
                        if ui.button("Open workspace ↗").clicked() { destination = Some(Action::Open(Page::Ask)); }
                    });
                }
                let reset_guide = section == Section::Help && guide_search(ui, b);
                let viewport = (ui.available_height() - if inspecting { 45. } else { 8. }).max(1.);
                let mut area = egui::ScrollArea::vertical()
                    .id_salt((section as u8, b.ship_tab, b.watch_tab, if section == Section::Voice { b.voice_tab } else { 0 }))
                    .min_scrolled_height(0.)
                    .max_height(viewport);
                if reset_guide
                    || (was_closed && matches!(section, Section::Display | Section::Context | Section::Voice)) {
                    area = area.vertical_scroll_offset(0.);
                }
                let content = |ui: &mut Ui| {
                    page_detail(ui, viewport);
                    match section {
                        Section::Commander | Section::Session | Section::Holdings | Section::Connections | Section::Location | Section::System | Section::Route | Section::Environment | Section::Objective => unreachable!("structured records use the shared frame"),
                        Section::Ship => {
                            monitor::inspect(ui, gs, source, media, &mut b.ship_tab, &mut b.ship_row, &mut destination);
                        }
                        Section::ActivityView | Section::Current => {
                            if let Some(view) = &b.inspection {
                                if shown != mode && section == Section::ActivityView {
                                    ui.label(format!("Pinned view · live context follows {}", mode.label()));
                                }
                                if let Some(key) = view.inspect(ui, colors, &mut b.activity_row, live_view) {
                                    b.goal.inspect_candidate(key, &panel);
                                    next = Section::Objective;
                                }
                                if view.mode == Survey && view.identity == panel.identity && mode == Survey {
                                    ui.label("Current survey evidence");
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
                        Section::Watch => unreachable!(),
                        Section::Display => preferences(ui, p, b, &mut next, mode),
                        Section::Help => guide_records(ui, b, &mut destination, &mut next),
                        Section::Context => {
                            context_heading(ui);
                            ui.label("Current mission progress is checked again when you send.");
                            ui.small(format!("Journal · {} · {}", facts::stamp(gs.last_event), panel.activity_scope()));
                            ui.horizontal_wrapped(|ui| {
                                if objective.is_some() {
                                    ui.selectable_value(&mut b.general, true, "General Ask");
                                    ui.selectable_value(&mut b.general, false, "Active objective");
                                    if ui.button("Open objective conversation").clicked() { destination = Some(Action::OpenConversation); }
                                } else { ui.label("General Ask · No active objective"); }
                            });
                            let [system, goal, route, ship] = context_records(gs, objective.map(|o| o.draft.title.as_str()), planned);
                            let records = [
                                system, goal, route, ship,
                                ("Activity intelligence", mode.label(), gs.last_event),
                                ("Operational Watch", label.as_str(), gs.last_event),
                            ];
                            context_spacing(ui);
                            let columns = if ui.available_width() >= 540. { 2 } else { 1 };
                            for row in records.chunks(columns) {
                                ui.columns(columns, |cols| {
                                    for (col, &(name, value, observed)) in cols.iter_mut().zip(row) {
                                        if let Some(target) = context_card(col, name, value, colors) {
                                            if target == Section::Current {
                                                b.activity_row = 0;
                                                b.inspection = Some(if shown == mode { instrument.clone() } else { build_active() });
                                            }
                                            next = target;
                                        }
                                        attach(col, svc, name, value, observed, objective.map(|o| o.id));
                                    }
                                });
                            }
                            ui.add_space(8.);
                            ui.horizontal_wrapped(|ui| {
                                let prompts = if objective.is_some() {
                                    ["How far along is my objective?", "What should I do next?", "Explain session earnings"]
                                } else {
                                    ["What ship am I flying?", "Where am I?", "Explain session earnings"]
                                };
                                for prompt in prompts {
                                    if ui.add_enabled(!svc.busy() && !svc.draining(), egui::Button::new(prompt))
                                        .on_hover_text("Send this question now").clicked() {
                                        destination = Some(Action::Ask(prompt.into()));
                                        b.thread = true;
                                    }
                                }
                            });
                        }
                        Section::Voice => {
                            ui.label("Microphone input, spoken alerts and VoiceAttack commands are separate capabilities.");
                            ui.add_space(8.);
                            Frame::new().fill(colors.secondary).corner_radius(6).inner_margin(12).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                if b.voice_tab == 0 {
                                    ui.label(RichText::new(format!("{}  Microphone unavailable · Not listening", icon::MICROPHONE_SLASH)).font(bold(14.)).color(colors.warn));
                                    ui.label("Dictation is unavailable. Type a question or paste text into the composer.");
                                } else {
                                    ui.strong(if connections.voice { "Spoken alerts enabled in settings" } else { "Spoken alerts disabled in settings" });
                                    ui.label("This setting controls speech output. It does not enable microphone input or confirm audio playback.");
                                }
                            });
                            ui.add_space(8.);
                            ui.spacing_mut().item_spacing.x=12.;
                            let wide = ui.available_width() >= 480.;
                            ui.columns(if wide { 2 } else { 1 }, |cols| {
                                cols[0].strong("VoiceAttack");
                                cols[0].label("VoiceAttack handles its own commands. This composer does not capture audio or send commands.");
                                cols[usize::from(wide)].strong("Speech output");
                                cols[usize::from(wide)].label("Manage spoken alerts in Settings. No speech is played from this panel.");
                            });
                            ui.add_space(10.);
                            if ui.button("Open Voice & alerts").clicked() {
                                destination = Some(Action::VoiceSettings);
                            }
                        }
                    }
                };
                area.show(ui, content);
                if inspecting && let Some(view) = &b.inspection {
                    ui.separator();
                    ui.horizontal_wrapped(|ui| {
                        if let Some(page) = view.destination(b.activity_row, live_view) {
                            if link(ui, &format!("Open {} workspace ↗", page.label())).clicked() {
                                destination = view.handoff(b.activity_row, live_view);
                            }
                            if page != view.mode.page() && link(ui, &format!("Open {} workspace ↗", view.mode.page().label())).clicked() {
                                destination = Some(Action::Open(view.mode.page()));
                            }
                        }
                        shortcuts(ui, &[Page::Logbook], &mut destination);
                    });
                }
            };
            dialog.show(ui.ctx(), draw_details).should_close()
        };
        selected = Some(next);
        if close || dismissed || destination.is_some() {
            b.expanded = false;
            selected = None;
            b.inspection = None;
            b.activity_row = 0;
            b.ship_tab = 0;
            b.ship_row = 0;
            b.watch_tab = 0;
            b.watch_key = None;
            b.system = Default::default();
            b.route = Default::default();
            b.goal = Default::default();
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
    let plan = layout(bounds, draft, false, Docked, true, 180., 180., bounds.height() <= 750., bounds.height() <= 750.);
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
    fn phase12_lock_live_transition_and_restore() {
        use std::cell::{Cell, RefCell};
        let mut screen = Screen::new(1440., 900.);
        let media = Catalogue::load(&screen.ctx);
        let mut gs = GameState::default();
        gs.session.start = Timestamp(10);
        gs.location.last_arrival = Timestamp(11);
        gs.journal_arrival_in_session = true;
        gs.location.system_address = 17;
        gs.location.system = "Origin".into();
        let (_, memory) = crate::objectives::plan::mapping_fixture();
        let mut board = Board::default();
        let mut prefs = Preferences::default();
        let mut svc = crate::assistant::AssistantService::default();
        let mut draft = String::from("First\nSecond\nThird");
        let live = Cell::new(true);
        let tiles = RefCell::new(Vec::new());
        let mut draw = |ui: &mut Ui| {
            gs.location.system = if live.get() { "Origin" } else { "Destination" }.into();
            let _ = render(ui, DashboardData {
                gs: &gs, hidden_depots: &[], memory: live.get().then_some(&memory),
                live: live.get(), media: &media, planned: None,
            }, &mut draft, Context {
                access: Access::Editable, guidance: None, source: Source::Offline,
            }, &mut board, &mut prefs, &mut svc, None, Connections::default());
            tiles.replace(board.rendered.clone());
        };
        screen.settle(&mut draw);
        let original = tiles.take();
        assert!(original.iter().any(|(s,_)| *s == Section::Environment));
        screen.click("Lock layout", &mut draw);
        assert!(*tiles.borrow() == original);
        screen.click("Pin", &mut draw);
        live.set(false);
        screen.settle(&mut draw);
        screen.rect("Destination");
        screen.rect("Retained");
        assert!(*tiles.borrow() == original);
        screen.click_at(screen.text.iter().find(|(t,_,_,_)| t == "Current").unwrap().1.center(), &mut draw);
        screen.rect("recorded at opening");
        screen.key(Key::Escape, &mut draw);
        screen.click("Unpin", &mut draw);
        assert!(*tiles.borrow() == original);
        let composer = egui::Id::new("dashboard-composer");
        let mut state = egui::TextEdit::load_state(&screen.ctx, composer).unwrap();
        let selection = egui::text::CCursorRange::two(
            egui::text::CCursor::new(2), egui::text::CCursor::new(9));
        state.cursor.set_char_range(Some(selection));
        state.store(&screen.ctx, composer);
        screen.click("Conversation", &mut draw);
        assert!(*tiles.borrow() != original);
        screen.size = egui::vec2(945., 590.);
        screen.settle(&mut draw);
        assert!(tiles.borrow().iter().all(|(_,r)| r.right() <= 945. && r.bottom() <= 590.));
        screen.size = egui::vec2(1440., 900.);
        screen.settle(&mut draw);
        screen.click("Hide conversation", &mut draw);
        assert!(*tiles.borrow() == original);
        let restored = egui::TextEdit::load_state(&screen.ctx, composer).unwrap();
        let range = restored.cursor.char_range().unwrap();
        assert_eq!((range.primary.index, range.secondary.index), (selection.primary.index, selection.secondary.index));
        screen.click("Unlock", &mut draw);
        assert!(*tiles.borrow() != original);
        assert!(!tiles.borrow().iter().any(|(s,_)| *s == Section::Environment));
        assert_eq!(draft, "First\nSecond\nThird");
        assert_eq!(board.layout, Some(Degraded));
    }

    #[test]
    fn phase12_help_search_and_destination() {
        let mut screen = Screen::new(660., 540.);
        screen.ctx.enable_accesskit();
        let mut board = Board { query: "  sHiELDs ".into(), ..Default::default() };
        let mut destination = None;
        let mut draw = |ui: &mut Ui| glossary(ui, &mut board, &mut destination);
        screen.settle(&mut draw);
        screen.whole("Shields");
        assert!(screen.find("Pips").is_none());
        assert!(screen.names.iter().any(|n| n == "Search Dashboard terminology"));
        screen.click(Page::Fleet.label(), &mut draw);
        assert!(matches!(destination, Some(Action::Open(Page::Fleet))));
    }

    #[test]
    fn guide_opens_dashboard_controls_without_leaving_the_workspace() {
        for (query, label, expected) in [
            ("Activity pin", "Open display preferences", Section::Display),
            ("Layout lock", "Open display preferences", Section::Display),
            ("acknowledged / resolved", "Open Operational Watch", Section::Watch),
        ] {
            let mut screen = Screen::new(660., 540.);
            let mut board = Board { query: query.into(), ..Default::default() };
            let mut next = Section::Help;
            let mut destination = None;
            let mut draw = |ui: &mut Ui| guide_records(ui, &mut board, &mut destination, &mut next);
            screen.settle(&mut draw);
            screen.click(label, &mut draw);
            assert!(next == expected && destination.is_none());
        }
    }

    #[test]
    fn guide_opens_domain_workspaces_by_search_term(){
        for (term,page) in [("workshop",Page::Engineering),("tritium",Page::Carrier),
            ("construction depot",Page::Colonisation),("combat bonds",Page::Combat),
            ("boxel sweep",Page::Exobiology),("what-if load",Page::Market),("carrier staging",Page::Carrier),("purchase review",Page::Fleet)]{
            let mut screen=Screen::new(660.,540.);
            let mut board=Board{query:term.into(),..Default::default()};
            let mut action=None;
            let mut draw=|ui:&mut Ui|glossary(ui,&mut board,&mut action);
            screen.settle(&mut draw);
            screen.click(&format!("{}  {}",page.label(),icon::CARET_RIGHT),&mut draw);
            assert!(matches!(action,Some(Action::Open(p)) if p==page));
        }
    }

    #[test]
    fn dashboard_preferences_reopen() {
        let original = Settings::default();
        let mut settings = original.clone();
        settings.dashboard = Preferences {
            pin: Some(Trade),
            locked: Some(Combat),
            placement: Some(Placement { mode: Combat, environment: true, compact_order: false, goal: 162.,
                system: 180., activity: 206., route: 169., status: true }),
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
        settings.tts_enabled = false;
        let mut board = Board::default();
        board.sidebar_collapsed = Some(true);
        board.reset_display(&mut settings.dashboard);
        assert_eq!(board.sidebar_collapsed, None);
        assert!(board.reset_navigation_groups);
        assert_eq!(settings.dashboard, original.dashboard);
        assert!(!settings.tts_enabled);
        std::fs::remove_file(dir.join("settings.json")).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn dashboard_composition_tracks_viewport_and_restores_columns() {
        let bounds = Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1220., 786.));
        let make = |draft, chat, tight| layout(bounds, draft, chat, Survey, true, 245., 225., tight, tight);
        let travel=layout(bounds,62.,false,Travel,true,245.,225.,false,false);
        let center=travel.tiles.iter().find(|p|p.0==Section::Route).unwrap().1;
        assert!(center.contains(egui::pos2(bounds.center().x,center.center().y)));
        assert_eq!(watch_bounds(bounds,false).height()-34.,58.);
        assert_eq!(watch_bounds(bounds,true).height()-32.,52.);
        let idle = make(62., false, false);
        let multiline = make(117., false, false);
        assert_eq!(idle.tiles.len(), multiline.tiles.len());
        for ((section, rect), (other, resized)) in idle.tiles.iter().zip(&multiline.tiles) {
            assert!(section == other);
            assert_eq!(rect.x_range(), resized.x_range());
        }
        assert_eq!(idle.tiles[0].1.width(), 334.);
        assert!((idle.tiles[2].1.width() - 518.4).abs() < 1.);
        assert!(idle.tiles[3].0 == Section::Objective);
        assert!(make(62., false, true).tiles[3].0 == Section::Environment);
        let chat = make(117., true, false).thread.unwrap();
        assert_eq!(chat.x_range(), idle.tiles[2].1.x_range());
        assert_eq!(chat.bottom(), multiline.ask.top() - 9.);
        assert!(make(62., false, false).tiles == idle.tiles);
    }

    #[test]
    fn m1_trade_summary_preserves_market_and_composer() {
        let placement = Placement {
            mode: Trade,
            environment: true,
            compact_order: false,
            goal: 300.,
            system: 220.,
            activity: 219.,
            route: 155.,
            status: true,
        };
        for (width, height) in [(960., 535.), (1220., 700.), (1720., 960.)] {
            let layout = placement.compose(
                Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, height)),
                52.,
                false,
                false,
            );
            let tile = |section| layout.tiles.iter().find(|p| p.0 == section).unwrap().1;
            let objective = tile(Section::Objective);
            let market = tile(Section::ActivityView);
            assert!(market.height() > objective.height() && market.bottom() < objective.top());
            assert!(objective.height() <= 94.1 && objective.bottom() < layout.ask.top());
            let mut loaded = layout;
            loaded.trade_decision();
            let expanded = loaded.tiles.iter().find(|p| p.0 == Section::Objective).unwrap().1;
            assert_eq!(expanded.top(), objective.top());
            assert!(expanded.bottom() < loaded.ask.top() && expanded.height() < market.height());
            if height >= 700. { assert!(expanded.height() >= 210.); }
        }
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
                    let p = layout(bounds, draft, thread, mode, mode != Degraded, 210., 220., h <= 750., h <= 750.);
                    if thread && w >= 795. {
                        let chat = p.thread.unwrap();
                        assert!(chat.contains(egui::pos2(bounds.center().x, chat.center().y)));
                    }
                    for section in [Section::ActivityView, Section::Location, Section::Ship, Section::Route] {
                        assert_eq!(p.tiles.iter().filter(|(s,_)| *s == section).count(), 1);
                    }
                    assert_eq!(p.tiles.iter().filter(|(s,_)| *s == Section::Objective).count(), 1, "{mode:?}");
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
            let mut board = Board::default();
            for (width, height, thread, light) in [
                (1200., 705., false, false), (955., 610., true, false),
                (910., 508., mode == Combat, false), (910., 508., mode == Combat, true),
                (1040., 680., false, true),
            ] {
                board.thread = thread;
                screen.size = egui::vec2(width, height);
                let appearance = crate::theme::Appearance {
                    theme: if light { egui::ThemePreference::Light } else { egui::ThemePreference::Dark },
                    ..Default::default()
                };
                crate::theme::apply(&screen.ctx, appearance);
                screen.settle(|ui| {
                    let _palette = crate::theme::for_draw(ui.ctx().theme(), appearance.accent);
                    assert_eq!(ui.visuals().dark_mode, !light);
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
                        None,
                        Connections::default(),
                    );
                });
                screen.whole(if height >= 617. { "WATCH" } else { "Watch" });
                screen.whole("Active ship");
                screen.rect("Third");
                assert_eq!(screen.labels().iter().filter(|s| **s == "ACTIVE OBJECTIVE").count(), 1);
                if mode == Combat {
                    screen.whole("Danger");
                    if thread { screen.whole("Open workspace ↗"); }
                    screen.whole("Hull");
                }
                assert_eq!(board.layout, Some(mode));
            }
        }
    }

    #[test]
    fn environment_actual_activity_watch_and_loss_of_coverage() {
        let mut screen = Screen::new(1440., 930.);
        let media = Catalogue::load(&screen.ctx);
        let mut gs = GameState::default();
        gs.session.start = Timestamp(10);
        gs.location.last_arrival = Timestamp(11);
        gs.journal_arrival_in_session = true;
        gs.location.system = "Fixture".into();
        gs.location.system_address = 17;
        let live = std::cell::Cell::new(true);
        let opener = std::cell::Cell::new(egui::Id::NULL);
        let mut board = Board::default();
        let mut prefs = Preferences { pin: Some(Trade), locked: Some(Docked), ..Default::default() };
        let mut service = crate::assistant::AssistantService::default();
        let mut draft = String::new();
        let mut draw = |ui: &mut Ui| {
            opener.set(ui.id().with("Environment"));
            render(ui, DashboardData { gs: &gs, hidden_depots: &[], memory: None,
                live: live.get(), media: &media, planned: None }, &mut draft,
                Context { access: Access::Loading, guidance: None, source: Source::Offline },
                &mut board, &mut prefs, &mut service, None, Connections::default());
        };
        screen.settle(&mut draw);
        screen.whole("FLIGHT ENVIRONMENT");
        screen.ctx.memory_mut(|m| m.request_focus(opener.get()));
        screen.key(Key::Enter, &mut draw);
        screen.whole("Contextual environment");
        screen.click("Watch ·", &mut draw);
        screen.click("Back to details", &mut draw);
        screen.whole("Contextual environment");
        screen.key(Key::Escape, &mut draw);
        assert!(screen.ctx.memory(|m| m.has_focus(opener.get())));
        screen.click("FLIGHT ENVIRONMENT", &mut draw);
        live.set(false);
        screen.settle(&mut draw);
        screen.whole("Local conditions unverified");
        screen.key(Key::Escape, &mut draw);
        assert!(screen.find("FLIGHT ENVIRONMENT").is_none());
    }

    #[test]
    fn ship_review_interactions() {
        use std::cell::Cell;
        let mut gs = GameState::default();
        gs.fleet.current_ship_id = Some(7);
        let mut ship = nexus_model::fleet::Ship::new(7, "krait_light");
        ship.name = "Test vessel".into();
        ship.ident = "MV-07".into();
        gs.fleet.ships.insert(7, ship);
        gs.location.in_srv = true;
        let mut screen = Screen::new(1440., 760.);
        let media = Catalogue::load(&screen.ctx);
        let mut board = Board::default();
        let mut prefs = Preferences::default();
        let mut svc = crate::assistant::AssistantService::default();
        let mut draft = String::new();
        let opened = Cell::new(None);
        let mut draw = |ui: &mut Ui| {
            let action = render(ui, DashboardData {
                gs: &gs, hidden_depots: &[], memory: None, live: false,
                media: &media, planned: None,
            }, &mut draft, Context {
                access: Access::Editable, guidance: None, source: Source::Offline,
            }, &mut board, &mut prefs, &mut svc, None, Connections::default());
            if let Some(Action::Open(page)) = action { opened.set(Some(page)); }
        };
        screen.settle(&mut draw);
        screen.rect("Commander in SRV");
        screen.click("Active ship", &mut draw);
        screen.whole("CONDITION MONITOR");
        screen.rect("Retained ship");
        screen.click("Expand", &mut draw);
        screen.whole("Restore");
        screen.click("Flight systems", &mut draw);
        screen.whole("POWER & PROTECTION");
        screen.rect("No ship scope");
        screen.click("Loadout & readiness", &mut draw);
        screen.whole("SHIP MANAGEMENT");
        screen.click("Evidence & limits", &mut draw);
        screen.whole("OBSERVATION REGISTER");
        let fuel = screen.text.iter().rev().find(|(t,_,_,_)| t == "Fuel").unwrap().1.center();
        screen.click_at(fuel, &mut draw);
        screen.rect("Selected · Fuel");
        screen.click("Condition", &mut draw);
        screen.whole("CONDITION MONITOR");
        screen.key(Key::Tab, &mut draw);
        assert!(screen.ctx.memory(|m| m.focused().is_some()));
        screen.key(Key::Escape, &mut draw);
        assert!(screen.find("Active ship details").is_none());
        screen.click("Active ship", &mut draw);
        screen.click("Close", &mut draw);
        assert!(screen.find("Active ship details").is_none());
        for (label, page) in [("Open Fleet", Page::Fleet), ("Engineering", Page::Engineering)] {
            screen.click("Active ship", &mut draw);
            screen.click("Loadout & readiness", &mut draw);
            let button = screen.text.iter().rev()
                .find(|(t, r, clip, _)| t == label && clip.contains_rect(*r))
                .unwrap().1.center();
            screen.click_at(button, &mut draw);
            assert_eq!(opened.take(), Some(page));
        }
    }



    #[test]
    fn activity_review_interactions() {
        use crate::objectives::plan::{fixture_input, mapping_fixture};
        use std::{cell::Cell, sync::Arc};
        let (mut model, memory) = mapping_fixture();
        let mut proposal = fixture_input(&memory, 1, &model, true).generate(1).unwrap();
        let mission = proposal.mission.as_mut().unwrap();
        mission.decision_context = None;
        let plan = Arc::new(proposal);
        model.active_mut().unwrap().location.docked = true;
        let gs = model.active().unwrap();
        let mut screen = Screen::new(1440., 760.);
        let media = Catalogue::load(&screen.ctx);
        let mut board = Board::default();
        let mut prefs = Preferences::default();
        let mut svc = crate::assistant::AssistantService::default();
        let mut draft = String::new();
        let opened = Cell::new(false);
        let live = Cell::new(true);
        let mut draw = |ui: &mut Ui| {
            let result = render(ui, DashboardData {
                gs, hidden_depots: &[], memory: Some(&memory), live: live.get(),
                media: &media, planned: None,
            }, &mut draft, Context {
                access: Access::Editable, guidance: None, source: Source::Offline,
            }, &mut board, &mut prefs, &mut svc, Some(&plan), Connections::default());
            if matches!(result, Some(Action::Open(Page::Objectives))) { opened.set(true); }
        };
        screen.settle(&mut draw);
        let hit = |s: &Screen, label: &str, x: f32| {
            s.text.iter().rev().find(|(t,r,c,_)|t == label && r.left() >= x && c.contains_rect(*r))
                .unwrap_or_else(|| panic!("missing {label} {:?}",s.labels())).1.center()
        };
        screen.click_at(hit(&screen,"Pin",550.),&mut draw);
        live.set(false);
        screen.settle(&mut draw);
        screen.rect("Retained");
        screen.whole("Sol B");
        screen.click("Full view", &mut draw);
        screen.rect("Pinned view");
        screen.rect("OPPORTUNITY COMPARISON");
        assert!(screen.find("Open Exploration workspace").is_none());
        screen.key(Key::Escape, &mut draw);
        screen.click_at(hit(&screen, "Current", 550.), &mut draw);
        screen.rect("RESEARCH COVERAGE");
        assert!(screen.find("Pinned view").is_none());
        screen.key(Key::Escape, &mut draw);
        live.set(true);
        screen.settle(&mut draw);
        screen.click_at(hit(&screen,"Unpin",550.),&mut draw);
        screen.click_at(hit(&screen,"Sol B",300.),&mut draw);
        live.set(false);
        screen.settle(&mut draw);
        screen.rect("Current activity");
        screen.whole("SELECTED EVIDENCE");
        live.set(true);
        screen.settle(&mut draw);
        screen.whole("SELECTED EVIDENCE");
        hit(&screen,"Sol B",740.);
        let first = screen.text.iter().find(|(t,r,_,_)| t=="Sol A" && r.left()<400. && r.top()>150.).unwrap().1.center();
        screen.click_at(first,&mut draw);
        hit(&screen,"Sol A",740.);
        screen.key(Key::Tab,&mut draw);
        assert!(screen.ctx.memory(|m| m.focused().is_some()));
        screen.key(Key::Escape,&mut draw);
        assert!(screen.find("SELECTED EVIDENCE").is_none());
        screen.click("Full view",&mut draw);
        screen.whole("SELECTED EVIDENCE");
        screen.click("Explain relevant terminology",&mut draw);
        screen.rect("Objective / mission");
        screen.click("Back to activity",&mut draw);
        screen.whole("SELECTED EVIDENCE");
        screen.click("Close",&mut draw);
        screen.click("Inspect comparison",&mut draw);
        screen.click("Open in Alternatives",&mut draw);
        screen.whole("SELECTED CANDIDATE");
        screen.key(Key::Escape,&mut draw);
        screen.click("Full view",&mut draw);
        screen.rect("Open Exploration workspace");
        screen.click("Open Objectives workspace",&mut draw);
        assert!(opened.get());
    }

    #[test]
    fn preferences_can_remove_about_and_reset_groups() {
        let mut screen = Screen::new(1040., 800.);
        let mut board = Board::default();
        let mut prefs = Preferences { about_pinned: true, ..Default::default() };
        screen.settle(|ui| preferences(ui, &mut prefs, &mut board, &mut Section::Display, Combat));
        screen.click("Manage favorites", |ui| preferences(ui, &mut prefs, &mut board, &mut Section::Display, Combat));
        screen.click("Welcome / About", |ui| preferences(ui, &mut prefs, &mut board, &mut Section::Display, Combat));
        assert!(!prefs.about_pinned);
        screen.click("Reset display preferences", |ui| preferences(ui, &mut prefs, &mut board, &mut Section::Display, Combat));
        assert!(board.reset_navigation_groups && !board.managing_favorites);
    }

    #[test]
    fn preferences_and_help_keep_header_actions_available() {
        for (width, height, preferences) in [(705., 409., "Prefs"), (1200., 740., "Preferences"), (1040., 680., "Preferences")] {
            let mut screen = Screen::new(width, height);
            if width == 1040. {
                crate::theme::apply(&screen.ctx, crate::theme::Appearance {
                    theme: egui::ThemePreference::Light, ..Default::default()
                });
            }
            let media = Catalogue::load(&screen.ctx);
            let gs = GameState::default();
            let mut board = Board::default();
            let mut prefs = Preferences::default();
            let mut service = crate::assistant::AssistantService::default();
            let mut draft = String::from("Keep my draft");
            let mut draw = |ui: &mut Ui| {
                let _palette = crate::theme::for_draw(ui.ctx().theme(), Default::default());
                let action = render(ui, DashboardData { gs: &gs, hidden_depots: &[], memory: None,
                    live: true, media: &media, planned: None }, &mut draft,
                    Context { access: Access::Loading, guidance: None, source: Source::Offline },
                    &mut board, &mut prefs, &mut service, None, Connections::default());
                assert!(action.is_none());
            };
            screen.settle(&mut draw);
            let composer = screen.rect("Keep my draft");
            screen.click(preferences, &mut draw);
            screen.whole("Dashboard preferences");
            screen.click("Expand", &mut draw);
            screen.key(Key::PageDown, &mut draw);
            screen.click("Restore", &mut draw);
            screen.click("Close", &mut draw);
            screen.click("Help", &mut draw);
            screen.whole("Search terms");
            screen.frame(vec![egui::Event::Text("shield".into())], &mut draw);
            screen.key(Key::PageDown, &mut draw);
            screen.whole("shield");
            screen.key(Key::Escape, &mut draw);
            assert_eq!(composer, screen.rect("Keep my draft"));
            assert_eq!(board.query, "shield");
        }
    }

    #[test]
    fn full_ask_opens_each_dashboard_record_without_a_selected_copy() {
        use crate::pages::ask::{self, AskAction, AskUi};
        for (label, target) in [
            ("Inspect current activity", Section::Current), ("Inspect Watch", Section::Watch),
            ("Inspect system", Section::Location), ("Inspect route", Section::Route),
            ("Inspect ship", Section::Ship), ("Inspect objective", Section::Objective),
        ] {
            let mut screen = Screen::new(1220., 705.);
            let media = Catalogue::load(&screen.ctx);
            let gs = GameState::default();
            let mut service = crate::assistant::AssistantService::default();
            let mut st = AskUi::default();
            st.input = "Unsent".into();
            let mut ai = Default::default();
            let mut opened = false;
            let mut draw = |ui: &mut Ui| {
                match ask::show(ui, &mut service, &mut st, &mut ai, &media, &gs, None, None) {
                    AskAction::Dashboard => opened = true,
                    AskAction::None => {}
                    _ => panic!("unexpected context action"),
                }
            };
            screen.settle(&mut draw);
            screen.click(icon::PLUS, &mut draw);
            for _ in 0..6 {
                if screen.find(label).is_some() { break; }
                screen.scroll(600., 565., -100., &mut draw);
            }
            screen.click(label, &mut draw);
            assert!(opened);
            assert!(screen.ctx.data_mut(|d| d.get_temp::<Section>(egui::Id::new("dashboard-details"))) == Some(target), "{label}");
            assert_eq!(st.input, "Unsent");
            assert!(service.selections.is_empty() && service.exchanges.is_empty());
        }
    }

    #[test]
    fn six_records_and_one_draft_are_reachable_across_both_context_dialogs() {
        use crate::pages::ask::{self, AskAction, AskUi};
        use crate::assistant::{AssistantService, Snapshot};
        for (width, height) in [(1220., 705.), (820., 600.)] {
            let mut screen = Screen::new(width, height);
            let media = Catalogue::load(&screen.ctx);
            let gs = GameState::default();
            let mut board = Board::default();
            let mut prefs = Preferences::default();
            let mut service = AssistantService::default();
            let mut st = AskUi::default();
            st.input = "Unsent question about my next stop".into();
            let mut ai = Default::default();
            let names = ["Current system", "Active objective", "Navigation", "Active ship",
                "Activity intelligence", "Operational Watch"];
            for (i, name) in names.into_iter().enumerate().rev() {
                service.selections.push(Snapshot {
                    name, value: format!("Record {i} {}", "long selected observation ".repeat(4)),
                    observed: 0, objective: None,
                });
            }
            let copies = |s: &AssistantService| s.selections.iter().map(Snapshot::line).collect::<Vec<_>>();
            let original = copies(&service);
            let full = std::cell::Cell::new(false);
            let mut draw = |ui: &mut Ui| {
                if full.get() {
                    assert!(matches!(ask::show(ui, &mut service, &mut st, &mut ai, &media, &gs, None, None), AskAction::None));
                } else {
                    let action = render(ui, DashboardData { gs: &gs, hidden_depots: &[], memory: None,
                        live: true, media: &media, planned: None }, &mut st.input,
                        Context { access: Access::Loading, guidance: None, source: Source::Offline },
                        &mut board, &mut prefs, &mut service, None, Connections::default());
                    if matches!(action, Some(Action::Open(Page::Ask))) { full.set(true); }
                    assert!(!matches!(action, Some(Action::Ask(_))));
                }
            };
            screen.settle(&mut draw);
            for general in [false, true] {
                assert_eq!(full.get(), general);
                screen.click(icon::PLUS, &mut draw);
                let back = screen.rect("Return to composer");
                let mut seen = [false; 6];
                for _ in 0..16 {
                    for (i, found) in seen.iter_mut().enumerate() {
                        *found |= screen.find(&format!("Record {i} ")).is_some();
                    }
                    if seen.iter().all(|found| *found) { break; }
                    screen.scroll(width / 2., height - 120., -115., &mut draw);
                }
                assert_eq!(seen, [true; 6], "full={general} width={width}");
                assert_eq!(back, screen.rect("Return to composer"));
                if general {
                    screen.click("Return to composer", &mut draw);
                } else {
                    screen.click("Open workspace", &mut draw);
                }
            }
            assert_eq!(st.input, "Unsent question about my next stop");
            assert_eq!(copies(&service), original);
            assert!(service.exchanges.is_empty());
        }
    }

    #[test]
    fn ask10_shared_interactions() {
        use crate::pages::ask::{self, AskAction, AskUi};
        let mut screen = Screen::new(1220., 705.);
        let media = Catalogue::load(&screen.ctx);
        let gs = GameState::default();
        let mut board = Board::default();
        let mut prefs = Preferences::default();
        let mut service = crate::assistant::AssistantService::screenshot_pending(false);
        let mut st = AskUi::default();
        let mut ai = Default::default();
        let full = std::cell::Cell::new(false);
        let route = crate::pages::navigation::PlannedRoute::new("Tour", String::new(), String::new(),
            vec![crate::pages::navigation::Waypoint {
                system: "Altair".into(), pos: None, star_class: None, jumps: 1,
                neutron: false, refuel: false, scoopable: None, value: None, note: String::new(),
            }]);
        let mut draw = |ui: &mut Ui| {
            if full.get() {
                if matches!(ask::show(ui, &mut service, &mut st, &mut ai, &media, &gs, None, Some(&route)), AskAction::Dashboard) {
                    full.set(false);
                }
            } else {
                let action = render(ui, DashboardData { gs: &gs, hidden_depots: &[], memory: None,
                    live: true, media: &media, planned: Some(&route) }, &mut st.input,
                    Context { access: Access::Loading, guidance: None, source: Source::Offline },
                    &mut board, &mut prefs, &mut service, None, Connections::default());
                if matches!(action, Some(Action::Open(Page::Ask))) { full.set(true); }
                assert!(!matches!(action, Some(Action::Ask(_))));
            }
        };
        screen.settle(&mut draw);
        screen.click("draft a follow-up", &mut draw);
        screen.frame(vec![egui::Event::Paste("Keep my draft".into())], &mut draw);
        screen.click(icon::PLUS, &mut draw);
        screen.whole("Context for your next message");
        screen.click("Attach Navigation", &mut draw);
        screen.whole("Remove · Altair");
        screen.click("Attach Operational Watch", &mut draw);
        screen.key(Key::Escape, &mut draw);
        screen.whole("Keep my draft");
        let closed_ship = screen.rect("Active ship");
        let watch = screen.rect("WATCH");
        screen.click("Conversation", &mut draw);
        screen.whole("Which survey evidence");
        assert_eq!(watch, screen.rect("WATCH"));
        screen.click("Open workspace", &mut draw);
        assert!(full.get());
        screen.whole("Which survey evidence");
        screen.whole("Keep my draft");
        assert!(screen.rect("Return to Dashboard").center().x > 900.);
        screen.click(icon::PLUS, &mut draw);
        screen.whole("Context for your next message");
        screen.whole("General Ask · Select records");
        assert!(screen.find("Open objective conversation").is_none());
        screen.click("Remove Operational Watch", &mut draw);
        screen.click("Remove · Altair", &mut draw);
        screen.whole("Attach Navigation");
        screen.click("Return to composer", &mut draw);
        screen.whole("Keep my draft");
        screen.click("Return to Dashboard", &mut draw);
        screen.click("Stop", &mut draw);
        screen.whole("Response stopped");
        screen.click("Hide conversation", &mut draw);
        assert!(screen.find("Which survey evidence").is_none());
        assert_eq!(closed_ship, screen.rect("Active ship"));
        screen.click("Conversation", &mut draw);
        screen.whole("Response stopped");
        screen.click("Open workspace", &mut draw);
        screen.click("Edit last question and retry", &mut draw);
        screen.whole("Replace your unsent draft");
        screen.click("Keep draft", &mut draw);
        screen.click("Return to Dashboard", &mut draw);
        screen.whole("Keep my draft");
        assert_eq!(st.input, "Keep my draft");
        assert!(service.exchanges[0].stopped);
    }

    #[test]
    fn ask10_evidence() {
        let mut screen = Screen::new(820., 600.);
        let media = Catalogue::load(&screen.ctx);
        let mut service = crate::assistant::AssistantService::screenshot_pending(true);
        let turn = &mut service.exchanges[0];
        turn.stopped = false;
        turn.answer = Some(Ok("Earlier answer".into()));
        turn.native_evidence.push("Original system".into());
        let mut draw = |ui: &mut Ui| {
            crate::pages::ask::render_exchanges(ui, &mut service, &media, true, &mut crate::pages::ask::AskAction::None);
        };
        screen.settle(&mut draw);
        assert!(screen.find("Original system").is_none());
        screen.click("Usage details", &mut draw);
        screen.whole("Original system");
    }

    #[test]
    fn neutron_transit_survives_route_clear_and_expires_on_arrival() {
        use nexus_journal::{Event, EventCtx, raw::scan_line};
        let mut gs = GameState::default();
        let mut delivered = nexus_model::Alerts::live();
        let apply = |gs: &mut GameState, line: &str, delivered: &mut nexus_model::Alerts| {
            let (ts, name) = scan_line(line).unwrap();
            gs.apply(&EventCtx { ts, name, line, live: true }, &Event::parse(name, line).unwrap(), delivered);
        };
        let start = r#"{"timestamp":"2026-12-10T19:25:02Z","event":"StartJump","JumpType":"Hyperspace","StarSystem":"Final Survey System","SystemAddress":912345679,"StarClass":"N"}"#;
        for _ in 0..2 { apply(&mut gs, start, &mut delivered); }
        assert_eq!(delivered.items.len(), 1);
        assert!(delivered.items[0].speech.as_ref().unwrap().contains("Neutron"));
        assert_eq!(delivered.items[0].detail, "Final Survey System");
        apply(&mut gs, r#"{"timestamp":"2026-12-10T19:25:03Z","event":"NavRouteClear"}"#, &mut delivered);
        assert_eq!(gs.approaching(), Some(("Final Survey System", "N", "In transit")));
        let items = watch::ordered(queue(&gs, &Source::Offline, true, &Connections::default(), None));
        assert_eq!(watch::visible(&items, &["Neutron star ahead"])[0].text, "Neutron star ahead");
        assert_eq!(gs.session.jumps, 0);
        let mut interrupted = GameState::default();
        let mut replay = nexus_model::Alerts::live();
        apply(&mut interrupted, start, &mut replay);
        apply(&mut interrupted, r#"{"timestamp":"2026-12-10T19:25:03Z","event":"Shutdown"}"#, &mut replay);
        assert!(interrupted.neutron_warning().is_none());
        assert_eq!(interrupted.session.jumps, 0);
        apply(&mut gs, r#"{"timestamp":"2026-12-10T19:25:04Z","event":"FSDJump","StarSystem":"Final Survey System","SystemAddress":912345679,"StarPos":[1,2,3],"JumpDist":15.0,"FuelUsed":1.0,"FuelLevel":15.0}"#, &mut delivered);
        apply(&mut gs, r#"{"timestamp":"2026-12-10T19:25:04Z","event":"FSDJump","StarSystem":"Final Survey System","SystemAddress":912345679,"StarPos":[1,2,3],"JumpDist":15.0,"FuelUsed":1.0,"FuelLevel":15.0}"#, &mut delivered);
        apply(&mut gs, start, &mut delivered);
        assert_eq!(gs.location.system, "Final Survey System");
        assert_eq!(gs.session.jumps, 1);
        assert!(gs.neutron_warning().is_none());
        assert!(queue(&gs, &Source::Offline, true, &Connections::default(), None).iter().all(|i| i.text != "Neutron star ahead"));
    }

    #[test]
    fn legal_watch_priority_and_quiet_docked_status() {
        let mut gs = GameState::default();
        gs.liabilities.push(nexus_model::state::Liability {
            faction: "Fixture".into(), offense: "recklessFlying".into(), location: "Port".into(),
            at: Timestamp(100), bounty: false, incurred: 1000, remaining: 1000,
        });
        let source = Source::Reading {
            data: std::sync::Arc::new(nexus_journal::companion::Status {
                flags: nexus_journal::companion::flags::DOCKED, ..Default::default()
            }), received: Timestamp(100), process: Some(true), retained: Some("No recent update"),
        };
        let notices = queue(&gs, &source, true, &Connections::default(), None);
        assert!(notices.iter().any(|a| a.text == "Outstanding fine" && a.severity == "Immediate"));
        assert!(!notices.iter().any(|a| a.text == "Ship telemetry unverified"));
        let mut b = Board::default();
        reconcile_watch(&mut b, &gs, None, None);
        b.acknowledged = vec!["Outstanding fine", "Low fuel"];
        reconcile_watch(&mut b, &gs, None, None);
        assert_eq!(b.acknowledged.len(), 2);
        gs.liabilities[0].remaining = 500;
        reconcile_watch(&mut b, &gs, None, None);
        assert_eq!(b.acknowledged, ["Low fuel"]);
    }

    #[test]
    fn acknowledgements_follow_the_reported_mission_station_and_ship() {
        let mut gs = GameState::default();
        gs.location.docked = true;
        gs.location.system_address = 1;
        gs.location.system = "Sol".into();
        let mut station = nexus_model::location::StationInfo::default();
        station.system_address = 1;
        station.system = "Sol".into();
        station.name = "Port".into();
        gs.location.station = Some(station);
        let mut b = Board::default();
        let first = Some(egui::Id::new(1));
        let next = Some(egui::Id::new(2));
        reconcile_watch(&mut b, &gs, first, Some(7));
        b.acknowledged = vec!["Mission blocked", "Cartography held", "Low fuel", "Route request failed"];
        reconcile_watch(&mut b, &gs, first, Some(7));
        assert_eq!(b.acknowledged.len(), 4);
        reconcile_watch(&mut b, &gs, first, Some(8));
        assert!(!b.acknowledged.contains(&"Route request failed"));
        reconcile_watch(&mut b, &gs, next, Some(8));
        assert_eq!(b.acknowledged, ["Cartography held", "Low fuel"]);
        gs.location.station.as_mut().unwrap().market_id = 45;
        reconcile_watch(&mut b, &gs, next, Some(8));
        assert_eq!(b.acknowledged, ["Low fuel"]);
        b.acknowledged.push("Cartography held");
        gs.location.hyperspace = true;
        reconcile_watch(&mut b, &gs, next, Some(8));
        assert_eq!(b.acknowledged, ["Low fuel"]);
        gs.fleet.current_ship_id = Some(42);
        reconcile_watch(&mut b, &gs, next, Some(8));
        assert!(b.acknowledged.is_empty());
    }

    #[test]
    fn watch_queue_interactions() {
        let mut screen = Screen::new(1220., 705.);
        let mut gs = GameState::default();
        gs.fleet.current_ship_id = Some(7);
        gs.fleet.ships.insert(7, nexus_model::fleet::Ship::new(7, "krait_light"));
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
        use nexus_journal::companion::flags::{LOW_FUEL, OVER_HEATING};
        let flags = std::cell::Cell::new(LOW_FUEL | OVER_HEATING);
        let navigated = std::cell::Cell::new(false);
        let mut draw = |ui: &mut Ui| {
            let mut st = nexus_journal::companion::Status {
                timestamp: Timestamp::now(),
                ..Default::default()
            };
            st.flags = flags.get();
            let source = Source::Reading {
                data: std::sync::Arc::new(st),
                received: Timestamp::now(),
                process: Some(true),
                retained: None,
            };
            let action = render(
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
                None,
                Connections::default(),
            );
            if matches!(action, Some(Action::InspectNavigation(crate::pages::navigation::Reveal::Fuel))) {
                navigated.set(true);
            }
        };
        screen.settle(&mut draw);
        screen.whole("2 immediate");
        screen.click("Low fuel", &mut draw);
        screen.whole("Status · low fuel");
        screen.click("Evidence & lifecycle", &mut draw);
        screen.whole("EVIDENCE REGISTER");
        screen.click("Priority policy", &mut draw);
        screen.whole("Information");
        screen.click("Attention queue", &mut draw);
        screen.whole("Status · low fuel");
        flags.set(LOW_FUEL);
        screen.settle(&mut draw);
        screen.whole("Status · low fuel");
        flags.set(OVER_HEATING);
        screen.settle(&mut draw);
        screen.rect("Observation no longer reported");
        let pick = screen.text.iter().rev().find(|t| t.0 == "Overheating").unwrap().1;
        screen.click_at(pick.center(), &mut draw);
        screen.whole("Status · overheating");
        screen.click("Acknowledge", &mut draw);
        screen.whole("Acknowledged · unresolved");
        screen.key(Key::Escape, &mut draw);
        screen.whole("1 immediate");
        for (detail, tab, marker, watch_tab, watch_marker) in [
            ("Active ship", "Flight systems", "POWER & PROTECTION", "Priority policy", "Information"),
            ("NAVIGATION", "Fuel & refueling", "FUEL & RANGE", "Evidence & lifecycle", "EVIDENCE REGISTER"),
        ] {
            screen.click(detail, &mut draw);
            screen.click(tab, &mut draw);
            screen.whole(marker);
            screen.click("Watch · Immediate · Overheating", &mut draw);
            screen.click(watch_tab, &mut draw);
            screen.whole(watch_marker);
            screen.click("Back to details", &mut draw);
            screen.whole(marker);
            screen.click("Watch · Immediate · Overheating", &mut draw);
            screen.whole("SELECTED OBSERVATION");
            screen.whole("Status · overheating");
            screen.whole("Acknowledged · unresolved");
            screen.click("Back to details", &mut draw);
            screen.whole(marker);
            screen.key(Key::Escape, &mut draw);
        }
        screen.click("WATCH", &mut draw);
        screen.whole("Acknowledged · unresolved");
        screen.key(Key::Escape, &mut draw);
        assert!(screen.ctx.memory(|m| m.focused().is_some()));
        flags.set(LOW_FUEL);
        screen.settle(&mut draw);
        screen.key(Key::Enter, &mut draw);
        screen.click("Inspect Navigation", &mut draw);
        assert!(navigated.get());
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
                None,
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
        screen.click("NAVIGATION", &mut draw);
        screen.click("Fuel & refueling", &mut draw);
        screen.click("Watch · Immediate · Low fuel", &mut draw);
        screen.click("Back to details", &mut draw);
        screen.whole("FUEL & RANGE");
        screen.key(Key::Escape, &mut draw);
        toolbar(&screen.ctx, false, true);
        screen.settle(&mut draw);
        screen.whole("Connections & services");
        screen.click("Watch · Immediate · Low fuel", &mut draw);
        screen.click("Back to details", &mut draw);
        screen.whole("Connections & services");
        screen.key(Key::Escape, &mut draw);
        screen.click("CURRENT SYSTEM", &mut draw);
        screen.click("Evidence", &mut draw);
        screen.click("Watch · Immediate · Low fuel", &mut draw);
        screen.click("Back to details", &mut draw);
        screen.key(Key::PageDown, &mut draw);
        screen.rect("INTERPRETATION RULES");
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
