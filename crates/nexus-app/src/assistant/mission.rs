//! Scoped, read-only access to the evidence used by Objectives.
use crate::objectives::assessment::{AssessmentEvidence, AssessmentResult, Selection};
use crate::objectives::plan::PlanInput;
use crate::objectives::{AskMemory, Draft, Id, Memory, Status};
use crate::pages::exobio::evidence::SearchEvidence;
use crate::presentation::{Action, Block, Evidence, Recommendation, project};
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
    survey: Option<(usize, usize, u64, Option<Timestamp>, bool)>,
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
    Review,
    Change,
}

pub(super) fn intent(question: &str) -> Option<Intent> {
    let question = question
        .trim()
        .trim_end_matches(['?', '.', '!'])
        .replace('’', "'")
        .to_ascii_lowercase();
    let question = question.split_whitespace().collect::<Vec<_>>().join(" ");
    // Match complete status and review requests only. Extra clauses need reasoning.
    let words: Vec<_> = question.split_whitespace().collect();
    match words.as_slice() {
        ["what", "is", "my" | "our", "current" | "active", "mission"] => return Some(Intent::Context),
        ["what" | "how", rest @ .., "have", "i", "actually", "earned"]
            if rest.is_empty() || *rest == ["much"] => return Some(Intent::Rewards),
        ["can", "we" | "i", "change" | "replace", "my" | "our" | "the", "mission"] =>
            return Some(Intent::Change),
        _ => {}
    }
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
        "make that a mission" | "turn that into a mission" | "create a mission from that research"
        | "review the recommended mission" | "make this a mission" => Intent::Review,
        "what are the alternatives"
        | "show mission alternatives" => Intent::Alternatives,
        "can we change the current plan"
        | "can we change the plan"
        | "change the current plan"
        | "replace this mission"
        | "abandon this mission" => Intent::Change,
        _ => return None,
    })
}

