use super::guidance::Guidance;
use super::{Criterion, Id, Memory, Objective, Progress, Status, evaluate};
use crate::pages::exobio::evidence::{Scope, SearchEvidence};
use nexus_journal::Timestamp;
use nexus_model::{GameState, Model};

/// Construct from the same verified model that owns the scoped memory snapshot.
#[derive(Clone, Copy)]
pub(crate) struct AssessmentEvidence<'a> {
    game: Option<&'a GameState>,
    live: bool,
    session_start: Timestamp,
    pub(super) allow_frontier: bool,
    pub(super) searches: Option<&'a SearchEvidence>,
    pub(super) preview_key: Option<&'a super::executive::DecisionContext>,
    model: &'a Model,
}

impl<'a> AssessmentEvidence<'a> {
    pub(crate) fn capture(model: &'a Model, live: bool) -> Self {
        Self {
            game: model.verified_fid().and_then(|_| model.active()),
            live,
            session_start: model.journal_session_start(),
            searches: None,
            preview_key: None,
            allow_frontier: true,
            model,
        }
    }

    pub(crate) fn game(self) -> Option<&'a GameState> {
        self.game
    }

    pub(crate) fn with_searches(mut self, searches: Option<&'a SearchEvidence>) -> Self {
        self.searches = searches;
        self
    }

    pub(crate) fn without_frontier(mut self) -> Self {
        self.allow_frontier = false;
        self
    }

    pub(super) fn search_scope(self) -> Option<Scope> {
        Scope::capture(self.model, self)
    }

    pub(crate) fn verified_arrival(self) -> bool {
        self.game.is_some_and(|game| {
            let loc = &game.location;
            game.journal_arrival_in_session && loc.system_address != 0 && !loc.hyperspace
                && loc.last_arrival <= game.last_event && self.current(loc.last_arrival)
        })
    }

    pub(crate) fn mapping_ship(self) -> Option<&'a nexus_model::fleet::Ship> {
        let game = self.game?;
        game.fleet.current().filter(|ship| {
            !game.awaiting_loadout && self.current(ship.loadout_ts)
                && ship.loadout_ts <= game.last_event
                && ship.loadout_ts >= game.fleet.measurements.since
                && !ship.modules.is_empty()
                && ship.modules.len() <= 128
        })
    }

    pub(crate) fn aboard_mapping_ship(self) -> bool {
        self.game.is_some_and(|game| {
            let loc = &game.location;
            game.fleet.left_at.is_none()
                && !loc.on_foot && !loc.in_srv && !loc.in_fighter && !loc.in_taxi
                && !loc.multicrew && !loc.docked && !loc.landed
        })
    }

    pub(crate) fn current(self, at: Timestamp) -> bool {
        self.game.is_some_and(|game| {
            let start = self.session_start.max(game.cmdr.last_login);
            self.live
                && game.game_running()
                && !game.at_main_menu
                && game.journal_login_in_session
                && !start.is_zero()
                && at >= start
        })
    }
}

#[derive(Clone, Copy)]
pub(crate) struct BalanceEvidence {
    pub(crate) confirmed: i64,
    pub(crate) confirmed_at: Timestamp,
    pub(crate) tracked: Option<(i64, Timestamp)>,
    pub(crate) fresh: bool,
}

impl BalanceEvidence {
    pub(crate) fn capture(evidence: AssessmentEvidence<'_>) -> Option<Self> {
        let game = evidence.game()?;
        let &(sample_at, confirmed) = game.history.credit_samples.last()?;
        let confirmed_at = if game.history.credit_observed_at.is_zero() {
            sample_at
        } else {
            game.history.credit_observed_at
        };
        let tracked = game
            .history
            .credit_adjusted_at
            .map(|at| (game.cmdr.credits, at));
        Some(Self {
            confirmed,
            confirmed_at,
            tracked,
            fresh: evidence.current(confirmed_at)
                && tracked.is_none_or(|(_, at)| evidence.current(at)),
        })
    }

