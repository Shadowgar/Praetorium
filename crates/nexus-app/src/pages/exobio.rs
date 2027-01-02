pub(crate) mod evidence;

use super::fieldwork;
use evidence::{Request, SearchEvidence};
use crate::theme::{display, pal, size};
use crate::widgets::{self, GAP, badge, button, card_tinted, credits, empty, footnote, kv, short_credits, th};
use egui::{Color32, Grid, Pos2, RichText, Sense, Stroke, Ui, Vec2};
use egui_phosphor::regular as icon;
use nexus_journal::Timestamp;
use nexus_model::exobio::{ExoBio, SampleInProgress};
use nexus_model::location::surface_distance;
use nexus_model::GameState;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::jobs::Slot;
use crate::pages::navigation::PlannedRoute;
use crate::tours::{self, Tour, limits};
use crate::untouched::{self, Candidate, Evidence, Footfall, Stats};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tab {
    #[default]
    ThisSystem,
    Find,
    Collection,
}

/// Two ways to pick planets, with opposite trade-offs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Strategy {
    /// Nobody has a record of sampling there: ×5 if first, but the species is predicted.
    #[default]
    Bonus,
    /// Species already logged there (Spansh): certain, but base value only.
    Known,
}

/// What the bonus hunt shows (applied to every candidate found, no new search).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Filters {
    no_record: bool,
    mapped: bool,
    /// Least chance of the species, 0–1.
    min_chance: f32,
    /// Furthest from the arrival star, ls (0 = any).
    max_ls: u32,
    /// Strongest gravity, g (0 = any).
    max_g: f32,
    quiet_detour_ly: u32,
}

impl Default for Filters {
    fn default() -> Self {
        Filters { no_record: true, mapped: false, min_chance: 0.0, max_ls: 0, max_g: 0.0, quiet_detour_ly: 0 }
    }
}

impl Filters {
    fn keep(&self, c: &Candidate) -> bool {
        let evidence = match c.evidence {
            Evidence::NoTrace => self.no_record,
            Evidence::GenusConfirmed => self.mapped,
        };
        evidence
            && (self.min_chance..=1.0).contains(&c.chance)
            && (self.max_ls == 0 || c.distance_ls.is_some_and(|d| (0.0..=f64::from(self.max_ls)).contains(&d)))
            && (self.max_g <= 0.0 || c.gravity_g.is_some_and(|g| (0.0..=f64::from(self.max_g)).contains(&g)))
    }
}

/// Recorded species from Spansh's exobiology planner.
struct KnownSpecies {
    radius: u32,
    systems: u32,
    min_value: u64,
    show_options: bool,
    job: Slot<Result<Tour, String>>,
    searched: Option<(String, f64, u32, u32, u64)>,
    request: Option<Request>,
}

/// State of the Exobiology page.
pub struct ExobioUi {
    collection: collection::Study,
    receipt: Option<(Timestamp, i64)>,
    sample_review: Option<(u64, u32, SampleReview)>,
    pub tab: Tab,
    strategy: Strategy,
    target: usize,
    radius: u32,
    filters: Filters,
    trip_limit: u64,
    timed: Option<(Request, Timestamp, Filters, u64, [Option<(PlannedRoute, String)>; 2])>,
    off_plane: bool,
    boxel_sweep: bool,
    /// Rows of the bonus hunt shown.
    shown: usize,
    job: Slot<Result<(Vec<Candidate>, Stats), String>>,
    /// The search the results belong to (species, radius, origin).
    searched: Option<(&'static str, u32, [f64; 3])>,
    known: KnownSpecies,
    bonus_request: Option<Request>,
    search_context: Option<Request>,
    pub(crate) search_evidence: SearchEvidence,
    evidence_filters: Filters,
    opportunity_attempt: Option<(std::time::Instant, Timestamp)>,
    automatic_known: bool,
    opportunity_checked: Option<std::time::Instant>,
    /// Start a search on the first frame (screenshot runs: `--tab untouched` / `--tab known`).
    autorun: bool,
    /// Clear list was clicked on the unsold list: it asks before clearing.
    confirm_clear: bool,
    pub(crate) clear_changed: bool,
    queue: BodyQueue,
}

/// What the Exobiology page keeps in settings.json.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ExobioPrefs {
    pub mute_completion: bool,
    pub highlight_value: bool,
    #[serde(default = "default_sample_millions")]
    pub sample_millions: u8,
    pub highlight_rare: bool,
    pub max_previous: u8,
    /// How far each commander cleared their unsold Vista Genomics list (by FID, or by name where the journals give
    /// none): the newest sample listed then, or the newest sale the game logged without its samples. The list is
    /// rebuilt from the journals at every start, and the model starts with this, so those samples stay off it; the
    /// journals aren't touched.
    pub cleared: BTreeMap<String, Timestamp>,
}

