//! Scoped, read-only access to the evidence used by Objectives.
use crate::objectives::assessment::{AssessmentEvidence, AssessmentResult, Selection};
use crate::objectives::plan::PlanInput;
use crate::objectives::{AskMemory, Draft, Id, Memory, Status};
use crate::pages::exobio::evidence::SearchEvidence;
use nexus_journal::Timestamp;
use nexus_model::Model;

#[derive(Clone, Copy)]
pub(crate) enum Target {
    Ask,
    Objectives(Option<Id>),
}

#[derive(Clone, Copy)]
pub(crate) struct Context<'a> {
    pub snapshot: Option<(&'a Memory, i64)>,
    pub model: &'a Model,
    pub live: bool,
    pub plan: Option<PlanInput<'a>>,
    pub searches: Option<&'a SearchEvidence>,
}

#[derive(Clone, PartialEq, Eq)]
pub(super) struct Anchor {
    pub id: Id,
    draft: Draft,
    active: bool,
    status: Status,
    mission: Option<u8>,
}

#[derive(Clone, PartialEq, Eq)]
pub(super) struct Revision {
    pub id: Id,
    snapshot: i64,
    mission: Option<(u8, i64)>,
    live: bool,
    location: Option<(u64, Option<u32>, Timestamp, bool, bool)>,
    ship: Option<(u64, Timestamp)>,
    searches: Option<u64>,
}

#[derive(Clone, Copy)]
pub(super) enum Intent {
    Context,
    Why,
    Next,
    Progress,
    Rewards,
    Redeem,
    Alternatives,
    Change,
}

pub(super) fn intent(question: &str) -> Option<Intent> {
    let question = question
        .trim()
        .trim_end_matches(['?', '.', '!'])
        .replace('’', "'")
        .to_ascii_lowercase();
    let question = question.split_whitespace().collect::<Vec<_>>().join(" ");
    Some(match question.as_str() {
        "show mission context"
        | "what is my mission"
        | "what's my mission"
        | "show my active mission" => Intent::Context,
        "why are you recommending this mission"
        | "why this mission"
        | "why did you select this opportunity instead of another"
        | "why did you recommend this mission" => Intent::Why,
        "what should i do next"
        | "what's next"
        | "what's the next mission step"
        | "what is the next mission step" => Intent::Next,
        "how many species have i collected"
        | "which species remain"
        | "which species are left"
        | "show mission progress"
        | "how many samples do i have" => Intent::Progress,
        "how much biological data am i carrying"
        | "have i actually earned those credits yet"
        | "how much have i earned"
        | "show mission rewards"
        | "what about the payout" => Intent::Rewards,
        "where should i redeem my data"
        | "where can i redeem my data"
        | "where should i sell my biological data" => Intent::Redeem,
        "are there more profitable alternatives"
        | "what are the alternatives"
        | "show mission alternatives" => Intent::Alternatives,
        "can we change the current plan"
        | "can we change the plan"
        | "change the current plan"
        | "replace this mission"
        | "abandon this mission" => Intent::Change,
        _ => return None,
    })
}

pub(super) fn explicit(question: &str) -> bool {
    question
        .to_ascii_lowercase()
        .split(|ch: char| !ch.is_ascii_alphabetic())
        .any(|word| word == "mission")
}

impl<'a> Context<'a> {
    pub(super) fn anchor(self, id: Id) -> Option<Anchor> {
        let (memory, _) = self.snapshot?;
        let objective = memory.objective(id)?;
        Some(Anchor {
            id,
            draft: objective.draft.clone(),
            active: memory.active == Some(id),
            status: objective.status,
            mission: memory.mission_version(id).map(|(id, _)| id),
        })
    }

    pub(super) fn revision(self, id: Id) -> Option<Revision> {
        let (memory, snapshot) = self.snapshot?;
        memory.objective(id)?;
        let game = self.model.active();
        Some(Revision {
            id,
            snapshot,
            mission: memory.mission_version(id),
            live: self.live,
            location: game.map(|g| {
                (
                    g.location.system_address,
                    g.location.body_id,
                    g.location.last_arrival,
                    g.location.hyperspace,
                    g.location.docked,
                )
            }),
            ship: game
                .and_then(|g| g.fleet.current())
                .map(|ship| (ship.id, ship.loadout_ts)),
            searches: self.searches.map(SearchEvidence::revision),
        })
    }

