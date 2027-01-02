use crate::jobs::Slot;
use crate::shopping::{self, Build, Need, Offer, Outcome, Search};
use crate::theme::{display, pal, size};
use crate::widgets::{self, badge, badge_size, card, card_with, empty, footnote, short_credits};
use crate::game_media::{Catalogue, Subject};
use egui::{ Label, RichText, Sense, TextEdit, Ui};
use egui_phosphor::regular as icon;
use nexus_journal::Timestamp;
use nexus_model::fleet::{Ship, ShipModule, ShipPlace};
use nexus_model::GameState;
use nexus_spansh::{Coords, Reference, Spansh};

mod plan;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tab {
    #[default]
    Ships,
    /// Plan a loadout: a hull's modules and what they come to.
    Plan,
    /// Where to buy one ship or module, or a build.
    Buy,
}

#[derive(Default)]
pub struct FleetUi {
    pub selected: Option<u64>,
    reveal_active: bool,
    pub tab: Tab,
    buy: BuyUi,
    plan: plan::PlanUi,
    /// Plan a loadout starts from the current ship (once, in a screenshot run), with engineering planned for its frame
    /// shift drive (`plan_demo`), on one of its panels (`plan_panel`).
    plan_autostart: bool,
    plan_demo: bool,
    plan_panel: Option<String>,
}

impl FleetUi {
    pub(crate) fn inspect_active(&mut self) {
        self.tab = Tab::Ships;
        // Follow the live selection until a specific stored ship is chosen.
        self.selected = None;
        self.reveal_active = true;
    }

    pub(crate) fn review_combat(&mut self, gs: &GameState) {
        self.tab = Tab::Plan;
        self.plan.review_combat(gs);
    }

    pub(crate) fn review_order(&mut self,order:&crate::refit::Order,gs:&GameState) {
        self.tab=Tab::Buy;
        self.buy=BuyUi {reset_scroll:true,mode:Mode::Build,max_age:Some(7),..Default::default()};
        match order.shopping(gs) {
            Ok((build,needs,source))=>{
                self.buy.load(build,source,gs);
                self.buy.needs=needs;
                self.buy.review=Some((order.clone(),gs.events_applied));
            }
            Err(e)=>self.buy.error=Some(e),
        }
    }
    pub(crate) fn update_traders(&mut self,ui:&Ui,gs:&GameState,db:Option<&nexus_galaxy::GalaxyDb>){
        if self.tab!=Tab::Buy || !self.buy.review.as_ref().is_some_and(|(o,_)|o.journey.is_some()){return}
        let st=&mut self.buy;
        let key=gs.fleet.current().and_then(|ship|Some((gs.location.system_address,nexus_data::ships::known_pad_size(&ship.ship_type)?,gs.location.last_arrival)));
        if key!=st.trader_key || gs.location.hyperspace || !gs.journal_arrival_in_session {
            st.trader_job=Slot::default();
            st.trader_key=None;
        }
        if st.trader_key.is_none() && !gs.location.hyperspace && gs.journal_arrival_in_session
            && let (Some(db),Some(origin),Some((_,pad,_)))=(db.cloned(),gs.location.star_pos,key){
            st.trader_key=key;
            st.trader_job.run(ui.ctx(),move||Ok(crate::refit::trader_stops(&db,origin,pad)));
        }
        st.trader_job.tick_result();
    }

    pub fn retire_commander_results(&mut self) {
        self.selected = None;
        self.reveal_active = false;
        self.plan.retire_ship_context();
        self.buy = BuyUi::default();
    }

    /// `--tab buy` opens Where to buy; in a screenshot run it starts from the current ship's build
    /// and searches on the first frame. `--tab buy-one` searches for one module (a 6A frame shift
    /// drive) on the first frame. `--tab buy-build` opens A whole build, with nothing loaded.
    /// `--tab plan` opens Plan a loadout with the current ship; `--tab plan-fsd` with its frame
    /// shift drive's list open and engineering planned for it; `--tab plan-new` at its start (a
    /// hull, a ship, a saved build or a pasted build to start from, and every hull); `--tab plan-hull` with a new
    /// Python; `--tab plan-defence`, `plan-weapons`, `plan-power`, `plan-travel`, `plan-compare` with the current ship
    /// on that panel (Compare: beside the hull as a shipyard sells it; Weapons: against an Anaconda as sold).
    pub fn new(tab: Option<&str>, shot: bool) -> Self {
        let mut st = FleetUi::default();
        match tab.map(str::to_ascii_lowercase).as_deref() {
            Some("plan") => {
                st.tab = Tab::Plan;
                st.plan_autostart = true;
            }
            Some("plan-fsd") => {
                st.tab = Tab::Plan;
                st.plan_autostart = true;
                st.plan_demo = true;
            }
            Some("plan-new") => st.tab = Tab::Plan,
            Some(p @ ("plan-defence" | "plan-weapons" | "plan-power" | "plan-travel" | "plan-compare")) => {
                st.tab = Tab::Plan;
                st.plan_autostart = true;
                st.plan_panel = Some(p.trim_start_matches("plan-").to_string());
            }
            Some("plan-hull") => {
                st.tab = Tab::Plan;
                st.plan.start_new("python");
            }
            Some("buy") => {
                st.tab = Tab::Buy;
                st.buy.mode = Mode::Build;
                st.buy.autorun = shot;
            }
            Some("buy-build") => {
                st.tab = Tab::Buy;
                st.buy.mode = Mode::Build;
            }
            Some("buy-one") => {
                st.tab = Tab::Buy;
                st.buy.mode = Mode::One;
                st.buy.item_text = "6A Frame Shift Drive".into();
                st.buy.item = shopping::find_item(&st.buy.item_text).ok();
                st.buy.autorun = shot;
            }
            _ => {}
        }
        st
    }
}

/// What a click on the Fleet page asks the app to do.
pub enum FleetAction {
    /// Open Navigation with this system as the destination.
    PlotTo(String),
    Workshop(String, Box<crate::refit::Order>),
}

/// What Where to buy looks for: one ship or module, or a whole build.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Mode {
    #[default]
    One,
    Build,
}

/// A search's answer with what it searched for and from where, so results always go with their own query.
type Found = Result<Outcome, String>;

/// Where to buy: one ship or module, or a build and its shopping list; the searches and what they found.
struct BuyUi {
    trader_job:Slot<Result<Vec<crate::refit::Stop>,String>>,
    trader_key:Option<(u64,char,nexus_journal::Timestamp)>,
    reset_scroll: bool,
    mode: Mode,
    /// One ship or module: what's typed, and what was picked.
    item_text: String,
    item: Option<shopping::Item>,
    item_error: Option<String>,
    one_job: Slot<Found>,
    /// The submitted query and origin, if still current.
    one_request: Option<(Search, String)>,
    paste: String,
    error: Option<String>,
    review: Option<(crate::refit::Order,u64)>,
    build: Option<Build>,
    /// Where the build came from: "pasted", or the ship's name.
    source: String,
    needs: Vec<Need>,
    /// Search near this system; empty: where the commander is.
    near: String,
    carriers: bool,
    max_age: Option<u32>,
    job: Slot<Found>,
    request: Option<(Search, String)>,
    autorun: bool,
    /// Search for the build just loaded on the next frame (the planner's Find stations).
    search: bool,
}

impl Default for BuyUi {
    fn default() -> Self {
        BuyUi {
            mode: Mode::One,
            item_text: String::new(),
            item: None,
            item_error: None,
            one_job: Slot::default(),
            one_request: None,
            paste: String::new(),
            error: None,
            trader_job:Slot::default(),
            trader_key:None,
            reset_scroll: false,
            review: None,
            build: None,
            source: String::new(),
            needs: Vec::new(),
            near: String::new(),
            carriers: true,
            max_age: None,
            job: Slot::default(),
            request: None,
            autorun: false,
            search: false,
        }
    }
}

impl BuyUi {
    fn load(&mut self, build: Build, source: String, gs: &GameState) {
        self.review=None;
        self.needs = shopping::needs(&build, &gs.fleet);
        self.build = Some(build);
        self.source = source;
        self.error = None;
        self.paste.clear();
        self.job = Slot::default();
        self.request = None;
        self.mode = Mode::Build;
    }

    /// Looks for one ship or module from now on (a pick here, or a click elsewhere such as the planner's).
    fn pick(&mut self, item: shopping::Item) {
        self.item_text = item.name();
        self.item = Some(item);
        self.item_error = None;
        self.mode = Mode::One;
        self.one_job = Slot::default();
        self.one_request = None;
    }

    /// What's typed names nothing: say so, and drop the last pick and its results rather than show them beside it.
    fn unpick(&mut self, error: String) {
        self.item = None;
        self.item_error = Some(error);
        self.one_job = Slot::default();
        self.one_request = None;
    }

    fn load_ship(&mut self, s: &Ship, gs: &GameState) {
        match s.loadout_json.as_deref().map(shopping::parse_build) {
            Some(Ok(b)) => self.load(b, s.display_name(), gs),
            Some(Err(e)) => {
                self.error = Some(e);
                self.mode = Mode::Build;
            }
            None => {
                self.error = Some("No loadout recorded for this ship yet: fly it once and Praetorium captures the build.".into());
                self.mode = Mode::Build;
            }
        }
    }
}