    pub(crate) fn freshness_text(self) -> Option<&'static str> {
        (!self.fresh).then_some("Live balance is unverified. Showing available game records.")
    }

    pub(crate) fn confirmed_text(self) -> String {
        format!(
            "Last game-confirmed balance · {}",
            crate::widgets::credits(self.confirmed)
        )
    }

    pub(crate) fn tracked_text(self) -> Option<String> {
        let (tracked, _) = self.tracked?;
        let difference = i128::from(tracked) - i128::from(self.confirmed);
        let amount = nexus_data::names::group_unsigned(difference.unsigned_abs() as u64);
        let change = match difference.cmp(&0) {
            std::cmp::Ordering::Greater => format!("{amount} Cr above the game-confirmed balance"),
            std::cmp::Ordering::Less => format!("{amount} Cr below the game-confirmed balance"),
            std::cmp::Ordering::Equal => "same as the game-confirmed balance".into(),
        };
        Some(format!(
            "Last tracked balance (estimate) · {} ({change})",
            crate::widgets::credits(tracked)
        ))
    }
}

pub(crate) const REFRESH_BALANCE: &str = "When convenient, return to the main menu and log back into Elite Dangerous with Praetorium reading your journal to refresh the game-confirmed balance.";

pub(crate) enum Selection {
    Active,
    Selected(Id),
}

pub(crate) enum AssessmentResult<'a> {
    Unavailable,
    NoActive,
    MissingObjective,
    Assessed(Assessment<'a>),
}

impl AssessmentResult<'_> {
    pub(crate) fn missing_message(&self) -> Option<&'static str> {
        match self {
            Self::Unavailable => Some(
                "Objective assessment is unavailable while scoped records are unverified or unavailable.",
            ),
            Self::NoActive => Some(
                "You have no active objective. Choose Set active in Objectives to assess one in Ask.",
            ),
            Self::MissingObjective => Some("That objective is no longer in local records."),
            Self::Assessed(_) => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EvidenceState {
    Reported,
    CurrentJournal,
    LoadedJournal,
    LastRecorded,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AssessedProgress {
    pub(crate) recorded: Progress,
    pub(crate) state: EvidenceState,
    remaining: u64,
}

pub(crate) struct Assessment<'a> {
    memory: &'a Memory,
    pub(crate) objective: &'a Objective,
    pub(crate) revision: i64,
    pub(crate) progress: Option<AssessedProgress>,
    next: NextStep<'a>,
    refit_step: Option<String>,
    pub(crate) balance: Option<BalanceEvidence>,
    pub(crate) guidance: Option<Guidance>,
}

impl Assessment<'_> {
    pub(super) fn collection_fuel(&self, count: usize, origin: &str) -> Option<[u64; 2]> {
        use super::mission::{Provenance, outcome};
        let mut costs = self.memory.missions.iter().rev().filter_map(|plan| {
            if plan.objective != self.objective.id || plan.choice.collection()?.species.len() != count
                || !matches!(&plan.choice.provenance, Provenance::Search { origin: start, .. } if start.eq_ignore_ascii_case(origin))
            { return None; }
            Some(outcome::settled_collection(plan)?.0)
        });
        let first = costs.next()?;
        Some(costs.fold([first, first], |[lo, hi], cost| [lo.min(cost), hi.max(cost)]))
    }

    pub(super) fn observed_collection_minutes(&self, species_count: usize) -> Option<u64> {
        self.memory.observed_collection_minutes(species_count)
    }

    pub(super) fn completed_survey_ids(&self) -> Vec<String> {
        use super::{mission::{Activity, Lifecycle}, opportunities::survey_id};
        self.memory.missions.iter().filter(|plan| {
            plan.objective == self.objective.id && plan.state == Lifecycle::Completed
                && matches!(plan.choice.activity, Activity::Mapping | Activity::Survey | Activity::SurveyAndSample)
        }).flat_map(|plan| {
            let target = &plan.choice.target;
            [
                Some(survey_id(&target.system, &target.body, false)),
                (plan.choice.activity == Activity::SurveyAndSample && plan.choice.collection().is_some())
                    .then(|| survey_id(&target.system, &target.body, true)),
            ].into_iter().flatten()
        }).collect()
    }
}