#[test]
fn biological_notice_rules_share_one_alert_and_keep_sampling_guidance() {
    use nexus_model::{Alert, AlertKind, Priority, alerts::OrganicNotice};
    let mut prefs: ExobioPrefs = serde_json::from_str(r#"{"cleared":{}}"#).unwrap();
    let mut a = Alert::new(Timestamp(1), AlertKind::Exobiology, Priority::Normal, "Sample").detail("Move 500 m");
    a.organic = Some(OrganicNotice::FirstSample { base: Some(10_000_000), previous_records: 0 });
    assert!(prefs.apply_notice(&mut a));
    assert_eq!(a.priority, Priority::Normal);
    prefs.highlight_value = true;
    prefs.highlight_rare = true;
    let mut unknown = a.clone();
    unknown.organic = Some(OrganicNotice::FirstSample { base: None, previous_records: 1 });
    assert!(prefs.apply_notice(&mut unknown));
    assert_eq!(unknown.priority, Priority::Normal);
    assert!(prefs.apply_notice(&mut a));
    assert_eq!(a.priority, Priority::High);
    assert!(a.detail.contains("Cr base") && a.detail.contains("species: 0") && a.detail.contains("Move 500 m"));
    let mut log = crate::alert_history::AlertHistory::default();
    assert!(log.push(&a));
    assert!(!log.push(&a));
    a.organic = Some(OrganicNotice::Complete);
    assert!(prefs.apply_notice(&mut a));
    prefs.mute_completion = true;
    assert!(!prefs.apply_notice(&mut a));
}

fn default_sample_millions() -> u8 { 10 }

impl Default for ExobioPrefs {
    fn default() -> Self {
        Self { mute_completion: false, highlight_value: false, sample_millions: default_sample_millions(),
            highlight_rare: false, max_previous: 0, cleared: Default::default() }
    }
}

impl ExobioPrefs {
    pub(crate) fn apply_notice(&self, alert: &mut nexus_model::Alert) -> bool {
        use nexus_model::alerts::OrganicNotice;
        match alert.organic {
            None => true,
            Some(OrganicNotice::Complete) => !self.mute_completion,
            Some(OrganicNotice::FirstSample { base, previous_records }) => {
                let mut reasons = Vec::new();
                if self.highlight_value && let Some(value) = base.filter(|v| *v >= i64::from(self.sample_millions.max(1)) * 1_000_000) {
                    reasons.push(format!("{} Cr base", nexus_data::names::group_digits(value)));
                }
                if self.highlight_rare && previous_records <= usize::from(self.max_previous) {
                    reasons.push(format!("Prior journal records for this species: {previous_records}"));
                }
                if !reasons.is_empty() {
                    alert.priority = nexus_model::Priority::High;
                    let note = reasons.join(". ");
                    alert.detail = if alert.detail.is_empty() { note.clone() } else { format!("{note} · {}", alert.detail) };
                    alert.speech = Some(format!("{}. {note}. {}", alert.title, alert.speech.as_deref().unwrap_or_default()));
                }
                true
            }
        }
    }

    /// Keeps that `cmdr` cleared the list up to `upto`; never an earlier time than a Clear before.
    pub fn clear(&mut self, cmdr: &str, upto: Timestamp) {
        let kept = self.cleared.entry(cmdr.to_string()).or_insert(upto);
        *kept = (*kept).max(upto);
    }
}

impl Default for ExobioUi {
    fn default() -> Self {
        let target = untouched::targets().iter().position(|s| s.name == "Stratum Tectonicas").unwrap_or(0);
        ExobioUi {
            collection: Default::default(),
            receipt: None,
            sample_review: None,
            tab: Tab::ThisSystem,
            strategy: Strategy::Bonus,
            target,
            radius: 500,
            filters: Filters::default(),
            trip_limit: 120,
            timed: None,
            off_plane: false,
            boxel_sweep: false,
            shown: ROWS,
            job: Slot::default(),
            searched: None,
            known: KnownSpecies { radius: 50, systems: 25, min_value: 5_000_000, show_options: false, job: Slot::default(), searched: None, request: None },
            bonus_request: None,
            search_context: None,
            search_evidence: SearchEvidence::default(),
            evidence_filters: Filters::default(),
            opportunity_attempt: None,
            automatic_known: false,
            opportunity_checked: None,
            autorun: false,
            confirm_clear: false,
            clear_changed: false,
            queue: BodyQueue::default(),
        }
    }
}

/// Rows of results shown at a time.
const ROWS: usize = 25;
/// Planets on a bonus-hunt tour.
const TOUR_PLANETS: usize = 15;

#[derive(Clone, PartialEq, Eq)]
pub enum SampleReview {
    Chain(String, Option<String>, Timestamp, Timestamp, u8),
    Held(String, Option<String>, Timestamp),
    Genus(String),
}

impl SampleReview {
    pub(crate) fn chain(s: &nexus_model::exobio::SampleInProgress) -> Self {
        Self::Chain(s.species_symbol.clone(), s.variant.clone(), s.started, s.observed_at, s.stage)
    }

    pub(crate) fn held(s: &nexus_model::exobio::BioRecord) -> Self {
        Self::Held(s.species_symbol.clone(), s.variant_symbol.clone(), s.ts)
    }

    fn detail(&self, gs: &GameState, address: u64, body: u32) -> Option<String> {
        match self {
            Self::Chain(..) => {
                let s = gs.exobio.current.as_ref().filter(|s| s.system_address == address
                    && s.body_id == body && &Self::chain(s) == self)?;
                Some(format!("{} · {} · {} / 3 recorded · {}", s.species, s.body_name, s.stage,
                    s.colony_range_m.map_or_else(|| "Separation unknown".into(), |n| format!("Required separation {n} m"))))
            }
            Self::Held(..) => {
                let mut rows = gs.exobio.unsold.iter().filter(|s| s.system_address == address
                    && s.body_id == body && &Self::held(s) == self);
                let s = rows.next()?;
                if rows.next().is_some() { return None; }
                let value = if s.value > 0 { format!("{} base", credits(s.value)) } else { "Base unknown".into() };
                Some(format!("{} · {} · analysis listed · {value} · verify at Vista", s.species, s.body_name))
            }
            Self::Genus(name) => {
                let b = gs.exploration.systems.get(&address)?.bodies.get(&body)?;
                b.genuses.contains(name).then(|| format!("{name} · {} · DSS genus only · collection unconfirmed", b.name))
            }
        }
    }
}

impl ExobioUi {
    pub(crate) fn inspect_sample(&mut self, gs: &GameState, address: u64, id: u32, sample: SampleReview) {
        self.inspect_body(gs, address, id);
        self.sample_review = Some((address, id, sample));
    }

    pub(crate) fn inspect_body(&mut self, gs: &GameState, address: u64, id: u32) {
        self.tab = Tab::ThisSystem;
        self.receipt = None;
        self.confirm_clear = false;
        self.sample_review = None;
        let body = gs.exploration.current_system()
            .filter(|s| s.address == address && gs.location.system_address == address && !gs.location.hyperspace)
            .and_then(|s| s.bodies.get(&id))
            .filter(|b| b.bio_signals > 0 || !b.organics.is_empty());
        self.queue = BodyQueue {
            system: body.map(|_| address),
            selected: body.map(|_| id),
            ..Default::default()
        };
    }

    pub(crate) fn inspect_sales(&mut self, sale: Option<(Timestamp, i64)>) {
        self.tab = Tab::ThisSystem;
        self.confirm_clear = false;
        self.sample_review = None;
        self.receipt = sale;
    }

    pub fn retire_commander_results(&mut self) {
        self.sample_review = None;
        self.receipt = None;
        self.collection = Default::default();
        self.timed = None;
        self.automatic_known = false;
        self.bonus_request = None;
        self.known.request = None;
        self.search_context = None;
        self.search_evidence = SearchEvidence::default();
        self.job = Slot::default();
        self.known.job = Slot::default();
        self.known.searched = None;
        self.searched = None;
        self.shown = ROWS;
        self.autorun = false;
        self.confirm_clear = false;
        self.clear_changed = false;
        self.queue = BodyQueue::default();
    }

    /// Opens on `tab` ("untouched" or "known": Find planets with that strategy; "clear-unsold": This system, with the
    /// unsold list's Clear list asking to confirm); `autorun` starts its search on the first frame (screenshot runs).
    pub fn new(tab: Option<&str>, autorun: bool) -> Self {
        let mut ui = ExobioUi::default();
        match tab {
            Some("untouched") => (ui.tab, ui.strategy, ui.autorun) = (Tab::Find, Strategy::Bonus, autorun),
            Some("known") => (ui.tab, ui.strategy, ui.autorun) = (Tab::Find, Strategy::Known, autorun),
            Some("clear-unsold") => ui.confirm_clear = true,
            _ => {}
        }
        ui
    }
}

/// What the page asks the app to do.
pub enum ExoAction {
    /// Open Navigation with this system as the destination.
    PlotTo(String),
    /// Make this the active route on Navigation.
    Follow(PlannedRoute),
    /// Clear the active commander's unsold list up to this time ([`ExoBio::clear_point`]), in the model and in the
    /// settings.
    ClearUnsold(Timestamp),
}

pub fn show(ui: &mut Ui, gs: &GameState, st: &mut ExobioUi, spansh: &nexus_spansh::Spansh, rt: &tokio::runtime::Handle, db: Option<&nexus_galaxy::GalaxyDb>) -> Option<ExoAction> {
    if let Some(t) = widgets::tabs(ui, st.tab, &[(Tab::ThisSystem, "This system"), (Tab::Find, "Find planets"), (Tab::Collection, "Collection")]) {
        st.tab = t;
    }
    ui.add_space(GAP);
    match st.tab {
        Tab::ThisSystem => {
            if let Some((address, body, selection)) = &st.sample_review {
                ui.strong(format!("Dashboard selection · system {address} / body {body}"));
                ui.label(selection.detail(gs, *address, *body).unwrap_or_else(|| "Record changed or ambiguous. Review current samples.".into()));
                if ui.button("Dismiss sample review").clicked() { st.sample_review = None; }
            }
            if st.clear_changed {
                footnote(ui, "The journal changed before clearing. Review the current samples and sales.");
            }
            if let Some(key) = st.receipt {
                if ui.button("Dismiss selected Vista sale").clicked() { st.receipt = None; }
                egui::ScrollArea::vertical().id_salt(("selected-vista", key)).max_height(160.0).show(ui, |ui| {
                    let mut sales = gs.exobio.sales.iter().enumerate().filter(|(_, s)| **s == key);
                    if let (Some((index, _)), None) = (sales.next(), sales.next()) {
                        if let Some(receipt) = gs.exobio.receipts.get(index).filter(|r| (r.at, r.total) == key) {
                            vista_details(ui, receipt);
                        } else {
                            ui.label(format!("{} · {} · Itemization unavailable", key.0.to_local_string("%d %b %Y %H:%M:%S"), credits(key.1)));
                        }
                    } else { ui.label("The selected sale cannot be identified uniquely."); }
                });
            }
            super::fieldwork::survey_receipts(ui, gs);
            let clear = show_page(ui, gs, &mut st.confirm_clear);
            if st.confirm_clear { st.clear_changed = false; }
            ui.add_space(GAP);
            bio_bodies(ui, gs, &mut st.queue);
            clear.map(ExoAction::ClearUnsold)
        }
        Tab::Collection => {
            calibration::show(ui, gs);
            if let Some(target) = collection::show(ui, gs, &mut st.collection) {
                st.target = target;
                st.strategy = Strategy::Bonus;
                st.autorun = false;
                st.tab = Tab::Find;
            }
            None
        }
        Tab::Find => {
            widgets::segmented(ui, &mut st.strategy, &[(Strategy::Bonus, "Bonus Hunt"), (Strategy::Known, "Recorded species")]);
            ui.add_space(4.0);
            footnote(
                ui,
                match st.strategy {
                    Strategy::Bonus => "Predicted species leads. Missing reports leave first-logged eligibility unknown. Only a sale confirms the bonus.",
                    Strategy::Known => "Community-reported species and their base values. Sample and sell the species to confirm your payout.",
                },
            );
            ui.add_space(GAP);
            match st.strategy {
                Strategy::Bonus => bonus_hunt(ui, gs, st, spansh, rt, db),
                Strategy::Known => known_species(ui, gs, st, spansh, rt),
            }
        }
    }
}

/// The bonus hunt: where a valuable species should grow and nobody sharing data has mapped or
/// sampled (see untouched.rs for what that can and cannot prove).
fn bonus_hunt(ui: &mut Ui, gs: &GameState, st: &mut ExobioUi, spansh: &nexus_spansh::Spansh, rt: &tokio::runtime::Handle, db: Option<&nexus_galaxy::GalaxyDb>) -> Option<ExoAction> {
    let targets = untouched::targets();
    let mut action = None;
    card_tinted(ui, icon::SPARKLE, "Bonus hunt", pal::accent(), |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(10.0, 10.0);
            let cur = targets.get(st.target).or(targets.first()).copied();
            if let Some(cur) = cur {
                egui::ComboBox::from_id_salt("untouched-species")
                    .width(300.0)
                    .selected_text(format!("{} · {} first logged", cur.name, short_credits(nexus_data::bio_predict::payout(cur.value, true))))
                    .show_ui(ui, |ui| {
                        for (i, s) in targets.iter().enumerate() {
                            ui.selectable_value(&mut st.target, i, format!("{} · {} ({} first logged)", s.name, short_credits(s.value), short_credits(nexus_data::bio_predict::payout(s.value, true))));
                        }
                    });
            }
            ui.label(RichText::new("within").color(pal::dim()));
            widgets::segmented(ui, &mut st.radius, &[(250, "250 ly"), (500, "500 ly"), (1000, "1,000 ly"), (2000, "2,000 ly")]);
            let origin = crate::station::departure_pos(gs);
            if origin.is_none() { ui.label("Waiting for confirmed system coordinates."); }
            let cur = targets.get(st.target).or(targets.first()).copied();
            let key = origin.zip(cur).map(|(origin, species)| (species.name, st.radius, origin));
            if st.searched != key && st.searched.is_some() {
                // A dated lead may still belong to a mission after travel. Only the
                // displayed trip depends on still being at the search origin.
                if let (Some((old, range, _)), Some((new, limit, _))) = (st.searched, key)
                    && (old, range) != (new, limit)
                {
                    st.search_evidence.set(evidence::Kind::Predicted, None);
                }
                st.searched = None;
                st.bonus_request = None;
                st.timed = None;
                st.job = Slot::default();
            }
            let busy = st.job.busy();
            let label = if busy { format!("{} Searching…", icon::HOURGLASS) } else { format!("{} Search", icon::MAGNIFYING_GLASS) };
            let clicked = ui.add_enabled_ui(!busy && origin.is_some(), |ui| widgets::primary_button(ui, &label)).inner.clicked();
            if (clicked || std::mem::take(&mut st.autorun))
                && !busy
                && let (Some(origin), Some(species)) = (origin, cur)
            {
                // Collect plenty, so the filters below have something to choose from.
                let q = untouched::Query { species, origin, radius_ly: f64::from(st.radius), limit: evidence::BONUS_LIMIT };
                st.searched = key;
                st.bonus_request = clicked.then(|| st.search_context.clone()).flatten();
                st.search_evidence.set(evidence::Kind::Predicted, None);
                st.job = Slot::default();
                let sp = spansh.clone();
                let db = db.cloned();
                st.job.run_async(ui.ctx(), rt, async move {
                    let now = Timestamp::now().0;
                    untouched::find(&sp, &q, |body| Footfall::lookup(db.as_ref(), body, now)).await
                });
            }
            if busy {
                ui.spinner();
            }
        });
        ui.add_space(6.0);
        match &st.job.last {
            None if !st.job.busy() => {
                footnote(ui, "Pick a species and range. Results use available Spansh records and local footfall reports.");
            }
            None => {}
            Some(Err(e)) => {
                ui.add(egui::Label::new(RichText::new(format!("{} {e}", icon::WARNING_CIRCLE)).color(pal::bad())).wrap());
            }
            Some(Ok((list, stats))) => {
                let Some((name, radius, _)) = st.searched else { return };
                let genus = untouched::targets().into_iter().find(|s| s.name == name).map_or("the genus", |s| s.genus);
                funnel(ui, list, stats, name, genus, radius);
                ui.add_space(8.0);
                bonus_filters(ui, &mut st.filters, list);
                ui.add_space(8.0);
                let mut shown: Vec<&Candidate> = list.iter().filter(|c| st.filters.keep(c)).collect();
                ui.horizontal_wrapped(|ui| {
                    ui.label("Trip budget");
                    widgets::segmented(ui, &mut st.trip_limit, &[(60, "1 h"), (120, "2 h"), (180, "3 h"), (240, "4 h")]);
                    if ui.checkbox(&mut st.boxel_sweep, "Compare a single-boxel sweep that skips visited systems").changed() {
                        st.timed = None;
                    }
                    ui.checkbox(&mut st.off_plane, "List and best tour · farther from the plane first")
                        .on_hover_text("Geometry only. Traffic and first-logged eligibility are unknown.");
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label("Timed tour · quieter regions");
                    widgets::segmented(ui, &mut st.filters.quiet_detour_ly, &[(0, "Off"), (10, "+10 ly"), (25, "+25 ly"), (50, "+50 ly")]);
                });
                if st.filters.quiet_detour_ly > 0 {
                    footnote(ui, "Extra distance allowed per stop over the nearest feasible choice. Prefer fewer personal scans in the same boxel, then greater separation from the plane and travel corridors. Actual traffic is unknown.");
                }
                if st.off_plane {
                    shown.sort_by_key(|c| std::cmp::Reverse(c.system_pos.map(|p| p[1].abs().to_bits())));
                }
                if shown.is_empty() {
                    let hint = if list.is_empty() {
                        "No candidates came back from the available records and search limits. Try a wider radius, another starting system or a different species."
                    } else {
                        "The filters hide every planet found. Loosen them above."
                    };
                    empty(ui, icon::PLANET, "No planets to show", hint);
                    return;
                }
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(format!("{} planet{} to try", shown.len(), if shown.len() == 1 { "" } else { "s" })).font(display(size::HEADLINE)).color(pal::text()));
                    let n = shown.len().min(TOUR_PLANETS);
                    if widgets::primary_button(ui, &format!("{} Tour the best {n}", icon::PATH))
                        .on_hover_text("A route through the best of these, nearest first, on the Navigation page")
                        .clicked()
                    {
                        action = Some(ExoAction::Follow(bonus_tour(gs, name, &shown[..n])));
                    }
                });
                ui.add_space(6.0);
                if let Some(request) = st.bonus_request.as_ref().filter(|r| r.fresh(std::time::Instant::now())) {
                    if st.timed.as_ref().is_none_or(|(last, at, filters, limit, _)|
                        last != request || *at != gs.last_event || *filters != st.filters || *limit != st.trip_limit)
                    {
                        let plans = [false, true].map(|sweep| {
                            if sweep && !st.boxel_sweep { return None; }
                            evidence::budget_tour(gs, request, name, radius, st.filters, list, st.trip_limit, sweep)
                        });
                        st.timed = Some((request.clone(), gs.last_event, st.filters, st.trip_limit, plans));
                    }
                    for (i, title) in ["Bonus Hunt", "Unvisited boxel sweep"].iter().enumerate() {
                        if i == 1 && !st.boxel_sweep { break; }
                        ui.strong(format!("{title} · {} min budget", st.trip_limit));
                        let Some((route, description)) = st.timed.as_ref().and_then(|cache| cache.4[i].as_ref()) else {
                            footnote(ui, "No tour fits verified positions, current ship range, remaining species and budget.");
                            continue;
                        };
                        footnote(ui, description);
                        footnote(ui, &route.summary);
                        if widgets::button(ui, &format!("Review {title} in Navigation")).clicked() {
                            if let Some((current, _)) = evidence::budget_tour(gs, request, name, radius, st.filters, list, st.trip_limit, i == 1)
                                && current.same_tour(route)
                            {
                                action = Some(ExoAction::Follow(current));
                            } else {
                                st.timed = None;
                            }
                            break;
                        }
                    }
                }
                if st.boxel_sweep { evidence::boxel_history(ui, gs, &shown); }
                candidates_table(ui, &shown[..shown.len().min(st.shown)], &mut action);
                if shown.len() > st.shown {
                    ui.add_space(6.0);
                    if widgets::button(ui, &format!("Show {} more", (shown.len() - st.shown).min(ROWS))).clicked() {
                        st.shown += ROWS;
                    }
                }
            }
        }
    });
    action
}

