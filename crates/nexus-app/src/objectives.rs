//! Commander objectives, bounded contextual memory and deterministic progress.
mod ask;
pub(crate) mod assessment;
pub(crate) mod evidence;
pub(crate) mod goal;
mod goal_work;
pub(crate) mod comparison;
mod guidance;
pub(crate) mod mission;
pub(crate) mod opportunities;
pub(crate) mod valuation;
pub(crate) mod executive;
pub(crate) mod plan;
pub(crate) mod retrieval;
mod service;
mod store;
#[cfg(test)]
mod tests;
#[cfg(test)]
pub(crate) use tests::{reopen_pending, reopen_engineering, reopen_checklist};

pub use ask::{AskMemory, ObjectiveOffer, PROPOSE, RETRIEVE};
pub use service::ObjectiveService;
#[cfg(test)]
pub(crate) use mission::{populate_mission_fixture, populate_recovery_fixture};

/// Handle the explicit offline command before ordinary startup selects a profile.
pub fn storage_cli(args: &[std::ffi::OsString]) -> Option<i32> {
    use std::path::Path;
    use store::StorageAction;

    if !args.iter().any(|arg| arg == "--objective-storage") {
        return None;
    }
    let result = (|| {
        let [flag, operation, path] = args else {
            return Err("Use --objective-storage <migrate|recover|export|rollback-original|rollback-latest|initialize-v3|migrate-v3|recover-v3|rollback-v3|restore-v3|prepare-alpha35|prepare-alpha36> <absolute-profile-directory>.".into());
        };
        if flag != "--objective-storage" {
            return Err("Run the objective storage command on its own.".into());
        }
        let action = match operation.to_str() {
            Some("migrate") => StorageAction::Migrate,
            Some("recover") => StorageAction::Recover,
            Some("export") => StorageAction::Export,
            Some("rollback-original") => StorageAction::RollbackOriginal,
            Some("rollback-latest") => StorageAction::RollbackLatest,
            Some("initialize-v3") => StorageAction::InitializeV3,
            Some("migrate-v3") => StorageAction::MigrateV3,
            Some("recover-v3") => StorageAction::RecoverV3,
            Some("rollback-v3") => StorageAction::RollbackV3,
            Some("prepare-alpha36") => StorageAction::PrepareAlpha36,
            Some("prepare-alpha35") => StorageAction::PrepareAlpha35,
            Some("restore-v3") => StorageAction::RestoreV3,
            _ => return Err("Unknown objective storage command.".into()),
        };
        let path = Path::new(path);
        if !path.is_absolute() {
            return Err("Select an existing profile by its absolute directory path.".into());
        }
        crate::settings::validate_profile_path(path).map_err(|error| error.to_string())?;
        let profile = path.canonicalize().map_err(|_| "Could not open the selected profile directory.")?;
        crate::settings::validate_profile_path(&profile).map_err(|error| error.to_string())?;
        if !profile.is_dir() {
            return Err("Select an existing profile directory.".into());
        }
        let _instance = crate::lock_instance(&profile)
            .ok_or("Close all Praetorium instances using this profile, then try again.")?;
        store::offline(&profile, action).map_err(store::Error::message)
    })();
    Some(match result {
        Ok(message) => {
            println!("{message}");
            0
        }
        Err(message) => {
            eprintln!("{message}");
            2
        }
    })
}

use nexus_journal::Timestamp;
use nexus_model::GameState;
use serde::{Deserialize, Serialize};

const MAX_OBJECTIVES: usize = 24;
const MAX_NOTES: usize = 32;
const MAX_PROPOSALS: usize = 24;
const MAX_HISTORY: usize = 32;
pub const MAX_STEPS: usize = 16;
pub const MAX_TITLE: usize = 100;
pub const MAX_TEXT: usize = 500;

pub type Id = u64;
pub type Outcome<T> = Result<T, String>;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    content = "target",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum Criterion {
    CreditBalance(u64),
    ScannedSystems(u64),
    ExobiologyEarnings(u64),
    Destination(String),
    Manual(u64),
    OngoingIncome,
}

impl Criterion {
    pub fn target(&self) -> u64 {
        match self {
            Self::CreditBalance(n)
            | Self::ScannedSystems(n)
            | Self::ExobiologyEarnings(n)
            | Self::Manual(n) => *n,
            Self::Destination(_) => 1,
            Self::OngoingIncome => 0,
        }
    }

