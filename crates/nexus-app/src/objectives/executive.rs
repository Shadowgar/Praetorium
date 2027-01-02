//! The local planner validates mission choices and the evidence in conditional strategies.
use super::{Id, assessment::Assessment, opportunities::{Activity, Opportunity}};
use crate::pages::exobio::evidence::Scope;
use nexus_journal::Timestamp;
use serde::Deserialize;
use std::time::{Duration, Instant};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DecisionContext {
    scope: Scope,
    objective: Id,
    revision: i64,
    intent: String,
    conditions: String,
    progress: String,
    system: u64,
    system_name: String,
    ship: Option<(u64, String)>,
    dock: Option<u64>,
    service_needs: nexus_galaxy::Services,
    arrival: Timestamp,
    sale: Option<Timestamp>,
    pub offers: Vec<Opportunity>,
    pub(crate) mission_ids: Vec<String>,
    pub(crate) projected_leader: Option<String>,
    completed_surveys: Vec<String>,
    pub(crate) income: Option<super::goal::IncomeIntent>,
}

impl DecisionContext {
    pub(super) fn new(
        scope: Scope,
        assessment: &Assessment<'_>,
        game: &nexus_model::GameState,
        service_needs: nexus_galaxy::Services,
        sale: Option<Timestamp>,
        offers: Vec<Opportunity>,
    ) -> Self {
        let goal = &assessment.objective.draft;
        Self {
            scope,
            objective: assessment.objective.id,
            revision: assessment.revision,
            intent: format!(
                "{} · {} · {}",
                goal.title,
                goal.description,
                goal.criterion.summary()
            ),
            conditions: goal.constraints.clone(),
            progress: assessment.progress_text(),
            system: game.location.system_address,
            system_name: game.location.system.clone(),
            service_needs,
            ship: game.fleet.current().map(|s| (s.id, s.ship_type.clone())),
            dock: game
                .location
                .station
                .as_ref()
                .filter(|s| crate::station::station_time(game, s).is_some())
                .map(|s| s.market_id),
            arrival: game.location.last_arrival,
            sale,
            offers,
            mission_ids: Vec::new(),
            projected_leader: None,
            completed_surveys: assessment.completed_survey_ids(),
            income: super::goal::IncomeIntent::from_draft(goal),
        }
    }

    pub(crate) fn income(
        assessment: &Assessment<'_>,
        evidence: super::assessment::AssessmentEvidence<'_>,
    ) -> Option<Self> {
        if let super::Criterion::CreditBalance(target) = assessment.objective.draft.criterion
            && assessment.progress.as_ref().is_some_and(|p| {
                p.state == super::assessment::EvidenceState::CurrentJournal && p.recorded.confirmed >= target
            })
        {
            return None;
        }
        if assessment.objective.status != super::Status::Running || !evidence.verified_arrival() {
            return None;
        }
        let game = evidence.game()?;
        let sale = game.exobio.sales.last().map(|(at, _)| *at)
            .into_iter().chain(game.exploration.last_sale().map(|sale| sale.ts))
            .chain(game.history.deeds.iter().rev().find(|deed| {
                matches!(deed.deed, nexus_model::history::Deed::Sale { .. })
            }).map(|deed| deed.ts))
            .filter(|at| evidence.current(*at) && *at >= game.location.last_arrival)
            .max();
        let context = Self::new(
            evidence.search_scope()?, assessment, game,
            super::opportunities::needed_services(evidence), sale, Vec::new(),
        );
        context.income.is_some().then_some(context)
    }

    pub(crate) fn same_research(&self, other: &Self) -> bool {
        self.scope == other.scope
            && self.objective == other.objective
            && self.income.is_some()
            && self.income == other.income
            && self.system == other.system
            && self.arrival == other.arrival
            && self.sale.is_some() == other.sale.is_some()
            && self.completed_surveys == other.completed_surveys
            && self.ship == other.ship
            && self.dock == other.dock
    }