/// What the search found, in words: where the bonus is probably gone, and why.
fn funnel(ui: &mut Ui, list: &[Candidate], s: &Stats, name: &str, genus: &str, radius: u32) {
    let no_record = list.iter().filter(|c| c.evidence == Evidence::NoTrace).count();
    let mapped = list.len() - no_record;
    let matched = if s.matched >= 10_000 { "10,000+".to_string() } else { nexus_data::names::group_digits(s.matched as i64) };
    ui.add(
        egui::Label::new(
            RichText::new(format!(
                "Within {radius} ly, Spansh lists {matched} planets where {name} can grow. Of the {} nearest (out to {:.0} ly):",
                nexus_data::names::group_digits(s.examined as i64),
                s.reach_ly
            ))
            .color(pal::text()),
        )
        .wrap(),
    );
    ui.add_space(4.0);
    let line = |ui: &mut Ui, mark: &str, color: Color32, n: usize, text: String| {
        ui.horizontal(|ui| {
            ui.label(RichText::new(mark).color(color));
            ui.add_sized([48.0, 18.0], egui::Label::new(RichText::new(nexus_data::names::group_digits(n as i64)).font(display(size::CALLOUT)).color(color)));
            ui.add(egui::Label::new(RichText::new(text).color(pal::dim())).wrap());
        });
    };
    line(ui, icon::QUESTION, pal::dim(), no_record, "have no mapping genera or sample landmarks in Spansh".into());
    line(ui, icon::QUESTION, pal::cyan(), mapped, format!("have mapped {genus} signals and no sample landmarks in Spansh"));
    line(ui, icon::X_CIRCLE, pal::faint(), s.sampled, "have reported biological landmarks and are excluded from this search".into());
    line(ui, icon::X_CIRCLE, pal::faint(), s.mapped_without, format!("have reported genera that omit {genus}"));
    line(ui, icon::X_CIRCLE, pal::faint(), s.populated, "are in reported populated systems and are excluded from this search".into());
    if s.footfalled > 0 {
        line(ui, icon::X_CIRCLE, pal::faint(), s.footfalled, "were landed on, according to your journal or EDDN".into());
    }
    if s.ruled_out > 0 {
        line(ui, icon::X_CIRCLE, pal::faint(), s.ruled_out, format!("don't suit {name} after all"));
    }
    ui.add_space(4.0);
    footnote(
        ui,
        "Ranking favors stronger species scores, larger conditional payouts and shorter travel. The species score is a rule-based estimate. Bonus eligibility stays unknown until a sale.",
    );
}

