//! `GameState` (one commander) and `Model` (all commanders found in the journals).

use crate::alerts::{Alert, AlertKind, Alerts, Priority};
use crate::bgs::{Bgs, BgsKind, Here};
use crate::carrier::{Carrier, CarrierKind};
use crate::colonisation::Colonisation;
use crate::commander::{Commander, PowerplayStatus, Squadron};
use crate::exobio::{ExoBio, ScanOutcome};
use crate::exploration::{is_high_value, notable_kinds, BodyKind, Exploration, Interest};
use crate::fleet::{Fleet, Ship, ShipLocation, ShipPlace};
use crate::history::{DeathRecord, Deed, DockRecord, History, JumpRecord, LedgerCategory};
use crate::inventory::{Inventory, MaterialCategory};
use crate::location::{ArrivalKind, CrewRole, Location};
use crate::mining::{Mining, SiteKey};
use crate::missions::{MissionOutcome, Missions};
use crate::session::Session;
use nexus_data::names::{clean_station_name, compact_credits, group_digits, station_display_name};
use nexus_journal::companion::{
    flags, flags2, Companion, FCMaterialsFile, MarketFile, ModulesInfoFile, OutfittingFile, RouteHop, ShipyardFile, Status,
};
use nexus_journal::events::{self as ev, Event};
use nexus_journal::{EventCtx, Timestamp};
use std::collections::{BTreeMap, HashSet, VecDeque, hash_map::DefaultHasher};
use std::hash::{Hash, Hasher};
use std::sync::Arc;

/// How the app knows the game has ended without a `Shutdown` (`GameState::game_gone`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameGone {
    /// Its process isn't running on this computer, where the app can tell for sure: as certain as a `Shutdown`.
    Process,
    /// Nothing has been written since before Elite Nexus started, for a long while: most likely a crash, though a game
    /// left idle looks the same.
    Quiet,
}

/// One line in the activity feed.
#[derive(Debug, Clone)]
pub struct FeedItem {
    pub ts: Timestamp,
    pub event: String,
    pub text: String,
}

const FEED_LEN: usize = 300;

/// Journal evidence used by objective evaluation. Kept apart from inferred exploration state.
#[derive(Debug, Clone, Default)]
pub struct ObjectiveFacts {
    scanned_systems: HashSet<u64>,
    scanned_at: Timestamp,
    organic_sales: HashSet<(Timestamp, u64)>,
    organic_proceeds: i64,
    organic_sale_at: Timestamp,
    inherited_samples: bool,
}

impl ObjectiveFacts {
    pub fn scanned_systems(&self) -> (usize, Timestamp) {
        (self.scanned_systems.len(), self.scanned_at)
    }

    pub fn organic_proceeds(&self) -> (i64, Timestamp) {
        (self.organic_proceeds, self.organic_sale_at)
    }

    fn first_organic_sale(&mut self, sale: &ev::SellOrganicData, at: Timestamp) -> bool {
        let mut hash = DefaultHasher::new();
        sale.market_id.hash(&mut hash);
        // The same receipt can replay with a different row order or display language.
        // Keep multiplicity and use localized names only when the journal omits a symbol.
        let mut rows = sale.bio_data.iter().map(|sample| {
            let species = if sample.species.is_empty() {
                sample.species_localised.as_deref().unwrap_or_default()
            } else { &sample.species };
            (&sample.genus, species, sample.variant.as_deref().unwrap_or_default(), sample.value, sample.bonus)
        }).collect::<Vec<_>>();
        rows.sort_unstable();
        rows.hash(&mut hash);
        self.organic_sales.insert((at, hash.finish()))
    }
}

#[derive(Debug, Clone)]
pub struct Liability {
    pub faction: String,
    pub offense: String,
    pub location: String,
    pub at: Timestamp,
    pub bounty: bool,
    pub incurred: i64,
    pub remaining: i64,
}

impl Liability {
    pub fn label(&self) -> String {
        let amount = nexus_data::names::group_unsigned(self.remaining as u64);
        format!("{} · {} Cr · {} · {} · {} · {}", if self.bounty {"Bounty"} else {"Fine"},
            amount, self.faction, self.offense, self.location, self.at)
    }
}

/// Everything Elite Nexus knows about one commander.
#[derive(Debug, Clone, Default)]
pub struct GameState {
    /// A journal observation, never proof that a boost is still available.
    pub jet_cone_observation: Option<(Timestamp, f64)>,
    /// Physical body or fallback DSS observation on this leg, never a live coordinate.
    pub survey_reference: Option<(u64, u32, Timestamp)>,
    pub cmdr: Commander,
    pub location: Location,
    pub status: Option<Arc<Status>>,
    /// Status.json updates applied so far: a new value means a new Status.json.
    pub status_writes: u64,
    pub fleet: Fleet,
    pub inventory: Inventory,
    pub missions: Missions,
    pub exploration: Exploration,
    pub exobio: ExoBio,
    pub objective_facts: ObjectiveFacts,
    pub mining: Mining,
    /// The commander's own fleet carrier.
    pub carrier: Carrier,
    /// Their squadron's carrier, tracked apart from their own.
    pub squadron_carrier: Carrier,
    pub colonisation: Colonisation,
    pub history: History,
    /// Gross fitting expenses and the last equipment mutation. A missing cost
    /// cannot establish that an approved ceiling was respected.
    pub fitting_expenses: Vec<(Timestamp, Option<u64>, Option<u64>)>,
    /// Most recent historical collection or reward by symbol, for local planning.
    pub material_sources: BTreeMap<String,(Timestamp,String,[f64;3],String,bool)>,
    pub fitting_changed: Timestamp,
    /// An accepted Loadout must follow the mutation in journal order, even on a timestamp tie.
    pub awaiting_loadout: bool,
    pub fitting_purchase: Option<(Timestamp,String,Option<u64>)>,
    pub purchased_hulls: Vec<(Timestamp,u64,Option<u64>)>,
    pub bgs: Bgs,
    pub session: Session,
    pub financial: crate::finance::FinancialScope,
    pub nav_route: Vec<RouteHop>,
    pub nav_route_revision: u64,
    /// Immutable admitted record, before progression consumes the origin and reached stops.
    pub route_record: Option<Arc<nexus_journal::companion::NavRouteFile>>,
    pub route_clear_at: Option<Timestamp>,
    /// A journal plot announcement without a matching NavRoute.json yet.
    pub route_pending_at: Option<Timestamp>,
    pub route_missing_positions: Vec<usize>,
    pub market: Option<Arc<MarketFile>>,
    pub outfitting: Option<Arc<OutfittingFile>>,
    pub shipyard: Option<Arc<ShipyardFile>>,
    pub modules_info: Option<Arc<ModulesInfoFile>>,
    pub fc_materials: Option<Arc<FCMaterialsFile>>,
    pub feed: VecDeque<FeedItem>,
    pub last_event: Timestamp,
    pub events_applied: u64,
    /// The game wrote `Shutdown` after the last session start.
    pub game_closed: bool,
    /// The game has ended without a `Shutdown` (a crash, or ended from the Task Manager), as the app found it, and how.
    /// Set by the app, which alone can look.
    pub game_gone: Option<GameGone>,
    /// The main menu's music is playing (the `Music` event), until the next `LoadGame`.
    pub at_main_menu: bool,
    pub journal_login_in_session: bool,
    pub journal_arrival_in_session: bool,
    pub departure: Option<String>,
    pub liabilities: Vec<Liability>,
    pub legal_state: Option<String>,
    // Retain provenance only for commodities whose observed hold consists entirely of refined cargo.
    refined_cargo: BTreeMap<String, i64>,
    // Homogeneous purchase lots only (quantity, unit price). Never infer ownership from carrier balances.
    purchased_cargo: BTreeMap<String, (i64, i64)>,
    // Rebuild from journal replay and scope to this commander, system and body.
    scan_alert_reasons: HashSet<(u64, u32, Interest)>,
    journal_docking_in_scope: bool,
    prev_flags: u32,
    defensive_status: Option<(Timestamp, u32)>,
    /// Latest live target snapshot only. No carry-forward of fields between scan stages.
    pub ship_target: Option<(Timestamp, Box<ev::ShipTargeted>)>,
    attack_warning: Option<Timestamp>,
    pending_star_class: Option<(String, String)>,
    pending_star_address: Option<u64>,
    /// StartJump class paired with a matching FSDJump. Never a primary-body scan.
    arrival_classes: BTreeMap<u64,(String,String,Timestamp)>,
    jump_started: Timestamp,
    last_carrier_ride: Timestamp,
    passenger_death: bool,
}

impl GameState {
    /// Status can report docking before the journal identifies the new station.
    pub fn journal_docked(&self) -> bool {
        self.location.docked && self.journal_docking_in_scope
    }

    /// Sample list whose ownership does not rely on a provisional commander name.
    pub fn objective_sample_records(&self) -> Option<&[crate::exobio::BioRecord]> {
        (!self.objective_facts.inherited_samples).then_some(self.exobio.unsold.as_slice())
    }

    /// Estimate of listed samples only. An empty projection cannot prove a
    /// zero balance across missing journals, partial sales or a manual clear.
    pub fn objective_sample_estimate(&self) -> Option<i64> {
        self.objective_sample_records()
            .filter(|_| self.exobio.doubtful_sales().next().is_none())
            .map(|_| self.exobio.unsold_value())
            .filter(|value| *value > 0)
    }

    pub fn apply_header(&mut self, h: &ev::Fileheader) {
        if !h.gameversion.is_empty() {
            self.cmdr.game_version = h.gameversion.clone();
        }
        if !h.build.is_empty() {
            self.cmdr.game_build = h.build.clone();
        }
        if let Some(o) = h.odyssey {
            self.cmdr.odyssey = o;
            self.exploration.set_odyssey(o);
        }
    }

    fn here_station(&self) -> (String, Option<String>, u64) {
        (
            self.location.system.clone(),
            self.location.station.as_ref().map(|s| s.name.clone()),
            self.location.station.as_ref().map(|s| s.market_id).unwrap_or_default(),
        )
    }

    fn record_material_source(&mut self,symbol:&str,ts:Timestamp,reward:bool){
        let loc=&self.location;
        if !self.journal_arrival_in_session || loc.hyperspace || ts<loc.last_arrival || loc.system.is_empty()
            || symbol.is_empty() || symbol.len()>96 {return}
        let Some(pos)=loc.star_pos else{return};
        let key=symbol.to_ascii_lowercase();
        if self.material_sources.get(&key).is_some_and(|v|v.0>=ts){return}
        let place=if reward {loc.station.as_ref().map(|s|s.name.clone())}else{loc.body.clone()};
        self.material_sources.insert(key,(ts,loc.system.clone(),pos,place.unwrap_or_default(),reward));
    }

    fn money(&mut self, ts: Timestamp, cat: LedgerCategory, amount: i64, note: impl Into<String>) {
        self.money_for(ts,cat,amount,note,crate::finance::Purpose::Standard);
    }

    fn money_for(&mut self, ts: Timestamp, cat: LedgerCategory, amount: i64, note: impl Into<String>, purpose: crate::finance::Purpose) {
        if amount == 0 {
            return;
        }
        if cat == LedgerCategory::Rebuy && self.passenger_death {
            self.history.ledger_for_ship(ts, None, cat, amount, note);
        } else {
            self.history.ledger(ts, cat, amount, note);
        }
        if let Some(entry) = self.history.ledger.last_mut() { entry.purpose = purpose; }
        // A late transaction remains in the ledger, but a later absolute
        // observation already includes it. Do not debit the balance twice.
        if ts >= self.history.credit_observed_at {
            self.cmdr.credits = self.cmdr.credits.saturating_add(amount);
            self.history.credit_adjusted_at = Some(ts.max(self.history.credit_adjusted_at.unwrap_or_default()));
        }
        if cat != LedgerCategory::Transfer && self.session.active() && ts >= self.session.start {
            self.session.record_money(amount);
        }
    }

    /// Ship inventory supported by matching refinery events, excluding mixed provenance.
    pub fn refined_holding(&self, symbol: &str) -> Option<i64> {
        self.refined_cargo.get(symbol).copied().filter(|qty| *qty>0 && self.inventory.cargo.count(symbol)==*qty)
    }

    fn clean_manifest(&self, symbol: &str, ts: Timestamp) -> bool {
        let cargo = &self.inventory.cargo;
        self.aboard().is_some() && !self.location.in_srv && !self.session.start.is_zero()
            && cargo.accepts(ts) && !cargo.transfer_pending() && cargo.updated >= self.session.start.max(self.fleet.measurements.since)
            && cargo.items.iter().filter(|i| i.symbol == symbol)
                .all(|i| i.mission_id.is_none() && i.stolen == 0 && i.count > 0)
    }

    fn check_refined_cargo(&mut self) {
        self.purchased_cargo.retain(|symbol, (qty, _)| *qty > 0 && !self.inventory.cargo.transfer_pending()
            && self.inventory.cargo.count(symbol) == *qty && self.inventory.cargo.items.iter()
                .filter(|i| i.symbol == *symbol).all(|i| i.mission_id.is_none() && i.stolen == 0));
        self.refined_cargo.retain(|symbol, tonnes| self.inventory.cargo.count(symbol) == *tonnes);
    }

    /// Available trade capital once an absolute commander balance has been observed.
    pub fn trade_capital(&self) -> Option<i64> {
        self.history.credit_samples.last().map(|_| self.cmdr.credits.max(0))
    }

    pub fn recorded_arrival_class(&self) -> Option<&str> {
        let (name,class,_)=self.arrival_classes.get(&self.location.system_address)?;
        (name.eq_ignore_ascii_case(&self.location.system) && !class.is_empty()).then_some(class)
    }

    /// The game is running: it hasn't closed (`Shutdown`), nor ended without one (`game_gone`).
    pub fn game_running(&self) -> bool {
        !self.game_closed && self.game_gone.is_none()
    }

    /// The game has surely stopped: it wrote `Shutdown`, or its process is gone from this computer. A game only quiet for
    /// a long while (`GameGone::Quiet`) may still be running, so whatever must wait for the game to close (the cockpit
    /// lights' calibration) waits for this.
    pub fn game_stopped(&self) -> bool {
        self.game_closed || self.game_gone == Some(GameGone::Process)
    }

    pub fn carrier_of(&self, kind: CarrierKind) -> &Carrier {
        match kind {
            CarrierKind::Personal => &self.carrier,
            CarrierKind::Squadron => &self.squadron_carrier,
        }
    }

    /// Original plotted indices confirmed by a subsequent ship jump. The
    /// departure row is not a visit. Repeated names require separate arrivals.
    pub fn route_visits(&self) -> Vec<usize> {
        let mut visits = Vec::new();
        let Some(record) = self.route_record.as_ref().filter(|r|
            !r.timestamp.is_zero() && self.route_clear_at.is_none() && r.route.len() > 1)
        else { return visits };
        let mut start = 1;
        let first = self.history.jumps.partition_point(|j| j.ts <= record.timestamp);
        for jump in &self.history.jumps[first..] {
            if start == record.route.len() { break; }
            if jump.carrier || jump.address == 0 || jump.ts <= record.timestamp { continue; }
            if let Some(i) = record.route[start..].iter().position(|h|
                h.system_address == jump.address && h.star_system.eq_ignore_ascii_case(&jump.system))
            {
                visits.push(start + i);
                start += i + 1;
            }
        }
        visits
    }

    /// The plotted route still ahead. The system it was plotted from is dropped when the route arrives, and arrivals
    /// take the systems up to the one reached off it; read again mid-route (after a restart), the route still holds
    /// the systems behind, so everything after the current one is ahead.
    pub fn route_remaining(&self) -> &[RouteHop] {
        let here = |hop: &RouteHop| self.location.system_address != 0
            && hop.system_address == self.location.system_address
            && !self.location.system.is_empty()
            && hop.star_system.eq_ignore_ascii_case(&self.location.system);
        // A consumed arrival and a later return can share both name and address.
        if let Some(record) = &self.route_record
            && let Some(i) = record.route.len().checked_sub(self.nav_route.len() + 1)
            && here(&record.route[i])
        {
            return &self.nav_route;
        }
        let start = self.nav_route.iter().position(here).map_or(0, |i| i + 1);
        &self.nav_route[start..]
    }

    /// The current leg is independent of plotted-route exhaustion and target selection.
    pub fn approaching(&self) -> Option<(&str, &str, &'static str)> {
        if self.location.hyperspace {
            return self.jumping_to().map(|(name, class)| (name, class, "In transit"));
        }
        self.route_remaining().first().map(|hop| (hop.star_system.as_str(), hop.star_class.as_str(), "Arrival"))
    }

    pub fn neutron_warning(&self) -> Option<(&str, Timestamp)> {
        let (system, class) = self.jumping_to()?;
        (class == "N" && !self.game_closed).then_some((system, self.jump_started))
    }

    /// In hyperspace: the system being jumped to and its star class (`StartJump`).
    pub fn jumping_to(&self) -> Option<(&str, &str)> {
        self.pending_star_class.as_ref().filter(|_| self.location.hyperspace).map(|(s, c)| (s.as_str(), c.as_str()))
    }

    /// The carriers the commander has at `now`, their own first: known and not decommissioned.
    pub fn carriers(&self, now: Timestamp) -> Vec<(CarrierKind, &Carrier)> {
        [CarrierKind::Personal, CarrierKind::Squadron].into_iter().map(|k| (k, self.carrier_of(k))).filter(|(_, c)| c.active(now)).collect()
    }

    /// The carrier a journal event is about (see [`CarrierKind::of`]).
    fn carrier_for(&mut self, carrier_type: Option<&str>, id: u64) -> Option<&mut Carrier> {
        match CarrierKind::of(carrier_type, id, self.squadron_carrier.id)? {
            CarrierKind::Personal if self.squadron_carrier.id != Some(id) => Some(&mut self.carrier),
            CarrierKind::Squadron if self.carrier.id != Some(id) => Some(&mut self.squadron_carrier),
            _ => None,
        }
    }

    fn feed(&mut self, ts: Timestamp, event: &str, text: String) {
        if self.feed.len() >= FEED_LEN {
            self.feed.pop_front();
        }
        self.feed.push_back(FeedItem { ts, event: event.to_string(), text });
    }

    fn route_evidence_at(&self) -> Timestamp {
        self.route_pending_at.or(self.route_clear_at)
            .or_else(|| self.route_record.as_ref().map(|r| r.timestamp)).unwrap_or_default()
    }

    fn retire_route(&mut self) {
        self.route_record = None;
        self.route_missing_positions.clear();
        self.route_clear_at = None;
        self.route_pending_at = None;
        self.nav_route.clear();
        self.nav_route_revision = self.nav_route_revision.wrapping_add(1);
    }

