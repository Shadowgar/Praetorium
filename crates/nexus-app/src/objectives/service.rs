use super::assessment::AssessmentEvidence;
use super::mission::recovery::{Inputs as RecoveryInputs, Recovery};
use super::plan::PlanInput;
use crate::pages::exobio::evidence::SearchEvidence;
use super::store::{Error, MissionContext, OBJECTIVE_DB, ProfileStore, ROLLED_BACK, Scope, Snapshot};
use super::{AskMemory, Command, Memory, Status};
use crossbeam_channel::{Receiver, Sender, TrySendError, bounded};
use nexus_journal::{JournalIndex, Timestamp};
use nexus_model::Model;
use parking_lot::RwLock;
use std::path::{Path, PathBuf};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::time::{Duration, Instant};

const REFRESH_INTERVAL: Duration = Duration::from_secs(2);

#[derive(Clone, Debug, PartialEq, Eq)]
struct Binding {
    scope: Scope,
    source_generation: u64,
    commander_generation: u64,
}

impl Binding {
    fn capture(source: &Path, model: &Model) -> Option<Self> {
        let source = source.to_str().filter(|_| source.is_absolute())?;
        let fid = model.verified_fid()?.to_owned();
        Some(Self {
            scope: Scope {
                fid,
                source: source.into(),
            },
            source_generation: model.source_generation(),
            commander_generation: model.active_generation(),
        })
    }