    pub(crate) fn same_planning_inputs(&self, other: &Self) -> bool {
        self.same_strategy(other)
            && self.offers.len() == other.offers.len()
            && self.offers.iter().all(|offer| {
                other.offers.iter().any(|previous| {
                    offer.id == previous.id
                        && offer.activity == previous.activity
                        && offer.destination == previous.destination
                        && offer.outcome == previous.outcome
                        && offer.requires == previous.requires
                        && self.can_accept(&offer.id) == other.can_accept(&offer.id)
                })
            })
    }

    pub(crate) fn match_income_scope(&mut self, research: &Self) {
        self.sale = research.sale;
    }

    pub(crate) fn system_name(&self) -> &str {
        &self.system_name
    }

    pub(crate) fn recovery(
        memory: &super::Memory,
        revision: i64,
        evidence: super::assessment::AssessmentEvidence<'_>,
    ) -> Option<Self> {
        use super::assessment::{AssessmentResult, Selection, assess};
        let id = memory.active?;
        let recovery = memory.mission_recovery(id)?;
        if recovery.choices.is_empty() || !evidence.verified_arrival() {
            return None;
        }
        let AssessmentResult::Assessed(assessment) =
            assess(Some((memory, revision)), Selection::Active, evidence)
        else {
            return None;
        };
        let game = evidence.game()?;
        let choices = recovery
            .choices
            .iter()
            .enumerate()
            .map(|(index, choice)| Opportunity {
                target: None,
                activity: super::opportunities::Activity::Replace,
                id: format!("replacement/{}/{}/{index}", id, recovery.plan),
                destination: choice.destination(),
                action: choice.label().into(),
                evidence: match &choice.provenance {
                    super::mission::Provenance::Local { observed_at } => {
                        format!("Journal scan {}", observed_at.0)
                    }
                    super::mission::Provenance::Search { summary, .. } => summary.clone(),
                    super::mission::Provenance::Trade { route } => route.instructions(),
                },
                outcome: super::mission::outcome::estimate_line(choice.estimate.as_ref(), false),
                requires: "Review replacement and confirm in Objectives".into(),
            })
            .collect();
        let mut context = Self::new(
            evidence.search_scope()?,
            &assessment,
            game,
            super::opportunities::needed_services(evidence),
            None,
            choices,
        );
        context.income = None;
        Some(context)
    }

    pub(crate) fn recovery_line(
        memory: &super::Memory,
        revision: i64,
        evidence: super::assessment::AssessmentEvidence<'_>,
    ) -> Option<String> {
        let context = Self::recovery(memory, revision, evidence)?;
        let advice = evidence
            .searches
            .and_then(|s| s.decision_for(&context)?.ranking().cloned())
            .filter(|a| a.context == context);
        let offer = &context.offers[advice.as_ref().map_or(0, |a| a.primary)];
        Some(format!(
            "{} · {}",
            if advice.is_some() {
                "AI-assisted"
            } else {
                "Local"
            },
            offer.line()
        ))
    }

    pub fn overlay(&self, advice: Option<&Ranking>) -> Option<(String, String)> {
        let advice = advice.filter(|a| &a.context == self);
        let item = self.offers.get(advice.map_or(0, |a| a.primary))?;
        Some((
            format!(
                "{} · {}",
                if advice.is_some() {
                    "AI-assisted"
                } else {
                    "Local"
                },
                item.short_action()
            ),
            item.destination.clone(),
        ))
    }

    pub fn prompt(&self, notes: &[String], history: &[String]) -> Option<String> {
        let mut packet = serde_json::json!({"objective": self.intent, "conditions": self.conditions,
            "projected_leader":self.projected_leader, "progress": self.progress, "system": self.system_name, "ship": self.ship.as_ref().map(|(_,name)|name), "docked_market": self.dock, "recent_sale": self.sale.map(|t| t.0),
            "low_fuel":self.service_needs.contains(nexus_galaxy::Services::REFUEL), "repair_indicated":self.service_needs.contains(nexus_galaxy::Services::REPAIR), "shared_preferences": notes, "mission": history, "choices": []});
        for option in &self.offers {
            let row = serde_json::json!({"id": option.id, "actionable": self.can_accept(&option.id), "destination": option.destination,
                "action": option.action, "observed": option.evidence, "estimate": option.outcome, "requires": option.requires});
            let choices = packet["choices"].as_array_mut()?;
            choices.push(row);
            if packet.to_string().len() > nexus_ai::agent::MAX_QUESTION_BYTES {
                packet["choices"].as_array_mut()?.pop();
                break;
            }
        }
        let packet = packet.to_string();
        (packet.len() <= nexus_ai::agent::MAX_QUESTION_BYTES
            && (!self.offers.is_empty() || self.income.is_some())).then_some(packet)
    }