/// Bind the displayed outcome to the exact query and origin.
fn sync_search(slot: &mut Slot<Found>, request: &mut Option<(Search, String)>, current: Option<&(Search, String)>) {
    if request.is_some() && request.as_ref() != current {
        *slot = Slot::default();
        *request = None;
    }
}

fn start_search(ui: &Ui, slot: &mut Slot<Found>, spansh: &Spansh, rt: &tokio::runtime::Handle, q: Search) {
    let sp = spansh.clone();
    slot.last = None;
    slot.run_async(ui.ctx(), rt, async move { shopping::find(&sp, &q).await });
}

fn found(ui: &mut Ui, slot: &Slot<Found>, request: Option<&(Search, String)>) -> Option<FleetAction> {
    match (&slot.last, request) {
        (Some(Err(e)), _) => {
            ui.add(Label::new(RichText::new(format!("{} {e} Select Find stations to retry.", icon::WARNING_CIRCLE)).color(pal::bad())).wrap());
            None
        }
        (Some(Ok(out)), Some((q, from))) => outcome(ui, out, q, from),
        _ => None,
    }
}

pub fn show(ui: &mut Ui, gs: &GameState, st: &mut FleetUi, media: &Catalogue, spansh: &Spansh, rt: &tokio::runtime::Handle) -> Option<FleetAction> {
    st.buy.job.tick_result();
    st.buy.one_job.tick_result();
    if let Some(t) = widgets::tabs(ui, st.tab, &[(Tab::Ships, "Ships"), (Tab::Plan, "Plan a loadout"), (Tab::Buy, "Where to buy")]) {
        st.tab = t;
    }
    ui.add_space(12.0);
    if std::mem::take(&mut st.plan_autostart)
        && let Some(s) = gs.fleet.current()
    {
        st.plan.start_from_ship(s);
        if st.plan_demo {
            st.plan.demo_fsd();
        }
        if let Some(p) = st.plan_panel.take() {
            st.plan.show_panel(&p);
        }
    }
    match st.tab {
        Tab::Ships => {
            // Plan changes: the planner, starting from the ship as it is.
            if let Some(id) = ships_tab(ui, gs, st, media)
                && let Some(s) = gs.fleet.ships.get(&id)
            {
                st.plan.start_from_ship(s);
                st.tab = Tab::Plan;
            }
            None
        }
        Tab::Plan => {
            match plan::show(ui, gs, &mut st.plan) {
                // Where to buy what the plan adds: a refit of their ship of that type, so what's fitted isn't bought.
                // Either way Where to buy opens, with the search or with why there's none.
                Some(plan::PlanOut::Buy { loadout, source }) => {
                    match shopping::parse_build(&loadout) {
                        Ok(b) => {
                            st.buy.load(b, source, gs);
                            st.buy.search = true;
                        }
                        Err(e) => {
                            st.buy.mode = Mode::Build;
                            st.buy.error = Some(e);
                        }
                    }
                    st.tab = Tab::Buy;
                }
                Some(plan::PlanOut::BuyOne(symbol)) => {
                    match shopping::find_item(&symbol) {
                        Ok(item) => {
                            st.buy.pick(item);
                            st.buy.autorun = true;
                        }
                        Err(e) => {
                            st.buy.mode = Mode::One;
                            st.buy.item_text = nexus_data::outfitting::display_name(&symbol);
                            st.buy.unpick(e);
                        }
                    }
                    st.tab = Tab::Buy;
                }
                None => {}
            }
            None
        }
        Tab::Buy => buy_tab(ui, gs, &mut st.buy, spansh, rt),
    }
}

/// The ships and the selected one's loadout. Returns a ship whose "Plan changes" was clicked.
fn ships_tab(ui: &mut Ui, gs: &GameState, st: &mut FleetUi, media: &Catalogue) -> Option<u64> {
    st.selected = st.selected.filter(|id| gs.fleet.ships.contains_key(id));
    if gs.fleet.ships.is_empty() {
        empty(ui, icon::ROCKET, "No ships yet", "Your ships appear once the game records them: the one you fly when you start the game, the others when you open a shipyard.");
        return None;
    }
    let reveal = std::mem::take(&mut st.reveal_active);
    let scroll = |id: egui::Id| {
        let area = egui::ScrollArea::vertical().id_salt(id);
        if reveal { area.vertical_scroll_offset(0.) } else { area }
    };
    let selected = st.selected.or_else(|| gs.fleet.current().map(|ship| ship.id));
    let mut ships: Vec<&Ship> = gs.fleet.ships.values().collect();
    ships.sort_by(|a, b| (Some(b.id) == gs.fleet.current_ship_id).cmp(&(Some(a.id) == gs.fleet.current_ship_id)).then(b.total_value().cmp(&a.total_value())));
    let mut plan = None;
    // The ship list goes beside the loadout only where that leaves the loadout about 700 pt, which its module table
    // needs for long module names and engineering badges; in a narrower window the ships are pills above it.
    if ui.available_width() < 1050.0 {
        // The wrapped roster can itself exceed the viewport. Scroll it with the loadout.
        scroll(egui::Id::new("fleet-ships")).auto_shrink([false, false]).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
                for s in &ships {
                    let name = if s.name.trim().is_empty() { s.type_name.clone() } else { s.name.clone() };
                    let name = if Some(s.id) == gs.fleet.current_ship_id { format!("Active · {name}") } else { name };
                    if crate::widgets::pill(ui, selected == Some(s.id), &name).clicked() {
                        st.selected = Some(s.id);
                    }
                }
            });
            ui.add_space(crate::widgets::GAP);
            if let Some(s) = selected.and_then(|id| gs.fleet.ships.get(&id))
                && ship_detail(ui, media, s, gs)
            {
                plan = Some(s.id);
            }
        });
        return plan;
    }
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.set_width(330.0);
            ui.label(RichText::new(format!("{} ships · {}", ships.len(), short_credits(gs.fleet.total_value()))).font(display(16.0)).color(pal::gold()));
            scroll(egui::Id::new("shiplist")).show(ui, |ui| {
                for s in &ships {
                    ship_tile(ui, gs, s, selected == Some(s.id), st);
                    ui.add_space(4.0);
                }
            });
        });
        ui.add_space(crate::widgets::GAP - ui.spacing().item_spacing.x);
        ui.vertical(|ui| {
            scroll(egui::Id::new(("fleet-loadout", selected))).auto_shrink([false, false]).show(ui, |ui| {
                if let Some(s) = selected.and_then(|id| gs.fleet.ships.get(&id))
                    && ship_detail(ui, media, s, gs)
                {
                    plan = Some(s.id);
                }
            });
        });
    });
    plan
}

fn ship_tile(ui: &mut Ui, gs: &GameState, s: &Ship, selected: bool, st: &mut FleetUi) {
    let current = Some(s.id) == gs.fleet.current_ship_id;
    let fill = if selected { pal::card_hi() } else { pal::card() };
    let stroke = if selected { egui::Stroke::new(1.5, pal::accent()) } else { egui::Stroke::NONE };
    let resp = egui::Frame::new()
        .fill(fill)
        .stroke(stroke)
        .corner_radius(14)
        .inner_margin(14)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(if s.name.trim().is_empty() { &s.type_name } else { &s.name }).font(display(16.0)).color(pal::text()));
                if current {
                    badge(ui, "Active", pal::good());
                }
                if s.hot {
                    badge(ui, "Hot", pal::bad());
                }
            });
            // A hull newer than this build's ship list has no pad to show, rather than a wrong one.
            let kind = match nexus_data::ships::known_pad_size(&s.ship_type) {
                Some(pad) => format!("{} · {pad} pad", s.type_name),
                None => s.type_name.clone(),
            };
            ui.label(RichText::new(kind).color(pal::dim()));
            ui.horizontal_wrapped(|ui| {
                if s.max_jump_range > 0.0 {
                    ui.label(RichText::new(format!("{} {:.1} ly", icon::ARROW_FAT_RIGHT, s.max_jump_range)).color(pal::accent_soft()));
                }
                ui.label(RichText::new(short_credits(s.total_value())).color(pal::gold()));
                if s.engineered_modules() > 0 {
                    ui.label(RichText::new(format!("{} {}", icon::WRENCH, s.engineered_modules())).color(pal::purple()));
                }
            });
            let loc = match gs.ship_place(s) {
                ShipPlace::WithYou => gs.location.situation(),
                ShipPlace::Left(l) => format!("{} Left at {}", icon::MAP_PIN, l.text().unwrap_or_else(|| "a place your journal doesn't name".into())),
                ShipPlace::Away => format!("{} Not with you: your journal doesn't say where you left it", icon::MAP_PIN),
                ShipPlace::Stored(l) if l.in_transit_at(Timestamp::now()) => format!("{} In transit → {}", icon::TRUCK, l.text().unwrap_or_default()),
                ShipPlace::Stored(l) => format!("{} {}", icon::MAP_PIN, l.text().unwrap_or_default()),
                ShipPlace::Unknown => "Location unknown".into(),
            };
            ui.add(Label::new(RichText::new(loc).small().color(pal::dim())).wrap());
        })
        .response
        .interact(Sense::click());
    if resp.clicked() {
        st.selected = Some(s.id);
    }
    ui.add_space(4.0);
}

