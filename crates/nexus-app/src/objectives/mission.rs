use super::{Draft, Id, MAX_TEXT, Memory, Outcome, Status, validate_text};
use nexus_journal::Timestamp;
use serde::{Deserialize, Serialize};

pub(crate) mod commerce;
pub(super) mod journal;
pub(super) mod outcome;
pub(super) mod recovery;
#[cfg(test)]
mod tests;

pub(super) const MAX_PLANS: u8 = 8;
pub(super) const MAX_EVIDENCE: usize = 16;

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
    },
    Local {
        observed_at: Timestamp,
    },
    Trade { route: commerce::Trade },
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
}

impl Target {
    pub(super) fn named(&self, system: &str, body: &str) -> bool {
        self.system.eq_ignore_ascii_case(system) && self.body.eq_ignore_ascii_case(body)
    }
}

impl Choice {
    pub(super) fn opportunity_id(&self) -> String {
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
            Activity::SurveyAndSample => "Survey, map and analyse a species",
            Activity::Mapping => "Map this body",
            Activity::Trade => "Buy and deliver cargo",
            Activity::Mining => "Mine and deliver one tonne",
        }
    }

    pub(crate) fn preview_system_name(&self) -> &str {
        match &self.provenance {
            Provenance::Trade { route } if route.travel_to_pickup => &route.pickup.system,
            _ => self.system_name(),
        }
    }

    pub(crate) fn preview_steps(&self) -> impl Iterator<Item = String> {
        self.tasks().iter().map(|task| {
            if let Provenance::Trade { route } = &self.provenance {
                match task {
                    Task::Pickup => return format!("Travel to {} in {}.", route.pickup.station, route.pickup.system),
                    Task::Deliver => return format!("Deliver the cargo to {} in {}.", route.delivery.station, route.delivery.system),
                    _ => {}
                }
            }
            match task {
                Task::Arrive => "Travel to the target system.",
                Task::Survey => "Resolve and verify the target body.",
                Task::Map => "Map the body with the Detailed Surface Scanner.",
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
        self.missions.iter().rev().filter(move |plan| plan.objective == id).skip(1).map(Accepted::lines)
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
                valid &= evidence.locator.valid()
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
            let expected_time = step
                .evidence
                .last()
                .filter(|e| step.completed(e.kind))
                .map(|e| e.at);
            valid &= step.completed_at == expected_time;
            if step.task != Task::Sample {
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
        let candidate = if let Provenance::Trade { route } = &self.choice.provenance {
            let candidate = route.evidence(event, step.task);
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
        let step = &mut self.steps[position];
        if step.task == Task::Sample && !step.admits_sample(&evidence, self.sample_floor.as_ref()) {
            if !step.evidence.last().is_some_and(|previous| {
                previous.kind == evidence.kind && previous.observation == evidence.observation
            }) {
                self.sample_floor = Some(event.cursor.clone());
            }
            return Ok(());
        }
        if step.evidence.len() >= MAX_EVIDENCE {
            return Err("The mission reached its evidence limit.".into());
        }
        if step.completed(evidence.kind) {
            step.completed_at = Some(evidence.at);
        }
        step.evidence.push(evidence);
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

    fn lines(&self) -> Vec<String> {
        let mut lines = vec![format!(
            "{} · {}",
            self.choice.destination(),
            if self.outcome.as_ref().is_some_and(|track| track.replaced) {
                "Replaced"
            } else {
                self.state.label()
            }
        )];
        if let Provenance::Trade { route } = &self.choice.provenance {
            lines.push(route.instructions());
            let receipts = self.steps.iter().filter_map(|step| step.evidence.last()?.observation.commerce);
            let mut cash = receipts.filter(|receipt| receipt.total > 0).map(|receipt| receipt.total);
            if route.mining {
                if let Some(sold) = cash.next() {
                    lines.push(format!("Journal mining sale · {} Cr gross. Operating costs are unverified.",
                        nexus_data::names::group_unsigned(sold)));
                }
            } else if let Some(bought) = cash.next() {
                lines.push(format!("Journal purchase · {} Cr", nexus_data::names::group_unsigned(bought)));
                if let Some(sold) = cash.next() {
                    let margin = i128::from(sold) - i128::from(bought);
                    lines.push(format!("Journal sale · {} Cr gross · {margin} Cr commodity margin before operating costs",
                        nexus_data::names::group_unsigned(sold)));
                }
            }
            if self.state == Lifecycle::Blocked {
                lines.push("Cargo attribution is interrupted. Review the hold and journal before abandoning this mission and planning another.".into());
            }
        }
        for step in &self.steps {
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
            lines.push(format!("{} · {state}", step.task.label()));
        }
        if let Provenance::Search { summary, .. } = &self.choice.provenance {
            lines.push(summary.clone());
        }
        lines.extend(outcome::lines(self));
        lines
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

impl Step {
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

#[cfg(test)]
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
