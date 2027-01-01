use super::fieldwork as field;
mod priorities;
mod discovery;
use crate::jobs::Slot;
use crate::pages::navigation::PlannedRoute;
use crate::theme::{display, pal, size};
use crate::tours::{self, Tour, limits};
use crate::widgets::{self, GAP, Steps, badge, bar, card, card_tinted, cards, empty, footnote, kv, short_credits, th};
use egui::{Grid, RichText, Sense, Ui};
use egui_extras::{Column, TableBuilder};
use egui_phosphor::regular as icon;
use nexus_model::exploration::{interesting_with, ScienceLimits, Body, BodyKind, DataStatus, FssSignal, Interest, SystemScan};
use nexus_model::GameState;
use nexus_spansh::RichesRouteRequest;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tab {
    #[default]
    Current,
    Find,
    Unsold,
    History,
    Codex,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HistoryFilter {
    #[default]
    All,
    Unsold,
    Sold,
    NotSellable,
    Lost,
}

/// Which bodies a Road to Riches tour looks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BodyFilter {
    #[default]
    All,
    EarthLike,
    Ammonia,
    RockyHmc,
}

/// "Find valuable bodies": Spansh's Road to Riches.
pub struct FindBodies {
    kind: BodyFilter,
    from: String,
    radius: u32,
    systems: u32,
    /// Least a body must be worth (all valuable bodies only), cr.
    min_value: u64,
    /// Furthest a body may be from the arrival star, ls.
    max_ls: u32,
    /// Rank by the DSS mapping value.
    mapping: bool,
    /// Jump range, ly (0 = the current ship's).
    range: f64,
    /// The ship's range `range` was last set to: while it holds that, it follows the ship you fly.
    auto_range: f64,
    job: Slot<Result<Tour, String>>,
    searched: Option<RichesRouteRequest>,
    /// Search on the first frame (screenshot runs: `--tab find`).
    autorun: bool,
}

impl Default for FindBodies {
    fn default() -> Self {
        FindBodies {
            kind: BodyFilter::All,
            from: String::new(),
            radius: 50,
            systems: 25,
            min_value: 1_000_000,
            max_ls: 50_000,
            mapping: true,
            range: 0.0,
            auto_range: 0.0,
            job: Slot::default(),
            searched: None,
            autorun: false,
        }
    }
}

#[derive(Default)]
pub struct ExplorationUi {
    pub tab: Tab,
    pub selected_body: Option<u32>,
    /// Show this system instead of the current one (from the unsold list).
    pub system: Option<u64>,
    pub history: HistoryFilter,
    pub find: FindBodies,
    discovery: discovery::Search,
    /// A body was just picked: in a narrow window its details (above the table) scroll into view.
    reveal: bool,
    query: String,
    bio_only: bool,
    terraformable: bool,
    filter_system: Option<u64>,
    priorities: priorities::Options,
    science: ScienceLimits,
    research: research::Research,
    receipt: Option<(nexus_journal::Timestamp, i64)>,
}

impl ExplorationUi {
    pub(crate) fn inspect_body(&mut self, address: u64, body: u32) {
        self.tab = Tab::Current;
        self.system = Some(address);
        self.filter_system = Some(address);
        self.query.clear();
        self.bio_only = false;
        self.terraformable = false;
        self.selected_body = Some(body);
        self.reveal = true;
    }

    pub(crate) fn follow_current(&mut self) {
        self.system = None;
        self.selected_body = None;
        self.reveal = false;
    }

    pub(crate) fn inspect_sales(&mut self, sale: Option<(nexus_journal::Timestamp, i64)>) {
        self.tab = if sale.is_some() { Tab::History } else { Tab::Unsold };
        self.receipt = sale;
    }

    pub fn retire_commander_results(&mut self) {
        self.receipt = None;
        self.research = Default::default();
        self.selected_body = None;
        self.system = None;
        self.reveal = false;
        self.find = FindBodies::default();
        self.discovery = Default::default();
        self.filter_system = None;
        self.priorities = Default::default();
    }

    /// Opens on a tab by name (`find`, `history`, `unsold`); `autorun` starts the Find search on
    /// the first frame (screenshot runs).
    pub fn new(tab: Option<&str>, autorun: bool) -> Self {
        let tab = match tab {
            Some("find") => Tab::Find,
            Some("history") => Tab::History,
            Some("unsold") => Tab::Unsold,
            _ => Tab::Current,
        };
        let mut ui = ExplorationUi { tab, ..Default::default() };
        ui.find.autorun = autorun && tab == Tab::Find;
        ui
    }
}

/// Returns a route to follow when the commander picks one.
pub fn show(ui: &mut Ui, gs: &GameState, st: &mut ExplorationUi, high_value: i64, spansh: &nexus_spansh::Spansh, rt: &tokio::runtime::Handle) -> Option<PlannedRoute> {
    let mut follow = None;
    ui.horizontal_wrapped(|ui| {
        if let Some(t) = widgets::tabs(ui, st.tab, &[(Tab::Current, "Current system"), (Tab::Find, "Find valuable bodies"), (Tab::Unsold, "Unsold data"), (Tab::History, "History"), (Tab::Codex, "Codex")]) {
            st.tab = t;
            if t == Tab::Current {
                st.follow_current();
            }
        }
        ui.scope(|ui| {
            let ex = &gs.exploration;
            let unsold = ex.unsold().count();
            if unsold > 0 {
                ui.label(RichText::new(format!("{unsold} unsold · {}", short_credits(ex.unsold_value()))).font(display(size::CALLOUT)).color(pal::gold()));
            } else if let Some(s) = ex.last_sale() {
                ui.label(RichText::new(format!("All sold · last sale {} · {}", s.ts.to_local_string("%d %b"), short_credits(s.earnings))).font(display(size::CALLOUT)).color(pal::dim()));
            }
        });
    });
    ui.add_space(GAP);
    match st.tab {
        Tab::Current => {
            let addr = st.system.or(gs.exploration.current);
            // Each system starts with its own scroll origin.
            egui::ScrollArea::vertical().id_salt(("current-system", addr)).auto_shrink([false, false]).show(ui, |ui| match addr.and_then(|a| gs.exploration.systems.get(&a)) {
                Some(sys) => system_view(ui, gs, sys, st, high_value),
                None => nothing_scanned(ui, gs, None, st),
            });
        }
        Tab::Find => {
            egui::ScrollArea::vertical().id_salt("find-bodies").auto_shrink([false, false]).show(ui, |ui| {
                st.discovery.show(ui, gs);
                follow = find_bodies(ui, gs, &mut st.find, spansh, rt);
            });
        }
        Tab::Unsold => {
            field::survey_receipts(ui, gs);
            systems_list(ui, gs.exploration.unsold().collect(), st, "No unsold cartographic data.")
        }
        Tab::History => history(ui, gs, st),
        Tab::Codex => codex(ui, gs, st),
    }
    follow
}

/// The current system has nothing scanned: say why the numbers are empty and where to go instead. With signals to
/// list under it, as a card; alone, as the page's message.
fn nothing_scanned(ui: &mut Ui, gs: &GameState, sys: Option<&SystemScan>, st: &mut ExplorationUi) {
    let origin = crate::station::departure(gs);
    let name = sys.map(|s| s.name.as_str()).or(origin).unwrap_or("an unconfirmed system");
    let here = origin.is_some() && sys.is_none_or(|s| s.address == gs.location.system_address);
    let populated = here && gs.location.info.population > 0;
    let (title, hint) = if populated {
        (
            format!("{name} is populated"),
            match sys.and_then(|s| s.fss_body_count).filter(|n| *n > 0) {
                Some(n) => format!("Discovery scan recorded {n} bodies. Open the FSS to resolve individual bodies and their discovery flags."),
                None => "No individual body scans recorded here. Use the FSS to check discovery flags or Find valuable bodies to plan a tour.".into(),
            },
        )
    } else {
        (
            format!("Nothing scanned in {name} yet"),
            match sys.and_then(|s| s.fss_body_count) {
                Some(n) if n > 0 => format!("{n} bodies detected by the discovery scan. Open the FSS to resolve them: values, signals and first-discovery flags appear here as you scan."),
                _ => "Honk (discovery scan) and open the FSS: every body appears here as you resolve it.".to_string(),
            },
        )
    };
    if sys.is_some_and(|s| !s.signals.is_empty()) {
        card_tinted(ui, icon::PLANET, &title, pal::teal(), |ui| {
            ui.add(egui::Label::new(RichText::new(&hint).color(pal::dim())).wrap());
            ui.add_space(8.0);
            if widgets::primary_button(ui, &format!("{} Find valuable bodies", icon::MAGNIFYING_GLASS)).clicked() {
                st.tab = Tab::Find;
            }
        });
        return;
    }
    empty(ui, icon::PLANET, &title, &hint);
    ui.vertical_centered(|ui| {
        if widgets::primary_button(ui, &format!("{} Find valuable bodies", icon::MAGNIFYING_GLASS)).clicked() {
            st.tab = Tab::Find;
        }
    });
}

