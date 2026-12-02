use super::{Criterion, Id, Memory, Objective, Progress, Status, evaluate};
use nexus_journal::Timestamp;
use nexus_model::{GameState, Model};

/// Construct from the same verified model that owns the scoped memory snapshot.
#[derive(Clone, Copy)]
pub(crate) struct AssessmentEvidence<'a> {
    game: Option<&'a GameState>,
    live: bool,
    session_start: Timestamp,
}

impl<'a> AssessmentEvidence<'a> {
    pub(crate) fn capture(model: &'a Model, live: bool) -> Self {
        Self {
            game: model.verified_fid().and_then(|_| model.active()),
            live,
            session_start: model.journal_session_start(),
        }
    }

    pub(crate) fn game(self) -> Option<&'a GameState> {
        self.game
    }

    fn current(self, at: Timestamp) -> bool {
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
    pub(crate) objective: &'a Objective,
    pub(crate) revision: i64,
    pub(crate) progress: Option<AssessedProgress>,
    next: NextStep<'a>,
}

#[derive(Debug, PartialEq, Eq)]
enum NextStep<'a> {
    Paused,
    Completed,
    TargetMet,
    VerifyEvidence,
    Checklist(&'a str),
    RecordProgress,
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
                let state = match criterion {
                    Criterion::CreditBalance(_) => {
                        let observed_at = game.history.credit_observed_at;
                        if !observed_at.is_zero() {
                            // An equal balance refreshes the observation without adding a sample.
                            progress.observed_at = Some(observed_at);
                        }
                        if game.history.credit_adjusted_at.is_none()
                            && evidence.current(observed_at)
                        {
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
    AssessmentResult::Assessed(Assessment {
        objective,
        revision,
        progress,
        next,
    })
}

impl Assessment<'_> {
    pub(crate) fn progress_text(&self) -> String {
        let criterion = &self.objective.draft.criterion;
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
            _ => {
                let (metric, unit) = match criterion {
                    Criterion::CreditBalance(_) => ("balance", "Cr"),
                    Criterion::ExobiologyEarnings(_) => {
                        ("Vista Genomics proceeds in journal", "Cr")
                    }
                    Criterion::ScannedSystems(_) => ("full survey total", "systems"),
                    _ => ("total", "completed"),
                };
                let remaining = match (progress.remaining, criterion) {
                    (0, _) => "Target reached in this evidence.".into(),
                    (shortfall, Criterion::CreditBalance(_)) => {
                        format!("{shortfall} Cr below the balance target.")
                    }
                    (1, Criterion::ScannedSystems(_)) => "1 system remaining.".into(),
                    (remaining, _) => format!("{remaining} {unit} remaining."),
                };
                let target = criterion.target();
                format!("{qualifier} {metric} · {confirmed} of {target} {unit}. {remaining}")
            }
        }
    }

    pub(crate) fn estimate_text(&self) -> Option<String> {
        let progress = self.progress.as_ref()?;
        let amount = progress.recorded.estimate?;
        let label = if progress.state == EvidenceState::LastRecorded {
            "Last recorded unsold sample estimate"
        } else {
            "Unsold sample estimate"
        };
        Some(format!(
            "{label} · {amount} Cr, excluded from the sale total."
        ))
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
        let criterion = &self.objective.draft.criterion;
        match &self.next {
            NextStep::Paused => "Resume the objective when you want to track progress again.".into(),
            NextStep::Completed => "This objective is marked completed.".into(),
            NextStep::TargetMet => "The recorded target is met. You can mark the objective complete after reviewing your conditions.".into(),
            NextStep::VerifyEvidence => match criterion {
                Criterion::Destination(_) => "Verify an arrival in the current game session. Check that Praetorium is receiving the selected journal.".into(),
                _ => "Verify a current credit balance snapshot from the selected game data.".into(),
            },
            NextStep::Checklist(step) => format!("First open step in your saved checklist · {step}"),
            NextStep::RecordProgress => match criterion {
                Criterion::CreditBalance(_) => "Check a new game balance snapshot after your next activity.".into(),
                Criterion::ScannedSystems(_) => "Fully survey another system and check that the journal records the survey.".into(),
                Criterion::ExobiologyEarnings(_) => "Check the next recorded Vista Genomics sale. Unsold samples are still estimates.".into(),
                Criterion::Destination(_) => "Review your route and saved conditions before travelling, then verify your arrival in the journal.".into(),
                Criterion::Manual(_) => "Record your total completed so far in Objectives.".into(),
            },
        }
    }

    pub(crate) fn checklist_summary(&self) -> Option<String> {
        let steps = &self.objective.draft.steps;
        (!steps.is_empty()).then(|| {
            let done = steps.iter().filter(|step| step.done).count();
            format!("Checklist · {done} of {} marked done by you.", steps.len())
        })
    }
}