fn slot_group(slot: &str) -> (u8, &'static str) {
    let s = slot.to_ascii_lowercase();
    if s.contains("hardpoint") {
        if s.starts_with("tiny") { (1, "Utility") } else { (0, "Hardpoints") }
    } else if matches!(
        s.as_str(),
        "armour" | "powerplant" | "mainengines" | "frameshiftdrive" | "lifesupport" | "powerdistributor" | "radar" | "fueltank"
    ) {
        (2, "Core internals")
    } else if s.starts_with("slot") || s.contains("military") {
        (3, "Optional internals")
    } else {
        (4, "Other")
    }
}

/// The Loadout card's buttons for the ship's build, as they read from left to right.
#[derive(Clone, Copy)]
enum BuildButton {
    PlanChanges,
    CopyBuild,
    Edsy,
    Coriolis,
}

impl BuildButton {
    const ALL: [BuildButton; 4] = [BuildButton::PlanChanges, BuildButton::CopyBuild, BuildButton::Edsy, BuildButton::Coriolis];

    fn label(self) -> String {
        match self {
            BuildButton::PlanChanges => format!("{} Plan changes", icon::WRENCH),
            BuildButton::CopyBuild => format!("{} Copy build", icon::COPY),
            BuildButton::Edsy => format!("{} EDSY", icon::ARROW_SQUARE_OUT),
            BuildButton::Coriolis => format!("{} Coriolis", icon::ARROW_SQUARE_OUT),
        }
    }

    fn tip(self) -> Option<&'static str> {
        match self {
            BuildButton::PlanChanges => Some("Plan changes to this ship's modules and see what they come to (jump range, speed, shields, armour, power, cost), then find where to buy what's new"),
            BuildButton::CopyBuild => Some("Copy the build as the game records it, to paste into EDSY, Coriolis or Where to buy"),
            BuildButton::Edsy => Some("Open this exact build in edsy.org"),
            BuildButton::Coriolis => Some("Open this exact build in coriolis.io"),
        }
    }
}

/// The build's buttons in a row; `right_to_left` adds them from the right edge, so they still read in the same
/// order. Returns the one clicked.
fn build_buttons(ui: &mut Ui, right_to_left: bool) -> Option<BuildButton> {
    let mut clicked = None;
    let mut add = |ui: &mut Ui, b: BuildButton| {
        let r = ui.button(b.label());
        let r = match b.tip() {
            Some(tip) => r.on_hover_text(tip),
            None => r,
        };
        if r.clicked() {
            clicked = Some(b);
        }
    };
    if right_to_left {
        BuildButton::ALL.into_iter().rev().for_each(|b| add(ui, b));
    } else {
        BuildButton::ALL.into_iter().for_each(|b| add(ui, b));
    }
    clicked
}

/// The selected ship's loadout. Returns true when "Plan changes" was clicked.
fn ship_detail(ui: &mut Ui, media: &Catalogue, s: &Ship, gs: &GameState) -> bool {
    let status = match gs.fleet.current() {
        Some(active) if active.id == s.id => "Active ship",
        Some(_) => "Other ship",
        None => "Active ship unconfirmed",
    };
    let recorded = if s.loadout_ts.is_zero() {
        "Loadout time unknown".to_owned()
    } else {
        format!("Loadout recorded {}", s.loadout_ts.to_local_string("%Y-%m-%d %H:%M"))
    };
    ui.label(RichText::new(format!("{status} · Ship {} · {recorded}", s.id)).small().color(pal::dim()));
    let mut plan = false;
    card(ui, "Loadout", |ui| {
        let name = RichText::new(s.display_name()).font(display(22.0));
        match &s.loadout_json {
            None => {
                ui.add(Label::new(name).wrap());
            }
            Some(json) => {
                // The name and the buttons share a row while both fit whole; in a narrower card the buttons go under
                // the name (and wrap if they must) instead of running over it.
                let gap = ui.spacing().item_spacing.x;
                let font = egui::TextStyle::Button.resolve(ui.style());
                let pad = 2.0 * ui.spacing().button_padding.x;
                let buttons_w: f32 = BuildButton::ALL.iter().map(|b| ui.painter().layout_no_wrap(b.label(), font.clone(), pal::text()).size().x + pad + gap).sum();
                let name_w = ui.painter().layout_no_wrap(s.display_name(), display(22.0), pal::text()).size().x;
                let clicked = if name_w + gap + buttons_w <= ui.available_width() {
                    ui.horizontal(|ui| {
                        ui.label(name);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| build_buttons(ui, true)).inner
                    })
                    .inner
                } else {
                    ui.add(Label::new(name).wrap());
                    ui.horizontal_wrapped(|ui| build_buttons(ui, false)).inner
                };
                match clicked {
                    Some(BuildButton::PlanChanges) => plan = true,
                    Some(BuildButton::CopyBuild) => ui.ctx().copy_text(json.clone()),
                    Some(BuildButton::Edsy) => {
                        if let Some(url) = crate::export::edsy_url(json) {
                            ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                        }
                    }
                    Some(BuildButton::Coriolis) => {
                        if let Some(url) = crate::export::coriolis_url(json) {
                            ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                        }
                    }
                    None => {}
                }
            }
        }
        ui.add_space(6.0);
        let image = media.image(Subject::Ship, &s.ship_type);
        let stats = |ui: &mut Ui| {
            widgets::facts(ui, &[
                ("Jump range", format!("{:.2} ly", s.max_jump_range), pal::accent_soft()),
                ("Cargo", format!("{} t", s.cargo_capacity), pal::text()),
                ("Fuel", format!("{:.0} t", s.fuel_main_capacity), pal::cyan()),
                ("Unladen mass", format!("{:.1} t", s.unladen_mass), pal::text()),
                ("Hull", format!("{:.0}%", s.hull_health * 100.0), pal::text()),
            ]);
            ui.separator();
            widgets::facts(ui, &[
                ("Hull value", short_credits(s.hull_value), pal::gold()),
                ("Modules", short_credits(s.modules_value), pal::gold()),
                ("Journal rebuy", if s.rebuy > 0 { crate::widgets::credits(s.rebuy) } else { "Unverified".into() }, pal::gold()),
            ]);
            ui.horizontal_wrapped(|ui| {
                kv_inline(ui, "Loadout seen", if s.loadout_ts.is_zero() { "never".into() } else { s.loadout_ts.to_local_string("%d %b %Y") });
                if let Some(pad) = nexus_data::ships::known_pad_size(&s.ship_type) {
                    kv_inline(ui, "Landing pad", match pad { 'L' => "Large", 'M' => "Medium", _ => "Small" }.into());
                }
            });
        };
        if let Some(texture) = image {
            widgets::measured_rows(ui, &[492.0, 224.0], |ui, i| {
                if i == 0 {
                    stats(ui);
                } else {
                    let label = format!("Representative model · {}", s.type_name);
                    ui.add(egui::Image::new((texture.id(), texture.size_vec2()))
                        .max_size(egui::vec2(ui.available_width(), 124.0)).corner_radius(8.0).alt_text(&label));
                    footnote(ui, &label);
                    footnote(ui, crate::game_media::ATTRIBUTION);
                }
            });
        } else {
            stats(ui);
        }
    });
    ui.add_space(8.0);
    if s.modules.is_empty() {
        card(ui, "Modules", |ui| {
            ui.label(RichText::new("No loadout recorded for this ship yet — fly it once and Praetorium captures the full build.").color(pal::dim()));
        });
        return plan;
    }
    let mut modules: Vec<&ShipModule> = s.modules.iter().filter(|m| !m.item.contains("_cockpit") && !m.slot.eq_ignore_ascii_case("VesselVoice") && !m.slot.contains("Paint") && !m.slot.contains("Decal") && !m.slot.contains("Name") && !m.slot.contains("Bobble") && !m.slot.contains("Livery")).collect();
    modules.sort_by(|a, b| slot_group(&a.slot).0.cmp(&slot_group(&b.slot).0).then(a.slot.cmp(&b.slot)));
    // Preserve the full slot and module names, including the engineering tooltip
    // when the comparison folds onto multiple lines.
    let slots: Vec<String> = modules.iter().map(|m| nexus_data::outfitting::slot_display(&m.slot)).collect();
    let names: Vec<String> = modules.iter().map(|m| nexus_data::outfitting::display_name(&m.item)).collect();
    let values: Vec<String> = modules.iter().map(|m| m.value.map(short_credits).unwrap_or_default()).collect();
    // The game's names for blueprints ("G5 Increased FSD Range", not `FSD_LongRange`), as the Engineering page has them.
    let blueprints: Vec<Option<String>> = modules.iter().map(|m| m.engineering.as_ref().map(|e| format!("G{} {}", e.level, nexus_data::engineering::blueprint_name(&m.item, &e.blueprint)))).collect();
    let font = egui::TextStyle::Body.resolve(ui.style());
    let widest = |texts: &[String]| texts.iter().map(|t| widgets::line_width(ui, t, font.clone())).fold(0.0, f32::max);
    let engineering = blueprints.iter().flatten().map(|t| badge_size(ui, t).x)
        .chain(modules.iter().filter_map(|m| m.engineering.as_ref()?.experimental.as_ref()).map(|t| badge_size(ui, t).x))
        .fold(120.0, f32::max);
    let widths = [widest(&slots).clamp(120.0, 180.0), widest(&names).clamp(140.0, 260.0), widest(&values).max(72.0), engineering];
    let table = widgets::Comparison::new(ui, &["Slot", "Module", "Value", "Engineering"], &widths);
    if !table.stacked {
        table.header(ui, |ui, i| widgets::th(ui, table.labels[i]));
    }
    for (i, m) in modules.iter().enumerate() {
        table.row(ui, |ui, col| match col {
            0 => { ui.add(Label::new(RichText::new(&slots[i]).color(pal::dim())).wrap()); }
            1 => { ui.add(Label::new(RichText::new(&names[i]).color(if m.on { pal::text() } else { pal::faint() })).wrap()); }
            2 => { ui.label(RichText::new(&values[i]).color(pal::dim())); }
            _ => {
                if let (Some(e), Some(bp)) = (&m.engineering, &blueprints[i]) {
                    ui.horizontal_wrapped(|ui| {
                        for (text, tint) in [(Some(bp), pal::purple()), (e.experimental.as_ref(), pal::accent())] {
                            if let Some(text) = text {
                                if badge_size(ui, text).x > ui.max_rect().width() {
                                    ui.add(Label::new(RichText::new(text).color(tint)).wrap());
                                } else {
                                    badge(ui, text, tint);
                                }
                            }
                        }
                    }).response.on_hover_ui(|ui| {
                        for md in &e.modifiers {
                            if let Some(p) = md.improvement_pct() {
                                let col = if p >= 0.0 { pal::good() } else { pal::bad() };
                                ui.label(RichText::new(format!("{}: {:+.1}%", md.label, p)).color(col));
                            }
                        }
                    });
                }
            }
        });
    }
    plan
}

