//! Navigation: the in-game route plus the Spansh travel planners (exact, neutron, carrier).
//! Scan tours are planned where they're used (Exploration › Find valuable bodies, Exobiology ›
//! Find planets) and land here. Whatever route is active drives the "next system → clipboard"
//! automation. The fleet carrier planner also shows where the carrier is, routes the ship to it,
//! and finds the nearest Fleet Carrier Administration.

use super::fieldwork;
use crate::station::{departure, departure_pos};
pub(crate) mod recovery;
mod expedition;
mod sweep;
mod goals;
mod support;
mod exchange;
pub(crate) mod refill;
use crate::jobs::Slot;
use crate::theme::{display, pal, size};
use crate::tours::limits;
use crate::widgets::{self, Choice, GAP, Steps, badge, card, card_tinted, cards, empty, short_credits, th, toggle};
use egui::{RichText, Sense, Ui};
use egui_phosphor::regular as icon;
use nexus_data::exploration::{is_scoopable, star_description};
use nexus_galaxy::{GalaxyDb, Services, StationQuery};
use nexus_journal::Timestamp;
use nexus_model::carrier::{Carrier, CarrierKind};
use nexus_model::location::distance;
use nexus_model::GameState;
use nexus_spansh::{CarrierRouteRequest, GalaxyAlgorithm, GalaxyRouteRequest, NeutronRouteRequest, RouteWaypoints, ServiceQuery, ShipProfile, Spansh};
use std::sync::atomic::{AtomicU64, Ordering};

/// A route waypoint, whichever planner produced it.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Waypoint {
    pub system: String,
    pub pos: Option<[f64; 3]>,
    pub star_class: Option<String>,
    pub jumps: u32,
    pub neutron: bool,
    pub refuel: bool,
    pub scoopable: Option<bool>,
    pub value: Option<u64>,
    pub note: String,
}

#[derive(Debug, Clone)]
pub struct PlannedRoute {
    pub(crate) id: u64,
    pub kind: &'static str,
    pub summary: String,
    /// The route on Spansh's website; empty for tours planned here.
    pub web_url: String,
    pub waypoints: Vec<Waypoint>,
    /// Optional canonical addresses in original stop order for reviewed tours.
    addresses: Vec<Option<u64>>,
    expedition: expedition::Plan,
    support_csv: String,
    /// Processed occurrences. A later arrival can pass an earlier stop without visiting it.
    done: usize,
    visited: Vec<usize>,
    // Only allocate a filtered itinerary for out-of-order visits.
    outstanding: Option<(Vec<usize>, Vec<Waypoint>)>,
    history_cursor: Option<usize>,
    /// The system we were in when progress was last checked.
    at: String,
    /// The carrier's journal identity and the time through which its movement has been considered.
    carrier_progress: Option<(u64, Timestamp)>,
}

impl PlannedRoute {
    pub fn new(kind: &'static str, summary: String, web_url: String, waypoints: Vec<Waypoint>) -> Self {
        static NEXT_ID: AtomicU64 = AtomicU64::new(1);
        PlannedRoute { id: NEXT_ID.fetch_add(1, Ordering::Relaxed), kind, summary, web_url, waypoints, addresses: Vec::new(), expedition: Default::default(), support_csv: String::new(), done: 0, visited: Vec::new(), outstanding: None, history_cursor: None, at: String::new(), carrier_progress: None }
    }

    /// Only the matched occurrence was visited. Keep skipped stops separate from mission progress.
    pub fn advance(&mut self, here: &str) {
        self.arrive(here, 0);
    }

    pub(super) fn identify_bonus_stops(&mut self, lookup: impl Fn(&str) -> Option<u64>) {
        if self.kind != "Bonus hunt" { return; }
        self.addresses = self.waypoints.iter().map(|w| {
            let id = lookup(&w.system)?;
            (id != 0 && nexus_uplink::geo::star_pos_matches_address(id, w.pos?)).then_some(id)
        }).collect();
    }

    pub(super) fn same_tour(&self, other: &Self) -> bool {
        self.kind == other.kind && self.summary == other.summary && self.addresses == other.addresses && self.expedition.sweep.targets == other.expedition.sweep.targets
            && self.waypoints.iter().map(|w| (&w.system, &w.note, w.pos, w.value, w.jumps))
                .eq(other.waypoints.iter().map(|w| (&w.system, &w.note, w.pos, w.value, w.jumps)))
    }

    fn arrive(&mut self, here: &str, address: u64) {
        if here.is_empty() || self.at.eq_ignore_ascii_case(here) {
            return;
        }
        let matched = self.remaining().iter().position(|w| w.system.eq_ignore_ascii_case(here));
        if let Some(i) = matched
            && let Some(Some(expected)) = self.addresses.get(self.original_index(i))
            && *expected != address
        { return; }
        self.at = here.to_string();
        if let Some(i) = matched {
            let index = self.original_index(i);
            let slot = self.visited.partition_point(|&j| j < index);
            self.visited.insert(slot, index);
            self.done = self.done.max(index + 1);
            self.reconcile();
        }
    }

    pub(crate) fn required_stops(&self) -> bool {
        matches!(self.kind, "Road to riches" | "Bonus hunt" | "Exobiology" | "Surface mining" | "Trade run" | "Shopping trip" | "Tour")
    }

    fn reconcile(&mut self) {
        self.outstanding = (self.required_stops() && self.skipped() > 0).then(|| {
            self.waypoints.iter().enumerate().filter(|(i, _)| !self.visited(*i) && !(*i < self.done && self.optional(*i)))
                .map(|(i, w)| (i, w.clone())).unzip()
        });
    }

    pub(crate) fn processed(&self) -> usize { self.done }

    pub(crate) fn original_index(&self, remaining: usize) -> usize {
        self.outstanding.as_ref().map_or(self.done + remaining, |(indices, _)| indices[remaining])
    }

    /// Waypoints still ahead.
    pub fn remaining(&self) -> &[Waypoint] {
        if let Some((_, stops)) = &self.outstanding { return stops; }
        &self.waypoints[self.done.min(self.waypoints.len())..]
    }

    pub(crate) fn visited(&self, index: usize) -> bool {
        self.visited.binary_search(&index).is_ok()
    }

    pub(crate) fn skipped(&self) -> usize {
        self.done.saturating_sub(self.visited.len())
    }