/// A new current-state question can rebind after acceptance or replacement.
/// Historical or anaphoric requests need the original anchor to remain valid.
pub(super) fn current_request(question: &str, intent: Option<Intent>) -> bool {
    let lower = question.to_ascii_lowercase();
    let words: Vec<_> = lower.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty()).collect();
    if (words.contains(&"it") && !matches!(words.as_slice(), ["is" | "would", "it", ..]))
        || words.iter().any(|word| matches!(*word, "previous" | "earlier" | "former" | "old"
        | "that" | "those" | "its" | "them" | "did" | "was" | "were"))
        || words.windows(2).any(|pair| matches!(pair, ["this", "mission" | "plan" | "planet" | "one"])) {
        return false;
    }
    matches!(intent, Some(Intent::Next | Intent::Progress | Intent::Context | Intent::Rewards))
        || super::native::gameplay(question) && !matches!(intent, Some(Intent::Change | Intent::Why | Intent::Review))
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
            survey: game.and_then(|g| g.exploration.current_system()).map(|system| (
                system.bodies.values().filter(|body| body.has_scan).count(),
                system.bodies.values().filter(|body| body.mapped).count(),
                system.bodies.values().map(|body| u64::from(body.bio_signals)).sum(),
                system.sold_at, system.lost,
            )),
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
        if active && let Some(sale) = memory.pending_sale(id) {
            facts.push(format!("Completed activity pending redemption · {sale}"));
        }
        if let Some(view) = memory.current_mission(id) {
            facts.push(view.status);
            if active { facts.extend(view.action); }
            facts.extend(view.rewards);
            facts.extend(view.progress);
        } else {
            facts.push("No accepted mission for the conversation objective.".into());
        }
        if active && crate::objectives::goal::researches_income(&objective.draft) {
            facts.push("Income objective. Unaccepted opportunities are estimates.".into());
            let evidence = AssessmentEvidence::capture(self.model, self.live);
            if let Some(game) = evidence.game().filter(|_| evidence.verified_arrival())
                && let Some(system) = game.exploration.current_system()
                    .filter(|system| system.address == game.location.system_address)
            {
                let local = crate::objectives::plan::spatial::LocalSurvey::new(game, system);
                let reference = local.reference.map(|body| body.name.as_str());
                let scope = if memory.has_current_mission(id) {
                    "alternative only, retain accepted mission"
                } else { "survey only, review proposal in Objectives" };
                let mut scans: Vec<_> = system.bodies.values()
                    .filter(|body| body.has_scan && body.is_mappable()
                        && evidence.current(body.scanned) && body.scanned <= game.last_event)
                    .map(|body| (crate::objectives::plan::mapping_gain(body), body)).collect();
                scans.sort_by_key(|(_, body)| local.rank(body));
                facts.push(format!("{} current journal planet scans in {}. Coverage may be incomplete. Review only in Objectives. Group is a clue. Verify ship distance and approach time before comparing net Cr/h. Allow for data loss and redemption.", scans.len(), system.name));
                let benchmark = scans.iter().filter_map(|(gain, _)| *gain).max();
                for (gain, body) in scans.into_iter().take(6) {
                    let mut row = serde_json::json!({
                        "body": body.name, "commander_mapped": body.mapped, "map_sold": body.map_sold,
                        "estimated_extra_dss_cr": gain, "bio_signals_recorded": body.bio_signals,
                        "arrival_star_ls": (body.distance_ls.is_finite() && body.distance_ls > 0.0).then(|| body.distance_ls.round()),
                        "last_body": reference, "cluster": local.cluster(body), "scope": scope,
                        "ship_ls": null, "eta_min": null, "net_cr_h": null,
                    });
                    if let Some(percent) = gain.zip(benchmark).and_then(|(a,b)|
                        crate::objectives::plan::spatial::LocalSurvey::break_even_percent(a,b)) {
                        row["gross_rate_beats_top_payout_if_total_time_below_pct_of_its_time"] = percent.into();
                    }
                    facts.push(row.to_string());
                }
            } else {
                facts.push("Current journal location unverified. Do not assume a current survey.".into());
            }
        }
        if active && !memory.has_current_mission(id) {
            let recommendations = self.shareable_recommendations(id, snapshot);
            if recommendations.is_empty() {
                facts.push("Current recommendation evidence is unavailable for sharing.".into());
            }
            // Keep the visible proposal ahead of the bounded survey so it cannot
            // be silently displaced by a long list of alternative bodies.
            if let Some(first) = recommendations.first() {
                facts.insert(1, first.clone());
                facts.extend(recommendations.into_iter().skip(1));
            }
        }
        // The summary contains scoped planner and mission facts. Free-form saved text,
        // account identifiers, raw events and cached Frontier research stay local.
        Some(AskMemory::for_mission(active, facts))
    }

    fn shareable_recommendations(self, id: Id, snapshot: (&Memory, i64)) -> Vec<String> {
        let Some(proposal) = self.plan.and_then(|input| input.recommendation(id)) else {
            return Vec::new();
        };
        let Some(plan) = proposal.mission.as_ref() else {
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
                        // A dock quote can reprice the same trade locally. Only the
                        // independent hosted projection may supply amounts here.
                        && (offer.outcome == displayed.outcome || offer.id.starts_with("trade/"))
                        && offer.requires == displayed.requires
                })?;
                let label = if offer.id.starts_with("trade/") {
                    "Trade estimate from shared evidence only. Verify the local price in Objectives"
                } else if position == 0 {
                    "Leading candidate (Dashboard proposal, review in Objectives)"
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

    pub(super) fn answer(self, id: Id, intent: Intent) -> Option<(String, Vec<Block>)> {
        let (memory, _) = self.snapshot?;
        let objective = memory.objective(id)?;
        let active = memory.active == Some(id);
        if active && matches!(intent, Intent::Progress | Intent::Next | Intent::Context)
            && let Some(report) = crate::ai_tools::engineering::progress(&objective.draft,
                crate::objectives::assessment::AssessmentEvidence::capture(self.model, self.live))
        {
            return Some((report, Vec::new()));
        }
        let mission = memory.mission_view(id);
        let running = memory.has_current_mission(id);
        let mut lines = Vec::new();
        let mut blocks = Vec::new();
        let mut recommend = false;
        let mut next_evidence = None;
        if let Some(view) = &mission
            && !matches!(intent, Intent::Rewards)
            && (running || matches!(intent, Intent::Progress))
        {
            lines.push(if view.historical {
                format!("Mission history · {}", view.status)
            } else { view.status.clone() });
            if let Some(leg) = &view.leg {
                lines.push(format!("Next stop / {} / {}", leg.target(), leg.task));
            }
            lines.push(view.journal_summary());
        }
        let proposal = self.plan.filter(|_| active && !running).and_then(|p| p.recommendation(id));
        let generate = || proposal.as_ref()?.mission.as_ref();
        match intent {
            Intent::Review => {
                if running {
                    lines.push("Keep the accepted mission until you explicitly review a replacement in Objectives.".into());
                } else if let Some(input) = self.plan
                    && let Some(plan) = proposal.as_ref().filter(|p| input.is_current(p))
                    && let Some(primary) = plan.primary()
                    && let Some(game) = self.model.active()
                    && let Some(choice) = plan.unique_choice(&game.location.system, &primary.id)
                    && input.mission_choices(plan).contains(&choice)
                {
                    lines.push(format!("Current ranked option for review at {}. {}. {}",choice.preview_system_name(),primary.evidence,primary.outcome));
                    if let Some(debt) = game.liabilities.last() {
                        lines.push(format!("Check local access and settlement before departure. Unresolved journal entry · {}", debt.label()));
                    }
                    lines.extend(choice.preview_steps());
                    blocks.push(Block::Action(Action::OpenObjective(id)));
                    lines.push("Confirm the destination and accept the matching plan in Objectives. Nothing has been accepted yet.".into());
                } else {
                    lines.push("No current evidence-backed plan matches the recommendation. Refresh research for the active goal and review the supported alternatives in Objectives.".into());
                }
            }
            Intent::Context => {
                if active && running {
                    lines.extend(mission.as_ref().and_then(|view| view.action.clone()));
                } else if active {
                    lines.push("No accepted mission is currently in progress.".into());
                    if let Some(sale) = memory.pending_sale(id) { lines.push(sale.into()); }
                }
                if !objective.draft.constraints.is_empty() {
                    lines.push(format!(
                        "Saved constraints · {}",
                        objective.draft.constraints
                    ));
                }
                let evidence = AssessmentEvidence::capture(self.model, self.live);
                lines.extend(evidence.resources());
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

            }
            Intent::Why if active && running => return None,
            Intent::Why if !active => {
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
                    if let Some(best) = plan.ranked_opportunities().first() {
                        lines.push(best.requires.clone());
                        lines.push(best.evidence.clone());
                    }
                } else {
                    return None;
                }
            }
            Intent::Next => {
                if active && let Some(sale) = memory.pending_sale(id) {
                    lines.push(sale.into());
                    recommend = true;
                    if memory.awaiting_collection_redemption(id)
                        && let Some(outlet) = self.plan.and_then(|p| p.redemption_line(id))
                    {
                        lines.push(outlet);
                    }
                } else if !active {
                    lines.push("This selected objective is inactive. Its saved mission details are historical.".into());
                } else if let Some(view) = mission.as_ref().filter(|_| running) {
                    recommend = view.action.is_some();
                    lines.extend(view.action.clone());
                    lines.extend(self.plan.and_then(|input| input.recovery_line(id)));
                } else if let Some(plan) = generate() {
                    recommend = true;
                    if let Some(change) = self.plan.and_then(|p| p.proposal_change(id)) { lines.push(change.into()); }
                    use crate::objectives::executive::Decision;
                    match plan.executive_decision() {
                        Some(Decision::Conditional {
                            candidate,
                            preparation,
                        }) => {
                            lines.push("Preparation or verification required.".into());
                            lines.push(candidate.line());
                            lines.extend(preparation.as_ref().map(|step| step.action.clone()));
                            next_evidence = Some(candidate.evidence.clone());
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
                                next_evidence = Some(candidate.evidence.clone());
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
                        recommend = assessment.evidence_notice().is_none();
                        if recommend && mission.is_none() {
                            lines.push(assessment.progress_text());
                        }
                        lines.push(assessment.next_text());
                    }
                } else {
                    lines.push(
                        "There is insufficient current journal evidence for the next step.".into(),
                    );
                }
                if mission.is_some() || recommend {
                    blocks.push(Block::Action(Action::OpenObjective(id)));
                }
            }
            Intent::Progress => {
                if let Some(view) = mission {
                    lines.extend(view.collection);
                    lines.extend(view.progress);
                    if !view.timeline.is_empty() {
                        blocks.push(Block::Card { title: "Mission progress".into(), body: vec![Block::Timeline(view.timeline)] });
                    }
                    blocks.extend(view.analyses.into_iter().map(|(name, at)| Block::Card {
                        title: name, body: vec![project::recorded("Journal-confirmed analysis", at)],
                    }));
                    blocks.push(Block::Action(Action::OpenObjective(id)));
                } else {
                    lines.push(
                        "There is no accepted mission with recorded progress for this objective."
                            .into(),
                    );
                }
            }
            Intent::Rewards => {
                if active && let Some(sale) = memory.pending_sale(id) { lines.push(sale.into()); }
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
                    if view.trade {
                        lines.push("Ordinary commodity trade · Market sales establish proceeds independently of contracts.".into());
                        if let Some(costs)=&view.settlement.recorded_expenses {
                            lines.push(format!("Operating expenses · {costs}"));
                        }
                    }
                    if view.rewards.is_empty() {
                        lines.push("There are no recorded rewards for this mission.".into());
                    } else {
                        lines.extend(view.rewards);
                    }
                    if !view.reward_rows.is_empty() {
                        blocks.push(Block::Card { title: "Rewards and evidence".into(), body: vec![
                            Block::Table(project::rewards(&view.reward_rows)),
                        ] });
                    }
                    blocks.push(Block::Action(Action::OpenObjective(id)));
                } else {
                    lines.push(
                        "There is no accepted mission with recorded rewards for this objective."
                            .into(),
                    );
                }
                if active
                    && !running && memory.completed_mission_view(id).is_none()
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
                    lines.push(plan.compare_income().unwrap_or_else(|| plan.opportunity_summary()));
                    let ranked = plan.ranked_opportunities();
                    if active && ranked.len() > 1 {
                        blocks.push(Block::Table(project::comparison(ranked)));
                        lines.push("Open Alternatives in Objectives for time, cost, readiness and source details.".into());
                    } else {
                        lines.push("There are no comparable alternatives in the available evidence.".into());
                    }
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
        let mut text = lines.join("\n");
        if recommend {
            blocks.insert(0, Block::Recommendation(Recommendation { title: "Next action".into(), text: text.clone() }));
            if let Some(source) = next_evidence.filter(|source| !source.is_empty()) {
                let source = format!("Evidence · {source}");
                text.push('\n');
                text.push_str(&source);
                blocks.insert(1, Block::Evidence(Evidence { source, observed_at: None }));
            }
        } else if !blocks.is_empty() {
            blocks.insert(0, Block::text(text.clone()));
        }
        Some((text, blocks))
    }
}