    /// Applies one journal event.
    pub fn apply(&mut self, ctx: &EventCtx<'_>, event: &Event, alerts: &mut Alerts) {
        let ts = ctx.ts;
        if self.financial.duplicate(ctx) { return; }
        // A re-read final leg must not increment distance or overwrite a newer arrival.
        if !ts.is_zero() && match event {
            Event::FSDJump(a) => ts < self.location.last_arrival || ts < self.jump_started
                || (ts == self.location.last_arrival && a.star_system == self.location.system),
            Event::StartJump(s) if s.jump_type == "Hyperspace" =>
                ts < self.location.last_arrival || ts < self.jump_started,
            _ => false,
        } { return; }
        let old_ship = self.fleet.current_ship_id;
        if matches!(ctx.name, "ModuleBuy"|"ModuleSell"|"ModuleStore"|"ModuleSwap"|"ModuleRetrieve"|"EngineerCraft"|"EngineerLegacyConvert"|"ShipyardSwap"|"ShipyardNew"|"ModuleBuyAndStore"|"MassModuleStore"|"ShipyardBuy") {
            self.fitting_changed = self.fitting_changed.max(ts);
            self.awaiting_loadout = true;
        }
        let expense = match event {
            Event::ShipyardBuy(b) => {
                let price=serde_json::from_str::<serde_json::Value>(ctx.line).ok().and_then(|v|v["ShipPrice"].as_u64());
                self.fitting_purchase=Some((ts,b.ship_type.to_ascii_lowercase(),price));
                None
            }
            Event::ShipyardNew(n) => {
                if let Some((at,hull,price))=self.fitting_purchase.take()
                    && hull.eq_ignore_ascii_case(&n.ship_type) && (0..=600).contains(&ts.0.saturating_sub(at.0)) {
                    self.purchased_hulls.push((at,n.new_ship_id,price));
                }
                None
            }
            Event::LoadGame(_) | Event::ShipyardSwap(_) => { self.fitting_purchase=None; None }
            Event::ModuleBuy(m) | Event::ModuleBuyAndStore(m) => Some((m.ship_id.or(old_ship),m.buy_price)),
            Event::ModuleRetrieve(m) | Event::ModuleStore(m) => Some((m.ship_id.or(old_ship),m.cost)),
            _ => None,
        };
        if let Some((id,cost))=expense {
            self.fitting_expenses.push((ts,id,cost.and_then(|n| u64::try_from(n).ok())));
        }
        if let Event::ShipTargeted(target) = event
            && ts >= self.last_event && self.ship_target.as_ref().is_none_or(|(at, _)| ts >= *at)
        {
            self.ship_target = (ctx.live && target.target_locked && self.in_own_main_ship()
                && self.journal_arrival_in_session && !self.location.hyperspace
                && ts >= self.location.last_arrival.max(self.session.start) && ts > self.fleet.measurements.since)
                .then(|| (ts, target.clone()));
        }
        if matches!(ctx.name, "StartJump" | "SupercruiseEntry" | "SupercruiseExit" | "Embark"
            | "JoinACrew" | "LaunchSRV" | "LaunchFighter" | "Bounty" | "FactionKillBond" | "CapShipBond")
        {
            self.ship_target = None;
        }
        if ctx.name == "UnderAttack" && ctx.live && alerts.enabled
            && self.in_own_main_ship() && !self.location.hyperspace
            && ts >= self.last_event.max(self.session.start) && ts > self.fleet.measurements.since
            && (0..=30).contains(&Timestamp::now().secs_since(ts))
            && self.attack_warning.is_none_or(|at| ts.secs_since(at) >= 20)
            && serde_json::from_str::<serde_json::Value>(ctx.line).ok()
                .is_some_and(|row| row["Target"].as_str() == Some("You"))
        {
            self.attack_warning = Some(ts);
            alerts.push(Alert::new(ts, AlertKind::Combat, Priority::Critical, "Under attack").speak("Under attack."));
        }
        self.last_event = self.last_event.max(ts);
        self.events_applied += 1;
        // A session's time runs to each of its lines (not to a new game's first lines: the last session may have ended in
        // a crash, which writes nothing).
        if !matches!(event, Event::LoadGame(_) | Event::Fileheader(_)) {
            self.history.played(ts);
        }
        if matches!(ctx.name, "Location" | "LoadGame" | "Docked" | "SupercruiseEntry" | "FSDJump" | "StartJump" | "CarrierJump" | "Died" | "Shutdown") {
            self.departure = None;
        }
        match event {
            Event::Fileheader(h) => {
                // A journal's first part: the game has just started, so any session before it is over.
                if h.part <= 1 {
                    self.location.hyperspace = false;
                    self.jump_started = Timestamp::default();
                    self.pending_star_class = None;
                    self.history.logout();
                }
                self.apply_header(h)
            }
            Event::Commander(c) | Event::NewCommander(c) => {
                self.cmdr.name = c.name.clone();
                if !c.fid.is_empty() {
                    self.cmdr.fid = c.fid.clone();
                }
            }
            Event::LoadGame(l) => {
                self.location.hyperspace = false;
                self.pending_star_class = None;
                self.jump_started = Timestamp::default();
                self.fleet.select_ship(None, ts);
                self.fleet.left_at = None;
                self.refined_cargo.clear();
                self.purchased_cargo.clear();
                self.mining.end_session();
                self.journal_docking_in_scope = false;
                self.cmdr.on_load_game(l, ts);
                self.journal_login_in_session = true;
                self.exploration.set_odyssey(l.odyssey.unwrap_or(false));
                self.fleet.on_load_game(l, ts);
                self.session = Session::start(ts, self.cmdr.credits);
                self.financial.start(l.credits, self.history.ledger.len(), self.history.deeds.len());
                if let Some(credits) = l.credits {
                    self.history.credit_sample(ts, credits);
                }
                self.history.login(ts);
                // Logged in as: a suit means on foot, a taxi (adder_taxi, vulture_taxi…, which dropships are too) a ride,
                // anything else aboard that ship; never crewing for another commander. (The Location that follows says
                // OnFoot only when it's true, and older journals say nothing of taxis or crews, so the last session's
                // state mustn't linger.)
                let ship = l.ship.as_deref().unwrap_or_default().to_ascii_lowercase();
                self.location.on_foot = ship.contains("suit");
                self.location.in_taxi = ship.ends_with("_taxi");
                self.location.journal_taxi = self.location.in_taxi;
                self.location.in_srv = false;
                self.location.multicrew = false;
                self.location.crew_role = CrewRole::Unknown;
                self.passenger_death = false;
                self.game_closed = false;
                self.at_main_menu = false;
                let mode = l.game_mode.as_deref().map(|m| format!(" ({m})")).unwrap_or_default();
                let mut message = format!("Logged in{mode}");
                if let Some(credits) = l.credits {
                    message.push_str(&format!(", {} Cr", group_digits(credits)));
                }
                self.feed(ts, "LoadGame", message);
            }
            Event::Shutdown(_) => {
                self.location.hyperspace = false;
                self.pending_star_class = None;
                self.session.end = Some(ts);
                self.game_closed = true;
                self.history.logout();
                self.feed(ts, "Shutdown", "Game closed".into());
            }
            Event::Music(m) => {
                self.at_main_menu = m.music_track == "MainMenu";
                if self.at_main_menu {
                    self.history.logout();
                }
            }
            Event::Rank(r) => self.cmdr.on_rank(r),
            Event::Progress(p) => self.cmdr.on_progress(p),
            Event::Promotion(p) => {
                self.cmdr.on_promotion(p);
                for k in nexus_data::ranks::RankKind::ALL {
                    if let Some(v) = crate::commander::rank_value(p, k) {
                        let text = format!("{} rank: {}", k.label(), k.name_of(v));
                        self.feed(ts, "Promotion", text.clone());
                        alerts.push_with(|| {
                            Alert::new(ts, AlertKind::Commander, Priority::Normal, "Promotion!")
                                .detail(text.clone())
                                .speak(format!("Congratulations commander. {text}"))
                        });
                    }
                }
            }
            Event::Reputation(r) => self.cmdr.on_reputation(r),
            Event::EngineerProgress(e) => self.cmdr.on_engineer_progress(e),
            Event::Powerplay(p) => {
                self.cmdr.powerplay_observed = true;
                let session = self.cmdr.powerplay.as_ref().map(|x| x.session_merits).unwrap_or(0);
                self.cmdr.powerplay = Some(PowerplayStatus {
                    power: p.power.clone(),
                    rank: p.rank,
                    merits: p.merits,
                    time_pledged_secs: p.time_pledged,
                    session_merits: session,
                });
            }
            Event::PowerplayJoin(p) => {
                self.cmdr.powerplay_observed = true;
                self.cmdr.powerplay =
                    Some(PowerplayStatus { power: p.power.clone().unwrap_or_default(), ..Default::default() });
            }
            Event::PowerplayLeave(_) => {
                self.cmdr.powerplay_observed = true;
                self.cmdr.powerplay = None;
            }
            Event::PowerplayDefect(p) => {
                self.cmdr.powerplay_observed = true;
                self.cmdr.powerplay =
                    Some(PowerplayStatus { power: p.to_power.clone().unwrap_or_default(), ..Default::default() });
            }
            Event::PowerplayRank(p) => {
                if let (Some(pp), Some(r)) = (self.cmdr.powerplay.as_mut(), p.rank) {
                    pp.rank = r;
                }
            }
            Event::PowerplayMerits(m) => {
                self.cmdr.powerplay_observed = true;
                let here = Here { system: &self.location.system, system_address: self.location.system_address, station_faction: None };
                self.bgs.on_merits(m, ts, &here);
                let pp = self.cmdr.powerplay.get_or_insert_with(Default::default);
                pp.power = m.power.clone();
                pp.merits = m.total_merits;
                pp.session_merits += m.merits_gained;
            }
            Event::SquadronStartup(s) => {
                self.cmdr.squadron_observed = true;
                self.cmdr.squadron = Some(Squadron {
                    name: s.squadron_name.clone(),
                    id: s.squadron_id,
                    rank: Some(s.current_rank),
                    rank_name: squadron_rank_name(s.current_rank_name.as_deref(), s.current_rank_name_localised.as_deref()),
                });
            }
            Event::JoinedSquadron(s) | Event::SquadronCreated(s) => {
                self.cmdr.squadron_observed = true;
                self.cmdr.squadron = Some(Squadron { name: s.squadron_name.clone(), id: s.squadron_id, ..Default::default() });
                self.cmdr.squadron_applications.clear();
            }
            Event::LeftSquadron(_) | Event::KickedFromSquadron(_) | Event::DisbandedSquadron(_) => {
                self.cmdr.squadron_observed = true;
                self.cmdr.squadron = None;
                // Its carrier isn't the commander's any more.
                self.squadron_carrier = Carrier::default();
            }
            Event::AppliedToSquadron(s) if !self.cmdr.squadron_applications.contains(&s.squadron_name) => {
                self.cmdr.squadron_applications.push(s.squadron_name.clone());
            }
            Event::SquadronPromotion(s) | Event::SquadronDemotion(s) => {
                if let Some(sq) = self.cmdr.squadron.as_mut() {
                    sq.rank = s.new_rank;
                    // The old rank's name doesn't belong to the new one: none rather than that.
                    sq.rank_name = squadron_rank_name(s.new_rank_name.as_deref(), s.new_rank_name_localised.as_deref());
                }
            }

            // ---------------------------------------------------------------- travel
            Event::Location(a) => {
                self.pending_star_class = None;
                self.journal_docking_in_scope = a.docked == Some(true);
                self.journal_arrival_in_session = !a.star_system.is_empty();
                self.location.on_arrival(a, ts, ArrivalKind::Location);
                self.reference_location(ts);
                self.ship_follows(a, false);
                self.history.visit(a.system_address, &a.star_system, a.star_pos, ts);
                self.exobio.on_system(a.system_address);
                self.mining.at_body(a.system_address, a.body_id);
                self.exploration.enter_system(a.system_address, &a.star_system, a.star_pos, ts);
                self.feed(ts, "Location", format!("In {} — {}", a.star_system, self.location.situation()));
            }
            Event::FSDJump(a) => {
                self.survey_reference = None;
                self.journal_arrival_in_session = !a.star_system.is_empty();
                self.journal_docking_in_scope = false;
                self.location.on_arrival(a, ts, ArrivalKind::Jump);
                self.ship_follows(a, false);
                let dist = a.jump_dist.unwrap_or(0.0);
                self.history.jump(JumpRecord {
                    ts,
                    ship: self.aboard(),
                    system: a.star_system.clone(),
                    address: a.system_address,
                    pos: a.star_pos,
                    dist,
                    fuel_used: a.fuel_used.unwrap_or(0.0),
                    carrier: false,
                });
                self.session.jumps += 1;
                self.session.distance_ly += dist;
                self.session.systems_visited += 1;
                if let Some(f) = a.fuel_level.filter(|_| !self.location.in_passenger_ship()) {
                    self.fleet.fuel_main = f;
                }
                let own_jump = self.fleet.measurements.fuel_own_cockpit && self.in_own_main_ship()
                    && a.on_foot != Some(true) && a.in_srv != Some(true);
                self.fleet.observe_dashboard_fuel(a.fuel_level.filter(|_| own_jump), ts);
                self.exobio.on_system(a.system_address);
                self.exploration.enter_system(a.system_address, &a.star_system, a.star_pos, ts);
                self.mining.end_session();
                self.mining.leave_body();
                // Arriving on the route leaves everything up to here behind, the system it was plotted from too.
                if a.system_address != 0 && let Some(i) = self.nav_route.iter().position(|h|
                    h.system_address == a.system_address && h.star_system.eq_ignore_ascii_case(&a.star_system)) {
                    self.nav_route.drain(..=i);
                }
                let pop = if a.population > 0 { format!(", pop {}", compact_credits(a.population as i64)) } else { String::new() };
                self.feed(ts, "FSDJump", format!("Jumped {:.2} ly to {}{}", dist, a.star_system, pop));
                let matched=self.pending_star_class.as_ref().filter(|(name,class)|
                    name.eq_ignore_ascii_case(&a.star_system) && !class.is_empty() &&
                    self.pending_star_address.is_none_or(|id|id==a.system_address)
                    && ts>=self.jump_started && ts.0.saturating_sub(self.jump_started.0)<=600);
                if let Some((name,class))=matched && a.system_address!=0 && self.pending_star_address==Some(a.system_address)
                    && self.arrival_classes.get(&a.system_address).is_none_or(|(_,_,at)|*at<ts) {
                    self.arrival_classes.insert(a.system_address,(name.clone(),class.clone(),ts));
                }
                let star=matched.map(|(_, c)| nexus_data::exploration::star_description(c));
                alerts.push_with(|| {
                    Alert::new(ts, AlertKind::Navigation, Priority::Low, format!("Arrived in {}", a.star_system))
                        .detail(format!("{}{}", star.clone().unwrap_or_default(), if a.population > 0 { format!(" · population {}", compact_credits(a.population as i64)) } else { " · uninhabited".into() }))
                        .speak(match &star {
                            Some(s) => format!("Arrived in {}. {s}.", a.star_system),
                            None => format!("Arrived in {}.", a.star_system),
                        })
                });
                self.pending_star_class = None;
            }
            Event::CarrierJump(a) => {
                self.pending_star_class = None;
                self.carrier.on_carrier_jump(a, ts);
                self.squadron_carrier.on_carrier_jump(a, ts);
                if ts > self.last_carrier_ride && ts >= self.location.last_arrival && ts >= self.session.start && a.docked != Some(false) && !a.star_system.is_empty() {
                    self.journal_arrival_in_session = true;
                    self.location.clear_body();
                    self.survey_reference = None;
                    self.last_carrier_ride = ts;
                    self.journal_docking_in_scope = a.docked == Some(true);
                    self.location.on_arrival(a, ts, ArrivalKind::CarrierJump);
                    self.ship_follows(a, true);
                    self.history.jump(JumpRecord {
                        ts,
                        ship: self.aboard(),
                        system: a.star_system.clone(),
                        address: a.system_address,
                        pos: a.star_pos,
                        dist: 0.0,
                        fuel_used: 0.0,
                        carrier: true,
                    });
                    self.exobio.on_system(a.system_address);
                    self.exploration.enter_system(a.system_address, &a.star_system, a.star_pos, ts);
                    self.mining.leave_body();
                    self.feed(ts, "CarrierJump", format!("Carrier jumped to {}", a.star_system));
                }
            }
            Event::JetConeBoost(boost) if self.in_own_main_ship() && !self.location.hyperspace
                && self.journal_arrival_in_session && ts >= self.location.last_arrival.max(self.fleet.measurements.since)
                && boost.boost_value.is_finite() && boost.boost_value > 0. => {
                self.jet_cone_observation = Some((ts, boost.boost_value));
            }
            Event::StartJump(s) if s.jump_type == "Hyperspace" => {
                self.jet_cone_observation = None;
                let system = s.star_system.as_deref().unwrap_or_default().trim();
                let class = s.star_class.as_deref().unwrap_or_default();
                let duplicate = self.location.hyperspace && self.jump_started == ts
                    && self.jumping_to() == Some((system, class));
                self.location.clear_body();
                self.survey_reference = None;
                self.location.hyperspace = true;
                self.exploration.current = None;
                self.jump_started = ts;
                self.pending_star_address = s.system_address;
                self.pending_star_class = (!system.is_empty()).then(|| (system.to_owned(), class.to_owned()));
                if !duplicate && !system.is_empty() && !class.is_empty() {
                    self.star_class_alert(ts, system, class, alerts);
                }
            }
            Event::FSDTarget(t) => {
                self.location.fsd_target = Some(crate::location::FsdTarget {
                    name: t.name.clone(),
                    system_address: t.system_address,
                    star_class: t.star_class.clone(),
                    remaining_jumps: t.remaining_jumps_in_route,
                });
            }
            Event::SupercruiseEntry(s) => {
                self.survey_reference = None;
                self.observe_local_cruise(s);
                self.journal_docking_in_scope = false;
                self.location.on_supercruise_entry();
                self.mining.leave_body();
            }
            Event::SupercruiseExit(s) => {
                self.observe_local_cruise(s);
                self.location.on_supercruise_exit(s);
                self.reference_location(ts);
                self.mining.at_body(self.location.system_address, self.location.body_id);
            }
            Event::Docked(d) => {
                self.survey_reference = None;
                self.journal_docking_in_scope = true;
                self.location.clear_body();
                self.location.on_docked(d);
                if self.location.last_arrival.is_zero() {
                    self.journal_arrival_in_session = false;
                    self.exploration.current = None;
                }
                self.history.docks.push(DockRecord {
                    ts,
                    station: clean_station_name(&d.station_name),
                    station_type: d.station_type.clone(),
                    system: d.star_system.clone(),
                    market_id: d.market_id,
                });
                self.mining.end_session();
                let station = station_display_name(&d.station_name, d.station_name_localised.as_deref());
                self.feed(ts, "Docked", format!("Docked at {station} ({})", d.star_system));
            }
            Event::Undocked(u) => {
                self.journal_docking_in_scope = false;
                self.location.on_undocked();
                self.departure = Some(station_display_name(&u.station_name, u.station_name_localised.as_deref()).to_string()).filter(|s| !s.trim().is_empty());
                self.feed(ts, "Undocked", format!("Undocked from {}", station_display_name(&u.station_name, u.station_name_localised.as_deref())));
            }
            Event::DockingDenied(d) => {
                let reason = crate::location::denied_reason(d.reason.as_deref().unwrap_or_default());
                let station = station_display_name(&d.station_name, d.station_name_localised.as_deref());
                self.location.docking = None;
                self.feed(ts, "DockingDenied", format!("Docking denied at {station}: {reason}"));
                alerts.push_with(|| Alert::new(ts, AlertKind::Navigation, Priority::Normal, "Docking denied").detail(format!("{station}: {reason}")));
            }
            Event::DockingGranted(d) => {
                let station = station_display_name(&d.station_name, d.station_name_localised.as_deref());
                self.location.docking = Some(crate::location::DockingGrant { station: station.clone(), market_id: d.market_id, pad: d.landing_pad, at: ts });
                let detail = match d.landing_pad {
                    Some(pad) => format!("Pad {pad} · {station}"),
                    None => station,
                };
                self.feed(ts, "DockingGranted", format!("Docking granted: {detail}"));
                alerts.push_with(|| Alert::new(ts, AlertKind::Navigation, Priority::Normal, "Docking granted").detail(detail));
            }
            Event::DockingCancelled(_) | Event::DockingTimeout(_) => self.location.docking = None,
            Event::ApproachBody(b) if self.local_body(b.system_address, &b.star_system, ts) => {
                self.at_planet(ctx, &b.body, b.body_id);
                self.mining.at_body(b.system_address, self.location.body_id);
            }
            Event::LeaveBody(b) if self.local_body(b.system_address, &b.star_system, ts) => {
                // A delayed departure from A must not erase a later approach to B.
                if self.location.body_id.or(self.survey_reference.map(|r| r.1)).is_none_or(|id| id == b.body_id)
                    && self.survey_reference.is_none_or(|(_, _, at)| ts >= at) {
                    self.survey_reference = None;
                    self.location.clear_body();
                    self.mining.leave_body();
                }
            }
            Event::Touchdown(t) if self.local_body(t.system_address, &t.star_system, ts) => {
                self.at_planet(ctx, &t.body, t.body_id);
                self.location.landed = true;
                self.location.lat_lon = t.latitude.zip(t.longitude);
                self.mining.on_landing(t, true);
                // Back at a mining location the Rhino worked before (not when the ship lands itself, recalled).
                if t.player_controlled != Some(false) && let Some(site) = self.mining.returning() {
                    alerts.push_with(|| {
                        let n = site.key.location.unwrap_or_default();
                        let mined: Vec<String> = site.by_tonnes().iter().take(2).map(|(c, tonnes)| format!("{tonnes} t {c}")).collect();
                        let mined = mined.join(", ");
                        Alert::new(ts, AlertKind::Mining, Priority::Low, format!("Back at mining location {n}"))
                            .detail(format!("You refined {mined} here ({})", site.last.to_local_string("%d %b")))
                            .speak(format!("Mining location {n}. You refined {mined} here before."))
                    });
                }
            }
            Event::Liftoff(t) if self.local_body(t.system_address, &t.star_system, ts) => {
                self.at_planet(ctx, &t.body, t.body_id);
                self.location.lat_lon = None;
                self.location.landed = false;
                self.mining.on_landing(t, false);
            }
            Event::ApproachSettlement(s) => {
                self.location.settlement = Some(s.name_localised.clone().unwrap_or_else(|| s.name.clone()));
                self.location.settlement_pos = s.latitude.zip(s.longitude);
            }
            Event::Embark(e) => {
                if e.taxi && !self.location.in_passenger_ship() {
                    self.remember_ship_location(ts);
                }
                self.location.on_foot = false;
                self.location.in_srv = e.srv;
                self.location.in_taxi = e.taxi;
                self.location.journal_taxi = e.taxi;
                self.location.multicrew = e.multicrew;
                // Back aboard their own ship (not an SRV, a taxi or another commander's ship): it's where they are.
                if !e.srv && !self.location.in_passenger_ship() {
                    if let Some(id) = e.id.filter(|id| self.fleet.ships.contains_key(id)) {
                        self.fleet.select_ship(Some(id), ts);
                    }
                    self.fleet.left_at = None;
                }
            }
            Event::Disembark(d) => {
                self.location.on_foot = true;
                self.location.in_srv = false;
                self.location.in_taxi = false;
                self.location.journal_taxi = false;
                self.location.multicrew = d.multicrew;
                // Out of their own ship: it stays here while they walk, or ride and crew elsewhere.
                if !d.srv && !d.taxi && !self.location.in_passenger_ship() {
                    self.fleet.left_at = Some(ShipLocation {
                        system: Some(d.star_system.clone()).filter(|s| !s.is_empty()),
                        station: d.station_name.as_deref().filter(|_| d.on_station).map(clean_station_name),
                        market_id: d.market_id.filter(|_| d.on_station),
                        body: d.body.clone().filter(|_| !d.on_station),
                        updated: ts,
                        ..Default::default()
                    });
                }
                if d.on_planet && !d.on_station
                    && let Some(body_id) = d.body_id {
                        self.exploration.on_footfall(d.system_address, body_id);
                    }
            }
            Event::JoinACrew(c) => {
                let host = !c.captain.is_empty() && c.captain.eq_ignore_ascii_case(&self.cmdr.name);
                self.location.crew_role = if host { CrewRole::Host } else { CrewRole::Guest };
                // Their own ship stays where they were when they joined.
                if !host {
                    self.remember_ship_location(ts);
                }
                self.location.multicrew = true;
            }
            // Back to their own ship: the next arrival (Location) says where it is.
            Event::QuitACrew(_) => {
                self.location.multicrew = false;
                self.location.crew_role = CrewRole::Unknown;
            }
            Event::EndCrewSession(_) if self.location.crew_role == CrewRole::Host => {
                self.location.multicrew = false;
                self.location.crew_role = CrewRole::Unknown;
            }
            Event::CrewMemberJoins(_) if self.location.crew_role != CrewRole::Guest => {
                self.location.crew_role = CrewRole::Host;
            }
            Event::LaunchVessel(v) if v.vessel_type.as_deref()==Some("lander01")
                && v.player_controlled==Some(true) && self.location.crew_role!=CrewRole::Guest => {
                if let Some(ship)=self.fleet.current_mut() && ship.loadout_ts>=self.cmdr.last_login
                    && ts>=ship.loadout_ts && !ship.loadout_ts.is_zero(){
                    ship.nomad_launch=ts;
                }
            }
            Event::LaunchSRV(v) => {
                self.location.in_srv = true;
                self.location.srv_type = v.srv_type.clone();
                // Dropped from a hovering ship, the Rhino has no landing to name its mining location.
                if crate::context::Vehicle::from_srv_type(v.srv_type.as_deref()) == crate::context::Vehicle::Rhino
                    && let Some(body_id) = self.location.body_id
                {
                    self.mining.on_launch(ts, self.location.system_address, body_id);
                }
            }
            Event::DockSRV(_) | Event::SRVDestroyed(_) => {
                self.location.in_srv = false;
                self.location.srv_type = None;
                self.mining.on_srv_gone();
            }
            Event::LaunchFighter(f) if f.player_controlled.unwrap_or(false) => self.location.in_fighter = true,
            Event::DockFighter(_) | Event::FighterDestroyed(_) => self.location.in_fighter = false,
            Event::NavRoute(_) | Event::NavRouteClear(_) if ts >= self.route_evidence_at().max(self.session.start) => {
                self.retire_route();
                if matches!(event, Event::NavRouteClear(_)) {
                    self.route_clear_at = Some(ts);
                } else {
                    self.route_pending_at = Some(ts);
                }
            }
            Event::FuelScoop(f) if !self.location.in_passenger_ship() => {
                self.fleet.fuel_main = f.total;
                self.observe_journal_dashboard_fuel(ctx, "Total");
            }
            Event::RefuelAll(r) | Event::RefuelPartial(r) => {
                // Amount is fuel purchased, not the resulting main-tank reading.
                if self.in_own_main_ship() && r.amount.is_finite() && r.amount > 0. {
                    self.fleet.observe_dashboard_fuel(None, ts);
                }
                if self.aboard().is_some() && r.cost > 0 && r.amount.is_finite() && r.amount > 0.0 {
                    self.fleet.measurements.refuel = Some((ts, r.cost, r.amount));
                }
                self.money(ts, LedgerCategory::Fuel, -r.cost, format!("{:.1} t fuel", r.amount));
            }
            Event::ReservoirReplenished(r) if !self.location.in_passenger_ship() => {
                self.fleet.fuel_main = r.fuel_main;
                self.observe_journal_dashboard_fuel(ctx, "FuelMain");
                self.fleet.fuel_reservoir = r.fuel_reservoir;
            }
            Event::Died(d) => {
                let killers: Vec<String> = if d.killers.is_empty() {
                    d.killer_name_localised.clone().or_else(|| d.killer_name.clone()).into_iter().collect()
                } else {
                    d.killers.iter().map(|k| k.name.clone()).collect()
                };
                let lost = self.exploration.unsold_value() + self.exobio.unsold_value();
                self.history.deaths.push(DeathRecord { ts, ship: self.aboard(), system: self.location.system.clone(), killers: killers.clone() });
                self.financial.bounties.settle(ts, 0);
                self.financial.session_bounties.settle(ts, 0);
                self.financial.bonds.settle(ts, 0);
                self.financial.session_bonds.settle(ts, 0);
                self.exploration.on_death();
                self.exobio.on_death();
                self.passenger_death = self.location.in_passenger_ship();
                let title = if self.passenger_death {
                    "Died aboard another ship"
                } else {
                    self.inventory.cargo.items.clear();
                    "Ship destroyed"
                };
                self.feed(ts, "Died", format!("{title}{}", if killers.is_empty() { String::new() } else { format!(" by {}", killers.join(", ")) }));
                alerts.push_with(|| {
                    Alert::new(ts, AlertKind::Combat, Priority::Critical, title)
                        .detail(format!("Unsold data lost: about {} Cr", compact_credits(lost)))
                });
            }
            Event::Resurrect(r) => {
                self.money(ts, LedgerCategory::Rebuy, -r.cost, r.option.clone());
                self.passenger_death = false;
            }
            Event::Interdicted(i) => {
                let who = i.interdictor.clone().unwrap_or_else(|| "unknown".into());
                self.feed(ts, "Interdicted", format!("Interdicted by {who}"));
                alerts.push_with(|| {
                    Alert::new(ts, AlertKind::Combat, Priority::High, "Interdiction")
                        .detail(format!("By {who}{}", if i.is_player { " (player)" } else { "" }))
                });
            }
            Event::HullDamage(h) if !self.location.in_passenger_ship() => {
                self.fleet.on_hull_damage(h);
                if h.health < 0.25 && h.player_pilot.unwrap_or(true) {
                    alerts.push_with(|| {
                        Alert::new(ts, AlertKind::Combat, Priority::Critical, "Hull critical")
                            .detail(format!("Hull at {:.0}%", h.health * 100.0))
                            .speak("Warning. Hull integrity critical.")
                    });
                }
            }
            Event::BookTaxi(t) | Event::BookDropship(t) => self.money(ts, LedgerCategory::Taxi, -t.cost, "Transport"),

            // ---------------------------------------------------------------- ships
            Event::Loadout(l) if !self.location.in_passenger_ship() => {
                self.fleet.on_loadout(l, ctx.line, ts);
                if ts >= self.fitting_changed && self.fleet.current().is_some_and(|s|
                    s.id == l.ship_id && s.loadout_ts == ts && s.loadout_json.as_deref() == Some(ctx.line)) {
                    self.awaiting_loadout = false;
                }
            }
            Event::ShipyardBuy(b) => {
                // Named before the ship sold in part exchange leaves the fleet.
                self.name_ships();
                self.history.purchase(ts, b.ship_price);
                if let Some(id) = b.sell_ship_id {
                    self.history.ship_sold(id, b.sell_old_ship.as_deref().unwrap_or_default(), ts, b.sell_price);
                }
                let here = self.here_station();
                self.fleet.on_shipyard_buy(b, (&here.0, here.1.as_deref(), here.2), ts);
                let name = b.ship_type_localised.clone().unwrap_or_else(|| nexus_data::ships::ship_name(&b.ship_type));
                self.money(ts, LedgerCategory::Ships, -b.ship_price, format!("Bought {name}"));
                if let Some(p) = b.sell_price {
                    self.money(ts, LedgerCategory::Ships, p, "Sold old ship");
                }
            }
            Event::ShipyardNew(n) => {
                self.fleet.on_shipyard_new(n, ts);
                self.history.new_ship(n.new_ship_id, &n.ship_type);
            }
            Event::ShipyardSell(s) => {
                self.name_ships();
                self.history.ship_sold(s.sell_ship_id, &s.ship_type, ts, Some(s.ship_price));
                self.fleet.on_shipyard_sell(s);
                self.money(ts, LedgerCategory::Ships, s.ship_price, format!("Sold {}", nexus_data::ships::ship_name(&s.ship_type)));
            }
            Event::ShipyardSwap(s) => {
                self.name_ships();
                if let Some(id) = s.sell_ship_id {
                    self.history.ship_sold(id, s.sell_old_ship.as_deref().unwrap_or_default(), ts, None);
                }
                let here = self.here_station();
                self.fleet.on_shipyard_swap(s, (&here.0, here.1.as_deref(), here.2), ts);
            }
            Event::ShipyardTransfer(t) => {
                let here = self.here_station();
                self.fleet.on_shipyard_transfer(t, (&here.0, here.1.as_deref(), here.2), ts);
                self.money_for(ts, LedgerCategory::Ships, -t.transfer_price, "Ship transfer", crate::finance::Purpose::DeliveryFee);
            }
            Event::ShipyardRedeem(_) => {}
            Event::ShipRedeemed(r) => {
                let here = self.here_station();
                self.fleet.on_ship_redeemed(r, (&here.0, here.1.as_deref(), here.2), ts);
            }
            Event::StoredShips(s) => self.fleet.on_stored_ships(s, ts),
            Event::SetUserShipName(n) => self.fleet.on_set_name(n),
            Event::FetchRemoteModule(m) => {
                if let Some(st)=self.location.station.as_ref().filter(|_|self.location.docked && ts>=self.location.last_arrival)
                    && self.fleet.request_transfer(m,st.market_id,ts) {
                    let cost=m.transfer_cost.filter(|n|*n>=0);
                    self.fitting_expenses.push((ts,old_ship,cost.map(|n|n as u64)));
                    if let Some(fee)=cost { self.money_for(ts,LedgerCategory::Outfitting,-fee,"Module transfer", crate::finance::Purpose::DeliveryFee); }
                }
            }
            Event::StoredModules(m) => self.fleet.on_stored_modules(m, ts),
            Event::ModuleBuy(m) => {
                self.money(ts, LedgerCategory::Outfitting, -m.buy_price.unwrap_or(0), "Module bought");
                self.money(ts, LedgerCategory::Outfitting, m.sell_price.unwrap_or(0), "Module sold");
            }
            Event::ModuleBuyAndStore(m) => {
                self.money(ts, LedgerCategory::Outfitting, -m.buy_price.unwrap_or(0), "Module bought");
            }
            Event::ModuleSell(m) | Event::ModuleSellRemote(m) => {
                self.money(ts, LedgerCategory::Outfitting, m.sell_price.unwrap_or(0), "Module sold");
            }
            Event::ModuleStore(m) | Event::ModuleRetrieve(m) | Event::ModuleSwap(m) => {
                self.money_for(ts, LedgerCategory::Outfitting, -m.cost.unwrap_or(0), "Module storage", crate::finance::Purpose::DeliveryFee);
            }
            Event::Repair(r) | Event::RepairAll(r) => {
                if matches!(event, Event::RepairAll(_)) {
                    self.fleet.on_repair_all();
                }
                self.money(ts, LedgerCategory::Repairs, -r.cost.unwrap_or(0), "Repairs");
            }
            Event::BuyAmmo(c) | Event::RestockVehicle(c) => {
                self.money(ts, LedgerCategory::Ammo, -c.cost.unwrap_or(0), "Ammo/restock");
            }
            Event::BuyDrones(c) => {
                if let Some(ship) = self.aboard()
                    && ts >= self.session.start && !ts.is_zero()
                    && self.financial.limpet_receipt.is_none_or(|(last, _, _)| ts >= last)
                {
                    let price = match (c.count, c.total_cost) {
                        (Some(n), Some(cost)) if n > 0 && cost > 0 && cost % n == 0 => Some((cost / n) as u64),
                        _ => None,
                    };
                    self.financial.limpet_receipt = Some((ts, ship, price));
                }
                self.money(ts, LedgerCategory::Ammo, -c.total_cost.unwrap_or(0), "Limpets");
            }
            Event::SellDrones(c) => self.money(ts, LedgerCategory::Ammo, c.total_sale.unwrap_or(0), "Limpets sold"),
            Event::PayFines(c) | Event::PayBounties(c) | Event::PayLegacyFines(c) => {
                let mut paid = c.amount.unwrap_or_default().max(0);
                self.money(ts, LedgerCategory::Fines, -paid, "Fines/bounties paid");
                let bounty = matches!(event, Event::PayBounties(_));
                let issuer = c.faction.as_deref().map(str::trim).filter(|f| !f.is_empty());
                let all = matches!(event, Event::PayFines(_)) && c.all_fines == Some(true);
                // Legacy and unallocated payments cannot identify a particular modern debt.
                if paid > 0 && !matches!(event, Event::PayLegacyFines(_)) {
                    for item in &mut self.liabilities {
                        if item.at > ts || item.bounty != bounty ||
                            !issuer.map_or(all, |f| f.eq_ignore_ascii_case(&item.faction)) { continue; }
                        let applied = paid.min(item.remaining);
                        item.remaining -= applied;
                        paid -= applied;
                    }
                    self.liabilities.retain(|item| item.remaining > 0);
                }
            }

            // ---------------------------------------------------------------- exploration
            Event::Scan(s) => {
                if let Some(scan) = self.journal_scan(s, ctx) {
                    self.on_scan(&scan, ts, alerts);
                }
            }
            Event::FSSDiscoveryScan(f) => {
                let address = (f.system_address != 0).then_some(f.system_address)
                    .or_else(|| self.historical_scan_address(ctx, &f.system_name));
                if let Some(address) = address {
                    self.exploration.on_fss_discovery(f, address, ts);
                    self.feed(ts, "FSSDiscoveryScan", format!("Honk: {} bodies, {} non-body signals", f.body_count, f.non_body_count));
                    alerts.push_with(|| {
                        Alert::new(ts, AlertKind::Exploration, Priority::Low, format!("{} bodies detected", f.body_count))
                            .detail(format!("{} non-body signals", f.non_body_count))
                            .speak(format!("Discovery scan: {} bodies.", f.body_count))
                    });
                }
            }
            Event::FSSAllBodiesFound(f) if f.system_address != 0 => {
                self.exploration.on_all_bodies_found(f, ts);
                if f.system_address != 0 && f.count > 0 && self.objective_facts.scanned_systems.insert(f.system_address) {
                    self.objective_facts.scanned_at = self.objective_facts.scanned_at.max(ts);
                }
                let value = self.exploration.systems.get(&f.system_address).map(|s| s.value()).unwrap_or(0);
                self.feed(ts, "FSSAllBodiesFound", format!("{}: all {} bodies found", f.system_name, f.count));
                alerts.push_with(|| {
                    Alert::new(ts, AlertKind::Exploration, Priority::Low, "System scan complete")
                        .detail(format!("{} bodies, ~{} Cr", f.count, compact_credits(value)))
                });
            }
            Event::FSSBodySignals(b) | Event::SAASignalsFound(b)
                if has_journal_body_id(ctx, b.body_id) && self.body_matches(b.system_address, b.body_id, &b.body_name) => {
                self.on_body_signals(b, matches!(event, Event::SAASignalsFound(_)), ts, alerts);
            }
            Event::SAAScanComplete(s) if has_journal_body_id(ctx, s.body_id)
                && self.body_matches(s.system_address, s.body_id, &s.body_name) => {
                if self.exploration.on_saa_complete(s, ts) {
                    // Mapping another planet is evidence of work, not a change of location.
                    if self.local_body(s.system_address, "", ts) && self.location.body_id.is_none()
                        && self.location.body.is_none() && !self.location.docked {
                        self.survey_reference = Some((s.system_address, s.body_id, ts));
                    }
                    self.session.bodies_mapped += 1;
                    let b = &self.exploration.systems[&s.system_address].bodies[&s.body_id];
                    self.history.deed(ts, Deed::Map { first: b.was_mapped == Some(false), efficient: s.probes_used <= s.efficiency_target });
                    let efficient = s.probes_used <= s.efficiency_target;
                    self.feed(ts, "SAAScanComplete", format!("Mapped {} with {} probes{}", s.body_name, s.probes_used, if efficient { " (efficient)" } else { "" }));
                }
            }
            Event::FSSSignalDiscovered(f) if f.system_address != 0 => {
                let name = self.arrival_name(f.system_address).to_owned();
                self.exploration.on_fss_signal(f, &name, ts);
            }
            Event::NavBeaconScan(n) if n.system_address != 0 => {
                let name = self.arrival_name(n.system_address).to_owned();
                self.exploration.on_nav_beacon(n, &name, ts);
            }
            Event::CodexEntry(c) => {
                self.exploration.on_codex(c, ts);
                if c.is_new_entry.unwrap_or(false) {
                    let name = c.name_localised.clone().unwrap_or_else(|| c.name.clone());
                    self.feed(ts, "CodexEntry", format!("New codex entry: {name}"));
                    alerts.push_with(|| {
                        Alert::new(ts, AlertKind::Exploration, Priority::Normal, "New codex entry")
                            .detail(format!("{name} ({})", c.region_localised.clone().unwrap_or_default()))
                    });
                }
            }
            Event::ScanOrganic(o) => self.on_scan_organic(o, ts, alerts),
            Event::SellOrganicData(s) => {
                // The typed journal decoder defaults missing numbers to zero. Never turn
                // absent payout evidence into a zero-bonus receipt or remove the sample.
                if !s.bio_data.is_empty() && !serde_json::from_str::<serde_json::Value>(ctx.line).ok()
                    .and_then(|raw| raw["BioData"].as_array().map(|rows| rows.len() == s.bio_data.len()
                        && rows.iter().all(|r| r["Value"].is_i64() && r["Bonus"].is_i64())))
                    .unwrap_or(false)
                {
                    self.exobio.on_sell(&ev::SellOrganicData::default(), ts);
                    self.feed(ts, "SellOrganicData", "Incomplete biological sale amounts. Proceeds and remaining inventory unverified.".into());
                    return;
                }
                if !self.objective_facts.first_organic_sale(s, ts) {
                    return;
                }
                let before = self.exobio.sales.len();
                let total = self.exobio.on_sell(s, ts);
                if self.exobio.sales.len() == before && !s.bio_data.is_empty() {
                    self.feed(ts,"SellOrganicData","Invalid biological sale amounts. Proceeds and remaining inventory unverified.".to_owned());
                    return;
                }
                if !s.bio_data.is_empty() {
                    self.objective_facts.organic_proceeds = self.objective_facts.organic_proceeds.saturating_add(total);
                    self.objective_facts.organic_sale_at = self.objective_facts.organic_sale_at.max(ts);
                }
                {
                    let here = Here { system: &self.location.system, system_address: self.location.system_address, station_faction: self.location.station.as_ref().and_then(|s| s.faction.as_deref()) };
                    self.bgs.on_data_sale(BgsKind::Exobiology, total, ts, &here);
                }
                self.money(ts, LedgerCategory::Exobiology, total, format!("{} samples", s.bio_data.len()));
                let text = if s.bio_data.is_empty() {
                    "Sold exobiology data: the game logged the sale without its samples or their value".to_string()
                } else {
                    format!("Sold exobiology data: {} Cr", group_digits(total))
                };
                self.feed(ts, "SellOrganicData", text);
            }
            Event::MultiSellExplorationData(s) => {
                let names: Vec<String> = s.discovered.iter().map(|d| d.system_name.clone()).collect();
                self.exploration.on_sell(&names, s.total_earnings, ts);
                {
                    let here = Here { system: &self.location.system, system_address: self.location.system_address, station_faction: self.location.station.as_ref().and_then(|s| s.faction.as_deref()) };
                    self.bgs.on_data_sale(BgsKind::Exploration, s.total_earnings, ts, &here);
                }
                self.money(ts, LedgerCategory::Exploration, s.total_earnings, format!("{} systems", names.len()));
                self.feed(ts, "MultiSellExplorationData", format!("Sold cartographic data: {} Cr", group_digits(s.total_earnings)));
            }
            // A sale in the older form (journals from older versions of the game): counted as MultiSellExplorationData is.
            Event::SellExplorationData(s) => {
                self.exploration.on_sell(&s.systems, s.total_earnings, ts);
                {
                    let here = Here { system: &self.location.system, system_address: self.location.system_address, station_faction: self.location.station.as_ref().and_then(|s| s.faction.as_deref()) };
                    self.bgs.on_data_sale(BgsKind::Exploration, s.total_earnings, ts, &here);
                }
                self.money(ts, LedgerCategory::Exploration, s.total_earnings, format!("{} systems", s.systems.len()));
                self.feed(ts, "SellExplorationData", format!("Sold cartographic data: {} Cr", group_digits(s.total_earnings)));
            }

            // ---------------------------------------------------------------- trade & cargo
            Event::MarketBuy(b) => {
                let symbol = nexus_journal::companion::commodity_symbol(&b.kind);
                let before = self.inventory.cargo.count(&symbol);
                if !symbol.is_empty() && b.count > 0 && b.buy_price > 0 && b.buy_price.checked_mul(b.count) == Some(b.total_cost)
                    && self.clean_manifest(&symbol, ts)
                    && (before == 0 || self.purchased_cargo.get(&symbol) == Some(&(before, b.buy_price)))
                    && let Some(total) = before.checked_add(b.count) {
                    self.purchased_cargo.insert(symbol.clone(), (total, b.buy_price));
                }
                if !symbol.is_empty() && b.count > 0 && b.total_cost >= 0
                    && !self.session.start.is_zero() && ts >= self.session.start && self.session.end.is_none_or(|end| ts <= end) {
                    let line = self.financial.commodities.entry(symbol).or_default();
                    line.bought = line.bought.saturating_add(b.count);
                    line.spent = line.spent.saturating_add(b.total_cost);
                }
                self.inventory.cargo.adjust_at(ts, &b.kind, b.kind_localised.as_deref(), b.count, None);
                let name = b.kind_localised.clone().unwrap_or_else(|| b.kind.clone());
                self.money(ts, LedgerCategory::Trade, -b.total_cost, format!("Bought {} {}", b.count, name));
            }
            Event::MarketSell(s) => {
                let symbol = nexus_journal::companion::commodity_symbol(&s.kind);
                let matched = self.purchased_cargo.get(&symbol).copied().filter(|(qty,price)| {
                    self.clean_manifest(&symbol, ts) && s.count > 0 && s.count <= *qty && s.total_sale > 0
                        && s.stolen_goods != Some(true) && s.illegal_goods != Some(true) && s.black_market != Some(true)
                        && s.avg_price_paid.is_none_or(|p| p == *price)
                });
                if let Some((qty,price)) = matched {
                    self.purchased_cargo.insert(symbol.clone(), (qty - s.count, price));
                }
                let mined = self.inventory.cargo.accepts(ts) && s.count > 0 && s.avg_price_paid == Some(0)
                    && s.stolen_goods != Some(true)
                    && self.aboard().is_some()
                    && self.refined_cargo.get_mut(&symbol).is_some_and(|tonnes| {
                        if *tonnes < s.count {
                            return false;
                        }
                        *tonnes -= s.count;
                        true
                    });
                self.inventory.cargo.adjust_at(ts, &s.kind, s.kind_localised.as_deref(), -s.count, None);
                {
                    let here = Here { system: &self.location.system, system_address: self.location.system_address, station_faction: self.location.station.as_ref().and_then(|s| s.faction.as_deref()) };
                    self.bgs.on_market_sell(s, ts, &here);
                }
                let name = s.kind_localised.clone().unwrap_or_else(|| s.kind.clone());
                let basis = s.avg_price_paid.or_else(|| matched.map(|(_,price)| price)).filter(|price| s.count > 0 && s.total_sale > 0 && (*price > 0 || mined))
                    .and_then(|price| price.checked_mul(s.count));
                if !symbol.is_empty() && s.count > 0 && s.total_sale >= 0
                    && !self.session.start.is_zero() && ts >= self.session.start && self.session.end.is_none_or(|end| ts <= end) {
                    let line = self.financial.commodities.entry(symbol).or_default();
                    line.sold = line.sold.saturating_add(s.count);
                    line.gross = line.gross.saturating_add(s.total_sale);
                    if let Some(cost) = basis {
                        if s.avg_price_paid.is_none() { line.matched_purchase = line.matched_purchase.saturating_add(s.count); }
                        line.costed = line.costed.saturating_add(s.count);
                        line.basis = line.basis.saturating_add(cost);
                        line.margin = line.margin.saturating_add(s.total_sale.saturating_sub(cost));
                        if mined { line.mined = line.mined.saturating_add(s.count); }
                    } else {
                        line.unpriced = line.unpriced.saturating_add(s.total_sale);
                    }
                }
                let cat = match basis {
                    Some(cost) => {
                        let profit = s.total_sale.saturating_sub(cost);
                        self.history.deed(ts, Deed::Sale { tonnes: s.count, cost, profit, mined });
                        if mined { LedgerCategory::Mining } else { LedgerCategory::Trade }
                    }
                    None => LedgerCategory::CargoSales,
                };
                self.money(ts, cat, s.total_sale, format!("Sold {} {}", s.count, name));
                self.feed(ts, "MarketSell", format!("Sold {} {} for {} Cr", s.count, name, group_digits(s.total_sale)));
            }
            Event::CargoTransfer(event) if ts >= self.session.start => {
                let loc = &self.location;
                let carrier = loc.station.as_ref().filter(|s| {
                    self.journal_docked() && !loc.hyperspace && loc.system_address != 0
                        && s.market_id != 0 && s.system_address == loc.system_address
                        && s.system.eq_ignore_ascii_case(&loc.system) && ts >= loc.last_arrival
                        && self.history.docks.last().is_none_or(|d| d.ts <= loc.last_arrival
                            || (d.ts <= ts && d.market_id == s.market_id))
                        && (self.carrier.id == Some(s.market_id) || self.squadron_carrier.id == Some(s.market_id))
                }).map(|s| s.market_id);
                let mut lots = std::mem::take(&mut self.purchased_cargo);
                let eligible = !loc.in_srv && self.aboard().is_some() && self.inventory.cargo.accepts(ts);
                for item in &event.transfers {
                    let symbol = nexus_journal::companion::commodity_symbol(&item.kind);
                    if symbol.is_empty() || item.count <= 0 { continue; }
                    // Transfers may move mixed stock. A later equal manifest cannot prove its origin.
                    self.refined_cargo.remove(&symbol);
                    self.inventory.cargo.await_manifest(ts);
                    if loc.in_srv || item.direction.eq_ignore_ascii_case("ToSRV") {
                        self.inventory.srv_cargo.await_manifest(ts);
                    }
                    let Some(market_id) = carrier else { continue };
                    let tonnes = if item.direction.eq_ignore_ascii_case("ToCarrier") { item.count }
                        else if item.direction.eq_ignore_ascii_case("ToShip") && !loc.in_srv { -item.count }
                        else { continue };
                    let purchase_cost = lots.remove(&symbol).filter(|(qty,_)| eligible && tonnes > 0 && tonnes <= *qty
                        && event.transfers.iter().filter(|i| nexus_journal::companion::commodity_symbol(&i.kind) == symbol).count() == 1)
                        .and_then(|(_,price)| price.checked_mul(tonnes));
                    self.financial.carrier_movements.push(crate::finance::CarrierMovement {
                        at: ts, market_id, symbol, tonnes, purchase_cost,
                    });
                }
            }
            Event::Cargo(c) => {
                if let Some(inv) = &c.inventory {
                    if c.vessel == "SRV" {
                        self.inventory.srv_cargo.snapshot(inv, ts);
                    } else if !self.location.in_passenger_ship() {
                        self.inventory.cargo.snapshot(inv, ts);
                    }
                }
            }
            Event::CollectCargo(c) => self.inventory.cargo.adjust_at(ts, &c.kind, c.kind_localised.as_deref(), 1, c.mission_id),
            Event::EjectCargo(c) => {
                self.inventory.cargo.adjust_at(ts, &c.kind, c.kind_localised.as_deref(), -c.count.unwrap_or(1), c.mission_id)
            }
            Event::CargoDepot(d) => self.missions.on_cargo_depot(d),

            // ---------------------------------------------------------------- mining
            Event::ProspectedAsteroid(p) => {
                self.history.deed(ts, Deed::Prospected);
                let (sys, body) = (self.location.system.clone(), self.location.body.clone());
                self.mining.scope_session(
                    self.aboard(),
                    self.location.in_srv,
                    &sys,
                    body.as_deref(),
                    ts,
                );
                self.mining.on_prospected(p, ts, &sys, body.as_deref());
                if let Some(m) = p.motherlode_material_localised.as_ref().or(p.motherlode_material.as_ref()) {
                    let m = m.clone();
                    alerts.push_with(|| {
                        Alert::new(ts, AlertKind::Mining, Priority::High, "Motherlode!")
                            .detail(format!("{m} core ({})", p.content_localised.clone().unwrap_or_default()))
                            .speak(format!("Motherlode detected. {m}."))
                    });
                } else if p.remaining > 0.0 && let Some(best) = p.materials.iter().max_by(|a, b| a.proportion.total_cmp(&b.proportion))
                    && best.proportion >= 25.0 {
                        let name = best.name_localised.clone().unwrap_or_else(|| best.name.clone());
                        let prop = best.proportion;
                        alerts.push_with(|| {
                            Alert::new(ts, AlertKind::Mining, Priority::Normal, "Rich asteroid")
                                .detail(format!("{name} {prop:.0}%"))
                                .speak(format!("{name}, {prop:.0} percent"))
                        });
                    }
            }
            Event::MiningRefined(r) => {
                self.history.deed(ts, Deed::Refined);
                let (sys, body) = (self.location.system.clone(), self.location.body.clone());
                self.mining.scope_session(
                    self.aboard(),
                    self.location.in_srv,
                    &sys,
                    body.as_deref(),
                    ts,
                );
                self.mining.on_refined(r, ts, &sys, body.as_deref());
                // The Rhino's refinery: the tonne goes to the mining location this landing named. Where it came out is
                // only known live (Status.json); a replayed journal has no positions.
                if self.location.in_srv && let Some(body_id) = self.location.body_id {
                    let fix = if ctx.live { self.surface_fix(ts) } else { None };
                    let place = crate::mining::Place { system: &sys, system_address: self.location.system_address, body: body.as_deref().unwrap_or_default(), body_id };
                    self.mining.on_surface_refined(r, ts, place, fix);
                }
                if self.location.in_srv {
                    self.inventory.srv_cargo.adjust_at(ts, &r.kind, r.kind_localised.as_deref(), 1, None);
                } else {
                    let symbol = nexus_journal::companion::commodity_symbol(&r.kind);
                    let before = self.inventory.cargo.count(&symbol);
                    if self.inventory.cargo.accepts(ts) && !symbol.is_empty() && self.aboard().is_some() && self.refined_cargo.get(&symbol).copied().unwrap_or(0) == before {
                        self.refined_cargo.insert(symbol, before + 1);
                    }
                    self.inventory.cargo.adjust_at(ts, &r.kind, r.kind_localised.as_deref(), 1, None);
                }
            }
            Event::AsteroidCracked(_) => {
                self.history.deed(ts, Deed::Cracked);
                let (sys, body) = (self.location.system.clone(), self.location.body.clone());
                self.mining.scope_session(
                    self.aboard(),
                    self.location.in_srv,
                    &sys,
                    body.as_deref(),
                    ts,
                );
                self.mining.on_cracked(ts, &sys, body.as_deref());
            }
            Event::LaunchDrone(d) => {
                if self.mining.session.is_some()
                    || matches!(d.kind.as_str(), "Prospector" | "Collection")
                {
                    self.mining.scope_session(
                        self.aboard(),
                        self.location.in_srv,
                        &self.location.system,
                        self.location.body.as_deref(),
                        ts,
                    );
                    self.mining.on_drone(d, ts);
                }
            }

            // ---------------------------------------------------------------- materials & engineering
            Event::Materials(m) => self.inventory.materials.snapshot(m, ts),
            Event::MaterialCollected(m) => {
                if m.count>0 {self.record_material_source(&m.name,ts,false);}
                let cat = MaterialCategory::from_journal(&m.category);
                self.inventory.materials.adjust_at(ts, &m.name, cat, m.count, m.name_localised.as_deref());
            }
            Event::MaterialDiscarded(m) => {
                let cat = MaterialCategory::from_journal(&m.category);
                self.inventory.materials.adjust_at(ts, &m.name, cat, -m.count, m.name_localised.as_deref());
            }
            Event::MaterialTrade(t) => {
                let paid = MaterialCategory::from_journal(&t.paid.category);
                let recv = MaterialCategory::from_journal(&t.received.category);
                self.inventory.materials.adjust_at(ts, &t.paid.material, paid, -t.paid.quantity, t.paid.material_localised.as_deref());
                self.inventory.materials.adjust_at(ts,
                    &t.received.material,
                    recv,
                    t.received.quantity,
                    t.received.material_localised.as_deref(),
                );
            }
            Event::EngineerCraft(c) => {
                self.fleet.measurements.pending_craft = Some((ts, c.blueprint_name.clone(), c.level));
                for i in &c.ingredients {
                    if self.inventory.materials.category_of(&i.name).is_some() {
                        self.inventory.materials.adjust_at(ts, &i.name, None, -i.count, None);
                    } else {
                        self.inventory.cargo.adjust_at(ts, &i.name, i.name_localised.as_deref(), -i.count, None);
                    }
                }
                let what = c.module.clone().or_else(|| c.slot.clone()).unwrap_or_default();
                self.feed(ts, "EngineerCraft", format!("Engineered {} → {} G{}", what, c.blueprint_name, c.level));
            }
            Event::EngineerContribution(c) => {
                if let Some(m) = &c.material {
                    self.inventory.materials.adjust_at(ts, m, None, -c.quantity, None);
                }
                if let Some(cm) = &c.commodity {
                    self.inventory.cargo.adjust_at(ts, cm, None, -c.quantity, None);
                }
            }
            Event::Synthesis(s) => {
                for m in &s.materials {
                    self.inventory.materials.adjust_at(ts, &m.name, None, -m.count, None);
                }
            }
            Event::TechnologyBroker(t) => {
                for m in &t.materials {
                    let cat = m.category.as_deref().and_then(MaterialCategory::from_journal);
                    self.inventory.materials.adjust_at(ts, &m.name, cat, -m.count, m.name_localised.as_deref());
                }
                for c in &t.commodities {
                    self.inventory.cargo.adjust_at(ts, &c.name, c.name_localised.as_deref(), -c.count, None);
                }
            }
            Event::ScientificResearch(s) => self.inventory.materials.adjust_at(ts, &s.name, None, -s.count, None),

            // ---------------------------------------------------------------- odyssey
            Event::ShipLocker(s) if s.has_content() => {
                self.inventory.ship_locker.snapshot(s, ts);
            }
            Event::Backpack(b) if b.has_content() => {
                self.inventory.backpack.snapshot(b, ts);
            }
            Event::BackpackChange(c) => {
                for a in &c.added {
                    self.inventory.backpack.adjust(a, 1);
                }
                for r in &c.removed {
                    self.inventory.backpack.adjust(r, -1);
                }
            }
            Event::BuyMicroResources(m) => {
                self.money(ts, LedgerCategory::Materials, -m.price.unwrap_or(0), "Micro-resources bought")
            }
            Event::SellMicroResources(m) => {
                self.money(ts, LedgerCategory::Materials, m.price.unwrap_or(0), "Micro-resources sold")
            }
            Event::SuitLoadout(s) | Event::SwitchSuitLoadout(s) => {
                self.inventory.on_suit_loadout(s, true);
                self.inventory.selected_suit_at = ts;
                self.inventory.suit_loadouts_at = ts;
            }
            Event::CreateSuitLoadout(s) => {
                self.inventory.on_suit_loadout(s, false);
                self.inventory.suit_loadouts_at = ts;
            }
            Event::DeleteSuitLoadout(d) => self.inventory.on_delete_suit_loadout(d),
            Event::RenameSuitLoadout(r) => self.inventory.on_rename_suit_loadout(r),
            Event::LoadoutEquipModule(m) => self.inventory.on_loadout_module(m, true),
            Event::LoadoutRemoveModule(m) => self.inventory.on_loadout_module(m, false),
            Event::UpgradeSuit(u) | Event::UpgradeWeapon(u) => {
                self.money(ts, LedgerCategory::Outfitting, -u.cost, format!("Upgraded {} to G{}", u.name_localised.clone().unwrap_or_else(|| u.name.clone()), u.class));
            }
            Event::BuySuit(g) | Event::BuyWeapon(g) => {
                self.money(ts, LedgerCategory::Outfitting, -g.price, format!("Bought {}", g.name_localised.clone().unwrap_or_else(|| g.name.clone())));
            }
            Event::SellSuit(g) | Event::SellWeapon(g) => {
                self.money(ts, LedgerCategory::Outfitting, g.price, format!("Sold {}", g.name_localised.clone().unwrap_or_else(|| g.name.clone())));
            }

            // ---------------------------------------------------------------- missions & combat
            Event::Missions(m) => self.missions.on_snapshot(m, ts),
            Event::MissionAccepted(a) => {
                let (sys, station) = (self.location.system.clone(), self.location.station.as_ref().map(|s| s.name.clone()));
                self.missions.on_accepted(a, ts, &sys, station.as_deref());
                self.feed(ts, "MissionAccepted", format!("Accepted: {}", a.localised_name.clone().unwrap_or_else(|| a.name.clone())));
            }
            Event::MissionCompleted(c) => {
                if let Ok(raw)=serde_json::from_str::<serde_json::Value>(ctx.line)
                    && let Some(items)=raw["MaterialsReward"].as_array(){
                    for reward in items {
                        if let Some(name)=reward["Name"].as_str() && reward["Count"].as_u64().is_some_and(|n|n>0){
                            self.record_material_source(name,ts,true);
                        }
                    }
                }
                {
                    let (cur_addr, cur_name, visited) = (self.location.system_address, &self.location.system, &self.history.visited);
                    self.bgs.on_mission_completed(c, ts, |addr| {
                        if addr == cur_addr { cur_name.clone() } else { visited.get(&addr).map(|v| v.name.clone()).unwrap_or_default() }
                    });
                }
                let reward = self.missions.on_completed(c, ts).unwrap_or(0);
                self.session.missions_completed += 1;
                let title = c.localised_name.clone().unwrap_or_else(|| c.name.clone());
                self.money(ts, LedgerCategory::Missions, reward, title.clone());
                if let Some(d) = c.donated {
                    self.money(ts, LedgerCategory::Missions, -d, "Donation");
                }
                self.feed(ts, "MissionCompleted", format!("Completed: {} (+{} Cr)", title, group_digits(reward)));
            }
            Event::MissionFailed(m) | Event::MissionAbandoned(m) => {
                if let Some(f) = self.missions.active.get(&m.mission_id).map(|x| x.faction.clone()) {
                    let here = Here { system: &self.location.system, system_address: self.location.system_address, station_faction: None };
                    self.bgs.on_mission_failed(&f, ts, &here);
                }
                let outcome = if matches!(event, Event::MissionFailed(_)) { MissionOutcome::Failed } else { MissionOutcome::Abandoned };
                self.missions.on_ended(m, outcome, ts);
            }
            Event::MissionRedirected(r) => {
                if let Some(m) = self.missions.on_redirected(r) {
                    let text = format!("{} — check destination in game · {}", m.title,
                        m.destination_label());
                    self.feed(ts, "MissionRedirected", text.clone());
                    alerts.push_with(|| {
                        Alert::new(ts, AlertKind::Missions, Priority::Normal, "Mission redirected").detail(text)
                    });
                }
            }
            Event::Bounty(b) => {
                self.financial.bounties.earn(ts, b.total_reward.or(b.reward).unwrap_or(0));
                self.financial.session_bounties.earn(ts, b.total_reward.or(b.reward).unwrap_or(0));
                self.session.kills += 1;
                self.history.deed(ts, Deed::Kill { reward: b.total_reward.or(b.reward).unwrap_or(0), bond: false });
                let done = self.missions.on_bounty(b,if self.journal_arrival_in_session && !self.location.hyperspace {&self.location.system}else{""},ts);
                for id in done {
                    if let Some(m) = self.missions.active.get(&id) {
                        let text = format!("{} for {}", m.title, m.faction);
                        alerts.push_with(|| {
                            Alert::new(ts, AlertKind::Missions, Priority::High, "Massacre target count reached · verify in game")
                                .detail(text.clone())
                                .speak("Massacre target count reached · verify in game.")
                        });
                    }
                }
            }
            Event::FactionKillBond(k) | Event::CapShipBond(k) => {
                self.financial.bonds.earn(ts, k.reward);
                self.financial.session_bonds.earn(ts, k.reward);
                let loc = &self.location;
                if self.journal_arrival_in_session && !loc.hyperspace && loc.system_address != 0
                    && !loc.system.trim().is_empty() && ts >= loc.last_arrival && loc.last_arrival >= self.session.start
                    && k.reward > 0 && !k.awarding_faction.trim().is_empty() && !k.victim_faction.trim().is_empty()
                {
                    self.financial.conflict_awards.push(crate::finance::ConflictAward {
                        at: ts, address: loc.system_address, system: loc.system.clone(),
                        issuer: k.awarding_faction.clone(), victim: k.victim_faction.clone(), reward: k.reward,
                    });
                }
                self.session.kills += 1;
                self.history.deed(ts, Deed::Kill { reward: k.reward, bond: true });
            }
            Event::RedeemVoucher(r) => {
                {
                    let here = Here { system: &self.location.system, system_address: self.location.system_address, station_faction: None };
                    self.bgs.on_redeem_voucher(r, ts, &here);
                }
                let cat = match r.kind.to_ascii_lowercase().as_str() {
                    "bounty" => LedgerCategory::Bounties,
                    "combatbond" => LedgerCategory::CombatBonds,
                    "codex" | "scannable" => LedgerCategory::Exploration,
                    _ => LedgerCategory::Other,
                };
                match cat {
                    LedgerCategory::Bounties => {
                        self.financial.bounties.settle(ts, r.amount);
                        self.financial.session_bounties.settle(ts, r.amount);
                    }
                    LedgerCategory::CombatBonds => {
                        self.financial.bonds.settle(ts, r.amount);
                        self.financial.session_bonds.settle(ts, r.amount);
                    }
                    _ => {}
                }
                self.money(ts, cat, r.amount, format!("{} voucher", r.kind));
            }

            // ---------------------------------------------------------------- carrier
            Event::CarrierStats(s) => {
                if let Some(c) = self.carrier_for(s.carrier_type.as_deref(), s.carrier_id) {
                    c.on_stats(s, ts);
                }
            }
            Event::CarrierBuy(b) => {
                let squadron = b.carrier_type.as_deref() == Some("SquadronCarrier");
                if let Some(c) = self.carrier_for(b.carrier_type.as_deref(), b.carrier_id) {
                    c.on_buy(b, ts);
                }
                self.money(ts, LedgerCategory::Carrier, -b.price, if squadron { "Squadron carrier purchased" } else { "Fleet carrier purchased" });
            }
            Event::CarrierJumpRequest(r) => {
                let squadron = CarrierKind::of(r.carrier_type.as_deref(), r.carrier_id, self.squadron_carrier.id) == Some(CarrierKind::Squadron);
                if self.carrier_for(r.carrier_type.as_deref(), r.carrier_id).is_some_and(|c| c.on_jump_request(r, ts)) {
                    let what = if squadron { "Squadron carrier" } else { "Carrier" };
                    let when = r.departure_time.as_deref().and_then(Timestamp::parse).map(|t| format!("scheduled departure {}", t.to_local_string("%H:%M")))
                        .unwrap_or_else(|| "departure time unknown".into());
                    self.feed(ts, "CarrierJumpRequest", format!("{what} jump to {} ({when})", r.system_name));
                    alerts.push_with(|| {
                        Alert::new(ts, AlertKind::Carrier, Priority::Normal, format!("{what} jump scheduled"))
                            .detail(format!("{} — {when}", r.system_name))
                    });
                }
            }
            Event::CarrierJumpCancelled(c) => {
                if let Some(k) = self.carrier_for(c.carrier_type.as_deref(), c.carrier_id) {
                    k.on_jump_cancelled(c, ts);
                }
            }
            Event::CarrierLocation(l) => {
                if let Some(c) = self.carrier_for(l.carrier_type.as_deref(), l.carrier_id) {
                    c.on_location(l, ts);
                }
            }
            Event::CarrierFinance(f) => {
                if let Some(c) = self.carrier_for(f.carrier_type.as_deref(), f.carrier_id) {
                    c.on_finance(f, ts);
                }
            }
            Event::CarrierBankTransfer(t) => {
                let squadron = CarrierKind::of(t.carrier_type.as_deref(), t.carrier_id, self.squadron_carrier.id) == Some(CarrierKind::Squadron);
                if let Some(c) = self.carrier_for(t.carrier_type.as_deref(), t.carrier_id) {
                    c.on_bank_transfer(t,ts);
                }
                // Credits on the commander's own carrier stay theirs; a squadron carrier's are the squadron's.
                let amount = t.withdraw.unwrap_or(0) - t.deposit.unwrap_or(0);
                let (cat, note) = match (squadron, amount < 0) {
                    (false, true) => (LedgerCategory::Transfer, "Deposited to carrier"),
                    (false, false) => (LedgerCategory::Transfer, "Withdrew from carrier"),
                    (true, true) => (LedgerCategory::Carrier, "Deposited to the squadron carrier"),
                    (true, false) => (LedgerCategory::Carrier, "Withdrew from the squadron carrier"),
                };
                self.money_for(ts, cat, amount, note, crate::finance::Purpose::CarrierTransfer);
                if let Some(balance) = t.player_balance.filter(|v|*v>=0)
                    && ts>=self.history.credit_observed_at && self.history.credit_adjusted_at.is_none_or(|at|ts>=at) {
                    self.cmdr.credits = balance;
                    self.history.credit_sample(ts, balance);
                }
            }
            Event::CarrierDepositFuel(d) => {
                if let Some(c) = self.carrier_for(d.carrier_type.as_deref(), d.carrier_id) {
                    c.on_deposit_fuel(d,ts);
                }
            }
            Event::CarrierTradeOrder(o) => {
                if let Some(c) = self.carrier_for(o.carrier_type.as_deref(), o.carrier_id) {
                    c.on_trade_order(o, ts);
                }
            }
            Event::CarrierNameChange(n) => {
                if let Some(c) = self.carrier_for(n.carrier_type.as_deref(), n.carrier_id) {
                    c.on_name_change(n);
                }
            }
            Event::CarrierCrewServices(s) => {
                if let Some(c) = self.carrier_for(s.carrier_type.as_deref(), s.carrier_id) {
                    c.on_crew_services(s);
                }
            }
            Event::CarrierDecommission(d) => {
                let name = self.carrier_for(d.carrier_type.as_deref(), d.carrier_id).map(|c| {
                    c.on_decommission(d, ts);
                    if c.name.is_empty() { c.callsign.clone() } else { c.name.clone() }
                });
                if let Some(name) = name {
                    let when = Timestamp(d.scrap_time).to_local_string("%d %b %H:%M");
                    self.feed(ts, "CarrierDecommission", format!("Decommissioning {name}: scrapped {when}, refund {} Cr", group_digits(d.scrap_refund)));
                }
            }
            Event::CarrierCancelDecommission(d) => {
                if let Some(c) = self.carrier_for(d.carrier_type.as_deref(), d.carrier_id) {
                    c.on_cancel_decommission(d);
                }
                self.feed(ts, "CarrierCancelDecommission", "Carrier decommission cancelled".into());
            }

            // ---------------------------------------------------------------- colonisation
            Event::ColonisationConstructionDepot(d) => {
                // Only the station you're docked at says where a depot is: a snapshot is never pinned on wherever
                // you happen to be.
                let docked_at = self.location.station.as_ref().filter(|_| self.journal_docked());
                self.colonisation.on_depot(d, ts, docked_at, &self.location);
            }
            Event::ColonisationContribution(c) => {
                self.colonisation.on_contribution(c);
                let tons: i64 = c.contributions.iter().map(|x| x.amount).sum();
                if tons > 0 {
                    self.history.deed(ts, Deed::ColonisationContribution { tonnes: tons });
                }
                self.feed(ts, "ColonisationContribution", format!("Delivered {tons} t to construction"));
            }
            Event::ColonisationSystemClaim(c) => {
                if self.colonisation.on_claim(c, ts) {
                    self.history.deed(ts, Deed::ColonisationClaim);
                }
            }
            Event::ColonisationSystemClaimRelease(c) => self.colonisation.on_claim_release(c, ts),
            Event::ColonisationBeaconDeployed(c) => self.colonisation.on_beacon(c, ts),

            Event::CommitCrime(c) => {
                let here = Here { system: &self.location.system, system_address: self.location.system_address, station_faction: None };
                self.bgs.on_crime(c, ts, &here);
                for (bounty, amount) in [(false, c.fine), (true, c.bounty)] {
                    let Some(amount) = amount.filter(|n| *n > 0) else { continue };
                    let loc = &self.location;
                    let mut location = loc.system.clone();
                    if loc.docked && let Some(s) = &loc.station {
                        location.push_str(&format!(" / {}", s.display_name()));
                    } else if let Some(name) = &self.departure {
                        location.push_str(&format!(" / departing {name}"));
                    }
                    let item = Liability {
                        faction: if c.faction.trim().is_empty() { "Unknown issuer".into() } else { c.faction.trim().into() },
                        offense: c.crime_type.clone(), location, at: ts, bounty, incurred: amount, remaining: amount
                    };
                    alerts.push_with(|| Alert::new(ts, AlertKind::Commander, Priority::High, item.label())
                        .detail("Check Transactions and local authority services for settlement.")
                        .speak(format!("{} incurred. {amount} credits. {}", if bounty {"Bounty"} else {"Fine"}, item.faction)));
                    self.liabilities.push(item);
                }
            }
            Event::Statistics(s) => {
                self.cmdr.observe_statistics(s, ts);
            }
            Event::ReceiveText(_) | Event::Friends(_) => {}
            _ => {}
        }
        if self.fleet.current_ship_id != old_ship || self.awaiting_loadout
            || matches!(event, Event::Location(_) | Event::FSDJump(_) | Event::CarrierJump(_) | Event::LoadGame(_)
                | Event::Loadout(_) | Event::Docked(_) | Event::Shutdown(_) | Event::Disembark(_) | Event::Died(_))
        {
            self.jet_cone_observation = None;
            self.ship_target = None;
            self.defensive_status = None;
            self.prev_flags = 0;
            self.attack_warning = None;
        }
        if self.fleet.current_ship_id != old_ship {
            self.refined_cargo.clear();
            self.purchased_cargo.clear();
            self.mining.end_session();
        } else if !self.refined_cargo.is_empty() || !self.purchased_cargo.is_empty() {
            self.check_refined_cargo();
        }
        if matches!(event, Event::Embark(_) | Event::Disembark(_) | Event::JoinACrew(_) | Event::QuitACrew(_)
            | Event::CrewMemberJoins(_) | Event::EndCrewSession(_)
            | Event::LaunchSRV(_) | Event::DockSRV(_) | Event::SRVDestroyed(_)
            | Event::DockFighter(_) | Event::FighterDestroyed(_) | Event::Location(_) | Event::Loadout(_)
            | Event::ShipyardNew(_) | Event::ShipyardSwap(_) | Event::Shutdown(_))
            || matches!(event, Event::Music(_) if self.at_main_menu)
            || matches!(event, Event::LaunchFighter(f) if f.player_controlled == Some(true))
        {
            self.fleet.dashboard_fuel_context(self.in_own_main_ship(), ts);
        }
        // Which ship what follows belongs to, and what the ships are called now.
        self.history.set_aboard(ts, self.aboard(), self.credited_ship());
        if matches!(event, Event::LoadGame(_) | Event::Loadout(_) | Event::ShipyardNew(_) | Event::ShipyardSwap(_) | Event::SetUserShipName(_) | Event::StoredShips(_) | Event::ShipRedeemed(_)) {
            self.name_ships();
        }
    }