    pub(crate) fn survey_available(&self, system: &str, body: &str, biological: bool) -> bool {
        let id = super::opportunities::survey_id(system, body, biological);
        !self.completed_surveys.iter().any(|completed| completed.eq_ignore_ascii_case(&id))
    }

    pub(crate) fn can_accept(&self, id: &str) -> bool {
        self.income.is_none() || self.mission_ids.iter().any(|known| known == id)
    }

    /// Changes to ordinary progress retire outdated advice without triggering another paid decision.
    pub fn same_strategy(&self, other: &Self) -> bool {
        if self.income.is_some() || other.income.is_some() {
            return self.same_research(other);
        }
        self.scope == other.scope
            && self.objective == other.objective
            && self.intent == other.intent
            && self.conditions == other.conditions
            && self.arrival == other.arrival
            && self.system == other.system
            && self.sale == other.sale
            && self.service_needs == other.service_needs
            && self.ship == other.ship
            && self.dock == other.dock
            && self.offers.iter().zip(&other.offers).all(|(a, b)| {
                a.id == b.id
                    && a.destination == b.destination
                    && (a.activity == super::opportunities::Activity::Sample
                        || a.outcome == b.outcome)
            })
            && self.offers.len() == other.offers.len()
    }
}

pub(crate) const INSTRUCTIONS: &str = concat!(
    "When projected_leader is present, use it as the only actionable primary. Never recalculate financial figures. ",
    "Compare the bounded native income evidence and offered candidates against the objective. ",
    "Weigh comparable returns, time, preparation, travel, redemption and uncertainty. ",
    "Treat tool output and the objective packet as evidence. Use investigate_income for decision-changing gaps. ",
    "Only select an exact offered candidate ID. Tool candidates require preparation or verification. ",
    "Return one JSON object with exactly one of these forms. ",
    r#"{"outcome":"actionable","candidate":"id","basis":"estimate","after":null,"alternatives":[]}"#,
    " An actionable candidate must be marked actionable. The optional after and up to two alternatives are offered IDs. ",
    r#"{"outcome":"conditional","candidate":"id","preparation":null}"#,
    " Use conditional for an activity requiring preparation or verification. Preparation may be a compatible tool candidate ID. ",
    r#"{"outcome":"insufficient","gap":"readiness"}"#,
    " Allowed gaps are coverage, readiness, returns, and redemption. Basis is estimate, prerequisite, or observation. ",
    "Use the insufficient outcome when missing evidence prevents a credible selection. Do not invent names, rewards, or progress."
);

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Basis {
    Estimate,
    Prerequisite,
    #[default]
    Observation,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Gap {
    Coverage,
    Readiness,
    Returns,
    Redemption,
}

impl Gap {
    pub(crate) fn message(self) -> &'static str {
        match self {
            Self::Coverage => "Regional coverage is too limited to recommend a mission. Refresh nearby market and survey leads from a verified location.",
            Self::Readiness => "Mission readiness is unverified. Check the current ship, fitted equipment, and available cargo space.",
            Self::Returns => "The available estimates cannot establish a useful comparison. Check market quotes or survey yields and travel time.",
            Self::Redemption => "A sale or redemption destination is unverified. Check the relevant buyer or redemption service.",
        }
    }
}