/// Which candidates to show, applied instantly.
fn bonus_filters(ui: &mut Ui, f: &mut Filters, list: &[Candidate]) {
    let no_record = list.iter().filter(|c| c.evidence == Evidence::NoTrace).count();
    let mapped = list.len() - no_record;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(10.0, 8.0);
        ui.label(RichText::new("Show").color(pal::dim()));
        widgets::toggle(ui, &mut f.no_record, &format!("No record ({no_record})")).on_hover_text(Evidence::NoTrace.explain());
        widgets::toggle(ui, &mut f.mapped, &format!("Mapped, no samples ({mapped})")).on_hover_text(Evidence::GenusConfirmed.explain());
    });
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(10.0, 8.0);
        ui.label(RichText::new("Species score").color(pal::dim()));
        let mut pct = (f.min_chance * 100.0).round() as u32;
        if widgets::segmented(ui, &mut pct, &[(0, "Any"), (50, "50+"), (80, "80+")]) {
            f.min_chance = pct as f32 / 100.0;
        }
        ui.label(RichText::new("From the star").color(pal::dim()));
        widgets::segmented(ui, &mut f.max_ls, &[(0, "Any"), (25_000, "≤ 25,000 ls"), (5_000, "≤ 5,000 ls")]);
        ui.label(RichText::new("Gravity").color(pal::dim()));
        let mut g10 = (f.max_g * 10.0).round() as u32;
        if widgets::segmented(ui, &mut g10, &[(0, "Any"), (10, "≤ 1 g"), (5, "≤ 0.5 g")]) {
            f.max_g = g10 as f32 / 10.0;
        }
    });
}

fn candidates_table(ui: &mut Ui, list: &[&Candidate], action: &mut Option<ExoAction>) {
    fieldwork::table_view(ui, "untouched-columns", 1180.0, |ui| {
        Grid::new("untouched").max_col_width(ui.available_width()).num_columns(10).striped(true).spacing([12.0, 10.0]).show(ui, |ui| {
            for t in ["Planet", "Distance", "From star", "Gravity", "Evidence", "Species score", "Base", "If first logged", "Last data", ""] {
                th(ui, t);
            }
            ui.end_row();
            for c in list {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    let short = c.body.strip_prefix(&c.system).map(str::trim).filter(|s| !s.is_empty()).unwrap_or(&c.body);
                    ui.label(RichText::new(short).font(display(size::CALLOUT)).color(pal::text()));
                    ui.label(RichText::new(&c.system).size(size::CAPTION).color(pal::dim()));
                })
                .response
                .on_hover_text(format!(
                    "{} · {} · {} biological signal{}",
                    c.atmosphere,
                    c.temperature_k.map_or_else(|| "Temperature unknown".to_owned(), |k| format!("{k:.0} K")),
                    c.bio_signals,
                    if c.bio_signals == 1 { "" } else { "s" },
                ));
                ui.label(RichText::new(format!("{:.0} ly", c.distance_ly)).color(pal::text()));
                ui.label(RichText::new(c.distance_ls.map(|d| format!("{} ls", nexus_data::names::group_digits(d.round() as i64))).unwrap_or_else(|| "?".into())).color(pal::dim()));
                ui.label(RichText::new(c.gravity_g.map(|g| format!("{g:.2} g")).unwrap_or_else(|| "?".into())).color(pal::dim()));
                ui.vertical(|ui| {
                    badge(ui, c.evidence.label(), pal::cyan()).on_hover_text(c.evidence.explain());
                    ui.label(RichText::new(c.footfall.label()).size(size::FOOTNOTE).color(pal::dim()));
                    if !c.population_known {
                        ui.label(RichText::new("Population unverified").size(size::FOOTNOTE).color(pal::dim()));
                    }
                });
                ui.label(RichText::new(format!("{:.0}/100", c.chance * 100.0)).color(pal::text())).on_hover_text("Rule-based species likelihood");
                ui.label(RichText::new(short_credits(c.value_base)).color(pal::dim()));
                ui.label(RichText::new(short_credits(c.value_first_logged)).font(display(size::CALLOUT)).color(pal::gold()));
                ui.label(RichText::new(c.last_data.map(|t| widgets::ago(nexus_journal::Timestamp(t))).unwrap_or_else(|| "?".into())).color(pal::dim()))
                    .on_hover_text("Newest data Spansh has about this planet");
                ui.horizontal(|ui| {
                    if widgets::icon_button(ui, icon::COPY, "Copy the system name").clicked() {
                        ui.ctx().copy_text(c.system.clone());
                    }
                    if widgets::icon_button(ui, icon::PATH, "Plot a route there").clicked() {
                        *action = Some(ExoAction::PlotTo(c.system.clone()));
                    }
                });
                ui.end_row();
            }
        });
    });
}

/// A tour through the best candidates, nearest first.
fn bonus_tour(gs: &GameState, species: &str, list: &[&Candidate]) -> PlannedRoute {
    candidate_route(gs, species, list, false)
}

fn candidate_route(gs: &GameState, species: &str, list: &[&Candidate], preserve_order: bool) -> PlannedRoute {
    let total: i64 = list.iter().map(|c| c.value_first_logged).sum();
    let base: i64 = list.iter().map(|c| c.value_base).sum();
    let stops = list
        .iter()
        .map(|c| tours::Stop {
            system: c.system.clone(),
            pos: c.system_pos,
            note: format!(
                "{} · species score {:.0}/100 · {}",
                c.body.strip_prefix(&c.system).map(str::trim).filter(|s| !s.is_empty()).unwrap_or(&c.body),
                c.chance * 100.0,
                c.evidence.label()
            ),
            value: c.value_base.max(0) as u64,
        })
        .collect();
    let summary = format!("{} planets · {species} · {} base if collected, {} if first logged", list.len(), short_credits(base), short_credits(total));
    let mut route = tours::build_tour("Bonus hunt", summary, crate::station::departure_pos(gs), tours::local_range(gs), stops, preserve_order);
    route.identify_bonus_stops(|name| {
        let mut ids = list.iter().filter(|c| c.system.eq_ignore_ascii_case(name)).filter_map(|c| c.address);
        let first = ids.next()?;
        ids.all(|id| id == first).then_some(first)
    });
    route.attach_sweep(gs.last_event, species, list);
    route
}

