use super::*;
use crate::objectives::store::{Snapshot, Store};
use crate::objectives::tests::{Fixture, draft, event, scope};
use crate::objectives::{Command, EvidenceKind, Step};

const LOGIN: &str = r#"{"Commander":"Fixture","FID":"F1","Credits":1000}"#;
const SOL: &str = r#"{"StarSystem":"Sol","SystemAddress":10477373803}"#;

fn save(store: &mut Store, owner: &Scope, revision: i64, command: Command) -> Snapshot {
    store
        .update(owner, Some((revision, command)), Timestamp(2), |_| {
            Ok(false)
        })
        .unwrap()
}

fn input<'a>(owner: &'a Scope, snapshot: &'a Snapshot, model: &'a Model) -> PlanInput<'a> {
    PlanInput::new(owner, 1, (&snapshot.memory, snapshot.revision), model, true)
}

fn state(plan: &PlanProposal, fact: Fact) -> PrerequisiteState {
    plan.prerequisites
        .iter()
        .find(|p| p.fact == fact)
        .unwrap()
        .state
}

#[test]
fn objective_plan_all_five_criteria_keep_evidence_and_goal_specific_steps() {
    let fixture = Fixture::new("plan-criteria");
    let owner = scope("F1", "primary");
    let mut store = Store::open(&fixture.db()).unwrap();
    let mut model = Model::default();
    event(&mut model, 1, "LoadGame", LOGIN);
    event(&mut model, 2, "Location", SOL);
    for (criterion, source, hint) in [
        (
            Criterion::CreditBalance(2000),
            EvidenceKind::BalanceSnapshot,
            "confirm your balance",
        ),
        (
            Criterion::ScannedSystems(2),
            EvidenceKind::FullSystemScan,
            "full survey",
        ),
        (
            Criterion::ExobiologyEarnings(500),
            EvidenceKind::VistaGenomicsSale,
            "sale proceeds",
        ),
        (
            Criterion::Destination("Achenar".into()),
            EvidenceKind::JournalArrival,
            "journal arrival",
        ),
        (
            Criterion::Manual(5),
            EvidenceKind::CommanderReport,
            "reported total",
        ),
    ] {
        let initial = store
            .update(&owner, None, Timestamp(2), |_| Ok(false))
            .unwrap();
        let mut goal = draft("Fixture goal", criterion);
        goal.constraints = "Use the training ship\nKeep a reserve".into();
        goal.steps = vec![
            Step {
                text: "A".into(),
                milestone: false,
                done: true,
            },
            Step {
                text: "B".into(),
                milestone: true,
                done: false,
            },
        ];
        let mut snapshot = save(
            &mut store,
            &owner,
            initial.revision,
            Command::Create(goal.clone()),
        );
        let id = snapshot.memory.objectives.last().unwrap().id;
        if source == EvidenceKind::CommanderReport {
            snapshot = save(
                &mut store,
                &owner,
                snapshot.revision,
                Command::Report(id, 0),
            );
        }
        let plan = input(&owner, &snapshot, &model).generate(id).unwrap();
        assert_eq!(plan.id.objective, id);
        assert_eq!(plan.revision.objective_revision, snapshot.revision);
        assert_eq!(plan.goal(), &goal);
        assert_eq!(plan.progress().unwrap().recorded.source, source);
        assert_eq!(plan.state, PlanState::NeedsVerification);
        assert_eq!(
            state(&plan, Fact::SavedConditions),
            PrerequisiteState::Unknown
        );
        assert_eq!(state(&plan, Fact::Baseline), PrerequisiteState::Satisfied);
        assert_eq!(state(&plan, Fact::TargetReached), PrerequisiteState::Unmet);
        assert_eq!(
            plan.steps
                .iter()
                .map(|step| step.action)
                .collect::<Vec<_>>(),
            [
                Action::ReviewConditions,
                Action::Advance,
                Action::VerifyProgress,
                Action::ReviewTarget
            ]
        );
        assert_eq!(plan.steps[1].after, [1]);
        assert!(plan.steps[2].action.text(plan.goal()).contains(hint));
        assert!(input(&owner, &snapshot, &model).is_current(&plan));
    }
}