    pub fn in_own_main_ship(&self) -> bool {
        let loc = &self.location;
        self.fleet.current_ship_id.is_some() && self.fleet.left_at.is_none()
            && !loc.on_foot && !loc.in_srv && !loc.in_fighter && !loc.in_passenger_ship()
            && !self.at_main_menu && !self.game_stopped()
    }

    fn observe_journal_dashboard_fuel(&mut self, ctx: &EventCtx<'_>, field: &str) {
        if self.fleet.measurements.fuel_own_cockpit && self.in_own_main_ship() {
            // The existing typed events default omitted numbers to zero.
            let reported = serde_json::from_str::<serde_json::Value>(ctx.line).ok()
                .and_then(|raw| raw[field].as_f64());
            self.fleet.observe_dashboard_fuel(reported, ctx.ts);
        }
    }

    /// The commander's own ship they're in: None on foot, in a taxi or a dropship, or crewing another commander's ship.
    /// In its SRV or its fighter, the ship that carries them.
    pub fn aboard(&self) -> Option<u64> {
        let l = &self.location;
        if l.on_foot || l.in_passenger_ship() { None } else { self.fleet.current_ship_id }
    }

    /// The commander's own ship what they do counts for: the one they're in, or the one they stepped out of while
    /// they're on foot beside it (on its planet, or at the station it's docked at). None in a taxi or a dropship,
    /// crewing another commander's ship, or on foot somewhere else.
    pub fn credited_ship(&self) -> Option<u64> {
        if let Some(id) = self.aboard() {
            return Some(id);
        }
        let l = &self.location;
        let left = self.fleet.left_at.as_ref()?;
        if !l.on_foot || l.in_passenger_ship() || left.system.as_deref() != Some(l.system.as_str()) {
            return None;
        }
        let nearby = match left.market_id {
            Some(market) => market != 0 && l.station.as_ref().is_some_and(|s| s.market_id == market),
            None => left.body.as_ref().is_some_and(|b| l.body.as_ref() == Some(b)),
        };
        nearby.then_some(self.fleet.current_ship_id).flatten()
    }