#[derive(Debug, PartialEq, Eq)]
enum NextStep<'a> {
    Paused,
    Completed,
    TargetMet,
    VerifyEvidence,
    Checklist(&'a str),
    RecordProgress,
    ResearchIncome,
}

pub(crate) fn assess<'a>(
    snapshot: Option<(&'a Memory, i64)>,
    selection: Selection,
    evidence: AssessmentEvidence<'_>,
) -> AssessmentResult<'a> {
    let (Some((memory, revision)), Some(game)) = (snapshot, evidence.game()) else {
        return AssessmentResult::Unavailable;
    };
    let id = match selection {
        Selection::Active => match memory.active {
            Some(id) => id,
            None => return AssessmentResult::NoActive,
        },
        Selection::Selected(id) => id,
    };
    let Some(objective) = memory.objective(id) else {
        return AssessmentResult::MissingObjective;
    };
    let criterion = &objective.draft.criterion;
    let balance = if objective.status == Status::Running
        && matches!(criterion, Criterion::CreditBalance(_))
    {
        BalanceEvidence::capture(evidence)
    } else {
        None
    };
    let (recorded, state) = match (objective.status, criterion) {
        (Status::Running, Criterion::Manual(_)) => {
            (objective.current_progress(None), EvidenceState::Reported)
        }
        (Status::Running, Criterion::Destination(_)) => {
            let progress = objective.current_progress(Some(game));
            let current = progress
                .as_ref()
                .and_then(|p| p.observed_at)
                .is_some_and(|at| evidence.current(at));
            (
                progress,
                if current {
                    EvidenceState::CurrentJournal
                } else {
                    EvidenceState::LastRecorded
                },
            )
        }
        (Status::Running, _) => {
            if let Some(mut progress) = evaluate(criterion, game) {
                let state = match (criterion, balance) {
                    (Criterion::CreditBalance(_), Some(balance)) => {
                        // Equal observations refresh the displayed evidence without adding a saved sample.
                        progress.observed_at =
                            (!balance.confirmed_at.is_zero()).then_some(balance.confirmed_at);
                        if balance.fresh && balance.tracked.is_none() {
                            EvidenceState::CurrentJournal
                        } else {
                            EvidenceState::LastRecorded
                        }
                    }
                    _ if evidence.live && game.game_running() && !game.at_main_menu => {
                        EvidenceState::LoadedJournal
                    }
                    _ => EvidenceState::LastRecorded,
                };
                (Some(progress), state)
            } else {
                (
                    objective.current_progress(None),
                    EvidenceState::LastRecorded,
                )
            }
        }
        _ => (
            objective.current_progress(None),
            EvidenceState::LastRecorded,
        ),
    };
    let progress = recorded.map(|recorded| AssessedProgress {
        remaining: criterion.target().saturating_sub(recorded.confirmed),
        recorded,
        state,
    });
    let next = match (objective.status, &progress) {
        (Status::Paused, _) => NextStep::Paused,
        (Status::Completed, _) => NextStep::Completed,
        (_, _) if matches!(criterion, Criterion::OngoingIncome) => NextStep::ResearchIncome,
        (_, _) if objective.draft.fitting.is_some()=>objective.draft.steps.iter().find(|s|!s.done)
            .map_or(NextStep::TargetMet,|s|NextStep::Checklist(&s.text)),
        (_, None) if matches!(criterion, Criterion::Manual(_)) => NextStep::RecordProgress,
        (_, None) => NextStep::VerifyEvidence,
        (_, Some(progress))
            if progress.state == EvidenceState::LastRecorded
                && matches!(
                    criterion,
                    Criterion::CreditBalance(_) | Criterion::Destination(_)
                ) =>
        {
            NextStep::VerifyEvidence
        }
        (_, Some(progress)) if progress.remaining == 0 => NextStep::TargetMet,
        (_, _) => objective
            .draft
            .steps
            .iter()
            .find(|step| !step.done)
            .map_or(NextStep::RecordProgress, |step| {
                NextStep::Checklist(&step.text)
            }),
    };
    let guidance = (objective.status == Status::Running
        && progress
            .as_ref()
            .is_none_or(|progress| progress.remaining > 0))
    .then(|| Guidance::capture(&objective.draft, evidence))
    .flatten();
    AssessmentResult::Assessed(Assessment {
        memory,
        objective,
        revision,
        progress,
        refit_step: if matches!(next,NextStep::Checklist(_)) {
            objective.draft.fitting.as_ref().and_then(|o|o.itinerary(game))
                .and_then(|s|s.lines().next().map(str::to_owned))
        } else {None},
        next,
        balance,
        guidance,
    })
}