    pub(super) fn label(self, id: Id) -> Option<String> {
        let (memory, _) = self.snapshot?;
        let objective = memory.objective(id)?;
        let scope = if memory.active == Some(id) {
            "Active"
        } else {
            "Selected inactive"
        };
        Some(format!(
            "{scope} objective when asked · {}",
            objective.draft.title
        ))
    }

    pub(crate) fn shared_memory(self, id: Id) -> Option<AskMemory> {
        let snapshot @ (memory, _) = self.snapshot?;
        let objective = memory.objective(id)?;
        let active = memory.active == Some(id);
        let mut facts = vec![format!(
            "Objective lifecycle · {}",
            objective.status.label()
        )];
        if active && !memory.has_current_mission(id) {
            let recommendations = self.shareable_recommendations(id, snapshot);
            if recommendations.is_empty() {
                facts.push("Current recommendation evidence is unavailable for sharing.".into());
            }
            facts.extend(recommendations);
        }
        if let Some(view) = memory.mission_view(id) {
            facts.push(view.status);
            if active {
                facts.extend(view.action);
            }
            facts.extend(view.rewards);
            facts.extend(view.progress);
        } else {
            facts.push("No accepted mission for the conversation objective.".into());
        }
        // The summary contains scoped planner and mission facts. Free-form saved text,
        // account identifiers, raw events and cached Frontier research stay local.
        Some(AskMemory::for_mission(active, facts))
    }

    fn shareable_recommendations(self, id: Id, snapshot: (&Memory, i64)) -> Vec<String> {
        let Some(plan) = self
            .plan
            .and_then(|input| input.generate(id).ok())
            .and_then(|plan| plan.mission)
        else {
            return Vec::new();
        };
        let evidence =
            AssessmentEvidence::capture(self.model, self.live).with_searches(self.searches);
        let Some(hosted) = super::executive::hosted_income_context(snapshot, evidence) else {
            return Vec::new();
        };
        // A private observation can veto a candidate locally. Share only matching offers that the
        // commander can see, with evidence rebuilt by the existing hosted projection.
        plan.ranked_opportunities()
            .into_iter()
            .enumerate()
            .filter_map(|(position, displayed)| {
                let offer = hosted.offers.iter().find(|offer| {
                    offer.id == displayed.id
                        && offer.destination == displayed.destination
                        && offer.action == displayed.action
                        && offer.outcome == displayed.outcome
                        && offer.requires == displayed.requires
                })?;
                let label = if position == 0 {
                    "Leading candidate"
                } else {
                    "Reviewed alternative"
                };
                Some(format!(
                    "{label} · {}\nEvidence · {}",
                    offer.line(),
                    offer.evidence
                ))
            })
            .take(3)
            .collect()
    }