    /// Writes down what each ship in the fleet is and is called, so a ship sold later keeps its name in the history.
    fn name_ships(&mut self) {
        for s in self.fleet.ships.values() {
            self.history.name_ship(s.id, &s.ship_type, &s.type_name, &s.name, &s.ident);
        }
    }

    fn star_class_alert(&mut self, ts: Timestamp, system: &str, class: &str, alerts: &mut Alerts) {
        let scoopable = nexus_data::exploration::is_scoopable(class);
        let desc = nexus_data::exploration::star_description(class);
        let fuel_frac = self
            .fleet
            .current()
            .filter(|s| !self.location.in_passenger_ship() && s.fuel_main_capacity > 0.0)
            .map(|s| self.fleet.fuel_main / s.fuel_main_capacity)
            .unwrap_or(1.0);
        if matches!(class, "N" | "H") || class.starts_with('D') {
            alerts.push_with(|| {
                Alert::new(ts, AlertKind::Navigation, if class == "N" { Priority::High } else { Priority::Normal }, format!("Next: {desc}"))
                    .detail(system.to_string())
                    .speak(format!("Caution, {desc} ahead."))
            });
        } else if !scoopable && fuel_frac < 0.5 {
            alerts.push_with(|| {
                Alert::new(ts, AlertKind::Navigation, Priority::High, "Next star is not scoopable")
                    .detail(format!("{system} — {desc}; fuel {:.0}%", fuel_frac * 100.0))
                    .speak("Warning. Next star is not scoopable.")
            });
        }
    }