/// Recorded species from Spansh's exobiology planner, planets with species already on record.
fn known_species(ui: &mut Ui, gs: &GameState, st: &mut ExobioUi, spansh: &nexus_spansh::Spansh, rt: &tokio::runtime::Handle) -> Option<ExoAction> {
    let k = &mut st.known;
    let mut action = None;
    let origin = crate::station::departure(gs);
    card_tinted(ui, icon::PLANT, "Recorded species", pal::good(), |ui| {
        if origin.is_none() { ui.label("Waiting for a confirmed starting system."); }
        let mut clicked = false;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(10.0, 10.0);
            ui.label(RichText::new("Within").color(pal::dim()));
            widgets::segmented(ui, &mut k.radius, &[(25, "25 ly"), (50, "50 ly"), (100, "100 ly"), (250, "250 ly"), (500, "500 ly"), (1000, "1,000 ly")]);
            ui.label(RichText::new("Stops").color(pal::dim()));
            widgets::segmented(ui, &mut k.systems, &[(10, "10"), (25, "25"), (50, "50"), (100, "100")]);
            ui.label(RichText::new("Planets worth").color(pal::dim()));
            widgets::segmented(ui, &mut k.min_value, &[(1_000_000, "1 M+"), (5_000_000, "5 M+"), (10_000_000, "10 M+"), (20_000_000, "20 M+")]);
            let busy = k.job.busy();
            let label = if busy { format!("{} Searching…", icon::HOURGLASS) } else { format!("{} Search", icon::MAGNIFYING_GLASS) };
            clicked = ui.add_enabled_ui(!busy && origin.is_some(), |ui| widgets::primary_button(ui, &label)).inner.clicked();
            if busy {
                ui.spinner();
            }
        });
        ui.add_space(4.0);
        if widgets::disclosure(ui, &mut k.show_options, "Options") {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(10.0, 8.0);
                ui.label("Within");
                ui.add(egui::DragValue::new(&mut k.radius).range(limits::RADIUS_LY).suffix(" ly")).on_hover_text("Spansh searches up to 1,000 ly around you.");
                ui.label("Stops");
                ui.add(egui::DragValue::new(&mut k.systems).range(limits::SYSTEMS)).on_hover_text("Spansh plans up to 2,000 systems.");
                ui.label("Planets worth at least");
                let mut m = k.min_value as f64 / 1e6;
                if ui.add(egui::DragValue::new(&mut m).range(0.0..=200.0).speed(0.1).suffix(" M Cr")).changed() {
                    k.min_value = (m * 1e6).round() as u64;
                }
            });
        }
        let key = (origin.unwrap_or_default().to_owned(), tours::jump_range(gs), k.radius, k.systems, k.min_value);
        if let Some(note) = tours::range_note(gs, key.1) { ui.small(note); }
        let (radius, stops) = if st.automatic_known { (key.2.min(50), key.3.min(25)) } else { (key.2, key.3) };
        if k.searched.as_ref().is_some_and(|old| old.0 != key.0) {
            k.searched = None;
            k.request = None;
            k.job = Slot::default();
        }
        if k.searched.as_ref().is_some_and(|old| old.1 != key.1 || old.2 != radius || old.3 != stops || old.4 != key.4) {
            k.searched = None;
            k.request = None;
            st.search_evidence.set(evidence::Kind::Recorded, None);
            k.job = Slot::default();
        }
        if (clicked || std::mem::take(&mut st.autorun)) && !k.job.busy() && !key.0.is_empty() {
            let req = nexus_spansh::ExobiologyRouteRequest::new(key.0.clone(), key.1).radius(k.radius).max_results(k.systems).min_value(k.min_value);
            let sp = spansh.clone();
            st.automatic_known = false;
            k.searched = Some(key);
            k.request = clicked.then(|| st.search_context.clone()).flatten();
            st.search_evidence.set(evidence::Kind::Recorded, None);
            k.job = Slot::default();
            k.job.run_async(ui.ctx(), rt, async move { tours::known_species(&sp, req).await });
        }
        ui.add_space(6.0);
        match &k.job.last {
            None => {}
            Some(Err(e)) => {
                ui.add(egui::Label::new(RichText::new(format!("{} {e}", icon::WARNING_CIRCLE)).color(pal::bad())).wrap());
            }
            Some(Ok(t)) if t.is_empty() => {
                empty(ui, icon::PLANT, &format!("No species on record within {} ly", t.radius), "Spansh found no planets with logged species worth this much, even with the search widened. Lower the value, or search from somewhere else.");
            }
            Some(Ok(t)) => {
                let stops: Vec<_> = t.route.systems.iter().filter(|s| !s.bodies.is_empty()).collect();
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(format!("{} systems · {} planets · ~{} at base value", stops.len(), t.route.body_count(), short_credits(t.route.total_value() as i64)))
                            .font(display(size::HEADLINE))
                            .color(pal::gold()),
                    );
                    if widgets::primary_button(ui, &format!("{} Follow this route", icon::NAVIGATION_ARROW)).on_hover_text("Opens the route in Navigation. Copying the next system follows your clipboard preference.").clicked() {
                        let mut route = t.planned("Exobiology");
                        route.attach_recorded(gs.last_event, &t.route);
                        action = Some(ExoAction::Follow(route));
                    }
                    ui.hyperlink_to(format!("{} Open on Spansh", icon::ARROW_SQUARE_OUT), &t.web_url);
                });
                if let Some(asked) = t.widened_from {
                    ui.add(egui::Label::new(RichText::new(format!("{} Nothing within {asked} ly, so the search was widened to {} ly.", icon::INFO, t.radius)).color(pal::warn())).wrap());
                }
                ui.add_space(6.0);
                // The wrapping column goes last: a grid gives the last column the width that's left.
                fieldwork::table_view(ui, "known-species-columns", 670.0, |ui| {
                    Grid::new("known-species").max_col_width(ui.available_width()).num_columns(4).striped(true).spacing([14.0, 8.0]).show(ui, |ui| {
                        for h in ["#", "System", "Base value", "Planets and species on record"] {
                            th(ui, h);
                        }
                        ui.end_row();
                        for (i, s) in stops.iter().enumerate() {
                            ui.label(RichText::new((i + 1).to_string()).color(pal::faint()));
                            if ui.link(RichText::new(&s.name).color(pal::text())).on_hover_text("Click to copy").clicked() {
                                ui.ctx().copy_text(s.name.clone());
                            }
                            ui.label(RichText::new(short_credits(s.value() as i64)).color(pal::gold()));
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 2.0;
                                for b in &s.bodies {
                                    let short = b.name.strip_prefix(&s.name).map(str::trim).filter(|n| !n.is_empty()).unwrap_or(&b.name);
                                    let species: Vec<String> = b.species().iter().map(|x| format!("{} {}", x.species, short_credits(x.value as i64))).collect();
                                    ui.label(RichText::new(format!("{short} · {:.0} ls", b.distance_to_arrival)).color(pal::text()));
                                    ui.add(egui::Label::new(RichText::new(species.join(" · ")).size(size::FOOTNOTE).color(pal::dim())).wrap());
                                }
                            });
                            ui.end_row();
                        }
                    });
                });
            }
        }
        ui.add_space(2.0);
        ui.label(RichText::new("Route data © Spansh (spansh.co.uk)").size(size::CAPTION).color(pal::faint()));
    });
    action
}

/// Sampling and unsold data. Returns the time to clear the unsold list up to, once Clear list is confirmed.
fn show_page(ui: &mut Ui, gs: &GameState, confirm_clear: &mut bool) -> Option<Timestamp> {
    let fix = gs.exobio.current.as_ref().and_then(|c| c.status(gs));
    let pos = fix.and_then(|s| s.lat_lon());
    let radius = fix.and_then(|s| s.planet_radius);
    let heading = fix.and_then(|s| s.heading).filter(|h| h.is_finite());
    let mut clear = None;

    widgets::split_min(ui, 0.35, 312.0, 550.0, |ui| {
        fieldwork::panel(ui, |ui| {
            fieldwork::heading(ui, "Sampling", crate::presentation::Evidence {
                source: "Genetic sampler".into(), observed_at: None,
            });
            match &gs.exobio.current {
                Some(cur) => {
                    sampling(ui, cur, pos, radius, heading);
                    widgets::bar(ui, f32::from(cur.stage) / 3.0, pal::good(), 6.0, None);
                }
                None => {
                    ui.label(RichText::new("No sample in progress").font(display(size::TITLE3)).color(pal::text()));
                    footnote(ui, "Use the genetic sampler on a plant. Progress, the distance to the next valid sample and the colony range appear here live.");
                }
            }
        });
    }, |ui| clear = unsold(ui, &gs.exobio, confirm_clear));
    clear
}

/// What Clear list does, and doesn't (its tooltip, and the text under its question).
const CLEAR_TIP: &str = "This changes only this list in Praetorium, nothing in the game or its journals, and it stays cleared when Praetorium starts again. Clear it when Vista Genomics has nothing left to sell. \"Sold so far\" can't include sales the game didn't list.";

/// What the unsold list says when the game logged sales without their samples (`sales`, oldest first, at least one),
/// after the oldest sample listed was analysed.
fn unlisted_note(sales: &[Timestamp]) -> String {
    let date = |t: &Timestamp| t.to_local_string("%-d %b %Y");
    let (first, last) = (sales.iter().min().map(date).unwrap_or_default(), sales.iter().max().map(date).unwrap_or_default());
    let when = if first == last { format!("on {first}") } else { format!("between {first} and {last}") };
    let logged = match sales.len() {
        1 => format!("a sale {when} without complete itemized amounts"),
        n => format!("{n} sales {when} without complete itemized amounts"),
    };
    format!("The game logged {logged}, so Praetorium can't tell which of these were sold, or for how much. If Vista Genomics has nothing left to sell, use Clear list.")
}

/// How tall the unsold list grows before it scrolls: about eight samples, newest first.
const UNSOLD_LIST_HEIGHT: f32 = 240.0;

/// The question Clear list asks before it clears `n` samples.
fn clear_question(n: usize) -> String {
    match n {
        1 => "Clear this sample from the list?".to_string(),
        n => format!("Clear these {n} samples from the list?"),
    }
}

pub(super) fn receipt_summary(receipt: &nexus_model::exobio::VistaReceipt) -> String {
    let market = if receipt.market_id == 0 { "Market unknown".into() } else { format!("Market {}", receipt.market_id) };
    let base = receipt.samples.iter().map(|s| s.value).sum::<i64>();
    let bonus = receipt.samples.iter().map(|s| s.bonus).sum::<i64>();
    format!("{market} · {} entries · {} base · {} bonus", receipt.samples.len(), credits(base), credits(bonus))
}

mod collection;
mod calibration;