fn status_badge(ui: &mut Ui, s: &SystemScan) -> egui::Response {
    match s.status() {
        DataStatus::Unsold => badge(ui, "Unsold", pal::gold()),
        DataStatus::Sold(ts) => badge(ui, &format!("Sold {}", ts.to_local_string("%d %b")), pal::good()),
        DataStatus::SoldThenUnsold(ts) => badge(ui, "Partly sold", pal::gold()).on_hover_text(format!(
            "Sold on {}. What you scanned or mapped here since isn't sold yet: about {}, and only that counts as unsold. Value is the whole system's.",
            ts.to_local_string("%d %b"),
            short_credits(s.unsold_value())
        )),
        DataStatus::SoldThenLost(ts) => badge(ui, &format!("Sold {}", ts.to_local_string("%d %b")), pal::good())
            .on_hover_text("What you scanned or mapped here after that sale was lost when the ship was destroyed."),
        DataStatus::NotSellable => badge(ui, "Not sellable", pal::warn())
            .on_hover_text("Scanned before a sale that Universal Cartographics didn't buy. The game keeps refusing it, so it's left out of unsold totals."),
        DataStatus::Lost => badge(ui, "Lost", pal::bad()).on_hover_text("Unsold when the ship was destroyed."),
    }
}

/// Every system with scans, and what became of the data.
fn history(ui: &mut Ui, gs: &GameState, st: &mut ExplorationUi) {
    let ex = &gs.exploration;
    if let Some(key) = st.receipt {
        ui.horizontal_wrapped(|ui| {
            let mut rows = ex.sales.iter().filter(|s| (s.ts, s.earnings) == key);
            if let (Some(s), None) = (rows.next(), rows.next()) {
                ui.strong(format!("Cartography sale · {} · {}", s.ts.to_local_string("%d %b %Y %H:%M:%S"), widgets::credits(s.earnings)));
                ui.label(format!("Systems reported · {}", s.systems));
            } else { ui.label("The selected sale cannot be identified uniquely."); }
            if ui.button("Dismiss").clicked() { st.receipt = None; }
        });
    }
    field::survey_receipts(ui, gs);
    if !ex.sales.is_empty() {
        ui.collapsing("Cartography receipts", |ui| {
            egui::ScrollArea::vertical().id_salt("map-sales").max_height(180.0).show_rows(ui, 22.0, ex.sales.len(), |ui, rows| {
                for i in rows {
                    let sale = &ex.sales[ex.sales.len() - 1 - i];
                    let when = if sale.ts.is_zero() { "Unknown time".into() } else { sale.ts.to_local_string("%d %b %Y %H:%M:%S") };
                    ui.add(egui::Label::new(format!("{when} · {} · {} systems", widgets::credits(sale.earnings), sale.systems)).truncate());
                }
            });
        });
    }
    let all: Vec<&SystemScan> = ex.history().collect();
    if all.is_empty() {
        empty(ui, icon::CLOCK_COUNTER_CLOCKWISE, "No scans yet", "Every system you scan is listed here, sold or not.");
        return;
    }
    let count = |f: HistoryFilter| all.iter().filter(|s| keep(f, s.status())).count();
    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new(format!("{} systems scanned · {} sales · {} earned", all.len(), ex.sales.len(), short_credits(ex.sold_total)))
                .font(display(size::HEADLINE))
                .color(pal::gold()),
        );
    });
    ui.add_space(6.0);
    let mut options = vec![
        (HistoryFilter::All, format!("All {}", all.len())),
        (HistoryFilter::Unsold, format!("Unsold {}", count(HistoryFilter::Unsold))),
        (HistoryFilter::Sold, format!("Sold {}", count(HistoryFilter::Sold))),
        (HistoryFilter::NotSellable, format!("Not sellable {}", count(HistoryFilter::NotSellable))),
    ];
    let lost = count(HistoryFilter::Lost);
    if lost > 0 {
        options.push((HistoryFilter::Lost, format!("Lost {lost}")));
    }
    let opts: Vec<(HistoryFilter, &str)> = options.iter().map(|(f, l)| (*f, l.as_str())).collect();
    widgets::segmented(ui, &mut st.history, &opts);
    if st.history == HistoryFilter::NotSellable {
        footnote(ui, "Data scanned before a sale that Universal Cartographics didn't buy. The game keeps refusing it, so it's left out of unsold totals.");
    }
    ui.add_space(6.0);
    let mut list: Vec<&SystemScan> = all.into_iter().filter(|s| keep(st.history, s.status())).collect();
    list.sort_by_key(|s| std::cmp::Reverse(s.last_visit));
    if list.is_empty() {
        empty(ui, icon::CHECK_CIRCLE, "Nothing here", "");
        return;
    }
    if ui.available_width() < 770.0 {
        egui::ScrollArea::vertical().id_salt("history-compact").auto_shrink([false, false]).show(ui, |ui| {
            let columns = field::Columns::new(ui, &[("System", 180.0), ("Bodies", 64.0), ("Value", 100.0), ("Data", 114.0), ("Last visit", 124.0)]);
            columns.header(ui, |ui, _, title| th(ui, title));
            field::rows(ui, "history-rows", list.len(), if columns.compact { 100.0 } else { 32.0 }, |ui, index| {
                let s = list[index];
                if field::selectable(ui, ("history", s.address), &s.name, false, |ui| {
                    columns.row(ui, |ui, col| match col {
                        0 => { ui.label(&s.name); }
                        1 => { ui.label(s.scanned_bodies().to_string()); }
                        2 => { ui.colored_label(pal::gold(), short_credits(s.value())); }
                        3 => { status_badge(ui, s); }
                        _ => { ui.colored_label(pal::dim(), s.last_visit.to_local_string("%d %b %H:%M")); }
                    });
                }) {
                    st.system = Some(s.address);
                    st.selected_body = None;
                    st.tab = Tab::Current;
                }
            });
        });
    } else {
        TableBuilder::new(ui)
            .id_salt("history")
            .striped(true)
            .resizable(false)
            .sense(Sense::click())
            .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
            .column(Column::initial(280.0).at_least(160.0).clip(true))
            .column(Column::initial(70.0))
            .column(Column::initial(100.0))
            .column(Column::initial(130.0))
            .column(Column::remainder())
            .header(30.0, |mut h| {
                for t in ["System", "Bodies", "Value", "Data", "Last visit"] {
                    h.col(|ui| th(ui, t));
                }
            })
            .body(|body| {
                body.rows(30.0, list.len(), |mut row| {
                    let s = list[row.index()];
                    row.col(|ui| {
                        ui.label(&s.name);
                    });
                    row.col(|ui| {
                        ui.label(s.scanned_bodies().to_string());
                    });
                    row.col(|ui| {
                        ui.label(RichText::new(short_credits(s.value())).color(pal::gold()));
                    });
                    row.col(|ui| {
                        status_badge(ui, s);
                    });
                    row.col(|ui| {
                        ui.label(RichText::new(s.last_visit.to_local_string("%d %b %H:%M")).color(pal::dim()));
                    });
                    if row.response().clicked() {
                        st.system = Some(s.address);
                        st.selected_body = None;
                        st.tab = Tab::Current;
                    }
                });
            });
    }
}

fn keep(f: HistoryFilter, s: DataStatus) -> bool {
    match f {
        HistoryFilter::All => true,
        HistoryFilter::Unsold => matches!(s, DataStatus::Unsold | DataStatus::SoldThenUnsold(_)),
        HistoryFilter::Sold => matches!(s, DataStatus::Sold(_) | DataStatus::SoldThenLost(_)),
        HistoryFilter::NotSellable => s == DataStatus::NotSellable,
        HistoryFilter::Lost => s == DataStatus::Lost,
    }
}

/// Road to Riches: a tour of systems with valuable bodies to scan.
fn tour_origin<'a>(gs: &'a GameState, typed: &'a str) -> Option<&'a str> {
    match typed.trim() {
        "" => crate::station::departure(gs),
        explicit => Some(explicit),
    }
}