    fn historical_scan_address(&self, ctx: &EventCtx<'_>, name: &str) -> Option<u64> {
        let loc = &self.location;
        (!ctx.live && self.journal_arrival_in_session && loc.last_arrival >= self.session.start
            && loc.system_address != 0 && !name.is_empty() && name == loc.system)
            .then_some(loc.system_address)
    }

    fn arrival_name(&self, address: u64) -> &str {
        if address != 0 && self.journal_arrival_in_session && self.location.last_arrival >= self.session.start
            && address == self.location.system_address
        {
            &self.location.system
        } else {
            ""
        }
    }

    fn journal_scan<'a>(&self, scan: &'a ev::Scan, ctx: &EventCtx<'_>) -> Option<std::borrow::Cow<'a, ev::Scan>> {
        use std::borrow::Cow;
        if scan.body_name.trim().is_empty() || !has_journal_body_id(ctx, scan.body_id) {
            return None;
        }
        if scan.system_address != 0 {
            if !self.body_matches(scan.system_address, scan.body_id, &scan.body_name) {
                return None;
            }
            let name = self.arrival_name(scan.system_address);
            let known = self.exploration.systems.get(&scan.system_address);
            if !scan.star_system.is_empty() && ((!name.is_empty() && !name.eq_ignore_ascii_case(&scan.star_system))
                || known.is_some_and(|s| !s.name.is_empty() && !s.name.eq_ignore_ascii_case(&scan.star_system)))
                || known.and_then(|s| s.bodies.get(&scan.body_id)).is_some_and(|b| b.has_scan && b.scanned > ctx.ts)
            {
                return None;
            }
            return Some(if scan.star_system.is_empty() && !name.is_empty() {
                Cow::Owned(ev::Scan { star_system: name.to_owned(), ..scan.clone() })
            } else {
                Cow::Borrowed(scan)
            });
        }
        let name = &self.location.system;
        let address = self.historical_scan_address(ctx, name)?;
        let known_body = self.exploration.systems.get(&address)
            .and_then(|system| system.bodies.get(&scan.body_id));
        let matches_body = known_body.is_some_and(|body| body.name == scan.body_name);
        let matches_named_system = scan.star_system == *name
            && (scan.body_name == *name || scan.body_name.strip_prefix(name).is_some_and(|suffix| suffix.starts_with(' ')));
        if (!scan.star_system.is_empty() && scan.star_system != *name)
            || (known_body.is_some() && !matches_body)
            || (!matches_body && !matches_named_system)
        {
            return None;
        }
        Some(Cow::Owned(ev::Scan { system_address: address, star_system: name.clone(), ..scan.clone() }))
    }

    fn on_scan(&mut self, s: &ev::Scan, ts: Timestamp, alerts: &mut Alerts) {
        // A nav beacon's data is someone else's scan.
        let new = s.scan_type != "NavBeaconDetail"
            && !self.exploration.systems.get(&s.system_address).and_then(|sys| sys.bodies.get(&s.body_id)).is_some_and(|b| b.has_scan && b.scan_type != "NavBeaconDetail");
        let (addr, id) = self.exploration.on_scan(s, ts);
        self.session.bodies_scanned += 1;
        let Some(sys) = self.exploration.systems.get(&addr) else { return };
        let Some(body) = sys.bodies.get(&id) else { return };
        if new && matches!(body.kind, BodyKind::Star | BodyKind::Planet) {
            self.history.deed(ts, Deed::Scan { first: body.first_discovery() });
        }
        if !body.has_scan {
            return;
        }
        let high_value = is_high_value(body, alerts.high_value_threshold).then_some(Interest::HighValue);
        let mut labels = Vec::new();
        for reason in notable_kinds(body).chain(high_value) {
            let newly_notable = self.scan_alert_reasons.insert((addr, id, reason));
            if newly_notable && alerts.enabled {
                labels.push(reason.label());
            }
        }
        if !labels.is_empty() {
            let short = body.short_name(&sys.name).to_string();
            let label = labels.join(", ");
            let value = body.value.mapped;
            alerts.push(
                Alert::new(ts, AlertKind::Exploration, Priority::High, format!("{short}: {label}"))
                    .detail(format!(
                        "Mapped value ~{} Cr{}",
                        compact_credits(value),
                        if body.first_discovery() { " · first discovery" } else { "" }
                    ))
                    .speak(format!("{label}. Worth about {} when mapped.", spoken_credits(value))),
            );
        }
    }

    fn on_body_signals(&mut self, b: &ev::BodySignals, dss: bool, ts: Timestamp, alerts: &mut Alerts) {
        let Some(bio) = self.exploration.on_body_signals(b, dss, ts) else { return };
        if bio == 0 {
            return;
        }
        let short = b.body_name.strip_prefix(&self.location.system).map(str::trim).unwrap_or(&b.body_name).to_string();
        // What the prediction engine expects there (computed by exploration.on_body_signals).
        let populated = self.location.system_address == b.system_address && self.location.info.population > 0;
        let (likely, expected) = self
            .exploration
            .systems
            .get(&b.system_address)
            .and_then(|s| s.bodies.get(&b.body_id))
            .map(|body| {
                let bonus = nexus_data::bio_predict::first_logged_bonus_likely(body.was_footfalled, populated, None);
                let names: Vec<String> = body.likely_species().iter().take(3).map(|p| p.species.clone()).collect();
                (names, body.predicted_value(bonus))
            })
            .unwrap_or_default();
        if dss && !b.genuses.is_empty() {
            let genera: Vec<String> =
                b.genuses.iter().map(|g| g.genus_localised.clone().unwrap_or_else(|| g.genus.clone())).collect();
            self.feed(ts, "SAASignalsFound", format!("{short}: {}", genera.join(", ")));
            alerts.push_with(|| {
                Alert::new(ts, AlertKind::Exobiology, if expected >= 20_000_000 { Priority::High } else { Priority::Normal }, format!("{short}: {bio} biological"))
                    .detail(format!("{}{}", genera.join(", "), if expected > 0 { format!(" · ≈{} Cr", compact_credits(expected)) } else { String::new() }))
                    .speak(if expected > 0 { format!("{} genera mapped. Worth about {}.", genera.len(), spoken_credits(expected)) } else { format!("{} genera mapped.", genera.len()) })
            });
        } else {
            self.feed(ts, "FSSBodySignals", format!("{short}: {bio} biological signals"));
            alerts.push_with(|| {
                Alert::new(ts, AlertKind::Exobiology, if expected >= 20_000_000 { Priority::High } else { Priority::Normal }, format!("{short}: {bio} biological signals"))
                    .detail(if likely.is_empty() { String::new() } else { format!("Likely {} · ≈{} Cr", likely.join(", "), compact_credits(expected)) })
                    .speak(if expected > 0 { format!("{bio} biological signals on {}. Likely worth {}.", spoken_body(&short), spoken_credits(expected)) } else { format!("{bio} biological signals on {}", spoken_body(&short)) })
            });
        }
    }

    fn on_scan_organic(&mut self, o: &ev::ScanOrganic, ts: Timestamp, alerts: &mut Alerts) {
        if o.system_address == 0 || o.species.is_empty() {
            return;
        }
        let here = self.location.system_address == o.system_address;
        let at_body = here && self.location.body_id == Some(o.body);
        let pos = self.status.as_ref().filter(|s| {
            at_body && self.journal_arrival_in_session && !self.location.hyperspace
                && self.location.last_arrival >= self.session.start && s.timestamp >= self.location.last_arrival
                && !s.timestamp.is_zero() && (0..=5).contains(&ts.secs_since(s.timestamp))
                && s.body_name.as_ref().is_some_and(|name| self.location.body.as_ref() == Some(name))
        }).and_then(|s| s.lat_lon());
        let populated = here && self.location.info.population > 0;
        let (system, body_name, unfootfalled) = {
            let sys = self.exploration.systems.get(&o.system_address);
            let body = sys.and_then(|s| s.bodies.get(&o.body));
            (
                sys.map(|s| s.name.clone()).or_else(|| here.then(|| self.location.system.clone())).unwrap_or_default(),
                body.map(|b| b.name.clone()).or_else(|| self.location.body.clone().filter(|_| at_body)).unwrap_or_default(),
                body.and_then(|b| b.was_footfalled),
            )
        };
        // First-logged bonus (5x): unpopulated system, nobody on the body at our first scan, and the latest
        // ScanOrganic.WasLogged not true. WasLogged false alone is no proof (checked against Vista Genomics sales).
        let bonus = nexus_data::bio_predict::first_logged_bonus_likely(unfootfalled, populated, o.was_logged);
        let outcome = self.exobio.on_scan_organic(o, ts, pos, &system, &body_name, bonus);
        if matches!(outcome, ScanOutcome::Ignored) {
            return;
        }
        let species = o.species_localised.clone().unwrap_or_else(|| o.species.clone());
        // mark on the body
        if let Some(body) = self.exploration.systems.get_mut(&o.system_address).and_then(|s| s.bodies.get_mut(&o.body)) {
            if body.organics.is_empty() && !body.prediction_at.is_zero() && body.prediction_at < ts
                && !body.predictions.is_empty() {
                let mut ranked: Vec<_> = body.predictions.iter().map(|p| (p.species.clone(), p.likelihood)).collect();
                ranked.sort_by(|a,b| b.1.total_cmp(&a.1));
                body.before_sampling = Some(Box::new(crate::exploration::PredictionSnapshot {
                    at: body.prediction_at, dss: !body.genus_symbols.is_empty(), ranked,
                }));
            }
            let genus = o.genus_localised.clone().unwrap_or_default();
            let entry = match body.organics.iter().position(|x| x.species_symbol == o.species) {
                Some(i) => &mut body.organics[i],
                None => {
                    body.organics.push(crate::exploration::OrganicSpecies {
                        genus,
                        genus_symbol: o.genus.clone(),
                        species: species.clone(),
                        variant: o.variant_localised.clone(),
                        species_symbol: o.species.clone(),
                        samples: 0,
                        analysed: false,
                    });
                    body.organics.last_mut().expect("just pushed")
                }
            };
            entry.samples = match o.scan_type.as_str() {
                "Log" => entry.samples.max(1),
                "Sample" => entry.samples.max(2),
                _ => 3,
            };
            entry.analysed = entry.samples >= 3;
        }
        match outcome {
            ScanOutcome::Ignored => {}
            ScanOutcome::Started => {
                let range = self.exobio.current.as_ref().and_then(|c| c.colony_range_m);
                self.feed(ts, "ScanOrganic", format!("Sample 1/3: {species}"));
                alerts.push_with(|| {
                    let mut a = Alert::new(ts, AlertKind::Exobiology, Priority::Normal, format!("{species}: sample 1 of 3"));
                    a.organic = Some(crate::alerts::OrganicNotice::FirstSample {
                        base: self.exobio.current.as_ref().and_then(|c| c.value),
                        previous_records: self.exobio.latest_analysis.iter()
                            .filter(|((_, _, symbol, _), at)| symbol == &o.species && **at < ts).count(),
                    });
                    if let Some(r) = range {
                        a = a.detail(format!("Move at least {r} m before the next sample")).speak(format!("Sample one logged. Move {r} metres."));
                    }
                    a
                });
            }
            ScanOutcome::Progress(n) => {
                self.feed(ts, "ScanOrganic", format!("Sample {n}/3: {species}"));
                alerts.push_with(|| Alert::new(ts, AlertKind::Exobiology, Priority::Low, format!("{species}: sample {n} of 3")));
            }
            ScanOutcome::Completed(rec) => {
                self.session.organics_analysed += 1;
                self.history.deed(ts, Deed::Organic { value: rec.value, first: rec.bonus_expected });
                let payout = rec.expected_payout();
                self.feed(ts, "ScanOrganic", format!("Analysed {species}: {} Cr base", compact_credits(rec.value)));
                alerts.push_with(|| {
                    let mut alert = Alert::new(ts, AlertKind::Exobiology, Priority::High, format!("Analysis complete: {species}"))
                        .detail(format!(
                            "{} Cr{}",
                            group_digits(rec.value),
                            if rec.bonus_expected { format!(" base ({} if first logged)", compact_credits(payout)) } else { " base".into() }
                        ))
                        .speak(format!("Analysis complete. {species}. Base value {}.", spoken_credits(rec.value)));
                    alert.organic = Some(crate::alerts::OrganicNotice::Complete);
                    alert
                });
            }
        }
    }

    fn local_body(&self, address: u64, system: &str, ts: Timestamp) -> bool {
        address != 0 && address == self.location.system_address && !self.location.hyperspace
            && ts >= self.location.last_arrival && ts >= self.session.start
            && (system.is_empty() || system.eq_ignore_ascii_case(&self.location.system))
    }

    fn body_matches(&self, address: u64, id: u32, name: &str) -> bool {
        address != 0 && !name.trim().is_empty()
            && self.exploration.systems.get(&address).and_then(|s| s.bodies.get(&id))
                .is_none_or(|b| b.name.is_empty() || b.name == name)
            && !(self.location.system_address == address && self.location.body_id == Some(id)
                && self.location.body.as_deref().is_some_and(|n| n != name))
    }

    fn reference_location(&mut self, ts: Timestamp) {
        let loc = &self.location;
        self.survey_reference = loc.body_id.zip(loc.body.as_deref())
            .filter(|&(id, name)| !loc.docked && self.local_body(loc.system_address, "", ts)
                && loc.body_type.as_deref().is_none_or(|kind| kind == "Planet")
                && self.body_matches(loc.system_address, id, name))
            .map(|(id, _)| (loc.system_address, id, ts));
    }

    fn at_planet(&mut self, ctx: &EventCtx<'_>, name: &str, id: u32) {
        let loc = &mut self.location;
        if loc.body_id != Some(id) || loc.body.as_deref() != Some(name) {
            loc.clear_body();
        }
        loc.body = (!name.trim().is_empty()).then(|| name.to_owned());
        loc.body_id = has_journal_body_id(ctx, id).then_some(id);
        loc.body_type = Some("Planet".into());
        self.reference_location(ctx.ts);
    }

    fn observe_local_cruise(&mut self, event: &ev::Supercruise) {
        let loc = &mut self.location;
        if event.system_address != 0 && event.system_address != loc.system_address
            || !event.star_system.is_empty() && !loc.system.eq_ignore_ascii_case(&event.star_system)
        {
            self.journal_arrival_in_session = false;
            self.journal_docking_in_scope = false;
            self.exploration.current = None;
            loc.star_pos = None;
            loc.station = None;
            loc.docked = false;
        } else if event.system_address != 0 && self.journal_arrival_in_session {
            // A cancelled jump may return to local cruise without an arrival.
            if loc.hyperspace && self.exploration.systems.contains_key(&event.system_address) {
                self.exploration.current = Some(event.system_address);
            }
            loc.hyperspace = false;
            self.pending_star_class = None;
        }
    }

