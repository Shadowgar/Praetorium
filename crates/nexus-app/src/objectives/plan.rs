mod mission;
pub(crate) mod spatial;
pub(crate) use mission::mapping_gain;

use super::assessment::{
    AssessedProgress, Assessment, AssessmentEvidence, AssessmentResult, EvidenceState, Selection,
    assess,
};
use super::guidance::Guidance;
use super::store::Scope;
use super::{Author, Criterion, Draft, Id, MAX_TEXT, Memory, Status};
pub(crate) use mission::Completion;
use mission::Mission;
use crate::pages::exobio::evidence::SearchEvidence;
use nexus_journal::Timestamp;
use nexus_model::Model;

pub(crate) fn opportunity_needed(
    model: &Model,
    snapshot: (&Memory, i64),
    searches: &SearchEvidence,
) -> bool {
    let evidence = AssessmentEvidence::capture(model, true).with_searches(Some(searches));
    matches!(assess(Some(snapshot), Selection::Active, evidence),
        AssessmentResult::Assessed(assessment)
            if Mission::generate(&assessment, evidence).is_some_and(|mission| mission.needs_opportunity()))
}

const MAX_PLAN_STEPS: usize = 5;
const MAX_PREREQUISITES: usize = 4;

#[derive(PartialEq, Eq)]
pub(crate) struct DisplayRevision {
    objective: Id,
    epoch: u64,
    commander: u64,
    source: u64,
    snapshot: i64,
    events: u64,
    route: u64,
    live: bool,
    aboard: bool,
    searches: u64,
    income_fresh: bool,
    needed_services: nexus_galaxy::Services,
}

/// One immutable assessment per commander, objective revision and evidence snapshot.
#[derive(Default)]
pub(crate) struct Recommendations {
    change: Option<String>,
    current: Option<(DisplayRevision, Option<std::sync::Arc<PlanProposal>>)>,
}

impl Recommendations {
    pub(crate) fn refresh(&mut self, input: PlanInput<'_>, id: Id) {
        let key = input.display_revision(id);
        if self.current.as_ref().is_some_and(|(old, _)| *old == key) { return; }
        let proposal = input.generate(id).ok().filter(|p| p.mission.is_some()).map(std::sync::Arc::new);
        self.change = match (&self.current, &proposal) {
            (Some((prior, Some(previous))), Some(next)) if prior.epoch == key.epoch
                && prior.commander == key.commander && prior.source == key.source
                && prior.objective == key.objective && previous.goal() == next.goal() => {
                match (previous.primary(), next.primary()) {
                    (Some(old), Some(new)) if old.id != new.id => {
                        let cause = if prior.searches != key.searches || prior.income_fresh != key.income_fresh {
                            "Research evidence changed"
                        } else if prior.route != key.route {
                            "The plotted route changed"
                        } else { "The objective or journal evidence changed" };
                        Some(format!("{cause}. Proposal changed from {} to {}. No mission accepted.", old.destination, new.destination))
                    }
                    (Some(old), Some(new)) if old.id == new.id => self.change.take(),
                    _ => None,
                }
            }
            _ => None,
        };
        self.current = Some((key, proposal));
    }
}

#[derive(Clone, Copy)]
pub(crate) struct PlanInput<'a> {
    scope: &'a Scope,
    epoch: u64,
    snapshot: (&'a Memory, i64),
    model: &'a Model,
    live: bool,
    searches: Option<&'a SearchEvidence>,
    shared: Option<&'a Recommendations>,
}

impl<'a> PlanInput<'a> {
    pub(crate) fn engineering(self, draft: &super::Draft) -> Option<String> {
        crate::ai_tools::engineering::progress(draft, AssessmentEvidence::capture(self.model, self.live))
    }