fn kv_inline(ui: &mut Ui, k: &str, v: String) {
    ui.label(RichText::new(k).color(pal::dim()));
    ui.label(RichText::new(v).color(pal::text()));
}

// ---------------------------------------------------------------------------------------------
// Where to buy

fn buy_tab(ui: &mut Ui, gs: &GameState, st: &mut BuyUi, spansh: &Spansh, rt: &tokio::runtime::Handle) -> Option<FleetAction> {
    if let Some((order,seen))=&mut st.review && *seen!=gs.events_applied {
        *seen=gs.events_applied;
        // Refresh quantities after game evidence changes. Withdraw obsolete
        // offers and never resubmit a search on the commander's behalf.
        match order.shopping(gs) {
            Ok((_,mut needs,notes))=>{
                for n in &mut needs {
                    if let Some(prev)=st.needs.iter().find(|p| p.symbol==n.symbol && p.count==n.count && p.had==n.had){
                        n.buy=prev.buy;
                    }
                }
                st.needs=needs;
                st.source=notes;
            }
            Err(e)=>*st=BuyUi{mode:Mode::Build,error:Some(e),..Default::default()},
        }
    }
    let mut search_now = std::mem::take(&mut st.search) && st.build.is_some();
    let mut one_now = false;
    if std::mem::take(&mut st.autorun) {
        match st.mode {
            // A screenshot run: the current ship's build, every row ticked as for a second ship like it (the ship's own
            // modules are all fitted, so none would be), searched on the first frame.
            Mode::Build => {
                if let Some(s) = gs.fleet.current() {
                    st.load_ship(s, gs);
                    st.needs.iter_mut().filter(|n| !n.retired()).for_each(|n| n.buy = true);
                    search_now = st.build.is_some();
                }
            }
            Mode::One => one_now = st.item.is_some(),
        }
    }
    let mut action = None;
    let mut scroll = egui::ScrollArea::vertical().id_salt("buy").auto_shrink([false, false]);
    if std::mem::take(&mut st.reset_scroll) {scroll=scroll.vertical_scroll_offset(0.);}
    scroll.show(ui, |ui| {
        widgets::segmented(ui, &mut st.mode, &[(Mode::One, "A ship or module"), (Mode::Build, "A whole build")]);
        ui.add_space(widgets::GAP);
        if st.mode == Mode::One {
            action = one_card(ui, gs, st, spansh, rt, one_now);
            return;
        }
        if let Some((order,_))=&st.review {
            let stops=order.pending_workshops(gs);
            if !stops.is_empty(){
                ui.collapsing("Workshop route options",|ui|{
                    footnote(ui,"Choose one workshop after sourcing. Check rank, permit, materials and experimental access first. Navigation previews the route.");
                    ui.horizontal_wrapped(|ui|{
                        for (name,system) in stops {
                            if ui.button(format!("Plot to {name} · {system}")).clicked(){action=Some(FleetAction::Workshop(system,Box::new(order.clone())));}
                        }
                    });
                });
            }
        }
        let avail = ui.available_width();
        if avail >= 880.0 {
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width((avail * 0.42).clamp(380.0, 560.0));
                    build_card(ui, gs, st);
                });
                ui.add_space(widgets::GAP - ui.spacing().item_spacing.x);
                ui.vertical(|ui| if let Some(a)=search_card(ui, gs, st, spansh, rt, search_now){action=Some(a);});
            });
        } else {
            build_card(ui, gs, st);
            ui.add_space(widgets::GAP);
            if let Some(a)=search_card(ui, gs, st, spansh, rt, search_now){action=Some(a);}
        }
    });
    action
}

/// The build's shopping list, or where to paste one.
fn build_card(ui: &mut Ui, gs: &GameState, st: &mut BuyUi) {
    if st.build.is_none() {
        card(ui, "Build", |ui| paste_box(ui, gs, st));
        return;
    }
    let (title, loadout) = match &st.build {
        Some(b) => (b.name.clone().map_or_else(|| nexus_data::ships::ship_name(&b.ship), |n| format!("{n} · {}", nexus_data::ships::ship_name(&b.ship))), b.loadout.clone()),
        None => return,
    };
    let mut change = false;
    card_with(
        ui,
        &title,
        |ui| {
            change = widgets::button(ui, "Change").on_hover_text("Paste another build or pick another ship").clicked();
            if st.review.is_some(){return;}
            if ui.button(format!("{} Coriolis", icon::ARROW_SQUARE_OUT)).on_hover_text("Open this build in coriolis.io: power, shields, jump range").clicked()
                && let Some(url) = crate::export::coriolis_url(&loadout)
            {
                ui.ctx().open_url(egui::OpenUrl::new_tab(url));
            }
            if ui.button(format!("{} EDSY", icon::ARROW_SQUARE_OUT)).on_hover_text("Open this build in edsy.org: power, shields, jump range").clicked()
                && let Some(url) = crate::export::edsy_url(&loadout)
            {
                ui.ctx().open_url(egui::OpenUrl::new_tab(url));
            }
        },
        |ui| {
            let to_buy = st
                .needs
                .iter()
                .filter(|n| n.selected_for_purchase())
                .count();
            let (summary, detail) = st.source.split_once('\n').unwrap_or((&st.source, ""));
            ui.label(
                RichText::new(format!(
                    "{to_buy} of {} to buy · from {summary}",
                    st.needs.len()
                ))
                .color(pal::dim()),
            );
            if !detail.is_empty() {
                ui.collapsing("Progress, materials and access", |ui| {
                    ui.label(detail);
                });
            }
            if st.review.is_some() {
                footnote(ui,"Review remaining quantities. Check storage, transfer costs and access in game. Find stations sends the selected query to Spansh. No purchase or approval here.");
            }
            if st.needs.iter().any(Need::retired) {
                footnote(ui, shopping::RETIRED_BUILD_SCOPE);
            } else if to_buy == 0 && st.needs.iter().all(|n| n.had) {
                ui.add_space(4.0);
                ui.add(Label::new(RichText::new(format!("{} You have all of it already: the hull, and every module fitted on it or in your storage. Tick what you'd buy again, for a second ship like it, or plan changes to it on the Plan a loadout tab.", icon::CHECK_CIRCLE)).color(pal::good())).wrap());
            }
            ui.add_space(2.0);
            let mut last = None;
            for n in &mut st.needs {
                if last != Some(n.group) {
                    widgets::section(ui, n.group.label());
                    last = Some(n.group);
                }
                need_row(ui, n);
            }
            ui.add_space(4.0);
            footnote(ui, "Untick what you don't need to buy. Stations sell modules plain: engineer them afterwards.");
        },
    );
    if change {
        // Another build: the search settings and the one-item search stay.
        let old = std::mem::take(st);
        *st = BuyUi { mode: Mode::Build, near: old.near, carriers: old.carriers, max_age: old.max_age, item_text: old.item_text, item: old.item, item_error: old.item_error, one_job: old.one_job, one_request: old.one_request, ..BuyUi::default() };
    }
}

fn need_row(ui: &mut Ui, n: &mut Need) {
    let name = if n.count > 1 { format!("{} ×{}", n.name, n.count) } else { n.name.clone() };
    if n.retired() {
        ui.label(RichText::new(name).color(pal::dim()));
        footnote(ui, shopping::RETIRED_ITEM_REASON);
        return;
    }
    let col = if n.buy { pal::text() } else { pal::dim() };
    ui.checkbox(&mut n.buy, RichText::new(name).color(col));
    let extra = n.unlock.is_some() || n.note.is_some() || !n.engineering.is_empty();
    if extra {
        ui.horizontal_wrapped(|ui| {
            ui.add_space(26.0);
            ui.spacing_mut().item_spacing.x = 6.0;
            if let Some(u) = n.unlock {
                badge(ui, u.label(), pal::warn()).on_hover_text(u.explain());
            }
            if !n.engineering.is_empty() {
                let mut e = n.engineering.clone();
                e.dedup();
                badge(ui, &e.join(" · "), pal::purple()).on_hover_text("Engineered in the build: stations sell the plain module, and engineers do the rest");
            }
            if let Some(note) = &n.note {
                ui.label(RichText::new(note).size(size::FOOTNOTE).color(pal::dim()));
            }
        });
    }
}