    /// Applies a companion file update.
    pub fn apply_companion(&mut self, c: &Companion, live: bool, alerts: &mut Alerts) {
        match c {
            Companion::Status(st) => {
                self.on_status(st, live, alerts);
                self.status = Some(st.clone());
                self.status_writes += 1;
            }
            Companion::Market(m, _) => self.market = Some(m.clone()),
            Companion::Outfitting(o, _) => self.outfitting = Some(o.clone()),
            Companion::Shipyard(s, _) => self.shipyard = Some(s.clone()),
            Companion::NavRoute(r, raw) => {
                if r.timestamp < self.route_evidence_at()
                    || self.route_pending_at.is_some_and(|at| r.timestamp != at)
                    || self.route_clear_at.is_some_and(|at| r.timestamp <= at && r.event != "NavRouteClear")
                {
                    return;
                }
                self.route_pending_at = None;
                self.route_record = Some(r.clone());
                self.route_clear_at = (r.event == "NavRouteClear").then_some(r.timestamp);
                self.route_missing_positions.clear();
                // RouteHop defaults absent StarPos to zero. Preserve real zero coordinates.
                if r.route.iter().any(|h| h.star_pos == [0.; 3]) {
                    let file = serde_json::from_str::<serde_json::Value>(raw).ok();
                    for (i, hop) in r.route.iter().enumerate() {
                        if hop.star_pos == [0.; 3] && file.as_ref().and_then(|v| v["Route"][i].get("StarPos")).is_none() {
                            self.route_missing_positions.push(i);
                        }
                    }
                }
                self.nav_route_revision = self.nav_route_revision.wrapping_add(1);
                if r.route.is_empty() || r.event == "NavRouteClear" {
                    self.nav_route.clear();
                } else {
                    self.nav_route = r.route.clone();
                    // Rebuild progress on restart or a repeated file notification. The first
                    // occurrence is the plotted origin, never a subsequent return to it.
                    let mut consumed = self.route_visits().last().map_or(0, |i| i + 1);
                    if consumed == 0 && self.location.system_address != 0
                        && r.route[0].system_address == self.location.system_address
                        && r.route[0].star_system.eq_ignore_ascii_case(&self.location.system)
                    {
                        consumed = 1;
                    }
                    self.nav_route.drain(..consumed);
                }
            }
            Companion::ModulesInfo(m, _) => self.modules_info = Some(m.clone()),
            Companion::Cargo(cf, _) => {
                if let Some(inv) = &cf.cargo.inventory {
                    if cf.cargo.vessel == "SRV" {
                        self.inventory.srv_cargo.snapshot(inv, cf.timestamp);
                    } else if !self.location.in_passenger_ship() {
                        self.inventory.cargo.snapshot(inv, cf.timestamp);
                        self.check_refined_cargo();
                    }
                }
            }
            Companion::ShipLocker(f, _) => {
                if f.inventory.has_content() {
                    self.inventory.ship_locker.snapshot(&f.inventory, f.timestamp);
                }
            }
            Companion::Backpack(f, _) => {
                if f.inventory.has_content() {
                    self.inventory.backpack.snapshot(&f.inventory, f.timestamp);
                }
            }
            Companion::FCMaterials(f, _) => self.fc_materials = Some(f.clone()),
        }
    }

    fn defensive_edges(&mut self, st: &Status, live: bool, now: Timestamp, alerts: &mut Alerts) {
        let ts = st.timestamp;
        if !live || !self.in_own_main_ship() || self.location.hyperspace
            || ts.is_zero() || ts < self.last_event.max(self.session.start)
            || ts <= self.fleet.measurements.since || !(0..=30).contains(&now.secs_since(ts))
            || st.reported_vehicle() != nexus_journal::companion::ReportedVehicle::MainShip
            || st.has(flags::DOCKED | flags::LANDED | flags::IN_SRV | flags::IN_FIGHTER)
        {
            self.defensive_status = None;
            return;
        }
        let Some((prior, mask)) = self.defensive_status.replace((ts, st.flags)) else { return };
        if !(0..=30).contains(&ts.secs_since(prior)) { return; }
        if mask & flags::SHIELDS_UP != 0 && !st.has(flags::SHIELDS_UP) {
            alerts.push(Alert::new(ts, AlertKind::Combat, Priority::Critical, "Shields down").speak("Shields down."));
        }
    }

    fn on_status(&mut self, st: &Status, live: bool, alerts: &mut Alerts) {
        let passenger = self.location.passenger_context(
            st.has2(flags2::IN_TAXI),
            Location::status_is_multicrew(st),
        );
        // A snapshot has to identify a main-ship cockpit and follow the current journal context.
        // A taxi or another commander's ship can report the main-ship bit as well.
        // Status has no ship ID and second-resolution timestamps. Require it to be strictly newer
        // than the scope boundary, even when a journal event has already confirmed the cockpit.
        if st.timestamp >= self.last_event && st.timestamp > self.fleet.measurements.since {
            use nexus_journal::companion::ReportedVehicle;
            // A confirmed host still pilots their own ship. passenger_context rejects guests.
            let own_cockpit = matches!(
                st.reported_vehicle(),
                ReportedVehicle::MainShip | ReportedVehicle::Multicrew
            ) && st.has(flags::IN_MAIN_SHIP)
                && !st.has(flags::IN_SRV | flags::IN_FIGHTER)
                && !passenger
                && self.fleet.left_at.is_none() && !self.at_main_menu && !self.game_stopped()
                && (st.timestamp > self.last_event || self.fleet.measurements.fuel_own_cockpit);
            self.fleet.dashboard_fuel_context(own_cockpit, st.timestamp);
            if own_cockpit {
                self.fleet.observe_dashboard_fuel(st.fuel.and_then(|fuel| fuel.main), st.timestamp);
            }
        }
        self.defensive_edges(st, live, Timestamp::now(), alerts);
        if !st.is_in_game() {
            self.prev_flags = 0;
            return;
        }
        self.location.on_status(st);
        // A planetary mining location targeted on the body you're at: a Rhino dropped from a hovering ship takes it.
        if let Some(d) = st.destination.as_ref() {
            let here = d.system == self.location.system_address && Some(d.body) == self.location.body_id;
            let mines = self.exploration.systems.get(&d.system).and_then(|s| s.bodies.get(&d.body)).is_some_and(|b| b.mining_locations > 0);
            let n = crate::mining::targeted_location(&d.name, mines).filter(|_| here);
            self.mining.on_target(n.map(|n| SiteKey { system_address: d.system, body_id: d.body, location: Some(n) }));
        }
        if let Some(f) = st.fuel.filter(|_| !passenger) {
            self.fleet.fuel_main = f.main.unwrap_or_default();
            self.fleet.fuel_reservoir = f.reservoir;
        }
        if let Some(b) = st.balance.filter(|v| *v>=0)
            && st.timestamp >= self.history.credit_observed_at.max(self.cmdr.last_login)
            && self.history.credit_adjusted_at.is_none_or(|at|st.timestamp>at) {
            self.cmdr.credits = b;
            self.history.credit_sample(st.timestamp, b);
        }
        if live && let Some(state) = st.legal_state.as_deref()
            && !state.is_empty() && self.legal_state.as_deref() != Some(state)
            && !state.eq_ignore_ascii_case("clean") {
            alerts.push_with(|| Alert::new(st.timestamp, AlertKind::Commander, Priority::High,
                format!("Legal status · {state}")).speak(format!("Legal status {state}")));
        }
        if st.legal_state.is_some() {
            self.legal_state = st.legal_state.clone();
        }
        let prev = self.prev_flags;
        let rising = |flag: u32| st.flags & flag != 0 && prev & flag == 0;
        // The first status after start-up has no "previous" state, so don't fire edge alerts.
        if live && prev != 0 {
            let ts = st.timestamp;
            if rising(flags::LOW_FUEL) && !passenger {
                let mut warning = Alert::new(ts, AlertKind::Navigation, Priority::High, "Fuel low").speak("Warning. Fuel low.");
                if let Some(amount) = st.fuel.and_then(|fuel| fuel.main).filter(|v| v.is_finite() && *v >= 0.0) {
                    warning = warning.detail(format!("{amount:.1} t remaining"));
                }
                alerts.push(warning);
            }
            if rising(flags::BEING_INTERDICTED) {
                alerts.push(Alert::new(ts, AlertKind::Combat, Priority::High, "Being interdicted").speak("Interdiction attempt."));
            }
            if rising(flags::OVER_HEATING) {
                alerts.push(Alert::new(ts, AlertKind::Combat, Priority::Normal, "Overheating"));
            }
        }
        self.prev_flags = st.flags;
    }

    /// An arrival says where the commander is. Aboard their own ship (no taxi, no other commander's ship, not on
    /// foot), that's where the ship is too. A carrier the ship was left on takes it along when it jumps.
    fn ship_follows(&mut self, a: &ev::SystemArrival, carrier_jump: bool) {
        if carrier_jump
            && let Some(l) = self.fleet.left_at.as_mut()
            && l.market_id.is_some()
            && l.market_id == a.market_id
        {
            l.system = Some(a.star_system.clone());
        }
        if !self.location.in_passenger_ship() && a.on_foot != Some(true) {
            self.fleet.left_at = None;
        }
    }

    fn remember_ship_location(&mut self, ts: Timestamp) {
        let loc = &self.location;
        if self.fleet.left_at.is_none() && self.fleet.current_ship_id.is_some() && !loc.system.is_empty() {
            let station = loc.station.as_ref().filter(|_| loc.docked);
            self.fleet.left_at = Some(ShipLocation {
                system: Some(loc.system.clone()),
                station: station.map(|s| s.name.clone()),
                market_id: station.map(|s| s.market_id),
                body: loc.body.clone().filter(|_| station.is_none()),
                updated: ts,
                ..Default::default()
            });
        }
    }

    // ---------------------------------------------------------------- convenience queries

    /// Where `s`, one of the commander's ships, is as far as the journal tells. The ship they fly is where they are,
    /// unless they stepped out of it and are elsewhere now (an Apex taxi or a dropship, another commander's ship).
    pub fn ship_place(&self, s: &Ship) -> ShipPlace {
        // Docked on a carrier the commander or their squadron owns, which may have jumped since.
        let on_carrier = |mut l: ShipLocation| {
            if let Some(c) = [&self.carrier, &self.squadron_carrier].into_iter().find(|c| c.id.is_some() && c.id == l.market_id)
                && let Some(system) = &c.system
            {
                l.system = Some(system.clone());
            }
            l
        };
        let loc = &self.location;
        if self.fleet.current_ship_id == Some(s.id) {
            let away = loc.in_passenger_ship();
            return match &self.fleet.left_at {
                // On foot beside it, at the station or on the body where they stepped out.
                Some(l) if !away && l.system.as_deref() == Some(loc.system.as_str()) && (l.station.is_none() || loc.station.as_ref().map(|st| &st.name) == l.station.as_ref()) => {
                    ShipPlace::WithYou
                }
                Some(l) => ShipPlace::Left(on_carrier(l.clone())),
                None if away => ShipPlace::Away,
                None => ShipPlace::WithYou,
            };
        }
        if s.location.system.is_none() && s.location.station.is_none() {
            return ShipPlace::Unknown;
        }
        ShipPlace::Stored(on_carrier(s.location.clone()))
    }

    pub fn current_body_radius(&self) -> Option<f64> {
        self.status.as_ref().and_then(|s| s.planet_radius)
    }

    /// Where the commander is on the body right now (Status.json), with its radius; None away from a body, or when
    /// Status.json is about another body than the journal's.
    pub fn surface_status(&self) -> Option<&Status> {
        let loc = &self.location;
        let st = self.status.as_deref()?;
        let body = st.body_name.as_deref()?;
        let (lat, lon) = st.lat_lon()?;
        if !self.journal_arrival_in_session || loc.hyperspace || loc.last_arrival < self.session.start
            || loc.system_address == 0 || loc.body_id.is_none() || body.trim().is_empty()
            || !loc.body.as_deref()?.eq_ignore_ascii_case(body)
            || st.timestamp.is_zero() || st.timestamp < loc.last_arrival
            || !(-90.0..=90.0).contains(&lat) || !(-180.0..=180.0).contains(&lon)
            || !st.planet_radius.is_some_and(|r| r.is_finite() && r > 0.0)
        { return None; }
        Some(st)
    }

    fn surface_fix(&self, at: Timestamp) -> Option<crate::mining::Fix> {
        let st = self.surface_status().filter(|s| s.timestamp <= at)?;
        let (lat, lon) = st.lat_lon()?;
        Some(crate::mining::Fix { lat, lon, radius_m: st.planet_radius? })
    }

    /// Distance from the current position to `pos` (ly), if we know where we are.
    pub fn distance_to(&self, pos: [f64; 3]) -> Option<f64> {
        self.location.star_pos.map(|p| crate::location::distance(p, pos))
    }

    pub fn materials_by_category(&self) -> BTreeMap<MaterialCategory, i64> {
        [MaterialCategory::Raw, MaterialCategory::Manufactured, MaterialCategory::Encoded]
            .into_iter()
            .map(|c| (c, self.inventory.materials.total(c)))
            .collect()
    }
}

/// A squadron rank's name: the localised one, else the squadron's own (a default rank's is only the game's
/// placeholder, `$Squadron_DefaultRankName_Rank4;`).
fn squadron_rank_name(name: Option<&str>, localised: Option<&str>) -> Option<String> {
    [localised, name].into_iter().flatten().map(str::trim).find(|n| !n.is_empty() && !n.starts_with('$')).map(str::to_string)
}

fn spoken_credits(v: i64) -> String {
    let a = v as f64;
    if a >= 1e9 {
        format!("{:.1} billion credits", a / 1e9)
    } else if a >= 1e6 {
        format!("{:.1} million credits", a / 1e6)
    } else if a >= 1e3 {
        format!("{:.0} thousand credits", a / 1e3)
    } else {
        format!("{v} credits")
    }
}

fn has_journal_body_id(ctx: &EventCtx<'_>, id: u32) -> bool {
    // Zero identifies the main star when present. Serde also defaults a missing BodyID to zero.
    id != 0 || serde_json::from_str::<serde_json::Value>(ctx.line).ok()
        .is_some_and(|raw| raw["BodyID"].as_u64() == Some(0))
}

fn spoken_body(short: &str) -> String {
    // "A 4 b" -> "A 4 b" read letter by letter is fine for TTS; keep as is.
    short.to_string()
}

/// All commanders seen in the journals, plus which one is active.
#[derive(Debug, Clone, Default)]
pub struct Model {
    pub commanders: BTreeMap<String, GameState>,
    pub active: Option<String>,
    active_generation: u64,
    source_generation: u64,
    session_start: Timestamp,
    tentative_owner: Option<String>,
    pending_header: Option<ev::Fileheader>,
    pub events_applied: u64,
    pub last_event: Timestamp,
    /// Rhino drops recorded on earlier runs ([`Mining::drops`]), set before the journal is read: every commander's
    /// state starts with them.
    pub mining_drops: BTreeMap<Timestamp, SiteKey>,
    /// How far each commander cleared their unsold exobiology list (by the key [`Model::commanders`] uses: the FID, or
    /// the name in journals that give none), set before the journal is read: each commander's state starts with theirs
    /// ([`ExoBio::cleared`]).
    pub exobio_cleared: BTreeMap<String, Timestamp>,
}

impl Model {
    /// A model that gives every commander the Rhino drops recorded on earlier runs.
    pub fn with_mining_drops(drops: BTreeMap<Timestamp, SiteKey>) -> Model {
        Model { mining_drops: drops, ..Default::default() }
    }

    /// Gives each commander how far they cleared their unsold exobiology list, before the journal is read.
    pub fn with_exobio_cleared(self, cleared: BTreeMap<String, Timestamp>) -> Model {
        Model { exobio_cleared: cleared, ..self }
    }

    /// Clears `cmdr`'s unsold exobiology list up to `upto` (Exobiology › Clear list; [`ExoBio::clear`]) and keeps how
    /// far for a commander's state made later.
    pub fn clear_exobio_unsold(&mut self, cmdr: &str, upto: Timestamp) {
        if let Some(gs) = self.commanders.get_mut(cmdr) {
            gs.exobio.clear(upto);
        }
        let kept = self.exobio_cleared.entry(cmdr.to_string()).or_insert(upto);
        *kept = (*kept).max(upto);
    }

    /// A new source projection must invalidate pending readers even if the same FID is active.
    pub fn set_source_generation(&mut self, generation: u64) {
        self.source_generation = generation;
    }

    pub fn source_generation(&self) -> u64 {
        self.source_generation
    }

    /// A new journal session has no inherited active owner. Consecutive multipart files
    /// of the same session do not call this method.
    pub fn begin_journal_session(&mut self, start: Timestamp) {
        self.active = None;
        self.active_generation = self.active_generation.wrapping_add(1);
        self.session_start = start;
        self.tentative_owner = None;
        self.pending_header = None;
    }

    pub fn verified_fid(&self) -> Option<&str> {
        self.active().map(|gs| gs.cmdr.fid.as_str()).filter(|fid| !fid.is_empty())
    }

    pub fn journal_session_start(&self) -> Timestamp {
        self.session_start
    }

    pub fn active_generation(&self) -> u64 {
        self.active_generation
    }

    pub fn active(&self) -> Option<&GameState> {
        self.active.as_ref().and_then(|k| self.commanders.get(k))
    }

    pub fn active_mut(&mut self) -> Option<&mut GameState> {
        self.active.as_ref().and_then(|k| self.commanders.get_mut(k))
    }

    fn switch_to(&mut self, fid: &str, name: &str) {
        if fid.contains('\0') || fid.trim()!=fid || fid.is_empty() && name.trim().is_empty() {
            self.begin_journal_session(self.session_start);
            return;
        }
        if self.active().is_some_and(|gs| fid.is_empty() && gs.cmdr.fid.is_empty() && gs.cmdr.name.eq_ignore_ascii_case(name)) {
            return;
        }
        let key = if fid.is_empty() { format!("\0{}:{name}", self.active_generation) } else { fid.to_owned() };
        if !fid.is_empty()
            && let Some(provisional) = self.tentative_owner.take()
            && self.active.as_deref() == Some(&provisional)
            && self.commanders.get(&provisional).is_some_and(|gs| gs.cmdr.name.eq_ignore_ascii_case(name))
            && !self.commanders.contains_key(fid)
            && let Some(previous) = self.commanders.remove(&provisional)
        {
            // A name match only carries journal metadata and unverified sample context.
            // Start fresh so future private fields cannot silently acquire a new owner.
            let mut gs = GameState::default();
            gs.cmdr.game_version = previous.cmdr.game_version;
            gs.cmdr.game_build = previous.cmdr.game_build;
            gs.cmdr.language = previous.cmdr.language;
            gs.cmdr.horizons = previous.cmdr.horizons;
            gs.cmdr.odyssey = previous.cmdr.odyssey;
            gs.exploration.set_odyssey(gs.cmdr.odyssey);
            gs.mining.drops = self.mining_drops.clone();
            gs.exobio.unsold = previous.exobio.unsold;
            gs.objective_facts.inherited_samples = !gs.exobio.unsold.is_empty();
            if let Some(&cutoff) = self.exobio_cleared.get(fid) {
                gs.exobio.clear(cutoff);
            }
            self.commanders.insert(key.clone(), gs);
        }
        self.tentative_owner = fid.is_empty().then(|| key.clone());
        let drops = &self.mining_drops;
        let cleared = self.exobio_cleared.get(&key).copied();
        let gs = self.commanders.entry(key.clone()).or_insert_with(|| GameState {
            mining: Mining { drops: drops.clone(), ..Default::default() },
            exobio: ExoBio { cleared, ..Default::default() },
            ..Default::default()
        });
        if let Some(h) = self.pending_header.take() {
            gs.apply_header(&h);
        }
        if self.active.as_ref() != Some(&key) {
            self.active_generation = self.active_generation.wrapping_add(1);
            self.active = Some(key);
        }
    }

    pub fn apply(&mut self, ctx: &EventCtx<'_>, event: &Event, alerts: &mut Alerts) {
        self.events_applied += 1;
        self.last_event = ctx.ts;
        let generation = self.active_generation;
        match event {
            Event::Fileheader(h) => {
                self.pending_header = Some((**h).clone());
            }
            Event::Commander(c) | Event::NewCommander(c) => self.switch_to(&c.fid, &c.name),
            Event::LoadGame(l) => {
                self.switch_to(&l.fid, &l.commander);
                self.session_start = ctx.ts;
                self.active_generation = self.active_generation.wrapping_add(1);
            }
            Event::Other if matches!(ctx.name, "Commander" | "NewCommander" | "LoadGame") => {
                self.begin_journal_session(self.session_start);
            }
            _ => {}
        }
        let new_scope = self.active_generation != generation;
        if let Some(gs) = self.active_mut() {
            if new_scope {
                gs.history.logout();
                gs.history.set_aboard(ctx.ts, None, None);
                gs.fleet.select_ship(None, ctx.ts);
                gs.fleet.left_at = None;
                gs.refined_cargo.clear();
                gs.purchased_cargo.clear();
                gs.journal_docking_in_scope = false;
                if gs.route_record.is_some() || gs.route_pending_at.is_some()
                    || gs.route_clear_at.is_some() || !gs.nav_route.is_empty()
                {
                    gs.retire_route();
                }
                // A partial Location with the same address must not recover a
                // previous login's coordinates through on_arrival.
                gs.location.star_pos = None;
                gs.exploration.current = None;
                gs.location.hyperspace = false;
                gs.jump_started = Timestamp::ZERO;
                gs.pending_star_address = None;
                gs.pending_star_class = None;
                gs.location.station = None;
                gs.location.docking = None;
                gs.location.docked = false;
                gs.departure = None;
                gs.mining.end_session();
                gs.journal_login_in_session = false;
                gs.location.clear_body();
                gs.survey_reference = None;
                gs.journal_arrival_in_session = false;
                gs.inventory.selected_suit_at = Timestamp::default();
                gs.inventory.backpack.observed = [None; 4];
            }
            gs.apply(ctx, event, alerts);
        }
    }

    pub fn apply_companion(&mut self, c: &Companion, live: bool, alerts: &mut Alerts) {
        if let Some(gs) = self.active_mut() {
            gs.apply_companion(c, live, alerts);
        }
    }
}

#[cfg(test)]
mod scan_alert_tests {
    use super::*;