fn find_bodies(ui: &mut Ui, gs: &GameState, f: &mut FindBodies, spansh: &nexus_spansh::Spansh, rt: &tokio::runtime::Handle) -> Option<PlannedRoute> {
    tours::follow_range(&mut f.range, &mut f.auto_range, gs);
    let mut follow = None;
    card_tinted(ui, icon::COINS, "Find valuable bodies", pal::gold(), |ui| {
        ui.add(
            egui::Label::new(
                RichText::new("A tour of systems with bodies worth scanning: Earth-likes, water and ammonia worlds, terraformables (Spansh's Road to Riches). Spansh skips populated systems, so from the bubble the search widens until it finds some.")
                    .color(pal::dim()),
            )
            .wrap(),
        );
        ui.add_space(10.0);
        // The simple surface: from where, what, go. Every setting is in the bar under it.
        let busy = f.job.busy();
        let mut search = std::mem::take(&mut f.autorun);
        let departure = crate::station::departure(gs);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(10.0, 10.0);
            ui.add(egui::TextEdit::singleline(&mut f.from).hint_text(departure.map_or_else(|| "Enter starting system".to_owned(), |s| format!("From {s}"))).desired_width(200.0).margin(egui::Margin::symmetric(10, 6)))
                .on_hover_text("Where the tour starts: empty for where you are now.");
            widgets::segmented(ui, &mut f.kind, &[(BodyFilter::All, "All valuable"), (BodyFilter::EarthLike, "Earth-likes"), (BodyFilter::Ammonia, "Ammonia worlds"), (BodyFilter::RockyHmc, "Rocky & metal-rich")]);
            let label = if busy { format!("{} Searching…", icon::HOURGLASS) } else { format!("{} Search", icon::MAGNIFYING_GLASS) };
            search |= ui.add_enabled_ui(!busy && (departure.is_some() || !f.from.trim().is_empty()), |ui| widgets::primary_button(ui, &label)).inner.clicked();
            if busy {
                ui.spinner();
            }
        });
        ui.add_space(10.0);
        if let Some(note) = tours::range_note(gs, f.range) { ui.small(note); }
        let ship = gs.fleet.current().map(|s| s.type_name.clone()).filter(|n| !n.is_empty()).map_or_else(|| "your ship".to_string(), |n| format!("your {n}"));
        widgets::settings_bar(ui, |bar| {
            bar.field("Within", "How far from the start Spansh looks, up to 1,000 ly. When it finds nothing (it skips populated systems), the search widens by itself.", |ui| {
                widgets::whole(ui, &mut f.radius, limits::RADIUS_LY, Steps::Through(&[10.0, 25.0, 50.0, 100.0, 250.0, 500.0, 1000.0]), " ly");
            });
            bar.field("Stops", "Systems in the tour: Spansh plans up to 2,000.", |ui| {
                widgets::whole(ui, &mut f.systems, limits::SYSTEMS, Steps::Through(&[5.0, 10.0, 25.0, 50.0, 100.0, 250.0, 500.0, 1000.0, 2000.0]), "");
            });
            bar.field("Jump range", &format!("Follows {ship}'s range until you change it. Spansh plans with 10 to 100 ly."), |ui| {
                widgets::number(ui, &mut f.range, limits::RANGE_LY, Steps::By(1.0), 1, " ly");
            });
            if f.kind == BodyFilter::All {
                bar.field("Bodies worth at least", "Bodies worth less than this are left out of the tour.", |ui| {
                    let mut m = f.min_value as f64 / 1e6;
                    if widgets::number(ui, &mut m, 0.0..=50.0, Steps::Through(&[0.25, 0.5, 1.0, 2.0, 3.0, 5.0, 10.0, 20.0, 50.0]), 2, " M Cr").changed() {
                        f.min_value = (m * 1e6).round() as u64;
                    }
                });
            }
            bar.field("Furthest from the star", "Bodies further out take long to reach in supercruise.", |ui| {
                widgets::whole(ui, &mut f.max_ls, 100..=1_000_000, Steps::Through(&[1000.0, 2500.0, 5000.0, 10_000.0, 25_000.0, 50_000.0, 100_000.0, 250_000.0, 500_000.0, 1_000_000.0]), " ls");
            });
            bar.field("Values", "What a body is worth to you: once mapped with the Detailed Surface Scanner, or from the FSS scan alone (quicker, but it pays much less).", |ui| {
                widgets::segmented(ui, &mut f.mapping, &[(true, "If I map them"), (false, "Scan only")]);
            });
        });
        let Some(from) = tour_origin(gs, &f.from) else {
            f.searched = None;
            f.job = Slot::default();
            ui.label("Enter a starting system or wait for a journal location.");
            return;
        };
        let from = from.to_owned();
        let range = f.range.clamp(*limits::RANGE_LY.start(), *limits::RANGE_LY.end());
        let base = match f.kind {
            BodyFilter::All => RichesRouteRequest::road_to_riches(from, range).min_value(f.min_value),
            BodyFilter::EarthLike => RichesRouteRequest::earth_likes(from, range),
            BodyFilter::Ammonia => RichesRouteRequest::ammonia_worlds(from, range),
            BodyFilter::RockyHmc => RichesRouteRequest::rocky_hmc(from, range),
        };
        let req = base.radius(f.radius).max_results(f.systems).max_distance(f.max_ls).use_mapping_value(f.mapping);
        if f.searched.as_ref() != Some(&req) {
            f.searched = None;
            f.job = Slot::default();
        }
        f.job.tick_result();
        if search && !f.job.busy() && !req.from.is_empty() {
            let sp = spansh.clone();
            f.searched = Some(req.clone());
            f.job = Slot::default();
            f.job.run_async(ui.ctx(), rt, async move { tours::riches(&sp, req).await });
        }
        ui.add_space(10.0);
        match &f.job.last {
            None => {}
            Some(Err(e)) => {
                ui.add(egui::Label::new(RichText::new(format!("{} {e}", icon::WARNING_CIRCLE)).color(pal::bad())).wrap());
            }
            Some(Ok(t)) if t.is_empty() => {
                empty(
                    ui,
                    icon::PLANET,
                    &format!("Nothing worth scanning within {} ly", t.radius),
                    "Spansh skips populated systems and found no bodies that match, even with the search widened. Lower \"Bodies worth at least\", or start from somewhere further out.",
                );
            }
            Some(Ok(t)) => follow = tour_results(ui, t, f.mapping),
        }
        ui.add_space(2.0);
        ui.label(RichText::new("Route data © Spansh (spansh.co.uk)").size(size::CAPTION).color(pal::faint()));
    });
    follow
}

/// The systems of a Road to Riches tour and the bodies to scan in each.
fn tour_results(ui: &mut Ui, t: &Tour, mapping: bool) -> Option<PlannedRoute> {
    let mut follow = None;
    let stops: Vec<_> = t.route.systems.iter().filter(|s| !s.bodies.is_empty()).collect();
    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new(format!(
                "{} systems · {} bodies · ~{} {} · about {} jumps",
                stops.len(),
                t.route.body_count(),
                short_credits(t.route.total_value() as i64),
                if mapping { "if you map them" } else { "from FSS scans" },
                t.route.total_jumps()
            ))
            .font(display(size::HEADLINE))
            .color(pal::gold()),
        );
        if widgets::primary_button(ui, &format!("{} Follow this route", icon::NAVIGATION_ARROW)).on_hover_text("Opens the route in Navigation. Copying the next system follows your clipboard preference.").clicked() {
            follow = Some(t.planned("Road to riches"));
        }
        ui.hyperlink_to(format!("{} Open on Spansh", icon::ARROW_SQUARE_OUT), &t.web_url);
    });
    if let Some(asked) = t.widened_from {
        ui.add(egui::Label::new(RichText::new(format!("{} Nothing within {asked} ly (Spansh skips populated systems), so the search was widened to {} ly.", icon::INFO, t.radius)).color(pal::warn())).wrap());
    }
    ui.add_space(6.0);
    field::table_view(ui, "tour-columns", 690.0, |ui| {
        Grid::new("riches").max_col_width(ui.available_width()).num_columns(5).striped(true).spacing([14.0, 8.0]).show(ui, |ui| {
            for h in ["#", "System", "Jumps", "Value", "Bodies to scan"] {
                th(ui, h);
            }
            ui.end_row();
            for (i, s) in stops.iter().enumerate() {
                ui.label(RichText::new((i + 1).to_string()).color(pal::faint()));
                if ui.link(RichText::new(&s.name).color(pal::text())).on_hover_text("Click to copy").clicked() {
                    ui.ctx().copy_text(s.name.clone());
                }
                ui.label(RichText::new(s.jumps.to_string()).color(pal::dim()));
                ui.label(RichText::new(short_credits(s.value() as i64)).color(pal::gold()));
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    for b in &s.bodies {
                        let short = b.name.strip_prefix(&s.name).map(str::trim).filter(|n| !n.is_empty()).unwrap_or(&b.name);
                        let kind = b.subtype.as_deref().unwrap_or("Body");
                        let terra = if b.is_terraformable { " (terraformable)" } else { "" };
                        ui.add(egui::Label::new(RichText::new(format!("{short} · {kind}{terra} · {:.0} ls · {}", b.distance_to_arrival, short_credits(b.exploration_value() as i64))).color(pal::dim())).wrap());
                    }
                });
                ui.end_row();
            }
        });
    });
    follow
}