    pub(crate) fn end_label(&self) -> &'static str {
        if self.required_stops() && self.skipped() > 0 { "Required stops visited · optional stops passed · check objective evidence" }
        else if self.required_stops() { "All stops visited · check objective evidence" } else if self.skipped() == 0 { "Route complete" } else { "Route ended · stops skipped" }
    }

    /// The itinerary is exhausted and the in-game route takes over. This does
    /// not establish a visit to every waypoint or completion of a mission.
    pub fn complete(&self) -> bool {
        self.remaining().is_empty() && !self.waypoints.is_empty()
    }

    /// The carrier a fleet carrier route was planned for.
    pub fn carrier(&self) -> Option<CarrierKind> {
        match self.kind {
            "Carrier" => Some(CarrierKind::Personal),
            "Squadron carrier" => Some(CarrierKind::Squadron),
            _ => None,
        }
    }

    fn follows_carrier(&self, kind: CarrierKind, carrier: &Carrier) -> bool {
        self.carrier() == Some(kind) && self.carrier_progress.is_some_and(|(id, _)| carrier.id == Some(id))
    }

    pub fn advance_for(&mut self, gs: &GameState) {
        let Some(kind) = self.carrier() else {
            let jumps = &gs.history.jumps;
            if let Some(start) = self.history_cursor.replace(jumps.len()) {
                // Multiple journal arrivals can be delivered between UI frames.
                for jump in jumps.get(start..).unwrap_or_default() {
                    self.arrive(&jump.system, jump.address);
                }
            }
            // A retained location after login cannot count as a visit. Process
            // recorded jumps above even while waiting for a fresh location.
            let Some(here) = departure(gs) else { return };
            if self.at.is_empty() && !self.remaining().first()
                .is_some_and(|w| w.system.eq_ignore_ascii_case(here))
            {
                // A tour may end at its departure system without listing it first.
                self.at = here.to_owned();
                return;
            }
            self.arrive(here, gs.location.system_address);
            return;
        };
        let carrier = gs.carrier_of(kind);
        if let Some((id, seen)) = self.carrier_progress
            && carrier.id == Some(id)
        {
            let first_new = carrier.jumps.partition_point(|j| j.ts <= seen);
            for jump in &carrier.jumps[first_new..] {
                self.advance(&jump.system);
                self.carrier_progress = Some((id, jump.ts));
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Planner {
    #[default]
    InGame,
    Neutron,
    Exact,
    Carrier,
}

/// Pages the Navigation page can send the commander to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Goto {
    Exploration,
    Exobiology,
}

/// What the Fleet Carrier Administration list is measured from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Near {
    #[default]
    Carrier,
    Me,
}

/// Spansh's name for the station service.
const ADMIN: &str = "Fleet Carrier Administration";
/// Stations in the list.
const ADMIN_LIST: usize = 8;

/// The nearest stations with Fleet Carrier Administration, as found.
#[derive(Debug, Clone)]
struct AdminList {
    /// Nearest first.
    stations: Vec<AdminStation>,
    /// How many stations Spansh lists with the service; None when the list came from the local database.
    total: Option<u64>,
    /// Spansh couldn't be reached, and why: the list came from the local database.
    offline: Option<String>,
}

#[derive(Debug, Clone)]
struct AdminStation {
    name: String,
    system: String,
    /// From where the list was measured, ly.
    distance: Option<f64>,
    kind: Option<String>,
    large_pad: Option<bool>,
}

#[derive(Default)]
struct AdminSearch {
    near: Near,
    /// What the list was searched around; another place searches again.
    key: Option<(Near, String, Place)>,
    job: Slot<Result<AdminList, String>>,
    /// The station picked in the list (by name and system); the nearest until another is clicked.
    picked: Option<(String, String)>,
}

#[derive(PartialEq)]
struct CarrierPlot {
    from: String,
    to: String,
    load: Option<(i64, i64)>,
}

#[derive(Debug, PartialEq)]
struct ShipPlot {
    from: String,
    to: String,
    inputs: ShipPlotInputs,
}

#[derive(Debug, PartialEq)]
enum ShipPlotInputs {
    Neutron { range: f64, efficiency: u8, overcharge: bool },
    Exact { ship: Option<u64>, loadout: Option<String>, cargo: u32, options: ExactOptions },
}

// Compare routing inputs only. Fuel consumption, hull damage and a new
// observation timestamp alone do not invalidate the remaining itinerary.
#[derive(Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
struct FlightProfile {
    range: f64,
    mass: f64,
    tank: f64,
    cargo: i64,
}

impl FlightProfile {
    fn read(gs: &GameState) -> Self {
        let ship = gs.fleet.current();
        Self {
            range: ship.map_or(0., |s| s.max_jump_range),
            mass: ship.map_or(0., |s| s.unladen_mass),
            tank: ship.map_or(0., |s| s.fuel_main_capacity),
            cargo: gs.inventory.cargo.total(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Reveal {
    Itinerary,
    Fuel,
    Failure,
    Recovery,
    Destination,
}

pub struct NavUi {
    pub(crate) reveal: Option<Reveal>,
    exchange: exchange::Exchange,
    pub(crate) refill: refill::Comparison,
    recovery_write_failed: bool,
    retry_recovery_write: bool,
    retry_recovery_read: bool,
    pub(crate) recovery_notice: Option<&'static str>,
    flight_profile: Option<FlightProfile>,
    // Distinguish an initial observation from a ship becoming unknown.
    observed_ship: Option<Option<u64>>,
    ship_route_retired: bool,
    carrier_route_retired: bool,
    workshop: Option<Box<crate::refit::Order>>,
    empty_hold: bool,
    active_options: Option<ExactOptions>,
    pub planner: Planner,
    /// Where a ship route starts: the current system, until something else is typed.
    pub from: String,
    /// Where a ship route goes.
    pub to: String,
    /// Where a carrier route starts (where the carrier is, until something else is typed) and where it goes.
    pub carrier_from: String,
    pub carrier_to: String,
    /// What the From fields were last filled with: a field that still holds it follows along.
    auto_from: String,
    auto_carrier_from: String,
    pub range: f64,
    pub efficiency: u8,
    /// Neutron planner: plan with the FSD Mk II's ×6 neutron boost (Spansh's "Overcharge Supercharge"), not ×4.
    pub overcharge: bool,
    /// What the ship you fly last set `overcharge` to: while it holds that, it follows the ship.
    auto_overcharge: bool,
    /// Exact plotter options (as on spansh.co.uk/exact-plotter).
    pub exact: ExactOptions,
    job: Slot<Result<PlannedRoute, String>>,
    request_sequence: u64,
    carrier_selection: Option<(CarrierKind, Option<u64>)>,
    carrier_plot: Option<CarrierPlot>,
    ship_plot: Option<ShipPlot>,
    ship_plot_cancelled: bool,
    ship_to_carrier: bool,
    pub planned: Option<PlannedRoute>,
    pub(crate) route_revision: u64,
    /// A link to another page was clicked.
    pub goto: Option<Goto>,
    /// A route asked for with one click ("Route my ship here"), for this planner: plotted as soon as no other plot
    /// runs, and dropped if another planner is picked first.
    pub autoplot: Option<Planner>,
    /// The one-click route was planned with Neutron, the ship's loadout not being known.
    fell_back: bool,
    /// The ship's range `range` was last set to: while it holds that, it follows the ship you fly.
    auto_range: f64,
    /// The nearest Fleet Carrier Administration (fleet carrier planner).
    admin: AdminSearch,
    /// Route the ship to the carrier on the first frame (screenshot runs: `--tab route-carrier`).
    route_to_carrier: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExactOptions {
    pub algorithm: GalaxyAlgorithm,
    pub use_supercharge: bool,
    pub use_injections: bool,
    pub exclude_secondary: bool,
    pub refuel_every_scoopable: bool,
    pub already_supercharged: bool,
    /// Fuel the route must leave in the tank, t.
    pub reserve: f64,
}

impl Default for ExactOptions {
    fn default() -> Self {
        ExactOptions {
            algorithm: GalaxyAlgorithm::Optimistic,
            use_supercharge: true,
            use_injections: false,
            exclude_secondary: false,
            refuel_every_scoopable: true,
            already_supercharged: false,
            reserve: 0.0,
        }
    }
}

impl NavUi {
    pub(crate) fn sync_flight(&mut self, gs: &GameState) {
        self.sync_ship(gs.fleet.current_ship_id);
        self.sync_carrier_identity(gs);
        if let Some(previous) = self.flight_profile
            && previous != FlightProfile::read(gs)
        {
            self.retire_ship_itinerary();
            self.ship_route_retired = true;
        }
    }

    pub(crate) fn advance_routes(&mut self, gs: &GameState) {
        if let Some(original) = &mut self.refill.resume { original.advance_for(gs); }
        if let Some(old) = &mut self.refill.retired { old.advance_for(gs); }
        if let Some(p) = &mut self.planned {
            p.advance_for(gs);
            if p.complete() && let Some(original) = self.refill.resume.take() {
                self.set_planned(Some(original));
                self.recovery_notice = Some("Detour ended. Check the remaining itinerary and objective evidence.");
            }
        }
    }

    fn activate_ship_route(&mut self, mut route: PlannedRoute, gs: &GameState) {
        route.advance_for(gs);
        let temporary = self.refill.preparing.as_ref().is_some_and(|(id, target)| {
            self.planned.as_ref().is_some_and(|p| p.id == *id)
                && route.kind == "Exact" && self.to.eq_ignore_ascii_case(target)
                && route.waypoints.last().is_some_and(|w| w.system.eq_ignore_ascii_case(target))
        });
        let original = if temporary {
            self.refill.resume.take().or_else(|| self.planned.take())
        } else { None };
        self.set_planned(Some(route));
        self.flight_profile = Some(FlightProfile::read(gs));
        self.refill.resume = original;
    }

    fn sync_ship(&mut self, id: Option<u64>) {
        if !self.observed_ship.replace(id).is_some_and(|old| old != id) {
            return;
        }
        // A workshop projection and carrier jumps are independent of the piloted ship.
        let pending = self.workshop.is_none() && (self.ship_plot.is_some()
            || self.ship_to_carrier || matches!(self.autoplot, Some(Planner::Exact | Planner::Neutron)));
        if pending {
            self.retire_pending_plot();
            self.ship_to_carrier = false;
        }
        let active = self.planned.as_ref().is_some_and(|route| matches!(route.kind, "Exact" | "Neutron"));
        if active {
            self.retire_ship_itinerary();
        }
        self.ship_route_retired |= active || pending;
    }

    fn retire_ship_itinerary(&mut self) {
        let old = self.planned.take();
        let original = self.refill.resume.take();
        self.set_planned(original);
        self.refill.retired = old.filter(|p| !p.complete());
    }

    pub(crate) fn set_planned(&mut self, route: Option<PlannedRoute>) {
        self.refill.retired = None;
        self.refill.resume = None;
        self.refill.preparing = None;
        self.ship_route_retired = false;
        self.carrier_route_retired = false;
        self.recovery_notice = None;
        self.retry_recovery_read = false;
        self.flight_profile = None;
        self.planned = route;
        self.route_revision = self.route_revision.wrapping_add(1);
    }

    pub(crate) fn retire_pending_plot(&mut self) {
        self.job = Slot::default();
        self.carrier_plot = None;
        self.ship_plot = None;
        self.ship_plot_cancelled = false;
        self.autoplot = None;
    }

    fn sync_ship_plot(&mut self, current: Option<&ShipPlot>) {
        if self.ship_plot.is_some() && self.ship_plot.as_ref() != current {
            self.job = Slot::default();
            self.ship_plot = None;
            self.ship_plot_cancelled = false;
        }
    }

    /// `--tab carrier` (or `exact`, `neutron`) opens that planner (for screenshots); `route-carrier` presses Route my
    /// ship here on the first frame.
    pub fn new(tab: Option<&str>) -> Self {
        let planner = match tab {
            Some("carrier" | "route-carrier") => Planner::Carrier,
            Some("exact") => Planner::Exact,
            Some("neutron") => Planner::Neutron,
            _ => Planner::InGame,
        };
        NavUi { planner, route_to_carrier: tab == Some("route-carrier"), ..Default::default() }
    }

    /// Plots a route for the current ship from where it is to `system` at once: the exact plotter, or the neutron
    /// planner when the ship's loadout isn't known yet.
    pub fn route_ship_to(&mut self, system: &str) {
        self.prepare_destination(system);
        self.autoplot = Some(Planner::Exact);
    }

    /// Selecting a map result also invalidates an older result from the same planner.
    /// Keep the active route until the replacement is confirmed.
    pub(crate) fn prepare_workshop(&mut self, system:&str, order:Box<crate::refit::Order>) {
        self.prepare_destination(system);
        self.workshop=Some(order);
        self.empty_hold=false;
        self.active_options=Some(self.exact);
        self.exact.already_supercharged=false;
        self.exact.use_injections=false;
        self.exact.use_supercharge=false;
    }

    fn exit_workshop(&mut self) {
        if let Some(options)=self.active_options.take(){self.exact=options;}
        self.workshop=None;
        self.empty_hold=false;
    }

    fn cargo(&self, gs:&GameState)->u32 {
        if self.workshop.is_some() && self.empty_hold {0} else {gs.inventory.cargo.total().max(0) as u32}
    }

    fn travel_projection(&self,gs:&GameState,order:&crate::refit::Order)->Result<(String,f64,String),String>{
        let hold=&gs.inventory.cargo;
        if !self.empty_hold && (hold.updated.is_zero() || hold.updated<gs.cmdr.last_login || hold.total()<0) {
            return Err("Current cargo unverified. Refresh cargo or explicitly model an unloaded departure.".into());
        }
        order.workshop_profile(gs,self.cargo(gs))
    }

    fn exact_loadout(&self,gs:&GameState)->Option<String>{
        match &self.workshop {
            Some(order)=>self.travel_projection(gs,order).ok().map(|p|p.0),
            None=>gs.fleet.current()?.loadout_json.clone(),
        }
    }

    /// Explicit, local planner prefill only. A changed mission must be reviewed again.
    pub(crate) fn prepare_mission_leg(
        &mut self,
        memory: &crate::objectives::Memory,
        requested: &crate::objectives::mission::MissionLeg,
    ) -> bool {
        if memory.active != Some(requested.objective)
            || requested.system.trim().is_empty()
            || memory
                .current_mission(requested.objective)
                .and_then(|m| m.leg)
                .as_ref()
                != Some(requested)
        {
            return false;
        }
        self.prepare_destination(&requested.system);
        true
    }

    pub(crate) fn prepare_destination(&mut self, system: &str) {
        self.refill.preparing = None;
        self.exit_workshop();
        self.retire_pending_plot();
        self.ship_to_carrier = false;
        self.pick(Planner::Exact);
        self.reveal = Some(Reveal::Destination);
        self.to = system.to_string();
        self.from.clone_from(&self.auto_from);
        self.route_revision = self.route_revision.wrapping_add(1);
    }

    fn route_ship_to_carrier(&mut self, system: &str) {
        self.route_ship_to(system);
        self.ship_to_carrier = true;
    }

    fn retire_carrier_plot(&mut self) {
        if self.carrier_plot.take().is_some() {
            self.job = Slot::default();
        }
    }

    // Viewing the other carrier does not change the owner of an active route.
    pub(crate) fn sync_carrier_identity(&mut self, gs: &GameState) {
        if let Some(plan) = &self.planned
            && let (Some(kind), Some((id, _))) = (plan.carrier(), plan.carrier_progress)
            && let Some(current) = gs.carrier_of(kind).id
            && current != id
        {
            self.set_planned(None);
            self.carrier_route_retired = true;
        }
    }

    pub fn sync_carrier_selection(&mut self, gs: &GameState, choice: CarrierKind, now: Timestamp) {
        let selection = crate::pages::carrier::pick(gs, choice, now).map(|kind| (kind, gs.carrier_of(kind).id));
        if selection != self.carrier_selection {
            self.carrier_selection = selection;
            self.retire_carrier_plot();
            if self.ship_to_carrier || self.autoplot == Some(Planner::Carrier) {
                self.autoplot = None;
                self.ship_to_carrier = false;
            }
            self.admin = AdminSearch { near: self.admin.near, ..Default::default() };
        }
    }

    /// Plots the carrier's jumps from where it is to `system` at once.
    fn route_carrier_to(&mut self, system: &str) {
        self.retire_carrier_plot();
        self.pick(Planner::Carrier);
        self.carrier_to = system.to_string();
        self.carrier_from.clone_from(&self.auto_carrier_from);
        self.autoplot = Some(Planner::Carrier);
    }

    /// Shows another planner: a one-click route still waiting for it is dropped.
    pub fn pick(&mut self, planner: Planner) {
        if planner != self.planner {
            self.exit_workshop();
            self.retire_pending_plot();
            self.ship_to_carrier = false;
            self.fell_back = false;
        }
        self.planner = planner;
    }
}

impl Default for NavUi {
    fn default() -> Self {
        NavUi {
            reveal: None,
            exchange: Default::default(),
            observed_ship: None,
            refill: Default::default(),
            recovery_write_failed: false,
            retry_recovery_write: false,
            retry_recovery_read: false,
            recovery_notice: None,
            flight_profile: None,
            ship_route_retired: false,
            carrier_route_retired: false,
            workshop: None, empty_hold: false, active_options: None,
            planner: Planner::InGame,
            from: String::new(),
            to: String::new(),
            carrier_from: String::new(),
            carrier_to: String::new(),
            auto_from: String::new(),
            auto_carrier_from: String::new(),
            range: 0.0,
            efficiency: 60,
            overcharge: false,
            auto_overcharge: false,
            exact: ExactOptions::default(),
            job: Slot::default(),
            carrier_selection: None,
            carrier_plot: None,
            ship_plot: None,
            ship_plot_cancelled: false,
            ship_to_carrier: false,
            planned: None,
            route_revision: 0,
            request_sequence: 0,
            goto: None,
            autoplot: None,
            fell_back: false,
            auto_range: 0.0,
            admin: AdminSearch::default(),
            route_to_carrier: false,
        }
    }
}

/// Keeps a field filled in automatically: while it holds what it was last given, it follows `now`; once something
/// else is typed (or it's emptied), it's left alone.
fn follow(field: &mut String, last: &mut String, now: &str) {
    if *field == *last && *last != now {
        *field = now.to_string();
    }
    if *last != now {
        *last = now.to_string();
    }
}

/// [`follow`] for a switch: while it holds what the ship last set it to, it follows the ship; set by hand, it stays
/// until the two agree again.
fn follow_switch(on: &mut bool, last: &mut bool, now: bool) {
    if *last != now {
        if *on == *last {
            *on = now;
        }
        *last = now;
    }
}

/// A neutron star's jet boosts this ship's jump ×6, not the usual ×4: it has the Mk II Supercharge Optimised frame
/// shift drive. False for a ship whose modules the journal hasn't listed yet.
pub(crate) fn overcharges(ship: Option<&nexus_model::fleet::Ship>) -> bool {
    ship.and_then(|s| s.module_in("FrameShiftDrive")).and_then(|m| nexus_spansh::fsd_spec(&m.item)).is_some_and(|f| f.supercharge_multiplier > 4)
}

/// What Spansh's neutron planner takes as `supercharge_multiplier`.
pub(crate) fn neutron_boost(overcharge: bool) -> u8 {
    if overcharge { 6 } else { 4 }
}

fn algorithm_label(a: GalaxyAlgorithm) -> &'static str {
    match a {
        GalaxyAlgorithm::Optimistic => "Optimistic (fastest)",
        GalaxyAlgorithm::Pessimistic => "Pessimistic",
        GalaxyAlgorithm::Guided => "Neutron-guided",
        GalaxyAlgorithm::Fuel => "Least fuel",
        GalaxyAlgorithm::FuelJumps => "Least fuel, fewer jumps",
    }
}

pub(crate) fn from_spansh(w: &nexus_spansh::Waypoint) -> Waypoint {
    let mut note = w.note.clone().unwrap_or_default();
    if !w.bodies.is_empty() {
        if !note.is_empty() {
            note.push_str(" · ");
        }
        note.push_str(&w.bodies.join(", "));
    }
    Waypoint {
        system: w.system.clone(),
        pos: w.coords.map(|c| [c.x, c.y, c.z]),
        star_class: None,
        jumps: w.jumps,
        neutron: w.neutron,
        refuel: w.refuel,
        scoopable: w.scoopable,
        value: w.value,
        note,
    }
}

/// Remaining waypoints of the active route (planner route if set and not finished, else the in-game route).
pub fn active_route(gs: &GameState, planned: Option<&PlannedRoute>) -> Vec<Waypoint> {
    if let Some(p) = planned
        && !p.complete()
    {
        return p.remaining().to_vec();
    }
    let hops = gs.route_remaining();
    let mut route = journal_waypoints(hops);
    let base = gs.route_record.as_ref().map_or(gs.nav_route.len(), |r| r.route.len()).saturating_sub(hops.len());
    for (i, w) in route.iter_mut().enumerate() {
        if gs.route_missing_positions.contains(&(base + i)) || w.pos.is_some_and(|p| !p.iter().all(|v| v.is_finite())) {
            w.pos = None;
        }
    }
    route
}

pub(super) fn journal_waypoints(hops: &[nexus_journal::companion::RouteHop]) -> Vec<Waypoint> {
    hops.iter()
        .map(|h| Waypoint {
            system: h.star_system.clone(),
            pos: Some(h.star_pos),
            star_class: (!h.star_class.trim().is_empty()).then(|| h.star_class.clone()),
            jumps: 1,
            neutron: h.star_class == "N",
            refuel: false,
            scoopable: class_fuel_evidence(&h.star_class),
            value: None,
            note: String::new(),
        })
        .collect()
}

pub(super) fn class_fuel_evidence(class: &str) -> Option<bool> {
    if is_scoopable(class) {
        return Some(true);
    }
    match class {
        "L" | "T" | "Y" | "TTS" | "AeBe" | "N" | "H" | "SupermassiveBlackHole" | "X"
        | "W" | "WN" | "WNC" | "WC" | "WO" | "D" | "DA" | "DAB" | "DAO" | "DAZ" | "DAV"
        | "DB" | "DBZ" | "DBV" | "DO" | "DOV" | "DQ" | "DC" | "DCV" | "DX"
        | "C" | "CN" | "CJ" | "CH" | "CHd" | "CS" | "S" | "MS" => Some(false),
        _ => None,
    }
}

#[derive(Default, Debug, PartialEq, Eq)]
pub(super) struct FuelEvidence {
    pub(super) scoopable: usize,
    pub(super) non_scoopable: usize,
    pub(super) unknown: usize,
    pub(super) longest_non_scoopable: usize,
}

pub(super) fn fuel_evidence(route: &[Waypoint]) -> FuelEvidence {
    let mut evidence = FuelEvidence::default();
    let mut run = 0;
    for waypoint in route {
        match waypoint.scoopable {
            Some(true) => evidence.scoopable += 1,
            Some(false) => evidence.non_scoopable += 1,
            None => evidence.unknown += 1,
        }
        if waypoint.scoopable == Some(false) {
            run += 1;
            evidence.longest_non_scoopable = evidence.longest_non_scoopable.max(run);
        } else {
            run = 0;
        }
    }
    evidence
}

#[cfg(test)]
#[test]
fn phase02_fuel_counts_distinguish_unknown_from_non_scoopable() {
    let cases = ["K", "DA", "N", "", "FutureClass", "TTS", "M_RedGiant"];
    let route: Vec<_> = cases.iter().map(|class| Waypoint {
        system: (*class).into(), pos: None, star_class: None, jumps: 1, neutron: false,
        refuel: false, scoopable: class_fuel_evidence(class), value: None, note: String::new(),
    }).collect();
    assert_eq!(fuel_evidence(&route), FuelEvidence {
        scoopable: 2, non_scoopable: 3, unknown: 2, longest_non_scoopable: 2,
    });
    assert_eq!(fuel_evidence(&route[3..5]), FuelEvidence { unknown: 2, ..Default::default() });
}

pub(crate) enum MissionLink {
    Prepare(crate::objectives::mission::MissionLeg),
    Evidence,
}

/// The mission, local planner and game route remain independent.
pub(crate) fn mission_strip(
    ui: &mut Ui,
    view: &crate::objectives::mission::MissionView,
    nav: &NavUi,
    journal_end: Option<&str>,
) -> Option<MissionLink> {
    let mut result = None;
    ui.horizontal_wrapped(|ui| {
        if let Some(leg) = &view.leg {
            ui.strong(format!("Mission / {}", leg.target()));
            ui.label(leg.task);
            if nav.planner == Planner::Exact && nav.to.eq_ignore_ascii_case(&leg.system) {
                widgets::footnote(ui, "In planner / verify the game route");
            } else if ui.button("Use mission system").clicked() {
                result = Some(MissionLink::Prepare(leg.clone()));
            }
        } else {
            ui.strong(&view.status);
        }
        if ui.button("Review evidence").clicked() {
            result = Some(MissionLink::Evidence);
        }
    });
    for (source,end) in [
        ("Journal",journal_end),
        ("Companion",nav.planned.as_ref().filter(|p| !p.complete()).and_then(|p| p.remaining().last()).map(|w| w.system.as_str()))
    ] {
        if let Some(warning) = end.and_then(|s|view.route_warning(s)) {
            ui.colored_label(ui.visuals().warn_fg_color,format!("{source} · {warning}"));
        }
    }
    ui.collapsing(view.journal_summary(), |ui| {
        if let Some(action) = &view.action {
            ui.label(action);
        }
        if let Some(plan) = nav.planned.as_ref().filter(|p| !p.complete())
            && let Some(end) = plan.remaining().last()
        {
            ui.label(format!("Companion route ends at {}", end.system));
        }
        for receipt in &view.rewards {
            ui.label(receipt);
        }
    });
    result
}

/// Returns true if a setting changed. `carrier` is the carrier the fleet carrier planner uses, for
/// commanders with their own and a squadron carrier. `db` is the local galaxy database, if it opened.
#[allow(clippy::too_many_arguments)]
pub fn show(ui: &mut Ui, gs: &GameState, st: &mut NavUi, auto_copy: &mut bool, carrier: &mut CarrierKind, spansh: &Spansh, db: Option<&GalaxyDb>, rt: &tokio::runtime::Handle) -> bool {
    let now = Timestamp::now();
    st.sync_carrier_selection(gs, *carrier, now);
    // Ship routes start where you are, carrier routes where the carrier is, until something else is typed.
    follow(&mut st.from, &mut st.auto_from, departure(gs).unwrap_or_default());
    let picked = crate::pages::carrier::pick(gs, *carrier, now);
    let carrier_at = picked.map_or(departure(gs).unwrap_or_default(), |k| super::carrier::route_system(gs.carrier_of(k), now).unwrap_or_default());
    follow(&mut st.carrier_from, &mut st.auto_carrier_from, carrier_at);
    if std::mem::take(&mut st.route_to_carrier)
        && let Some(sys) = picked.and_then(|k| super::carrier::route_system(gs.carrier_of(k), now))
    {
        st.route_ship_to_carrier(sys);
    }
    crate::tours::follow_range(&mut st.range, &mut st.auto_range, gs);
    follow_switch(&mut st.overcharge, &mut st.auto_overcharge, overcharges(gs.fleet.current()));
    let mut changed = false;
    // The planner, route and progress share a scroll origin.
    egui::ScrollArea::vertical().id_salt("navigation").auto_shrink([false, false]).show(ui, |ui| {
        changed = page(ui, gs, st, auto_copy, carrier, spansh, db, rt);
    });
    changed
}

#[allow(clippy::too_many_arguments)]
fn page(ui: &mut Ui, gs: &GameState, st: &mut NavUi, auto_copy: &mut bool, carrier: &mut CarrierKind, spansh: &Spansh, db: Option<&GalaxyDb>, rt: &tokio::runtime::Handle) -> bool {
    let mut changed = false;
    if st.reveal == Some(Reveal::Recovery) {
        ui.scroll_to_cursor(Some(egui::Align::TOP));
    }
    if st.recovery_write_failed {
        ui.horizontal_wrapped(|ui| {
            ui.colored_label(pal::warn(), "Itinerary change unsaved. Restart may restore older progress.");
            if ui.button("Retry itinerary save").clicked() { st.retry_recovery_write = true; }
        });
    }
    if let Some(message) = st.recovery_notice {
        ui.horizontal_wrapped(|ui| {
            ui.colored_label(pal::warn(), message);
            if st.can_retry_restore() && ui.button("Retry itinerary restore")
                .on_hover_text("Recheck the saved route against this commander, journal, ship and arrival history. No route request is sent.")
                .clicked() {
                st.retry_recovery_read = true;
                ui.ctx().request_repaint();
            }
            if ui.small_button("Dismiss").clicked() { st.recovery_notice = None; }
        });
    }
    if st.carrier_route_retired {
        ui.horizontal_wrapped(|ui| {
            ui.colored_label(pal::warn(), "Carrier changed. Plot again with the current carrier’s location and load.");
            if ui.small_button("Dismiss").clicked() { st.carrier_route_retired = false; }
        });
    }
    if st.ship_route_retired {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Ship, loadout or cargo changed. Check range and plot again.").color(pal::warn()));
            if ui.small_button("Dismiss").clicked() { st.ship_route_retired = false; }
        });
    }
    // Keep the active leg in sight while editing an alternative, before long forms and timers.
    if st.planner != Planner::InGame || ui.available_width() < 830.0 {
        let active = active_route(gs, st.planned.as_ref());
        if let Some(next) = active.first() {
            let leg = departure_pos(gs).zip(next.pos).map(|(a,b)| distance(a,b));
            fieldwork::leg(ui, departure(gs).unwrap_or("Unknown"), &next.system, leg);
            ui.add_space(6.0);
        }
    }
    // Each planner says what it's for, so the choice is made knowing the difference.
    let ship = gs.fleet.current().map(|s| s.type_name.clone()).filter(|n| !n.is_empty());
    let exact = if st.workshop.is_some() {"Workshop preview using acquired equipment before new engineering. Switching planners exits this preview.".to_string()} else {match &ship {
        Some(s) => format!("Every jump for your {s}: its FSD, fuel and cargo, where to scoop. Best for most trips."),
        None => "Every jump for your ship: its FSD, fuel and cargo, where to scoop. Best for most trips.".to_string(),
    }};
    let options = [
        Choice { value: Planner::InGame, icon: icon::NAVIGATION_ARROW, title: "In-game route", detail: "The route plotted in the game's galaxy map, or a tour you follow." },
        Choice { value: Planner::Exact, icon: icon::PATH, title: "Exact plotter", detail: &exact },
        Choice { value: Planner::Neutron, icon: icon::LIGHTNING, title: "Neutron", detail: "Long trips: hops between neutron stars to boost your jump range. Needs only the range; fuel isn't planned." },
        Choice { value: Planner::Carrier, icon: icon::ANCHOR, title: "Fleet carrier", detail: "Where your carrier is and a route to it, its jumps and tritium, the nearest carrier administration." },
    ];
    let min = if (570.0..(4.0 * 190.0 + 3.0 * GAP)).contains(&ui.available_width()) { 270.0 } else { 190.0 };
    if let Some(p) = widgets::choices(ui, st.planner, &options, min) {
        st.pick(p);
    }
    ui.add_space(6.0);
    if st.planner == Planner::InGame {
        exchange::show(ui, gs, st);
        support::panel(ui, gs, st);
    }
    // Scan tours live with the activity they serve; their routes come back here.
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        ui.label(RichText::new("Looking for something to scan? Plan a tour in").size(size::FOOTNOTE).color(pal::dim()));
        if ui.link(RichText::new("Exploration › Find valuable bodies").size(size::FOOTNOTE)).clicked() {
            st.goto = Some(Goto::Exploration);
        }
        ui.label(RichText::new("or").size(size::FOOTNOTE).color(pal::dim()));
        if ui.link(RichText::new("Exobiology › Find planets").size(size::FOOTNOTE)).clicked() {
            st.goto = Some(Goto::Exobiology);
        }
        ui.label(RichText::new("and it shows up here.").size(size::FOOTNOTE).color(pal::dim()));
    });
    ui.add_space(GAP);
    let now = Timestamp::now();
    if st.planner == Planner::Carrier {
        changed |= carrier_panel(ui, gs, st, carrier, spansh, db, rt);
        ui.add_space(GAP);
    }
    let picked = crate::pages::carrier::pick(gs, *carrier, now);
    if st.planner != Planner::InGame {
        if st.reveal == Some(Reveal::Destination) {
            ui.scroll_to_cursor(Some(egui::Align::TOP));
        }
        planner_form(ui, gs, st, picked, spansh, rt);
        ui.add_space(GAP);
    }
    // The carrier's countdown or cooldown while one runs, and its route's progress: for the carrier picked for the
    // planner, else the one a carrier route is for.
    let timed = if st.planner == Planner::Carrier { picked } else { st.planned.as_ref().and_then(|p| p.carrier()) };
    if let Some(kind) = timed.filter(|k| gs.carrier_of(*k).active(now)) {
        let running = gs.carrier_of(kind).jump_timer(now).is_some();
        let route = st.planned.as_ref().is_some_and(|p| p.follows_carrier(kind, gs.carrier_of(kind)) && !p.remaining().is_empty());
        if running || route {
            carrier_timer(ui, gs, kind, st);
            ui.add_space(GAP);
        }
    }
    ui.horizontal_wrapped(|ui| {
        let route = active_route(gs, st.planned.as_ref());
        changed |= next_system_clipboard(ui, auto_copy, route.first(), crate::launch::local_only());
        if st.planned.is_some() && widgets::button(ui, &format!("{} Back to the in-game route", icon::ARROW_U_UP_LEFT)).clicked() {
            st.set_planned(None);
        }
    });
    ui.add_space(GAP);
    let reveal = st.reveal.take();
    refill::show(ui, gs, st, db, reveal == Some(Reveal::Fuel));
    if let Some(route) = st.planned.as_mut() {
        sweep::panel(ui, gs, route);
        expedition::panel(ui, gs, route);
    }
    goals::panel(ui, gs, st);
    if reveal == Some(Reveal::Itinerary) {
        ui.scroll_to_cursor(Some(egui::Align::TOP));
    }
    route_view(ui, gs, st);
    changed
}

fn next_system_clipboard(ui: &mut Ui, preference: &mut bool, next: Option<&Waypoint>, isolated: bool) -> bool {
    if isolated {
        ui.label("Next-system clipboard actions are unavailable in local-only mode.");
        return false;
    }
    let changed = toggle(ui, preference, "Copy the next system to the clipboard after every jump").changed();
    if let Some(next) = next
        && widgets::button(ui, &format!("{} Copy {}", icon::COPY, next.system)).clicked()
    {
        ui.ctx().copy_text(next.system.clone());
    }
    changed
}

pub(super) fn copy_route_system(ui: &mut Ui, system: &str, color: egui::Color32) {
    let label = RichText::new(system).color(color);
    if crate::launch::local_only() {
        ui.label(label).on_hover_text("Clipboard copying is unavailable in local-only mode.");
    } else if ui.link(label).on_hover_text("Click to copy").clicked() {
        ui.ctx().copy_text(system.to_string());
    }
}

/// The ship planners' and the carrier planner's form: from, to, plot, and every setting in view.
fn planner_form(ui: &mut Ui, gs: &GameState, st: &mut NavUi, carrier: Option<CarrierKind>, spansh: &Spansh, rt: &tokio::runtime::Handle) {
    // A one-click route without the ship's loadout: the exact plotter can't plan it, the neutron planner can.
    if st.workshop.is_some() {
        ui.horizontal_wrapped(|ui|{
            ui.strong("Workshop route preview");
            ui.checkbox(&mut st.empty_hold,"Assume cargo unloaded");
            if ui.button("Return to active ship").clicked(){st.retire_pending_plot();st.exit_workshop();}
        });
        widgets::footnote(ui,"Check the acquisition system, full tank, scoop, permit and engineer access. Preview routes never replace your active route.");
    }
    let projection=st.workshop.as_ref().map(|o|st.travel_projection(gs,o));
    if let Some(result)=&projection {
        match result {Ok((_,_,label))=>ui.label(label),Err(reason)=>ui.colored_label(pal::bad(),reason)};
    }
    let loadout = st.exact_loadout(gs).is_some();
    if st.autoplot == Some(Planner::Exact) && st.planner == Planner::Exact && !loadout {
        let ship_to_carrier = st.ship_to_carrier;
        st.pick(Planner::Neutron);
        st.autoplot = Some(Planner::Neutron);
        st.ship_to_carrier = ship_to_carrier;
        st.fell_back = true;
    }
    let for_carrier = st.planner == Planner::Carrier;
    let ship = gs.fleet.current().map(|s| s.display_name());
    // The exact plotter keeps at most a full main tank in reserve.
    let tank = match &projection {
        Some(Ok((_,fuel,_)))=>*fuel,
        Some(Err(_))=>st.exact.reserve.max(1.),
        None=>gs.fleet.current().map(|s| s.fuel_main_capacity).filter(|t| *t > 0.0).unwrap_or(32.0),
    };
    let title = if for_carrier { "Plan the carrier's jumps" } else { "" };
    card(ui, title, |ui| {
        let mut submit = false;
        let mut cancel = false;
        // The simple surface: where from, where to, go.
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(10.0, 10.0);
            if for_carrier {
                field(ui, "From", &mut st.carrier_from, "Where your carrier is");
                ui.label(RichText::new(icon::ARROW_RIGHT).size(16.0).color(pal::dim()));
                field(ui, "To", &mut st.carrier_to, "Destination system");
            } else {
                field(ui, "From", &mut st.from, "Where you are");
                ui.label(RichText::new(icon::ARROW_RIGHT).size(16.0).color(pal::dim()));
                field(ui, "To", &mut st.to, "Destination system");
            }
            let request = (for_carrier || st.ship_to_carrier).then(|| {
                let (from, to) = route_endpoints(gs, st, carrier);
                let load = carrier.filter(|_| for_carrier).map(|kind| {
                    let c = gs.carrier_of(kind);
                    (c.fuel, c.space.cargo)
                });
                CarrierPlot { from, to, load }
            });
            if st.carrier_plot.is_some() && st.carrier_plot != request {
                st.retire_carrier_plot();
            }
            if st.carrier_plot.is_some() && st.job.tick_result()
                && let Some(Ok(route)) = &st.job.last
            {
                if route.remaining().is_empty() {
                    st.job.last = Some(Err("No carrier jumps returned. Check your endpoints and plot again.".into()));
                } else {
                    st.set_planned(Some(route.clone()));
                }
            }
            let busy = st.job.busy() && (request.is_none() || st.carrier_plot.is_some());
            let label = if busy { format!("{} Plotting…", icon::HOURGLASS) } else { "Plot route".to_string() };
            submit = ui.add_enabled_ui(!busy && (projection.is_none() || loadout), |ui| widgets::primary_button(ui, &label)).inner.clicked();
            if busy {
                ui.spinner();
                if request.is_none() {
                    cancel = widgets::button(ui, "Cancel plot").clicked();
                }
            }
        });
        // When to use this planner, and what it plans with.
        let hint = match st.planner {
            Planner::Exact if projection.is_some() => "Spansh receives the projected travel build only when you request a plot. Verify every stop before travel.".into(),
            Planner::Exact => match &ship {
                Some(n) if loadout => format!("Plans every jump for {n} from its loadout: FSD, mass, fuel and cargo, with scooping stops and neutron boosts. Very long trips can take Spansh a while: Neutron is quicker for those."),
                _ => "Plans every jump from your ship's loadout, which the game writes to its journal when you fly the ship; it hasn't yet. Until then, use Neutron.".into(),
            },
            Planner::Neutron => {
                let instead = if st.fell_back { "Your ship's loadout isn't in the journal yet, so this route was planned here instead of with the exact plotter. " } else { "" };
                format!("{instead}Routes through neutron stars, whose jets supercharge the FSD for a much longer jump: the fewest jumps on long trips. Waypoints are a few jumps apart; the game's galaxy map plots the jumps between them, and fuel is up to you.")
            }
            Planner::Carrier => match carrier {
                Some(k) => {
                    let c = gs.carrier_of(k);
                    let squadron = if k == CarrierKind::Squadron { " Planned as a squadron carrier: 60,000 t capacity and 15,000 t mass, Spansh's figures." } else { "" };
                    let when = if c.stats_updated.is_zero() { String::new() } else { format!(", as carrier management last showed them ({})", widgets::ago(c.stats_updated)) };
                    format!("Plans {}'s jumps with its tritium ({} t in the tank) and cargo ({} t){when}.{squadron}", crate::pages::carrier::carrier_name(k, c), c.fuel, c.space.cargo)
                }
                None => "No carrier of yours in the journal: Spansh works out the tritium an empty fleet carrier needs.".into(),
            },
            Planner::InGame => String::new(),
        };
        if !hint.is_empty() {
            ui.add_space(4.0);
            ui.add(egui::Label::new(RichText::new(hint).size(size::FOOTNOTE).color(pal::dim())).wrap());
        }
        // Everything the Spansh website offers, in view.
        match st.planner {
            Planner::Neutron => {
                ui.add_space(10.0);
                if let Some(note) = crate::tours::range_note(gs, st.range) { ui.small(note); }
                widgets::settings_bar(ui, |bar| {
                    bar.field("Jump range", "Starts at your ship's range. Spansh plans with 10 to 100 ly.", |ui| {
                        widgets::number(ui, &mut st.range, limits::RANGE_LY, Steps::By(1.0), 1, " ly");
                    });
                    bar.field("Efficiency", "How far the route may stray to reach a neutron star: lower takes more detours for fewer jumps, higher keeps it straighter.", |ui| {
                        let mut e = u32::from(st.efficiency);
                        widgets::whole(ui, &mut e, 1..=100, Steps::By(5.0), " %");
                        st.efficiency = e.clamp(1, 100) as u8;
                    });
                    bar.field("Neutron boost", "How far a neutron star's jet boosts the next jump: ×4 for most drives, ×6 for the Mk II Supercharge Optimised frame shift drive (Spansh's Overcharge Supercharge). Follows the drive of the ship you fly until you change it.", |ui| {
                        widgets::segmented(ui, &mut st.overcharge, &[(false, "Normal ×4"), (true, "Overcharge ×6")]);
                    });
                });
            }
            Planner::Exact => {
                ui.add_space(10.0);
                let o = &mut st.exact;
                widgets::settings_bar(ui, |bar| {
                    bar.field("Routing", "Spansh's routing strategy: Optimistic is usually fastest; Least fuel avoids scooping; Neutron-guided follows a neutron route.", |ui| {
                        egui::ComboBox::from_id_salt("exact-algo").selected_text(algorithm_label(o.algorithm)).show_ui(ui, |ui| {
                            for a in [GalaxyAlgorithm::Optimistic, GalaxyAlgorithm::Pessimistic, GalaxyAlgorithm::Guided, GalaxyAlgorithm::Fuel, GalaxyAlgorithm::FuelJumps] {
                                ui.selectable_value(&mut o.algorithm, a, algorithm_label(a));
                            }
                        });
                    });
                    bar.field("Neutron boosts", "Supercharge the FSD at neutron stars on the way.", |ui| widgets::switch(ui, &mut o.use_supercharge));
                    bar.field("FSD injections", "Use FSD injections (synthesis) for longer jumps.", |ui| widgets::switch(ui, &mut o.use_injections));
                    bar.field("Skip secondary stars", "Don't plan stops at a system's secondary stars, which can be far from where you arrive.", |ui| widgets::switch(ui, &mut o.exclude_secondary));
                    bar.field("Refuel at every scoopable", "Top up at every scoopable star, not only when the tank runs low.", |ui| widgets::switch(ui, &mut o.refuel_every_scoopable));
                    bar.field("Already supercharged", "Your FSD is supercharged now: you've just boosted at a neutron star.", |ui| widgets::switch(ui, &mut o.already_supercharged));
                    bar.field("Fuel reserve", "Fuel to keep in the tank, up to a full main tank.", |ui| {
                        widgets::number(ui, &mut o.reserve, 0.0..=tank, Steps::By(1.0), 1, " t");
                    });
                });
            }
            Planner::Carrier | Planner::InGame => {}
        }
        let auto = st.autoplot == Some(st.planner);
        let ship_request = (!for_carrier && !st.ship_to_carrier && (st.ship_plot.is_some() || submit || auto))
            .then(|| ship_plot(gs, st));
        st.sync_ship_plot(ship_request.as_ref());
        if cancel {
            st.retire_pending_plot();
            st.ship_plot = ship_request;
            st.ship_plot_cancelled = true;
        } else {
            if st.ship_plot.is_some() && st.job.tick_result()
                && let Some(Ok(route)) = &st.job.last
            {
                if route.remaining().is_empty() {
                    st.job.last = Some(Err("The plotter returned no waypoints. Check your endpoints and plot again.".into()));
                } else if st.workshop.is_none() {
                    st.activate_ship_route(route.clone(), gs);
                    st.job = Slot::default();
                    st.ship_plot = None;
                }
            }
            if !st.job.busy() && (submit || auto) {
                st.autoplot = None;
                st.ship_plot_cancelled = false;
                st.ship_plot = ship_request;
                st.carrier_plot = (for_carrier || st.ship_to_carrier).then(|| {
                    let (from, to) = route_endpoints(gs, st, carrier);
                    let load = carrier.filter(|_| for_carrier).map(|kind| {
                        let c = gs.carrier_of(kind);
                        (c.fuel, c.space.cargo)
                    });
                    CarrierPlot { from, to, load }
                });
                st.job = Slot::default();
                st.request_sequence = st.request_sequence.wrapping_add(1);
                if let Some(fut) = make_request(gs, st, carrier, spansh) {
                    st.route_revision = st.route_revision.wrapping_add(1);
                    st.job.run_async(ui.ctx(), rt, fut);
                } else {
                    let why = if st.planner == Planner::Exact && !loadout {
                        "The exact plotter needs your ship's loadout, which the game writes to its journal when you fly the ship. Until then, use Neutron."
                    } else {
                        "Enter a starting system and destination."
                    };
                    st.job.last = Some(Err(why.into()));
                }
            }
        }
        if st.workshop.is_some() && let Some(Ok(route))=&st.job.last {
            ui.strong(format!("Workshop preview · {}",route.summary));
            ui.collapsing("Review workshop jumps",|ui|{
                for w in &route.waypoints {
                    ui.label(format!("{}{}{} {}",w.system,if w.refuel{" · refuel"}else{""},if w.neutron{" · neutron boost"}else{""},w.note));
                }
            });
        }
        if st.ship_plot_cancelled {
            widgets::footnote(ui, "Plot cancelled. Select Plot route to start again.");
        }
        if (!for_carrier || st.carrier_plot.is_some())
            && let Some(Err(e)) = &st.job.last
        {
            ui.add_space(4.0);
            let error = ui.add(egui::Label::new(RichText::new(format!("{} {e}", icon::WARNING_CIRCLE)).color(pal::bad())).wrap());
            if st.reveal == Some(Reveal::Failure) {
                error.scroll_to_me(Some(egui::Align::Center));
            }
        }
        ui.add_space(6.0);
        ui.label(RichText::new("Route data © Spansh (spansh.co.uk)").size(size::CAPTION).color(pal::faint()));
    });
}

