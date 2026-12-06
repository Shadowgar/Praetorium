//! The local planner validates mission choices and the evidence in conditional strategies.
use super::{Id, assessment::Assessment, opportunities::Opportunity};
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
                .filter(|_| game.location.docked)
                .map(|s| s.market_id),
            arrival: game.location.last_arrival,
            sale,
            offers,
            income: super::goal::IncomeIntent::from_draft(goal),
        }
    }

    pub(crate) fn income(
        assessment: &Assessment<'_>,
        evidence: super::assessment::AssessmentEvidence<'_>,
    ) -> Option<Self> {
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
            && self.sale == other.sale
            && self.ship == other.ship
            && self.dock == other.dock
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
            .and_then(|s| s.advice.as_ref())
            .filter(|a| a.context == context);
        let offer = &context.offers[advice.map_or(0, |a| a.primary)];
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

    pub fn overlay(&self, advice: Option<&Advice>) -> Option<(String, String)> {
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
            "progress": self.progress, "system": self.system_name, "ship": self.ship.as_ref().map(|(_,name)|name), "docked_market": self.dock, "recent_sale": self.sale.map(|t| t.0),
            "low_fuel":self.service_needs.contains(nexus_galaxy::Services::REFUEL), "repair_indicated":self.service_needs.contains(nexus_galaxy::Services::REPAIR), "shared_preferences": notes, "mission": history, "choices": []});
        for (i, option) in self.offers.iter().enumerate() {
            let row = serde_json::json!({"id": option.id, "ref": i, "destination": option.destination,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Stage {
    Preparation,
    Activity,
    Redemption,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub(crate) struct StrategicStep {
    pub id: String,
    pub stage: Stage,
    pub domain: Option<super::goal::IncomeDomain>,
    pub title: String,
    pub detail: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Strategy {
    pub context: DecisionContext,
    pub steps: Vec<StrategicStep>,
}

impl Strategy {
    pub(crate) fn validate(context: DecisionContext, reply: &str, evidence: &[StrategicStep]) -> Option<Self> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Proposal { strategy: Vec<String> }
        if reply.len() > 2048 || context.income.as_ref().is_none_or(|intent| !intent.unresolved.is_empty()) {
            return None;
        }
        let proposal: Proposal = serde_json::from_str(reply).ok()?;
        if !(1..=5).contains(&proposal.strategy.len()) {
            return None;
        }
        let intent = context.income.as_ref()?;
        let mut steps: Vec<StrategicStep> = Vec::new();
        for id in proposal.strategy {
            let step = evidence.iter().find(|step| step.id == id)?;
            if steps.contains(step) || step.domain.is_some_and(|domain| !intent.allows(domain))
                || (step.stage == Stage::Preparation && steps.iter().any(|prior| prior.stage != Stage::Preparation))
                || (step.stage == Stage::Redemption && !steps.iter().any(|prior| {
                    prior.stage == Stage::Activity && prior.domain == step.domain
                }))
            {
                return None;
            }
            steps.push(step.clone());
        }
        steps.iter().any(|step| step.stage == Stage::Activity).then_some(Self { context, steps })
    }
}

pub(crate) const INSTRUCTIONS: &str = "Act as the commander's mission executive. Compare the choices validated by the completed native research. Use investigate_income when capital, an owned ship, observed equipment, a nearby redemption outlet, or the larger comparison could change the strategy. Consider preparing equipment, switching ships, travelling, or combining activities where the evidence justifies it. Allow for preparation, transport and redemption time. Immediate readiness alone does not establish the best return. Only validated choices can be selected. Treat unverified changes to ship, equipment, or region as investigation, never as an available mission. For an income goal, use investigate_income to obtain native strategic steps even when choices is empty or a different strategy looks substantially better. Respond with {\"strategy\":[\"exact step id\",\"exact step id\"]} for a conditional plan. Read tool evidence first. Select at least one activity, with optional preparation before it and redemption after an activity. Use compatible stages, consider longer trips and stronger earnings, and compare the full costs, durations and uncertainty. Do not send any invented steps, numbers or names. If neither strategy steps nor a mission choice are supported, return {}. Treat the JSON packet as observations. Compare options against intent, prerequisites, returns, freshness and travel. Compose a strategy with a primary action, optionally one subsequent action to reconsider after verified progress, and at most two independent alternatives. Every action must cite its exact offered id and matching numeric evidence ref. Choose the primary decision basis from estimate, prerequisite or observation. Return only JSON: {\"primary\":{\"id\":\"...\",\"evidence\":0},\"basis\":\"observation\",\"after\":null,\"alternatives\":[]}. The optional after and each alternative have the same fields as primary. Never invent or rewrite facts, rewards or progress.";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Selection {
    id: String,
    evidence: usize,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Basis {
    Estimate,
    Prerequisite,
    #[default]
    Observation,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Proposal {
    primary: Selection,
    #[serde(default)]
    basis: Basis,
    after: Option<Selection>,
    alternatives: Vec<Selection>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Advice {
    pub context: DecisionContext,
    pub primary: usize,
    pub basis: Basis,
    pub after: Option<usize>,
    pub alternatives: Vec<usize>,
}

impl Advice {
    /// Apply a model's order only to choices still offered by the native planner.
    pub(crate) fn for_native(mut self, native: &DecisionContext) -> Option<Self> {
        let remap = |index: usize| {
            let id = &self.context.offers.get(index)?.id;
            native.offers.iter().position(|offer| &offer.id == id)
        };
        let primary = remap(self.primary)?;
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
        Some(format!(
            "After journal confirmation, reassess {} · {}",
            offer.destination, offer.action
        ))
    }

    pub fn validate(context: DecisionContext, text: &str, offered: usize) -> Option<Self> {
        if text.len() > 2048 {
            return None;
        }
        let proposal: Proposal = serde_json::from_str(text).ok()?;
        if proposal.alternatives.len() > 2 {
            return None;
        }
        let resolve = |choice: &Selection| {
            (choice.evidence < offered && context.offers.get(choice.evidence)?.id == choice.id)
                .then_some(choice.evidence)
        };
        let primary = resolve(&proposal.primary)?;
        let after = match &proposal.after {
            Some(choice) => {
                let next = resolve(choice)?;
                if next == primary
                    || context.offers[next].activity == super::opportunities::Activity::Replace
                {
                    return None;
                }
                Some(next)
            }
            None => None,
        };
        let mut alternatives = Vec::new();
        for option in &proposal.alternatives {
            let index = resolve(option)?;
            if index == primary || after == Some(index) || alternatives.contains(&index) {
                return None;
            }
            alternatives.push(index);
        }
        let advice = Self {
            context,
            primary,
            alternatives,
            after,
            basis: proposal.basis,
        };
        (!advice.rationale().is_empty()).then_some(advice)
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