fn systems_list(ui: &mut Ui, mut list: Vec<&SystemScan>, st: &mut ExplorationUi, empty_text: &str) {
    if list.is_empty() {
        empty(ui, icon::CHECK_CIRCLE, empty_text, "");
        return;
    }
    list.sort_by_key(|s| std::cmp::Reverse(s.unsold_value()));
    let total: i64 = list.iter().map(|s| s.unsold_value()).sum();
    ui.label(RichText::new(format!("{} systems · {}", list.len(), short_credits(total))).font(display(size::HEADLINE)).color(pal::gold()));
    if list.iter().any(|s| s.sold_at.is_some()) {
        footnote(
            ui,
            "Where you sold data before, only what you scanned or mapped since counts. A planet mapped after you sold its scan counts at its full mapped value: what Universal Cartographics pays for it then isn't known.",
        );
    }
    ui.add_space(4.0);
    field::table_view(ui, "systems_list-columns", 765.0, |ui| {
        TableBuilder::new(ui)
            .striped(true)
            .resizable(false)
            .sense(Sense::click())
            .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
            .column(Column::initial(280.0).at_least(160.0).clip(true))
            .column(Column::initial(80.0))
            .column(Column::initial(110.0))
            .column(Column::initial(110.0))
            .column(Column::remainder())
            .header(30.0, |mut h| {
                for t in ["System", "Bodies", "Value", "If mapped", "Last visit"] {
                    h.col(|ui| th(ui, t));
                }
            })
            .body(|body| {
                body.rows(30.0, list.len(), |mut row| {
                    let s = list[row.index()];
                    row.col(|ui| {
                        ui.label(&s.name);
                    });
                    row.col(|ui| {
                        ui.label(s.unsold_bodies().to_string());
                    });
                    row.col(|ui| {
                        ui.label(RichText::new(short_credits(s.unsold_value())).color(pal::gold()));
                    });
                    row.col(|ui| {
                        ui.label(short_credits(s.unsold_potential_value()));
                    });
                    row.col(|ui| {
                        ui.label(RichText::new(s.last_visit.to_local_string("%d %b %H:%M")).color(pal::dim()));
                    });
                    if row.response().clicked() {
                        st.system = Some(s.address);
                        st.selected_body = None;
                        st.tab = Tab::Current;
                    }
                });
            });
    });
}

fn system_view(ui: &mut Ui, gs: &GameState, sys: &SystemScan, st: &mut ExplorationUi, high_value: i64) {
    if sys.bodies.values().all(|b| b.kind == BodyKind::BeltCluster) {
        // Nothing scanned: four cards of zeros would only look broken.
        if st.system.is_some() && Some(sys.address) != gs.exploration.current && widgets::button(ui, &format!("{} Back to the current system", icon::ARROW_U_UP_LEFT)).clicked() {
            st.follow_current();
        }
        nothing_scanned(ui, gs, Some(sys), st);
        priorities::show(ui, sys, st, high_value);
        signals_panel(ui, sys, sys.address == gs.location.system_address);
        return;
    }
    let scanned = sys.scanned_bodies();
    let total = sys.fss_body_count.unwrap_or(0) as usize;
    let mapped = sys.bodies.values().filter(|b| b.kind == BodyKind::Planet && b.mapped).count();
    let geo: u32 = sys.bodies.values().map(|b| b.geo_signals).sum();
    let bio = sys.bio_signal_total();
    let progress = if total > 0 { format!("{scanned} / {total} bodies") } else { format!("{scanned} bodies · total unknown") };
    field::panel(ui, |ui| {
        field::heading(ui, &sys.name, crate::presentation::Evidence {
            source: "System survey · last visit".into(), observed_at: Some(sys.last_visit),
        });
        if st.system.is_some() && Some(sys.address) != gs.exploration.current && widgets::button(ui, "Back to the current system").clicked() {
            st.follow_current();
        }
        field::facts(ui, &[
            ("FSS progress", progress, pal::text()),
            ("Planets mapped", mapped.to_string(), pal::text()),
            ("Estimated value", short_credits(sys.value()), pal::gold()),
            ("If all mapped", short_credits(sys.potential_value()), pal::text()),
            ("Recorded signals", format!("{bio} bio · {geo} geo"), pal::good()),
        ]);
        if total > 0 {
            bar(ui, scanned as f32 / total as f32, if sys.all_bodies_found { pal::good() } else { pal::blue() }, 6.0, None);
        }
        ui.horizontal_wrapped(|ui| {
            if let Some(n) = sys.fss_non_body_count {
                footnote(ui, &format!("{n} non-body signals"));
            }
            if !sys.signals.is_empty() {
                footnote(ui, &format!("{} stations, carriers and other signal sources, listed below", sys.signals.len()));
            }
        });
    });
    ui.add_space(6.0);
    if st.filter_system != Some(sys.address) {
        st.selected_body = None;
        st.reveal = false;
        st.filter_system = Some(sys.address);
        st.query.clear();
        st.bio_only = false;
        st.terraformable = false;
    }
    ui.horizontal_wrapped(|ui| {
        field::filter(ui, &mut st.query, "Search body or class");
        ui.checkbox(&mut st.bio_only, "Bio signals");
        ui.checkbox(&mut st.terraformable, "Terraformable");
        if (!st.query.is_empty() || st.bio_only || st.terraformable) && ui.button("Reset").clicked() {
            st.query.clear();
            st.bio_only = false;
            st.terraformable = false;
        }
    });
    priorities::show(ui, sys, st, high_value);
    science_controls(ui, &mut st.science, high_value);
    let query = st.query.trim().to_lowercase();
    let mut bodies: Vec<&Body> = sys.bodies.values().filter(|b| b.kind != BodyKind::BeltCluster).collect();
    let count = bodies.len();
    bodies.retain(|b| (!st.bio_only || b.bio_signals > 0) && (!st.terraformable || b.is_terraformable())
        && (query.is_empty() || b.name.to_lowercase().contains(&query) || type_label(b).to_lowercase().contains(&query)));
    if bodies.len() < count {
        ui.label(if bodies.is_empty() { "No matching bodies. Reset the filters to show all bodies.".into() } else { format!("{} of {count} bodies", bodies.len()) });
    }
    // System-map order: walk the parent chain root-first so moons follow their planet.
    bodies.sort_by_cached_key(|b| tree_key(b));

    let selected = st.selected_body.and_then(|id| sys.bodies.get(&id));
    match (selected, field::inspector(ui.available_width(), 660.0)) {
        // Wide windows: the table with the body's details beside it, kept in view as the page scrolls past the
        // table (never below its end); narrow: details first, scrolled into view when a body is picked.
        (Some(b), Some(dw)) => {
            ui.horizontal_top(|ui| {
                let tw = ui.available_width() - dw - GAP;
                let table = ui
                    .vertical(|ui| {
                        ui.set_width(tw);
                        body_table(ui, sys, &bodies, st, high_value);
                    })
                    .response
                    .rect;
                ui.add_space(GAP - ui.spacing().item_spacing.x);
                ui.vertical(|ui| {
                    ui.set_width(dw);
                    let key = ui.id().with("detail-height");
                    let height: f32 = ui.data(|d| d.get_temp(key)).unwrap_or(0.0);
                    let top = ui.cursor().top();
                    let down = (ui.clip_rect().top() + 8.0 - top).min(table.bottom() - top - height).max(0.0);
                    ui.add_space(down);
                    let card = ui.scope(|ui| body_detail(ui, sys, b, st)).response.rect;
                    ui.data_mut(|d| d.insert_temp(key, card.height()));
                    st.reveal = false;
                });
            });
        }
        (Some(b), None) => {
            let card = ui.scope(|ui| body_detail(ui, sys, b, st)).response.rect;
            if std::mem::take(&mut st.reveal) {
                ui.scroll_to_rect(card, Some(egui::Align::TOP));
            }
            ui.add_space(GAP);
            body_table(ui, sys, &bodies, st, high_value);
        }
        (None, _) => body_table(ui, sys, &bodies, st, high_value),
    }
    signals_panel(ui, sys, sys.address == gs.location.system_address);
}

/// What kind of signal source a signal is, in the order the kinds are listed: the few notable ones first, the
/// many carriers last.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum SignalKind {
    Station,
    Installation,
    Megaship,
    Combat,
    Extraction,
    Unidentified,
    Beacon,
    Titan,
    Other,
    SquadronCarrier,
    FleetCarrier,
}

impl SignalKind {
    /// From the signal's type in the journal.
    fn of(s: &FssSignal) -> SignalKind {
        match s.kind.as_deref().unwrap_or_default() {
            "FleetCarrier" => SignalKind::FleetCarrier,
            "SquadronCarrier" => SignalKind::SquadronCarrier,
            "Megaship" | "StationMegaShip" => SignalKind::Megaship,
            "Installation" => SignalKind::Installation,
            "Combat" => SignalKind::Combat,
            "ResourceExtraction" => SignalKind::Extraction,
            "USS" => SignalKind::Unidentified,
            "NavBeacon" | "TouristBeacon" => SignalKind::Beacon,
            "Titan" => SignalKind::Titan,
            k if k.starts_with("Station") || k == "Outpost" => SignalKind::Station,
            // Older journals give no type: a station or carrier says it's one, and a carrier's name ends in its callsign.
            "" if s.is_station => {
                if split_callsign(&s.name).is_some() {
                    SignalKind::FleetCarrier
                } else {
                    SignalKind::Station
                }
            }
            _ if s.uss_type.is_some() => SignalKind::Unidentified,
            _ => SignalKind::Other,
        }
    }

