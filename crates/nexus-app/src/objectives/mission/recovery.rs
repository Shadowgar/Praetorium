use super::{Accepted, Activity, Choice, Kind, Lifecycle, MAX_PLANS, Provenance, Task};
use crate::objectives::assessment::{AssessmentEvidence, BalanceEvidence};
use crate::objectives::{Command, Id};
use nexus_journal::Timestamp;
use nexus_model::exploration::Body;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reason {
    FuelReserve,
    DriveChanged,
    BoostUnconfirmed,
    BoostRecorded,
    JournalGap,
    MiningChanged,
    LocationUnverified,
    OriginChanged,
    ReturnToTarget,
    IdentityConflict,
    AlreadyMapped,
    ScannerUnavailable,
    BodyUnavailable,
    SamplingInterrupted,
    CartographicDataLost,
}

impl Reason {
    fn guidance(self) -> &'static str {
        match self {
            Self::FuelReserve => "Recorded main fuel is at or below the 10% comparison floor. Check current fuel and compare refill detours in Navigation before continuing.",
            Self::DriveChanged => "Ship equipment changed or the recorded drive is unavailable. Confirm the loadout and review the route in Navigation.",
            Self::BoostUnconfirmed => "The next plotted jump exceeds the recorded unboosted maximum. No current jet-cone event confirms a boost. Compare an unboosted replot in Navigation.",
            Self::BoostRecorded => "The next jump exceeds recorded unboosted range. A jet-cone event was recorded. Verify charge in the cockpit or compare an unboosted replot in Navigation.",
            Self::MiningChanged => "Check the approved ship, hold, equipment and buyer quote. A replacement starts a new lot and retains prior receipts in history. Review quantities and timing before approving.",
            Self::JournalGap => {
                "Journal coverage could not be verified. Review a replacement once the current journal and a suitable destination are verified."
            }
            Self::LocationUnverified => {
                "Wait for a current journal location before checking the mission route or choosing a replacement."
            }
            Self::OriginChanged => {
                "You are away from the original search origin. Check the route to your approved destination, or run Find planets in Exobiology from your current location."
            }
            Self::ReturnToTarget => {
                "Return to the approved destination to continue with the remaining steps."
            }
            Self::IdentityConflict => {
                "The journal identifies this destination differently from the approved plan. Verify the body in Exploration before continuing."
            }
            Self::AlreadyMapped => {
                "Exploration already records this map. It cannot verify a new map for the pending mission step. Review Unsold data or select another destination."
            }
            Self::ScannerUnavailable => {
                "The current ship has no enabled Detailed Surface Scanner. Fit or enable one before trying to map."
            }
            Self::BodyUnavailable => {
                "The journaled body cannot support the remaining mapping or sampling activity. Check the body in Exploration."
            }
            Self::SamplingInterrupted => {
                "The sampling chain was interrupted. Start a fresh Genetic Sampler chain on the approved body. Your completed steps are still verified."
            }
            Self::CartographicDataLost => {
                "Exploration records the loss of unsold cartographic data in this system. Check Unsold data before counting on any sale proceeds."
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Recovery {
    pub objective: Id,
    pub plan: u8,
    reason: Reason,
    limit_reached: bool,
    pub choices: Vec<Choice>,
}

impl Recovery {
    pub fn lines(&self) -> impl Iterator<Item = String> + '_ {
        std::iter::once(self.reason.guidance().into())
            .chain(self.limit_reached.then(|| "This objective has reached its retained mission limit.".into()))
            .chain(self.choices.iter().map(|choice| {
                let evidence = match &choice.provenance {
                    Provenance::Local { observed_at } => format!(
                        "Journal body scan {}",
                        observed_at.to_local_string("%d %b %Y, %H:%M:%S")
                    ),
                    Provenance::Trade { route } => route.instructions(),
                    Provenance::Search { summary, .. } => format!(
                        "{summary}. Check the route, body access and species in game before committing to travel."
                    ),
                };
                format!("Replacement for review · {} · {}\n{evidence}", choice.label(), choice.destination())
            }))
    }

    pub fn command(&self, choice: &Choice) -> Command {
        Command::ReplaceMission(self.objective, self.plan, choice.clone())
    }
}

/// Only these inputs can change the recovery result. Cursor-only updates and
/// unrelated events can advance journal coverage without reranking candidates.
#[derive(Debug, PartialEq, Eq)]
pub(in crate::objectives) struct Inputs {
    plan: u8,
    objective: Id,
    state: Lifecycle,
    reason: Reason,
    system: Option<(u64, Timestamp)>,
    scanner: Option<bool>,
    aboard: bool,
    balance: Option<(i64, Timestamp, bool)>,
    bodies: Vec<BodyInput>,
    searches: u64,
    mining_observation: Option<(Timestamp,Timestamp,Timestamp,u64)>,
}

#[derive(Debug, PartialEq, Eq)]
struct BodyInput {
    id: u32,
    name: String,
    scanned: Timestamp,
    available: bool,
    unsold: bool,
    distance: u64,
    value: (i64, i64),
    metrics_known: bool,
}

// Do not infer a missed boost from the mere presence of a neutron star.
// Require a current, identified journal leg to the accepted destination.
fn flight_issue(plan: &Accepted, evidence: AssessmentEvidence<'_>) -> Option<Reason> {
    let game = evidence.game()?;
    if !game.in_own_main_ship() || !evidence.verified_arrival() { return None; }
    if game.awaiting_loadout { return Some(Reason::DriveChanged); }
    let ship = evidence.mapping_ship()?;
    if ship.module_in("FrameShiftDrive").is_some_and(|drive| drive.recorded_on == Some(false) || drive.recorded_health == Some(0.)) {
        return Some(Reason::DriveChanged);
    }
    let tank = &game.fleet.measurements;
    if tank.fuel_current && tank.fuel_observed_at >= game.location.last_arrival.max(tank.since)
        && tank.fuel.zip(tank.fuel_capacity).is_some_and(|(fuel, cap)|
            cap.is_finite() && cap > 0. && fuel >= 0. && fuel <= cap * 0.1)
    { return Some(Reason::FuelReserve); }
    let record = game.route_record.as_ref()?;
    let remaining = game.route_remaining();
    let next = remaining.first()?;
    let end = remaining.last()?;
    let origin = record.route.len().checked_sub(remaining.len() + 1).and_then(|i| record.route.get(i))?;
    if game.route_clear_at.is_some() || !evidence.current(record.timestamp)
        || !origin.star_system.eq_ignore_ascii_case(&game.location.system)
        || origin.system_address != game.location.system_address || next.system_address == 0
        || !end.star_system.eq_ignore_ascii_case(&plan.choice.target.system)
        || plan.system_id().is_some_and(|id| id != end.system_address)
        || game.route_missing_positions.contains(&(record.route.len() - remaining.len()))
        || !ship.max_jump_range.is_finite() || ship.max_jump_range <= 0.
    { return None; }
    let leg = nexus_model::location::distance(game.location.star_pos?, next.star_pos);
    if !leg.is_finite() || leg <= ship.max_jump_range { return None; }
    Some(if game.jet_cone_observation.is_some() { Reason::BoostRecorded } else { Reason::BoostUnconfirmed })
}

impl Inputs {
    pub fn capture(plan: &Accepted, evidence: AssessmentEvidence<'_>) -> Option<Self> {
        if plan.choice.activity == Activity::Trade || !matches!(plan.state, Lifecycle::Running | Lifecycle::Blocked) {
            return None;
        }
        let task = plan
            .steps
            .iter()
            .find(|step| step.completed_at.is_none())?
            .task;
        let game = evidence.game()?;
        let loc = &game.location;
        let here = evidence.verified_arrival();
        let system = game
            .exploration
            .current_system()
            .filter(|s| s.address == loc.system_address);
        let scanner = evidence.mapping_ship().map(|ship| {
            ship.modules.iter().any(|module| {
                module.on
                    && module
                        .item
                        .eq_ignore_ascii_case("int_detailedsurfacescanner_tiny")
            })
        });
        let reason = if let Provenance::Trade { route } = &plan.choice.provenance {
            let outstanding=route.tonnes.saturating_sub(plan.extraction.as_ref().map_or(0,|p|p.sold));
            let changed_market=game.market.as_ref().filter(|m| m.market_id==route.delivery.id
                && m.timestamp>route.oldest_quote_at && m.timestamp<=Timestamp::now())
                .is_some_and(|m| !m.items.iter().any(|item|item.symbol()==route.symbol
                    && item.demand.is_some_and(|d|d>=outstanding as i64)
                    && u64::try_from(item.sell_price).ok().and_then(|v|v.checked_mul(route.tonnes))==Some(route.quoted_gross)));
            let changed = game.fleet.current_ship_id!=Some(route.ship_id)
                || changed_market || !route.current_quote(Timestamp::now())
                || game.fleet.current().is_some_and(|s| !s.modules.iter().any(|m|
                    m.on && m.health>0. && m.item.to_ascii_lowercase().starts_with("int_refinery_")));
            (plan.state==Lifecycle::Blocked || changed).then_some(Reason::MiningChanged)
        } else if plan.state == Lifecycle::Blocked {
            Some(Reason::JournalGap)
        } else if !here {
            // Hyperspace is ordinary travel. Wait until the next location record.
            (!loc.hyperspace).then_some(Reason::LocationUnverified)
        } else if !loc.system.eq_ignore_ascii_case(&plan.choice.target.system) {
            flight_issue(plan, evidence).or_else(|| match (&plan.choice.provenance, task) {
                (Provenance::Search { origin, .. }, Task::Arrive)
                    if !loc.system.eq_ignore_ascii_case(origin) =>
                {
                    Some(Reason::OriginChanged)
                }
                (_, Task::Arrive) => None,
                _ => Some(Reason::ReturnToTarget),
            })
        } else if plan.system_id().is_some_and(|id| id != loc.system_address) {
            Some(Reason::IdentityConflict)
        } else {
            let body = system.and_then(|system| {
                if let Some(id) = plan.body_id() {
                    system.bodies.get(&id)
                } else {
                    system
                        .bodies
                        .values()
                        .take(256)
                        .find(|body| body.name == plan.choice.target.body)
                }
            });
            let current_body = body.filter(|body| {
                body.has_scan && evidence.current(body.scanned) && body.scanned <= game.last_event
            });
            if current_body.is_some_and(|body| body.name != plan.choice.target.body) {
                Some(Reason::IdentityConflict)
            } else if task != Task::Sample
                && body.is_some_and(|body| body.mapped || body.map_sold)
                && !system.is_some_and(|system| system.lost)
            {
                Some(Reason::AlreadyMapped)
            } else if current_body.is_some_and(|body| match task {
                Task::Sample => body.star_type.is_some(),
                _ => {
                    body.star_type.is_some() || (body.planet_class.is_some() && !body.is_mappable())
                }
            }) {
                Some(Reason::BodyUnavailable)
            } else if task != Task::Sample && scanner == Some(false) {
                Some(Reason::ScannerUnavailable)
            } else if task == Task::Sample && plan.choice.collection().is_none() && plan.sampling_interrupted() {
                Some(Reason::SamplingInterrupted)
            } else if system.is_some_and(|system| system.lost)
                && plan
                    .steps
                    .iter()
                    .any(|step| step.task == Task::Map && step.completed_at.is_some())
            {
                Some(Reason::CartographicDataLost)
            } else {
                None
            }
        }?;

        Some(Self {
            plan: plan.id,
            objective: plan.objective,
            state: plan.state,
            reason,
            system: here.then_some((loc.system_address, game.cmdr.last_login)),
            scanner,
            aboard: evidence.aboard_mapping_ship(),
            balance: BalanceEvidence::capture(evidence)
                .map(|balance| (balance.confirmed, balance.confirmed_at, balance.fresh)),
            bodies: system
                .into_iter()
                .flat_map(|system| system.bodies.values())
                .filter(|_| here && scanner == Some(true))
                .map(BodyInput::from)
                .collect(),
            searches: evidence.searches.map_or(0, |searches| searches.revision()),
            mining_observation: (reason==Reason::MiningChanged).then(||(
                game.inventory.cargo.updated,game.fleet.current().map_or(Timestamp::ZERO,|s|s.loadout_ts),
                game.market.as_ref().map_or(Timestamp::ZERO,|m|m.timestamp),Timestamp::now().0.max(0) as u64/60)),
        })
    }

    pub fn recommend(&self, choices: impl FnOnce() -> Vec<Choice>) -> Recovery {
        let limit_reached = self.plan == MAX_PLANS;
        let choices = if self.system.is_some()
            && (self.reason==Reason::MiningChanged || self.scanner == Some(true))
            && !limit_reached
            && !matches!(
                self.reason,
                Reason::SamplingInterrupted | Reason::CartographicDataLost | Reason::FuelReserve
                    | Reason::DriveChanged | Reason::BoostRecorded | Reason::BoostUnconfirmed
            ) {
            choices()
        } else {
            Vec::new()
        };
        Recovery {
            objective: self.objective,
            plan: self.plan,
            reason: self.reason,
            limit_reached,
            choices,
        }
    }
}

impl From<&Body> for BodyInput {
    fn from(body: &Body) -> Self {
        Self {
            id: body.id,
            name: body.name.clone(),
            scanned: body.scanned,
            available: body.has_scan && body.is_mappable() && !body.mapped && !body.map_sold,
            unsold: body.unsold,
            distance: body.distance_ls.to_bits(),
            value: (body.value.current, body.value.mapped),
            metrics_known: body
                .planet_class
                .as_ref()
                .is_some_and(|class| !class.is_empty())
                && body
                    .mass_em
                    .is_some_and(|mass| mass.is_finite() && mass > 0.0)
                && body.was_discovered.is_some()
                && body.was_mapped.is_some(),
        }
    }
}

impl Accepted {
    pub(in crate::objectives) fn system_id(&self) -> Option<u64> {
        self.choice.target.system_id.or_else(|| {
            self.steps
                .iter()
                .flat_map(|step| &step.evidence)
                .find(|evidence| evidence.kind == Kind::Arrival)
                .map(|evidence| evidence.observation.system)
        })
    }

    pub(in crate::objectives) fn body_id(&self) -> Option<u32> {
        self.choice.target.body_id.or_else(|| {
            self.steps
                .iter()
                .flat_map(|step| &step.evidence)
                .find(|evidence| evidence.kind == Kind::Scan)
                .and_then(|evidence| evidence.observation.body)
        })
    }

    fn sampling_interrupted(&self) -> bool {
        self.sample_floor.as_ref().is_some_and(|floor| {
            self.steps
                .iter()
                .find(|step| step.task == Task::Sample)
                .and_then(|step| step.evidence.last())
                .is_some_and(|last| last.locator.order() <= floor.order())
        })
    }

    pub(in crate::objectives) fn same_destination(&self, choice: &Choice) -> bool {
        if let (Provenance::Trade {route:a},Provenance::Trade {route:b})=(&self.choice.provenance,&choice.provenance)
            && a.mining && b.mining {return a==b;}
        self.choice
            .target
            .named(&choice.target.system, &choice.target.body)
            || self
                .system_id()
                .zip(self.body_id())
                .is_some_and(|(system, body)| {
                    choice.target.system_id == Some(system) && choice.target.body_id == Some(body)
                })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::objectives::mission::populate_mission_fixture;
    use crate::objectives::plan::{fixture_input, mapping_fixture};
    use crate::objectives::tests::event;

    const DSS: &str = r#"{"Ship":"sidewinder","ShipID":7,"Modules":[{"Slot":"Slot01_Size2","Item":"Int_DetailedSurfaceScanner_Tiny","On":true,"Health":1.0}]}"#;

    #[test]
    fn flight_recovery_uses_only_current_ship_and_matching_route_evidence() {
        use nexus_journal::companion::{NavRouteFile, RouteHop};
        let (mut model, mut memory) = mapping_fixture();
        populate_mission_fixture(&mut memory, false);
        let plan = &mut memory.missions[0];
        plan.choice.target.system = "Destination".into();
        plan.choice.target.system_id = Some(77);
        let game = model.active_mut().unwrap();
        game.location.star_pos = Some([0.; 3]);
        game.fleet.current_mut().unwrap().max_jump_range = 12.;
        let hops = vec![
            RouteHop { star_system: "Sol".into(), system_address: game.location.system_address, star_pos: [0.;3], star_class: "N".into() },
            RouteHop { star_system: "Destination".into(), system_address: 77, star_pos: [30.,0.,0.], star_class: "K".into() },
        ];
        game.nav_route = hops.clone();
        game.route_record = Some(std::sync::Arc::new(NavRouteFile {
            timestamp: Timestamp(5), event: "NavRoute".into(), route: hops,
        }));
        let reason = |model: &nexus_model::Model| flight_issue(plan, AssessmentEvidence::capture(model, true));
        assert_eq!(reason(&model), Some(Reason::BoostUnconfirmed));
        event(&mut model, 6, "JetConeBoost", r#"{"BoostValue":4.0}"#);
        assert_eq!(reason(&model), Some(Reason::BoostRecorded));
        let game = model.active_mut().unwrap();
        game.route_clear_at = Some(Timestamp(7));
        assert_eq!(reason(&model), None);
        let game = model.active_mut().unwrap();
        game.fleet.measurements.fuel = Some(1.);
        game.fleet.measurements.fuel_current = true;
        game.fleet.measurements.fuel_capacity = Some(16.);
        game.fleet.measurements.fuel_observed_at = Timestamp(6);
        assert_eq!(reason(&model), Some(Reason::FuelReserve));
        assert!(flight_issue(plan, AssessmentEvidence::capture(&model, false)).is_none());
        model.active_mut().unwrap().location.in_srv = true;
        assert_eq!(reason(&model), None);
        let game = model.active_mut().unwrap();
        game.location.in_srv = false;
        game.awaiting_loadout = true;
        assert_eq!(reason(&model), Some(Reason::DriveChanged));
        event(&mut model, 8, "StartJump", r#"{"JumpType":"Hyperspace","StarSystem":"Destination"}"#);
        assert!(model.active().unwrap().jet_cone_observation.is_none());
        assert_eq!(reason(&model), None);
    }

    #[test]
    fn core0307_reranks_mapping_alternatives_once_evidence_changes() {
        let (mut model, mut memory) = mapping_fixture();
        let input = fixture_input(&memory, 1, &model, true);
        let choice = input.mission_choices(&input.generate(1).unwrap()).remove(0);
        populate_mission_fixture(&mut memory, false);
        memory.missions[0].choice = choice;
        let plan = &memory.missions[0];
        assert!(Inputs::capture(plan, AssessmentEvidence::capture(&model, true)).is_none());

        event(
            &mut model,
            6,
            "SAAScanComplete",
            r#"{"SystemAddress":10477373803,"BodyName":"Sol A","BodyID":1,"ProbesUsed":4,"EfficiencyTarget":5}"#,
        );
        let inputs = Inputs::capture(plan, AssessmentEvidence::capture(&model, true)).unwrap();
        assert_eq!(inputs.reason, Reason::AlreadyMapped);
        let recovery =
            inputs.recommend(|| fixture_input(&memory, 1, &model, true).recovery_choices(plan));
        assert_eq!(recovery.choices.len(), 1);
        assert_eq!(recovery.choices[0].target.body, "Sol B");
        assert_eq!(plan.choice.target.body, "Sol A");
        assert!(plan.steps[0].evidence.is_empty());

        event(
            &mut model,
            7,
            "ReceiveText",
            r#"{"From":"Fixture","Message":"noise"}"#,
        );
        assert_eq!(
            Inputs::capture(plan, AssessmentEvidence::capture(&model, true)),
            Some(inputs)
        );
        let offline = Inputs::capture(plan, AssessmentEvidence::capture(&model, false)).unwrap();
        assert_eq!(offline.reason, Reason::LocationUnverified);
        assert!(
            offline
                .recommend(|| panic!("offline ranking"))
                .choices
                .is_empty()
        );
    }

    #[test]
    fn core0307_search_recovery_revalidates_leads_after_leaving_origin() {
        let (mut model, mut memory, searches) =
            crate::pages::exobio::evidence::colonia_fixture(false);
        let input = fixture_input(&memory, 1, &model, true).with_searches(&searches);
        let choice = input.mission_choices(&input.generate(1).unwrap()).remove(1);
        populate_mission_fixture(&mut memory, true);
        let plan = Accepted::new(
            &{
                let mut without_plan = memory.clone();
                without_plan.missions.clear();
                without_plan
            },
            1,
            1,
            choice,
            memory.missions[0].activation.clone(),
        )
        .unwrap();
        let mut plan = plan;
        plan.state = Lifecycle::Blocked;
        let mut blocked_memory = memory.clone();
        blocked_memory.missions[0] = plan.clone();
        let blocked = blocked_memory.mission_view(1).unwrap();
        assert!(blocked.status.contains(Lifecycle::Blocked.label()));
        assert!(blocked.timeline.iter().any(|step| matches!(step.state, crate::presentation::StepState::Blocked)));
        event(&mut model, 1_767_348_120, "Loadout", DSS);
        let captured = AssessmentEvidence::capture(&model, true).with_searches(Some(&searches));
        let inputs = Inputs::capture(&plan, captured).unwrap();
        let recovery = inputs.recommend(|| {
            fixture_input(&memory, 1, &model, true)
                .with_searches(&searches)
                .recovery_choices(&plan)
        });
        assert_eq!(recovery.reason, Reason::JournalGap);
        assert!(!recovery.choices.is_empty());
        assert!(recovery.choices.iter().all(|choice| {
            choice.activity == Activity::SurveyAndSample && !plan.same_destination(choice)
        }));

        plan.state = Lifecycle::Running;
        event(
            &mut model,
            1_767_348_121,
            "FSDJump",
            r#"{"StarSystem":"Away","SystemAddress":67890,"StarPos":[1,0,0]}"#,
        );
        let captured = AssessmentEvidence::capture(&model, true).with_searches(Some(&searches));
        let inputs = Inputs::capture(&plan, captured).unwrap();
        assert_eq!(inputs.reason, Reason::OriginChanged);
        let recovery = inputs.recommend(|| {
            fixture_input(&memory, 1, &model, true)
                .with_searches(&searches)
                .recovery_choices(&plan)
        });
        assert!(!recovery.choices.is_empty());
        assert!(recovery.choices.iter().all(|choice| !plan.same_destination(choice)));
    }
}