fn paste_box(ui: &mut Ui, gs: &GameState, st: &mut BuyUi) {
    ui.add(
        Label::new(
            RichText::new("Paste a ship build: exported from EDSY (OPS › Export… › SLEF) or Coriolis (name the build, then Export › SLEF), a link from EDSY or Coriolis that opens a build, or one of your ships' builds copied on the Ships tab.")
                .color(pal::dim()),
        )
        .wrap(),
    );
    ui.add_space(8.0);
    let (edit, too_large) = shopping::build_editor(ui, &mut st.paste, "Paste the build here", 4);
    // A pasted build reads at once, and a paste it can't read says why.
    if too_large || st.paste.len() > crate::export::MAX_BUILD_TEXT {
        st.paste.clear();
        st.error = Some(shopping::PASTE_TOO_LARGE.into());
    } else if edit.changed() {
        match shopping::parse_build(&st.paste) {
            Ok(b) => {
                st.load(b, "pasted".into(), gs);
                return;
            }
            Err(e) => st.error = (!st.paste.trim().is_empty()).then_some(e),
        }
    }
    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
        let ready = !st.paste.trim().is_empty();
        if ui.add_enabled_ui(ready, |ui| widgets::primary_button(ui, "Read build")).inner.clicked() {
            match shopping::parse_build(&st.paste) {
                Ok(b) => st.load(b, "pasted".into(), gs),
                Err(e) => st.error = Some(e),
            }
        }
    });
    if let Some(e) = &st.error {
        ui.add_space(4.0);
        ui.add(Label::new(RichText::new(format!("{} {e}", icon::WARNING_CIRCLE)).color(pal::bad())).wrap());
    }
    // Every ship, in the Ships tab's order; one whose modules the journal never recorded can't be picked, and says why.
    let mut mine: Vec<&Ship> = gs.fleet.ships.values().collect();
    mine.sort_by(|a, b| (Some(b.id) == gs.fleet.current_ship_id).cmp(&(Some(a.id) == gs.fleet.current_ship_id)).then(b.total_value().cmp(&a.total_value())));
    if !mine.is_empty() {
        ui.add_space(10.0);
        ui.label(RichText::new("Or start from one of your ships").color(pal::dim()));
        ui.add_space(4.0);
        let mut pick = None;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
            for s in &mine {
                let name = ship_label(s);
                let known = s.loadout_json.is_some();
                // A pill as widgets::pill draws it, greyed when there's no build. (Not add_enabled_ui: its child Ui gets
                // only the rest of the row, and the name then wraps a letter a line.)
                let text = RichText::new(&name).size(size::CALLOUT).color(pal::text());
                let r = ui.add_enabled(known, egui::Button::new(text).fill(pal::card_hi()).corner_radius(egui::CornerRadius::same(255)).min_size(egui::vec2(0.0, 30.0)));
                if r.clicked() {
                    pick = Some(*s);
                }
                if !known {
                    r.on_disabled_hover_text(format!("No recorded build yet. {WHEN_BUILDS_ARE_RECORDED}"));
                }
            }
        });
        let unknown = mine.iter().filter(|s| s.loadout_json.is_none()).count();
        if unknown > 0 {
            ui.add_space(2.0);
            let which = match unknown {
                n if n == mine.len() => "None of your ships has a recorded build yet".to_string(),
                1 => "One of your ships has no recorded build yet, so it can't be picked".to_string(),
                n => format!("{n} of your {} ships have no recorded build yet, so they can't be picked", mine.len()),
            };
            footnote(ui, &format!("{which}. {WHEN_BUILDS_ARE_RECORDED}"));
        }
        if let Some(s) = pick {
            st.load_ship(s, gs);
        }
    }
}

/// A ship as a pill names it: "Wayfarer · Krait Phantom", or the type alone when it has no name of its own (or is
/// named after its type).
fn ship_label(s: &Ship) -> String {
    let name = s.name.trim();
    if name.is_empty() || name.eq_ignore_ascii_case(&s.type_name) { s.type_name.clone() } else { format!("{name} · {}", s.type_name) }
}

/// Why a ship has no build to start from.
const WHEN_BUILDS_ARE_RECORDED: &str = "The game writes a ship's modules to its journal only while you fly it (when you board it, log in in it or change its outfitting), and the journals Praetorium has read have none for ships you haven't flown since they begin. Fly a ship once and its build appears.";

/// Where to search, the search button and what it found.
fn search_card(ui: &mut Ui, gs: &GameState, st: &mut BuyUi, spansh: &Spansh, rt: &tokio::runtime::Handle, search_now: bool) -> Option<FleetAction> {
    let mut action = None;
    card(ui, "Find stations", |ui| {
        let Some(build) = &st.build else {
            ui.add(Label::new(RichText::new("Paste a build or pick one of your ships, and this finds the nearest stations that sell all of it: starports, outposts, settlements and fleet carriers.").color(pal::dim())).wrap());
            return;
        };
        let ship = build.ship.clone();
        let name = nexus_data::ships::ship_name(&ship);
        search_settings(ui, gs, st, Some(&ship), &format!("{} {name}", a_or_an(&name)));
        let (near, from) = near_ref(gs, &st.near);
        let current = (Search::new(&st.needs, Some(&ship), near, st.carriers, st.max_age), from);
        sync_search(&mut st.job, &mut st.request, Some(&current));
        ui.add_space(4.0);
        let busy = st.job.busy();
        let wanted = current.0.wanted.len();
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(10.0, 10.0);
            let label = if busy { format!("{} Searching…", icon::HOURGLASS) } else { format!("{} Find stations", icon::MAGNIFYING_GLASS) };
            let clicked = ui.add_enabled_ui(!busy && wanted > 0, |ui| widgets::primary_button(ui, &label)).inner.clicked();
            if (clicked || search_now) && !busy && wanted > 0 {
                start_search(ui, &mut st.job, spansh, rt, current.0.clone());
                st.request = Some(current);
            }
            if busy {
                ui.spinner();
                ui.label(RichText::new("Spansh checks the nearest stations first, a page at a time").color(pal::dim()));
            } else if wanted == 0 {
                let message = if st.needs.iter().any(Need::retired) {
                    "No searchable items selected"
                } else {
                    "Nothing ticked to buy"
                };
                ui.label(RichText::new(message).color(pal::dim()));
            }
        });
        ui.add_space(8.0);
        action = found(ui, &st.job, st.request.as_ref());
        if let Some((order,_))=&st.review && order.journey.is_some(){
            ui.collapsing("Combined itinerary · review stops",|ui|{
                let stock=st.job.last.as_ref().and_then(|r|r.as_ref().ok()).zip(st.request.as_ref().map(|(q,_)|q));
                if stock.is_none() && wanted>0 {ui.label("Use Find stations to include quoted purchases before the trader legs.");}
                let traders=st.trader_job.last.as_ref().and_then(|v|v.as_ref().ok()).map_or(&[][..],Vec::as_slice);
                if let Some((note,stops))=order.destinations(gs,traders,stock){
                    let mut from=gs.location.star_pos.unwrap_or_default();
                    for (i,s) in stops.iter().enumerate(){
                        let distance=from.into_iter().zip(s.pos).map(|(a,b)|(a-b).powi(2)).sum::<f64>().sqrt();
                        from=s.pos;
                        ui.label(format!("{}. {} · {} · {:.1} ly · {}",i+1,s.name,s.system,distance,s.action));
                        if ui.button(format!("Review leg {} to {} in Navigation",i+1,s.system)).clicked(){
                            action=Some(FleetAction::PlotTo(s.system.clone()));
                        }
                    }
                    footnote(ui,&note);
                }else{ui.label("Refresh the intended ship and current location.");}
            });
        }
        ui.add_space(6.0);
        footnote(
            ui,
            "Stations, prices and data dates come from Spansh, which players' tools keep up to date through EDDN; a station's list is only as new as the last visit by someone who shares data. Outfitting rarely changes, but fleet carriers move and their owners change what they stock. Each station is checked for the exact module, a weapon's mount and the hull's own bulkheads included.",
        );
        ui.label(RichText::new("Station data © Spansh (spansh.co.uk)").size(size::CAPTION).color(pal::faint()));
    });
    action
}