    fn label(self) -> &'static str {
        match self {
            SignalKind::Station => "Stations",
            SignalKind::Installation => "Installations",
            SignalKind::Megaship => "Megaships",
            SignalKind::Combat => "Conflict zones",
            SignalKind::Extraction => "Resource extraction sites",
            SignalKind::Unidentified => "Unidentified signal sources",
            SignalKind::Beacon => "Beacons",
            SignalKind::Titan => "Titans",
            SignalKind::Other => "Other signals",
            SignalKind::SquadronCarrier => "Squadron carriers",
            SignalKind::FleetCarrier => "Fleet carriers",
        }
    }

    fn icon(self) -> &'static str {
        match self {
            SignalKind::Station => icon::BUILDINGS,
            SignalKind::Installation => icon::FACTORY,
            SignalKind::Megaship => icon::SHIPPING_CONTAINER,
            SignalKind::Combat => icon::CROSSHAIR,
            SignalKind::Extraction => icon::DIAMOND,
            SignalKind::Unidentified => icon::QUESTION,
            SignalKind::Beacon => icon::LIGHTHOUSE,
            SignalKind::Titan => icon::ALIEN,
            SignalKind::Other => icon::BROADCAST,
            SignalKind::SquadronCarrier => icon::USERS_THREE,
            SignalKind::FleetCarrier => icon::ANCHOR,
        }
    }

    /// Carriers and megaships move; conflict zones and unidentified sources end.
    fn comes_and_goes(self) -> bool {
        matches!(self, SignalKind::FleetCarrier | SignalKind::SquadronCarrier | SignalKind::Megaship | SignalKind::Combat | SignalKind::Unidentified)
    }

    fn tint(self) -> egui::Color32 {
        match self {
            SignalKind::Station => pal::teal(),
            SignalKind::Installation | SignalKind::Megaship => pal::cyan(),
            SignalKind::Combat | SignalKind::Titan => pal::bad(),
            SignalKind::Extraction => pal::gold(),
            SignalKind::Unidentified => pal::warn(),
            SignalKind::Beacon | SignalKind::Other => pal::gray(),
            SignalKind::SquadronCarrier => pal::purple(),
            SignalKind::FleetCarrier => pal::indigo(),
        }
    }
}

/// A fleet carrier's signal name ends in its callsign ("BLUESTAR HAVEN [ROTV] T9V-NQH"): the name before it, and
/// the callsign.
fn split_callsign(name: &str) -> Option<(&str, &str)> {
    let (head, last) = name.trim_end().rsplit_once(' ')?;
    let head = head.trim_end();
    let b = last.as_bytes();
    let callsign = b.len() == 7 && b.iter().enumerate().all(|(i, c)| if i == 3 { *c == b'-' } else { c.is_ascii_uppercase() || c.is_ascii_digit() });
    (callsign && !head.is_empty()).then_some((head, last))
}

/// A station's kind from its signal's type: "StationCoriolis" is a Coriolis starport.
fn station_kind(kind: &str) -> String {
    match kind {
        "StationCoriolis" => "Coriolis starport".into(),
        // Both kinds report themselves as Orbis starports when you dock.
        "StationONeilOrbis" | "StationONeilCylinder" => "Orbis starport".into(),
        "StationBernalSphere" => "Ocellus starport".into(),
        "StationAsteroid" => "Asteroid base".into(),
        "Outpost" => "Outpost".into(),
        k => nexus_data::names::split_camel(k.trim_start_matches("Station")),
    }
}

/// What a signal is called, and a detail to show beside it.
fn signal_text(s: &FssSignal, kind: SignalKind) -> (String, String) {
    let t = s.kind.as_deref().unwrap_or_default();
    let faction = || s.faction.clone().filter(|f| !f.is_empty() && !f.starts_with('$')).unwrap_or_default();
    match kind {
        SignalKind::FleetCarrier => split_callsign(&s.name).map_or_else(|| (s.name.clone(), String::new()), |(n, c)| (n.to_string(), c.to_string())),
        SignalKind::SquadronCarrier => s.name.split_once(" | ").map_or_else(|| (s.name.clone(), String::new()), |(n, tag)| (n.trim().to_string(), tag.trim().to_string())),
        SignalKind::Station => (s.name.clone(), station_kind(t)),
        SignalKind::Megaship => (s.name.clone(), if t == "StationMegaShip" { "dockable".into() } else { String::new() }),
        SignalKind::Unidentified => {
            let threat = s.threat.map(|n| format!("threat {n}")).unwrap_or_default();
            (s.uss_type.clone().unwrap_or_else(|| s.name.clone()), [threat, faction()].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" · "))
        }
        SignalKind::Combat => (s.name.clone(), faction()),
        SignalKind::Other if !t.is_empty() => (s.name.clone(), nexus_data::names::split_camel(t)),
        _ => (s.name.clone(), String::new()),
    }
}

/// The system's signal sources (stations, carriers, megaships, conflict zones…), by kind. Signals are kept across
/// visits, so those not seen on the latest one say when they were. `here`: the system you're in.
fn signals_panel(ui: &mut Ui, sys: &SystemScan, here: bool) {
    if sys.signals.is_empty() {
        return;
    }
    let fresh = |s: &FssSignal| s.ts.0 >= sys.last_visit.0;
    let mut groups: BTreeMap<SignalKind, Vec<&FssSignal>> = BTreeMap::new();
    for s in &sys.signals {
        groups.entry(SignalKind::of(s)).or_default().push(s);
    }
    // Seen on this visit first, then by name.
    for list in groups.values_mut() {
        list.sort_by(|a, b| fresh(b).cmp(&fresh(a)).then_with(|| widgets::cmp_text(&a.name, &b.name)));
    }
    let earlier = sys.signals.iter().filter(|s| !fresh(s)).count();
    let n = sys.signals.len();
    ui.add_space(GAP + 4.0);
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(icon::BROADCAST).size(20.0).color(pal::blue()));
        ui.label(RichText::new(format!("Signals in {}", sys.name)).font(display(size::TITLE3)).color(pal::text()));
        let visit = if here { "this visit" } else { "your last visit" };
        let seen = if earlier > 0 { format!("{n} signal sources · {} seen {visit}", n - earlier) } else { format!("{n} signal sources") };
        ui.label(RichText::new(seen).color(pal::dim()));
    });
    let older = if earlier > 0 {
        let time = if here { "this time" } else { "on your last visit" };
        format!(" The list keeps what earlier visits saw: carriers come and go, so the {earlier} not seen {time} show when they were.")
    } else {
        String::new()
    };
    footnote(
        ui,
        &format!("From your journal: the game lists a system's signal sources as you enter or drop out of supercruise there, and the Full Spectrum Scanner (FSS) adds what it finds. Click a name to copy it.{older}"),
    );
    ui.add_space(10.0);
    // The few of a kind as tiles side by side; a long list (the carriers of a busy system) across the page.
    let (few, many): (Vec<_>, Vec<_>) = groups.iter().partition(|(_, list)| list.len() <= FEW);
    if !few.is_empty() {
        cards(ui, 4, 230.0, |c| {
            for (k, list) in &few {
                c.add(|ui| {
                    card_tinted(ui, k.icon(), &format!("{} · {}", k.label(), list.len()), k.tint(), |ui| {
                        ui.add_space(2.0);
                        signal_grid(ui, **k, list, sys, here);
                    });
                });
            }
        });
    }
    for (k, list) in &many {
        ui.add_space(GAP);
        card_tinted(ui, k.icon(), &format!("{} · {}", k.label(), list.len()), k.tint(), |ui| {
            ui.add_space(2.0);
            signal_grid(ui, **k, list, sys, here);
        });
    }
}

/// Signals of a kind shown as tiles; more go into a card across the page.
const FEW: usize = 8;

/// The signals of one kind in as many columns as fit.
fn signal_grid(ui: &mut Ui, kind: SignalKind, list: &[&FssSignal], sys: &SystemScan, here: bool) {
    const MIN_W: f32 = 250.0;
    const GAP_X: f32 = 10.0;
    const ROW_H: f32 = 28.0;
    let avail = ui.available_width();
    let cols = (((avail + GAP_X) / (MIN_W + GAP_X)).floor() as usize).clamp(1, 5);
    let w = (avail - GAP_X * (cols as f32 - 1.0)) / cols as f32;
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for row in list.chunks(cols) {
            let (band, _) = ui.allocate_exact_size(egui::vec2(avail, ROW_H), Sense::hover());
            for (j, s) in row.iter().enumerate() {
                let rect = egui::Rect::from_min_size(egui::pos2(band.left() + j as f32 * (w + GAP_X), band.top()), egui::vec2(w, ROW_H));
                signal_cell(ui, rect, s, kind, sys, here);
            }
        }
    });
}