    pub(super) fn rich_response(self, id: Id, intent: Intent) -> Vec<crate::pages::response::Rich> {
        use crate::pages::response::Rich;
        let Some((memory, _)) = self.snapshot else { return Vec::new() };
        let mut rich = Vec::new();
        match intent {
            Intent::Next | Intent::Progress | Intent::Rewards => {
                let current = memory.has_current_mission(id);
                let view = memory.mission_view(id);
                let view = if matches!(intent, Intent::Rewards) && !current
                    && view.as_ref().is_some_and(|view| !view.completed)
                {
                    memory.completed_mission_view(id).or(view)
                } else { view };
                if let Some(view) = view {
                    let action = (matches!(intent, Intent::Next) && memory.has_current_mission(id))
                        .then_some(view.action).flatten();
                    let rewards = if matches!(intent, Intent::Rewards) { view.reward_rows } else { Vec::new() };
                    rich.push(Rich::Mission { id, status: view.status, action, rewards });
                    if matches!(intent, Intent::Progress) {
                        rich.extend(view.analyses.into_iter().map(|(name, at)| Rich::Biology { name, at }));
                    }
                } else if matches!(intent, Intent::Next)
                    && let Some(input) = self.plan
                    && let crate::objectives::assessment::AssessmentResult::Assessed(assessment) =
                        input.assess(crate::objectives::assessment::Selection::Selected(id))
                    && assessment.evidence_notice().is_none()
                {
                    rich.push(Rich::Mission {
                        id, status: assessment.progress_text(), action: Some(assessment.next_text()), rewards: Vec::new(),
                    });
                }
            }
            Intent::Alternatives if memory.active == Some(id) && !memory.has_current_mission(id) => {
                if let Some(mission) = self.plan.and_then(|input| input.generate(id).ok()).and_then(|plan| plan.mission) {
                    let options = mission.ranked_opportunities();
                    if options.len() > 1 {
                        rich.push(Rich::Comparison(options.into_iter().cloned().collect()));
                    }
                }
            }
            _ => {}
        }
        rich
    }

