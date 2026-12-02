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
fn objective_plan_exploration_fortune_revalidates_local_gameplay_evidence() {
    use nexus_model::exobio::{BioRecord, SampleInProgress};

    let fixture = Fixture::new("goal-evidence");
    let owner = scope("F1", "primary");
    let mut store = Store::open(&fixture.db()).unwrap();
    let mut model = Model::default();
    event(&mut model, 1, "LoadGame", LOGIN);
    event(&mut model, 2, "Location", SOL);
    let goal = super::super::goal::interpret(
        "Reach 7B Cr through exploration and exobiology around Colonia\nConditions: Avoid combat, prioritize high-value biology, sell regularly",
    ).unwrap();
    let mut snapshot = save(&mut store, &owner, 0, Command::CreateActive(goal));
    let advance = |plan: &PlanProposal| {
        plan.step_text(
            plan.steps
                .iter()
                .find(|step| step.action == Action::GoalGuidance)
                .unwrap(),
        )
    };
    let generate = |model: &Model| input(&owner, &snapshot, model).generate(1).unwrap();
    let missing = generate(&model);
    assert!(advance(&missing).contains("Find planets"));
    assert_eq!(
        state(&missing, Fact::SavedConditions),
        PrerequisiteState::Unknown
    );
    {
        let game = model.active_mut().unwrap();
        game.location.body_id = Some(8);
        game.exobio.current = Some(SampleInProgress {
            genus: "Fixture".into(),
            species: "Fixture".into(),
            species_symbol: "$Fixture;".into(),
            variant: None,
            system_address: game.location.system_address,
            body_id: 8,
            body_name: "Fixture 8".into(),
            points: Vec::new(),
            stage: 1,
            started: Timestamp(3),
            colony_range_m: None,
            value: None,
        });
    }
    assert!(!input(&owner, &snapshot, &model).is_current(&missing));
    let sampling = generate(&model);
    assert!(advance(&sampling).contains("1 of 3"));
    model
        .active_mut()
        .unwrap()
        .exobio
        .current
        .as_mut()
        .unwrap()
        .stage = 2;
    assert!(!input(&owner, &snapshot, &model).is_current(&sampling));
    assert!(advance(&generate(&model)).contains("2 of 3"));
    let offline = PlanInput::new(
        &owner,
        1,
        (&snapshot.memory, snapshot.revision),
        &model,
        false,
    );
    assert!(advance(&offline.generate(1).unwrap()).contains("Find planets"));
    model.active_mut().unwrap().journal_arrival_in_session = false;
    assert!(advance(&generate(&model)).contains("Find planets"));
    model.active_mut().unwrap().journal_arrival_in_session = true;

    {
        let game = model.active_mut().unwrap();
        game.exobio.current = None;
        let body = game
            .exploration
            .system_mut(game.location.system_address, "Sol", Timestamp(2))
            .body_mut(8, "Fixture 8");
        body.scanned = Timestamp(3);
        body.bio_signals = 2;
        body.landable = true;
    }
    let biology = generate(&model);
    assert!(advance(&biology).contains("2 biological signals"));

    let game = model.active_mut().unwrap();
    game.exobio.unsold.push(BioRecord {
        ts: Timestamp(4),
        genus: "Fixture".into(),
        species: "Fixture".into(),
        species_symbol: "$Fixture;".into(),
        variant: None,
        variant_symbol: None,
        system_address: game.location.system_address,
        system: "Fixture".into(),
        body_id: 8,
        body_name: "Fixture 8".into(),
        value: 10,
        bonus_expected: true,
    });
    let sample_record = game.exobio.unsold[0].clone();
    let unsold = generate(&model);
    assert!(advance(&unsold).contains("Unsold Vista Genomics data"));
    assert!(advance(&unsold).contains("If you have samples"));
    assert!(!advance(&unsold).contains(" Cr"));
    let offline = PlanInput::new(
        &owner,
        1,
        (&snapshot.memory, snapshot.revision),
        &model,
        false,
    )
    .generate(1)
    .unwrap();
    assert!(
        offline
            .revision
            .guidance
            .as_ref()
            .unwrap()
            .evidence_notice()
            .unwrap()
            .contains("last recorded")
    );
    model
        .active_mut()
        .unwrap()
        .exobio
        .unlisted_sales
        .push(Timestamp(5));
    assert!(!input(&owner, &snapshot, &model).is_current(&unsold));
    let uncertain = generate(&model);
    assert!(
        uncertain
            .revision
            .guidance
            .as_ref()
            .unwrap()
            .evidence_notice()
            .unwrap()
            .contains("incomplete")
    );
    model.active_mut().unwrap().exobio.clear(Timestamp(6));
    assert!(!input(&owner, &snapshot, &model).is_current(&uncertain));
    let cleared = generate(&model);
    assert!(
        cleared
            .revision
            .guidance
            .as_ref()
            .unwrap()
            .evidence_notice()
            .is_some()
    );

    assert!(advance(&cleared).contains("2 biological signals"));
    let game = model.active_mut().unwrap();
    game.exobio.cleared = None;
    game.exobio.unlisted_sales.push(Timestamp(5));
    let unlisted = generate(&model);
    assert!(advance(&unlisted).contains("2 biological signals"));
    assert!(
        unlisted
            .revision
            .guidance
            .as_ref()
            .unwrap()
            .evidence_notice()
            .is_some()
    );
    assert!(!input(&owner, &snapshot, &model).is_current(&cleared));
    let game = model.active_mut().unwrap();
    let system = game
        .exploration
        .system_mut(game.location.system_address, "Sol", Timestamp(2));
    system.fss_body_count = Some(3);
    system.fss_progress = 0.5;
    let body = system.body_mut(8, "Fixture 8");
    body.bio_signals = 0;
    body.has_scan = true;
    assert!(advance(&generate(&model)).contains("survey that is still in progress"));
    assert!(!input(&owner, &snapshot, &model).is_current(&unlisted));

    let mut provisional = Model::default();
    event(
        &mut provisional,
        1,
        "LoadGame",
        r#"{"Commander":"Fixture","Credits":1000}"#,
    );
    provisional
        .active_mut()
        .unwrap()
        .exobio
        .unsold
        .push(sample_record);
    event(&mut provisional, 7, "LoadGame", LOGIN);
    event(&mut provisional, 8, "Location", SOL);
    let game = provisional.active_mut().unwrap();
    assert!(game.objective_sample_records().is_none());
    game.location.body_id = Some(8);
    let body = game
        .exploration
        .system_mut(game.location.system_address, "Sol", Timestamp(8))
        .body_mut(8, "Fixture 8");
    body.scanned = Timestamp(9);
    body.bio_signals = 3;
    body.landable = true;
    let unknown = generate(&provisional);
    assert!(advance(&unknown).contains("3 biological signals"));
    assert!(
        unknown
            .revision
            .guidance
            .as_ref()
            .unwrap()
            .evidence_notice()
            .is_some()
    );

    let mut goal = snapshot.memory.objectives[0].draft.clone();
    goal.constraints = "No exobiology until another player joins".into();
    snapshot = save(
        &mut store,
        &owner,
        snapshot.revision,
        Command::Edit(1, goal),
    );
    let restricted = input(&owner, &snapshot, &model).generate(1).unwrap();
    assert!(advance(&restricted).starts_with("Review your saved conditions"));
    let mut goal = snapshot.memory.objectives[0].draft.clone();
    goal.description = "Exploration without exobiology".into();
    snapshot = save(
        &mut store,
        &owner,
        snapshot.revision,
        Command::Edit(1, goal),
    );
    assert!(
        input(&owner, &snapshot, &model)
            .generate(1)
            .unwrap()
            .revision
            .guidance
            .is_none()
    );
    event(
        &mut model,
        7,
        "LoadGame",
        r#"{"Commander":"Other","FID":"F2","Credits":0}"#,
    );
    assert_eq!(
        input(&owner, &snapshot, &model).generate(1),
        Err(PlanError::Unavailable)
    );
}