#[test]
fn objective_plan_revalidates_evidence_without_a_memory_write() {
    let fixture = Fixture::new("plan-evidence");
    let owner = scope("F1", "primary");
    let mut store = Store::open(&fixture.db()).unwrap();
    let mut model = Model::default();
    assert_eq!(
        input(&owner, &Snapshot::default(), &model).generate(1),
        Err(PlanError::Unavailable)
    );
    event(
        &mut model,
        1,
        "LoadGame",
        r#"{"Commander":"Fixture","FID":"F1"}"#,
    );
    let balance = save(
        &mut store,
        &owner,
        0,
        Command::Create(draft("Balance", Criterion::CreditBalance(1000))),
    );
    let missing = input(&owner, &balance, &model).generate(1).unwrap();
    assert_eq!(state(&missing, Fact::Baseline), PrerequisiteState::Unknown);
    assert_eq!(missing.steps[0].action, Action::VerifyBaseline);

    event(&mut model, 2, "LoadGame", LOGIN);
    assert!(!input(&owner, &balance, &model).is_current(&missing));
    let met = input(&owner, &balance, &model).generate(1).unwrap();
    assert_eq!(met.state, PlanState::ReadyForReview);
    assert_eq!(met.steps[0].action, Action::ReviewTarget);
    assert_eq!(met.steps.len(), 1);
    event(&mut model, 3, "BuyAmmo", r#"{"Cost":150}"#);
    assert!(!input(&owner, &balance, &model).is_current(&met));
    let contradictory = input(&owner, &balance, &model).generate(1).unwrap();
    assert_eq!(
        state(&contradictory, Fact::TargetReached),
        PrerequisiteState::Unknown
    );
    assert_eq!(
        contradictory.progress().unwrap().state,
        EvidenceState::LastRecorded
    );
    assert_eq!(contradictory.progress().unwrap().recorded.confirmed, 1000);
    assert_eq!(
        contradictory.revision.objective_revision,
        met.revision.objective_revision
    );

    let travel = save(
        &mut store,
        &owner,
        balance.revision,
        Command::Create(draft("Travel", Criterion::Destination("Sol".into()))),
    );
    event(&mut model, 4, "Location", SOL);
    let arrived = input(&owner, &travel, &model).generate(2).unwrap();
    assert_eq!(
        state(&arrived, Fact::TargetReached),
        PrerequisiteState::Satisfied
    );
    let offline = PlanInput::new(&owner, 1, (&travel.memory, travel.revision), &model, false);
    assert!(!offline.is_current(&arrived));
    assert_eq!(
        state(&offline.generate(2).unwrap(), Fact::TargetReached),
        PrerequisiteState::Unknown
    );
    event(&mut model, 5, "LoadGame", LOGIN);
    assert!(!input(&owner, &travel, &model).is_current(&arrived));
    let new_session = input(&owner, &travel, &model).generate(2).unwrap();
    assert!(new_session.progress().is_none());
    assert_eq!(
        state(&new_session, Fact::TargetReached),
        PrerequisiteState::Unknown
    );
    event(
        &mut model,
        6,
        "Location",
        r#"{"StarSystem":"Achenar","SystemAddress":1}"#,
    );
    assert!(!input(&owner, &travel, &model).is_current(&new_session));
    assert_eq!(
        state(
            &input(&owner, &travel, &model).generate(2).unwrap(),
            Fact::TargetReached
        ),
        PrerequisiteState::Unmet
    );
}

#[test]
fn objective_plan_scope_edits_status_and_restart() {
    let fixture = Fixture::new("plan-restart");
    let owner = scope("F1", "primary");
    let mut store = Store::open(&fixture.db()).unwrap();
    let goal = draft("Practice", Criterion::Manual(5));
    let snapshot = save(&mut store, &owner, 0, Command::Create(goal.clone()));
    let missing_report = {
        let mut model = Model::default();
        event(&mut model, 1, "LoadGame", LOGIN);
        let proposal = input(&owner, &snapshot, &model).generate(1).unwrap();
        assert_eq!(
            state(&proposal, Fact::TargetReached),
            PrerequisiteState::Unknown
        );
        proposal
    };
    drop(store);
    let mut store = Store::open(&fixture.db()).unwrap();
    let mut model = Model::default();
    event(&mut model, 1, "LoadGame", LOGIN);
    let restored = store
        .update(&owner, None, Timestamp(2), |_| Ok(false))
        .unwrap();
    assert_eq!(restored, snapshot);
    assert_eq!(
        input(&owner, &restored, &model).generate(1).unwrap(),
        missing_report
    );

    let other_source = scope("F1", "secondary");
    let other = save(&mut store, &other_source, 0, Command::Create(goal.clone()));
    assert_eq!(other, snapshot);
    let other_input = input(&other_source, &other, &model);
    assert_ne!(other_input.generate(1).unwrap().id, missing_report.id);
    assert!(!other_input.is_current(&missing_report));
    let other_commander = scope("F2", "primary");
    let other = save(
        &mut store,
        &other_commander,
        0,
        Command::Create(goal.clone()),
    );
    assert_eq!(
        input(&other_commander, &other, &model).generate(1),
        Err(PlanError::Unavailable)
    );
    let rebound = PlanInput::new(
        &owner,
        2,
        (&restored.memory, restored.revision),
        &model,
        true,
    );
    assert!(!rebound.is_current(&missing_report));

    let reported = save(&mut store, &owner, restored.revision, Command::Report(1, 2));
    assert!(!input(&owner, &reported, &model).is_current(&missing_report));
    let running = input(&owner, &reported, &model).generate(1).unwrap();
    let paused = save(
        &mut store,
        &owner,
        reported.revision,
        Command::SetStatus(1, Status::Paused),
    );
    let paused_input = input(&owner, &paused, &model);
    assert!(!paused_input.is_current(&running));
    let paused_plan = paused_input.generate(1).unwrap();
    assert_eq!(paused_plan.state, PlanState::Paused);
    assert_eq!(
        paused_plan.progress().unwrap().recorded,
        running.progress().unwrap().recorded
    );
    assert!(paused_plan.steps.is_empty());

    let mut edited_goal = goal;
    edited_goal.title = "Edited practice".into();
    let edited = save(
        &mut store,
        &owner,
        paused.revision,
        Command::Edit(1, edited_goal.clone()),
    );
    let edited_input = input(&owner, &edited, &model);
    assert!(!edited_input.is_current(&paused_plan));
    assert_eq!(edited_input.generate(1).unwrap().goal(), &edited_goal);
    let completed = save(
        &mut store,
        &owner,
        edited.revision,
        Command::SetStatus(1, Status::Completed),
    );
    let completed_plan = input(&owner, &completed, &model).generate(1).unwrap();
    assert_eq!(completed_plan.state, PlanState::Completed);
    assert!(completed_plan.steps.is_empty());
    assert_eq!(
        completed_plan.progress().unwrap().recorded.source,
        EvidenceKind::CommanderReport
    );
    let deleted = save(&mut store, &owner, completed.revision, Command::Delete(1));
    assert!(!input(&owner, &deleted, &model).is_current(&completed_plan));
    assert_eq!(
        input(&owner, &deleted, &model).generate(1),
        Err(PlanError::Unavailable)
    );
    let mut invalid = restored;
    invalid.memory.objectives[0].draft.constraints = "x".repeat(MAX_TEXT + 1);
    assert_eq!(
        input(&owner, &invalid, &model).generate(1),
        Err(PlanError::InvalidObjective)
    );
}

#[test]
fn objective_plan_dependency_validation_accepts_only_a_bounded_dag() {
    let step = |id, after: &[u8], requires: &[Fact]| PlanStep {
        id,
        action: Action::VerifyProgress,
        after: after.to_vec(),
        requires: requires.to_vec(),
    };
    let fact = || Prerequisite {
        fact: Fact::Baseline,
        state: PrerequisiteState::Satisfied,
    };
    let facts = [
        fact(),
        Prerequisite {
            fact: Fact::TargetReached,
            state: PrerequisiteState::Unmet,
        },
    ];
    let mut steps = vec![
        step(1, &[2, 3], &[]),
        step(3, &[], &[]),
        step(2, &[], &[Fact::Baseline]),
    ];
    validate_and_order(&facts, &mut steps).unwrap();
    assert_eq!(
        steps.iter().map(|step| step.id).collect::<Vec<_>>(),
        [2, 3, 1]
    );
    for (expected, mut steps) in [
        (
            PlanError::DuplicateId,
            vec![step(1, &[], &[]), step(1, &[], &[])],
        ),
        (PlanError::InvalidId, vec![step(0, &[], &[])]),
        (PlanError::MissingReference, vec![step(1, &[2], &[])]),
        (
            PlanError::MissingReference,
            vec![step(1, &[], &[Fact::SavedConditions])],
        ),
        (
            PlanError::DuplicateReference,
            vec![step(1, &[], &[Fact::Baseline, Fact::Baseline])],
        ),
        (PlanError::Cycle, vec![step(1, &[1], &[])]),
        (
            PlanError::Cycle,
            vec![step(1, &[2], &[]), step(2, &[1], &[])],
        ),
        (
            PlanError::ExcessiveInput,
            (0..=MAX_PLAN_STEPS).map(|_| step(1, &[], &[])).collect(),
        ),
        (PlanError::ExcessiveInput, vec![step(1, &[1, 1], &[])]),
    ] {
        assert_eq!(validate_and_order(&facts, &mut steps), Err(expected));
    }
    assert_eq!(
        validate_and_order(&[fact(), fact()], &mut vec![]),
        Err(PlanError::DuplicateId)
    );
    assert_eq!(
        validate_and_order(&[fact(), fact(), fact(), fact()], &mut vec![]),
        Err(PlanError::ExcessiveInput)
    );
}