impl Assessment<'_> {
    pub(crate) fn progress_text(&self) -> String {
        if self.objective.draft.fitting.is_some() {return self.checklist_summary().unwrap_or_default();}
        let criterion = &self.objective.draft.criterion;
        if matches!(criterion, Criterion::OngoingIncome) {
            return "Ongoing income goal. Accepted missions track their own proceeds.".into();
        }
        let Some(progress) = &self.progress else {
            return if self.objective.tracks_current_arrival() {
                Objective::ARRIVAL_UNAVAILABLE
            } else {
                "Progress unavailable. No matching evidence is recorded."
            }
            .into();
        };
        let qualifier = match progress.state {
            EvidenceState::Reported => "Commander-reported",
            EvidenceState::CurrentJournal | EvidenceState::LoadedJournal => "Confirmed",
            EvidenceState::LastRecorded => "Last recorded",
        };
        let confirmed = progress.recorded.confirmed;
        match criterion {
            Criterion::Destination(place) if confirmed > 0 => {
                format!("{qualifier} journal arrival matched {place}.")
            }
            Criterion::Destination(place) => format!(
                "{qualifier} journal arrival was elsewhere. Arrival at {place} is still required."
            ),
            Criterion::CreditBalance(_) => {
                let label = if self.objective.status == Status::Running {
                    "Last game-confirmed balance"
                } else {
                    "Saved game-confirmed balance"
                };
                let amount = criterion.amount(confirmed);
                let remaining = if progress.remaining == 0 {
                    "Balance target reached in this evidence.".into()
                } else {
                    format!(
                        "Confirmed shortfall · {}.",
                        criterion.amount(progress.remaining)
                    )
                };
                format!("{label} · {amount}. {remaining}")
            }
            _ => {
                let (metric, unit) = match criterion {
                    Criterion::ExobiologyEarnings(_) => ("Vista Genomics sales total", ""),
                    Criterion::ScannedSystems(_) => ("full survey total", " systems"),
                    _ => ("total", " completed"),
                };
                let remaining = match (progress.remaining, criterion) {
                    (0, _) => "Target reached in this evidence.".into(),
                    (1, Criterion::ScannedSystems(_)) => "1 system remaining.".into(),
                    (remaining, Criterion::Manual(_)) => {
                        format!("{} remaining.", criterion.amount(remaining))
                    }
                    (remaining, _) => format!("{}{unit} remaining.", criterion.amount(remaining)),
                };
                let confirmed = criterion.amount(confirmed);
                let target = criterion.amount(criterion.target());
                format!("{qualifier} {metric} · {confirmed} of {target}{unit}. {remaining}")
            }
        }
    }

    pub(crate) fn tracked_balance_text(&self) -> Option<String> {
        let balance = self.balance?;
        let (tracked, _) = balance.tracked?;
        let remaining =
            (i128::from(self.objective.draft.criterion.target()) - i128::from(tracked)).max(0);
        let amount = self.objective.draft.criterion.amount(remaining as u64);
        Some(format!(
            "{}. Estimated remaining · {amount}.",
            balance.tracked_text()?
        ))
    }

    pub(crate) fn balance_freshness_text(&self) -> Option<&'static str> {
        self.balance.and_then(BalanceEvidence::freshness_text)
    }

    pub(crate) fn estimate_text(&self) -> Option<String> {
        let progress = self.progress.as_ref()?;
        let amount = progress.recorded.estimate?;
        let label = if progress.state == EvidenceState::LastRecorded {
            "Last recorded unsold sample estimate"
        } else {
            "Unsold sample estimate"
        };
        let amount = self.objective.draft.criterion.amount(amount);
        Some(format!("{label} · {amount}, excluded from the sale total."))
    }

    pub(crate) fn evidence_source(&self) -> Option<&'static str> {
        let progress = self.progress.as_ref()?;
        Some(match (progress.state, &self.objective.draft.criterion) {
            (EvidenceState::LastRecorded, _) if self.objective.status != Status::Running => {
                progress.recorded.source.label()
            }
            (_, Criterion::ScannedSystems(_)) => "Full surveys in the loaded journal records",
            (_, Criterion::ExobiologyEarnings(_)) => {
                "Itemized Vista Genomics sales in the loaded journal records"
            }
            (_, Criterion::Destination(_)) => "Verified arrival in this journal session",
            _ => progress.recorded.source.label(),
        })
    }

    pub(crate) fn next_text(&self) -> String {
        if let Some(step)=&self.refit_step {return step.clone()}
        if let Some(guidance) = &self.guidance {
            return guidance.text(&self.objective.draft);
        }
        self.workflow_next_text()
    }

    pub(crate) fn evidence_notice(&self) -> Option<String> {
        (self.next == NextStep::VerifyEvidence).then(|| self.workflow_next_text())
    }

    fn workflow_next_text(&self) -> String {
        let criterion = &self.objective.draft.criterion;
        match &self.next {
            NextStep::Paused => "Resume the objective when you want to track progress again.".into(),
            NextStep::Completed => "This objective is marked completed.".into(),
            NextStep::TargetMet => "The recorded target is met. You can mark the objective complete after reviewing your conditions.".into(),
            NextStep::ResearchIncome => "Review feasible income opportunities and select a mission.".into(),
            NextStep::VerifyEvidence => match criterion {
                Criterion::Destination(_) => "Verify an arrival in the current game session. Check that Praetorium is receiving the selected journal.".into(),
                Criterion::CreditBalance(_) => REFRESH_BALANCE.into(),
                Criterion::ScannedSystems(_) | Criterion::ExobiologyEarnings(_) => "Check the selected journal folder in Settings and load your commander's journals.".into(),
                Criterion::Manual(_) => "Record your total completed so far in Objectives.".into(),
                Criterion::OngoingIncome => "Verify the current journal location for research.".into(),
            },
            NextStep::Checklist(step) => format!("First open step in your saved checklist · {step}"),
            NextStep::RecordProgress => match criterion {
                Criterion::CreditBalance(_) => "After your next activity, compare the tracked estimate with your target. If you need a confirmed balance, log back into the game with Praetorium reading your journal.".into(),
                Criterion::ScannedSystems(_) => "Fully survey another system and check that the journal records the survey.".into(),
                Criterion::ExobiologyEarnings(_) => "Check the next recorded Vista Genomics sale. Unsold samples are still estimates.".into(),
                Criterion::Destination(_) => "Review your route and saved conditions before travelling, then verify your arrival in the journal.".into(),
                Criterion::Manual(_) => "Record your total completed so far in Objectives.".into(),
                Criterion::OngoingIncome => "Review the proceeds recorded for your mission.".into(),
            },
        }
    }

    pub(crate) fn checklist_summary(&self) -> Option<String> {
        let steps = &self.objective.draft.steps;
        (!steps.is_empty()).then(|| {
            let done = steps.iter().filter(|step| step.done).count();
            if self.objective.draft.fitting.is_some(){format!("Outfitting · {done} of {} checks verified by journal.",steps.len())}
            else {format!("Checklist · {done} of {} marked done by you.", steps.len())}
        })
    }
}