#[test]
fn objective_plan_uses_current_survey_and_unsold_cartographic_evidence() {
    let mut model = Model::default();
    event(&mut model, 1, "LoadGame", LOGIN);
    event(&mut model, 2, "Location", SOL);
    let game = model.active_mut().unwrap();
    let system = game
        .exploration
        .system_mut(game.location.system_address, "Sol", Timestamp(2));
    system.fss_body_count = Some(2);
    system.fss_progress = 0.5;
    let body = system.body_mut(8, "Fixture 8");
    body.scanned = Timestamp(3);
    body.has_scan = true;
    body.unsold = true;
    let fixture = Fixture::new("goal-survey");
    let owner = scope("F1", "primary");
    let mut store = Store::open(&fixture.db()).unwrap();
    for (criterion, text) in [
        (
            Criterion::ScannedSystems(50),
            "survey that is still in progress",
        ),
        (Criterion::CreditBalance(20_000), "listed as unsold"),
    ] {
        let current = store
            .update(&owner, None, Timestamp(2), |_| Ok(false))
            .unwrap();
        let mut goal = draft("Fixture goal", criterion);
        goal.description = "Exploration".into();
        let snapshot = save(
            &mut store,
            &owner,
            current.revision,
            Command::CreateActive(goal),
        );
        let plan = input(&owner, &snapshot, &model)
            .generate(snapshot.memory.active.unwrap())
            .unwrap();
        assert!(
            plan.steps
                .iter()
                .any(|step| plan.step_text(step).contains(text))
        );
    }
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