/// One ship or module: type it, pick it, and the nearest stations that sell it.
fn one_card(ui: &mut Ui, gs: &GameState, st: &mut BuyUi, spansh: &Spansh, rt: &tokio::runtime::Handle, search_now: bool) -> Option<FleetAction> {
    let mut action = None;
    card(ui, "Find a ship or module", |ui| {
        ui.add(Label::new(RichText::new("Type what you want to buy and pick it from the list: Praetorium finds the nearest stations that sell it, starports, outposts, settlements and fleet carriers.").color(pal::dim())).wrap());
        ui.add_space(8.0);
        let width = ui.available_width().min(560.0);
        let done = widgets::autocomplete(ui, "buy-one", &mut st.item_text, "A ship or module: Anaconda, 6A FSD, gimballed multi-cannon…", width, |typed| {
            shopping::suggest(typed, 80).into_iter().map(|i| widgets::Suggestion { text: i.name(), detail: i.kind(), starred: false }).collect()
        });
        let mut run = search_now;
        if let Some(name) = done.picked.or_else(|| done.submitted.then(|| st.item_text.clone())) {
            match pick_by_name(&name) {
                Ok(item) => {
                    st.pick(item);
                    run = true;
                }
                Err(e) => st.unpick(e),
            }
        }
        if let Some(e) = &st.item_error {
            ui.add_space(4.0);
            ui.add(Label::new(RichText::new(format!("{} {e}", icon::WARNING_CIRCLE)).color(pal::bad())).wrap());
        }
        ui.add_space(10.0);
        // A hull is bought where it lands (its own pad); a module, where the ship you fly lands.
        let flying = gs.fleet.current();
        let flying_type = flying.map(|s| s.ship_type.as_str());
        let hull = st.item.map_or(flying_type, |i| i.pad_hull(flying_type));
        let who = match st.item {
            Some(shopping::Item::Hull(s)) => format!("{} {}", a_or_an(&s.name), s.name),
            _ => flying.map_or_else(|| "Your ship".into(), |s| format!("Your {}", s.type_name)),
        };
        search_settings(ui, gs, st, hull, &who);
        let current = |st: &BuyUi| st.item.filter(|i| i.name().eq_ignore_ascii_case(st.item_text.trim())).map(|item| {
            let (near, from) = near_ref(gs, &st.near);
            (Search::new(&[item.need()], item.pad_hull(flying_type), near, st.carriers, st.max_age), from)
        });
        let query = current(st);
        sync_search(&mut st.one_job, &mut st.one_request, query.as_ref());
        ui.add_space(4.0);
        let busy = st.one_job.busy();
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(10.0, 10.0);
            let label = if busy { format!("{} Searching…", icon::HOURGLASS) } else { format!("{} Find stations", icon::MAGNIFYING_GLASS) };
            let typed = !st.item_text.trim().is_empty();
            let clicked = ui.add_enabled_ui(!busy && (st.item.is_some() || typed), |ui| widgets::primary_button(ui, &label)).inner.clicked();
            // A click searches for what the field says: typed over the last pick, it's looked up first.
            if clicked && st.item.is_none_or(|i| i.name() != st.item_text.trim()) {
                match pick_by_name(&st.item_text) {
                    Ok(item) => st.pick(item),
                    Err(e) => st.unpick(e),
                }
            }
            if !busy && (clicked || run) && let Some(query) = current(st) {
                start_search(ui, &mut st.one_job, spansh, rt, query.0.clone());
                st.one_request = Some(query);
            }
            if busy {
                ui.spinner();
                ui.label(RichText::new("Spansh checks the nearest stations first, a page at a time").color(pal::dim()));
            } else if let Some(item) = st.item {
                ui.label(RichText::new(format!("{} · {}", item.name(), item.kind())).color(pal::dim()));
                if let Some(u) = item.need().unlock {
                    badge(ui, u.label(), pal::warn()).on_hover_text(u.explain());
                }
            } else {
                ui.label(RichText::new("Pick a ship or module first").color(pal::dim()));
            }
        });
        ui.add_space(8.0);
        action = found(ui, &st.one_job, st.one_request.as_ref());
        ui.add_space(6.0);
        footnote(
            ui,
            "Stations, prices and data dates come from Spansh, which players' tools keep up to date through EDDN; a station's list is only as new as the last visit by someone who shares data. Fleet carriers move, and their owners change what they stock. Each station is checked for the exact module, a weapon's mount and a hull's own bulkheads included. To buy a whole build at once, switch to A whole build.",
        );
        ui.label(RichText::new("Station data © Spansh (spansh.co.uk)").size(size::CAPTION).color(pal::faint()));
    });
    action
}

/// What a picked or typed name is: the suggestion of that name (each is offered once), else a lookup by name.
fn pick_by_name(name: &str) -> Result<shopping::Item, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("Type a ship or module first.".into());
    }
    shopping::suggest(name, 200).into_iter().find(|i| i.name().eq_ignore_ascii_case(name)).map_or_else(|| shopping::find_item(name), Ok)
}

/// Where to search from and which stations count, all in view: near which system, the landing pad `hull` needs
/// (`who` lands there: "An Anaconda", "Your Kestrel Mk II"), fleet carriers, and how old a station's list may be.
fn search_settings(ui: &mut Ui, gs: &GameState, st: &mut BuyUi, hull: Option<&str>, who: &str) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(10.0, 10.0);
        ui.label(RichText::new("Near").color(pal::dim()));
        ui.add(TextEdit::singleline(&mut st.near).hint_text(gs.location.system.as_str()).desired_width(190.0).margin(egui::Margin::symmetric(10, 6)));
        match hull.and_then(nexus_data::ships::known_pad_size) {
            Some(pad) => badge(ui, &format!("{pad} pad"), pal::gray()).on_hover_text(format!("{who} lands on {} pads: stations without one are left out.", pad_word(pad))),
            None if hull.is_none() => badge(ui, "Any pad", pal::gray()).on_hover_text("Praetorium doesn't know which ship you fly yet, so stations with any pad are listed: check a station's pads before you fly there."),
            None => badge(ui, "Pad unknown · searching large", pal::warn()).on_hover_text("The hull pad is unknown. The search requires a reported large pad as a conservative bound."),
        };
        widgets::toggle(ui, &mut st.carriers, "Fleet carriers").on_hover_text("Carriers sell what their owner stocks, and they move. Those that let only the owner's friends or squadron dock are left out.");
        ui.label(RichText::new("Outfitting data no older than").color(pal::dim()));
        widgets::segmented(ui, &mut st.max_age, &[(None, "Any age"), (Some(30), "30 days"), (Some(7), "7 days")]);
    });
}

/// Where a search starts: the system typed, else where the commander is (their coordinates when known), and its name.
fn near_ref(gs: &GameState, typed: &str) -> (Reference, String) {
    let typed = typed.trim();
    match (typed.is_empty(), gs.location.star_pos) {
        (true, Some([x, y, z])) => (Reference::Coords(Coords::new(x, y, z)), gs.location.system.clone()),
        (true, None) => (Reference::System(gs.location.system.clone()), gs.location.system.clone()),
        (false, _) => (Reference::System(typed.to_string()), typed.to_string()),
    }
}

fn a_or_an(word: &str) -> &'static str {
    if word.starts_with(['A', 'E', 'I', 'O', 'U']) { "An" } else { "A" }
}

fn pad_word(pad: char) -> &'static str {
    match pad {
        'L' => "large",
        'M' => "medium or large",
        _ => "any",
    }
}

/// The search's answer: the stations that sell everything, or the stops that cover it between them.
fn outcome(ui: &mut Ui, out: &Outcome, q: &Search, from: &str) -> Option<FleetAction> {
    footnote(ui,"Reported listings only. Confirm stock, price and docking before travelling.");
    let n = q.wanted.len();
    let all: Vec<usize> = (0..n).collect();
    if !out.one_stop.is_empty() {
        let what = if n == 1 { format!("Listings near {from} for {}", q.wanted[0].name) } else { format!("Listings near {from} for all {n} selected items") };
        ui.label(RichText::new(what).font(display(size::HEADLINE)).color(pal::gold()));
        stats_line(ui, out, q);
        ui.add_space(6.0);
        let rows: Vec<Row> = out.one_stop.iter().map(|o| Row { offer: o, items: all.clone(), distance: format!("{:.1} ly", o.distance_ly) }).collect();
        let action = offers_table(ui, "buy-one-stop", &rows, q);
        arx_note(ui, &rows, q);
        return action;
    }
    let Some(first) = &out.first else {
        let what = if n == 1 { q.wanted[0].name.clone() } else { format!("any of these {n} items") };
        empty(ui, icon::STOREFRONT, "No station found", &format!("Spansh knows no station near {from} that sells {what}{}. Try without the data-age limit, with fleet carriers, or from another system.", pad_clause(q)));
        return None;
    };
    ui.label(RichText::new(format!("No matching listing near {from} covers all {n} selected items")).font(display(size::HEADLINE)).color(pal::warn()));
    stats_line(ui, out, q);
    ui.add_space(6.0);
    let have: Vec<usize> = all.iter().copied().filter(|&i| first.sells(i)).collect();
    let rest: Vec<usize> = all.iter().copied().filter(|&i| !first.sells(i)).collect();
    let mut rows = vec![Row { offer: first, items: have.clone(), distance: format!("{:.1} ly", first.distance_ly) }];
    if let Some(second) = &out.second {
        rows.push(Row { offer: second, items: rest.clone(), distance: format!("+{:.1} ly", second.distance_ly) });
        itinerary(ui,&rows,q);
    let action = offers_table(ui, "buy-stops", &rows, q);
        ui.add_space(4.0);
        footnote(ui, &format!("Two stops: {} sells {} of the {n}, and {}, {:.1} ly further, the rest.", first.station, have.len(), second.station, second.distance_ly));
        arx_note(ui, &rows, q);
        return action;
    }
    // No second stop has all the rest: the nearest seller of each piece.
    let mut nowhere = Vec::new();
    for (i, seller) in &out.elsewhere {
        match seller {
            Some(o) => rows.push(Row { offer: o, items: vec![*i], distance: format!("{:.1} ly", o.distance_ly) }),
            None => nowhere.extend(q.wanted.get(*i).map(|w| w.name.as_str())),
        }
    }
    itinerary(ui,&rows,q);
    let action = offers_table(ui, "buy-stops", &rows, q);
    ui.add_space(4.0);
    footnote(ui, &format!("{} sells {} of the {n}. No one station near it sells the rest, so the rows under it are the nearest seller of each other piece.", first.station, have.len()));
    arx_note(ui, &rows, q);
    if !nowhere.is_empty() {
        ui.add(Label::new(RichText::new(format!("{} No station Spansh knows near {from} sells: {}.", icon::WARNING_CIRCLE, nowhere.join(", "))).color(pal::warn())).wrap());
    }
    if out.not_looked_up > 0 {
        footnote(ui, &format!("{} more weren't looked up one by one (at most {} are).", out.not_looked_up, shopping::SINGLES));
    }
    action
}