/// One signal: its name and a dim detail, dimmer still when it wasn't seen on the latest visit. A click copies the
/// name.
fn signal_cell(ui: &mut Ui, rect: egui::Rect, s: &FssSignal, kind: SignalKind, sys: &SystemScan, here: bool) {
    let resp = ui.interact(rect, ui.id().with(("signal", sys.address, &s.key)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    let fresh = s.ts.0 >= sys.last_visit.0;
    let seen = s.ts.to_local_string("%d %b %H:%M");
    let tip = match (fresh, here) {
        (true, true) => format!("Seen this visit, {seen}."),
        (true, false) => format!("Seen on your last visit, {seen}."),
        (false, _) if kind.comes_and_goes() => format!("Last seen {seen}, on an earlier visit: it may be gone since."),
        (false, _) => format!("Last seen {seen}, on an earlier visit."),
    };
    let resp = resp.on_hover_text(format!("{}\n{tip} Click to copy.", s.name));
    if resp.clicked() {
        ui.ctx().copy_text(s.name.clone());
    }
    if !ui.is_rect_visible(rect) {
        return;
    }
    let (title, mut detail) = signal_text(s, kind);
    if !fresh {
        let when = format!("seen {}", s.ts.to_local_string("%d %b"));
        detail = if detail.is_empty() { when } else { format!("{detail} · {when}") };
    }
    let p = ui.painter();
    if resp.hovered() {
        p.rect_filled(rect, egui::CornerRadius::same(6), egui::Color32::from_white_alpha(10));
    }
    let mut job = egui::text::LayoutJob::default();
    job.append(&title, 0.0, egui::TextFormat::simple(egui::FontId::proportional(size::CALLOUT), if fresh { pal::text() } else { pal::dim() }));
    if !detail.is_empty() {
        job.append(&format!("  {detail}"), 0.0, egui::TextFormat::simple(egui::FontId::proportional(size::FOOTNOTE), if fresh { pal::dim() } else { pal::faint() }));
    }
    job.wrap = egui::text::TextWrapping::truncate_at_width(rect.width() - 16.0);
    let galley = p.layout_job(job);
    p.galley(egui::pos2(rect.left() + 8.0, rect.center().y - galley.size().y / 2.0), galley, pal::text());
}

/// Root-first chain of body IDs (parents reversed, then self) — sorts bodies into tree order.
fn tree_key(b: &Body) -> Vec<u32> {
    let mut key: Vec<u32> = b.parents.iter().rev().map(|(_, id)| *id).collect();
    key.push(b.id);
    key
}

/// Nesting depth for indentation: planets/stars in the parent chain (barycentres don't indent).
fn depth(b: &Body) -> usize {
    b.parents.iter().filter(|(k, _)| k != "Null").count().saturating_sub(1)
}

fn type_label(b: &Body) -> String {
    match b.kind {
        BodyKind::Star => nexus_data::exploration::star_description(b.star_type.as_deref().unwrap_or("?")),
        BodyKind::Planet => nexus_data::exploration::short_planet_class(b.planet_class.as_deref().unwrap_or("?")).to_string(),
        BodyKind::Ring => "Ring".into(),
        BodyKind::BeltCluster => "Belt cluster".into(),
        BodyKind::Barycentre => "Barycentre".into(),
        BodyKind::Unknown => "Unscanned".into(),
    }
}

fn science_controls(ui: &mut Ui, s: &mut ScienceLimits, high_value: i64) {
    s.high_value = high_value;
    ui.collapsing("Scientific interests", |ui| {
        footnote(ui, "These session filters change Exploration badges only. Scans update the results automatically.");
        let standard = ScienceLimits { high_value, ..Default::default() };
        let orbits = ScienceLimits { orbit_hours: 24.0, rotation_hours: 6.0, eccentricity: 0.75, ..standard };
        let surfaces = ScienceLimits { tiny_km: 500.0, hot_kelvin: 1200.0, ..standard };
        ui.horizontal_wrapped(|ui| {
            for (label, default) in [("Standard", standard), ("Orbital survey", orbits), ("Surface survey", surfaces)] {
                if ui.selectable_label(*s == default, label).clicked() { *s = default; }
            }
            if ![standard, orbits, surfaces].contains(s) { ui.label("Custom"); }
        });
        for (label, value, step, min, max, unit) in [
            ("Orbit below", &mut s.orbit_hours, 0.25, 0.25, 720.0, " h"),
            ("Unlocked rotation below", &mut s.rotation_hours, 0.25, 0.25, 720.0, " h"),
            ("Eccentricity above", &mut s.eccentricity, 0.01, 0.0, 0.99, ""),
            ("Radius below", &mut s.tiny_km, 5.0, 1.0, 5000.0, " km"),
            ("Landable above", &mut s.hot_kelvin, 10.0, 1.0, 10000.0, " K"),
        ] {
            ui.horizontal_wrapped(|ui| {
                ui.label(label);
                ui.add(egui::DragValue::new(value).speed(step).range(min..=max).suffix(unit));
            });
        }
        footnote(ui, "Close rings start within 10% of the surface radius. Wide rings span over five radii. A moon’s mean orbital distance must fall in a scanned parent ring band to qualify as a candidate.");
    });
}

fn interest_color(i: Interest) -> egui::Color32 {
    match i {
        Interest::EarthLike | Interest::WaterWorld | Interest::AmmoniaWorld | Interest::HighValue => pal::gold(),
        Interest::Terraformable | Interest::GasGiantLife => pal::accent(),
        Interest::FirstDiscovery | Interest::FirstFootfallOpportunity => pal::purple(),
        Interest::BioSignals | Interest::GeoSignals => pal::good(),
        Interest::GuardianOrThargoid => pal::bad(),
        _ => pal::cyan(),
    }
}

fn body_table(ui: &mut Ui, sys: &SystemScan, bodies: &[&Body], st: &mut ExplorationUi, high_value: i64) {
    const ID: &str = "survey-order";
    let columns = field::Columns::new(ui, &[("Body", 66.0), ("Type", 118.0), ("Distance", 88.0), ("Value", 88.0),
        ("Mapped", 88.0), ("Gravity", 72.0), ("Temp", 68.0), ("Notes", 200.0)]);
    let mut sort = widgets::TableSort::load(ui, ID);
    let mut header = |ui: &mut Ui, i: usize, label: &str| {
        if i == 7 { th(ui, label); } else { widgets::th_sort(ui, label, i as u8, &mut sort, ID, i == 3 || i == 4); }
    };
    if columns.compact {
        ui.horizontal_wrapped(|ui| {
            th(ui, "Sort");
            for (i, label) in ["Body", "Type", "Distance", "Value", "Mapped", "Gravity", "Temp"].iter().enumerate() {
                header(ui, i, label);
            }
        });
    } else { columns.header(ui, header); }
    let order = sort.order(bodies, |a,b,c| match c {
        0 => a.name.cmp(&b.name),
        1 => type_label(a).cmp(&type_label(b)),
        2 => a.distance_ls.total_cmp(&b.distance_ls),
        3 => a.value.current.cmp(&b.value.current),
        4 => a.value.mapped.cmp(&b.value.mapped),
        5 => widgets::cmp_opt(a.gravity_g(), b.gravity_g()),
        _ => widgets::cmp_opt(a.temperature_k, b.temperature_k),
    });
    field::rows(ui, "survey", order.len(), if columns.compact { 104.0 } else { 40.0 }, |ui, index| {
        let b = bodies[order[index]];
        let selected = st.selected_body == Some(b.id);
        let clicked = field::selectable(ui, (sys.address, b.id), &b.name, selected, |ui| {
            columns.row(ui, |ui, i| {
                match i {
                    0 => {
                        let indent = "  ".repeat(depth(b).min(4));
                        let prefix = if depth(b) > 0 { icon::ARROW_ELBOW_DOWN_RIGHT } else { "" };
                        let name = format!("{indent}{prefix}{}", b.short_name(&sys.name));
                        ui.label(RichText::new(name).font(display(size::CALLOUT)).color(if b.mapped { pal::good() } else { pal::text() }));
                    }
                    1 => { ui.label(RichText::new(type_label(b)).color(if b.is_terraformable() { pal::accent() } else { pal::text() })); }
                    2 => { ui.label(format!("{:.0} ls", b.distance_ls)); }
                    3 | 4 => {
                        if i == 3 || b.kind == BodyKind::Planet {
                            let v = if i == 3 { b.value.current } else { b.value.mapped };
                            ui.label(RichText::new(short_credits(v)).color(if v >= high_value { pal::gold() } else { pal::text() })).on_hover_text(widgets::credits(v));
                        } else { ui.label("—"); }
                    }
                    5 => {
                        if let Some(g) = b.gravity_g() {
                            let col = if g > 2.5 { pal::bad() } else if g > 1.5 { pal::warn() } else { pal::dim() };
                            ui.label(RichText::new(format!("{g:.2} g")).color(col));
                        } else { ui.label("Unknown"); }
                    }
                    6 => { ui.label(b.temperature_k.map_or_else(|| "Unknown".into(), |t| format!("{t:.0} K"))); }
                    _ => {
                        let tags = interesting_with(b, sys, &st.science);
                        ui.horizontal_wrapped(|ui| {
                            if b.mapped { badge(ui, "Mapped", pal::good()); }
                            if b.landable {
                                ui.label(RichText::new(icon::FOOTPRINTS).color(if b.footfall { pal::good() } else { pal::dim() })).on_hover_text("Landable");
                            }
                            if b.bio_signals > 0 {
                                let v = b.predicted_value(false);
                                let label = if v > 0 { format!("{} {} ≈{} base", icon::PLANT, b.bio_signals, nexus_data::names::compact_credits(v)) } else { format!("{} {}", icon::PLANT, b.bio_signals) };
                                badge(ui, &label, pal::good()).on_hover_text(b.likely_species().iter().map(|p| format!("{} (species score {:.0}/100)", p.species, p.likelihood * 100.0)).collect::<Vec<_>>().join("\n"));
                            }
                            if b.geo_signals > 0 {
                                badge(ui, &format!("{} {}", icon::MOUNTAINS, b.geo_signals), pal::warn());
                            }
                            for t in tags.iter().filter(|t| !matches!(t, Interest::BioSignals | Interest::GeoSignals)).take(3) {
                                badge(ui, t.label(), interest_color(*t));
                            }
                        });
                    }
                }
            });
        });
        if clicked {
            st.selected_body = (!selected).then_some(b.id);
            st.reveal = !selected;
        }
    });
}

fn body_detail(ui: &mut Ui, sys: &SystemScan, b: &Body, st: &mut ExplorationUi) {
    card(ui, "", |ui| {
        ui.horizontal_wrapped(|ui| {
            if widgets::icon_button(ui, icon::X, "Close").clicked() { st.selected_body = None; }
            ui.label(RichText::new(b.short_name(&sys.name)).font(display(size::TITLE3)));
        });
        if !b.scanned.is_zero() { footnote(ui, &b.scanned.to_local_string("Scanned %d %b %Y %H:%M")); }
        ui.label(RichText::new(type_label(b)).color(pal::accent_soft()));
        ui.horizontal_wrapped(|ui| {
            for t in interesting_with(b, sys, &st.science) {
                badge(ui, t.label(), interest_color(t));
            }
        });
        if let Some((kind, id)) = b.parents.first()
            && kind == "Planet" && !sys.bodies.get(id).is_some_and(|p| p.has_scan && p.kind == BodyKind::Planet)
        {
            footnote(ui, "Parent planet scan unavailable. Moon and ring relationships are pending.");
        }
        ui.add_space(4.0);
        Grid::new("bodydetail").max_col_width(ui.available_width()).num_columns(2).spacing([14.0, 6.0]).show(ui, |ui| {
            kv(ui, "Value now", RichText::new(short_credits(b.value.current)).color(pal::gold()));
            if b.kind == BodyKind::Planet {
                kv(ui, "If mapped", short_credits(b.value.mapped));
            }
            kv(ui, "Distance", format!("{:.1} ls", b.distance_ls));
            if let Some(m) = b.mass_em {
                kv(ui, "Mass", format!("{m:.4} EM"));
            }
            if let Some(m) = b.stellar_mass {
                kv(ui, "Mass", format!("{m:.3} solar"));
            }
            if let Some(r) = b.radius_m {
                kv(ui, "Radius", format!("{:.0} km", r / 1000.0));
            }
            if let Some(g) = b.gravity_g() {
                kv(ui, "Gravity", format!("{g:.2} g"));
            }
            if let Some(t) = b.temperature_k {
                kv(ui, "Temperature", format!("{t:.0} K"));
            }
            if let Some(p) = b.pressure_atm().filter(|p| *p > 0.0) {
                kv(ui, "Pressure", format!("{p:.3} atm"));
            }
            if let Some(a) = &b.atmosphere {
                kv(ui, "Atmosphere", a.clone());
            }
            if let Some(v) = &b.volcanism {
                kv(ui, "Volcanism", v.clone());
            }
            if let Some(t) = &b.terraform_state {
                kv(ui, "Terraform", t.clone());
            }
            if let Some(p) = b.rotation_period_s {
                kv(ui, "Day length", format!("{:.1} h{}", p.abs() / 3600.0, if b.tidal_lock { " (locked)" } else { "" }));
            }
            if let Some(p) = b.orbital_period_s {
                kv(ui, "Orbit", format!("{:.1} days", p / 86_400.0));
            }
            if let Some(e) = b.eccentricity {
                kv(ui, "Eccentricity", format!("{e:.3}"));
            }
            let disc = match b.was_discovered {
                Some(false) => RichText::new("First discovery!").color(pal::purple()),
                Some(true) => RichText::new("Already discovered").color(pal::dim()),
                None => RichText::new("?").color(pal::dim()),
            };
            kv(ui, "Discovery", disc);
            if b.landable {
                let ff = match (b.was_footfalled, b.footfall) {
                    (_, true) => RichText::new("You have walked here").color(pal::good()),
                    (Some(false), _) => RichText::new("Nobody has set foot here").color(pal::purple()),
                    _ => RichText::new("Visited before").color(pal::dim()),
                };
                kv(ui, "Footfall", ff);
            }
            if b.mapped {
                let eff = match (b.probes_used, b.efficiency_target) {
                    (Some(p), Some(t)) => format!("{p} probes (target {t})"),
                    _ => "yes".into(),
                };
                kv(ui, "Mapped", eff);
            }
        });
        if !b.signals.is_empty() {
            ui.add_space(4.0);
            ui.label(RichText::new("Signals").font(display(size::FOOTNOTE)).color(pal::dim()));
            for (index, (k, n)) in b.signals.iter().enumerate() {
                let source = b.signal_observations.get(index).filter(|(at, _)| !at.is_zero())
                    .map(|(at, dss)| format!(" · {} · {}", if *dss { "DSS" } else { "FSS" }, at.to_local_string("%d %b %Y %H:%M")))
                    .unwrap_or_default();
                ui.label(format!("{n} × {k}{source}"));
            }
        }
        if !b.genuses.is_empty() || !b.organics.is_empty() {
            ui.add_space(4.0);
            ui.label(RichText::new("Biology").font(display(size::FOOTNOTE)).color(pal::dim()));
            for g in &b.genuses {
                let found = b.organics.iter().find(|o| o.genus.eq_ignore_ascii_case(g));
                match found {
                    Some(o) => ui.label(RichText::new(format!("{} — {} ({}/3)", g, o.species, o.samples)).color(if o.analysed { pal::good() } else { pal::text() })),
                    None => ui.label(RichText::new(g).color(pal::dim())),
                };
            }
        }
        if !b.predictions.is_empty() {
            ui.add_space(4.0);
            ui.label(RichText::new("Predicted species").font(display(size::FOOTNOTE)).color(pal::dim()));
            for p in b.predictions.iter().filter(|p| p.likelihood >= 0.05).take(10) {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(format!("{:>3.0}/100", p.likelihood * 100.0)).monospace().color(pal::dim())).on_hover_text("Rule-based species score");
                    ui.label(RichText::new(&p.species).color(pal::text()));
                    ui.label(RichText::new(format!("{} base", short_credits(p.value))).color(pal::gold()));
                    ui.label(RichText::new(format!("{} if first logged", short_credits(nexus_data::bio_predict::payout(p.value, true)))).color(pal::dim()));
                    if let Some(v) = &p.variant {
                        ui.label(RichText::new(v).small().color(pal::dim()));
                    }
                    ui.label(RichText::new(format!("{} m", p.colony_range_m)).small().color(pal::dim()));
                });
            }
            footnote(ui, "First-logged eligibility is confirmed by a sale.");
        }
        if !b.materials.is_empty() {
            ui.add_space(4.0);
            ui.label(RichText::new("Materials").font(display(size::FOOTNOTE)).color(pal::dim()));
            ui.horizontal_wrapped(|ui| {
                for (m, p) in &b.materials {
                    let jump = matches!(m.as_str(), "arsenic" | "germanium" | "niobium" | "polonium" | "vanadium" | "yttrium" | "cadmium");
                    let txt = RichText::new(format!("{} {:.1}%", nexus_data::names::split_camel(m), p));
                    ui.label(if jump { txt.color(pal::cyan()) } else { txt.color(pal::dim()) });
                }
            });
        }
        if !b.rings.is_empty() {
            ui.add_space(4.0);
            ui.label(RichText::new("Rings").font(display(size::FOOTNOTE)).color(pal::dim()));
            for r in &b.rings {
                let class = r.class.trim_start_matches("eRingClass_");
                ui.label(format!("{} — {}", r.name.strip_prefix(&sys.name).unwrap_or(&r.name).trim(), class));
                if !r.signals.is_empty() {
                    ui.small(format!("{} · overlap unverified", super::mining::signal_source(r)));
                }
                for (k, n) in &r.signals {
                    ui.label(RichText::new(format!("   {n} × {k}")).color(pal::gold()));
                }
            }
        }
    });
}