    fn scan(planet_class: &str) -> ev::Scan {
        serde_json::from_value(serde_json::json!({
            "ScanType": "Detailed", "BodyName": "Alpha 1", "BodyID": 1,
            "StarSystem": "Alpha", "SystemAddress": 100, "PlanetClass": planet_class,
            "MassEM": 1.0, "WasDiscovered": false, "WasMapped": false
        }))
        .unwrap()
    }

    #[test]
    fn scan_alert_threshold_is_inclusive_and_kind_remains_independent() {
        let mut state = GameState::default();
        let mut alerts = Alerts::live();
        alerts.high_value_threshold = i64::MAX;
        let body = scan("High metal content body");
        state.on_scan(&body, Timestamp::ZERO, &mut alerts);
        assert!(alerts.items.is_empty());

        let value = state.exploration.systems[&100].bodies[&1].value;
        alerts.high_value_threshold = value.mapped.max(value.current);
        assert!(alerts.high_value_threshold > 0);
        state.on_scan(&body, Timestamp::ZERO, &mut alerts);
        state.on_scan(&body, Timestamp::ZERO, &mut alerts);
        assert_eq!(alerts.items.len(), 1);
        assert_eq!(alerts.items[0].title, "1: High value");
        assert_eq!(alerts.items[0].priority, Priority::High);

        alerts.high_value_threshold = i64::MAX;
        let mut earth_like = scan("Earthlike body");
        earth_like.body_id = 2;
        earth_like.body_name = "Alpha 2".into();
        state.on_scan(&earth_like, Timestamp::ZERO, &mut alerts);
        assert_eq!(alerts.items.len(), 2);
        assert_eq!(alerts.items[1].title, "2: Earth-like world");
    }

    #[test]
    fn scan_alert_replay_and_rescans_only_announce_new_reasons() {
        let mut state = GameState::default();
        let mut quiet = Alerts::disabled();
        let mut alerts = Alerts::live();
        let mut body = scan("Earthlike body");
        body.scan_type = "NavBeaconDetail".into();
        state.on_scan(&body, Timestamp::ZERO, &mut quiet);
        assert!(quiet.items.is_empty());

        body.scan_type = "Detailed".into();
        state.on_scan(&body, Timestamp::ZERO, &mut alerts);
        assert!(alerts.items.is_empty());

        body.system_address += 1;
        state.on_scan(&body, Timestamp::ZERO, &mut alerts);
        body.scan_type = "AutoScan".into();
        state.on_scan(&body, Timestamp::ZERO, &mut alerts);
        assert_eq!(alerts.items.len(), 1);
        assert_eq!(alerts.items[0].kind, AlertKind::Exploration);
        assert!(alerts.items[0].speech.is_some());
    }
}

#[cfg(test)]
mod m02d_tests;

#[cfg(test)]
mod dashboard_fuel_tests {
    use super::*;

    fn journal(model: &mut Model, ts: i64, name: &str, line: &str) {
        let event = Event::parse(name, line).unwrap();
        model.apply(&EventCtx { ts: Timestamp(ts), name, line, live: false }, &event, &mut Alerts::default());
    }