fn itinerary(ui:&mut Ui,rows:&[Row],q:&Search){
    let mut stops:Vec<(&Offer,Vec<usize>)>=Vec::new();
    for row in rows {
        if let Some((_,items))=stops.iter_mut().find(|(s,_)|s.market_id!=0 && s.market_id==row.offer.market_id && s.system==row.offer.system){
            items.extend(&row.items);
        } else {stops.push((row.offer,row.items.clone()));}
    }
    stops.sort_by_key(|(_,items)|!items.iter().any(|&i|q.wanted[i].hull));
    ui.collapsing("Review purchase order",|ui|{
        for (i,(o,items)) in stops.iter().enumerate(){
            let names=items.iter().map(|&k|format!("{} × {}",q.wanted[k].name,q.wanted[k].count)).collect::<Vec<_>>();
            ui.label(format!("{}. {} · {} · {}",i+1,o.system,o.station,names.join(", ")));
        }
        footnote(ui,"Listed items only. Check the hull first, then modules, then engineering. Distances below use the original search legs.");
    });
}

/// When none of the listed stations has a credit price for the hull: new hulls are sold for ARX
/// first (early access), and FDevIDs isn't a reliable guide to when that ends.
fn arx_note(ui: &mut Ui, rows: &[Row], q: &Search) {
    let Some(hull) = q.wanted.iter().position(|w| w.hull) else { return };
    let sellers: Vec<_> = rows.iter().filter_map(|r| r.offer.sells.iter().find(|(i, _)| *i == hull)).collect();
    if !sellers.is_empty() && sellers.iter().all(|(_, price)| price.is_none()) {
        ui.add_space(2.0);
        ui.add(Label::new(RichText::new(format!("{} Spansh lists no credit price for the {} at these stations: it may still be sold for ARX only (early access), so the totals leave it out.", icon::INFO, q.wanted[hull].name)).color(pal::warn())).wrap());
    }
}

fn pad_clause(q: &Search) -> String {
    match q.pad {
        'L' => " with a large pad".into(),
        'M' => " with a medium or large pad".into(),
        _ => String::new(),
    }
}

/// One station in a results table: what to buy there, and its distance as shown.
struct Row<'a> {
    offer: &'a Offer,
    items: Vec<usize>,
    distance: String,
}

/// Stations with their distance, data age, price and buttons. Inside the tab's own scroll area,
/// so the table doesn't scroll by itself.
fn offers_table(ui: &mut Ui, id: &str, rows: &[Row], q: &Search) -> Option<FleetAction> {
    let mut action = None;
    ui.push_id(id, |ui| {
        let mut widths = [190.0, 72.0, 78.0, 112.0, 72.0];
        for r in rows {
            let (total, _) = r.offer.cost(&r.items, &q.wanted);
            for (i, value) in [(1, r.distance.clone()), (2, data_age(r.offer.updated).0), (3, exact_price(total))] {
                widths[i] = (widgets::line_width(ui, &value, egui::TextStyle::Body.resolve(ui.style())) + 4.0).max(widths[i]);
            }
        }
        let table = widgets::Comparison::new(ui, &["Station", "Distance", "Data", "Price", ""], &widths);
        if !table.stacked {
            table.header(ui, |ui, i| widgets::th(ui, table.labels[i]));
        }
        for r in rows {
            table.row(ui, |ui, i| match i {
                0 => station_cell(ui, r, q),
                1 => { ui.label(RichText::new(&r.distance).color(pal::text())); }
                2 => {
                    let (age, col) = data_age(r.offer.updated);
                    ui.label(RichText::new(age).color(col)).on_hover_text("When Spansh last had this station's outfitting list (the shipyard too, for a hull)");
                }
                3 => price_cell(ui, r, q),
                _ => {
                    ui.horizontal(|ui| {
                        if widgets::icon_button(ui, icon::NAVIGATION_ARROW, "Plot a route there on the Navigation page").clicked() {
                            action = Some(FleetAction::PlotTo(r.offer.system.clone()));
                        }
                        if r.offer.market_id > 0 && widgets::icon_button(ui, icon::ARROW_SQUARE_OUT, "Open on Spansh: everything this station sells").clicked() {
                            ui.ctx().open_url(egui::OpenUrl::new_tab(nexus_spansh::station_url(r.offer.market_id)));
                        }
                    });
                }
            });
        }
    });
    action
}

/// What was left out of the stations Spansh matched, and why.
fn stats_line(ui: &mut Ui, out: &Outcome, q: &Search) {
    let s = &out.stats;
    let mut parts = Vec::new();
    if s.not_exact > 0 {
        parts.push(format!("{} sold a different mount or another hull's bulkheads", s.not_exact));
    }
    if s.closed > 0 {
        parts.push(format!("{} carriers let only friends or their squadron dock", s.closed));
    }
    if s.no_pad > 0 {
        parts.push(format!("{} have no {} pad", s.no_pad, pad_word(q.pad)));
    }
    let matched = if s.matched >= 10_000 { "over 10,000".to_string() } else { nexus_data::names::group_digits(s.matched as i64) };
    let mut line = format!("Spansh matched {matched} stations by module name; the nearest {} were checked one by one", s.read);
    if !parts.is_empty() {
        line.push_str(&format!(": {}", parts.join(", ")));
    }
    line.push('.');
    footnote(ui, &line);
}

/// The station's name over its system (click to copy), its state, and what to buy there.
fn station_cell(ui: &mut Ui, r: &Row, q: &Search) {
    let o = r.offer;
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 1.0;
        let (mark, tip) = if o.carrier {
            (format!("{} ", icon::ANCHOR), "Fleet carrier: its owner stocks it, and it moves")
        } else if o.planetary {
            (format!("{} ", icon::PLANET), "Planetary port or settlement")
        } else {
            (String::new(), "")
        };
        let name = ui.add(Label::new(RichText::new(format!("{mark}{}", o.station)).color(pal::text())).wrap());
        let kind = o.station_type.as_deref().unwrap_or("Station");
        name.on_hover_text(if tip.is_empty() { kind.to_string() } else { format!("{kind}. {tip}") });
        let sys = match o.arrival_ls {
            Some(ls) => format!("{} · {ls:.0} ls", o.system),
            None => o.system.clone(),
        };
        if ui.add(Label::new(RichText::new(sys).size(size::CAPTION).color(pal::dim())).wrap().sense(Sense::click())).on_hover_text("Click to copy the system").clicked() {
            ui.ctx().copy_text(o.system.clone());
        }
        if let Some(state) = &o.state {
            badge(ui, state, pal::warn()).on_hover_text("Spansh last saw the station in this state: its services may be down");
        }
        if r.items.len() < q.wanted.len() {
            let names: Vec<&str> = r.items.iter().filter_map(|&i| q.wanted.get(i)).map(|w| w.name.as_str()).collect();
            ui.add(Label::new(RichText::new(format!("Buy {} here", list_or_count(&names))).size(size::CAPTION).color(pal::accent_soft())).wrap()).on_hover_text(names.join("\n"));
        }
    });
}

fn exact_price(total: u64) -> String {
    format!("{} Cr", nexus_data::names::group_unsigned(total))
}

/// What the row's items cost there, and a tooltip for what has no price.
fn price_cell(ui: &mut Ui, r: &Row, q: &Search) {
    let (total, unpriced) = r.offer.cost(&r.items, &q.wanted);
    let price = if total > 0 || unpriced < r.items.len() { exact_price(total) } else { "—".into() };
    let label = ui.label(RichText::new(price).color(pal::gold()));
    if unpriced > 0 {
        let hull = r.items.iter().any(|&i| q.wanted.get(i).is_some_and(|w| w.hull) && r.offer.sells.iter().any(|(j, p)| *j == i && p.is_none()));
        let why = if hull { " A hull without a credit price may be sold for ARX only (early access)." } else { "" };
        label.on_hover_text(format!("{unpriced} of these have no price on Spansh, so the total leaves them out.{why}"));
    }
}

/// "the Anaconda and 4A Gimballed Multi-cannon", "these 22".
fn list_or_count(names: &[&str]) -> String {
    match names {
        [] => "nothing".into(),
        [a] => (*a).to_string(),
        [a, b] => format!("{a} and {b}"),
        [a, b, c] => format!("{a}, {b} and {c}"),
        _ => format!("these {}", names.len()),
    }
}