    pub(crate) fn amount(&self, value: u64) -> String {
        let value = nexus_data::names::group_unsigned(value);
        if matches!(self, Self::CreditBalance(_) | Self::ExobiologyEarnings(_)) {
            format!("{value} Cr")
        } else {
            value
        }
    }

    pub(crate) fn measurement(&self) -> &'static str {
        match self {
            Self::CreditBalance(_) => {
                "Uses the last balance confirmed by the game. It includes credits you already have."
            }
            Self::ScannedSystems(_) => {
                "Counts full surveys in the loaded journals, including surveys before you saved this goal."
            }
            Self::ExobiologyEarnings(_) => {
                "Counts Vista Genomics sales in the loaded journals, including earlier sales. Unsold samples are separate."
            }
            Self::Destination(_) => {
                "Uses your latest verified arrival in the current game session."
            }
            Self::Manual(_) => "Uses the total you enter yourself.",
            Self::OngoingIncome => "Tracks earnings through accepted missions as you pursue an ongoing goal.",
        }
    }

    pub fn summary(&self) -> String {
        let target = self.amount(self.target());
        match self {
            Self::CreditBalance(_) => format!("Reach a credit balance of {target}"),
            Self::ScannedSystems(_) => format!("Fully survey {target} systems in total"),
            Self::ExobiologyEarnings(_) => {
                format!("Reach {target} in total Vista Genomics sales")
            }
            Self::Destination(place) => format!("Arrive in {place}"),
            Self::Manual(_) => format!("Report a total of {target} completed"),
            Self::OngoingIncome => "Maximize income over successive missions".into(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Running,
    Paused,
    Completed,
}

impl Status {
    pub fn label(self) -> &'static str {
        match self {
            Self::Running => "Running",
            Self::Paused => "Paused",
            Self::Completed => "Completed",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Author {
    Commander,
    Model,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceKind {
    CommanderReport,
    BalanceSnapshot,
    FullSystemScan,
    VistaGenomicsSale,
    JournalArrival,
}

impl EvidenceKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::CommanderReport => "Commander report",
            Self::BalanceSnapshot => "Game-confirmed balance record",
            Self::FullSystemScan => "Full system survey recorded in journal",
            Self::VistaGenomicsSale => "Vista Genomics sale recorded in journal",
            Self::JournalArrival => "Journal arrival",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Progress {
    pub confirmed: u64,
    pub estimate: Option<u64>,
    pub source: EvidenceKind,
    pub observed_at: Option<Timestamp>,
}

impl Progress {
    fn observed(
        confirmed: u64,
        estimate: Option<u64>,
        source: EvidenceKind,
        at: Timestamp,
    ) -> Self {
        Self {
            confirmed,
            estimate,
            source,
            observed_at: (at != Timestamp::ZERO).then_some(at),
        }
    }

    fn same_values(&self, other: &Self) -> bool {
        self.confirmed == other.confirmed
            && self.estimate == other.estimate
            && self.source == other.source
    }
}

pub fn evaluate(criterion: &Criterion, game: &GameState) -> Option<Progress> {
    let progress = match criterion {
        Criterion::CreditBalance(_) => {
            let &(at, balance) = game.history.credit_samples.last()?;
            Progress::observed(
                balance.max(0) as u64,
                None,
                EvidenceKind::BalanceSnapshot,
                at,
            )
        }
        Criterion::ScannedSystems(_) => {
            let (count, at) = game.objective_facts.scanned_systems();
            Progress::observed(count as u64, None, EvidenceKind::FullSystemScan, at)
        }
        Criterion::ExobiologyEarnings(_) => {
            let (earned, at) = game.objective_facts.organic_proceeds();
            // Unredeemed samples are shown separately and never increase confirmed progress.
            let estimate = game
                .objective_sample_estimate()
                .filter(|amount| *amount > 0)
                .map(|amount| amount as u64);
            Progress::observed(
                earned.max(0) as u64,
                estimate,
                EvidenceKind::VistaGenomicsSale,
                at,
            )
        }
        Criterion::Destination(place) => {
            if !game.journal_arrival_in_session || game.location.hyperspace || game.game_closed {
                return None;
            }
            let arrived = u64::from(place.eq_ignore_ascii_case(&game.location.system));
            Progress::observed(
                arrived,
                None,
                EvidenceKind::JournalArrival,
                game.location.last_arrival,
            )
        }
        Criterion::Manual(_) | Criterion::OngoingIncome => return None,
    };
    Some(progress)
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Step {
    pub text: String,
    pub milestone: bool,
    pub done: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Draft {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) fitting: Option<crate::refit::Order>,
    pub title: String,
    pub description: String,
    pub constraints: String,
    pub criterion: Criterion,
    pub steps: Vec<Step>,
}

impl Default for Draft {
    fn default() -> Self {
        Self {
            fitting: None,
            title: String::new(),
            description: String::new(),
            constraints: String::new(),
            criterion: Criterion::Manual(1),
            steps: Vec::new(),
        }
    }
}

pub fn validate_text(text: &str, max: usize, required: bool) -> Outcome<()> {
    if text.len() > max || required && text.trim().is_empty() {
        return Err(format!(
            "Use {}{max} bytes of text.",
            if required { "1 to " } else { "up to " }
        ));
    }
    let lower = text.to_ascii_lowercase();
    if text
        .chars()
        .any(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t'))
        || [
            "-----begin ",
            "bearer ",
            "dpapi:",
            "authorization:",
            "api_key=",
            "api key:",
            "password:",
        ]
        .iter()
        .any(|marker| lower.contains(marker))
        || lower
            .split(|c: char| !c.is_ascii_alphanumeric() && c != '_' && c != '-')
            .any(|word| {
                ["sk-", "sk-ant-", "xai-", "ghp_", "github_pat_", "aiza"]
                    .iter()
                    .any(|prefix| word.starts_with(prefix) && word.len() >= 16)
            })
    {
        return Err("Remove credentials or unsupported characters.".into());
    }
    Ok(())
}

const ONGOING_INCOME_MARKER: &str = "[Ongoing income]\n";
const ONGOING_COMPAT_TARGET: u64 = i64::MAX as u64;

impl Draft {
    // V3 and alpha.11 can both read this representation of an open-ended objective.
    fn compatibility_form(&self) -> std::borrow::Cow<'_, Self> {
        if self.criterion != Criterion::OngoingIncome {
            return std::borrow::Cow::Borrowed(self);
        }
        let mut compatible = self.clone();
        compatible.criterion = Criterion::Manual(ONGOING_COMPAT_TARGET);
        compatible.constraints.insert_str(0, ONGOING_INCOME_MARKER);
        std::borrow::Cow::Owned(compatible)
    }

    fn from_storage(mut self) -> Self {
        if self.criterion == Criterion::Manual(0) {
            self.criterion = Criterion::OngoingIncome;
        } else if self.criterion == Criterion::Manual(ONGOING_COMPAT_TARGET)
            && let Some(conditions) = self.constraints.strip_prefix(ONGOING_INCOME_MARKER)
        {
            self.criterion = Criterion::OngoingIncome;
            self.constraints = conditions.to_owned();
        }
        self
    }

    pub fn validate(&self) -> Outcome<()> {
        if self.constraints.starts_with(crate::refit::PREFIX)
            || self.fitting.as_ref().is_some_and(|order| !order.valid(self)) {
            return Err("The outfitting requirements changed. Request a fresh comparison.".into());
        }
        validate_text(&self.title, MAX_TITLE, true)?;
        validate_text(&self.description, MAX_TEXT, false)?;
        validate_text(&self.constraints, MAX_TEXT, false)?;
        match &self.criterion {
            Criterion::Destination(place) => validate_text(place, MAX_TITLE, true)?,
            Criterion::OngoingIncome => {
                validate_text(&self.constraints, MAX_TEXT - ONGOING_INCOME_MARKER.len(), false)?;
            }
            Criterion::Manual(ONGOING_COMPAT_TARGET) if self.constraints.starts_with(ONGOING_INCOME_MARKER) => {
                return Err("Use different wording for the reserved ongoing income label.".into());
            }
            criterion if criterion.target() == 0 || criterion.target() > i64::MAX as u64 => {
                return Err("Enter a positive target within the supported range.".into());
            }
            _ => {}
        }
        if self.steps.len() > MAX_STEPS {
            return Err(format!(
                "An objective can have up to {MAX_STEPS} subtasks and milestones."
            ));
        }
        for step in &self.steps {
            validate_text(&step.text, MAX_TITLE, true)?;
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum HistoryKind {
    Created,
    Edited,
    Selected,
    Status(Status),
    Progress(Progress),
}

impl HistoryKind {
    pub fn label(&self) -> String {
        match self {
            Self::Created => "Created".into(),
            Self::Edited => "Edited".into(),
            Self::Selected => "Selected as active".into(),
            Self::Status(status) => status.label().into(),
            Self::Progress(progress) => {
                let amount = nexus_data::names::group_unsigned(progress.confirmed);
                let source = progress.source.label();
                match progress.source {
                    EvidenceKind::BalanceSnapshot | EvidenceKind::VistaGenomicsSale => {
                        format!("{amount} Cr · {source}")
                    }
                    EvidenceKind::JournalArrival if progress.confirmed > 0 => {
                        "Recorded arrival matched the destination".into()
                    }
                    EvidenceKind::JournalArrival => "Recorded arrival elsewhere".into(),
                    _ => format!("{amount} · {source}"),
                }
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub at: Timestamp,
    pub change: HistoryKind,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Objective {
    pub id: Id,
    pub draft: Draft,
    pub author: Author,
    pub status: Status,
    pub progress: Option<Progress>,
    pub history: Vec<HistoryEntry>,
}

impl Objective {
    pub fn current_progress(&self, game: Option<&GameState>) -> Option<Progress> {
        if self.tracks_current_arrival() {
            return game.and_then(|game| evaluate(&self.draft.criterion, game));
        }
        self.progress.clone()
    }

    pub fn tracks_current_arrival(&self) -> bool {
        self.status == Status::Running && matches!(self.draft.criterion, Criterion::Destination(_))
    }

    pub const ARRIVAL_UNAVAILABLE: &str =
        "Progress unavailable without a verified journal arrival in the current session.";

    fn record(&mut self, at: Timestamp, change: HistoryKind) {
        if self.history.len() == MAX_HISTORY {
            self.history.remove(0);
        }
        self.history.push(HistoryEntry { at, change });
    }

    fn update(&mut self, at: Timestamp, progress: Progress) -> bool {
        if self.progress.as_ref().is_some_and(|old| {
            old.same_values(&progress)
                && (progress.source != EvidenceKind::JournalArrival
                    || old.observed_at == progress.observed_at)
        }) {
            return false;
        }
        self.record(at, HistoryKind::Progress(progress.clone()));
        self.progress = Some(progress);
        true
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NoteKind {
    Preference,
    Decision,
}

impl NoteKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Preference => "Preference",
            Self::Decision => "Decision",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Note {
    pub id: Id,
    pub kind: NoteKind,
    pub text: String,
    pub share_with_ask: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProposalDecision {
    pub id: Id,
    pub draft: Draft,
    pub at: Timestamp,
    pub accepted_objective: Option<Id>,
}

mod pending;
pub(crate) use pending::{PendingPlan, PlanEvidence};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Memory {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) pending_plan: Option<Box<PendingPlan>>,
    pub active: Option<Id>,
    pub objectives: Vec<Objective>,
    pub notes: Vec<Note>,
    pub proposals: Vec<ProposalDecision>,
    last_id: Id,
    #[serde(skip)]
    missions: Vec<mission::Accepted>,
    #[serde(skip)]
    mission_storage: bool,
    #[serde(skip)]
    recovery: Option<mission::recovery::Recovery>,
}

#[derive(Clone, Debug)]
pub enum Command {
    StagePlan(Box<PendingPlan>),
    ResolvePlan { expected: Box<PendingPlan>, accept: bool },
    Create(Draft),
    CreateActive(Draft),
    Edit(Id, Draft),
    SetStepDone(Id, usize, bool),
    Select(Id),
    SetStatus(Id, Status),
    Report(Id, u64),
    Delete(Id),
    SaveNote(Note),
    DeleteNote(Id),
    DecideProposal { draft: Draft, accept: bool },
    DeleteProposal(Id),
    ResetNotesAndHistory,
    ResetScope,
    AcceptMission(Id, mission::Choice),
    ApproveIncomeTrip { draft: Draft, choice: mission::Choice },
    ReplaceMission(Id, u8, mission::Choice),
    AbandonMission(Id),
}

impl Memory {
    fn validate(&self) -> Outcome<()> {
        if let Some(plan) = &self.pending_plan {
            plan.validate()?;
        }
        use std::collections::HashSet;
        let mut ids = HashSet::new();
        let mut register = |id| id != 0 && id <= self.last_id && ids.insert(id);
        if self.objectives.len() > MAX_OBJECTIVES
            || self.notes.len() > MAX_NOTES
            || self.proposals.len() > MAX_PROPOSALS
            || !self
                .objectives
                .iter()
                .all(|o| register(o.id) && o.history.len() <= MAX_HISTORY)
            || !self.notes.iter().all(|n| register(n.id))
            || !self.proposals.iter().all(|p| register(p.id))
            || self.active.is_some_and(|id| {
                self.objective(id)
                    .is_none_or(|o| o.status != Status::Running)
            })
            || self.proposals.iter().any(|p| {
                p.accepted_objective
                    .is_some_and(|id| self.objective(id).is_none_or(|o| o.author != Author::Model))
            })
        {
            return Err("Invalid objective memory structure.".into());
        }
        for objective in &self.objectives {
            objective.draft.validate()?;
        }
        for note in &self.notes {
            validate_text(&note.text, MAX_TEXT, true)?;
        }
        for proposal in &self.proposals {
            proposal.draft.validate()?;
        }
        Ok(())
    }

    pub fn objective(&self, id: Id) -> Option<&Objective> {
        self.objectives.iter().find(|o| o.id == id)
    }

    fn objective_mut(&mut self, id: Id) -> Outcome<&mut Objective> {
        self.objectives
            .iter_mut()
            .find(|o| o.id == id)
            .ok_or_else(|| "Objective no longer exists.".into())
    }

    fn id(&mut self) -> Outcome<Id> {
        self.last_id = self
            .last_id
            .checked_add(1)
            .ok_or("Objective identifier limit reached.")?;
        Ok(self.last_id)
    }

    fn create(&mut self, at: Timestamp, mut draft: Draft, author: Author) -> Outcome<Id> {
        if let Some(fit)=draft.fitting.as_mut() {
            fit.since=at.0;
            for step in &mut draft.steps {step.done=false;}
        }
        draft.validate()?;
        if self.objectives.len() == MAX_OBJECTIVES {
            return Err(format!(
                "Delete an objective before creating another. The limit is {MAX_OBJECTIVES}."
            ));
        }
        let id = self.id()?;
        let mut objective = Objective {
            id,
            draft,
            author,
            status: Status::Running,
            progress: None,
            history: Vec::new(),
        };
        objective.record(at, HistoryKind::Created);
        self.objectives.push(objective);
        Ok(id)
    }

    fn select(&mut self, id: Id, at: Timestamp) -> Outcome<()> {
        let objective = self.objective_mut(id)?;
        if objective.status != Status::Running {
            return Err("Only running objectives can be selected.".into());
        }
        objective.record(at, HistoryKind::Selected);
        self.active = Some(id);
        Ok(())
    }

    fn apply(&mut self, command: Command, at: Timestamp) -> Outcome<()> {
        match command {
            Command::StagePlan(plan) => {
                plan.validate()?;
                self.pending_plan = Some(plan);
            }
            Command::ResolvePlan { expected, accept } => {
                if self.pending_plan.as_ref() != Some(&expected) {
                    return Err("Pending proposal changed. Review it again.".into());
                }
                if accept && expected.trip.is_some() {
                    return Err("Refresh and review the mission evidence first.".into());
                }
                let draft = expected.offer.draft;
                if !expected.native {
                    self.apply(Command::DecideProposal { draft, accept }, at)?;
                } else if accept {
                    self.apply(Command::CreateActive(draft), at)?;
                }
                self.pending_plan = None;
            }
            Command::Create(draft) => {
                self.create(at, draft, Author::Commander)?;
            }
            Command::CreateActive(draft) => {
                let id = self.create(at, draft, Author::Commander)?;
                self.select(id, at)?;
            }
            Command::Edit(id, draft) => {
                draft.validate()?;
                let objective = self.objective_mut(id)?;
                if objective.draft.fitting.is_some() || draft.fitting.is_some() {
                    return Err("Review a new fit before changing an approved loadout.".into());
                }
                if objective.draft.criterion != draft.criterion
                    && objective.status != Status::Running
                {
                    return Err("Resume the objective before changing its criterion.".into());
                }
                if objective.draft.criterion != draft.criterion {
                    objective.progress = None;
                }
                objective.draft = draft;
                objective.record(at, HistoryKind::Edited);
            }
            Command::SetStepDone(id, index, done) => {
                let objective = self.objective_mut(id)?;
                if objective.draft.fitting.is_some(){return Err("Fitting progress requires journal evidence.".into());}
                let step = objective
                    .draft
                    .steps
                    .get_mut(index)
                    .ok_or("This checklist task no longer exists.")?;
                if step.done != done {
                    step.done = done;
                    objective.record(at, HistoryKind::Edited);
                }
            }
            Command::Select(id) => self.select(id, at)?,
            Command::SetStatus(id, status) => {
                let objective = self.objective_mut(id)?;
                if status==Status::Completed && objective.draft.fitting.is_some()
                    && !objective.draft.steps.iter().all(|s|s.done) {
                    return Err("The approved loadout still needs journal confirmation.".into());
                }
                if objective.status == Status::Completed {
                    return Err("This objective is already completed.".into());
                }
                objective.status = status;
                objective.record(at, HistoryKind::Status(status));
                if self.active == Some(id) && status != Status::Running {
                    self.active = None;
                }
            }
            Command::Report(id, value) => {
                let objective = self.objective_mut(id)?;
                if objective.draft.fitting.is_some() || !matches!(objective.draft.criterion, Criterion::Manual(_))
                    || objective.status != Status::Running
                {
                    return Err("Manual progress requires a running manual objective.".into());
                }
                objective.update(
                    at,
                    Progress::observed(value, None, EvidenceKind::CommanderReport, at),
                );
            }
            Command::Delete(id) => {
                self.objectives.retain(|o| o.id != id);
                self.proposals.retain(|p| p.accepted_objective != Some(id));
                if self.active == Some(id) {
                    self.active = None;
                }
            }
            Command::SaveNote(mut note) => {
                validate_text(&note.text, MAX_TEXT, true)?;
                if note.id == 0 {
                    if self.notes.len() == MAX_NOTES {
                        return Err(format!(
                            "Delete a note before adding another. The limit is {MAX_NOTES}."
                        ));
                    }
                    note.id = self.id()?;
                    self.notes.push(note);
                } else {
                    let saved = self
                        .notes
                        .iter_mut()
                        .find(|n| n.id == note.id)
                        .ok_or("Note no longer exists.")?;
                    *saved = note;
                }
            }
            Command::DeleteNote(id) => self.notes.retain(|n| n.id != id),
            Command::DecideProposal { draft, accept } => {
                draft.validate()?;
                let accepted_objective = if accept {
                    Some(self.create(at, draft.clone(), Author::Model)?)
                } else {
                    None
                };
                let id = self.id()?;
                if self.proposals.len() == MAX_PROPOSALS {
                    self.proposals.remove(0);
                }
                self.proposals.push(ProposalDecision {
                    id,
                    draft,
                    at,
                    accepted_objective,
                });
            }
            Command::DeleteProposal(id) => self.proposals.retain(|p| p.id != id),
            Command::ResetNotesAndHistory => {
                self.notes.clear();
                self.proposals.clear();
                for objective in &mut self.objectives {
                    objective.history.clear();
                }
            }
            Command::ResetScope => {
                *self = Self {
                    last_id: self.last_id,
                    ..Self::default()
                }
            }
            Command::ApproveIncomeTrip { .. } | Command::AcceptMission(..) | Command::ReplaceMission(..) | Command::AbandonMission(_) => {
                return Err("Accepted missions require explicitly enabled V3 objective storage.".into());
            }
        }
        Ok(())
    }

    fn observe(&mut self, at: Timestamp, game: &GameState) -> bool {
        let mut changed = false;
        for objective in &mut self.objectives {
            if let Some(order)=objective.draft.fitting.as_mut() {
                if objective.status==Status::Running {
                    changed |= order.observe(&mut objective.draft.steps,game);
                }
                continue;
            }
            if objective.status == Status::Running
                && let Some(progress) = evaluate(&objective.draft.criterion, game)
            {
                changed |= objective.update(at, progress);
            } else if objective.tracks_current_arrival() {
                changed |= objective.progress.take().is_some();
            }
        }
        changed
    }
}

#[cfg(test)]
impl Memory {
    pub(crate) fn enable_fixture_missions(&mut self) { self.mission_storage = true; }
}
