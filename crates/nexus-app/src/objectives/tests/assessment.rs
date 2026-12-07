use super::*;
use crate::objectives::assessment::{
    Assessment, AssessmentEvidence, AssessmentResult, Selection, assess,
};

const LOGIN: &str = r#"{"Commander":"Test","FID":"F1"}"#;
const SOL: &str = r#"{"StarSystem":"Sol","SystemAddress":10477373803}"#;

#[test]
fn objective_location_stays_verified_during_planetary_relocation() {
    use nexus_journal::companion::{Companion, Status, flags};
    let mut model = Model::default();
    event(&mut model, 1, "LoadGame", LOGIN);
    event(&mut model, 2, "Location", SOL);
    event(&mut model, 3, "Liftoff", r#"{"Body":"Sol 1","BodyID":1}"#);
    event(&mut model, 4, "StartJump", r#"{"JumpType":"Supercruise"}"#);
    model.apply_companion(
        &Companion::Status(std::sync::Arc::new(Status {
            timestamp: Timestamp(4),
            flags: flags::FSD_JUMP | flags::IN_MAIN_SHIP,
            ..Default::default()
        })),
        true,
        &mut Alerts::disabled(),
    );
    for (at, name, line) in [
        (5, "SupercruiseEntry", SOL),
        (6, "SupercruiseExit", SOL),
        (7, "Touchdown", r#"{"Body":"Sol 1","BodyID":1}"#),
    ] {
        event(&mut model, at, name, line);
        assert!(AssessmentEvidence::capture(&model, true).verified_arrival());
    }
    event(&mut model, 8, "StartJump", r#"{"JumpType":"Hyperspace"}"#);
    assert!(!AssessmentEvidence::capture(&model, true).verified_arrival());
    event(&mut model, 9, "FSDJump", r#"{"StarSystem":"Fixture","SystemAddress":2}"#);
    assert!(AssessmentEvidence::capture(&model, true).verified_arrival());
    event(&mut model, 10, "SupercruiseExit", SOL);
    assert!(!AssessmentEvidence::capture(&model, true).verified_arrival());
}

fn selected<'a>(
    snapshot: &'a store::Snapshot,
    id: Id,
    model: &Model,
    live: bool,
) -> Assessment<'a> {
    let AssessmentResult::Assessed(assessment) = assess(
        Some((&snapshot.memory, snapshot.revision)),
        Selection::Selected(id),
        AssessmentEvidence::capture(model, live),
    ) else {
        panic!("expected an assessment for objective {id}");
    };
    assessment
}

#[test]
fn objective_assessment_uses_all_five_criteria_and_uncounted_estimates() {
    let fixture = Fixture::new("assessment-criteria");
    let mut store = Store::open(&fixture.db()).unwrap();
    let owner = scope("F1", "primary");
    let mut model = Model::default();
    event(&mut model, 1, "LoadGame", LOGIN);
    let mut snapshot = store
        .update(&owner, None, Timestamp(1), |_| Ok(false))
        .unwrap();
    for (title, criterion) in [
        ("Balance", Criterion::CreditBalance(1000)),
        ("Surveys", Criterion::ScannedSystems(2)),
        ("Sales", Criterion::ExobiologyEarnings(500)),
        ("Travel", Criterion::Destination("SOL".into())),
        ("Practice", Criterion::Manual(5)),
    ] {
        snapshot = store
            .update(
                &owner,
                Some((snapshot.revision, Command::Create(draft(title, criterion)))),
                Timestamp(2),
                |_| Ok(false),
            )
            .unwrap();
    }
    assert!(matches!(
        assess(
            None,
            Selection::Active,
            AssessmentEvidence::capture(&model, true)
        ),
        AssessmentResult::Unavailable
    ));
    assert!(matches!(
        assess(
            Some((&snapshot.memory, snapshot.revision)),
            Selection::Selected(1),
            AssessmentEvidence::capture(&Model::default(), true)
        ),
        AssessmentResult::Unavailable
    ));
    assert!(matches!(
        assess(
            Some((&snapshot.memory, snapshot.revision)),
            Selection::Active,
            AssessmentEvidence::capture(&model, true)
        ),
        AssessmentResult::NoActive
    ));
    assert!(selected(&snapshot, 1, &model, true).progress.is_none());
    assert_eq!(
        selected(&snapshot, 2, &model, true)
            .progress
            .unwrap()
            .recorded
            .confirmed,
        0
    );
    let sales = selected(&snapshot, 3, &model, true)
        .progress
        .unwrap()
        .recorded;
    assert_eq!((sales.confirmed, sales.observed_at), (0, None));
    assert!(selected(&snapshot, 4, &model, true).progress.is_none());
    assert!(
        selected(&snapshot, 5, &model, true)
            .next_text()
            .contains("Record your total")
    );

    event(
        &mut model,
        3,
        "LoadGame",
        r#"{"Commander":"Test","FID":"F1","Credits":0}"#,
    );
    event(&mut model, 4, "Location", SOL);
    event(
        &mut model,
        5,
        "FSSAllBodiesFound",
        r#"{"SystemName":"Sol","SystemAddress":10477373803,"Count":1}"#,
    );
    event(
        &mut model,
        6,
        "ScanOrganic",
        r#"{"ScanType":"Analyse","SystemAddress":10477373803,"Body":2,"Species":"$Codex_Ent_Stratum_07_Name;","Variant":"$Codex_Ent_Stratum_07_A_Name;"}"#,
    );
    let credit = selected(&snapshot, 1, &model, true);
    assert_eq!(credit.progress.as_ref().unwrap().recorded.confirmed, 0);
    assert!(
        credit
            .progress_text()
            .contains("Confirmed shortfall · 1,000 Cr")
    );
    let offline = selected(&snapshot, 1, &model, false);
    assert!(offline.balance_freshness_text().is_some());
    assert!(
        offline
            .next_text()
            .contains("log back into Elite Dangerous")
    );
    assert!(
        selected(&snapshot, 2, &model, true)
            .progress_text()
            .contains("1 system remaining")
    );
    let unsold = selected(&snapshot, 3, &model, true);
    assert!(
        unsold
            .progress
            .as_ref()
            .unwrap()
            .recorded
            .estimate
            .is_some_and(|estimate| estimate > 500)
    );
    assert!(unsold.estimate_text().unwrap().contains("excluded"));
    assert!(unsold.progress_text().contains("500 Cr remaining"));
    assert!(
        selected(&snapshot, 4, &model, true)
            .next_text()
            .contains("target is met")
    );

    event(
        &mut model,
        7,
        "SellOrganicData",
        r#"{"MarketID":1,"BioData":[{"Species":"$Codex_Ent_Stratum_07_Name;","Value":500}]}"#,
    );
    let sales = selected(&snapshot, 3, &model, true);
    assert_eq!(sales.progress.as_ref().unwrap().recorded.confirmed, 500);
    assert!(sales.next_text().contains("target is met"));
    assert_eq!(sales.revision, snapshot.revision);
    assert!(
        snapshot
            .memory
            .objectives
            .iter()
            .all(|objective| objective.progress.is_none())
    );

    event(&mut model, 8, "LoadGame", LOGIN);
    assert_eq!(
        selected(&snapshot, 4, &model, true).progress_text(),
        Objective::ARRIVAL_UNAVAILABLE
    );
    event(
        &mut model,
        9,
        "Location",
        r#"{"StarSystem":"Achenar","SystemAddress":1}"#,
    );
    assert!(
        selected(&snapshot, 4, &model, true)
            .progress_text()
            .contains("arrival was elsewhere")
    );

    event(
        &mut model,
        10,
        "LoadGame",
        r#"{"Commander":"Test","FID":"F1","Credits":0}"#,
    );
    let repeated = selected(&snapshot, 1, &model, true);
    assert!(
        repeated
            .progress_text()
            .starts_with("Last game-confirmed balance")
    );
    assert_eq!(
        repeated.progress.unwrap().recorded.observed_at,
        Some(Timestamp(10))
    );
}

#[test]
fn objective_assessment_preserves_saved_revision_and_manual_checklist_flags() {
    let fixture = Fixture::new("assessment-revisions");
    let owner = scope("F1", "primary");
    let mut store = Store::open(&fixture.db()).unwrap();
    let mut model = Model::default();
    event(&mut model, 1, "LoadGame", LOGIN);
    let mut goal = draft("Practice", Criterion::Manual(5));
    goal.constraints = "Training ship only\nKeep a reserve".into();
    goal.steps = vec![
        Step {
            text: "Check systems".into(),
            milestone: false,
            done: true,
        },
        Step {
            text: "Run through drills".into(),
            milestone: true,
            done: false,
        },
    ];
    let save = |store: &mut Store, revision, command| {
        store
            .update(&owner, Some((revision, command)), Timestamp(2), |_| {
                Ok(false)
            })
            .unwrap()
    };
    let mut snapshot = save(&mut store, 0, Command::Create(goal.clone()));
    let id = snapshot.memory.objectives[0].id;
    snapshot = save(&mut store, snapshot.revision, Command::Select(id));
    assert!(
        selected(&snapshot, id, &model, false)
            .next_text()
            .starts_with("Record your total")
    );
    snapshot = save(&mut store, snapshot.revision, Command::Report(id, 0));
    let assessment = selected(&snapshot, id, &model, false);
    assert!(
        assessment
            .progress_text()
            .contains("Commander-reported total · 0 of 5 completed")
    );
    assert_eq!(assessment.objective.draft.constraints, goal.constraints);
    assert_eq!(
        assessment.checklist_summary().unwrap(),
        "Checklist · 1 of 2 marked done by you."
    );
    assert!(assessment.next_text().ends_with("Run through drills"));

    goal.steps[1].done = true;
    snapshot = save(
        &mut store,
        snapshot.revision,
        Command::Edit(id, goal.clone()),
    );
    assert!(
        selected(&snapshot, id, &model, false)
            .next_text()
            .starts_with("Record your total")
    );
    snapshot = save(&mut store, snapshot.revision, Command::Report(id, 7));
    let assessment = selected(&snapshot, id, &model, false);
    assert!(assessment.progress_text().contains("7 of 5 completed"));
    assert!(assessment.next_text().contains("target is met"));
    assert_eq!(assessment.objective.status, Status::Running);

    goal.title = "Edited practice".into();
    goal.criterion = Criterion::Manual(10);
    let old_revision = snapshot.revision;
    let edited_revision = save(&mut store, old_revision, Command::Edit(id, goal)).revision;
    drop(store);
    let mut store = Store::open(&fixture.db()).unwrap();
    snapshot = store
        .update(&owner, None, Timestamp(3), |_| Ok(false))
        .unwrap();
    let assessment = selected(&snapshot, id, &model, false);
    assert_eq!(
        (
            assessment.objective.id,
            assessment.objective.draft.title.as_str()
        ),
        (id, "Edited practice")
    );
    assert_eq!(assessment.revision, edited_revision);
    assert!(edited_revision > old_revision && assessment.progress.is_none());

    snapshot = save(&mut store, snapshot.revision, Command::Report(id, 2));
    snapshot = save(
        &mut store,
        snapshot.revision,
        Command::SetStatus(id, Status::Paused),
    );
    let paused = selected(&snapshot, id, &model, true);
    assert!(paused.progress_text().starts_with("Last recorded"));
    assert!(paused.next_text().starts_with("Resume"));
    assert_eq!(snapshot.memory.active, None);
    snapshot = save(
        &mut store,
        snapshot.revision,
        Command::SetStatus(id, Status::Completed),
    );
    let completed = selected(&snapshot, id, &model, true);
    assert!(completed.progress_text().contains("2 of 10 completed"));
    assert_eq!(completed.next_text(), "This objective is marked completed.");
    snapshot = save(&mut store, snapshot.revision, Command::Delete(id));
    assert!(matches!(
        assess(
            Some((&snapshot.memory, snapshot.revision)),
            Selection::Selected(id),
            AssessmentEvidence::capture(&model, true)
        ),
        AssessmentResult::MissingObjective
    ));
}

#[test]
fn balance_estimate_never_replaces_confirmed_progress_or_frozen_evidence() {
    let mut model = Model::default();
    event(&mut model, 1, "LoadGame", LOGIN);
    let mut memory = Memory::default();
    memory
        .apply(
            Command::Create(draft(
                "Exploration fund",
                Criterion::CreditBalance(7_000_000_000),
            )),
            Timestamp(1),
        )
        .unwrap();
    let id = memory.objectives[0].id;
    fn balance_assessment<'a>(memory: &'a Memory, model: &Model, live: bool) -> Assessment<'a> {
        let AssessmentResult::Assessed(result) = assess(
            Some((memory, 1)),
            Selection::Selected(memory.objectives[0].id),
            AssessmentEvidence::capture(model, live),
        ) else {
            panic!("expected verified assessment");
        };
        result
    }

    event(
        &mut model,
        2,
        "MarketSell",
        r#"{"Type":"water","Count":1,"SellPrice":100,"TotalSale":100}"#,
    );
    assert!(
        balance_assessment(&memory, &model, true).balance.is_none(),
        "a transaction alone lacks a confirmed baseline"
    );

    event(
        &mut model,
        3,
        "LoadGame",
        r#"{"Commander":"Test","FID":"F1","Credits":5983929424}"#,
    );
    memory.observe(Timestamp(3), model.active().unwrap());
    event(
        &mut model,
        4,
        "LoadGame",
        r#"{"Commander":"Test","FID":"F1","Credits":5983929424}"#,
    );
    assert!(!memory.observe(Timestamp(4), model.active().unwrap()));
    let saved = memory.objective(id).unwrap();
    assert_eq!(
        saved.history.len(),
        2,
        "equal balance refresh should not add a history entry"
    );
    let equal = balance_assessment(&memory, &model, true);
    assert_eq!(
        equal.progress.as_ref().unwrap().recorded.observed_at,
        Some(Timestamp(4))
    );
    assert!(equal.tracked_balance_text().is_none());
    assert!(equal.balance_freshness_text().is_none());

    event(
        &mut model,
        5,
        "MarketSell",
        r#"{"Type":"water","Count":1,"SellPrice":109774341,"TotalSale":109774341}"#,
    );
    assert!(!memory.observe(Timestamp(5), model.active().unwrap()));
    let offline = balance_assessment(&memory, &model, false);
    assert!(offline.progress_text().contains("1,016,070,576 Cr"));
    let tracked = offline.tracked_balance_text().unwrap();
    for value in ["6,093,703,765 Cr", "109,774,341 Cr above", "906,296,235 Cr"] {
        assert!(tracked.contains(value), "{tracked}");
    }
    assert!(offline.balance_freshness_text().is_some());
    assert_eq!(offline.balance.unwrap().tracked.unwrap().1, Timestamp(5));
    assert_eq!(offline.progress.unwrap().recorded.confirmed, 5_983_929_424);

    event(
        &mut model,
        6,
        "MarketBuy",
        r#"{"Type":"water","Count":1,"BuyPrice":109774341,"TotalCost":109774341}"#,
    );
    assert!(
        balance_assessment(&memory, &model, true)
            .tracked_balance_text()
            .unwrap()
            .contains("same as the game-confirmed balance")
    );
    event(
        &mut model,
        7,
        "MarketSell",
        r#"{"Type":"water","Count":1,"SellPrice":2000000000,"TotalSale":2000000000}"#,
    );
    let above_target = balance_assessment(&memory, &model, true);
    assert!(
        above_target
            .tracked_balance_text()
            .unwrap()
            .contains("Estimated remaining · 0 Cr")
    );
    assert!(
        above_target
            .next_text()
            .contains("log back into Elite Dangerous")
    );
    assert_eq!(above_target.objective.status, Status::Running);

    for status in [Status::Paused, Status::Completed] {
        memory
            .apply(Command::SetStatus(id, status), Timestamp(7))
            .unwrap();
        event(
            &mut model,
            8,
            "LoadGame",
            r#"{"Commander":"Test","FID":"F1","Credits":9000000000}"#,
        );
        assert!(!memory.observe(Timestamp(8), model.active().unwrap()));
        let frozen = balance_assessment(&memory, &model, true);
        assert!(frozen.tracked_balance_text().is_none());
        assert!(
            frozen
                .progress_text()
                .starts_with("Saved game-confirmed balance")
        );
        assert_eq!(
            frozen.progress.unwrap().recorded.observed_at,
            Some(Timestamp(3))
        );
    }
}