/// The fleet carrier planner's own cards: where the carrier is, with a route for the ship to it, and the nearest
/// Fleet Carrier Administration. Returns true when the carrier picked changed.
fn carrier_panel(ui: &mut Ui, gs: &GameState, st: &mut NavUi, carrier: &mut CarrierKind, spansh: &Spansh, db: Option<&GalaxyDb>, rt: &tokio::runtime::Handle) -> bool {
    let now = Timestamp::now();
    let mut changed = false;
    if gs.carriers(now).len() > 1 {
        changed |= crate::pages::carrier::carrier_switch(ui, gs, carrier, now);
        ui.add_space(GAP);
    }
    st.sync_carrier_selection(gs, *carrier, now);
    let kind = crate::pages::carrier::pick(gs, *carrier, now);
    let carrier_at = kind.map_or(departure(gs).unwrap_or_default(), |k| super::carrier::route_system(gs.carrier_of(k), now).unwrap_or_default());
    follow(&mut st.carrier_from, &mut st.auto_carrier_from, carrier_at);
    cards(ui, 2, 340.0, |col| {
        col.add(|ui| carrier_card(ui, gs, st, kind));
        col.add(|ui| admin_card(ui, gs, st, kind, spansh, db, rt));
    });
    changed
}

/// Where a system is, from the commander's own travels (the galaxy database is asked off the UI thread, by the
/// administration search, when this knows nothing).
fn system_pos(gs: &GameState, address: u64) -> Option<[f64; 3]> {
    gs.history.visited.get(&address).and_then(|v| v.pos).or_else(|| gs.exploration.systems.get(&address).and_then(|s| s.star_pos))
}