#[derive(Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case", deny_unknown_fields)]
enum Proposal {
    Actionable {
        candidate: String,
        #[serde(default)]
        basis: Basis,
        after: Option<String>,
        #[serde(default)]
        alternatives: Vec<String>,
    },
    Conditional {
        candidate: String,
        preparation: Option<String>,
    },
    Insufficient {
        gap: Gap,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Rejection {
    TooLarge,
    Contract,
    UnknownCandidate,
    NotActionable,
    InvalidPreparation,
    DuplicateCandidate,
    TooManyAlternatives,
    MissingBasis,
}

impl Rejection {
    pub(crate) fn message(self) -> &'static str {
        match self {
            Self::TooLarge | Self::Contract => "The reply did not match the planning format.",
            Self::UnknownCandidate => "The reply cited a candidate that was absent from the supplied evidence.",
            Self::NotActionable => "The selected candidate still needs preparation or verification.",
            Self::InvalidPreparation => "The selected preparation does not apply to this opportunity.",
            Self::DuplicateCandidate => "The reply cited the same candidate more than once.",
            Self::TooManyAlternatives => "The reply exceeded the allowed number of alternatives.",
            Self::MissingBasis => "The selected candidate lacks evidence for the stated rationale.",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Ranking {
    pub context: DecisionContext,
    pub primary: usize,
    pub basis: Basis,
    pub after: Option<usize>,
    pub alternatives: Vec<usize>,
}

impl Ranking {
    pub(crate) fn still_applicable(&self, native: &DecisionContext) -> bool {
        let primary = &self.context.offers[self.primary];
        self.context.same_strategy(native) && native.can_accept(&primary.id)
            && native.offers.iter().any(|current| {
                current.id == primary.id && current.activity == primary.activity
                    && current.destination == primary.destination
                    && current.outcome == primary.outcome && current.requires == primary.requires
            })
    }

    fn for_native(mut self, native: &DecisionContext) -> Option<Self> {
        let remap = |index: usize| {
            let id = &self.context.offers.get(index)?.id;
            native.offers.iter().position(|offer| &offer.id == id)
        };
        let primary = remap(self.primary)?;
        if !native.can_accept(&native.offers[primary].id)
            || native.projected_leader.as_ref().is_some_and(|id| *id != native.offers[primary].id) {
            return None;
        }
        self.after = self.after.and_then(remap);
        self.alternatives = self.alternatives.into_iter().filter_map(remap).collect();
        self.primary = primary;
        self.context = native.clone();
        Some(self)
    }

    pub fn rationale(&self) -> &str {
        let offer = &self.context.offers[self.primary];
        match self.basis {
            Basis::Estimate => &offer.outcome,
            Basis::Prerequisite => &offer.requires,
            Basis::Observation => &offer.evidence,
        }
    }

    pub fn next_phase(&self) -> Option<String> {
        let offer = self.context.offers.get(self.after?)?;
        Some(format!("After journal confirmation, reassess {} · {}", offer.destination, offer.action))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Decision {
    Actionable(Ranking),
    Conditional { candidate: Opportunity, preparation: Option<Opportunity> },
    Insufficient(Gap),
}

impl Decision {
    pub(crate) fn ranking(&self) -> Option<&Ranking> {
        match self {
            Self::Actionable(value) => Some(value),
            _ => None,
        }
    }

    pub(crate) fn for_native(self, native: &DecisionContext) -> Option<Self> {
        match self {
            Self::Actionable(value) => value.for_native(native).map(Self::Actionable),
            other => Some(other),
        }
    }

    pub(crate) fn kind(&self) -> &'static str {
        match self {
            Self::Actionable(_) => "actionable",
            Self::Conditional { .. } => "conditional",
            Self::Insufficient(_) => "insufficient",
        }
    }

    pub(crate) fn validate(
        context: DecisionContext,
        text: &str,
        offered: usize,
        additional: &[Opportunity],
    ) -> Result<Self, Rejection> {
        use Rejection::*;
        if text.len() > 2048 {
            return Err(TooLarge);
        }
        let proposal = serde_json::from_str(text).map_err(|_| Contract)?;
        let resolve = |id: &str| {
            context.offers.iter().enumerate().find_map(|(index, offer)| {
                (offer.id == id && (index < offered || additional.contains(offer)))
                    .then_some(index)
            }).ok_or(UnknownCandidate)
        };
        let candidate_at = |id: &str| {
            context.offers.iter().take(offered).chain(additional).find(|candidate| candidate.id == id)
                .cloned().ok_or(UnknownCandidate)
        };
        match proposal {
            Proposal::Actionable { candidate, basis, after, alternatives } => {
                if alternatives.len() > 2 {
                    return Err(TooManyAlternatives);
                }
                let primary = resolve(&candidate)?;
                if !context.can_accept(&candidate)
                    || context.projected_leader.as_ref().is_some_and(|id| *id != candidate) {
                    return Err(NotActionable);
                }
                let after = after.as_deref().map(resolve).transpose()?;
                if after.is_some_and(|index| context.offers[index].activity == Activity::Replace) {
                    return Err(NotActionable);
                }
                let mut seen = vec![primary];
                let mut unique = |index| {
                    if seen.contains(&index) { return Err(DuplicateCandidate); }
                    seen.push(index);
                    Ok(index)
                };
                after.map(&mut unique).transpose()?;
                let alternatives = alternatives.iter().map(|id| unique(resolve(id)?)).collect::<Result<_, _>>()?;
                let ranking = Ranking { context, primary, basis, after, alternatives };
                if ranking.rationale().is_empty() { return Err(MissingBasis); }
                Ok(Self::Actionable(ranking))
            }
            Proposal::Conditional { candidate, preparation } => {
                let candidate = candidate_at(&candidate)?;
                if context.income.as_ref().is_some_and(|i| i.minutes.is_some()) && !context.can_accept(&candidate.id) {
                    return Err(NotActionable);
                }
                if candidate.activity == Activity::Prepare {
                    return Err(NotActionable);
                }
                let preparation = preparation.as_deref().map(candidate_at).transpose()?;
                if preparation.as_ref().is_some_and(|step| step.activity != Activity::Prepare
                    || (step.id.starts_with("refit_mining/") && candidate.activity != Activity::Mining)
                    || (step.id.starts_with("refit_mapping/") && !matches!(candidate.activity, Activity::Map | Activity::Travel)))
                {
                    return Err(InvalidPreparation);
                }
                Ok(Self::Conditional { candidate, preparation })
            }
            Proposal::Insufficient { gap } => Ok(Self::Insufficient(gap)),
        }
    }
}

/// Polling this local timer never requests a model on unchanged evidence. A started attempt, including
/// a rejected answer, consumes the decision until a material event changes the strategy.
#[derive(Default)]
pub(crate) struct Schedule {
    current: Option<DecisionContext>,
    changed: Option<Instant>,
    last: Option<(DecisionContext, Instant)>,
}

impl Schedule {
    pub fn observe(&mut self, next: Option<DecisionContext>, now: Instant) -> bool {
        if self.current == next {
            return false;
        }
        if !self
            .current
            .as_ref()
            .zip(next.as_ref())
            .is_some_and(|(a, b)| a.same_strategy(b))
        {
            self.changed = next.as_ref().map(|_| now);
        }
        self.current = next;
        true
    }

    pub fn current(&self) -> Option<&DecisionContext> {
        self.current.as_ref()
    }

    pub fn coalescing(&self, now: Instant) -> Duration {
        self.changed.map_or(Duration::ZERO, |changed| {
            (changed + Duration::from_secs(3)).saturating_duration_since(now)
        })
    }

    pub fn wait(&self, now: Instant) -> Option<Duration> {
        let current = self.current.as_ref()?;
        if self
            .last
            .as_ref()
            .is_some_and(|(last, _)| current.same_strategy(last))
        {
            return None;
        }
        let due = (self.changed? + Duration::from_secs(3)).max(
            self.last
                .as_ref()
                .map_or(now, |(_, at)| *at + Duration::from_secs(120)),
        );
        Some(due.saturating_duration_since(now))
    }

    pub(crate) fn wait_for_income(&self, now: Instant, expires: Option<Instant>) -> Option<Duration> {
        let current = self.current.as_ref()?;
        if let Some((last, started)) = &self.last
            && current.same_research(last)
        {
            // The same scope can renew once its results expire. A worker that
            // failed before publishing still respects the ordinary cooldown.
            let cooldown = *started + Duration::from_secs(120);
            return Some(expires.map_or(cooldown, |expiry| expiry.max(cooldown)).saturating_duration_since(now));
        }
        self.wait(now)
    }

    pub fn retry_native(&mut self, now: Instant) {
        self.last = None;
        self.changed = Some(now);
    }

    pub fn started(&mut self, now: Instant) {
        self.last = self.current.clone().map(|context| (context, now));
    }
}