    pub(super) fn new(
        scope: &'a Scope,
        epoch: u64,
        snapshot: (&'a Memory, i64),
        model: &'a Model,
        live: bool,
    ) -> Self {
        Self {
            scope,
            epoch,
            snapshot,
            model,
            live,
            searches: None,
            shared: None,
        }
    }

    pub(crate) fn with_recommendations(mut self, shared: &'a Recommendations) -> Self {
        self.shared = Some(shared);
        self
    }

    pub(crate) fn proposal_change(self, id: Id) -> Option<&'a str> {
        let shared = self.shared?;
        let (key, _) = shared.current.as_ref()?;
        (*key == self.display_revision(id)).then_some(shared.change.as_deref()).flatten()
    }

    pub(crate) fn recommendation(self, id: Id) -> Option<std::sync::Arc<PlanProposal>> {
        if self.snapshot.0.has_current_mission(id) { return None; }
        if let Some(shared) = self.shared {
            let (key, proposal) = shared.current.as_ref()?;
            return (*key == self.display_revision(id)).then(|| proposal.clone()).flatten();
        }
        // Standalone planner consumers (including isolated previews) have no service.
        self.generate(id).ok().filter(|p| p.mission.is_some()).map(std::sync::Arc::new)
    }

    pub(crate) fn with_searches(mut self, searches: &'a SearchEvidence) -> Self {
        self.searches = Some(searches);
        self
    }