/// The carrier's card: where it is, how far from you, and a route for your ship to it.
fn carrier_card(ui: &mut Ui, gs: &GameState, st: &mut NavUi, kind: Option<CarrierKind>) {
    let Some(kind) = kind else {
        card_tinted(ui, icon::ANCHOR, "Your carrier", pal::indigo(), |ui| {
            ui.label(RichText::new("No fleet carrier in your journal").font(display(size::TITLE3)).color(pal::text()));
            note(ui, "Your carrier shows here once the game reports it: it does when you log in, and when you open the carrier management screen. The planner below still works without one: Spansh works out the tritium an empty carrier needs.");
        });
        return;
    };
    let c = gs.carrier_of(kind);
    let now = Timestamp::now();
    card_tinted(ui, icon::ANCHOR, kind.label(), pal::indigo(), |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(crate::pages::carrier::carrier_name(kind, c)).font(display(size::HEADLINE)).color(pal::text()));
            if !c.callsign.is_empty() && c.callsign != c.name {
                ui.label(RichText::new(&c.callsign).color(pal::dim()));
            }
        });
        let Some(sys) = c.system.clone() else {
            note(ui, "Where it is isn't in your journal yet: the game reports it when you log in, and after the carrier jumps.");
            return;
        };
        ui.horizontal(|ui| {
            ui.label(RichText::new(icon::MAP_PIN).size(20.0).color(pal::indigo()));
            if ui.link(RichText::new(&sys).font(display(size::TITLE)).color(pal::text())).on_hover_text("Click to copy").clicked() {
                ui.ctx().copy_text(sys.clone());
            }
        });
        let origin = departure(gs);
        let here = origin.is_some_and(|name| sys.eq_ignore_ascii_case(name)
            && c.system_address.is_none_or(|a| a == gs.location.system_address));
        let away = c.system_address.and_then(|a| system_pos(gs, a)).zip(departure_pos(gs)).map(|(a, b)| distance(a, b));
        let known = if c.located.is_zero() { String::new() } else { format!(" Last confirmed position, {}.", widgets::ago(c.located)) };
        let squadron = if kind == CarrierKind::Squadron { " Other members may have moved it since: its place updates when the game next reports it." } else { "" };
        let confirmed = super::carrier::route_system(c, now).is_some();
        let whereabouts = match (here, away) {
            _ if !confirmed => format!("Last confirmed system · {sys}. Waiting for a journal update.{squadron}"),
            _ if origin.is_none() => format!("Your current system is unverified.{known}{squadron}"),
            (true, _) => format!("You're in {sys} too.{known}{squadron}"),
            (false, Some(d)) => format!("{d:.1} ly from you (you're in {}).{known}{squadron}", gs.location.system),
            (false, None) => format!("You're in {}.{known}{squadron}", gs.location.system),
        };
        note(ui, &whereabouts);
        if let Some((line, colr)) = crate::pages::carrier::jump_timer_line(c, now) {
            ui.add(egui::Label::new(RichText::new(line).size(size::FOOTNOTE).color(colr)).wrap());
        }
        ui.add_space(8.0);
        // Scheduled to jump: going to where it will be may be the better trip.
        let leaving = c.pending_jump.as_ref().map(|p| p.system.clone()).filter(|s| !s.eq_ignore_ascii_case(&sys));
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
            if confirmed && origin.is_some() && !here
                && widgets::primary_button(ui, &format!("{} Route my ship here", icon::NAVIGATION_ARROW))
                    .on_hover_text(format!("Plots a route from {} to {sys} for your ship: every jump with the exact plotter, or with Neutron while your ship's loadout isn't known.", gs.location.system))
                    .clicked()
            {
                st.route_ship_to_carrier(&sys);
            }
            if origin.is_some() && let Some(next) = &leaving
                && widgets::button(ui, &format!("{} Route to {next}", icon::ARROW_FAT_RIGHT)).on_hover_text("Scheduled destination. Carrier arrival is unconfirmed.").clicked()
            {
                st.route_ship_to_carrier(next);
            }
            if widgets::button(ui, &format!("{} Copy", icon::COPY)).on_hover_text(format!("Copies {sys}, to paste into the galaxy map")).clicked() {
                ui.ctx().copy_text(sys.clone());
            }
        });
        // What the carrier planner below plans with.
        if !c.stats_updated.is_zero() {
            ui.add_space(14.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(28.0, 10.0);
                widgets::stat(ui, "Tritium in the tank", format!("{} t", c.fuel), pal::cyan());
                widgets::stat(ui, "Cargo", format!("{} t", c.space.cargo), pal::text());
                if c.jump_range_curr > 0.0 {
                    widgets::stat(ui, "Jump range now", format!("{:.0} ly", c.jump_range_curr), pal::text());
                }
            });
            ui.add_space(2.0);
            note(ui, &format!("From carrier management, {}.", widgets::ago(c.stats_updated)));
        }
    });
}