mod research;

fn codex(ui: &mut Ui, gs: &GameState, st: &mut ExplorationUi) {
    st.research.bind(&gs.cmdr.fid);
    let list = &gs.exploration.codex;
    if list.is_empty() {
        empty(ui, icon::BOOK_BOOKMARK, "No codex entries yet", "Scan anything new and it shows up here.");
        return;
    }
    let list = st.research.controls(ui, gs);
    if list.is_empty() {
        footnote(ui, "No records match these filters.");
        return;
    }
    field::table_view(ui, "codex-columns", 975.0, |ui| {
        TableBuilder::new(ui)
            .striped(true)
            .resizable(false)
            .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
            .column(Column::initial(124.0))
            .column(Column::initial(260.0).clip(true))
            .column(Column::initial(160.0).clip(true))
            .column(Column::initial(200.0).clip(true))
            .column(Column::remainder().clip(true))
            .header(30.0, |mut h| {
                for t in ["When", "Entry", "Category", "System", "Region"] {
                    h.col(|ui| th(ui, t));
                }
            })
            .body(|body| {
                body.rows(30.0, list.len(), |mut row| {
                    let c = list[list.len() - 1 - row.index()];
                    row.col(|ui| {
                        ui.label(RichText::new(c.ts.to_local_string("%d %b %H:%M")).color(pal::dim()));
                    });
                    row.col(|ui| {
                        if ui.selectable_label(false, RichText::new(&c.name).color(if c.new_entry { pal::purple() } else { pal::text() }))
                            .on_hover_text("View coordinates and research notes").clicked()
                        {
                            st.research.select(c);
                        }
                    });
                    row.col(|ui| {
                        ui.label(&c.sub_category);
                    });
                    row.col(|ui| {
                        if let Some(id) = research::body(gs, c) {
                            if ui.link(&c.system).on_hover_text("Inspect the recorded body").clicked() {
                                st.inspect_body(c.system_address, id);
                            }
                        } else {
                            ui.label(&c.system);
                        }
                    });
                    row.col(|ui| {
                        ui.label(RichText::new(&c.region).color(pal::dim()));
                    });
                });
            });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use nexus_journal::Timestamp;

    #[test]
    fn tour_origin_needs_confirmation_only_for_implicit_searches() {
        let mut gs = GameState::default();
        gs.location.system = "Previous".into();
        assert_eq!(tour_origin(&gs, " "), None);
        gs.journal_arrival_in_session = true;
        assert_eq!(tour_origin(&gs, ""), Some("Previous"));
        gs.location.hyperspace = true;
        assert_eq!(tour_origin(&gs, ""), None);
        assert_eq!(tour_origin(&gs, " Elsewhere "), Some("Elsewhere"));
    }

    #[test]
    fn survey_reflows_real_rows_and_keeps_selection_across_filter_changes() {
        let mut gs = GameState::default();
        let now = Timestamp(1_700_000_000);
        gs.exploration.enter_system(12, "Survey <A> & *B*", None, now);
        let sys = gs.exploration.system_mut(12, "Survey <A> & *B*", now);
        for i in 0..22 {
            let b = sys.body_mut(i, &format!("Survey <A> & *B* Long planet name {i}"));
            b.kind = BodyKind::Planet;
            b.planet_class = Some("Water world".into());
            b.scanned = now;
            b.value.current = 123_456_789_012;
            if i > 0 { b.temperature_k = Some(250.0); }
        }
        let sys = gs.exploration.current_system().unwrap();
        let ctx = egui::Context::default();
        crate::theme::install(&ctx);
        ctx.enable_accesskit();
        let mut st = ExplorationUi::default();
        for width in [487.0, 660.0, 948.0 + GAP - 1.0, 948.0 + GAP, 948.0 + GAP + 1.0, 1300.0] {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, 800.0))),
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                let available = ui.available_width();
                system_view(ui, &gs, sys, &mut st, 100_000);
                assert!(ui.min_rect().width() <= available + 2.0, "{} > {available}", ui.min_rect().width());
            });
            output.textures_delta.clear();
            let nodes = output.platform_output.accesskit_update.unwrap().nodes;
            let has = |text: &str| nodes.iter().any(|(_,n)| n.label().or_else(|| n.value()).is_some_and(|s| s.contains(text)));
            assert!(has("Survey <A> & *B*"), "literal evidence");
            assert!(has("Unknown"), "missing readings");
        }
        st.inspect_body(12, 2);
        assert_eq!(st.system, Some(12));
        assert_eq!(st.selected_body, Some(2));
        st.query = "no such body".into();
        let mut output = ctx.run_ui(Default::default(), |ui| {
            system_view(ui, &gs, sys, &mut st, 100_000);
        });
        output.textures_delta.clear();
        assert_eq!(st.selected_body, Some(2));
        assert!(output.platform_output.accesskit_update.unwrap().nodes.iter().any(|(_, n)| n.label().or_else(|| n.value()).is_some_and(|s| s.contains("No matching bodies"))));
    }

    fn signal(name: &str, kind: Option<&str>, station: bool) -> FssSignal {
        FssSignal { key: name.into(), name: name.into(), kind: kind.map(Into::into), uss_type: None, is_station: station, threat: None, faction: None, ts: Timestamp(0) }
    }

    /// Kinds and names as the game wrote them in a real journal (Orrere and Leesti, November 2026).
    #[test]
    fn signals_get_a_kind_and_plain_words() {
        let carrier = signal("BLUESTAR HAVEN [ROTV] T9V-NQH", Some("FleetCarrier"), true);
        assert_eq!(SignalKind::of(&carrier), SignalKind::FleetCarrier);
        assert_eq!(signal_text(&carrier, SignalKind::FleetCarrier), ("BLUESTAR HAVEN [ROTV]".into(), "T9V-NQH".into()));
        let orbis = signal("Sharon Lee Free Market", Some("StationONeilCylinder"), true);
        assert_eq!(SignalKind::of(&orbis), SignalKind::Station);
        assert_eq!(signal_text(&orbis, SignalKind::Station).1, "Orbis starport");
        let squadron = signal("SLIM PICKINS | RRTL", Some("SquadronCarrier"), true);
        assert_eq!(signal_text(&squadron, SignalKind::of(&squadron)), ("SLIM PICKINS".into(), "RRTL".into()));
        let megaship = signal("Chariot of Rhea", Some("StationMegaShip"), true);
        assert_eq!((SignalKind::of(&megaship), signal_text(&megaship, SignalKind::Megaship).1.as_str()), (SignalKind::Megaship, "dockable"));
        assert_eq!(SignalKind::of(&signal("Kolmogorov Hub", Some("Outpost"), false)), SignalKind::Station);
        assert_eq!(SignalKind::of(&signal("Nav Beacon", Some("NavBeacon"), false)), SignalKind::Beacon);
        assert_eq!(SignalKind::of(&signal("Resource Extraction Site [Low]", Some("ResourceExtraction"), false)), SignalKind::Extraction);
        assert_eq!(SignalKind::of(&signal("Power Conflict Zone [Medium Intensity]", Some("Combat"), false)), SignalKind::Combat);
        // Older journals give no type.
        assert_eq!(SignalKind::of(&signal("OLD TIMER K2F-41X", None, true)), SignalKind::FleetCarrier);
        assert_eq!(SignalKind::of(&signal("Jameson Memorial", None, true)), SignalKind::Station);
        let mut uss = signal("Unidentified signal source", Some("USS"), false);
        uss.uss_type = Some("Degraded emissions".into());
        uss.threat = Some(2);
        assert_eq!(signal_text(&uss, SignalKind::of(&uss)), ("Degraded emissions".into(), "threat 2".into()));
        assert_eq!(split_callsign("X9X-9X9"), None, "a callsign alone has no name before it");
        assert_eq!(split_callsign("THE ABC-DEF CREW"), None);
        assert_eq!(split_callsign("h.m.c.s hosereh TZM-66X"), Some(("h.m.c.s hosereh", "TZM-66X")));
    }

    #[test]
    fn kinds_list_the_rare_first_and_carriers_last() {
        assert!(SignalKind::Station < SignalKind::Combat && SignalKind::Combat < SignalKind::FleetCarrier);
        assert!(SignalKind::SquadronCarrier < SignalKind::FleetCarrier);
    }
}