    pub(super) fn answer(self, id: Id, intent: Intent) -> Option<String> {
        let (memory, _) = self.snapshot?;
        let objective = memory.objective(id)?;
        let active = memory.active == Some(id);
        let mission = memory.mission_view(id);
        let running = memory.has_current_mission(id);
        let mut lines = Vec::new();
        if let Some(view) = &mission
            && !matches!(intent, Intent::Rewards)
            && (!matches!(intent, Intent::Next) || running)
        {
            lines.push(view.status.clone());
        }
        let generate = || {
            self.plan
                .and_then(|input| input.generate(id).ok())
                .and_then(|plan| plan.mission)
        };
        match intent {
            Intent::Context => {
                if !objective.draft.constraints.is_empty() {
                    lines.push(format!(
                        "Saved constraints · {}",
                        objective.draft.constraints
                    ));
                }
                let evidence = AssessmentEvidence::capture(self.model, self.live);
                if let Some(game) = evidence.game() {
                    let location = &game.location;
                    if game.journal_arrival_in_session
                        && !location.hyperspace
                        && location.system_address != 0
                        && evidence.current(location.last_arrival)
                    {
                        lines.push(format!("Journal location · {}", location.system));
                        if let Some(body) = &location.body {
                            lines.push(format!("Journal body · {body}"));
                        }
                    } else {
                        lines.push("A current journal-confirmed location is unavailable.".into());
                    }
                }
                if let Some(ship) = evidence.mapping_ship() {
                    lines.push(format!(
                        "Journal-confirmed loadout · {}",
                        ship.display_name()
                    ));
                }
                if active && let Some(plan) = generate() {
                    lines.push(plan.opportunity_summary());
                }
            }
            Intent::Why if running || !active => {
                lines.push(
                    "The original ranking is unavailable for this accepted or historical mission."
                        .into(),
                );
                if let Some(evidence) = memory.mission_lines(id) {
                    lines.extend(evidence.into_iter().skip(1));
                }
            }
            Intent::Why => {
                if let Some(plan) = generate() {
                    lines.push(plan.opportunity_summary());
                    if let Some(details) = plan.research_details() {
                        lines.push(details.into());
                    }
                    lines.extend(plan.options().into_iter().take(3));
                } else {
                    lines.push("There is no supported recommendation for this objective in the available evidence.".into());
                }
            }
            Intent::Next => {
                if !active {
                    lines.push("This selected objective is inactive. Its saved mission details are historical.".into());
                } else if let Some(view) = mission.as_ref().filter(|_| running) {
                    lines.extend(view.action.clone());
                    lines.extend(self.plan.and_then(|input| input.recovery_line(id)));
                } else if let Some(plan) = generate() {
                    use crate::objectives::executive::Decision;
                    match plan.executive_decision() {
                        Some(Decision::Conditional {
                            candidate,
                            preparation,
                        }) => {
                            lines.push("Preparation or verification required.".into());
                            lines.push(candidate.line());
                            lines.extend(preparation.as_ref().map(|step| step.action.clone()));
                        }
                        Some(Decision::Insufficient(gap)) => {
                            lines.push(gap.message().into());
                            if let Some(candidate) = plan.ranked_opportunities().first() {
                                lines.push(format!(
                                    "Available native opportunity · {}",
                                    candidate.line()
                                ));
                            }
                        }
                        _ => {
                            if let Some(candidate) = plan.ranked_opportunities().first() {
                                lines.push(candidate.line());
                                if let Some(advice) = plan.strategic_advice() {
                                    if advice.rationale() != candidate.outcome {
                                        lines.push(advice.rationale().into());
                                    }
                                    lines.extend(advice.next_phase());
                                }
                            } else {
                                lines.push(plan.opportunity_summary());
                            }
                        }
                    }
                } else if let Some(AssessmentResult::Assessed(assessment)) =
                    self.plan.map(|p| p.assess(Selection::Selected(id)))
                {
                    lines.extend(assessment.evidence_notice());
                    if assessment.guidance.is_some() || assessment.evidence_notice().is_none() {
                        lines.push(assessment.next_text());
                    }
                } else {
                    lines.push(
                        "There is insufficient current journal evidence for the next step.".into(),
                    );
                }
            }
            Intent::Progress => {
                if let Some(view) = mission {
                    lines.extend(view.collection);
                    lines.extend(view.progress);
                } else {
                    lines.push(
                        "There is no accepted mission with recorded progress for this objective."
                            .into(),
                    );
                }
            }
            Intent::Rewards => {
                let mission = if !running && mission.as_ref().is_some_and(|view| !view.completed) {
                    memory.completed_mission_view(id).or(mission)
                } else {
                    mission
                };
                if let Some(view) = mission {
                    let scope = if view.completed {
                        "Latest completed mission"
                    } else if running {
                        "Current accepted mission"
                    } else {
                        "Latest recorded mission"
                    };
                    lines.push(format!("{scope} · {}", view.status));
                    if view.rewards.is_empty() {
                        lines.push("There are no recorded rewards for this mission.".into());
                    } else {
                        lines.extend(view.rewards);
                    }
                } else {
                    lines.push(
                        "There is no accepted mission with recorded rewards for this objective."
                            .into(),
                    );
                }
                if active
                    && !running
                    && let Some(plan) = generate()
                {
                    lines.push(format!("Current opportunity · {}\nOpportunity values are estimates. Realized rewards require journal receipts.", plan.opportunity_summary()));
                }
            }
            Intent::Redeem => {
                if let Some(guidance) = self
                    .plan
                    .filter(|_| active)
                    .and_then(|input| input.redemption_line(id))
                {
                    lines.push(guidance);
                } else {
                    lines.push("A suitable Vista Genomics outlet for this mission has not been verified in the available evidence.".into());
                }
            }
            Intent::Alternatives => {
                if active && running {
                    if let Some(recovery) = memory
                        .mission_recovery(id)
                        .filter(|r| !r.choices.is_empty())
                    {
                        lines.extend(recovery.lines());
                    } else {
                        lines.push("There are no validated replacement options for this accepted mission in the current evidence.".into());
                    }
                } else if let Some(plan) = generate() {
                    lines.push(plan.opportunity_summary());
                    let options = plan.options();
                    if options.is_empty() {
                        lines.push(
                            "There are no comparable alternatives in the available evidence."
                                .into(),
                        );
                    }
                    lines.extend(options);
                } else {
                    lines.push("There are no comparable alternatives in the available evidence for this objective.".into());
                }
            }
            Intent::Change => {
                lines.push(if !active {
                    "Use Objectives to review and explicitly approve any change to the active objective."
                } else if running {
                    "Review any replacement offered under Next action in Objectives and approve it there. The existing mission goes into history. If there is no replacement offer, this conversation cannot change the accepted mission or its constraints."
                } else {
                    "Use Preview plan in Objectives to review the available plan. Review and approve any material change in Objectives."
                }.into());
            }
        }
        Some(lines.join("\n"))
    }
}