/// The nearest stations with Fleet Carrier Administration, near the carrier or near you, the nearest picked: a route
/// there for your ship or the carrier.
fn admin_card(ui: &mut Ui, gs: &GameState, st: &mut NavUi, kind: Option<CarrierKind>, spansh: &Spansh, db: Option<&GalaxyDb>, rt: &tokio::runtime::Handle) {
    let carrier = kind.map(|k| gs.carrier_of(k)).filter(|c| super::carrier::route_system(c, Timestamp::now()).is_some());
    card_tinted(ui, icon::BUILDINGS, ADMIN, pal::teal(), |ui| {
        if let Some(c) = carrier {
            let label = format!("Near {}", crate::pages::carrier::carrier_name(kind.unwrap_or_default(), c));
            widgets::segmented(ui, &mut st.admin.near, &[(Near::Carrier, label.as_str()), (Near::Me, "Near me")]);
            ui.add_space(6.0);
        }
        let (near, reference, place) = match (st.admin.near, carrier) {
            (Near::Carrier, Some(c)) => (Near::Carrier, c.system.clone().unwrap_or_default(), Place { pos: c.system_address.and_then(|a| system_pos(gs, a)), address: c.system_address }),
            _ => (Near::Me, departure(gs).unwrap_or_default().to_owned(), Place {
                pos: departure_pos(gs), address: departure(gs).and_then(|_| (gs.location.system_address != 0).then_some(gs.location.system_address)),
            }),
        };
        let key = (near, reference.clone(), place);
        if st.admin.key.as_ref() != Some(&key) {
            st.admin.job = Slot::default();
            st.admin.picked = None;
            st.admin.key = Some(key);
            if !reference.is_empty() {
                st.admin.job.run_async(ui.ctx(), rt, find_admin(spansh.clone(), reference.clone(), db.cloned(), place));
            }
        }
        if reference.is_empty() {
            note(ui, "Waiting for a journal location before searching nearby stations.");
            return;
        }
        st.admin.job.tick_result();
        if st.admin.job.busy() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(RichText::new(format!("Asking Spansh for the stations nearest {reference}…")).size(size::FOOTNOTE).color(pal::dim()));
            });
        }
        // After an error or a local answer, the search can be asked again.
        let retry = |ui: &mut Ui, st: &mut NavUi| {
            if !st.admin.job.busy() && widgets::button(ui, &format!("{} Try Spansh again", icon::ARROWS_CLOCKWISE)).clicked() {
                st.admin.key = None;
                ui.ctx().request_repaint();
            }
        };
        let list = match &st.admin.job.last {
            None => return,
            Some(Err(e)) => {
                ui.add(egui::Label::new(RichText::new(format!("{} {e}", icon::WARNING_CIRCLE)).color(pal::bad())).wrap());
                retry(ui, st);
                return;
            }
            Some(Ok(list)) => list.clone(),
        };
        if list.stations.is_empty() {
            note(ui, match &list.offline {
                Some(_) => "Spansh couldn't be reached, and the local database knows no station with this service: it learns it from the Spansh galaxy import (Market › Database & feed).",
                None => "Spansh lists no station with this service.",
            });
            if list.offline.is_some() {
                retry(ui, st);
            }
            return;
        }
        // The nearest is picked until another is clicked.
        let mut picked = st.admin.picked.clone().and_then(|(n, s)| list.stations.iter().position(|a| a.name == n && a.system == s)).unwrap_or(0);
        for (i, a) in list.stations.iter().enumerate() {
            if admin_row(ui, a, i == picked).clicked() {
                picked = i;
                st.admin.picked = Some((a.name.clone(), a.system.clone()));
            }
        }
        let a = &list.stations[picked];
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
            let here = a.system.eq_ignore_ascii_case(&gs.location.system);
            if departure(gs).is_some() && !here
                && widgets::primary_button(ui, &format!("{} Route my ship there", icon::NAVIGATION_ARROW))
                    .on_hover_text(format!("Plots a route to {} for your ship: every jump with the exact plotter, or with Neutron while your ship's loadout isn't known.", a.system))
                    .clicked()
            {
                st.route_ship_to_carrier(&a.system);
            }
            let carrier_there = carrier.is_some_and(|c| c.system.as_deref().is_some_and(|s| s.eq_ignore_ascii_case(&a.system)));
            if !carrier_there
                && widgets::button(ui, &format!("{} Plan the carrier's jumps there", icon::ANCHOR))
                    .on_hover_text(format!("Plots the carrier's jumps to {} with its tritium and cargo.", a.system))
                    .clicked()
            {
                st.route_carrier_to(&a.system);
            }
            if widgets::button(ui, &format!("{} Copy", icon::COPY)).on_hover_text(format!("Copies {}, to paste into the galaxy map", a.system)).clicked() {
                ui.ctx().copy_text(a.system.clone());
            }
        });
        ui.add_space(4.0);
        if list.offline.is_some() {
            retry(ui, st);
        }
        let source = match (&list.offline, list.total) {
            (Some(why), _) => format!(
                "Spansh couldn't be reached ({why}), so these come from the local database, which learns this service from the Spansh galaxy import: it may miss stations or be out of date."
            ),
            (None, Some(total)) => format!(
                "The {} nearest of the {} stations Spansh lists with this service, by straight-line distance from {reference}. Spansh learns station services from players' game data, so a recent change may not show yet.",
                list.stations.len(),
                nexus_data::names::group_digits(total as i64)
            ),
            (None, None) => String::new(),
        };
        note(ui, &source);
    });
}

/// One station of the administration list: name and system, distance on the right; the picked one highlighted.
fn admin_row(ui: &mut Ui, a: &AdminStation, picked: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 34.0), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        if picked {
            p.rect_filled(rect, egui::CornerRadius::same(8), pal::accent().gamma_multiply(0.14));
        } else if resp.hovered() {
            p.rect_filled(rect, egui::CornerRadius::same(8), egui::Color32::from_white_alpha(10));
        }
        let right = a.distance.map(|d| format!("{} ly", widgets::grouped(d, 1))).unwrap_or_default();
        let right = p.layout_no_wrap(right, egui::FontId::proportional(size::CALLOUT), pal::dim());
        let pad = if a.large_pad == Some(false) { " · no large pad" } else { "" };
        let kind = a.kind.as_deref().map(|k| format!(" · {k}")).unwrap_or_default();
        let mut job = egui::text::LayoutJob::default();
        job.append(&a.name, 0.0, egui::TextFormat::simple(display(size::CALLOUT), if picked { pal::accent_soft() } else { pal::text() }));
        job.append(&format!("  {}{kind}{pad}", a.system), 0.0, egui::TextFormat::simple(egui::FontId::proportional(size::FOOTNOTE), pal::dim()));
        job.wrap = egui::text::TextWrapping::truncate_at_width((rect.width() - right.size().x - 30.0).max(40.0));
        let left = p.layout_job(job);
        p.galley(egui::pos2(rect.left() + 10.0, rect.center().y - left.size().y / 2.0), left, pal::text());
        p.galley(egui::pos2(rect.right() - 10.0 - right.size().x, rect.center().y - right.size().y / 2.0), right, pal::dim());
    }
    resp
}

/// Where the list is measured from, for the local database: the system's position when the commander's own travels
/// know it, else its address to look it up by.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Place {
    pos: Option<[f64; 3]>,
    address: Option<u64>,
}