    pub(crate) fn assess(self, selection: Selection) -> AssessmentResult<'a> {
        let snapshot =
            (self.model.verified_fid() == Some(self.scope.fid.as_str())).then_some(self.snapshot);
        assess(
            snapshot,
            selection,
            AssessmentEvidence::capture(self.model, self.live),
        )
    }

    pub(crate) fn display_revision(self, objective: Id) -> DisplayRevision {
        let evidence = AssessmentEvidence::capture(self.model,self.live);
        DisplayRevision { objective, epoch: self.epoch, commander: self.model.active_generation(),
            source: self.model.source_generation(), snapshot: self.snapshot.1, events: self.model.events_applied,
            route: self.model.active().map_or(0, |g| g.nav_route_revision), live: self.live,
            aboard: evidence.aboard_mapping_ship(), needed_services: super::opportunities::needed_services(evidence), income_fresh: self.searches.is_some_and(|s| s.income_fresh()),
            searches: self.searches.map_or(0, |s| s.revision()) }
    }

    pub(crate) fn recovery_line(self, id: Id) -> Option<String> {
        if self.snapshot.0.active != Some(id) { return None; }
        super::executive::DecisionContext::recovery_line(self.snapshot.0, self.snapshot.1,
            AssessmentEvidence::capture(self.model, self.live).with_searches(self.searches))
    }

    pub(crate) fn redemption_line(self, id: Id) -> Option<String> {
        self.generate(id).ok()?.mission?.vista_guidance()
    }

    pub(crate) fn mission_for(
        assessment: &Assessment<'_>,
        evidence: AssessmentEvidence<'_>,
    ) -> Option<Mission> {
        Mission::generate(assessment, evidence)
    }

    pub(super) fn recovery_choices(self, plan: &super::mission::Accepted) -> Vec<super::mission::Choice> {
        let AssessmentResult::Assessed(assessment) = self.assess(Selection::Selected(plan.objective)) else {
            return Vec::new();
        };
        let evidence = AssessmentEvidence::capture(self.model, self.live).with_searches(self.searches);
        let Some(game) = evidence.game() else { return Vec::new() };
        if let super::mission::Provenance::Trade { route } = &plan.choice.provenance && route.mining {
            return Mission::generate(&assessment, evidence)
                .map(|m| m.choices(&game.location.system)).unwrap_or_default().into_iter()
                .filter(|choice| matches!(&choice.provenance, super::mission::Provenance::Trade {route:r}
                    if r.mining && r.symbol==route.symbol && r.tonnes==route.tonnes && r!=route) && choice.valid())
                .take(3).collect();
        }
        Mission::generate_excluding(&assessment, evidence, Some(plan))
            .map(|mission| mission.choices(&game.location.system))
            .unwrap_or_default()
            .into_iter()
            .filter(|choice| choice.activity == plan.choice.activity && choice.valid())
            .collect()
    }

    pub(crate) fn generate(self, id: Id) -> Result<PlanProposal, PlanError> {
        let AssessmentResult::Assessed(assessment) = self.assess(Selection::Selected(id)) else {
            return Err(PlanError::Unavailable);
        };
        let objective = assessment.objective;
        if id == 0 || assessment.revision < 0 || objective.draft.validate().is_err() {
            return Err(PlanError::InvalidObjective);
        }
        let mission = (self.snapshot.0.active == Some(id))
            .then(|| {
                Self::mission_for(
                    &assessment,
                    AssessmentEvidence::capture(self.model, self.live).with_searches(self.searches),
                )
            })
            .flatten();
        let game = self.model.active();
        let (arrival, balance_adjusted_at) = match (&objective.draft.criterion, objective.status) {
            (Criterion::Destination(_), Status::Running) if assessment.progress.is_some() => {
                let arrival = game
                    .map(|game| game.location.system.as_str())
                    .unwrap_or_default();
                if arrival.len() > MAX_TEXT {
                    return Err(PlanError::ExcessiveInput);
                }
                (Some(arrival.to_owned()), None)
            }
            (Criterion::CreditBalance(_), Status::Running) => {
                (None, game.and_then(|game| game.history.credit_adjusted_at))
            }
            _ => (None, None),
        };
        let revision = ProposalRevision {
            objective_revision: assessment.revision,
            goal: objective.draft.clone(),
            author: objective.author,
            status: objective.status,
            progress: assessment.progress,
            arrival,
            balance_adjusted_at,
            guidance: assessment.guidance,
        };
        let (mut state, mut prerequisites, mut steps) = workflow(&revision);
        if let Some(mission) = &mission {
            state = if mission.blocked() {
                PlanState::NeedsVerification
            } else {
                PlanState::ReadyForReview
            };
            if mission.has_survey() {
                prerequisites.push(Prerequisite {
                    fact: Fact::SurveyAccess,
                    state: PrerequisiteState::Unknown,
                });
            }
            mission.validate(&prerequisites)?;
            steps = mission.steps();
        }
        validate_and_order(&prerequisites, &mut steps)?;
        Ok(PlanProposal {
            id: ProposalId {
                scope: self.scope.clone(),
                epoch: self.epoch,
                objective: id,
            },
            revision,
            state,
            prerequisites,
            steps,
            mission,
        })
    }

    /// Compare the exact bounded payload, including evidence that can change between storage reads.
    pub(crate) fn is_current(self, proposal: &PlanProposal) -> bool {
        self.epoch == proposal.id.epoch
            && self.scope == &proposal.id.scope
            && self.snapshot.1 == proposal.revision.objective_revision
            && self.generate(proposal.id.objective).as_ref() == Ok(proposal)
    }

    pub(crate) fn mission_choices(self, proposal: &PlanProposal) -> Vec<super::mission::Choice> {
        if !self.live || proposal.revision.status != Status::Running {
            return Vec::new();
        }
        match (&proposal.mission, self.model.active()) {
            (Some(mission), Some(game)) => mission.choices(&game.location.system),
            _ => Vec::new(),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
struct ProposalId {
    scope: Scope,
    epoch: u64,
    objective: Id,
}

/// The revision is an exact value, so freshness never relies on a truncated hash.
#[derive(Debug, PartialEq, Eq)]
struct ProposalRevision {
    objective_revision: i64,
    goal: Draft,
    author: Author,
    status: Status,
    progress: Option<AssessedProgress>,
    arrival: Option<String>,
    balance_adjusted_at: Option<Timestamp>,
    guidance: Option<Guidance>,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct PlanProposal {
    id: ProposalId,
    revision: ProposalRevision,
    pub(crate) state: PlanState,
    pub(crate) prerequisites: Vec<Prerequisite>,
    pub(crate) steps: Vec<PlanStep>,
    pub(crate) mission: Option<Mission>,
}

impl PlanProposal {
    pub(crate) fn primary(&self) -> Option<&super::opportunities::Opportunity> {
        self.mission.as_ref()?.ranked_opportunities().into_iter().next()
    }

    pub(crate) fn unique_choice(&self, system: &str, key: &str) -> Option<super::mission::Choice> {
        let mut matches = self.mission.as_ref()?.choices(system).into_iter().filter(|c| c.opportunity_id() == key);
        let choice = matches.next()?;
        matches.next().is_none().then_some(choice)
    }

    pub(crate) fn objective_id(&self) -> Id { self.id.objective }

    pub(crate) fn goal(&self) -> &Draft {
        &self.revision.goal
    }

    pub(crate) fn progress(&self) -> Option<&AssessedProgress> {
        self.revision.progress.as_ref()
    }

    pub(crate) fn step_text(&self, step: &PlanStep) -> String {
        if let Some(mission) = &self.mission
            && matches!(
                step.action,
                Action::MissionActivity | Action::MissionSale | Action::MissionBalance
            )
        {
            return mission.step_text(step.action);
        }
        if step.action == Action::GoalGuidance
            && let Some(guidance) = &self.revision.guidance
        {
            return guidance.text(self.goal());
        }
        step.action.text(self.goal()).into()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PlanState {
    Paused,
    Completed,
    NeedsVerification,
    ReadyForReview,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Fact {
    Baseline,
    SavedConditions,
    TargetReached,
    SurveyAccess,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PrerequisiteState {
    Satisfied,
    Unmet,
    Unknown,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Prerequisite {
    pub(crate) fact: Fact,
    pub(crate) state: PrerequisiteState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    ReviewConditions,
    VerifyBaseline,
    Advance,
    GoalGuidance,
    VerifyProgress,
    ReviewTarget,
    MissionActivity,
    MissionSale,
    MissionBalance,
}

impl Action {
    pub(crate) fn text(self, goal: &Draft) -> &'static str {
        match (self, &goal.criterion) {
            (Self::ReviewConditions, _) => "Review the conditions you wrote for this goal.",
            (Self::VerifyBaseline, Criterion::CreditBalance(_)) => {
                super::assessment::REFRESH_BALANCE
            }
            (Self::VerifyBaseline, Criterion::Destination(_)) => {
                "Make sure Praetorium is reading your journal before you travel."
            }
            (Self::VerifyBaseline, Criterion::Manual(_)) => {
                "Record your total completed so far in Objectives."
            }
            (Self::VerifyBaseline, _) => {
                "Load your commander’s journals so Praetorium can count your progress."
            }
            (Self::Advance | Self::GoalGuidance, Criterion::CreditBalance(_)) => {
                "Carry out the activity you intend for this goal and follow your saved conditions."
            }
            (Self::Advance | Self::GoalGuidance, Criterion::ScannedSystems(_)) => {
                "Fully survey another system."
            }
            (Self::Advance | Self::GoalGuidance, Criterion::ExobiologyEarnings(_)) => {
                "Review samples available to sell and decide what to take to Vista Genomics."
            }
            (Self::Advance | Self::GoalGuidance, Criterion::Destination(_)) => {
                "Review your route to the saved destination before deciding whether to travel."
            }
            (Self::Advance | Self::GoalGuidance, Criterion::Manual(_)) => {
                "Review your checklist or choose the next task for your goal."
            }
            (Self::Advance | Self::GoalGuidance, Criterion::OngoingIncome) => {
                "Compare income opportunities within your saved conditions."
            }
            (Self::VerifyProgress, Criterion::OngoingIncome) => {
                "Check the journaled proceeds for the accepted mission."
            }
            (Self::VerifyProgress, Criterion::CreditBalance(_)) => {
                "After the activity, check the tracked estimate. Log back into the game when you need to confirm your balance."
            }
            (Self::VerifyProgress, Criterion::ScannedSystems(_)) => {
                "Check that the full survey was recorded, then compare the total with your target."
            }
            (Self::VerifyProgress, Criterion::ExobiologyEarnings(_)) => {
                "Check journaled Vista Genomics sale proceeds against your target."
            }
            (Self::VerifyProgress, Criterion::Destination(_)) => {
                "Check for a journal arrival that matches your saved destination."
            }
            (Self::VerifyProgress, Criterion::Manual(_)) => {
                "Update your reported total after the task and compare it with your target."
            }
            (Self::MissionActivity | Self::MissionSale | Self::MissionBalance, _) => "",
            (Self::ReviewTarget, _) => "Review the recorded target and your conditions.",
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct PlanStep {
    pub(crate) id: u8,
    pub(crate) action: Action,
    pub(crate) after: Vec<u8>,
    pub(crate) requires: Vec<Fact>,
    pub(crate) completion: Option<Completion>,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum PlanError {
    Unavailable,
    InvalidObjective,
    ExcessiveInput,
    InvalidId,
    DuplicateId,
    MissingReference,
    DuplicateReference,
    Cycle,
}

impl PlanError {
    pub(crate) fn preview_message(&self) -> &'static str {
        match self {
            Self::Unavailable => "Plan preview needs current objective evidence. Check the active commander and live journal.",
            Self::InvalidObjective => "Review the saved objective before previewing its plan.",
            Self::ExcessiveInput => "The preview exceeds the supported plan size. Narrow the objective or try again with refreshed evidence.",
            Self::MissingReference => "A preview step is missing required evidence. Refresh objective evidence and try again.",
            Self::InvalidId | Self::DuplicateId | Self::DuplicateReference | Self::Cycle =>
                "The preview steps did not pass validation. Try again when objective evidence changes.",
        }
    }
}

fn workflow(revision: &ProposalRevision) -> (PlanState, Vec<Prerequisite>, Vec<PlanStep>) {
    match revision.status {
        Status::Paused => return (PlanState::Paused, Vec::new(), Vec::new()),
        Status::Completed => return (PlanState::Completed, Vec::new(), Vec::new()),
        Status::Running => {}
    }
    let observed = revision.progress.as_ref().filter(|progress| {
        !matches!(
            revision.goal.criterion,
            Criterion::CreditBalance(_) | Criterion::Destination(_)
        ) || progress.state == EvidenceState::CurrentJournal
    });
    let baseline = observed.map_or(PrerequisiteState::Unknown, |_| PrerequisiteState::Satisfied);
    let target = observed.map_or(PrerequisiteState::Unknown, |progress| {
        if progress.recorded.confirmed >= revision.goal.criterion.target() {
            PrerequisiteState::Satisfied
        } else {
            PrerequisiteState::Unmet
        }
    });
    let mut prerequisites = vec![
        Prerequisite {
            fact: Fact::Baseline,
            state: baseline,
        },
        Prerequisite {
            fact: Fact::TargetReached,
            state: target,
        },
    ];
    let mut steps = Vec::new();
    let mut preparation = Vec::new();
    let mut required = vec![Fact::Baseline];
    let has_conditions = !revision.goal.constraints.trim().is_empty();
    if has_conditions {
        prerequisites.push(Prerequisite {
            fact: Fact::SavedConditions,
            state: PrerequisiteState::Unknown,
        });
        steps.push(PlanStep {
            id: 1,
            action: Action::ReviewConditions,
            after: vec![],
            requires: vec![],
            completion: None,
        });
        preparation.push(1);
        required.push(Fact::SavedConditions);
    }
    if baseline == PrerequisiteState::Unknown {
        steps.push(PlanStep {
            id: 2,
            action: Action::VerifyBaseline,
            after: vec![],
            requires: vec![],
            completion: None,
        });
        preparation.push(2);
    }
    if target == PrerequisiteState::Satisfied {
        required.push(Fact::TargetReached);
        steps.push(PlanStep {
            id: 5,
            action: Action::ReviewTarget,
            after: preparation,
            requires: required,
            completion: None,
        });
    } else {
        steps.push(PlanStep {
            id: 3,
            action: if revision.guidance.is_some() {
                Action::GoalGuidance
            } else {
                Action::Advance
            },
            after: preparation,
            requires: required,
            completion: None,
        });
        steps.push(PlanStep {
            id: 4,
            action: Action::VerifyProgress,
            after: vec![3],
            requires: vec![],
            completion: None,
        });
        steps.push(PlanStep {
            id: 5,
            action: Action::ReviewTarget,
            after: vec![4],
            requires: vec![Fact::TargetReached],
            completion: None,
        });
    }
    let state = if baseline == PrerequisiteState::Unknown || has_conditions {
        PlanState::NeedsVerification
    } else {
        PlanState::ReadyForReview
    };
    (state, prerequisites, steps)
}

fn validate_and_order(
    prerequisites: &[Prerequisite],
    steps: &mut Vec<PlanStep>,
) -> Result<(), PlanError> {
    if steps.len() > MAX_PLAN_STEPS || prerequisites.len() > MAX_PREREQUISITES {
        return Err(PlanError::ExcessiveInput);
    }
    let mut facts = Vec::new();
    for prerequisite in prerequisites {
        if facts.contains(&prerequisite.fact) {
            return Err(PlanError::DuplicateId);
        }
        facts.push(prerequisite.fact);
    }
    let mut ids = Vec::new();
    for step in steps.iter() {
        if !(1..=MAX_PLAN_STEPS as u8).contains(&step.id) {
            return Err(PlanError::InvalidId);
        }
        if ids.contains(&step.id) {
            return Err(PlanError::DuplicateId);
        }
        ids.push(step.id);
    }
    for step in steps.iter() {
        validate_references(&step.after, &ids)?;
        validate_references(&step.requires, &facts)?;
    }

    // Always choose the lowest available ID. Keep the input intact if ordering fails.
    let mut ordered = Vec::with_capacity(steps.len());
    while ordered.len() < steps.len() {
        let next = steps
            .iter()
            .filter(|step| {
                !ordered.contains(&step.id) && step.after.iter().all(|id| ordered.contains(id))
            })
            .map(|step| step.id)
            .min()
            .ok_or(PlanError::Cycle)?;
        ordered.push(next);
    }
    steps.sort_by_key(|step| ordered.iter().position(|id| *id == step.id));
    Ok(())
}

fn validate_references<T: PartialEq>(references: &[T], known: &[T]) -> Result<(), PlanError> {
    if references.len() > known.len() {
        return Err(PlanError::ExcessiveInput);
    }
    for (index, reference) in references.iter().enumerate() {
        if !known.contains(reference) {
            return Err(PlanError::MissingReference);
        }
        if references[..index].contains(reference) {
            return Err(PlanError::DuplicateReference);
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "tests/plan.rs"]
mod tests;

#[cfg(any(test, debug_assertions))]
pub(crate) fn fixture_input<'a>(
    memory: &'a Memory,
    revision: i64,
    model: &'a Model,
    live: bool,
) -> PlanInput<'a> {
    static SCOPE: std::sync::LazyLock<Scope> = std::sync::LazyLock::new(|| Scope {
        fid: "F1".into(),
        source: "fixture".into(),
    });
    PlanInput::new(&SCOPE, 1, (memory, revision), model, live)
}

#[cfg(test)]
pub(crate) use tests::mapping_fixture;