fn vista_details(ui: &mut Ui, receipt: &nexus_model::exobio::VistaReceipt) {
    let when = if receipt.at.is_zero() { "Time unknown".into() } else { receipt.at.to_local_string("%d %b %Y %H:%M:%S") };
    ui.strong(format!("{when} · {}", credits(receipt.total)));
    ui.label(receipt_summary(receipt));
    if receipt.ambiguous_rows > 0 || receipt.unmatched_rows > 0 {
        footnote(ui, &format!("{} rows have multiple possible sources and {} have no matching analysis. The receipt confirms payment. Body attribution remains uncertain.", receipt.ambiguous_rows, receipt.unmatched_rows));
    }
    for sample in receipt.samples.iter() {
        let name = sample.species_localised.as_deref().filter(|s| !s.trim().is_empty()).unwrap_or(&sample.species);
        let name = if name.trim().is_empty() { "Species unknown" } else { name };
        let variant = sample.variant_localised.as_deref().filter(|s| !s.trim().is_empty())
            .or(sample.variant.as_deref()).filter(|s| !s.trim().is_empty())
            .map(|s| format!(" · {s}")).unwrap_or_default();
        ui.add(egui::Label::new(format!("{name}{variant} · {} base · {} bonus", credits(sample.value), credits(sample.bonus))).wrap());
    }
}

fn vista_receipts(ui: &mut Ui, bio: &ExoBio) {
    if bio.receipts.is_empty() { return; }
    ui.collapsing(format!("Itemized Vista receipts ({})", bio.receipts.len()), |ui| {
        footnote(ui, "Journal proceeds. These entries identify species and reported bonuses. They do not identify a source body or mission.");
        egui::ScrollArea::vertical().id_salt("vista-receipts").max_height(260.).show(ui, |ui| {
            for receipt in bio.receipts.iter().rev() {
                vista_details(ui, receipt);
                ui.separator();
            }
        });
    });
}

pub(crate) fn clear_identity(bio: &ExoBio) -> egui::Id {
    let mut key = egui::Id::new((&bio.unlisted_sales, bio.cleared));
    for r in &bio.unsold {
        key = key.with((r.ts.0, r.system_address, r.body_id, &r.species_symbol, &r.species, &r.variant_symbol, r.value, r.bonus_expected));
    }
    key
}

/// The unsold Vista Genomics list, with Clear list for samples sold in a sale the game logged without them. Returns the
/// time to clear the list up to, once the commander confirms.
fn unsold(ui: &mut Ui, bio: &ExoBio, confirm: &mut bool) -> Option<Timestamp> {
        let mut clear = None;
        let pending = ui.id().with("clear-vista-selection");
        if *confirm && ui.data(|d| d.get_temp::<egui::Id>(pending)).is_some_and(|id| id != clear_identity(bio)) {
            *confirm = false;
            footnote(ui, "The recorded samples or sales changed. Review the list before clearing it.");
        }
        fieldwork::panel(ui, |ui| {
            fieldwork::heading(ui, "Unsold Vista Genomics data", crate::presentation::Evidence {
                source: "Journal · estimates until sold".into(), observed_at: None,
            });
            let base: i64 = bio.unsold.iter().map(|r| r.value).sum();
            let conditional = bio.unsold_value();
            let estimate = if base > 0 { short_credits(base) } else { "Unverified".into() };
            let mut facts = vec![("Listed base estimate", estimate, pal::gold())];
            if conditional > base {
                facts.push(("If indicated bonuses pay", short_credits(conditional), pal::warn()));
            }
            facts.push(("Listed analyses", bio.unsold.len().to_string(), pal::text()));
            facts.push(("Recorded sale proceeds", short_credits(bio.sold_total), pal::text()));
            fieldwork::facts(ui, &facts);
            vista_receipts(ui, bio);
            if bio.receipts.iter().any(|r| r.ambiguous_rows > 0 && bio.unsold.iter().any(|s| s.ts <= r.at)) {
                footnote(ui, "A sale matched multiple possible samples. The remaining body list is an estimate. Check Vista Genomics before relying on it.");
            }
            if bio.unsold.iter().any(|r| r.value == 0) {
                footnote(ui, "Some base values are unknown. The estimate includes only known amounts.");
            }
            if bio.unsold.is_empty() {
                *confirm = false;
                let text = if bio.cleared.is_some() { "No samples listed since you cleared this list." } else { "No samples listed. Check Vista Genomics to confirm your balance." };
                ui.label(RichText::new(text).color(pal::dim()));
            } else {
                let doubtful: Vec<Timestamp> = bio.doubtful_sales().collect();
                if !doubtful.is_empty() {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(icon::WARNING).color(pal::warn()));
                        ui.add(egui::Label::new(RichText::new(unlisted_note(&doubtful)).color(pal::text())).wrap());
                    });
                    ui.add_space(6.0);
                }
                if *confirm {
                    ui.label(RichText::new(clear_question(bio.unsold.len())).color(pal::text()));
                    footnote(ui, CLEAR_TIP);
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        if button(ui, "Clear").clicked() {
                            clear = bio.clear_point();
                            *confirm = false;
                        }
                        if button(ui, "Cancel").clicked() {
                            *confirm = false;
                        }
                    });
                } else if button(ui, "Clear list").on_hover_text(CLEAR_TIP).clicked() {
                    ui.data_mut(|d| d.insert_temp(pending, clear_identity(bio)));
                    *confirm = true;
                }
                ui.add_space(8.0);
                // A long trip's list scrolls inside the card, so the signals under it stay in reach (GitHub issue #24).
                egui::ScrollArea::vertical().id_salt("unsoldbio-scroll").max_height(UNSOLD_LIST_HEIGHT).auto_shrink([false, true]).show(ui, |ui| {
                    let cols = fieldwork::Columns::new(ui, &[("Species", 124.0), ("Body", 160.0), ("Estimate", 176.0)]);
                    for r in bio.unsold.iter().rev() {
                        cols.row(ui, |ui, i| match i {
                            0 => { ui.label(&r.species); }
                            1 => { ui.colored_label(pal::dim(), &r.body_name); }
                            _ => {
                                ui.colored_label(pal::gold(), if r.value == 0 { "Base value unknown".into() }
                                    else if r.bonus_expected { format!("{} base · {} if first logged", short_credits(r.value), short_credits(r.expected_payout())) }
                                    else { format!("{} base", short_credits(r.value)) });
                            }
                        });
                    }
                });
            }
            ui.add_space(4.0);
            ui.add(egui::Label::new(RichText::new("Organic data is lost if you die. Sell it at Vista Genomics.").size(size::FOOTNOTE).color(pal::dim())).wrap());
        });
        clear
}

pub fn sampling(ui: &mut Ui, cur: &SampleInProgress, pos: Option<(f64, f64)>, radius: Option<f64>, heading: Option<f64>) {
    ui.horizontal_wrapped(|ui| {
        ui.add(egui::Label::new(RichText::new(&cur.species).font(display(size::TITLE))).wrap());
        if let Some(v) = cur.value {
            badge(ui, &format!("{} base", short_credits(v)), pal::gold());
        }
    });
    if let Some(var) = &cur.variant {
        ui.label(RichText::new(var).color(pal::dim()));
    }
    ui.label(RichText::new(format!("{} {}", icon::PLANET, cur.body_name)).color(pal::dim()));
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        for i in 1..=3u8 {
            let done = cur.stage >= i;
            let col = if done { pal::good() } else { pal::faint() };
            ui.label(RichText::new(if done { icon::CHECK_CIRCLE } else { icon::CIRCLE }).size(22.0).color(col));
        }
        ui.label(RichText::new(format!("Sample {} of 3", cur.stage)).font(display(size::HEADLINE)));
    });
    let range = cur.colony_range_m.map(f64::from);
    if let Some(r) = range {
        ui.add(egui::Label::new(RichText::new(format!("Colony range {r:.0} m: samples must be at least this far apart.")).color(pal::dim())).wrap());
    }
    let (Some(p), Some(rad)) = (pos, radius) else {
        ui.add(egui::Label::new(RichText::new("Waiting for a confirmed position on the sampled body.").size(size::FOOTNOTE).color(pal::dim())).wrap());
        return;
    };
    if cur.points.is_empty() {
        ui.add(egui::Label::new(RichText::new("Sample positions are only recorded while Praetorium is running.").size(size::FOOTNOTE).color(pal::dim())).wrap());
        return;
    }
    let (Some(nearest), Some(ok), Some(range)) = (cur.nearest_sample_m(p, rad), cur.far_enough(p, rad), range) else {
        ui.label("Spacing unknown. A colony range and positions for all previous samples are needed.");
        return;
    };
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        let (txt, col) = if ok { (format!("{} {:.0} m · OK to sample", icon::CHECK_CIRCLE, nearest), pal::good()) } else { (format!("{} {:.0} m · too close", icon::WARNING, nearest), pal::bad()) };
        ui.label(RichText::new(txt).font(display(size::TITLE)).color(col));
    });
    if !ok {
        ui.label(RichText::new(format!("Move at least {:.0} m farther from the nearest sample", (range - nearest).ceil())).color(pal::warn()));
    }
    if let Some(h) = heading {
        radar(ui, cur, p, rad, h, range);
    } else {
        ui.label("Heading unavailable for sample radar.");
    }
}