/// The nearest stations with Fleet Carrier Administration around the system in `key`: Spansh's station search, which
/// knows every station reported with the service; when Spansh can't be reached, the local database, which learns the
/// service from the Spansh galaxy import (a database fed only by journals and EDDN held no station with it, in
/// November 2026, though it held stations Spansh lists with it).
async fn find_admin(spansh: Spansh, reference: String, db: Option<GalaxyDb>, place: Place) -> Result<AdminList, String> {
    let q = ServiceQuery::named(ADMIN, reference.as_str()).include_carriers(false).size(ADMIN_LIST as u32);
    let why = match spansh.service_search(&q).await {
        Ok(r) => {
            let stations = r
                .results
                .iter()
                .map(|s| AdminStation { name: s.name.clone(), system: s.system_name.clone(), distance: s.distance, kind: s.station_type.clone(), large_pad: s.has_large_pad })
                .collect();
            return Ok(AdminList { stations, total: Some(r.count), offline: None });
        }
        Err(e) => e.to_string(),
    };
    let Some(db) = db else {
        return Err(format!("Spansh couldn't be reached ({why}), and the local database isn't open."));
    };
    // The position of the system the list is measured from, looked up here, off the UI thread, if need be.
    let origin = place.pos.or_else(|| place.address.filter(|&a| a != 0)
        .and_then(|a| db.system_by_id(a).ok().flatten())
        .filter(|s| s.name.eq_ignore_ascii_case(&reference))
        .and_then(|s| s.pos));
    let Some(origin) = origin else {
        return Err(format!("Spansh couldn't be reached ({why}), and the local database doesn't know where {reference} is."));
    };
    let q = StationQuery { origin, services: Services::CARRIER_ADMINISTRATION, limit: ADMIN_LIST, ..Default::default() };
    let hits = db.stations_near(&q).map_err(|e| format!("Spansh couldn't be reached ({why}), and the local database failed: {e}"))?;
    let stations = hits
        .into_iter()
        .map(|h| AdminStation { name: h.station.name, system: h.station.system, distance: Some(h.distance_ly), kind: h.station.station_type, large_pad: h.station.max_pad.map(|p| p == 'L') })
        .collect();
    Ok(AdminList { stations, total: None, offline: Some(why) })
}

fn carrier_leg_count(route: &[Waypoint]) -> Option<u32> {
    route.iter().try_fold(0u32, |sum, w| {
        if w.jumps == 0 { None } else { sum.checked_add(w.jumps) }
    }).filter(|n| *n > 0)
}

#[test]
fn carrier_eta_requires_every_jump_count() {
    let leg = |jumps| Waypoint { system: "Sol".into(), pos: None, star_class: None, jumps,
        neutron: false, refuel: false, scoopable: None, value: None, note: String::new() };
    assert_eq!(carrier_leg_count(&[leg(1), leg(0)]), None);
    assert_eq!(carrier_leg_count(&[leg(1), leg(2)]), Some(3));
}

/// The carrier's jump countdown or cooldown next to the fleet carrier planner; with a route for
/// that carrier active, also the next leg and a rough time to the destination.
fn carrier_timer(ui: &mut Ui, gs: &GameState, kind: CarrierKind, st: &NavUi) {
    let c = gs.carrier_of(kind);
    let route = st.planned.as_ref().filter(|p| p.follows_carrier(kind, c)).map(|p| p.remaining()).filter(|r| !r.is_empty());
    let title = format!("{} jump", kind.label());
    cards(ui, if route.is_some() { 2 } else { 1 }, 300.0, |col| {
        col.add(|ui| {
            card_tinted(ui, icon::TIMER, &title, pal::accent(), |ui| crate::pages::carrier::jump_timer(ui, kind, c));
        });
        let Some(route) = route else { return };
        col.add(|ui| {
            card_tinted(ui, icon::PATH, "Carrier route", pal::blue(), |ui| {
                let next = &route[0];
                let mismatch = c.pending_jump.as_ref().is_some_and(|p| !p.system.eq_ignore_ascii_case(&next.system));
                if mismatch {
                    ui.label("ETA unavailable while the scheduled jump differs from this route.");
                } else if let Some(jumps) = carrier_leg_count(route) {
                    let eta = c.route_estimate(Timestamp::now(), &next.system, jumps);
                    let eta_label = if eta == 0 { "Awaiting arrival confirmation".into() } else { format!("ETA ≈ {}", widgets::duration(eta)) };
                    ui.label(RichText::new(eta_label).font(display(size::TITLE)).color(pal::text())).on_hover_text(
                        "An estimate, and a minimum: the countdown or cooldown running now, then a 15-minute countdown for each jump and a 5-minute cooldown between jumps (Frontier's figures). Busy servers set later departures and each jump takes a little time, so the trip usually takes longer.",
                    );
                    ui.add(egui::Label::new(RichText::new(format!("to {} · {jumps} {} left", route.last().map(|w| w.system.as_str()).unwrap_or("?"), if jumps == 1 { "jump" } else { "jumps" })).size(size::FOOTNOTE).color(pal::dim())).wrap());
                } else {
                    ui.label("ETA unavailable · incomplete jump counts");
                    ui.label(format!("Destination · {}", route.last().unwrap().system));
                }
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("Next leg").color(pal::dim()));
                    copy_route_system(ui, &next.system, pal::accent());
                });
                if let Some(p) = c.pending_jump.as_ref().filter(|p| !p.system.eq_ignore_ascii_case(&next.system)) {
                    ui.add(egui::Label::new(RichText::new(format!("{} The scheduled jump goes to {}, not the route's next stop.", icon::WARNING, p.system)).size(size::FOOTNOTE).color(pal::warn())).wrap());
                }
            });
        });
    });
}

/// A labelled text field: small caption above a rounded field.
fn field(ui: &mut Ui, label: &str, text: &mut String, hint: &str) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 3.0;
        ui.label(RichText::new(label).size(size::FOOTNOTE).color(pal::dim()));
        ui.add(egui::TextEdit::singleline(text).hint_text(hint).desired_width(230.0).margin(egui::Margin::symmetric(10, 6)));
    });
}

/// "1 jump", "3 jumps".
fn count(n: u64, word: &str) -> String {
    if n == 1 { format!("1 {word}") } else { format!("{n} {word}s") }
}

/// A neutron route in a line ("12 waypoints · 40 jumps · 9 neutron boosts"), with the boost it was planned with when
/// that isn't the usual ×4.
pub(crate) fn neutron_summary(waypoints: usize, jumps: u32, neutrons: usize, boost: u8) -> String {
    let at = if boost == 4 { String::new() } else { format!(" at ×{boost}") };
    format!("{} · {} · {}{at}", count(waypoints as u64, "waypoint"), count(u64::from(jumps), "jump"), count(neutrons as u64, "neutron boost"))
}

/// Secondary text in a card.
fn note(ui: &mut Ui, text: &str) {
    ui.add(egui::Label::new(RichText::new(text).size(size::FOOTNOTE).color(pal::dim())).wrap());
}

type PlanFuture = std::pin::Pin<Box<dyn std::future::Future<Output = Result<PlannedRoute, String>> + Send>>;

// Revalidate auto-filled fields even before the planner renders again.
fn route_endpoints(gs: &GameState, st: &NavUi, carrier: Option<CarrierKind>) -> (String, String) {
    let (from, to, start) = match st.planner {
        Planner::Carrier => (&st.carrier_from, &st.carrier_to, carrier.map_or_else(|| departure(gs).unwrap_or_default().to_owned(), |k| super::carrier::route_system(gs.carrier_of(k), Timestamp::now()).unwrap_or_default().to_owned())),
        _ => (&st.from, &st.to, departure(gs).unwrap_or_default().to_owned()),
    };
    let auto = if st.planner == Planner::Carrier { &st.auto_carrier_from } else { &st.auto_from };
    let from = match from.trim() {
        _ if from == auto => start,
        "" => start,
        f => f.to_string(),
    };
    (from, to.trim().to_string())
}

fn ship_plot(gs: &GameState, st: &NavUi) -> ShipPlot {
    let (from, to) = route_endpoints(gs, st, None);
    let inputs = if st.planner == Planner::Exact {
        ShipPlotInputs::Exact {
            ship: gs.fleet.current_ship_id.filter(|_|st.workshop.is_none()),
            loadout: st.exact_loadout(gs),
            cargo: st.cargo(gs),
            options: st.exact,
        }
    } else {
        ShipPlotInputs::Neutron { range: st.range, efficiency: st.efficiency, overcharge: st.overcharge }
    };
    ShipPlot { from, to, inputs }
}

/// `carrier` is the carrier the fleet carrier planner plans for, if the commander has one.
fn make_request(gs: &GameState, st: &NavUi, carrier: Option<CarrierKind>, spansh: &Spansh) -> Option<PlanFuture> {
    let sp = spansh.clone();
    let (from, to) = route_endpoints(gs, st, carrier);
    if from.is_empty() || to.is_empty() {
        return None;
    }
    match st.planner {
        Planner::InGame => None,
        Planner::Neutron => {
            let boost = neutron_boost(st.overcharge);
            let req = NeutronRouteRequest::new(from, to, st.range.clamp(*limits::RANGE_LY.start(), *limits::RANGE_LY.end())).efficiency(st.efficiency).supercharge_multiplier(boost);
            Some(Box::pin(async move {
                let p = sp.neutron_route(&req).await.map_err(|e| e.to_string())?;
                let wps: Vec<Waypoint> = p.route.waypoints().iter().map(from_spansh).collect();
                let summary = neutron_summary(wps.len(), p.route.total_jumps(), p.route.neutron_count(), boost);
                Ok(PlannedRoute::new("Neutron", summary, p.web_url, wps))
            }))
        }
        Planner::Exact => {
            let json = st.exact_loadout(gs)?;
            let cargo = st.cargo(gs);
            let o = st.exact;
            Some(Box::pin(async move {
                let profile = ShipProfile::from_loadout_json(&json).map_err(|e| format!("Ship profile: {e:?}"))?;
                let req = GalaxyRouteRequest::new(from.as_str(), to.as_str(), &profile)
                    .cargo(cargo)
                    .algorithm(o.algorithm)
                    .use_supercharge(o.use_supercharge)
                    .use_injections(o.use_injections, false)
                    .exclude_secondary(o.exclude_secondary)
                    .refuel_every_scoopable(o.refuel_every_scoopable)
                    .already_supercharged(o.already_supercharged)
                    .reserve(o.reserve);
                let p = sp.galaxy_route(&req).await.map_err(|e| e.to_string())?;
                let wps: Vec<Waypoint> = p.route.waypoints().iter().map(from_spansh).collect();
                let summary = format!(
                    "{} · {:.0} ly · {} · {} · {:.1} t fuel",
                    count(p.route.jump_count() as u64, "jump"),
                    p.route.distance(),
                    count(p.route.refuel_stops() as u64, "refuel"),
                    count(p.route.neutron_boosts() as u64, "neutron boost"),
                    p.route.fuel_used()
                );
                Ok(PlannedRoute::new("Exact", summary, p.web_url, wps))
            }))
        }
        Planner::Carrier => {
            // With the picked carrier's tritium and cargo; without a carrier, Spansh works out the tritium needed.
            let req = match carrier {
                Some(k) => {
                    let c = gs.carrier_of(k);
                    let req = if k == CarrierKind::Squadron { CarrierRouteRequest::squadron(from.as_str(), [to.as_str()]) } else { CarrierRouteRequest::new(from.as_str(), [to.as_str()]) };
                    req.capacity_used(c.space.cargo.max(0) as u32).fuel_loaded(c.fuel.max(0) as u32, 0)
                }
                None => CarrierRouteRequest::new(from.as_str(), [to.as_str()]),
            };
            let kind = if carrier == Some(CarrierKind::Squadron) { "Squadron carrier" } else { "Carrier" };
            let tracked = carrier.map(|k| gs.carrier_of(k));
            let progress = tracked.and_then(|c| c.id.map(|id| (id, c.located)));
            let last_confirmed_system = tracked.and_then(|c| c.system.clone()).unwrap_or_default();
            Some(Box::pin(async move {
                let p = sp.carrier_route(&req).await.map_err(|e| e.to_string())?;
                let mut waypoints = p.route.waypoints().into_iter().peekable();
                // Spansh can include the starting point as a zero-jump row.
                if waypoints.peek().is_some_and(|w| w.jumps == 0 && w.system.eq_ignore_ascii_case(&from)) {
                    waypoints.next();
                }
                let wps: Vec<Waypoint> = waypoints.map(|w| from_spansh(&w)).collect();
                let summary = format!("{} · {:.0} ly · {} t tritium", count(p.route.jump_count() as u64, "carrier jump"), p.route.distance(), p.route.tritium_used());
                let mut route = PlannedRoute::new(kind, summary, p.web_url, wps);
                route.carrier_progress = progress;
                route.at = last_confirmed_system;
                Ok(route)
            }))
        }
    }
}