/// "today", "3 d ago", "5 wk ago", "7 mo ago": green within a week, warning past a month.
fn data_age(updated: Option<i64>) -> (String, egui::Color32) {
    let Some(t) = updated else { return ("unknown".into(), pal::faint()) };
    let days = (nexus_journal::Timestamp::now().0 - t).max(0) / 86_400;
    let text = match days {
        0 => "today".to_string(),
        1..=13 => format!("{days} d ago"),
        14..=59 => format!("{} wk ago", days / 7),
        60..=729 => format!("{} mo ago", days / 30),
        _ => format!("{} y ago", days / 365),
    };
    let col = if days <= 7 { pal::good() } else if days <= 30 { pal::dim() } else { pal::warn() };
    (text, col)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_words() {
        assert_eq!(list_or_count(&["Anaconda", "4A Gimballed Multi-cannon"]), "Anaconda and 4A Gimballed Multi-cannon");
        assert_eq!(list_or_count(&["a", "b", "c", "d"]), "these 4");
        assert_eq!(a_or_an("Anaconda"), "An");
        assert_eq!(a_or_an("Python"), "A");
        assert_eq!(data_age(None).0, "unknown");
        assert_eq!(data_age(Some(nexus_journal::Timestamp::now().0 - 3 * 86_400)).0, "3 d ago");
        assert_eq!(data_age(Some(nexus_journal::Timestamp::now().0 - 200 * 86_400)).0, "6 mo ago");
    }
}


#[cfg(test)]
mod phase01dd_worker_tests {
    use super::*;

    #[test]
    fn phase01dd_changed_shopping_query_retires_running_and_completed_results() {
        let rt = tokio::runtime::Builder::new_current_thread().build().unwrap();
        let mut slot = Slot::<Found>::default();
        let a = (Search::new(&[], Some("python"), Reference::System("Sol".into()), false, None), "Sol".into());
        let b = (Search::new(&[], Some("python"), Reference::System("Sol".into()), true, None), "Sol".into());
        let mut request = Some(a.clone());
        slot.last = Some(Err("previous result".into()));
        slot.run_async(&egui::Context::default(), rt.handle(), std::future::pending());
        sync_search(&mut slot, &mut request, Some(&a));
        assert!(slot.busy());
        sync_search(&mut slot, &mut request, Some(&b));
        assert!(!slot.busy());
        assert!(slot.last.is_none());
        assert!(request.is_none());
    }
}

#[cfg(test)]
#[test]
fn design_02b_03_ship_and_offer() {
    let mut gs = GameState::default();
    for (id, name) in [(1, "Dawn"), (2, "Far Horizon")] {
        gs.fleet.ships.insert(id, Ship { id, name: name.into(), ship_type: "adder".into(), type_name: "Adder".into(),
            modules: vec![ShipModule {
                slot: "FrameShiftDrive".into(), item: "int_hyperdrive_size5_class5".into(), on: true,
                engineering: Some(nexus_model::fleet::ModuleEngineering {
                    blueprint: "FSD_LongRange".into(), level: 5, experimental: Some("Mass Manager".into()), ..Default::default()
                }), ..Default::default()
            }],
            max_jump_range: 31.24, loadout_json: Some("synthetic build".into()), ..Default::default() });
    }
    gs.fleet.current_ship_id = Some(1);
    let mut screen = crate::interaction::Screen::new(490.0, 950.0);
    let media = Catalogue::load(&screen.ctx);
    let mut st = FleetUi::default();
    let mut draw = |ui: &mut Ui| { ships_tab(ui, &gs, &mut st, &media); };
    screen.settle(&mut draw);
    screen.whole("Active · Dawn");
    screen.click("Far Horizon", &mut draw);
    screen.settle(&mut draw);
    for width in [489.0, 715.0, 716.0, 717.0, 1049.0, 1050.0, 1051.0, 490.0] {
        screen.size.x = width;
        screen.settle(&mut draw);
        screen.whole("Other ship · Ship 2");
        screen.whole("31.24 ly");
        screen.whole("Mass Manager");
        screen.whole("G5 Increased FSD Range");
    }
    screen.click("Copy build", &mut draw);
    assert_eq!(st.selected, Some(2));
    assert_eq!(screen.copied, ["synthetic build"]);
    st.tab = Tab::Buy;
    st.inspect_active();
    assert!(matches!(st.tab, Tab::Ships) && st.selected.is_none());
    screen.settle(|ui| { ships_tab(ui, &gs, &mut st, &media); });
    screen.whole("Active ship · Ship 1");
    gs.fleet.current_ship_id = Some(2);
    screen.settle(|ui| { ships_tab(ui, &gs, &mut st, &media); });
    screen.whole("Active ship · Ship 2");

    let mut q = Search::new(&[], None, Reference::System("Sol".into()), false, None);
    q.wanted.push(shopping::Wanted { symbol: "adder".into(), name: "Adder".into(), hull: true, count: 1 });
    let offer = Offer {
        station: "Meridian Research and Development Platform".into(), system: "Gamma".into(),
        market_id: 12, station_type: None, carrier: false, planetary: false, distance_ly: 41.2,
        arrival_ls: Some(12.0), pos: None, state: Some("Damaged".into()), updated: Some(1),
        sells: vec![(0, Some(123_456_789_012))],
    };
    let rows = [Row { offer: &offer, items: vec![0], distance: "41.2 ly".into() }];
    let mut route = None;
    let mut draw = |ui: &mut Ui| {
        if let Some(a) = offers_table(ui, "offers", &rows, &q) {
            route = Some(a);
        }
    };
    for w in [419.0, 420.0, 421.0, 720.0, 1050.0] {
        screen.size.x = w;
        screen.settle(&mut draw);
        screen.whole("123,456,789,012 Cr");
        screen.rect("Meridian Research and Development Platform");
        screen.whole("41.2 ly");
    }
    screen.click("Gamma", &mut draw);
    screen.click(icon::NAVIGATION_ARROW, &mut draw);
    assert_eq!(screen.copied.last().unwrap(), "Gamma");
    assert!(matches!(route, Some(FleetAction::PlotTo(s)) if s == "Gamma"));
}

#[cfg(test)]
#[test]
fn fleet_ships_bounded_scroll() {
    use crate::interaction::Screen;
    use nexus_model::fleet::ModuleEngineering;

    let mut gs = GameState::default();
    gs.fleet.current_ship_id = Some(1);
    for id in 1..=26 {
        gs.fleet.ships.insert(id, Ship {
            id, name: format!("Survey vessel {id:02}"), type_name: "Krait Phantom".into(),
            ship_type: "krait_light".into(), hull_value: 100 - id as i64,
            ..Default::default()
        });
    }
    let ship = gs.fleet.ships.get_mut(&2).unwrap();
    ship.loadout_json = Some("survey build".into());
    ship.modules = (1..=24).map(|i| ShipModule {
        slot: format!("Slot{i:02}_Size4"), item: "int_hullreinforcement_size4_class2".into(), on: true,
        engineering: Some(ModuleEngineering {
            blueprint: "HullReinforcement_HeavyDuty".into(), level: 5,
            experimental: Some(if i == 24 { "Deep Plating".into() } else { "Reflective Plating".into() }),
            ..Default::default()
        }), ..Default::default()
    }).collect();

    for (width, height) in [(490.0, 310.0), (1350.0, 555.0)] {
        let mut screen = Screen::new(width, height);
        let media = Catalogue::load(&screen.ctx);
        let mut state = FleetUi::default();
        let mut draw = |ui: &mut Ui| { ships_tab(ui, &gs, &mut state, &media); };
        screen.settle(&mut draw);
        let mut target = screen.rect("Survey vessel 02").center();
        if width > 1050.0 {
            target.x = 260.0; // Open tile space, away from selectable text.
        }
        screen.click_at(target, &mut draw);
        screen.settle(&mut draw);
        assert!(screen.find("Deep Plating").is_none());
        let x = width - 100.0;
        for _ in 0..32 {
            screen.scroll(x, 150.0, -220.0, &mut draw);
            if screen.find("Deep Plating").is_some() { break; }
        }
        screen.whole("Deep Plating");
        screen.rect("G5 Heavy Duty");
        if width > 1050.0 {
            screen.rect("Survey vessel 01");
        }
        for _ in 0..32 {
            screen.scroll(x, 150.0, 160.0, &mut draw);
            if screen.find("Copy build").is_some() { break; }
        }
        screen.click("Copy build", &mut draw);
        assert_eq!(screen.copied, ["survey build"]);
        for _ in 0..10 {
            screen.scroll(x, 150.0, 220.0, &mut draw);
        }
        screen.rect("Survey vessel 01");
        assert_eq!(state.selected, Some(2));
    }
}

#[test]
fn fitting_handoff_reviews_only_and_invalidates_on_hull_change() {
    let (draft,_)=crate::refit::fixture_order();
    let order=draft.fitting.unwrap();
    let mut game=GameState::default();
    let mut st=FleetUi::default();
    st.buy.search=true;
    st.buy.autorun=true;
    st.review_order(&order,&game);
    assert!(st.tab==Tab::Buy && st.buy.build.is_some() && st.buy.review.is_some());
    assert!(!st.buy.search && !st.buy.autorun && st.buy.request.is_none());
    assert!(st.buy.needs.iter().any(|n|n.symbol=="python" && n.buy));
    game.fleet.ships.insert(2,Ship::new(2,"python"));
    st.review_order(&order,&game);
    assert!(st.buy.build.is_none() && st.buy.error.is_some());
}