    #[test]
    fn vista_receipts_require_amounts_and_ignore_reordered_replay() {
        let mut model = Model::default();
        journal(&mut model, 10, "LoadGame", r#"{"Commander":"A","FID":"F1","Credits":500}"#);
        journal(&mut model, 11, "ScanOrganic", r#"{"ScanType":"Analyse","SystemAddress":100,"Body":2,"Species":"$Codex_Ent_Stratum_07_Name;"}"#);
        journal(&mut model, 12, "SellOrganicData", r#"{"MarketID":52,"BioData":[{"Species":"$Codex_Ent_Stratum_07_Name;","Value":100}]}"#);
        let bio = &model.active().unwrap().exobio;
        assert!(bio.receipts.is_empty());
        assert_eq!(bio.unsold.len(), 1);
        assert_eq!(bio.doubtful_sales().count(), 1);
        let first = r#"{"Species":"$Codex_Ent_Stratum_07_Name;","Value":100,"Bonus":0}"#;
        let second = r#"{"Species":"B","Value":30,"Bonus":120}"#;
        for (a, b) in [(first, second), (second, first)] {
            journal(&mut model, 13, "SellOrganicData", &format!(r#"{{"MarketID":52,"BioData":[{a},{b}]}}"#));
        }
        let gs = model.active().unwrap();
        assert_eq!(gs.exobio.receipts.len(), 1);
        assert_eq!(gs.exobio.receipts[0].samples.len(), 2);
        assert_eq!(gs.cash_flow().receipts, 250);
        assert_eq!(gs.objective_facts.organic_proceeds().0, 250);
    }

    #[test]
    fn target_lock_uses_latest_stage_and_clears_on_unlock_and_departure() {
        let mut gs = GameState::default();
        gs.fleet.current_ship_id = Some(7);
        gs.journal_arrival_in_session = true;
        let mut alerts = Alerts::disabled();
        let apply = |gs: &mut GameState, alerts: &mut Alerts, ts, live, line: &str| {
            let name = "ShipTargeted";
            gs.apply(&EventCtx { ts: Timestamp(ts), name, line, live }, &Event::parse(name, line).unwrap(), alerts);
        };
        let scan = r#"{"TargetLocked":true,"Ship":"Anaconda","Faction":"Blue"}"#;
        apply(&mut gs, &mut alerts, 1, false, scan);
        assert!(gs.ship_target.is_none());
        apply(&mut gs, &mut alerts, 2, true, scan);
        assert_eq!(gs.ship_target.as_ref().unwrap().1.faction.as_deref(), Some("Blue"));
        apply(&mut gs, &mut alerts, 3, true, r#"{"TargetLocked":true,"Ship":"Viper"}"#);
        assert!(gs.ship_target.as_ref().unwrap().1.faction.is_none());
        apply(&mut gs, &mut alerts, 4, true, r#"{"TargetLocked":false}"#);
        assert!(gs.ship_target.is_none());
        apply(&mut gs, &mut alerts, 5, true, scan);
        gs.apply(&EventCtx { ts: Timestamp(6), name: "StartJump", line: "{}", live: true }, &Event::Other, &mut alerts);
        assert!(gs.ship_target.is_none());
    }

    #[test]
    fn defensive_alerts_require_recent_live_own_ship_evidence() {
        let mut gs = GameState::default();
        gs.fleet.current_ship_id = Some(7);
        let mut alerts = Alerts::live();
        let mut sample = |when, now, up, reported, live| {
            let status = Status { timestamp: Timestamp(when), flags2_reported: reported,
                flags: flags::IN_MAIN_SHIP | if up { flags::SHIELDS_UP } else { 0 }, ..Default::default() };
            gs.defensive_edges(&status, live, Timestamp(now), &mut alerts);
        };
        sample(1, 1, false, true, true);
        sample(2, 2, true, true, false);
        sample(3, 3, false, true, true);
        sample(4, 4, true, true, true);
        sample(5, 5, false, false, true);
        sample(6, 6, false, true, true);
        sample(7, 50, true, true, true);
        sample(50, 50, false, true, true);
        sample(51, 51, true, true, true);
        sample(52, 52, false, true, true);
        sample(53, 53, false, true, true);
        assert_eq!(alerts.items.len(), 1);
        assert_eq!(alerts.items[0].title, "Shields down");
        let ts = Timestamp::now();
        for (live, target) in [(false, "You"), (true, "Fighter"), (true, "You"), (true, "You")] {
            let line = format!(r#"{{"Target":"{target}"}}"#);
            gs.apply(&EventCtx { ts, name: "UnderAttack", line: &line, live }, &Event::Other, &mut alerts);
        }
        assert_eq!(alerts.items.len(), 2);
        assert_eq!(alerts.items[1].title, "Under attack");
        assert!(alerts.items.iter().all(|a| a.priority == Priority::Critical && a.speech.is_some()));
    }

    #[test]
    fn purchase_lot_settles_partial_sale_and_transfer_without_double_spending() {
        let mut m = Model::default();
        journal(&mut m,10,"LoadGame",r#"{"Commander":"A","FID":"F1","ShipID":1,"Ship":"adder"}"#);
        journal(&mut m,11,"Location",r#"{"StarSystem":"Sol","SystemAddress":42}"#);
        journal(&mut m,12,"Cargo",r#"{"Vessel":"Ship","Inventory":[{"Name":"silver","Count":1}]}"#);
        for good in ["gold","silver"] {
            journal(&mut m,13,"MarketBuy",&format!(r#"{{"Type":"{good}","Count":10,"TotalCost":1000,"BuyPrice":100}}"#));
        }
        journal(&mut m,14,"MarketSell",r#"{"Type":"gold","Count":4,"TotalSale":600}"#);
        journal(&mut m,15,"CarrierStats",r#"{"CarrierID":55,"CarrierType":"FleetCarrier","Callsign":"AAA-123"}"#);
        journal(&mut m,16,"Docked",r#"{"StationName":"AAA-123","StationType":"FleetCarrier","MarketID":55,"StarSystem":"Sol","SystemAddress":42}"#);
        journal(&mut m,17,"CargoTransfer",r#"{"Transfers":[{"Type":"Gold","Direction":"ToCarrier","Count":6},{"Type":"Silver","Direction":"ToCarrier","Count":2}]}"#);
        let g=m.active().unwrap();
        let line=&g.financial.commodities["gold"];
        assert_eq!((line.matched_purchase,line.margin,line.basis),(4,200,400));
        let moves=&g.financial.carrier_movements;
        assert_eq!((moves[0].purchase_cost,moves[1].purchase_cost),(Some(600),None));
        assert_eq!(g.cash_flow().movement,-1400);
    }

    #[test]
    fn carrier_movements_need_a_confirmed_dock_and_do_not_retain_refinement() {
        let mut m = Model::default();
        journal(&mut m, 10, "LoadGame", r#"{"Commander":"A","FID":"F1","ShipID":1,"Ship":"adder"}"#);
        journal(&mut m, 11, "Location", r#"{"StarSystem":"Sol","SystemAddress":42}"#);
        journal(&mut m, 11, "Cargo", r#"{"Vessel":"Ship","Inventory":[]}"#);
        journal(&mut m, 12, "MiningRefined", r#"{"Type":"gold"}"#);
        assert_eq!(m.active().unwrap().refined_holding("gold"), Some(1));
        let transfer = r#"{"Transfers":[{"Type":"Gold","Direction":"ToCarrier","Count":1}]}"#;
        journal(&mut m, 13, "CargoTransfer", transfer);
        assert_eq!(m.active().unwrap().refined_holding("gold"), None);
        assert!(m.active().unwrap().inventory.cargo.updated.is_zero());
        journal(&mut m, 12, "Cargo", r#"{"Vessel":"Ship","Inventory":[]}"#);
        assert!(m.active().unwrap().inventory.cargo.updated.is_zero());
        journal(&mut m, 14, "Cargo", r#"{"Vessel":"Ship","Inventory":[]}"#);
        assert_eq!(m.active().unwrap().inventory.cargo.updated, Timestamp(14));
        journal(&mut m, 14, "CarrierStats", r#"{"CarrierID":55,"CarrierType":"FleetCarrier","Callsign":"AAA-123"}"#);
        journal(&mut m, 15, "Docked", r#"{"StationName":"AAA-123","StationType":"FleetCarrier","MarketID":55,"StarSystem":"Sol","SystemAddress":42}"#);
        for _ in 0..2 { journal(&mut m, 16, "CargoTransfer", transfer); }
        journal(&mut m, 17, "CargoTransfer", r#"{"Transfers":[{"Type":"Gold","Direction":"toship","Count":3}]}"#);
        journal(&mut m, 18, "Undocked", r#"{"StationName":"AAA-123","MarketID":55}"#);
        journal(&mut m, 19, "CargoTransfer", transfer);
        let rows = &m.active().unwrap().financial.carrier_movements;
        assert_eq!(rows.iter().map(|r| (r.market_id, r.tonnes)).collect::<Vec<_>>(), [(55, 1), (55, -3)]);
    }

    #[test]
    fn session_claims_and_conflict_evidence_reset_without_losing_holdings() {
        let mut model = Model::default();
        let login = r#"{"Commander":"A","FID":"F1","Credits":500}"#;
        let bond = r#"{"Reward":75,"AwardingFaction":"Red","VictimFaction":"Blue"}"#;
        journal(&mut model, 10, "LoadGame", login);
        journal(&mut model, 11, "FactionKillBond", bond);
        journal(&mut model, 12, "Location", r#"{"StarSystem":"Sol","SystemAddress":42}"#);
        for _ in 0..2 { journal(&mut model, 13, "FactionKillBond", bond); }
        journal(&mut model, 14, "RedeemVoucher", r#"{"Type":"bounty","Amount":200}"#);
        let f = &model.active().unwrap().financial;
        assert_eq!(f.conflict_awards.len(), 1);
        assert_eq!(f.conflict_awards[0].address, 42);
        assert_eq!((f.session_bonds.awarded, f.session_bounties.redeemed), (150, 200));
        journal(&mut model, 20, "LoadGame", login);
        let f = &model.active().unwrap().financial;
        assert!(f.conflict_awards.is_empty());
        assert_eq!((f.session_bonds.awarded, f.session_bounties.redeemed), (0, 0));
        assert_eq!((f.bonds.awarded, f.bounties.redeemed), (150, 200));
    }

    #[test]
    fn combat_replay_keeps_awards_out_of_cash_and_deduplicates_redemptions() {
        let mut model = Model::default();
        journal(&mut model, 10, "LoadGame", r#"{"Commander":"A","FID":"F1","Credits":500}"#);
        for _ in 0..2 {
            journal(&mut model, 11, "Bounty", r#"{"TotalReward":200}"#);
            journal(&mut model, 12, "FactionKillBond", r#"{"Reward":75}"#);
        }
        let g = model.active().unwrap();
        assert_eq!(g.session_deeds().count(), 2);
        assert_eq!((g.financial.bounties.awarded, g.financial.bonds.awarded), (200, 75));
        assert_eq!(g.cash_flow().current(), Some(500));
        for _ in 0..2 {
            journal(&mut model, 13, "RedeemVoucher", r#"{"Type":"bounty","Amount":200}"#);
            journal(&mut model, 14, "RepairAll", r#"{"Cost":50}"#);
            journal(&mut model, 15, "BuyAmmo", r#"{"Cost":10}"#);
        }
        let g = model.active().unwrap();
        assert_eq!(g.financial.bounties.redeemed, 200);
        assert_eq!(g.financial.bonds.awarded, 75);
        assert_eq!(g.cash_flow().current(), Some(640));
        assert_eq!(g.session_ledger().count(), 3);
    }

    #[test]
    fn financial_redemption_and_uncertain_samples() {
        let mut model=Model::default();
        journal(&mut model,10,"LoadGame",r#"{"Commander":"A","FID":"F1","Credits":500}"#);
        let sample = r#"{"ScanType":"Analyse","SystemAddress":100,"Body":2,"Species":"$Codex_Ent_Stratum_07_Name;"}"#;
        journal(&mut model,11,"ScanOrganic",sample);
        let g=model.active().unwrap();
        assert_eq!(g.objective_sample_estimate(),Some(19_010_800));
        assert_eq!(g.cash_flow().current(),Some(500));
        for _ in 0..2 {
            journal(&mut model,12,"SellOrganicData",r#"{"MarketID":52,"BioData":[{"Species":"$Codex_Ent_Stratum_07_Name;","Value":19010800,"Bonus":0}]}"#);
        }
        let g=model.active().unwrap();
        assert!(g.exobio.unsold.is_empty());
        assert_eq!(g.cash_flow().receipts,19_010_800);
        journal(&mut model,13,"ScanOrganic",&sample.replace("100","101"));
        journal(&mut model,14,"SellOrganicData",r#"{"MarketID":52,"BioData":[]}"#);
        let g=model.active().unwrap();
        assert_eq!(g.exobio.unsold.len(),1);
        assert!(g.objective_sample_estimate().is_none());
        assert_eq!(g.cash_flow().current(),Some(19_011_300));
    }

    #[test]
    fn financial_same_timestamp_distinct_lines_and_same_opening() {
        let mut m=Model::default();
        let login=r#"{"Commander":"A","FID":"F1","Credits":1000}"#;
        journal(&mut m,10,"LoadGame",login);
        journal(&mut m,11,"RepairAll",r#"{"Cost":90}"#);
        journal(&mut m,11,"RefuelAll",r#"{"Amount":2,"Cost":90}"#);
        assert_eq!(m.active().unwrap().cash_flow().operating(),180);
        journal(&mut m,12,"Shutdown","{}");
        journal(&mut m,13,"LoadGame",login);
        journal(&mut m,11,"RepairAll",r#"{"Cost":90}"#);
        let g=m.active().unwrap();
        assert_eq!(g.history.credit_samples.len(),1);
        assert_eq!(g.cash_flow().opening,Some(1000));
        assert_eq!(g.cash_flow().unexplained,Some(0));
        assert_eq!(g.session_ledger().count(),0);
    }

    #[test]
    fn limpet_price_needs_a_current_ship_and_intact_receipt() {
        let mut m = Model::default();
        journal(&mut m, 10, "LoadGame", r#"{"Commander":"A","FID":"F1","Ship":"sidewinder","ShipID":7}"#);
        journal(&mut m, 11, "Loadout", r#"{"Ship":"sidewinder","ShipID":7,"Modules":[]}"#);
        journal(&mut m, 12, "BuyDrones", r#"{"TotalCost":300,"Count":3}"#);
        assert_eq!(m.active().unwrap().limpet_unit_cost(), Some((Timestamp(12),100)));
        m.active_mut().unwrap().fleet.current_ship_id = Some(9);
        assert_eq!(m.active().unwrap().limpet_unit_cost(), None);
        m.active_mut().unwrap().fleet.current_ship_id = Some(7);
        journal(&mut m, 13, "BuyDrones", r#"{"TotalCost":450}"#);
        assert_eq!(m.active().unwrap().limpet_unit_cost(), None);
    }

    #[test]
    fn financial_mixed_activity_rebuild_corrections_and_scope() {
        let mut model = Model::default();
        let login = r#"{"Commander":"A","FID":"F1","Ship":"sidewinder","ShipID":7,"Credits":10000}"#;
        let buy = r#"{"MarketID":5,"Type":"gold","Count":10,"TotalCost":1000,"BuyPrice":100}"#;
        let part = r#"{"MarketID":6,"Type":"gold","Count":4,"TotalSale":600,"AvgPricePaid":100}"#;
        let load = |m: &mut Model| {
            journal(m, 10, "LoadGame", login);
            journal(m, 11, "Cargo", r#"{"Vessel":"Ship","Count":2,"Inventory":[{"Name":"silver","Count":2}]}"#);
            journal(m, 12, "MarketBuy", buy);
            journal(m, 13, "MarketSell", part);
            journal(m, 14, "RefuelPartial", r#"{"Cost":50,"Amount":2}"#);
            journal(m, 12, "MarketBuy", buy);
            journal(m, 13, "MarketSell", part);
            journal(m, 14, "RefuelPartial", r#"{"Amount":2,"Cost":50}"#);
        };
        load(&mut model);
        let mut rebuilt = Model::default();
        load(&mut rebuilt);
        for m in [&model,&rebuilt] {
            let g=m.active().unwrap();
            let f=g.cash_flow();
            let row = &g.financial.commodities["gold"];
            assert_eq!((row.bought, row.spent, row.sold, row.gross, row.basis, row.margin), (10,1000,4,600,400,200));
            assert_eq!(g.inventory.cargo.count("gold"),6);
            assert_eq!((f.opening,f.current(),f.unexplained),(Some(10000),Some(9550),Some(0)));
            assert_eq!((f.movement,f.margin,f.operating(),f.cost_sold),(-450,200,50,400));
        }
        let m=&mut rebuilt;
        journal(m,15,"MarketSell",r#"{"MarketID":6,"Type":"gold","Count":6,"TotalSale":900,"AvgPricePaid":100}"#);
        journal(m,16,"MarketSell",r#"{"MarketID":6,"Type":"silver","Count":2,"TotalSale":300}"#);
        journal(m,17,"Bounty",r#"{"TotalReward":500}"#);
        assert_eq!(m.active().unwrap().financial.bounties.awarded,500);
        assert_eq!(m.active().unwrap().cash_flow().receipts,0);
        for _ in 0..2 {journal(m,18,"RedeemVoucher",r#"{"Type":"bounty","Amount":400}"#);}
        journal(m,19,"MissionAccepted",r#"{"MissionID":72,"Name":"Delivery","Reward":850}"#);
        assert_eq!(m.active().unwrap().missions.active[&72].reward,Some(850));
        for t in [20,21] {journal(m,t,"MissionCompleted",r#"{"MissionID":72,"Reward":800}"#);}
        journal(m,22,"RepairAll",r#"{"Cost":60}"#);
        journal(m,23,"BuyDrones",r#"{"TotalCost":40,"Count":2}"#);
        journal(m,24,"PayFines",r#"{"Amount":25}"#);
        journal(m,25,"ModuleBuy",r#"{"BuyPrice":1000}"#);
        journal(m,26,"ShipyardTransfer",r#"{"TransferPrice":100}"#);
        journal(m,27,"CarrierBankTransfer",r#"{"CarrierID":23,"Deposit":300}"#);
        let g=m.active().unwrap();
        let f=g.cash_flow();
        assert!(!g.missions.active.contains_key(&72));
        assert_eq!(g.inventory.cargo.total(),0);
        let gold = &g.financial.commodities["gold"];
        let silver = &g.financial.commodities["silver"];
        assert_eq!((gold.costed, gold.basis, gold.margin), (10,1000,500));
        assert_eq!((silver.sold, silver.costed, silver.unpriced), (2,0,300));
        assert_eq!((f.sales,f.unpriced_sales,f.margin,f.receipts),(1800,300,500,1200));
        assert_eq!((f.assets_bought,f.operating(),f.transfers),(1000,275,-300));
        assert_eq!((g.financial.bounties.awarded,g.financial.bounties.redeemed),(0,400));
        assert!(g.financial.bounties.uncertain);
        assert_eq!((f.movement,f.current()),(425,Some(10425)));
        status(m,28,flags::IN_MAIN_SHIP,0,r#","Balance":10500"#);
        assert_eq!(m.active().unwrap().cash_flow().unexplained,Some(75));
        journal(m,29,"LoadGame",r#"{"Commander":"B","FID":"F2","Credits":40}"#);
        assert_eq!(m.active().unwrap().cash_flow().movement,0);
        journal(m,30,"LoadGame",r#"{"Commander":"A","FID":"F1"}"#);
        assert!(m.active().unwrap().financial.commodities.is_empty());
        assert_eq!(m.active().unwrap().cash_flow().opening,None);
        assert_eq!(m.active().unwrap().cash_flow().unexplained,None);
    }

    #[test]
    fn late_inventory_and_financial_records_preserve_newer_evidence(){
        let mut g=GameState::default();
        g.cmdr.credits=1000;
        g.history.credit_sample(Timestamp(20),1000);
        g.money(Timestamp(12),LedgerCategory::Trade,-400,"late receipt");
        assert_eq!(g.trade_capital(),Some(1000));
        assert_eq!(g.history.ledger.len(),1);
        g.money(Timestamp(21),LedgerCategory::Trade,-100,"current receipt");
        let mut status=Status::parse(r#"{"Flags":0,"Balance":1000}"#).unwrap();
        status.timestamp=Timestamp(21);
        g.on_status(&status,false,&mut Alerts::disabled());
        assert_eq!(g.trade_capital(),Some(900));
        let hold=&mut g.inventory.cargo;
        hold.snapshot(&[],Timestamp(20));
        hold.adjust_at(Timestamp(25),"gold",None,4,None);
        hold.snapshot(&[],Timestamp(23));
        hold.adjust_at(Timestamp(24),"gold",None,2,None);
        assert_eq!(hold.count("gold"),4);
        hold.snapshot(&[],Timestamp(26));
        assert_eq!(hold.total(),0);
    }

    #[test]
    fn hull_receipt_requires_matching_purchase_and_explicit_price() {
        let mut game=GameState::default();
        let mut apply=|at,name:&str,line:&str| {
            let event=Event::parse(name,line).unwrap();
            game.apply(&EventCtx{ts:Timestamp(at),name,line,live:false},&event,&mut Alerts::disabled());
        };
        apply(1,"ShipyardBuy",r#"{"ShipType":"python","ShipPrice":42000}"#);
        apply(2,"ShipyardNew",r#"{"ShipType":"anaconda","NewShipID":1}"#);
        apply(3,"ShipyardBuy",r#"{"ShipType":"python"}"#);
        apply(4,"ShipyardNew",r#"{"ShipType":"python","NewShipID":2}"#);
        apply(5,"ShipyardBuy",r#"{"ShipType":"python","ShipPrice":42000}"#);
        apply(6,"ShipyardNew",r#"{"ShipType":"python","NewShipID":3}"#);
        apply(7,"ModuleBuy",r#"{"ShipID":3,"BuyPrice":123}"#);
        assert_eq!(game.purchased_hulls,vec![(Timestamp(3),2,None),(Timestamp(5),3,Some(42000))]);
        assert_eq!(game.fitting_expenses,vec![(Timestamp(7),Some(3),Some(123))]);
    }

    fn status(model: &mut Model, ts: i64, flags: u32, flags2: u32, fuel: &str) {
        let mut report = Status::parse(
            &format!(r#"{{"Flags":{flags},"Flags2":{flags2}{fuel}}}"#),
        ).unwrap();
        report.timestamp = Timestamp(ts);
        model.apply_companion(&Companion::Status(Arc::new(report)), false, &mut Alerts::default());
    }

    fn reading(model: &Model) -> (Option<f64>, bool) {
        let evidence = &model.active().unwrap().fleet.measurements;
        (evidence.fuel, evidence.fuel_current)
    }

    #[test]
    fn docking_requires_new_station_evidence_after_login_and_departure() {
        let mut model = Model::default();
        let login = r#"{"Commander":"A","FID":"F1","Ship":"sidewinder","ShipID":7}"#;
        let dock = r#"{"StarSystem":"Other","SystemAddress":18,"StationName":"Port","MarketID":4}"#;
        journal(&mut model, 10, "LoadGame", login);
        journal(&mut model, 11, "Docked", dock);
        assert!(model.active().unwrap().journal_docked());
        journal(&mut model, 12, "LoadGame", login);
        let g = model.active_mut().unwrap();
        g.location.docked = true;
        assert!(!g.journal_docked() && g.location.station.is_none());
        assert_eq!(g.history.docks.len(), 1);
        journal(&mut model, 13, "Docked", dock);
        assert!(model.active().unwrap().journal_docked());
        journal(&mut model, 14, "Undocked", dock);
        let g = model.active_mut().unwrap();
        g.location.docked = true;
        assert!(!g.journal_docked());
    }

    #[test]
    fn current_survey_requires_a_matching_visit_after_travel_or_login() {
        let mut model = Model::default();
        let login = r#"{"Commander":"A","FID":"F1","Ship":"sidewinder","ShipID":7}"#;
        let here = r#"{"StarSystem":"First","SystemAddress":17,"StarPos":[1,2,3]}"#;
        journal(&mut model, 10, "LoadGame", login);
        journal(&mut model, 11, "Location", here);
        journal(&mut model, 12, "StartJump", r#"{"JumpType":"Hyperspace","StarSystem":"Next","SystemAddress":18}"#);
        assert_eq!(model.active().unwrap().exploration.current, None);
        journal(&mut model, 13, "SupercruiseEntry", here);
        assert_eq!(model.active().unwrap().exploration.current, Some(17));
        journal(&mut model, 14, "SupercruiseExit", r#"{"StarSystem":"Next","SystemAddress":18}"#);
        let gs = model.active().unwrap();
        assert!(gs.exploration.current.is_none() && gs.location.star_pos.is_none());
        journal(&mut model, 15, "Location", here);
        journal(&mut model, 16, "LoadGame", login);
        let gs = model.active().unwrap();
        assert_eq!(gs.exploration.current, None);
        assert!(gs.exploration.systems.contains_key(&17));
    }

    #[test]
    fn docked_after_a_gap_retires_the_previous_arrival_without_erasing_scans() {
        let mut model = Model::default();
        journal(&mut model, 10, "LoadGame", r#"{"Commander":"A","FID":"F1","Ship":"sidewinder","ShipID":7}"#);
        journal(&mut model, 11, "Location", r#"{"StarSystem":"First","SystemAddress":17,"Population":42}"#);
        let g = model.active().unwrap();
        assert!(g.journal_arrival_in_session && g.exploration.current_system().is_some());
        journal(&mut model, 12, "Docked", r#"{"StarSystem":"Other","SystemAddress":18,"StationName":"Port","MarketID":4}"#);
        let g = model.active().unwrap();
        assert!(g.exploration.current_system().is_none() && !g.journal_arrival_in_session);
        assert!(g.exploration.systems.contains_key(&17));
        assert_eq!(g.location.info.population, 0);
        assert_eq!(g.location.station.as_ref().unwrap().market_id, 4);
    }

    #[test]
    fn arrival_class_requires_matched_jump_and_scoped_system(){
        let mut model=Model::default();
        let arrival=r#"{"StarSystem":"System","SystemAddress":42}"#;
        journal(&mut model,10,"LoadGame",r#"{"Commander":"A","FID":"F1","Ship":"sidewinder","ShipID":7}"#);
        journal(&mut model,11,"StartJump",r#"{"StarSystem":"System","SystemAddress":41,"StarClass":"N","JumpType":"Hyperspace"}"#);
        journal(&mut model,12,"FSDJump",arrival);
        assert_eq!(model.active().unwrap().recorded_arrival_class(),None);
        journal(&mut model,13,"StartJump",r#"{"StarSystem":"System","SystemAddress":42,"StarClass":"F","JumpType":"Hyperspace"}"#);
        journal(&mut model,14,"FSDJump",arrival);
        journal(&mut model,15,"Location",arrival);
        assert_eq!(model.active().unwrap().recorded_arrival_class(),Some("F"));
        journal(&mut model,16,"LoadGame",r#"{"Commander":"B","FID":"F2","Ship":"sidewinder","ShipID":7}"#);
        journal(&mut model,17,"Location",arrival);
        assert_eq!(model.active().unwrap().recorded_arrival_class(),None);
    }
    #[test]
    fn dashboard_fuel_does_not_import_unverified_vehicle_status() {
        let mut model = Model::default();
        journal(
            &mut model,
            10,
            "LoadGame",
            r#"{"Commander":"A","FID":"F1","Ship":"sidewinder","ShipID":7,"FuelLevel":1.5}"#,
        );
        let sample = Companion::parse(
            nexus_journal::CompanionKind::Status,
            r#"{"timestamp":"2026-09-05T00:13:31Z","event":"Status","Flags":16777216,"Fuel":{"FuelMain":99}}"#,
        )
        .unwrap();
        model.apply_companion(&sample, false, &mut Alerts::default());
        assert_eq!(reading(&model), (Some(1.5), false));
    }

    #[test]
    fn dashboard_fuel_follows_only_the_own_main_ship_across_vehicle_transitions() {
        let mut model = Model::default();
        journal(&mut model, 10, "LoadGame", r#"{"Commander":"A","FID":"F1","Ship":"sidewinder","ShipID":7,"FuelLevel":1.5}"#);
        let main = flags::IN_MAIN_SHIP;
        let present = r#","Fuel":{"FuelMain":1.0}"#;
        let other = r#","Fuel":{"FuelMain":0.0,"FuelReservoir":0.3}"#;
        assert_eq!(reading(&model), (Some(1.5), true));

        journal(&mut model, 11, "LaunchSRV", "{}");
        assert_eq!(reading(&model), (Some(1.5), false));
        status(&mut model, 11, main, 0, other); // A pre-transition snapshot in the same second.
        assert_eq!(reading(&model), (Some(1.5), false));
        journal(&mut model, 11, "FuelScoop", r#"{"Total":4}"#);
        assert_eq!(reading(&model), (Some(1.5), false));
        status(&mut model, 12, flags::IN_SRV, 0, other);
        journal(&mut model, 13, "ReservoirReplenished", r#"{"FuelMain":0.25}"#);
        assert_eq!(reading(&model), (Some(1.5), false));
        assert_eq!(model.active().unwrap().fleet.fuel_main, 0.25);
        journal(&mut model, 14, "DockSRV", "{}");
        status(&mut model, 15, main, 0, present);
        assert_eq!(reading(&model), (Some(1.0), true));

        journal(&mut model, 16, "LaunchFighter", r#"{"PlayerControlled":true}"#);
        status(&mut model, 17, flags::IN_FIGHTER, 0, other);
        journal(&mut model, 18, "FuelScoop", r#"{"Total":4}"#);
        assert_eq!(reading(&model), (Some(1.0), false));
        journal(&mut model, 19, "DockFighter", "{}");
        status(&mut model, 20, main, 0, present);

        for (ts, vehicle) in [(21, flags2::IN_TAXI), (23, flags2::IN_MULTICREW),
            (25, flags2::TELEPRESENCE_MULTICREW), (27, flags2::PHYSICAL_MULTICREW)] {
            status(&mut model, ts, main, vehicle, other);
            assert_eq!(reading(&model), (Some(1.0), false));
            status(&mut model, ts + 1, main, 0, present);
            assert_eq!(reading(&model), (Some(1.0), true));
        }
        assert_eq!(model.active().unwrap().fleet.current_ship_id, Some(7));
    }

    #[test]
    fn dashboard_fuel_rejects_same_second_status_but_preserves_journal_evidence() {
        let mut model = Model::default();
        let main = flags::IN_MAIN_SHIP;
        let zero = r#","Fuel":{"FuelMain":0}"#;
        let login = r#"{"Commander":"A","FID":"F1","Ship":"sidewinder","ShipID":7,"FuelLevel":4.0}"#;

        journal(&mut model, 10, "LoadGame", login);
        journal(&mut model, 11, "ShipyardSwap", r#"{"ShipType":"cobra_mk_iii","ShipID":8,"StoreShipID":7}"#);
        status(&mut model, 11, main, 0, zero);
        assert_eq!(reading(&model), (None, false));
        journal(&mut model, 11, "ReservoirReplenished", r#"{"FuelMain":2.0}"#);
        status(&mut model, 11, main, 0, "");
        assert_eq!(reading(&model), (Some(2.0), true));

        journal(&mut model, 20, "LoadGame", login);
        status(&mut model, 20, main, 0, zero);
        assert_eq!(reading(&model), (Some(4.0), true));
        journal(&mut model, 21, "FuelScoop", r#"{"Total":5.0}"#);
        status(&mut model, 21, main, 0, zero);
        assert_eq!(reading(&model), (Some(0.0), true));
    }

    #[test]
    fn dashboard_fuel_consumption_service_and_recovery() {
        let mut m = Model::default();
        let main = flags::IN_MAIN_SHIP;
        journal(&mut m, 10, "LoadGame", r#"{"Commander":"A","FID":"F1","Ship":"sidewinder","ShipID":7,"Credits":5000}"#);
        status(&mut m, 11, main, 0, r#","Fuel":{"FuelMain":5.0,"FuelReservoir":0.3}"#);
        journal(&mut m, 12, "FSDJump", r#"{"StarSystem":"Stop","SystemAddress":20,"StarPos":[1,0,0],"JumpDist":1,"FuelLevel":3.5,"FuelUsed":1.5}"#);
        assert_eq!(reading(&m), (Some(3.5), true));
        journal(&mut m, 13, "RefuelPartial", r#"{"Amount":1.5,"Cost":100}"#);
        assert_eq!(reading(&m), (Some(3.5), false));
        assert_eq!(m.active().unwrap().cmdr.credits, 4900);
        status(&mut m, 14, main, 0, r#","Fuel":{"FuelMain":5.0,"FuelReservoir":0}"#);
        assert_eq!(reading(&m), (Some(5.), true));
        journal(&mut m, 15, "FuelScoop", r#"{"Total":6.25,"Scooped":1.25}"#);
        assert_eq!(reading(&m), (Some(6.25), true));
        journal(&mut m, 16, "ReservoirReplenished", r#"{"FuelMain":6,"FuelReservoir":0.25}"#);
        assert_eq!(reading(&m), (Some(6.), true));
        journal(&mut m, 17, "RefuelAll", r#"{"Amount":2,"Cost":200}"#);
        assert_eq!(reading(&m), (Some(6.), false));
        assert_eq!(m.active().unwrap().cmdr.credits, 4700);
        status(&mut m, 18, main, 0, r#","Fuel":{"FuelMain":8}"#);
        assert_eq!(reading(&m), (Some(8.), true));
    }

    #[test]
    fn dashboard_fuel_distinguishes_partial_zero_and_prior_ship_or_session_evidence() {
        let mut model = Model::default();
        let main = flags::IN_MAIN_SHIP;
        let zero = r#","Fuel":{"FuelMain":0}"#;
        let partial = r#","Fuel":{"FuelReservoir":0.3}"#;
        journal(&mut model, 10, "LoadGame", r#"{"Commander":"A","FID":"F1","Ship":"sidewinder","ShipID":7}"#);
        status(&mut model, 11, flags::DOCKED, 0, zero);
        status(&mut model, 12, main, 0, partial);
        assert_eq!(reading(&model), (None, false));
        status(&mut model, 13, main, 0, zero);
        assert_eq!(reading(&model), (Some(0.0), true));
        status(&mut model, 14, main, 0, partial);
        assert_eq!(reading(&model), (Some(0.0), false));
        journal(&mut model, 15, "FuelScoop", r#"{"Scooped":1}"#);
        assert_eq!(reading(&model), (Some(0.0), false));
        journal(&mut model, 16, "ReservoirReplenished", r#"{"FuelReservoir":0.3}"#);
        assert_eq!(reading(&model), (Some(0.0), false));
        journal(&mut model, 17, "FuelScoop", r#"{"Total":1.25}"#);
        assert_eq!(reading(&model), (Some(1.25), true));
        status(&mut model, 16, main, 0, zero);
        assert_eq!(reading(&model), (Some(1.25), true));

        journal(&mut model, 20, "Loadout", r#"{"Ship":"sidewinder","ShipID":8}"#);
        status(&mut model, 19, main, 0, zero);
        assert_eq!(reading(&model), (None, false));
        status(&mut model, 20, main, 0, zero);
        assert_eq!(reading(&model), (None, false));
        status(&mut model, 21, main, 0, zero);
        assert_eq!(reading(&model), (Some(0.0), true));

        journal(&mut model, 30, "LoadGame", r#"{"Commander":"B","FID":"F2","Ship":"sidewinder","ShipID":8}"#);
        assert_eq!(reading(&model), (None, false));
        journal(&mut model, 40, "LoadGame", r#"{"Commander":"A","FID":"F1","Ship":"sidewinder","ShipID":8}"#);
        status(&mut model, 39, main, 0, zero);
        assert_eq!(reading(&model), (None, false));
    }
}

#[cfg(test)]
mod ed_4500_tests {
    use super::*;

    fn apply(model: &mut Model, line: &str) {
        let (ts, name) = nexus_journal::raw::scan_line(line).expect("event header");
        let event = Event::parse(name, line).expect("event");
        model.apply(&EventCtx { ts, name, line, live: false }, &event, &mut Alerts::default());
    }

    #[test]
    fn legal_watch_separates_liabilities_from_payments() {
        let mut m = Model::default();
        apply(&mut m, r#"{"timestamp":"2026-12-09T00:00:02Z","event":"Commander","Name":"Alpha","FID":"F1"}"#);
        apply(&mut m, r#"{"timestamp":"2026-12-09T00:00:03Z","event":"Undocked","StationName":"Jaques Station"}"#);
        apply(&mut m, r#"{"timestamp":"2026-12-09T00:00:04Z","event":"CommitCrime","CrimeType":"recklessFlying","Faction":"A","Fine":1000,"Bounty":200}"#);
        let debts = &m.active().unwrap().liabilities;
        assert_eq!(debts.len(),2);
        assert!(debts[0].label().contains("1,000 Cr") && debts[0].location.contains("Jaques"));
        apply(&mut m, r#"{"timestamp":"2026-12-09T00:00:05Z","event":"PayFines","Faction":"B","Amount":1000}"#);
        apply(&mut m, r#"{"timestamp":"2026-12-09T00:00:06Z","event":"PayFines","Faction":"A","Amount":300}"#);
        assert_eq!(m.active().unwrap().liabilities[0].remaining,700);
        apply(&mut m, r#"{"timestamp":"2026-12-09T00:00:07Z","event":"PayFines","AllFines":true,"Amount":700}"#);
        assert!(m.active().unwrap().liabilities[0].bounty);
        apply(&mut m, r#"{"timestamp":"2026-12-09T00:00:08Z","event":"PayBounties","Faction":"A","Amount":200}"#);
        assert!(m.active().unwrap().liabilities.is_empty());
    }

    #[test]
    fn name_match_cannot_transfer_receipts_claims_or_activity_to_a_new_fid() {
        let mut m = Model::default();
        apply(&mut m, r#"{"timestamp":"2026-12-09T00:00:00Z","event":"Commander","Name":"Alpha"}"#);
        apply(&mut m, r#"{"timestamp":"2026-12-09T00:00:01Z","event":"SellOrganicData","MarketID":5,"BioData":[{"Genus":"A","Species":"B","Value":100,"Bonus":0}]}"#);
        apply(&mut m, r#"{"timestamp":"2026-12-09T00:00:02Z","event":"ColonisationSystemClaim","StarSystem":"Gamma","SystemAddress":300}"#);
        let old = m.active().unwrap();
        assert_eq!(old.exobio.receipts.len(), 1);
        assert_eq!(old.exobio.sold_total, 100);
        assert_eq!(old.colonisation.claims.len(), 1);
        assert!(old.feed.iter().any(|e| e.event == "SellOrganicData"));
        apply(&mut m, r#"{"timestamp":"2026-12-09T00:00:03Z","event":"Commander","Name":"Alpha","FID":"F1"}"#);
        let new = m.active().unwrap();
        assert_eq!(new.cmdr.fid, "F1");
        assert!(new.exobio.receipts.is_empty() && new.exobio.sales.is_empty());
        assert_eq!(new.exobio.sold_total, 0);
        assert!(new.colonisation.claims.is_empty());
        assert!(!new.feed.iter().any(|e| e.event == "SellOrganicData"));
    }

    #[test]
    fn ed_4500_smuggling_observations_are_scoped_and_keep_raw_snapshots() {
        let mut model = Model::default();
        let provisional = r#"{"timestamp":"2026-12-09T00:00:00Z","event":"Commander","Name":"Alpha"}"#;
        let identify = r#"{"timestamp":"2026-12-09T00:00:02Z","event":"Commander","Name":"Alpha","FID":"F1"}"#;
        let observed = r#"{"timestamp":"2026-12-09T00:00:01Z","event":"Statistics","Smuggling":{"Black_Markets_Profits":1200,"Resources_Smuggled":8,"Average_Profit":150,"Highest_Single_Transaction":400}}"#;
        let partial = r#"{"timestamp":"2026-12-09T00:00:03Z","event":"Statistics","Smuggling":{"Black_Markets_Profits":0,"Average_Profit":"invalid","stolenGoods_Profits":2000}}"#;
        let absent = r#"{"timestamp":"2026-12-09T00:00:04Z","event":"Statistics"}"#;
        apply(&mut model, provisional);
        apply(&mut model, observed);
        assert!(model.active().unwrap().cmdr.statistics.is_some());
        apply(&mut model, identify);
        assert!(model.active().unwrap().cmdr.statistics.is_none());
        apply(&mut model, absent);
        assert_eq!(model.active().unwrap().cmdr.historical_smuggling().count(), 0);

        let mut model = Model::default();
        apply(&mut model, identify);
        apply(&mut model, observed);
        apply(&mut model, partial);
        let cmdr = &model.active().unwrap().cmdr;
        assert_eq!(cmdr.statistics.as_ref().unwrap().smuggling["Black_Markets_Profits"], 0);
        assert_eq!(cmdr.historical_smuggling().map(|(k, v, _)| (k, v)).collect::<Vec<_>>(),
            [("Resources_Smuggled", 8.0), ("Average_Profit", 150.0), ("Highest_Single_Transaction", 400.0)]);

        apply(&mut model, absent);
        apply(&mut model, absent);
        apply(&mut model, observed);
        let cmdr = &model.active().unwrap().cmdr;
        assert!(cmdr.statistics.as_ref().unwrap().smuggling.is_null());
        let retained = cmdr.historical_smuggling().collect::<Vec<_>>();
        assert_eq!(retained.len(), 4);
        assert_eq!((retained[0].0, retained[0].1), ("Black_Markets_Profits", 0.0));
        assert!(retained[0].2 > retained[1].2);
        let totals = crate::career::Career::new(cmdr.statistics.as_ref().unwrap()).earnings();
        assert!(totals.is_empty());

        apply(&mut model, r#"{"timestamp":"2026-12-09T00:00:05Z","event":"Commander","Name":"Alpha","FID":"F2"}"#);
        apply(&mut model, absent);
        assert_eq!(model.active().unwrap().cmdr.historical_smuggling().count(), 0);
        apply(&mut model, identify);
        assert_eq!(model.active().unwrap().cmdr.historical_smuggling().count(), 4);
    }
}