fn route_view(ui: &mut Ui, gs: &GameState, st: &NavUi) {
    let route = active_route(gs, st.planned.as_ref());
    if let Some(p) = &st.planned {
        ui.horizontal_wrapped(|ui| {
            badge(ui, p.kind, pal::cyan());
            ui.label(RichText::new(&p.summary).font(display(size::HEADLINE)));
            if !p.web_url.is_empty() {
                ui.hyperlink_to(format!("{} Open on Spansh", icon::ARROW_SQUARE_OUT), &p.web_url);
            }
        });
        ui.add_space(8.0);
        if p.skipped() > 0 {
            ui.collapsing(format!("{} passed · review stops", p.skipped()), |ui| {
                for (index, stop) in p.waypoints.iter().take(p.done).enumerate() {
                    if !p.visited(index) {
                        let status = if p.optional(index) { "Optional" } else if p.required_stops() { "Still required" } else { "Skipped" };
                        ui.label(format!("Stop {} · {} · {status}", index + 1, stop.system));
                    }
                }
                note(ui, "Check the objective separately. Passing a stop does not confirm the required activity.");
            });
        }
        if p.complete() {
            if route.is_empty() {
                empty(ui, icon::FLAG_CHECKERED, p.end_label(), "Plot another route in the galaxy map or choose a planner above.");
                return;
            }
            ui.add(egui::Label::new(RichText::new(format!("{} {}. Showing the route plotted in the game.", icon::FLAG_CHECKERED, p.end_label())).size(size::FOOTNOTE).color(pal::dim())).wrap());
            ui.add_space(8.0);
        }
    } else if !route.is_empty() {
        // Where an in-game route comes from.
        ui.horizontal_wrapped(|ui| {
            badge(ui, "In-game", pal::cyan());
            ui.label(RichText::new("The route plotted in the game's galaxy map").font(display(size::HEADLINE)));
        });
        ui.add(egui::Label::new(RichText::new("It follows the game: plot or clear a route there and this changes with it.").size(size::FOOTNOTE).color(pal::dim())).wrap());
        ui.add_space(8.0);
    }
    if route.is_empty() {
        let (title, destination, hint) = if gs.route_pending_at.is_some() {
            ("Awaiting route file", "Unverified",
             "The journal announced a new route. Check NavRoute.json or replot in the galaxy map if the stops do not appear.")
        } else {
            ("No route plotted", "Not set", "No remaining stops are available. Plot a route in the galaxy map or choose a planner above.")
        };
        fieldwork::panel(ui, |ui| {
            fieldwork::heading(ui, title, crate::presentation::Evidence {
                source: "In-game route".into(), observed_at: gs.route_pending_at.or(gs.route_clear_at),
            });
            let current = departure(gs).unwrap_or("Unknown");
            fieldwork::facts(ui, &[("Current system", current.to_owned(), pal::text()), ("Destination", destination.into(), pal::dim())]);
            widgets::footnote(ui, hint);
        });
        return;
    }
    let mut prev = departure_pos(gs);
    let mut total = 0.0;
    let mut legs = Vec::with_capacity(route.len());
    for w in &route {
        let leg = prev.zip(w.pos).map(|(a, b)| distance(a, b));
        total += leg.unwrap_or_default();
        legs.push(leg);
        prev = w.pos;
    }
    let fuel = fuel_evidence(&route);
    let neutrons = route.iter().filter(|w| w.neutron).count();
    let summary = if legs.iter().all(Option::is_some) {
        format!("{total:.0} ly")
    } else if legs.iter().any(Option::is_some) {
        format!("{total:.0} ly in known legs · Total distance unknown")
    } else {
        "Distance unknown".to_string()
    };
    let next = &route[0];
    let destination = &route[route.len() - 1].system;
    let progress = st.planned.as_ref().filter(|p| !p.complete());
    let origin = departure(gs).unwrap_or("Unknown");
    let brief = |ui: &mut Ui| {
        fieldwork::panel(ui, |ui| {
            fieldwork::heading(ui, "Next leg", crate::presentation::Evidence {
                source: progress.map_or("In-game", |p| p.kind).into(), observed_at: None,
            });
            fieldwork::leg(ui, origin, &next.system, legs[0]);
            if let Some(kind) = progress.and_then(|p| p.carrier()) {
                ui.label(format!("Carrier position · {}", gs.carrier_of(kind).system.as_deref().unwrap_or("Unknown")));
                widgets::footnote(ui, "First distance measured from your ship.");
            }
            if let Some(p) = progress {
                ui.label(format!("{} / {} waypoints reached", p.visited.len(), p.waypoints.len()));
                widgets::bar(ui, p.visited.len() as f32 / p.waypoints.len().max(1) as f32, pal::accent(), 6.0, None);
            }
            ui.separator();
            fieldwork::facts(ui, &[
                ("Destination", destination.clone(), pal::text()),
                ("Remaining", summary, pal::text()),
            ]);
            ui.label(format!("{} · {}", count(route.len() as u64, "waypoint"), crate::tours::jump_label(&route)));
            ui.separator();
            ui.label(RichText::new("Fuel stars").font(display(size::HEADLINE)));
            if fuel.unknown > 0 && fuel.scoopable == 0 {
                ui.label("Scoopable stars unconfirmed");
            } else {
                ui.label(format!("{} confirmed scoopable", fuel.scoopable));
            }
            widgets::footnote(ui, &format!("{} confirmed non-scoopable · {} unknown", fuel.non_scoopable, fuel.unknown));
            if fuel.unknown > 0 {
                ui.colored_label(pal::warn(), "Fuel evidence is incomplete");
            }
            let worst = fuel.longest_non_scoopable;
            if worst >= 3 {
                ui.colored_label(pal::warn(), format!("{} {worst} confirmed non-scoopable in a row", icon::WARNING));
            }
            ui.label(format!("Neutron stars · {neutrons} on route"));
        });
    };
    let itinerary = |ui: &mut Ui| {
        // Keep chronological order. The marker is ordinal, never a distance scale.
        let cols = fieldwork::Columns::new(ui, &[("#", 38.0), ("System", 145.0), ("Star", 132.0),
            ("Fuel", 110.0), ("Jumps", 56.0), ("Distance", 82.0), ("Notes", 104.0)]);
        cols.header(ui, |ui, _, text| th(ui, text));
        fieldwork::rows(ui, "itinerary", route.len(), if cols.compact { 110.0 } else { 42.0 }, |ui, i| {
            let w = &route[i];
            let start = ui.cursor().top();
            let mut marker = None;
            ui.push_id(("stop", i, &w.system), |ui| {
                cols.row(ui, |ui, column| match column {
                    0 => {
                        let current = i == 0;
                        let color = if current { pal::accent() } else { pal::dim() };
                        let dot = if current { icon::NAVIGATION_ARROW } else if i+1 == route.len() { icon::FLAG_CHECKERED } else { icon::CIRCLE };
                        marker = Some(ui.colored_label(color, format!("{dot} {}", i+1)).rect);
                    }
                    1 => copy_route_system(ui, &w.system, if i == 0 { pal::accent() } else { pal::text() }),
                    2 => {
                        if let Some(c) = &w.star_class {
                            let col = if is_scoopable(c) { pal::good() } else if matches!(c.as_str(), "N" | "H") || c.starts_with('D') { pal::warn() } else { pal::dim() };
                            ui.colored_label(col, star_description(c));
                        } else {
                            ui.colored_label(pal::dim(), "Class unknown");
                        }
                        if w.neutron { badge(ui, "neutron", pal::cyan()); }
                        if w.refuel { badge(ui, "refuel", pal::good()); }
                    }
                    3 => {
                        let (text, color) = match w.scoopable {
                            Some(true) => ("Scoopable", pal::good()),
                            Some(false) => ("Non-scoopable", pal::dim()),
                            None => ("Fuel unknown", pal::warn()),
                        };
                        ui.colored_label(color, text);
                    }
                    4 => { ui.label(if w.jumps == 0 { "—".into() } else { w.jumps.to_string() }); }
                    5 => { ui.label(legs[i].map_or_else(|| "Unknown".into(), |d| format!("{d:.1} ly"))); }
                    _ => {
                        if let Some(v) = w.value.filter(|v| *v > 0) {
                            ui.colored_label(pal::gold(), short_credits(v as i64));
                        }
                        if !w.note.is_empty() {
                            widgets::footnote(ui, &w.note);
                        }
                    }
                });
            });
            ui.add_space(10.0);
            if !cols.compact && let Some(r) = marker && i + 1 < route.len() {
                ui.painter().vline(r.left()+7.0, r.bottom()+1.0..=ui.cursor().top().max(start+20.0), egui::Stroke::new(1.5, pal::control()));
            }
        });
    };
    if let Some(width) = fieldwork::inspector(ui.available_width(), 820.0) {
        widgets::split_min(ui, 1.0, 820.0, width, itinerary, brief);
    } else {
        brief(ui);
        ui.add_space(GAP);
        itinerary(ui);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changed_flight_inputs_retire_only_the_bound_ship_plan() {
        let mut gs = GameState::default();
        gs.fleet.current_ship_id = Some(1);
        gs.fleet.ships.insert(1, nexus_model::fleet::Ship::new(1, "adder"));
        let mut nav = NavUi::default();
        nav.sync_flight(&gs);
        nav.to = "Achenar".into();
        let route = |kind| PlannedRoute::new(kind, String::new(), String::new(), vec![]);
        nav.activate_ship_route(route("Exact"), &gs);
        gs.fleet.fuel_main = 8.;
        gs.fleet.current_mut().unwrap().loadout_ts = Timestamp(99);
        nav.sync_flight(&gs);
        assert!(nav.planned.is_some());
        gs.inventory.cargo.adjust("gold", None, 4, None);
        nav.sync_flight(&gs);
        assert!(nav.planned.is_none() && nav.ship_route_retired);
        assert_eq!(nav.to, "Achenar");
        assert!(nav.autoplot.is_none());
        nav.activate_ship_route(route("Neutron"), &gs);
        gs.fleet.current_mut().unwrap().max_jump_range = 19.;
        nav.sync_flight(&gs);
        assert!(nav.planned.is_none());
        nav.activate_ship_route(route("Exact"), &gs);
        nav.set_planned(Some(route("Tour")));
        gs.fleet.current_mut().unwrap().unladen_mass = 12.;
        nav.sync_flight(&gs);
        assert_eq!(nav.planned.unwrap().kind, "Tour");
    }

    #[test]
    fn ship_switch_retires_active_and_pending_ship_routes_only() {
        let mut nav = NavUi::default();
        nav.sync_ship(Some(1));
        nav.to = "Achenar".into();
        for kind in ["Exact", "Neutron", "Carrier", "Squadron carrier", "Tour"] {
            nav.set_planned(Some(PlannedRoute::new(kind, String::new(), String::new(), vec![])));
            nav.sync_ship(Some(1));
            assert!(nav.planned.is_some());
            nav.ship_plot = Some(ship_plot(&GameState::default(), &nav));
            nav.sync_ship(Some(2));
            assert!(nav.ship_plot.is_none() && nav.ship_route_retired);
            assert_eq!(nav.planned.is_none(), matches!(kind, "Exact" | "Neutron"));
            assert_eq!(nav.to, "Achenar");
            nav.sync_ship(Some(1));
        }
        nav.route_ship_to_carrier("Sol");
        nav.sync_ship(None);
        assert!(nav.autoplot.is_none() && !nav.ship_to_carrier);
    }

    #[test]
    fn watch_review_keeps_failed_plot_and_destination_preparation_replaces_focus() {
        let mut nav = NavUi::default();
        nav.job.last = Some(Err("failed".into()));
        nav.reveal = Some(Reveal::Failure);
        assert!(nav.failed_request().is_some());
        nav.prepare_destination("Sol");
        assert_eq!(nav.reveal, Some(Reveal::Destination));
        assert!(nav.failed_request().is_none() && nav.autoplot.is_none());
        assert_eq!(nav.to, "Sol");
    }

    #[test]
    fn phase01dd_ship_plot_options_and_endpoints_retire_pending_results() {
        let gs = GameState::default();
        let mut nav = NavUi { planner: Planner::Neutron, from: "Sol".into(), to: "Achenar".into(), ..Default::default() };
        let rt = tokio::runtime::Builder::new_current_thread().build().unwrap();
        let ctx = egui::Context::default();
        nav.ship_plot = Some(ship_plot(&gs, &nav));
        nav.job.run_async(&ctx, rt.handle(), std::future::pending());
        nav.range = 20.0;
        nav.sync_ship_plot(Some(&ship_plot(&gs, &nav)));
        assert!(!nav.job.busy() && nav.ship_plot.is_none());

        nav.ship_plot = Some(ship_plot(&gs, &nav));
        nav.job.last = Some(Err("old plot failed".into()));
        nav.to = "Shinrarta Dezhra".into();
        nav.sync_ship_plot(Some(&ship_plot(&gs, &nav)));
        assert!(nav.job.last.is_none() && nav.ship_plot.is_none());
    }

    #[test]
    fn phase01dd_clipboard_controls_preserve_the_ordinary_preference() {
        let ctx = egui::Context::default();
        crate::theme::install(&ctx);
        ctx.enable_accesskit();
        let next = Waypoint {
            system: "Sol".into(), pos: None, star_class: None, jumps: 1, neutron: false,
            refuel: false, scoopable: None, value: None, note: String::new(),
        };
        for saved in [false, true] {
            let mut preference = saved;
            let mut isolated = ctx.run_ui(egui::RawInput::default(), |ui| {
                assert!(!next_system_clipboard(ui, &mut preference, Some(&next), true));
            });
            isolated.textures_delta.clear();
            let nodes = isolated.platform_output.accesskit_update.unwrap().nodes;
            assert!(nodes.iter().any(|(_, n)| n.label().or_else(|| n.value()).is_some_and(|s| s.contains("unavailable in local-only mode"))));
            assert!(!nodes.iter().any(|(_, n)| n.label().is_some_and(|s| s.contains("Copy Sol"))));
            assert!(isolated.platform_output.commands.is_empty());
            assert_eq!(preference, saved);

            let mut ordinary = ctx.run_ui(egui::RawInput::default(), |ui| {
                assert!(!next_system_clipboard(ui, &mut preference, Some(&next), false));
            });
            ordinary.textures_delta.clear();
            let nodes = ordinary.platform_output.accesskit_update.unwrap().nodes;
            assert!(nodes.iter().any(|(_, n)| n.label().is_some_and(|s| s.contains("Copy Sol"))));
            assert_eq!(preference, saved);
        }
    }

    #[test]
    fn a_field_follows_until_something_else_is_typed() {
        let (mut field, mut last) = (String::new(), String::new());
        follow(&mut field, &mut last, "Leesti");
        assert_eq!(field, "Leesti", "filled in at first");
        follow(&mut field, &mut last, "Uszaa");
        assert_eq!(field, "Uszaa", "follows the jump");
        field = "Sol".into();
        follow(&mut field, &mut last, "Orrere");
        assert_eq!(field, "Sol", "typed: kept");
        field.clear();
        follow(&mut field, &mut last, "Orrere");
        assert_eq!(field, "", "emptied while typing: not filled in again under the cursor");
    }

    #[test]
    fn retained_departure_cannot_drive_automatic_plots_or_distances() {
        let mut gs = GameState::default();
        gs.location.system = "Old".into();
        gs.location.star_pos = Some([0.; 3]);
        gs.location.last_arrival = Timestamp(10);
        gs.session.start = Timestamp(20);
        gs.journal_login_in_session = true;
        let mut st = NavUi::default();
        follow(&mut st.from, &mut st.auto_from, "Old");
        st.route_ship_to("New");
        assert_eq!(route_endpoints(&gs, &st, None), (String::new(), "New".into()));
        assert!(departure_pos(&gs).is_none());
        gs.journal_arrival_in_session = true;
        assert!(departure(&gs).is_none());
        gs.location.last_arrival = Timestamp(21);
        assert_eq!(departure_pos(&gs), Some([0.; 3]));
        assert_eq!(route_endpoints(&gs, &st, None).0, "Old");
        gs.location.hyperspace = true;
        assert!(route_endpoints(&gs, &st, None).0.is_empty());
        st.from = "Manual".into();
        assert_eq!(route_endpoints(&gs, &st, None).0, "Manual");
        assert!(departure_pos(&gs).is_none());
    }

    #[test]
    fn a_one_click_route_starts_where_you_are() {
        let mut st = NavUi::default();
        follow(&mut st.from, &mut st.auto_from, "Leesti");
        st.from = "Sol".into();
        st.route_ship_to("Orrere");
        assert_eq!((st.planner, st.from.as_str(), st.to.as_str(), st.autoplot), (Planner::Exact, "Leesti", "Orrere", Some(Planner::Exact)));
        let revision = st.route_revision;
        st.prepare_destination("Sol");
        assert_eq!(st.autoplot, None);
        assert_ne!(st.route_revision, revision);
        assert_eq!(st.to, "Sol");
        st.route_ship_to("Orrere");
        follow(&mut st.carrier_from, &mut st.auto_carrier_from, "Orrere");
        st.route_carrier_to("Kruger 60");
        assert_eq!((st.planner, st.carrier_from.as_str(), st.carrier_to.as_str(), st.autoplot), (Planner::Carrier, "Orrere", "Kruger 60", Some(Planner::Carrier)));
        assert_eq!(st.to, "Orrere", "the ship's destination is its own");
        // Waiting for a plot still running, then another planner is picked: the one-click route is dropped.
        st.pick(Planner::Neutron);
        assert_eq!(st.autoplot, None);
        st.pick(Planner::Neutron);
        assert_eq!(st.planner, Planner::Neutron);
    }

    #[test]
    fn carrier_routes_advance_only_on_matching_verified_journal_movement() {
        use nexus_journal::{EventCtx, raw::parse_event_lenient};
        use nexus_model::{Alerts, carrier::JumpTimer};

        let mut gs = GameState::default();
        let replay = |gs: &mut GameState, offset: i64, mut event: serde_json::Value| {
            let ts = Timestamp(1_800_000_000 + offset);
            event["timestamp"] = ts.to_iso().into();
            let name = event["event"].as_str().unwrap();
            let line = event.to_string();
            let parsed = parse_event_lenient(name, &line).unwrap();
            gs.apply(&EventCtx { ts, name, line: &line, live: false }, &parsed, &mut Alerts::disabled());
            ts
        };
        let location = |kind, id, system, address| serde_json::json!({
            "event": "CarrierLocation", "CarrierType": kind, "CarrierID": id,
            "StarSystem": system, "SystemAddress": address,
        });
        let request = |kind, id, system, address| serde_json::json!({
            "event": "CarrierJumpRequest", "CarrierType": kind, "CarrierID": id,
            "SystemName": system, "SystemAddress": address,
            "DepartureTime": Timestamp(1_800_000_020).to_iso(),
        });
        let route = |kind, id, seen| {
            let waypoint = |system: &str| Waypoint {
                system: system.into(), pos: None, star_class: None, jumps: 1,
                neutron: false, refuel: false, scoopable: None, value: None, note: String::new(),
            };
            let mut planned = PlannedRoute::new(kind, String::new(), String::new(), vec![waypoint("Beta"), waypoint("Gamma")]);
            planned.carrier_progress = Some((id, seen));
            planned
        };

        gs.carrier.id = Some(1);
        gs.squadron_carrier.id = Some(2);
        let seen = replay(&mut gs, 1, location("FleetCarrier", 1, "Alpha", 100));
        replay(&mut gs, 2, location("SquadronCarrier", 2, "Alpha", 100));
        let mut personal = route("Carrier", 1, seen);
        let mut squadron = route("Squadron carrier", 2, seen);
        replay(&mut gs, 3, request("FleetCarrier", 1, "Beta", 200));
        replay(&mut gs, 4, serde_json::json!({
            "event": "CarrierJumpCancelled", "CarrierType": "FleetCarrier", "CarrierID": 1,
        }));
        assert!(gs.carrier.pending_jump.is_none());
        let rescheduled = replay(&mut gs, 5, request("FleetCarrier", 1, "Beta", 200));
        assert!(matches!(gs.carrier.jump_timer(rescheduled), Some(JumpTimer::Countdown { .. })));
        let elapsed = replay(&mut gs, 21, location("FleetCarrier", 3, "Beta", 200));
        assert!(matches!(gs.carrier.jump_timer(elapsed), Some(JumpTimer::AwaitingConfirmation { .. })));
        assert_eq!(gs.carrier.system.as_deref(), Some("Alpha"));
        personal.advance_for(&gs);
        assert_eq!(personal.remaining().len(), 2);

        for _ in 0..2 {
            replay(&mut gs, 22, location("FleetCarrier", 1, "Beta", 200));
            personal.advance_for(&gs);
            squadron.advance_for(&gs);
        }
        assert_eq!(gs.carrier.jumps.len(), 1);
        assert_eq!(personal.remaining()[0].system, "Gamma");
        assert_eq!(squadron.remaining().len(), 2);

        replay(&mut gs, 23, request("SquadronCarrier", 2, "Beta", 200));
        replay(&mut gs, 24, location("SquadronCarrier", 2, "Beta", 200));
        squadron.advance_for(&gs);
        assert_eq!(gs.squadron_carrier.jumps.len(), 1);
        assert_eq!(squadron.remaining()[0].system, "Gamma");

        let mut nav = NavUi::default();
        nav.set_planned(Some(personal));
        let revision = nav.route_revision;
        nav.sync_carrier_selection(&gs, CarrierKind::Squadron, seen);
        nav.sync_carrier_identity(&gs);
        assert_eq!(nav.route_revision, revision);
        gs.carrier.id = Some(3);
        nav.sync_carrier_identity(&gs);
        assert!(nav.planned.is_none() && nav.carrier_route_retired);
        assert_ne!(nav.route_revision, revision);
        nav.set_planned(Some(squadron));
        nav.sync_carrier_identity(&gs);
        assert!(nav.planned.is_some() && !nav.carrier_route_retired);
    }

    #[test]
    fn carrier_selection_retires_pending_plots_and_admin_searches() {
        let mut gs = GameState::default();
        gs.carrier.id = Some(1);
        gs.squadron_carrier.id = Some(2);
        let now = Timestamp(1);
        let mut st = NavUi::default();
        st.pick(Planner::Carrier);
        st.sync_carrier_selection(&gs, CarrierKind::Personal, now);
        let rt = tokio::runtime::Builder::new_current_thread().build().unwrap();
        let ctx = egui::Context::default();
        st.carrier_plot = Some(CarrierPlot { from: "Sol".into(), to: "Leesti".into(), load: Some((0, 0)) });
        st.job.run_async(&ctx, rt.handle(), std::future::pending());
        st.admin.job.run_async(&ctx, rt.handle(), std::future::pending());

        st.sync_carrier_selection(&gs, CarrierKind::Personal, now);
        assert!(st.job.busy());
        assert!(st.admin.job.busy());
        st.sync_carrier_selection(&gs, CarrierKind::Squadron, now);
        st.sync_carrier_selection(&gs, CarrierKind::Personal, now);
        assert!(!st.job.busy());
        assert!(!st.admin.job.busy());
        assert!(st.carrier_plot.is_none());
    }

    #[test]
    fn counts_read_as_words() {
        assert_eq!((count(1, "jump"), count(0, "refuel"), count(12, "neutron boost")), ("1 jump".into(), "0 refuels".into(), "12 neutron boosts".into()));
    }

    fn ship_with_fsd(item: &str) -> nexus_model::fleet::Ship {
        let mut ship = nexus_model::fleet::Ship::new(1, "explorer_nx");
        ship.modules.push(nexus_model::fleet::ShipModule { slot: "FrameShiftDrive".into(), item: item.into(), ..Default::default() });
        ship
    }

    #[test]
    fn the_neutron_boost_is_the_drives() {
        // The journal writes module symbols in mixed case.
        let mk2 = ship_with_fsd("Int_Hyperdrive_Overcharge_Size8_Class5_OverchargeBooster_MkII");
        let sco = ship_with_fsd("int_hyperdrive_overcharge_size8_class5");
        assert!(overcharges(Some(&mk2)), "the FSD Mk II");
        assert!(!overcharges(Some(&sco)), "an SCO drive that isn't the Mk II");
        assert!(!overcharges(Some(&nexus_model::fleet::Ship::new(2, "anaconda"))), "modules not listed yet");
        assert!(!overcharges(None));
        assert_eq!((neutron_boost(false), neutron_boost(true)), (4, 6));
        assert_eq!(neutron_summary(12, 40, 9, 4), "12 waypoints · 40 jumps · 9 neutron boosts");
        assert_eq!(neutron_summary(2, 1, 1, 6), "2 waypoints · 1 jump · 1 neutron boost at ×6");
    }

    #[test]
    fn the_neutron_boost_follows_the_ship_until_set_by_hand() {
        let (mut on, mut last) = (false, false);
        follow_switch(&mut on, &mut last, true);
        assert!(on, "flying the FSD Mk II: switched on");
        on = false;
        follow_switch(&mut on, &mut last, true);
        assert!(!on, "switched off by hand: kept");
        follow_switch(&mut on, &mut last, false);
        assert!(!on, "another ship without it");
        follow_switch(&mut on, &mut last, true);
        assert!(on, "back in the Mk II ship: follows again");
        follow_switch(&mut on, &mut last, false);
        follow_switch(&mut on, &mut last, false);
        assert!(!on, "and off with a ship that hasn't got it");
    }
}

impl NavUi {
    pub(crate) fn itinerary_issue(&self) -> Option<&'static str> {
        if self.recovery_write_failed {
            Some("Itinerary change unsaved")
        } else if self.planned.is_none() && self.recovery_notice.is_some() {
            Some("Itinerary not restored")
        } else {
            None
        }
    }

    fn can_retry_restore(&self) -> bool {
        self.planned.is_none() && self.recovery_notice.is_some() && !self.recovery_write_failed
            && !self.job.busy() && self.autoplot.is_none() && self.workshop.is_none()
    }

    pub(crate) fn failed_request(&self) -> Option<u64> {
        (!self.job.busy() && matches!(self.job.last, Some(Err(_)))).then_some(self.request_sequence)
    }

    pub(crate) fn route_request(&self) -> &'static str {
        if self.job.busy() { return "Route request pending"; }
        match &self.job.last {
            Some(Err(_)) => "Last route request failed · review Navigation",
            Some(Ok(_)) => "Last route result available",
            None => "No route request result",
        }
    }
}

#[test]
fn workshop_handoff_requires_cargo_and_restores_active_plot_settings() {
    let (draft,_)=crate::refit::fixture_order();
    let mut nav=NavUi::default();
    let gs=GameState::default();
    nav.exact.already_supercharged=true;
    let original=nav.exact;
    nav.prepare_workshop("Deciat",Box::new(draft.fitting.unwrap()));
    assert!(nav.exact_loadout(&gs).is_none());
    assert!(!nav.exact.already_supercharged);
    nav.empty_hold=true;
    let plot=ship_plot(&gs,&nav);
    let ShipPlotInputs::Exact{loadout:Some(line),cargo:0,ship:None,..}=plot.inputs else {panic!("wrong projection")};
    assert_eq!(ShipProfile::from_loadout_json(&line).unwrap().ship,"python");
    nav.prepare_destination("Sol");
    assert_eq!(nav.exact,original);
    assert!(nav.workshop.is_none() && nav.exact_loadout(&gs).is_none());
}
