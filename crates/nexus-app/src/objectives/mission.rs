use super::{Draft, Id, MAX_TEXT, Memory, Outcome, Status, validate_text};
use crate::presentation::{StepState, TimelineStep};
use nexus_journal::Timestamp;
use serde::{Deserialize, Serialize};

pub(crate) mod commerce;
pub(in crate::objectives) mod extraction;
pub(super) mod journal;
pub(super) mod outcome;
pub(super) mod recovery;
#[cfg(test)]
mod tests;

pub(super) const MAX_PLANS: u8 = 8;
const MAX_COLLECTION_SPECIES: usize = 8;
pub(super) const MAX_EVIDENCE: usize = 3 * MAX_COLLECTION_SPECIES;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Choice {
    pub(super) target: Target,
    pub(super) provenance: Provenance,
    pub(super) activity: Activity,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) estimate: Option<outcome::Estimate>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Target {
    pub system: String,
    pub body: String,
    pub system_id: Option<u64>,
    pub body_id: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "source", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Provenance {
    Search {
        origin: String,
        requested_radius: u32,
        radius: u32,
        summary: String,
        requested_at: Timestamp,
        observed_at: Option<Timestamp>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        collection: Option<Collection>,
    },
    Local {
        observed_at: Timestamp,
    },
    Trade { route: commerce::Trade },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Collection {
    pub species: Vec<String>,
    pub predicted: bool,
}

impl Collection {
    fn matches(planned: &str, observed: &str) -> bool {
        planned.eq_ignore_ascii_case(observed)
            || nexus_data::exobio::species(planned).zip(nexus_data::exobio::species(observed))
                .is_some_and(|(a, b)| a.codex == b.codex)
    }

    fn valid(&self) -> bool {
        !self.species.is_empty() && self.species.len() <= MAX_COLLECTION_SPECIES
            && self.species.iter().enumerate().all(|(index, species)| {
                validate_text(species, MAX_TEXT, true).is_ok()
                    && !self.species[..index].iter().any(|prior| Self::matches(prior, species))
            })
    }

    fn contains(&self, evidence: &Evidence) -> bool {
        evidence.observation.species.as_ref().is_some_and(|observed| {
            self.species.iter().any(|species| Self::matches(species, observed))
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Activity {
    Survey,
    SurveyAndSample,
    Mapping,
    Trade,
    Mining,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Lifecycle {
    Running,
    Suspended,
    Blocked,
    Completed,
    Abandoned,
    Retired,
}

impl Lifecycle {
    pub fn terminal(self) -> bool {
        matches!(self, Self::Completed | Self::Abandoned | Self::Retired)
    }

    fn label(self) -> &'static str {
        match self {
            Self::Running => "In progress",
            Self::Suspended => "Suspended",
            Self::Blocked => "Journal coverage needs verification",
            Self::Completed => "Complete",
            Self::Abandoned => "Abandoned",
            Self::Retired => "Objective definition changed",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Task {
    Arrive,
    Survey,
    Map,
    Sample,
    Pickup,
    Acquire,
    Deliver,
    Sell,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Step {
    pub task: Task,
    pub after: Vec<u8>,
    pub completed_at: Option<Timestamp>,
    pub evidence: Vec<Evidence>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Cursor {
    pub segment: String,
    pub identity: [u8; 16],
    pub prefix: [u8; 32],
    pub offset: u64,
    pub len: u32,
    pub end: u64,
    pub digest: [u8; 32],
    pub coverage: [u8; 32],
}

impl Cursor {
    pub fn valid(&self) -> bool {
        nexus_journal::paths::parse_journal_file_name(&self.segment).is_some()
            && self.segment.len() <= 255
            && self.len > 0
            && self.len <= journal::MAX_LINE
            && self
                .offset
                .checked_add(u64::from(self.len))
                .is_some_and(|tail| {
                    tail.checked_add(1) == Some(self.end) || tail.checked_add(2) == Some(self.end)
                })
    }

    pub(super) fn order(&self) -> Option<(Timestamp, u32, u64)> {
        let (started, part) = nexus_journal::paths::parse_journal_file_name(&self.segment)?;
        Some((started, part, self.offset))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Arrival,
    Scan,
    Mapping,
    Log,
    Sample,
    Analyse,
    Acquired,
    Delivered,
    Sold,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Evidence {
    pub locator: Cursor,
    pub at: Timestamp,
    pub kind: Kind,
    pub observation: Observed,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Observed {
    pub system: u64,
    pub body: Option<u32>,
    pub species: Option<String>,
    pub variant: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    commerce: Option<commerce::Receipt>,
    // Earlier journal lines in the same bounded market subtotal.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    folded: Vec<[u8; 32]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Accepted {
    pub objective: Id,
    pub id: u8,
    pub accepted_revision: i64,
    pub revision: i64,
    pub definition: Draft,
    pub choice: Choice,
    pub activation: Cursor,
    pub cursor: Cursor,
    pub paused_at: Option<Cursor>,
    pub sample_floor: Option<Cursor>,
    pub state: Lifecycle,
    pub steps: Vec<Step>,
    pub outcome: Option<outcome::Track>,
    pub extraction: Option<extraction::Progress>,
}

const CARGO_ATTRIBUTION_INTERRUPTED: &str =
    "Cargo attribution is interrupted. Review the hold and journal before abandoning this mission and planning another.";

#[derive(Clone)]
pub(crate) struct RewardRow {
    pub label: &'static str,
    pub value: String,
    pub basis: String,
}

#[derive(Default)]
pub(crate) struct Settlement {
    pub work_time: Option<String>,
    pub recorded_expenses: Option<String>,
    pub net_rate: Option<String>,
}

/// The next unverified task in an accepted plan. Never infer a leg from
/// a recommendation, the current location or the companion route cursor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct MissionLeg {
    // Reject a stale handoff even when two scopes reuse the same plan IDs.
    activation: ([u8;16],[u8;32]),
    pub objective: Id,
    pub version: (u8, i64),
    pub system: String,
    pub site: String,
    pub task: &'static str,
    pub stop: Option<crate::station::Stop>,
}

impl MissionLeg {
    pub(crate) fn target(&self) -> String {
        format!("{} · {}", self.system, self.site)
    }
}

pub(crate) struct MissionView {
    pub leg: Option<MissionLeg>,
    pub confirmed: usize,
    pub last_confirmed: Option<(&'static str, Timestamp)>,
    pub settlement: Settlement,
    pub destination: String,
    pub blocked: bool,
    pub suspended: bool,
    pub historical: bool,
    pub status: String,
    pub completed: bool,
    pub action: Option<String>,
    pub progress: Vec<String>,
    pub rewards: Vec<String>,
    pub reward_rows: Vec<RewardRow>,
    pub trade: bool,
    pub acquisition_cost: Option<u64>,
    pub held_cost: Option<(u64,u64)>,
    pub gross_sale: Option<u64>,
    pub timeline: Vec<TimelineStep>,
    pub analyses: Vec<(String, Timestamp)>,
    pub finish_early: bool,
    pub collection: Option<String>,
}

impl MissionView {
    pub(crate) fn current_stop(&self) -> String {
        match self.leg.as_ref().filter(|_| self.trade) {
            Some(leg) => format!("{} · {}", leg.task, leg.target()),
            None => self.status.clone(),
        }
    }

    pub(crate) fn route_warning(&self, end: &str) -> Option<String> {
        let leg = self.leg.as_ref()?;
        (!end.is_empty() && !leg.system.eq_ignore_ascii_case(end)).then(|| {
            format!(
                "Route ends at {end}. The accepted stop is {}. Review the route before departure.",
                leg.target()
            )
        })
    }

    pub(crate) fn journal_summary(&self) -> String {
        let mut line = format!(
            "Journal {}/{} steps verified",
            self.confirmed,
            self.timeline.len()
        );
        if let Some((label, at)) = self.last_confirmed {
            line.push_str(&format!(" / {label} / {}", at.to_iso()));
        }
        line
    }
}

impl Target {
    pub(super) fn named(&self, system: &str, body: &str) -> bool {
        self.system.eq_ignore_ascii_case(system) && self.body.eq_ignore_ascii_case(body)
    }
}

impl Choice {
    pub(super) fn collection(&self) -> Option<&Collection> {
        match &self.provenance {
            Provenance::Search { collection, .. } => collection.as_ref(),
            _ => None,
        }
    }

    pub(crate) fn opportunity_id(&self) -> String {
        if let Provenance::Trade { route } = &self.provenance {
            return route.key();
        }
        if let (Some(system), Some(body)) = (self.target.system_id, self.target.body_id) {
            return format!("map/{system}/{body}");
        }
        super::opportunities::survey_id(
            &self.target.system, &self.target.body, self.activity == Activity::SurveyAndSample,
        )
    }

    pub fn system_name(&self) -> &str {
        &self.target.system
    }

    pub fn destination(&self) -> String {
        format!("{} · {}", self.target.system, self.target.body)
    }

    pub fn label(&self) -> &'static str {
        match self.activity {
            Activity::Survey => "Survey and map",
            Activity::SurveyAndSample if self.collection().is_some() => "Survey, map and collect the listed species",
            Activity::SurveyAndSample => "Survey, map and analyse a species",
            Activity::Mapping => "Map this body",
            Activity::Trade => "Buy and sell cargo",
            Activity::Mining => "Mine and deliver cargo",
        }
    }

    pub(crate) fn preview_system_name(&self) -> &str {
        match &self.provenance {
            Provenance::Trade { route } if route.travel_to_pickup => &route.pickup.system,
            _ => self.system_name(),
        }
    }

    pub(crate) fn matches_income_draft(&self, draft:&super::Draft)->bool {
        use super::goal::{IncomeDomain as D, IncomeIntent};
        let domain=match self.activity {
            Activity::Trade=>D::Trading, Activity::Mining=>D::Mining,
            Activity::Survey | Activity::Mapping=>D::Exploration, Activity::SurveyAndSample=>D::Exobiology,
        };
        self.valid() && draft.criterion==super::Criterion::OngoingIncome && draft.steps.is_empty()
            && IncomeIntent::from_draft(draft).is_some_and(|i| i.unresolved.is_empty()
                && i.mining_tonnes.is_none_or(|n| matches!(&self.provenance, Provenance::Trade { route } if route.mining && route.tonnes == n))
                && i.destination.as_ref().is_some_and(|s|s.eq_ignore_ascii_case(self.system_name()))
                && D::ALL.into_iter().all(|d|i.allows(d)==(d==domain)))
    }

    fn full_quantity(&self, step: &Step) -> bool {
        if let Provenance::Trade { route } = &self.provenance && matches!(step.task, Task::Acquire | Task::Sell) {
            return step.totals().is_some_and(|(qty,_)| qty == route.tonnes);
        }
        true
    }

    pub(crate) fn journal_conditions(&self)->&'static str {
        match self.activity {
            Activity::Trade=>"Journal confirmation requires the specified purchase and matching sale at the named markets on the selected hull. Confirm the delivery docking when travelling.",
            Activity::Mining=>"Journal confirmation requires arrival at the ring, refining the named commodity, delivery docking and its matching market sale.",
            Activity::SurveyAndSample=>"Journal confirmation requires arrival, body survey, mapping and analysis of the listed species. Verify the separate Vista Genomics receipt for earnings.",
            Activity::Survey=>"Journal confirmation requires arrival, survey and mapping of the target body. Verify the separate cartographic sale for earnings.",
            Activity::Mapping=>"Journal confirmation requires a mapping event for this body. Verify the separate cartographic sale for earnings.",
        }
    }

    pub(crate) fn preview_steps(&self) -> impl Iterator<Item = String> {
        self.tasks().iter().map(|task| {
            if let Provenance::Trade { route } = &self.provenance {
                match task {
                    Task::Pickup if route.mining => return format!("{} Travel to {} in {}. Keep {} t of existing {} separate.",route.preparation(),route.pickup.station,route.pickup.system,route.reserved,route.commodity),
                    Task::Pickup => return format!("Travel to {} in {}.", route.pickup.station, route.pickup.system),
                    Task::Acquire if route.mining => return format!("Extract and refine {} t {} at {} in {}.", route.tonnes, route.commodity, route.pickup.station, route.pickup.system),
                    Task::Acquire => return format!("Confirm stock and buy {} t {} at {} in {}.", route.tonnes, route.commodity, route.pickup.station, route.pickup.system),
                    Task::Deliver => return format!("Deliver the cargo to {} in {}.", route.delivery.station, route.delivery.system),
                    Task::Sell => return format!("Sell {} t {} at {} and check the journal receipt.", route.tonnes, route.commodity, route.delivery.station),
                    _ => {}
                }
            }
            match task {
                Task::Arrive => {
                    let mut step = format!("Travel to {}.", self.target.system);
                    if let Provenance::Search { summary, .. } = &self.provenance {
                        step.push(' ');
                        step.push_str(summary);
                    }
                    return step;
                }
                Task::Survey => return format!("Resolve and verify {}.", self.target.body),
                Task::Map => "Map the body with the Detailed Surface Scanner.",
                Task::Sample if let Some(scope) = self.collection() => {
                    let basis = if scope.predicted { "Predicted" } else { "Community-recorded" };
                    return format!("Complete analysis for {} listed species. {basis} species: {}.",
                        scope.species.len(), scope.species.join(", "));
                }
                Task::Sample => "Land and complete the Genetic Sampler analysis.",
                Task::Pickup => "Travel to the pickup location.",
                Task::Acquire if self.activity == Activity::Mining => "Extract and refine the specified cargo.",
                Task::Acquire => "Confirm the quote and buy the specified cargo.",
                Task::Deliver => "Deliver the cargo to the buyer.",
                Task::Sell => "Sell the cargo and check the journal receipt.",
            }.into()
        }).chain(match self.activity {
            Activity::Survey | Activity::Mapping => Some("Redeem eligible mapping data at Universal Cartographics.".into()),
            Activity::SurveyAndSample => Some("Redeem eligible samples at Vista Genomics. Sell any mapping data at Universal Cartographics.".into()),
            _ => None,
        })
    }

    fn tasks(&self) -> &'static [Task] {
        use Task::*;
        match self.activity {
            Activity::Survey => &[Arrive, Survey, Map],
            Activity::SurveyAndSample => &[Arrive, Survey, Map, Sample],
            Activity::Mapping => &[Map],
            Activity::Trade | Activity::Mining => match &self.provenance {
                Provenance::Trade { route } if route.travel_to_pickup => &[Pickup, Acquire, Deliver, Sell],
                _ => &[Acquire, Deliver, Sell],
            },
        }
    }

    pub(super) fn valid(&self) -> bool {
        let target = &self.target;
        validate_text(&target.system, MAX_TEXT, true).is_ok()
            && validate_text(&target.body, MAX_TEXT, true).is_ok()
            && self.estimate.as_ref().is_none_or(|estimate| estimate.valid(self))
            && self.collection().is_none_or(|scope| self.activity == Activity::SurveyAndSample && scope.valid())
            && target.system_id != Some(0)
            && target.system_id.is_some() == target.body_id.is_some()
            && match &self.provenance {
                Provenance::Trade { route } => matches!((self.activity, route.mining),
                    (Activity::Trade, false) | (Activity::Mining, true))
                    && route.valid() && target.system_id.is_none()
                    && target.named(&route.delivery.system, &route.delivery.station),
                Provenance::Local { .. } => {
                    self.activity == Activity::Mapping && target.body_id.is_some()
                }
                Provenance::Search {
                    origin,
                    requested_radius,
                    radius,
                    summary,
                    ..
                } => {
                    matches!(self.activity, Activity::Survey | Activity::SurveyAndSample)
                        && *requested_radius > 0
                        && radius >= requested_radius
                        && validate_text(origin, MAX_TEXT, true).is_ok()
                        && validate_text(summary, 1024, true).is_ok()
                }
            }
    }
}

pub(super) fn definition(mut draft: Draft) -> Draft {
    draft.steps.clear();
    draft
}

impl Memory {
    pub(super) fn observed_collection_minutes(&self, species_count: usize) -> Option<u64> {
        self.missions.iter().rev().find_map(|plan| {
            if plan.state != Lifecycle::Completed || plan.choice.collection()?.species.len() != species_count {
                return None;
            }
            let arrived = plan.steps.first()?.completed_at?;
            let finished = plan.steps.last()?.completed_at?;
            let seconds = u64::try_from(finished.0.checked_sub(arrived.0)?).ok()?;
            (seconds > 0).then(|| seconds.div_ceil(60))
        })
    }

    pub(crate) fn awaiting_collection_redemption(&self, id: Id) -> bool {
        self.missions.iter().rev().find(|plan| plan.objective == id).is_some_and(|plan| {
            plan.state.terminal() && plan.choice.collection().is_some() && outcome::Track::has_held_samples(plan)
        })
    }

    /// Only unfinished commitments may drive current instructions.
    pub(crate) fn current_mission(&self, id: Id) -> Option<MissionView> {
        self.mission_view_matching(id, |plan| !plan.state.terminal())
    }

    pub(crate) fn pending_sale(&self, id: Id) -> Option<&'static str> {
        let plan = self.missions.iter().rev().find(|plan| plan.objective == id)?;
        (plan.state.terminal()).then(|| outcome::Track::pending_sale(plan)).flatten()
    }

    pub(crate) fn mission_view(&self, id: Id) -> Option<MissionView> {
        self.mission_view_matching(id, |_| true)
    }

    pub(crate) fn completed_mission_view(&self, id: Id) -> Option<MissionView> {
        self.mission_view_matching(id, |plan| plan.state == Lifecycle::Completed)
    }

    fn mission_view_matching(&self, id: Id, matches: impl Fn(&Accepted) -> bool) -> Option<MissionView> {
        let plan = self.missions.iter().rev().find(|plan| plan.objective == id && matches(plan))?;
        let next = plan.steps.iter().find(|step| step.completed_at.is_none());
        let route = match &plan.choice.provenance {
            Provenance::Trade { route } => Some(route),
            _ => None,
        };
        let action = match plan.state {
            Lifecycle::Running => next.map(|step| match step.task {
                Task::Sample => plan.sampling_action(step),
                task => {
                    let label = plan.step_label(task);
                    match route {
                        Some(route) if !route.mining && !step.evidence.is_empty() && matches!(task, Task::Acquire | Task::Sell) => {
                            let count = step.totals().unwrap_or_default().0;
                            let (past,verb,stop) = if task == Task::Acquire {("Bought","Buy",&route.pickup)} else {("Sold","Sell",&route.delivery)};
                            format!("{past} {count}/{} t {}. {verb} {} t more at {} in {}.",route.tonnes,route.commodity,route.tonnes-count,stop.station,stop.system)
                        }
                        Some(route) if route.mining && matches!(task, Task::Acquire | Task::Sell) => {
                            let count = step.evidence.last().and_then(|e| e.observation.commerce).map_or(0, |r| r.tonnes);
                            let remaining = route.tonnes.saturating_sub(count);
                            if task == Task::Acquire && let Some(p) = &plan.extraction && !p.in_ring {
                                return format!("Return to {} in {}. Refine {remaining} t more {}. {} t sold, {} t retained for delivery.", route.pickup.station, route.pickup.system, route.commodity, p.sold, p.held);
                            }
                            if task == Task::Acquire {
                                format!("Refined {count}/{} t {}. Refine {remaining} t more at {} in {}.", route.tonnes, route.commodity, route.pickup.station, route.pickup.system)
                            } else {
                                format!("Sold {count}/{} t {}. Sell {remaining} t more at {} in {}.", route.tonnes, route.commodity, route.delivery.station, route.delivery.system)
                            }
                        }
                        Some(route) if matches!(task, Task::Deliver | Task::Sell) => format!(
                            "{label}. Sell {} t {} at {} in {}.", route.tonnes, route.commodity,
                            route.delivery.station, route.delivery.system),
                        Some(route) => format!("{label}.\n{}", route.instructions()),
                        None => label.into(),
                    }
                }
            }),
            Lifecycle::Blocked if let Some(route) = route && route.mining => Some(format!(
                "Progress paused. Compare {} in the ship hold with Transactions and the last verified sale. Check the approved ship and journal coverage. Review a fresh replacement in Objectives before accepting a restart.", route.commodity)),
            Lifecycle::Blocked if route.is_some() => Some(CARGO_ATTRIBUTION_INTERRUPTED.into()),
            Lifecycle::Blocked => Some("Review journal coverage and the available recovery choices.".into()),
            _ => None,
        };
        let timeline = plan.timeline();
        let mut progress: Vec<_> = timeline.iter().flat_map(|step| step.evidence.iter().cloned()).collect();
        if let Some(p) = &plan.extraction { progress.insert(0, p.line()); }
        let (acquisition_cost, gross_sale) = route.map(|r| plan.commercial_amounts(r)).unwrap_or_default();
        let (rewards, settlement) = match route {
            Some(route) => (plan.commercial_receipts(route), Settlement {
                recorded_expenses: plan.outcome.as_ref().filter(|_| !route.mining).and_then(outcome::Track::trade_expenses),
                ..Default::default()
            }),
            None => outcome::statement(plan),
        };
        let leg = next
            .filter(|_| {
                plan.state == Lifecycle::Running
                    && self.active == Some(id)
                    && self
                        .objective(id)
                        .is_some_and(|o| o.status == super::Status::Running)
            })
            .map(|step| {
                let (system, site) = if let Some(route) = route {
                    let stop = if matches!(step.task, Task::Pickup | Task::Acquire) {
                        &route.pickup
                    } else {
                        &route.delivery
                    };
                    (stop.system.clone(), stop.station.clone())
                } else {
                    (
                        plan.choice.target.system.clone(),
                        plan.choice.target.body.clone(),
                    )
                };
                MissionLeg {
                    activation: (plan.activation.identity,plan.activation.coverage),
                    objective: id,
                    version: (plan.id, plan.revision),
                    system,
                    site,
                    task: plan.step_label(step.task),
                    stop: route.filter(|r| !r.mining).map(|r| {
                        let pickup = matches!(step.task, Task::Pickup | Task::Acquire);
                        let recorded = if matches!(step.task, Task::Acquire | Task::Sell) {
                            step.totals().unwrap_or_default().0
                        } else { 0 };
                        crate::station::Stop {
                            route: r.clone(), pickup, remaining: r.tonnes.saturating_sub(recorded),
                        }
                    }),
                }
            });
        Some(MissionView {
            leg,
            confirmed: plan
                .steps
                .iter()
                .filter(|s| s.completed_at.is_some())
                .count(),
            last_confirmed: plan
                .steps
                .iter()
                .rev()
                .find_map(|s| Some((plan.step_label(s.task), s.completed_at?))),
            rewards,
            settlement,
            trade: plan.choice.activity == Activity::Trade,
            acquisition_cost,
            held_cost: route.filter(|r| !r.mining && plan.state == Lifecycle::Running).and_then(|_| {
                let (bought, cost) = plan.steps.iter().find(|s| s.task == Task::Acquire)?.totals()?;
                let sold = plan.steps.iter().find(|s| s.task == Task::Sell).and_then(Step::totals).unwrap_or_default().0;
                if bought <= sold || cost == 0 { return None; }
                let realized = (u128::from(cost) * u128::from(sold) + u128::from(bought)/2) / u128::from(bought);
                Some((bought - sold, cost.checked_sub(realized.try_into().ok()?)?))
            }),
            gross_sale,
            destination: plan.choice.destination(),
            blocked: plan.state == Lifecycle::Blocked,
            suspended: plan.state == Lifecycle::Suspended,
            historical: plan.state.terminal(),
            status: plan.headline(),
            completed: plan.state == Lifecycle::Completed,
            action,
            progress,
            reward_rows: match route {
                None => outcome::reward_rows(plan),
                Some(route) if !route.mining => plan.trade_rows(route),
                _ => Vec::new(),
            },
            timeline,
            analyses: plan.analyses().filter_map(|event| {
                let species = event.observation.species.as_deref()?;
                let name = nexus_data::exobio::species(species).map_or(species, |record| record.name);
                Some((name.to_owned(), event.at))
            }).collect(),
            finish_early: plan.state == Lifecycle::Running && plan.partial_collection(),
            collection: plan.choice.collection().map(|scope| {
                let analysed = plan.analyses().count();
                format!("{analysed} of {} species analysed · {} outstanding",
                    scope.species.len(), scope.species.len().saturating_sub(analysed))
            }),
        })
    }

    pub(crate) fn mission_version(&self, id: Id) -> Option<(u8, i64)> {
        self.missions.iter().rev().find(|plan| plan.objective == id)
            .map(|plan| (plan.id, plan.revision))
    }

    pub(crate) fn mission_heading(&self, id: Id) -> Option<String> {
        self.missions.iter().rev().find(|plan| plan.objective == id && !plan.state.terminal()).map(Accepted::headline)
    }

    pub(crate) fn mission_lines(&self, id: Id) -> Option<Vec<String>> {
        self.missions
            .iter()
            .rev()
            .find(|plan| plan.objective == id)
            .map(|plan| {
                let mut lines = plan.lines();
                if let Some(recovery) = self.mission_recovery(id) {
                    lines.extend(recovery.lines());
                }
                lines
            })
    }

    pub(crate) fn mission_recovery(&self, id: Id) -> Option<&recovery::Recovery> {
        self.recovery.as_ref().filter(|recovery| recovery.objective == id)
    }

    pub(crate) fn earlier_missions(&self, id: Id) -> impl Iterator<Item = Vec<String>> + '_ {
        self.missions.iter().rev().filter(move |plan| plan.objective == id && plan.state.terminal()).map(Accepted::lines)
    }

    pub(crate) fn mission_available(&self) -> bool {
        self.mission_storage
    }

    pub(crate) fn has_current_mission(&self, id: Id) -> bool {
        self.missions
            .iter()
            .any(|plan| plan.objective == id && !plan.state.terminal())
    }
}

impl Accepted {
    pub fn new(
        memory: &Memory,
        objective: Id,
        revision: i64,
        choice: Choice,
        activation: Cursor,
    ) -> Outcome<Self> {
        let saved = memory
            .objective(objective)
            .filter(|saved| saved.status == Status::Running && memory.active == Some(objective))
            .ok_or("Select a running objective before accepting a mission.")?;
        if memory.has_current_mission(objective) {
            return Err("Abandon the current mission before accepting another.".into());
        }
        let id = memory
            .missions
            .iter()
            .filter(|plan| plan.objective == objective)
            .map(|plan| plan.id)
            .max()
            .unwrap_or(0)
            + 1;
        if id > MAX_PLANS {
            return Err("This objective reached its retained mission limit.".into());
        }
        let steps = choice
            .tasks()
            .iter()
            .enumerate()
            .map(|(position, &task)| Step {
                task,
                after: if position == 0 {
                    vec![]
                } else {
                    vec![position as u8]
                },
                completed_at: None,
                evidence: vec![],
            })
            .collect();
        let plan = Self {
            objective,
            id,
            accepted_revision: revision,
            revision,
            definition: definition(saved.draft.clone()),
            choice,
            cursor: activation.clone(),
            activation,
            paused_at: None,
            sample_floor: None,
            state: Lifecycle::Running,
            steps,
            outcome: None,
            extraction: None,
        };
        plan.validate()?;
        Ok(plan)
    }

    pub fn validate(&self) -> Outcome<()> {
        let mut valid = self.objective > 0
            && (1..=MAX_PLANS).contains(&self.id)
            && self.accepted_revision > 0
            && self.revision >= self.accepted_revision
            && self.definition.steps.is_empty()
            && self.definition.validate().is_ok()
            && self.choice.valid()
            && self.extraction.as_ref().is_none_or(|p| p.valid(self))
            && self.activation.valid()
            && self.cursor.valid()
            && self.activation.order() <= self.cursor.order()
            && self.paused_at.as_ref().is_none_or(|pause| {
                pause.valid()
                    && pause.order() >= self.cursor.order()
                    && self.state != Lifecycle::Running
            })
            && self.sample_floor.as_ref().is_none_or(|floor| {
                floor.valid()
                    && floor.order() > self.activation.order()
                    && floor.order() <= self.cursor.order()
            })
            && self.steps.len() == self.choice.tasks().len()
            && self.outcome.as_ref().is_none_or(|track| track.valid(self));
        let mut last = self.activation.order();
        for (position, step) in self.steps.iter().enumerate() {
            let expected = self.choice.tasks().get(position).copied();
            valid &= expected == Some(step.task)
                && if position == 0 {
                    step.after.is_empty()
                } else {
                    step.after == [position as u8]
                };
            valid &= step.evidence.len() <= MAX_EVIDENCE
                && (step.evidence.is_empty()
                    || position == 0
                    || self.steps[position - 1].completed_at.is_some());
            for (i, evidence) in step.evidence.iter().enumerate() {
                let order = evidence.locator.order();
                valid &= (evidence.observation.folded.is_empty()
                    || (self.choice.activity == Activity::Trade && matches!(step.task, Task::Acquire | Task::Sell)))
                    && evidence.locator.valid()
                    && last < order
                    && order <= self.cursor.order()
                    && step.accepts(evidence)
                    && self.matches_target(step.task, &evidence.observation);
                last = order;
                if step.task == Task::Sample && evidence.kind != Kind::Log {
                    valid &= i
                        .checked_sub(1)
                        .and_then(|index| step.evidence.get(index))
                        .is_some_and(|previous| {
                            previous.observation == evidence.observation
                                && matches!(
                                    (previous.kind, evidence.kind),
                                    (Kind::Log, Kind::Sample) | (Kind::Sample, Kind::Analyse)
                                )
                        });
                }
            }
            if step.task == Task::Sample && let Some(scope) = self.choice.collection() {
                let analyses: Vec<_> = step.analyses().collect();
                valid &= step.evidence.iter().all(|event| scope.contains(event))
                    && analyses.iter().enumerate().all(|(index, event)| {
                        !analyses[..index].iter().any(|prior| event.same_species(prior))
                    });
            }
            let expected_time = step
                .evidence
                .last()
                .filter(|e| step.completes(e.kind, self.choice.collection()) && self.choice.full_quantity(step))
                .map(|e| e.at);
            valid &= step.completed_at == expected_time;
            if self.choice.activity == Activity::Trade && matches!(step.task, Task::Acquire | Task::Sell) {
                let Provenance::Trade {route} = &self.choice.provenance else {return Err("Invalid trade.".into())};
                let mut seen = std::collections::HashSet::new();
                valid &= step.totals().is_some_and(|(qty,_)| qty <= route.tonnes)
                    && step.evidence.iter().all(|e| {
                        let prior = &e.observation.folded;
                        prior.len() < MAX_EVIDENCE
                            && e.observation.commerce.is_some_and(|r| r.tonnes > prior.len() as u64 && r.total >= r.tonnes)
                            && seen.insert(e.locator.digest)
                            && prior.iter().all(|digest| seen.insert(*digest))
                    });
            } else if step.task != Task::Sample {
                valid &= step.evidence.len() <= 1;
            }
        }
        valid &= (self.state == Lifecycle::Completed)
            == self.steps.iter().all(|step| step.completed_at.is_some());
        valid
            .then_some(())
            .ok_or_else(|| "Saved mission failed validation.".into())
    }

    pub fn apply(&mut self, event: &journal::Observation) -> Outcome<()> {
        // A replayed observation cannot advance another step or resurrect a retired plan.
        if self.state != Lifecycle::Running || event.cursor.order() <= self.cursor.order() || self.steps.iter().flat_map(|s| &s.evidence)
            .any(|seen| seen.locator.order() >= event.cursor.order()) {
            return Ok(());
        }
        let Some((position, step)) = self
            .steps
            .iter()
            .enumerate()
            .find(|(_, step)| step.completed_at.is_none())
        else {
            return Ok(());
        };
        if step
            .after
            .iter()
            .any(|&id| self.steps[usize::from(id) - 1].completed_at.is_none())
        {
            return Ok(());
        }
        if let Provenance::Trade { route } = &self.choice.provenance && route.mining {
            return self.apply_extraction(event, &route.clone());
        }
        let candidate = if let Provenance::Trade { route } = &self.choice.provenance {
            if self.steps.iter().flat_map(|s| &s.evidence).any(|e| e.locator.digest == event.cursor.digest || e.observation.folded.contains(&event.cursor.digest)) {
                return Ok(());
            }
            if event.scoped && matches!(event.event,nexus_journal::Event::MarketBuy(_) | nexus_journal::Event::MarketSell(_))
                && self.outcome.as_ref().is_some_and(|track|track.predates_approval(event.at)) {
                return Ok(());
            }
            if !self.check_hold(event, route) {return Err(CARGO_ATTRIBUTION_INTERRUPTED.into());}
            let candidate = route.evidence(event, step.task);
            if let Some(receipt) = candidate.as_ref().and_then(|e| e.observation.commerce)
                && receipt.tonnes > 0 {
                let (qty,total) = step.totals().ok_or(CARGO_ATTRIBUTION_INTERRUPTED)?;
                if qty.checked_add(receipt.tonnes).is_none_or(|n| n > route.tonnes)
                    || total.checked_add(receipt.total).is_none() {
                    return Err(CARGO_ATTRIBUTION_INTERRUPTED.into());
                }
            }
            if candidate.is_none() && (event.scoped || event.unowned) && route.disrupts(event, step.task) {
                return Err("Cargo attribution needs verification.".into());
            }
            candidate
        } else {
            event.evidence(&self.choice.target, step.task)
        };
        let Some(evidence) = candidate else {
            if step.task == Task::Sample && (event.organic() || event.breaks_sampling()) {
                self.sample_floor = Some(event.cursor.clone());
            }
            return Ok(());
        };
        if !self.matches_target(step.task, &evidence.observation) || !step.accepts(&evidence) {
            if step.task == Task::Sample {
                self.sample_floor = Some(event.cursor.clone());
            }
            return Ok(());
        }
        let collection = self.choice.collection();
        let step = &mut self.steps[position];
        if step.task == Task::Sample && let Some(scope) = collection {
            if !scope.contains(&evidence) || step.analyses().any(|prior| evidence.same_species(prior)) {
                if evidence.kind == Kind::Log {
                    self.sample_floor = Some(event.cursor.clone());
                }
                return Ok(());
            }
            if evidence.kind == Kind::Log {
                let retained = step.evidence.iter().rposition(|event| event.kind == Kind::Analyse)
                    .map_or(0, |index| index + 1);
                step.evidence.truncate(retained);
            }
        }
        if step.task == Task::Sample && !step.admits_sample(&evidence, self.sample_floor.as_ref()) {
            if !step.evidence.last().is_some_and(|previous| {
                previous.kind == evidence.kind && previous.observation == evidence.observation
            }) {
                self.sample_floor = Some(event.cursor.clone());
            }
            return Ok(());
        }
        if step.evidence.len() == MAX_EVIDENCE && self.choice.activity == Activity::Trade
            && matches!(step.task, Task::Acquire | Task::Sell)
        {
            step.compact_receipts()?;
        }
        if step.evidence.len() >= MAX_EVIDENCE {
            return Err("The mission reached its evidence limit.".into());
        }
        let (kind, at) = (evidence.kind, evidence.at);
        step.evidence.push(evidence);
        if self.choice.full_quantity(step) && step.completes(kind, collection) {
            step.completed_at = Some(at);
        }
        if self.steps.iter().all(|step| step.completed_at.is_some()) {
            self.state = Lifecycle::Completed;
        }
        Ok(())
    }

    fn matches_target(&self, task: Task, observed: &Observed) -> bool {
        if let Provenance::Trade { route } = &self.choice.provenance {
            return route.matches_observation(task, observed);
        }
        let system = self.system_id();
        let body = self.body_id();
        system.is_none_or(|id| id == observed.system)
            && (task == Task::Arrive || body.is_none_or(|id| Some(id) == observed.body))
    }

    pub(super) fn analyses(&self) -> impl Iterator<Item = &Evidence> {
        self.steps.iter().flat_map(Step::analyses)
    }

    fn partial_collection(&self) -> bool {
        self.choice.collection().is_some() && self.analyses().next().is_some()
    }

    fn headline(&self) -> String {
        format!(
            "{} · {}",
            self.choice.destination(),
            if self.outcome.as_ref().is_some_and(|track| track.replaced) {
                "Replaced"
            } else if self.state == Lifecycle::Abandoned && self.partial_collection() {
                "Finished early · partial collection"
            } else if self.state == Lifecycle::Completed && self.choice.collection().is_some()
                && outcome::Track::has_held_samples(self)
            {
                "Collection complete · samples held"
            } else {
                self.state.label()
            }
        )
    }

    fn lines(&self) -> Vec<String> {
        let mut lines = vec![self.headline()];
        if self.choice.activity==Activity::SurveyAndSample {
            let target=self.choice.collection().map_or(1,|c|c.species.len());
            lines.push(format!("Accepted scope · {} of {target} analyses on this target. Other discoveries and sales are tracked separately.",self.analyses().count()));
        }
        if let Provenance::Trade { route } = &self.choice.provenance {
            if route.mining {
                lines.push(route.instructions());
            } else {
                lines.push(format!("Approved trade · {} t {} · {} in {} to {} in {}",
                    route.tonnes,route.commodity,route.pickup.station,route.pickup.system,route.delivery.station,route.delivery.system));
            }
            lines.extend(self.commercial_receipts(route));
            if self.state == Lifecycle::Blocked {
                lines.push(CARGO_ATTRIBUTION_INTERRUPTED.into());
            }
            if let Some(p) = &self.extraction { lines.push(p.line()); }
            lines.extend(self.progress_lines());
            return lines;
        }
        lines.extend(self.progress_lines());
        if let Provenance::Search { summary, .. } = &self.choice.provenance {
            lines.push(summary.clone());
        }
        lines.extend(outcome::statement(self).0);
        lines
    }

    fn commercial_amounts(&self, route: &commerce::Trade) -> (Option<u64>, Option<u64>) {
        if route.mining
            && let Some(progress) = &self.extraction
        {
            return (None, (progress.gross > 0).then_some(progress.gross));
        }
        let amount = |task| {
            self.steps
                .iter()
                .find(|s| s.task == task)?
                .totals()
                .map(|(_, total)| total)
                .filter(|n| *n > 0)
        };
        (amount(Task::Acquire), amount(Task::Sell))
    }

    fn commercial_receipts(&self, route: &commerce::Trade) -> Vec<String> {
        let mut lines = Vec::new();
        let (cost, gross) = self.commercial_amounts(route);
        if route.mining {
            if let Some(sold) = gross {
                lines.push(format!(
                    "Journal mining sale · {} Cr gross. Operating costs are unverified.",
                    nexus_data::names::group_unsigned(sold)
                ));
            }
        } else if let Some(bought) = cost {
            lines.push(format!(
                "Journal purchase · {} Cr",
                nexus_data::names::group_unsigned(bought)
            ));
            if let Some(sold) = gross {
                let qty = self
                    .steps
                    .iter()
                    .find(|s| s.task == Task::Sell)
                    .and_then(Step::totals)
                    .unwrap_or_default()
                    .0;
                if qty < route.tonnes {
                    let basis = u128::from(bought) * u128::from(qty);
                    let margin = i128::from(sold)
                        - ((basis + u128::from(route.tonnes) / 2) / u128::from(route.tonnes))
                            as i128;
                    let precision = if basis % u128::from(route.tonnes) == 0 {
                        ""
                    } else {
                        "approximately "
                    };
                    lines.push(format!("Journal sale · {qty}/{} t · {} Cr gross · {precision}{margin} Cr realized margin at weighted average cost before operating costs", route.tonnes,nexus_data::names::group_unsigned(sold)));
                    return lines;
                }
                let margin = i128::from(sold) - i128::from(bought);
                lines.push(format!("Journal sale · {} Cr gross · {margin} Cr commodity margin before operating costs",
                    nexus_data::names::group_unsigned(sold)));
                if let Some(expenses) = self
                    .outcome
                    .as_ref()
                    .and_then(outcome::Track::recorded_trade_costs)
                    && expenses > 0
                {
                    let after = margin - i128::from(expenses);
                    lines.push(format!("{after} Cr after {expenses} Cr recorded fuel and services. Other costs may apply."));
                }
            }
        }
        lines
    }

    fn sampling_action(&self, step: &Step) -> String {
        if let Some(last) = step.evidence.last().filter(|event| {
            matches!(event.kind, Kind::Log | Kind::Sample)
                && self.sample_floor.as_ref().is_none_or(|floor| floor.order() < event.locator.order())
        }) {
            let species = last.observation.species.as_deref().unwrap_or("the same species");
            let name = nexus_data::exobio::species(species).map_or(species, |record| record.name);
            let number = if last.kind == Kind::Log { "second" } else { "third" };
            return format!("Find a genetically distinct patch of {name} and take the {number} sample.");
        }
        let scope = self.choice.collection();
        let target = scope.and_then(|scope| scope.species.iter().find(|species| {
            !step.analyses().any(|e| e.observation.species.as_deref()
                .is_some_and(|seen| Collection::matches(species, seen)))
        }));
        let name = target.map_or("a biological signal", |species| {
            nexus_data::exobio::species(species).map_or(species.as_str(), |record| record.name)
        });
        let source = if scope.is_some_and(|s| s.predicted) { "predicted " } else { "" };
        let stage = if step.analyses().next().is_none() { "Mapped" } else { "Next species" };
        format!("{stage}. Check the DSS filter for {source}{name}. Land in a highlighted area and use the Artemis Genetic Sampler on three distinct patches of the same species.")
    }

    fn step_label(&self, task: Task) -> &'static str {
        match (self.choice.activity, task) {
            (Activity::Mining, Task::Pickup) => "Enter the mining ring",
            (Activity::Mining, Task::Acquire) => "Extract and refine the planned cargo",
            _ => task.label(),
        }
    }

    fn progress_lines(&self) -> Vec<String> {
        self.timeline().into_iter().flat_map(|step| step.evidence).collect()
    }

    fn timeline(&self) -> Vec<TimelineStep> {
        let mut timeline = Vec::new();
        let mut first_incomplete = true;
        for step in &self.steps {
            let stage = if step.completed_at.is_some() {
                StepState::Completed
            } else if std::mem::take(&mut first_incomplete) {
                match self.state {
                    Lifecycle::Running => StepState::Current,
                    Lifecycle::Blocked => StepState::Blocked,
                    _ => StepState::Pending,
                }
            } else {
                StepState::Pending
            };
            let mut lines = Vec::new();
            if let Provenance::Trade { route } = &self.choice.provenance
                && let Some((qty,_)) = step.totals() && qty > 0 {
                let verb = if step.task == Task::Sell {"Sold"} else if route.mining {"Refined"} else {"Bought"};
                lines.push(format!("{verb} {qty}/{} t {}",route.tonnes,route.commodity));
            }
            let state = if let Some(at) = step.completed_at {
                format!("Verified {}", at.to_local_string("%d %b %Y, %H:%M:%S"))
            } else if let Some(last) = step.evidence.last()
                && self
                    .sample_floor
                    .as_ref()
                    .is_none_or(|floor| floor.order() < last.locator.order())
            {
                match last.kind {
                    Kind::Log => "First sample recorded".into(),
                    Kind::Sample => "Two samples recorded".into(),
                    _ => "Pending".into(),
                }
            } else {
                "Pending".into()
            };
            if step.task == Task::Sample
                && let Some(at) = self.outcome.as_ref().and_then(|track| track.landed)
            {
                lines.push(format!("Target touchdown confirmed {}", at.to_iso()));
            }
            if step.task == Task::Sample && let Some(scope) = self.choice.collection() {
                let completed = step.analyses().count();
                lines.push(format!("Species analysed · {completed}/{} · {state}", scope.species.len()));
                let pending: Vec<_> = scope.species.iter().filter(|planned| {
                    !step.analyses().any(|event| Collection::matches(
                        planned, event.observation.species.as_deref().unwrap_or_default()))
                }).map(String::as_str).collect();
                let completed_names: Vec<_> = step.analyses().filter_map(|event| {
                    let symbol = event.observation.species.as_deref()?;
                    Some(nexus_data::exobio::species(symbol).map_or(symbol, |species| species.name))
                }).collect();
                if !completed_names.is_empty() {
                    lines.push(format!("Journal-confirmed analyses · {}", completed_names.join(", ")));
                }
                if !pending.is_empty() {
                    let basis = if scope.predicted { "Predicted" } else { "Community-recorded" };
                    lines.push(format!("{basis} species outstanding · {}", pending.join(", ")));
                }
            } else {
                lines.push(format!("{} · {state}", self.step_label(step.task)));
            }
            timeline.push(TimelineStep { title: self.step_label(step.task), state: stage, evidence: lines });
        }
        timeline
    }
}

impl Task {
    fn label(self) -> &'static str {
        match self {
            Self::Arrive => "Arrive in the destination system",
            Self::Survey => "Scan the destination body",
            Self::Map => "Complete the surface map",
            Self::Sample => "Collect and analyse one species",
            Self::Pickup => "Dock at the pickup market",
            Self::Acquire => "Purchase planned cargo",
            Self::Deliver => "Dock at the delivery market",
            Self::Sell => "Sell the planned cargo",
        }
    }
}

impl Evidence {
    fn same_species(&self, other: &Self) -> bool {
        self.observation.species.as_deref().zip(other.observation.species.as_deref())
            .is_some_and(|(a, b)| Collection::matches(a, b))
    }
}

impl Step {
    fn analyses(&self) -> impl Iterator<Item = &Evidence> {
        self.evidence.iter().filter(|event| event.kind == Kind::Analyse)
    }

    fn completes(&self, kind: Kind, scope: Option<&Collection>) -> bool {
        self.completed(kind) && (self.task != Task::Sample
            || scope.is_none_or(|scope| self.analyses().count() == scope.species.len()))
    }

    fn completed(&self, kind: Kind) -> bool {
        matches!(
            (self.task, kind),
            (Task::Arrive, Kind::Arrival)
                | (Task::Survey, Kind::Scan)
                | (Task::Map, Kind::Mapping)
                | (Task::Sample, Kind::Analyse)
                | (Task::Acquire, Kind::Acquired)
                | (Task::Pickup | Task::Deliver, Kind::Delivered)
                | (Task::Sell, Kind::Sold)
        )
    }

    fn accepts(&self, evidence: &Evidence) -> bool {
        let observed = &evidence.observation;
        if matches!(self.task, Task::Pickup | Task::Acquire | Task::Deliver | Task::Sell) {
            return self.completed(evidence.kind) && observed.commerce.is_some()
                && observed.body.is_none() && observed.species.is_none() && observed.variant.is_none();
        }
        observed.system != 0 && observed.commerce.is_none()
            && (self.task == Task::Arrive || observed.body.is_some())
            && if self.task == Task::Sample {
                matches!(evidence.kind, Kind::Log | Kind::Sample | Kind::Analyse)
                    && observed
                        .species
                        .as_ref()
                        .is_some_and(|value| validate_text(value, MAX_TEXT, true).is_ok())
                    && observed
                        .variant
                        .as_ref()
                        .is_some_and(|value| validate_text(value, MAX_TEXT, true).is_ok())
            } else {
                self.completed(evidence.kind)
                    && observed.species.is_none()
                    && observed.variant.is_none()
            }
    }

    fn admits_sample(&self, evidence: &Evidence, floor: Option<&Cursor>) -> bool {
        evidence.kind == Kind::Log
            || self.evidence.last().is_some_and(|previous| {
                previous.observation == evidence.observation
                    && floor.is_none_or(|floor| floor.order() < previous.locator.order())
                    && matches!(
                        (previous.kind, evidence.kind),
                        (Kind::Log, Kind::Sample) | (Kind::Sample, Kind::Analyse)
                    )
            })
    }
}

#[cfg(test)]
pub(crate) fn populate_recovery_fixture(memory: &mut Memory, model: &nexus_model::Model) {
    populate_mission_fixture(memory, true);
    let plan = &memory.missions[0];
    memory.recovery = recovery::Inputs::capture(
        plan,
        super::assessment::AssessmentEvidence::capture(model, true),
    ).map(|input| {
        input.recommend(|| super::plan::fixture_input(memory, 1, model, true).recovery_choices(plan))
    });
}

#[cfg(any(test, debug_assertions))]
pub(crate) fn populate_mission_fixture(memory: &mut Memory, blocked: bool) {
    memory.missions.clear();
    let id = memory.active.unwrap();
    let choice = Choice {
        target: Target {
            system: "Fixture destination".into(),
            body: "Fixture destination 1".into(),
            system_id: Some(10),
            body_id: Some(1),
        },
        activity: Activity::Mapping,
        estimate: None,
        provenance: Provenance::Local {
            observed_at: Timestamp(42),
        },
    };
    let cursor = Cursor {
        segment: "Journal.2026-12-03T170000.01.log".into(),
        identity: [1; 16],
        prefix: [2; 32],
        offset: 0,
        len: 20,
        end: 21,
        digest: [3; 32],
        coverage: [4; 32],
    };
    let mut plan = Accepted::new(memory, id, 1, choice, cursor).unwrap();
    if blocked {
        plan.state = Lifecycle::Blocked;
    }
    memory.missions = vec![plan];
    memory.mission_storage = true;
}