/// Top-down radar centred on the commander, "up" = current heading.
fn radar(ui: &mut Ui, cur: &SampleInProgress, me: (f64, f64), radius_m: f64, heading_deg: f64, range: f64) {
    let size = ui.available_width().min(320.0);
    ui.add_space(6.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let p = ui.painter_at(rect);
    let c = rect.center();
    let r_px = size / 2.0 - 8.0;
    p.circle_filled(c, r_px, pal::field());
    p.circle_stroke(c, r_px, Stroke::new(1.0, pal::separator()));
    // Offsets of previous samples in metres (local tangent plane: x east, y north).
    let pts: Vec<(f64, f64)> = cur
        .points
        .iter()
        .map(|s| {
            let dlat = (s.lat - me.0).to_radians();
            let dlon = ((s.lon - me.1 + 180.0).rem_euclid(360.0) - 180.0).to_radians();
            let x = dlon * radius_m * me.0.to_radians().cos();
            let y = dlat * radius_m;
            (x, y)
        })
        .collect();
    let max_d = pts.iter().map(|(x, y)| (x * x + y * y).sqrt() + range).fold(range * 1.5, f64::max);
    let scale = r_px as f64 / max_d;
    // rings every colony range
    let mut ring = range;
    while ring < max_d {
        p.circle_stroke(c, (ring * scale) as f32, Stroke::new(1.0, pal::border().gamma_multiply(0.6)));
        ring += range;
    }
    let h = heading_deg.to_radians();
    let to_screen = |(x, y): (f64, f64)| -> Pos2 {
        // rotate world so that heading points up
        let rx = x * h.cos() - y * h.sin();
        let ry = x * h.sin() + y * h.cos();
        Pos2::new(c.x + (rx * scale) as f32, c.y - (ry * scale) as f32)
    };
    for (i, pt) in pts.iter().enumerate() {
        let sp = to_screen(*pt);
        let d = (pt.0 * pt.0 + pt.1 * pt.1).sqrt();
        let inside = d < range;
        let col = if inside { pal::bad() } else { pal::good() };
        p.circle_filled(sp, (range * scale) as f32, col.gamma_multiply(0.12));
        p.circle_stroke(sp, (range * scale) as f32, Stroke::new(1.0, col.gamma_multiply(0.7)));
        p.circle_filled(sp, 5.0, col);
        p.text(sp + Vec2::new(8.0, -8.0), egui::Align2::LEFT_BOTTOM, format!("#{}", i + 1), display(size::CAPTION), pal::text());
    }
    // me
    let tri = [c + Vec2::new(0.0, -9.0), c + Vec2::new(6.0, 7.0), c + Vec2::new(-6.0, 7.0)];
    p.add(egui::Shape::convex_polygon(tri.to_vec(), pal::accent(), Stroke::NONE));
    p.text(rect.left_top() + Vec2::new(6.0, 4.0), egui::Align2::LEFT_TOP, format!("{:.0} m", max_d), egui::FontId::proportional(size::CAPTION), pal::dim());
    let _ = Color32::TRANSPARENT;
}

#[derive(Default)]
struct BodyQueue {
    system: Option<u64>,
    query: String,
    selected: Option<u32>,
}

fn bio_bodies(ui: &mut Ui, gs: &GameState, queue: &mut BodyQueue) {
    fieldwork::panel(ui, |ui| {
        let Some(sys) = gs.exploration.current_system() else {
            ui.label("Biological signals in this system");
            ui.colored_label(pal::dim(), "No system data.");
            return;
        };
        if queue.system != Some(sys.address) {
            *queue = BodyQueue { system: Some(sys.address), ..Default::default() };
        }
        let mut bodies: Vec<_> = sys.bodies.values().filter(|b| b.bio_signals > 0 || !b.organics.is_empty()).collect();
        fieldwork::heading(ui, "Biological signals in this system", crate::presentation::Evidence {
            source: format!("{} · last visit", sys.name), observed_at: Some(sys.last_visit),
        });
        if bodies.is_empty() {
            empty(ui, icon::PLANT, "No biological signals detected", "FSS-scan the system; bodies with life appear here, DSS-map them to reveal the genera.");
            return;
        }
        bodies.sort_by(|a, b| a.distance_ls.total_cmp(&b.distance_ls).then(a.id.cmp(&b.id)));
        ui.horizontal_wrapped(|ui| {
            fieldwork::filter(ui, &mut queue.query, "Search body or species");
            footnote(ui, "Nearest first · A species score predicts a match. Only a sale confirms a bonus.");
        });
        let query = queue.query.trim().to_lowercase();
        bodies.retain(|b| query.is_empty() || b.name.to_lowercase().contains(&query)
            || b.organics.iter().any(|o| o.species.to_lowercase().contains(&query))
            || b.genuses.iter().any(|g| g.to_lowercase().contains(&query))
            || b.likely_species().iter().any(|p| p.species.to_lowercase().contains(&query)));
        if bodies.is_empty() { ui.label("No matching bodies or species. Clear the search to restore the queue."); }
        let columns = fieldwork::Columns::new(ui, &[("Body", 82.0), ("Signals", 66.0), ("Gravity", 75.0), ("Temp", 70.0),
            ("Atmosphere", 174.0), ("Genera / species", 315.0)]);
        columns.header(ui, |ui, _, title| th(ui, title));
        for b in bodies {
            let selected = queue.selected == Some(b.id);
            if fieldwork::selectable(ui, ("bio", sys.address, b.id), &b.name, selected, |ui| {
                columns.row(ui, |ui, col| match col {
                    0 => { ui.label(RichText::new(b.short_name(&sys.name)).font(display(size::HEADLINE))); }
                    1 => { ui.colored_label(pal::good(), b.bio_signals.to_string()); }
                    2 => { ui.label(b.gravity_g().map_or_else(|| "Unknown".into(), |g| format!("{g:.2} g"))); }
                    3 => { ui.label(b.temperature_k.map_or_else(|| "Unknown".into(), |t| format!("{t:.0} K"))); }
                    4 => { ui.colored_label(pal::dim(), b.atmosphere.as_deref().unwrap_or("Unknown")); }
                    _ => { species(ui, b); }
                });
            }) {
                queue.selected = (!selected).then_some(b.id);
            }
            if queue.selected == Some(b.id) {
                fieldwork::facts(ui, &[
                    ("From star", format!("{:.0} ls", b.distance_ls), pal::text()),
                    ("DSS", if b.mapped { "Mapped" } else { "Mapping not recorded" }.into(), pal::text()),
                    ("Prior footfall at scan", match b.was_footfalled { Some(true) => "Reported", Some(false) => "Not reported", None => "Unknown" }.into(), pal::text()),
                    ("Analysed here", b.organics.iter().filter(|o| o.analysed).count().to_string(), pal::good()),
                ]);
                for prediction in b.likely_species() {
                    ui.label(format!("Predicted · {} · species score {:.0}/100 · {} base · colony {} m",
                        prediction.species, prediction.likelihood * 100.0, credits(prediction.value), prediction.colony_range_m));
                }
                ui.separator();
            }
        }
    });
    ui.add_space(GAP);
    card_tinted(ui, icon::CHART_BAR, "Totals", pal::blue(), |ui| {
        Grid::new("biototals").max_col_width(ui.available_width()).num_columns(2).spacing([14.0, 6.0]).show(ui, |ui| {
            kv(ui, "Species analysed", gs.exobio.analysed_total.to_string());
            kv(ui, "Sold to Vista Genomics", credits(gs.exobio.sold_total));
            kv(ui, "Exobiologist rank", gs.cmdr.rank_name(nexus_data::ranks::RankKind::Exobiologist));
        });
        let _ = surface_distance;
    });
}

fn species(ui: &mut Ui, b: &nexus_model::exploration::Body) {
    ui.horizontal_wrapped(|ui| {
        for o in &b.organics {
            if o.analysed {
                badge(ui, &format!("{} {} · analysed", icon::CHECK, o.species), pal::good());
            } else {
                badge(ui, &format!("{} · {}/3 samples", o.species, o.samples), pal::warn());
            }
        }
        if b.genuses.is_empty() && b.organics.is_empty() {
            let likely = b.likely_species();
            if likely.is_empty() {
                ui.colored_label(pal::dim(), "Map with the DSS to reveal the genera");
            }
            for p in likely.iter().take(4) {
                badge(ui, &format!("Predicted · {} {:.0}/100", p.species, p.likelihood * 100.0), pal::cyan())
                    .on_hover_text(format!("Species score · {} Cr base · colony {} m", nexus_data::names::group_digits(p.value), p.colony_range_m));
            }
        }
        for (i, g) in b.genuses.iter().enumerate() {
            if !b.organics.iter().any(|o| o.genus.eq_ignore_ascii_case(g)) {
                // Not sampled yet: show the most likely species of this genus. Predictions name genera
                // as the exobiology data does (English); `g` is in the game's language.
                let known = b.dss_genus(i);
                let key = known.map_or(g.as_str(), |x| x.name);
                let guess = b.predictions.iter().find(|p| p.genus.eq_ignore_ascii_case(key));
                let range = known.map(|x| x.colony_range_m).or_else(|| nexus_data::exobio::colony_range_m(g)).map(|r| format!(" · {r} m")).unwrap_or_default();
                match guess {
                    Some(p) => badge(ui, &format!("Predicted · {}? {} base{range}", p.species, short_credits(p.value)), pal::cyan()),
                    None => badge(ui, &format!("{g}{range}"), pal::cyan()),
                };
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use nexus_model::exobio::BioRecord;

    fn record(species: &str, ts: i64) -> BioRecord {
        BioRecord {
            ts: Timestamp(ts),
            genus: "Stratum".into(),
            species: species.into(),
            species_symbol: String::new(),
            variant: None,
            variant_symbol: None,
            system_address: 100,
            system: "Alpha".into(),
            body_id: 2,
            body_name: "Alpha 2".into(),
            value: 19_010_800,
            bonus_expected: false,
        }
    }

    #[test]
    fn dashboard_sample_rechecks_exact_species_and_unique_analysis() {
        let mut gs = GameState::default();
        let mut row = record("Stratum", 10);
        row.species_symbol = "one".into();
        let selection = SampleReview::held(&row);
        gs.exobio.unsold.push(row.clone());
        row.species_symbol = "two".into();
        row.species = "Second".into();
        gs.exobio.unsold.push(row);
        assert!(selection.detail(&gs, 100, 2).unwrap().contains("Stratum"));
        assert!(selection.detail(&gs, 101, 2).is_none());
        gs.exobio.unsold.push(gs.exobio.unsold[0].clone());
        assert!(selection.detail(&gs, 100, 2).is_none());
        gs.exobio.unsold.retain(|r| r.species_symbol != "one");
        assert!(selection.detail(&gs, 100, 2).is_none());
    }

    #[test]
    fn dashboard_sample_opens_only_a_matching_biological_body() {
        let mut gs = GameState::default();
        let mut state = ExobioUi::default();
        gs.location.system_address = 11;
        gs.exploration.enter_system(11, "One", None, Timestamp(1));
        gs.exploration.systems.get_mut(&11).unwrap().body_mut(2, "One A").bio_signals = 1;
        state.inspect_body(&gs, 11, 2);
        assert_eq!(state.queue.selected, Some(2));
        state.inspect_body(&gs, 99, 2);
        assert!(state.queue.selected.is_none());
    }

    #[test]
    fn says_what_the_game_left_out() {
        let day = |t: Timestamp| t.to_local_string("%-d %b %Y");
        // Noon UTC on 12 and 14 November 2026.
        let (a, b) = (Timestamp(1_794_484_800), Timestamp(1_794_657_600));
        assert_eq!(
            unlisted_note(&[a]),
            format!("The game logged a sale on {} without complete itemized amounts, so Praetorium can't tell which of these were sold, or for how much. If Vista Genomics has nothing left to sell, use Clear list.", day(a))
        );
        assert!(unlisted_note(&[a, Timestamp(a.0 + 6), Timestamp(a.0 + 12)]).starts_with(&format!("The game logged 3 sales on {} without complete itemized amounts,", day(a))));
        assert!(unlisted_note(&[a, b]).starts_with(&format!("The game logged 2 sales between {} and {} without", day(a), day(b))));
        assert_eq!(clear_question(1), "Clear this sample from the list?");
        assert_eq!(clear_question(74), "Clear these 74 samples from the list?");
    }

    /// The unsold card drawn headless, with its buttons and text found the way a screen reader finds them.
    struct Card {
        ctx: egui::Context,
        bio: ExoBio,
        confirm: bool,
        /// What a confirmed Clear returned.
        cleared: Option<Timestamp>,
        /// The buttons of the last drawing: label and centre.
        buttons: Vec<(String, egui::Pos2)>,
        /// Every text of the last drawing.
        texts: Vec<String>,
    }

    impl Card {
        fn new(bio: ExoBio) -> Card {
            let ctx = egui::Context::default();
            crate::theme::install(&ctx);
            ctx.enable_accesskit();
            let mut card = Card { ctx, bio, confirm: false, cleared: None, buttons: Vec::new(), texts: Vec::new() };
            card.draw(Vec::new());
            card
        }

        fn draw(&mut self, events: Vec<egui::Event>) {
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, Vec2::new(700.0, 900.0))), events, ..Default::default() };
            let Card { ctx, bio, confirm, cleared, .. } = self;
            let mut out = ctx.run_ui(input, |ui| {
                if let Some(t) = unsold(ui, bio, confirm) {
                    *cleared = Some(t);
                }
            });
            out.textures_delta.clear();
            let nodes = out.platform_output.accesskit_update.map(|u| u.nodes).unwrap_or_default();
            self.buttons = nodes
                .iter()
                .filter(|(_, n)| n.role() == egui::accesskit::Role::Button)
                .filter_map(|(_, n)| Some((n.label()?.to_string(), n.bounds()?)))
                .map(|(label, b)| (label, egui::pos2(((b.x0 + b.x1) / 2.0) as f32, ((b.y0 + b.y1) / 2.0) as f32)))
                .collect();
            self.texts = nodes.iter().filter_map(|(_, n)| n.label().or_else(|| n.value()).map(str::to_string)).collect();
        }

        fn buttons(&self) -> Vec<&str> {
            let mut labels: Vec<&str> = self.buttons.iter().map(|(l, _)| l.as_str()).collect();
            labels.sort_unstable();
            labels
        }

        fn shows(&self, text: &str) -> bool {
            self.texts.iter().any(|t| t.contains(text))
        }

        fn click(&mut self, label: &str) {
            let pos = self.buttons.iter().find(|(l, _)| l == label).unwrap_or_else(|| panic!("no {label} button in {:?}", self.buttons)).1;
            let button = |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::default() };
            self.draw(vec![egui::Event::PointerMoved(pos), button(true)]);
            self.draw(vec![button(false)]);
            self.draw(Vec::new());
        }
    }

    #[test]
    fn changed_samples_retire_a_pending_clear_even_with_the_same_timestamp() {
        let mut card = Card::new(ExoBio { unsold: vec![record("Stratum", 10)], ..Default::default() });
        card.click("Clear list");
        assert!(card.confirm);
        card.bio.unsold[0].body_id += 1;
        card.draw(Vec::new());
        assert!(!card.confirm && card.cleared.is_none());
        assert!(card.buttons().contains(&"Clear list"));
    }

    #[test]
    fn itemized_vista_receipt_remains_readable_after_the_list_empties() {
        use nexus_journal::events::{BioDataSale, SellOrganicData};
        let mut bio = ExoBio::default();
        bio.on_sell(&SellOrganicData { market_id: 45, bio_data: vec![BioDataSale {
            species: "Stratum".into(), variant_localised: Some("Green".into()), value: 200, bonus: 800, ..Default::default()
        }] }, Timestamp(25));
        let mut screen = crate::interaction::Screen::new(480., 500.);
        let mut draw = |ui: &mut Ui| { vista_receipts(ui, &bio); };
        screen.settle(&mut draw);
        screen.click("Itemized Vista receipts", &mut draw);
        screen.settle(&mut draw);
        screen.rect("Market 45");
        screen.rect("Stratum · Green");
        screen.rect("800 Cr bonus");
    }

    /// Clear list asks first; Cancel leaves the list alone; Clear gives the newest of the samples and the unlisted
    /// sales, and the list cleared there is empty and says so.
    #[test]
    fn the_unsold_card_clicked_through() {
        let bio = ExoBio { unsold: vec![record("Stratum Tectonicas", 100), record("Bacterium Cerbrus", 200)], unlisted_sales: vec![Timestamp(300)], ..Default::default() };
        let mut card = Card::new(bio);
        assert!(card.shows("The game logged a sale on"), "{:?}", card.texts);
        assert_eq!(card.buttons(), ["Clear list"]);
        card.click("Clear list");
        assert!(card.shows("Clear these 2 samples from the list?"), "{:?}", card.texts);
        assert!(card.shows("nothing in the game or its journals"));
        assert_eq!(card.buttons(), ["Cancel", "Clear"]);
        card.click("Cancel");
        assert_eq!((card.buttons(), card.cleared), (vec!["Clear list"], None));
        card.click("Clear list");
        card.click("Clear");
        assert_eq!(card.cleared, Some(Timestamp(300)));
        // The app clears the model's list there.
        card.bio.clear(Timestamp(300));
        card.draw(Vec::new());
        assert!(card.buttons().is_empty());
        assert!(card.shows("No samples listed since you cleared this list."), "{:?}", card.texts);

        // No unlisted sale: Clear list is there all the same, without the note.
        let card = Card::new(ExoBio { unsold: vec![record("Stratum Tectonicas", 100)], ..Default::default() });
        assert_eq!(card.buttons(), ["Clear list"]);
        assert!(!card.shows("The game logged"));
        assert!(Card::new(ExoBio::default()).shows("Unverified"));
        assert!(Card::new(ExoBio::default()).shows("No samples listed. Check Vista Genomics to confirm your balance."));
    }
}