    fn matches(&self, model: &Model) -> bool {
        self.source_generation == model.source_generation()
            && self.commander_generation == model.active_generation()
            && Some(self.scope.fid.as_str()) == model.verified_fid()
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Observation {
    events: u64,
    status_writes: u64,
}

impl Observation {
    fn capture(model: &Model) -> Self {
        Self {
            events: model.events_applied,
            status_writes: model.active().map_or(0, |game| game.status_writes),
        }
    }
}

// Only decisions that rely on current evidence need the extra commit guard.
// First-time staging preserves historical proposals. Cancellation must stay available.
fn reviewed_plan<'a>(command: &'a Command, pending: Option<&'a super::PendingPlan>) -> Option<&'a super::PendingPlan> {
    match command {
        Command::StagePlan(next) if pending.is_some() => Some(next),
        Command::ResolvePlan { expected, accept: true } => Some(expected),
        Command::ApproveIncomeTrip { .. } => pending,
        _ => None,
    }
}

struct Work {
    reviewed: Option<Box<super::PendingPlan>>,
    binding: Binding,
    retired: Arc<AtomicBool>,
    model: Arc<RwLock<Model>>,
    index: Option<Arc<RwLock<JournalIndex>>>,
    id: u64,
    edit: Option<(i64, Command)>,
    recovery_observation: Option<(u64, bool)>,
}

enum Reply {
    Opened(Result<bool, String>),
    Updated {
        id: u64,
        output: Result<(Snapshot, Observation, bool, bool), Error>,
    },
}

pub struct ObjectiveService {
    send: Option<Sender<Work>>,
    receive: Receiver<Reply>,
    worker: Option<std::thread::JoinHandle<()>>,
    binding: Option<Binding>,
    scope_epoch: u64,
    retired: Arc<AtomicBool>,
    next_id: u64,
    pending: Option<u64>,
    snapshot: Option<Snapshot>,
    observed: Option<Observation>,
    refresh_at: Option<Instant>,
    issue: Option<String>,
    damaged: bool,
    storage_issue: Option<String>,
    read_only: bool,
    journal: Option<Arc<RwLock<JournalIndex>>>,
    more_journal: bool,
    recovery_observed: Option<(i64, Observation, bool, u64, i64, Option<Timestamp>)>,
    recovery_inputs: Option<RecoveryInputs>,
    recommendations: super::plan::Recommendations,
    recovery: Option<Recovery>,
}

impl ObjectiveService {
    pub fn start(dir: &Path, owns_profile: bool, wake: impl Fn() + Send + 'static) -> Self {
        let (send, work) = bounded::<Work>(1);
        let (result, receive) = bounded(3);
        let path = dir.join(OBJECTIVE_DB);
        let worker = if owns_profile {
            std::thread::Builder::new()
                .name("objectives".into())
                .spawn(move || run(path, work, result, wake))
                .ok()
        } else {
            None
        };
        let storage_issue = worker.is_none().then(|| {
            if owns_profile {
                "Couldn't start objective storage. Restart Praetorium and try again."
            } else {
                "Objective storage requires exclusive access to this profile. Close the other Praetorium instance and restart."
            }.into()
        });
        Self {
            send: worker.as_ref().map(|_| send),
            receive,
            worker,
            binding: None,
            scope_epoch: 0,
            retired: Arc::default(),
            next_id: 0,
            pending: None,
            snapshot: None,
            observed: None,
            refresh_at: None,
            issue: None,
            damaged: false,
            storage_issue,
            read_only: false,
            journal: None,
            more_journal: false,
            recovery_observed: None,
            recovery_inputs: None,
            recommendations: Default::default(),
            recovery: None,
        }
    }

    pub fn clear_scope(&mut self) {
        self.scope_epoch = self.scope_epoch.wrapping_add(1);
        self.retired.store(true, Ordering::Release);
        self.retired = Arc::default();
        self.recommendations = Default::default();
        self.binding = None;
        self.pending = None;
        self.snapshot = None;
        self.observed = None;
        self.refresh_at = None;
        self.issue = None;
        self.damaged = false;
        self.more_journal = false;
        self.recovery_observed = None;
        self.recovery_inputs = None;
        self.recovery = None;
    }

    pub fn set_journal(&mut self, journal: Arc<RwLock<JournalIndex>>) {
        self.journal = Some(journal);
    }

    pub fn tick(
        &mut self,
        source: Option<&Path>,
        live: &Arc<RwLock<Model>>,
        model: &Model,
        now: Instant,
    ) -> Option<Duration> {
        let binding = source.and_then(|source| Binding::capture(source, model));
        if binding != self.binding {
            self.clear_scope();
            self.binding = binding;
        }
        while let Ok(reply) = self.receive.try_recv() {
            let (id, output) = match reply {
                Reply::Opened(Ok(read_only)) => {
                    self.read_only = read_only;
                    continue;
                }
                Reply::Opened(Err(message)) => {
                    self.storage_issue = Some(message);
                    continue;
                }
                Reply::Updated { id, output } => (id, output),
            };
            if self.pending != Some(id) {
                continue;
            }
            self.pending = None;
            self.damaged = matches!(output, Err(Error::DamagedScope));
            match output {
                Ok((snapshot, observed, read_only, more_journal)) => {
                    self.storage_issue = None;
                    self.read_only = read_only;
                    self.issue = None;
                    let mut snapshot = snapshot;
                    if more_journal {
                        // A previous replacement offer may refer to a stop already
                        // covered by the next batch. Recompute after catch-up.
                        self.recovery_observed = None;
                        self.recovery_inputs = None;
                        self.recovery = None;
                    }
                    snapshot.memory.recovery = self.recovery.clone();
                    self.snapshot = Some(snapshot);
                    self.observed = Some(observed);
                    self.more_journal = more_journal;
                }
                Err(Error::Storage(message)) => {
                    self.snapshot = None;
                    self.storage_issue = Some(message);
                    self.issue = None;
                }
                Err(Error::DamagedScope) => {
                    self.snapshot = None;
                    self.issue = Some("This commander's objective memory is damaged. Reset this source to recover.".into());
                }
                Err(Error::Rejected(message)) => {
                    self.issue = Some(message);
                }
            }
        }
        if self.pending.is_some() || self.issue().is_some() || self.binding.is_none() {
            return None;
        }
        let running = self.snapshot.as_ref().is_some_and(|s| {
            s.memory
                .objectives
                .iter()
                .any(|o| o.status == Status::Running)
        });
        // A suspended mission or a completed trip awaiting rewards can have
        // another journal batch even when no objective is currently running.
        if self.snapshot.is_none() || self.more_journal || running && self.observed != Some(Observation::capture(model))
        {
            if let Some(delay) = self
                .refresh_at
                .and_then(|at| at.checked_duration_since(now))
                .filter(|delay| !delay.is_zero())
            {
                return Some(delay);
            }
            self.queue(live, None, None);
            self.refresh_at = Some(now + REFRESH_INTERVAL);
        }
        None
    }

    pub(crate) fn refresh_recommendations(&mut self, model: &Model, live: bool, searches: &SearchEvidence) {
        let mut shared = std::mem::take(&mut self.recommendations);
        if let Some((memory, _)) = self.local_snapshot(model)
            && let Some(id) = memory.active.filter(|id| !memory.has_current_mission(*id))
            && let Some(input) = self.plan_input(model, live)
        {
            shared.refresh(input.with_searches(searches), id);
            self.recommendations = shared;
        }
    }

    pub(crate) fn refresh_recovery(&mut self, model: &Model, live: bool, searches: &SearchEvidence) {
        // Let the journal worker apply approved progress before proposing a replacement.
        if self.pending.is_some() || self.more_journal
            || self.observed.is_none_or(|observed| observed.events != model.events_applied)
        {
            return;
        }
        let (Some(binding), Some(snapshot)) = (&self.binding, &mut self.snapshot) else {
            return;
        };
        let observed = (snapshot.revision, Observation::capture(model), live, searches.revision(),
            Timestamp::now().0/60, model.active().and_then(|g|g.market.as_ref().map(|m|m.timestamp)));
        if self.recovery_observed == Some(observed) {
            return;
        }
        self.recovery_observed = Some(observed);
        let evidence = AssessmentEvidence::capture(model, live).with_searches(Some(searches));
        let plan = snapshot.memory.active
            .filter(|id| snapshot.memory.objective(*id).is_some_and(|objective| objective.status == Status::Running))
            .and_then(|id| snapshot.memory.missions.iter().rev().find(|plan| plan.objective == id));
        let inputs = plan.and_then(|plan| RecoveryInputs::capture(plan, evidence));
        if inputs == self.recovery_inputs {
            return;
        }
        self.recovery = inputs.as_ref().zip(plan).map(|(inputs, plan)| {
            inputs.recommend(|| {
                PlanInput::new(&binding.scope, self.scope_epoch, (&snapshot.memory, snapshot.revision), model, live)
                    .with_searches(searches)
                    .recovery_choices(plan)
            })
        });
        self.recovery_inputs = inputs;
        snapshot.memory.recovery = self.recovery.clone();
    }

    pub fn memory(&self, model: &Model) -> Option<&Memory> {
        if !self.binding.as_ref()?.matches(model) {
            return None;
        }
        self.snapshot.as_ref().map(|snapshot| &snapshot.memory)
    }

    pub fn ask_scope(&self, model: &Model) -> Option<(&str, &str)> {
        let binding = self.binding.as_ref().filter(|binding| binding.matches(model))?;
        Some((&binding.scope.fid, &binding.scope.source))
    }

    pub fn local_memory(&self, model: &Model) -> Option<&Memory> {
        if self.busy() || self.issue().is_some() {
            return None;
        }
        self.memory(model)
    }

    pub(crate) fn local_snapshot(&self, model: &Model) -> Option<(&Memory, i64)> {
        Some((self.local_memory(model)?, self.snapshot.as_ref()?.revision))
    }

    pub(crate) fn plan_input<'a>(&'a self, model: &'a Model, live: bool) -> Option<PlanInput<'a>> {
        Some(PlanInput::new(
            &self.binding.as_ref()?.scope,
            self.scope_epoch,
            self.local_snapshot(model)?,
            model,
            live,
        ).with_recommendations(&self.recommendations))
    }

    pub fn ask_memory(&self, model: &Model) -> AskMemory {
        if !self.is_bound(model) {
            return AskMemory::unavailable("scope_not_ready");
        }
        match self.local_memory(model) {
            Some(memory) => AskMemory::new(memory, model.active()),
            None => AskMemory::unavailable("storage_not_ready"),
        }
    }

    pub fn scope_epoch(&self) -> u64 {
        self.scope_epoch
    }

    pub fn is_bound(&self, model: &Model) -> bool {
        self.binding
            .as_ref()
            .is_some_and(|binding| binding.matches(model))
    }

    pub fn catching_up(&self) -> bool {
        self.more_journal && self.issue().is_none()
    }

    pub fn busy(&self) -> bool {
        self.pending.is_some() || self.catching_up()
    }

    pub fn issue(&self) -> Option<&str> {
        self.storage_issue.as_deref().or(self.issue.as_deref())
    }

    pub fn read_only_notice(&self) -> Option<&'static str> {
        self.read_only.then_some(ROLLED_BACK)
    }

    pub fn damaged(&self) -> bool {
        self.damaged
    }

    pub fn reload(&mut self, live: &Arc<RwLock<Model>>) {
        self.queue(live, None, None);
    }

    pub(crate) fn can_approve_trip(&self) -> bool {
        self.read_only_notice().is_none() && self.pending.is_none() && !self.more_journal
    }

    pub fn submit(&mut self, command: Command, live: &Arc<RwLock<Model>>, model: &Model) -> bool {
        if self.read_only || self.catching_up() || !self.is_bound(model) {
            return false;
        }
        let revision = match &self.snapshot {
            Some(snapshot) => snapshot.revision,
            None if self.damaged && matches!(&command, Command::ResetScope) => -1,
            None => return false,
        };
        let mut recovery_observation = None;
        if matches!(command, Command::ApproveIncomeTrip { .. })
            && self.memory(model).and_then(|m|m.pending_plan.as_ref()).is_none_or(|p|!p.current(model))
        {
            return false;
        }
        if let Command::ResolvePlan { expected, accept: true } = &command {
            if self.more_journal || !expected.current(model) {
                return false;
            }
            recovery_observation = Some((model.events_applied, AssessmentEvidence::capture(model,true).aboard_mapping_ship()));
        }
        if let Command::CreateActive(draft) | Command::Create(draft)
            | Command::DecideProposal { draft, accept: true } = &command
            && let Some(order)=&draft.fitting {
            if model.active().is_none_or(|game|!order.still_applicable(game)) {return false;}
            recovery_observation=Some((model.events_applied, AssessmentEvidence::capture(model,true).aboard_mapping_ship()));
        }
        if let Command::SetStatus(id,Status::Completed)=&command
            && let Some(obj)=self.snapshot.as_ref().and_then(|s|s.memory.objectives.iter().find(|o|o.id==*id))
            && let Some(order)=&obj.draft.fitting {
            if self.more_journal || model.active().is_none_or(|g| !order.confirmed(&obj.draft.steps,g)){return false;}
            recovery_observation=Some((model.events_applied, AssessmentEvidence::capture(model,true).aboard_mapping_ship()));
        }
        if let Command::ReplaceMission(_, _, choice) | Command::AcceptMission(_, choice)
            | Command::ApproveIncomeTrip { choice, .. } = &command
            && let super::mission::Provenance::Trade { route } = &choice.provenance
            && route.mining
            && model.active().is_none_or(|game| {
                !crate::assistant::research::can_start_mining(route, game, Timestamp::now())
            })
        {
            return false;
        }
        if let Command::ReplaceMission(id, plan, choice) = &command {
            let offered = self.recovery.as_ref().is_some_and(|recovery| {
                recovery.objective == *id && recovery.plan == *plan && recovery.choices.contains(choice)
            });
            if !offered || self.more_journal
                || self.recovery_observed.is_none_or(|(saved, observed, live, _, _, market)| {
                    market != model.active().and_then(|g|g.market.as_ref().map(|m|m.timestamp)) ||
                    saved != revision || !live || observed != Observation::capture(model)
                })
            {
                return false;
            }
            recovery_observation = Some((
                model.events_applied,
                AssessmentEvidence::capture(model, true).aboard_mapping_ship(),
            ));
        }
        if matches!(&command, Command::ApproveIncomeTrip { .. })
            || matches!(&command, Command::AcceptMission(_, choice)
                if matches!(choice.activity, super::mission::Activity::Trade | super::mission::Activity::Mining))
        {
            if self.more_journal {
                return false;
            }
            recovery_observation = Some((
                model.events_applied,
                AssessmentEvidence::capture(model, true).aboard_mapping_ship(),
            ));
        }
        self.queue(live, Some((revision, command)), recovery_observation)
    }

    fn queue(
        &mut self,
        live: &Arc<RwLock<Model>>,
        edit: Option<(i64, Command)>,
        recovery_observation: Option<(u64, bool)>,
    ) -> bool {
        if self.pending.is_some() {
            return false;
        }
        let (Some(binding), Some(sender)) = (&self.binding, &self.send) else {
            return false;
        };
        self.next_id = self.next_id.wrapping_add(1);
        let pending = self.snapshot.as_ref().and_then(|s| s.memory.pending_plan.as_deref());
        let reviewed = edit.as_ref().and_then(|(_, cmd)| reviewed_plan(cmd, pending));
        let work = Work {
            reviewed: reviewed.cloned().map(Box::new),
            binding: binding.clone(),
            retired: self.retired.clone(),
            model: live.clone(),
            index: self.journal.clone(),
            id: self.next_id,
            edit,
            recovery_observation,
        };
        match sender.try_send(work) {
            Ok(()) => {
                self.issue = None;
                self.pending = Some(self.next_id);
                true
            }
            Err(TrySendError::Full(_)) => false,
            Err(TrySendError::Disconnected(_)) => {
                self.issue = Some("Couldn't start objective storage.".into());
                false
            }
        }
    }
}

impl Drop for ObjectiveService {
    fn drop(&mut self) {
        self.send.take();
        // A locally confirmed edit can finish before normal application shutdown.
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

fn run(path: PathBuf, work: Receiver<Work>, result: Sender<Reply>, wake: impl Fn()) {
    let opened = ProfileStore::open(&path);
    let (mut store, status) = match opened {
        Ok(store) => {
            let read_only = store.read_only();
            (Some(store), Ok(read_only))
        }
        Err(error) => {
            let message = error.message();
            tracing::warn!("{message}");
            (None, Err(message))
        }
    };
    let _ = result.try_send(Reply::Opened(status));
    wake();
    while let Ok(Work {
        reviewed,
        binding,
        retired,
        model,
        index,
        id,
        edit,
        recovery_observation,
    }) = work.recv()
    {
        let output = (|| {
            if retired.load(Ordering::Acquire) {
                return Err(Error::Rejected(
                    "Commander or journal source changed.".into(),
                ));
            }
            let store = match &mut store {
                Some(store) => store,
                slot => slot.insert(ProfileStore::open(&path)?),
            };
            let mut observed = None;
            let mut more = false;
            let at = Timestamp::now();
            let context = index.as_deref().map(|index| MissionContext {
                index, generation: binding.source_generation, more: &mut more,
            });
            // Checkpoint a validated balance on the ordinary worker, independently of
            // mission acceptance. Missing opening evidence never means an empty hold.
            if let Some(context)=&context && !store.read_only() && crate::archive::connection().is_some()
                && let Ok(cut)=context.boundary(&binding.scope) {
                super::mission::journal::inventory_clear_for(context.index,Path::new(&binding.scope.source),
                    context.generation,&binding.scope.fid,&cut,None);
            }
            let guard_commit = || {
                let current = model.read();
                if retired.load(Ordering::Acquire) || !binding.matches(&current) {
                    return Err(Error::Rejected("Commander or journal source changed.".into()));
                }
                if reviewed.as_ref().is_some_and(|plan| !plan.current(&current)) {
                    return Err(Error::Rejected("Commander evidence changed. Review the proposal again.".into()));
                }
                if recovery_observation.is_some_and(|expected| {
                    expected != (current.events_applied, AssessmentEvidence::capture(&current, true).aboard_mapping_ship())
                }) {
                    return Err(Error::Rejected("New journal evidence arrived. Review the refreshed mission before accepting.".into()));
                }
                Ok(current)
            };
            let snapshot = store.update(&path, &binding.scope, edit, at, context, guard_commit, |memory| {
                let model = model.read();
                if retired.load(Ordering::Acquire) || !binding.matches(&model) {
                    return Err("Commander or journal source changed.".into());
                }
                observed = Some(Observation::capture(&model));
                Ok(model.active().is_some_and(|game| memory.observe(at, game)))
            })?;
            Ok((
                snapshot,
                observed.ok_or_else(|| Error::Rejected("Commander state unavailable.".into()))?,
                store.read_only(),
                more,
            ))
        })();
        if matches!(output, Err(Error::Storage(_))) {
            store = None;
        }
        // The UI owns current generation. A retiring response can always be discarded without blocking shutdown.
        if retired.load(Ordering::Acquire) {
            wake();
            continue;
        }
        let _ = result.try_send(Reply::Updated { id, output });
        wake();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proposal_commit_checks_the_reviewed_version_and_allows_stale_cancellation() {
        use crate::objectives::{Criterion, ObjectiveOffer, PendingPlan, PlanEvidence, tests::draft};
        let mut model = crate::assistant::type11_model();
        let plan = Box::new(PendingPlan {
            offer: ObjectiveOffer { draft: draft("Original", Criterion::Manual(1)) },
            native: true,
            explanation: String::new(),
            trip: None,
            evidence: PlanEvidence::capture(&model),
        });
        let accept = Command::ResolvePlan { expected: plan.clone(), accept: true };
        let cancel = Command::ResolvePlan { expected: plan.clone(), accept: false };
        let saved = Some(plan.as_ref());
        assert!(reviewed_plan(&accept, saved).unwrap().current(&model));
        model.active_mut().unwrap().location.hyperspace = true;
        assert!(!reviewed_plan(&accept, saved).unwrap().current(&model));
        assert!(reviewed_plan(&cancel, saved).is_none());
        let mut next = plan.clone();
        next.evidence = PlanEvidence::capture(&model);
        let replace = Command::StagePlan(next);
        assert!(reviewed_plan(&replace, saved).unwrap().current(&model));
        assert!(reviewed_plan(&replace, None).is_none());
    }

    #[test]
    fn journal_backlog_finishes_without_a_running_objective() {
        let source = std::env::temp_dir();
        let mut game = Model::default();
        crate::objectives::tests::event(&mut game, 100, "LoadGame", r#"{"FID":"F1","Commander":"F1"}"#);
        let live = Arc::new(RwLock::new(game));
        let model = live.read();
        let mut service = ObjectiveService::start(&source, false, || {});
        let (send, work) = bounded(1);
        let (result, receive) = bounded(1);
        service.storage_issue = None;
        service.send = Some(send);
        service.receive = receive;
        let now = Instant::now();
        let reply = |id, more| {
            result.send(Reply::Updated { id, output: Ok((Snapshot::default(),
                Observation::capture(&model), false, more)) }).unwrap();
        };
        service.tick(Some(&source), &live, &model, now);
        reply(work.try_recv().unwrap().id, true);
        assert_eq!(service.tick(Some(&source), &live, &model, now), Some(REFRESH_INTERVAL));
        assert!(service.busy() && service.memory(&model).is_some());
        assert!(service.local_snapshot(&model).is_none());
        assert!(!service.submit(Command::ResetScope, &live, &model));
        service.tick(Some(&source), &live, &model, now + REFRESH_INTERVAL);
        reply(work.try_recv().unwrap().id, false);
        service.tick(Some(&source), &live, &model, now + REFRESH_INTERVAL);
        assert!(!service.busy());
        assert!(service.local_snapshot(&model).is_some());
        assert!(work.try_recv().is_err());
    }
}
