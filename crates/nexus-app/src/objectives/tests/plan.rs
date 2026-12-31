use super::*;
use crate::objectives::store::{Snapshot, Store};
use crate::objectives::tests::{Fixture, draft, event, scope};
use crate::objectives::{Command, EvidenceKind, Step};

const LOGIN: &str = r#"{"Commander":"Fixture","FID":"F1","Credits":1000}"#;
const SOL: &str = r#"{"StarSystem":"Sol","SystemAddress":10477373803}"#;

pub(crate) fn mapping_fixture() -> (Model, Memory) {
    mapping_with_login(LOGIN)
}

fn mapping_with_login(login: &str) -> (Model, Memory) {
    let mut model = Model::default();
    event(&mut model, 1, "LoadGame", login);
    event(&mut model, 2, "Location", SOL);
    event(
        &mut model,
        3,
        "Loadout",
        r#"{"Ship":"sidewinder","ShipID":7,"Modules":[{"Slot":"Slot01_Size2","Item":"Int_DetailedSurfaceScanner_Tiny","On":true,"Health":1.0}]}"#,
    );
    for (body, name, mass, distance) in [(1, "Sol A", 1.0, 20.0), (2, "Sol B", 1.0, 40.0)] {
        event(&mut model, 3 + i64::from(body), "Scan", &serde_json::json!({
            "ScanType": "Detailed", "SystemAddress": 10477373803_u64, "StarSystem": "Sol",
            "BodyID": body, "BodyName": name, "PlanetClass": "Earthlike body",
            "MassEM": mass, "DistanceFromArrivalLS": distance, "WasMapped": false, "WasDiscovered": false
        }).to_string());
    }
    let memory = Memory {
        active: Some(1),
        objectives: vec![super::super::Objective {
            id: 1,
            draft: Draft {
                description: "exploration".into(),
                ..draft("Exploration credits", Criterion::CreditBalance(7_000_000))
            },
            author: Author::Commander,
            status: Status::Running,
            progress: None,
            history: Vec::new(),
        }],
        ..Default::default()
    };
    (model, memory)
}

#[test]
fn core_regression_01_income_request_reaches_ranked_approval() {
    use crate::assistant::{AssistantService, mission::{Context, Target}};
    let (model, _) = mapping_with_login(r#"{"Commander":"Fixture","FID":"F1","Credits":6500000000}"#);
    let text = "Make an much money as possible in this area.  I want 7 billion";
    let mut service = AssistantService::default();
    service.sync_scope(&crate::settings::AiSettings::default(), &model);
    let empty = Memory::default();
    let comparison = "What is the most profitable way to earn credits near my current system?";
    let mut fallback = false;
    service.submit_conversation(comparison.into(), Target::Ask, Context {
        model: &model, live: true, snapshot: Some((&empty, 0)), searches: None, plan: None,
    }, |_, _, _| fallback = true);
    assert!(fallback && service.objective_offer(&model, std::time::Instant::now()).is_none());
    let tools = super::super::AskMemory::new(&empty, model.active()).read_only();
    assert!(!tools.specs().any(|s| s.name == super::super::PROPOSE));
    assert!(tools.call(super::super::PROPOSE, &serde_json::json!({})).is_err());
    service.submit_conversation(text.into(), Target::Ask, Context {
        model: &model, live: true, snapshot: Some((&empty, 0)), searches: None, plan: None,
    }, |_, _, _| panic!("expected local interpretation"));
    let (offer, local) = service.objective_offer(&model, std::time::Instant::now()).unwrap();
    assert!(local && empty.active.is_none());
    assert_eq!(offer.draft.criterion, Criterion::CreditBalance(7_000_000_000));
    let fixture = Fixture::new("income-balance");
    let owner = scope("F1", "primary");
    let mut store = Store::open(&fixture.db()).unwrap();
    save(&mut store, &owner, 0, Command::CreateActive(offer.draft.clone()));
    drop(store);
    let saved = Store::open(&fixture.db()).unwrap()
        .update(&owner, None, Timestamp(6), |_| Ok(false)).unwrap();
    let planner = input(&owner, &saved, &model);
    let proposal = planner.generate(saved.memory.active.unwrap()).unwrap();
    assert_eq!(proposal.progress().unwrap().recorded.confirmed, 6_500_000_000);
    let mission = proposal.mission.as_ref().unwrap();
    assert!(mission.decision_context.as_ref().unwrap().income.is_some());
    assert!(!mission.ranked_opportunities().is_empty());
    assert!(!planner.mission_choices(&proposal).is_empty());
    assert!(!saved.memory.has_current_mission(1));
    let mut followup = AssistantService::default();
    followup.sync_scope(&crate::settings::AiSettings::default(), &model);
    for question in ["Couldn’t I make more money doing something else?", "Couldn't I make more money doing something else?",
        "Can I earn more credits instead?", "Which alternative has a better payout?"] {
        for target in [Target::Ask, Target::Objectives(saved.memory.active)] {
            let mut calls = Vec::new();
            followup.submit_conversation(question.into(), target, Context {
                model: &model, live: true, snapshot: Some((&saved.memory, 1)), searches: None, plan: Some(planner),
            }, |_, _, id| calls.push(id));
            assert_eq!(calls, [saved.memory.active], "{question}");
            assert!(followup.objective_offer(&model, std::time::Instant::now()).is_none());
        }
    }
}

#[test]
fn objective_mission_search_proposes_only_conditional_survey_with_typed_completion() {
    let (model, mut memory, searches) = crate::pages::exobio::evidence::colonia_fixture(false);
    let input = fixture_input(&memory, 1, &model, true).with_searches(&searches);
    let proposal = input.generate(1).unwrap();
    assert_eq!(proposal.state, PlanState::NeedsVerification);
    assert_eq!(proposal.steps.len(), 1);
    assert_eq!(proposal.steps[0].requires, [Fact::SurveyAccess]);
    assert_eq!(
        proposal.steps[0].completion,
        Some(Completion::SurveyBody {
            system: "Fixture System 01".into(),
            body: "Fixture System 01 A 1".into(),
        })
    );
    let mission = proposal.mission.as_ref().unwrap();
    assert!(mission.summary().contains("Fixture System 01 A 1"));
    assert!(mission.options()[0].contains("Survey candidate"));
    assert!(!fixture_input(&memory, 1, &model, true).is_current(&proposal));

    memory.objectives[0].draft.constraints = "Only land on low-gravity worlds.".into();
    let held = fixture_input(&memory, 2, &model, true).with_searches(&searches).generate(1).unwrap();
    assert!(held.steps.is_empty());
    assert!(!held.mission.unwrap().summary().contains("Fixture System 01"));


}

#[test]
fn objective_mission_maps_without_checklist_and_validates_scoped_dependencies() {
    let (mut model, memory) = mapping_fixture();
    assert!(memory.objectives[0].draft.steps.is_empty());
    let plan = fixture_input(&memory, 1, &model, true).generate(1).unwrap();
    let mission = plan.mission.as_ref().unwrap();
    assert!(mission.summary().contains("better on one"));
    assert!(mission.summary().contains("Sol A"));
    assert!(mission.options()[1].contains("Outperformed"));
    assert_eq!(plan.state, PlanState::ReadyForReview);
    assert_eq!(
        plan.steps[0].completion,
        Some(Completion::SurfaceMapped {
            system: 10477373803,
            body: 1
        })
    );
    assert_eq!(
        plan.steps[1].completion,
        Some(Completion::CartographicsSale {
            system: 10477373803,
            body: 1
        })
    );
    assert_eq!(plan.steps[1].after, [1]);
    assert_eq!(plan.steps[2].after, [2]);
    assert_eq!(
        plan.steps[2].completion,
        Some(Completion::BalanceObservedAfterSale)
    );
    assert!(!fixture_input(&memory, 1, &model, false).is_current(&plan));
    let blocked = fixture_input(&memory, 1, &model, false)
        .generate(1)
        .unwrap();
    assert!(blocked.steps.is_empty());
    assert!(
        blocked
            .mission
            .unwrap()
            .summary()
            .contains("No current journal location")
    );
    let wrong_source = scope("F1", "other-source");
    assert!(!PlanInput::new(&wrong_source, 1, (&memory, 1), &model, true).is_current(&plan));
    event(
        &mut model,
        6,
        "LoadGame",
        r#"{"Commander":"Other","FID":"F2","Credits":0}"#,
    );
    assert_eq!(
        fixture_input(&memory, 1, &model, true).generate(1),
        Err(PlanError::Unavailable)
    );
}

#[test]
fn objective_mission_compares_ties_tradeoffs_unknowns_and_rejected_candidates() {
    let (mut model, mut memory) = mapping_fixture();
    fn body(model: &mut Model) -> &mut nexus_model::exploration::Body {
        model
            .active_mut()
            .unwrap()
            .exploration
            .systems
            .get_mut(&10477373803)
            .unwrap()
            .bodies
            .get_mut(&2)
            .unwrap()
    }
    body(&mut model).distance_ls = 20.0;
    let generate =
        |model: &Model, memory: &Memory| fixture_input(memory, 1, model, true).generate(1).unwrap();
    assert!(
        generate(&model, &memory)
            .mission
            .unwrap()
            .summary()
            .contains("Tied")
    );
    body(&mut model).distance_ls = 40.0;
    body(&mut model).value.mapped += 10;
    let tradeoff = generate(&model, &memory);
    assert!(tradeoff.steps.is_empty());
    let alternatives = tradeoff.mission.unwrap();
    assert!(alternatives.summary().contains("Higher estimated value"));
    assert!(
        alternatives
            .options()
            .iter()
            .all(|option| option.contains("Universal Cartographics"))
    );
    body(&mut model).distance_ls = 0.0;
    let unknown = generate(&model, &memory).mission.unwrap();
    assert!(unknown.summary().contains("No preferred activity"));
    assert!(unknown.options()[1].contains("arrival unknown"));
    let body = body(&mut model);
    body.scanned = Timestamp(0);
    let stale = generate(&model, &memory).mission.unwrap();
    assert!(stale.options()[1].contains("earlier session"));
    assert!(stale.summary().contains("Only feasible activity"));
    memory.objectives[0].draft.constraints = "Only use my exploration ship".into();
    let restricted = generate(&model, &memory);
    assert!(restricted.steps.is_empty());
    assert!(
        restricted
            .mission
            .unwrap()
            .summary()
            .contains("saved conditions")
    );
    memory.objectives[0].draft.constraints.clear();
    event(
        &mut model,
        6,
        "Loadout",
        r#"{"Ship":"sidewinder","ShipID":7,"Modules":[{"Slot":"Slot01_Size2","Item":"Int_DetailedSurfaceScanner_Tiny","On":false,"Health":1.0}]}"#,
    );
    let rejected = generate(&model, &memory).mission.unwrap();
    assert!(rejected.options()[0].contains("Rejected"));
    assert!(rejected.options()[0].contains("no enabled Detailed Surface Scanner"));
}

fn organic(stage: &str) -> String {
    serde_json::json!({
        "ScanType": stage, "SystemAddress": 10477373803_u64, "Body": 1,
        "Genus": "$Codex_Ent_Stratum_Genus_Name;", "Species": "$Codex_Ent_Stratum_07_Name;",
        "Species_Localised": "Stratum Tectonicas"
    })
    .to_string()
}

const SAMPLE_LOCATION: &str = r#"{"StarSystem":"Sol","SystemAddress":10477373803,"Body":"Sol A","BodyID":1,"BodyType":"Planet","OnFoot":true,"StarPos":[0,0,0]}"#;

#[test]
fn objective_mission_resumes_sampling_from_a_later_session_without_coordinates() {
    let (mut model, mut memory) = mapping_fixture();
    memory.objectives[0].draft.description = "Exobiology".into();
    event(&mut model, 6, "Location", SAMPLE_LOCATION);
    event(&mut model, 7, "ScanOrganic", &organic("Log"));
    let original = fixture_input(&memory, 1, &model, true).generate(1).unwrap();
    event(&mut model, 8, "LoadGame", LOGIN);
    event(&mut model, 9, "Location", SAMPLE_LOCATION);
    let stale = fixture_input(&memory, 1, &model, true).generate(1).unwrap();
    assert!(stale.steps.is_empty());
    assert!(stale.mission.unwrap().options()[0].contains("last recorded"));
    event(&mut model, 10, "ScanOrganic", &organic("Sample"));
    let resumed = fixture_input(&memory, 1, &model, true).generate(1).unwrap();
    let sample = model.active().unwrap().exobio.current.as_ref().unwrap();
    assert!(sample.points.is_empty());
    assert_eq!(sample.observed_at, Timestamp(10));
    assert_eq!(resumed.steps[0].completion, original.steps[0].completion);
    let option = &resumed.mission.unwrap().options()[0];
    assert!(option.contains("1 of 3 samples remaining"));
    assert!(option.contains("current session"));
}

#[test]
fn objective_mission_uses_sample_chain_then_verified_local_vista_inventory() {
    let (mut model, mut memory) = mapping_fixture();
    memory.objectives[0].draft.description = "exploration and exobiology around Sol".into();
    memory.objectives[0].draft.constraints =
        "Avoid combat. Prioritize high-value biological discoveries. Sell biological data regularly.".into();
    event(&mut model, 6, "Location", SAMPLE_LOCATION);
    event(&mut model, 7, "ScanOrganic", &organic("Log"));
    let plan = fixture_input(&memory, 1, &model, true).generate(1).unwrap();
    assert!(
        plan.mission
            .as_ref()
            .unwrap()
            .summary()
            .contains("Continue Stratum Tectonicas")
    );
    assert!(matches!(
        plan.steps[0].completion,
        Some(Completion::OrganicAnalysed {
            system: 10477373803,
            body: 1,
            started: Timestamp(7),
            ..
        })
    ));
    assert_eq!(plan.steps[1].after, [1]);
    event(&mut model, 8, "ScanOrganic", &organic("Sample"));
    event(&mut model, 9, "ScanOrganic", &organic("Analyse"));
    model.active_mut().unwrap().exobio.clear(Timestamp(9));
    assert!(
        model
            .active()
            .unwrap()
            .objective_sample_records()
            .unwrap()
            .is_empty()
    );
    event(&mut model, 10, "ScanOrganic", &organic("Log"));
    event(&mut model, 11, "ScanOrganic", &organic("Sample"));
    event(&mut model, 12, "ScanOrganic", &organic("Analyse"));
    event(
        &mut model,
        13,
        "Docked",
        r#"{"StarSystem":"Sol","SystemAddress":10477373803,"StationName":"Fixture Station","StationType":"Coriolis","MarketID":42,"StationServices":["vistagenomics"]}"#,
    );
    let plan = fixture_input(&memory, 1, &model, true).generate(1).unwrap();
    assert!(
        plan.mission
            .as_ref()
            .unwrap()
            .summary()
            .contains("Vista Genomics at Fixture Station")
    );
    assert!(
        matches!(&plan.steps[0].completion, Some(Completion::ItemizedVistaSale { market: 42, samples }) if samples.len() == 1 && samples[0].analysed_at == Timestamp(12))
    );
    assert_eq!(plan.steps[1].after, [1]);
    model
        .active_mut()
        .unwrap()
        .exobio
        .unlisted_sales
        .push(Timestamp(13));
    let blocked = fixture_input(&memory, 1, &model, true).generate(1).unwrap();
    assert!(blocked.steps.is_empty());
    assert!(blocked.mission.unwrap().options()[0].contains("sample list is old, incomplete"));
    model.active_mut().unwrap().exobio.unlisted_sales.clear();
    event(&mut model, 14, "Undocked", r#"{"StationName":"Fixture Station","MarketID":42}"#);
    model.active_mut().unwrap().location.docked = true;
    let next = fixture_input(&memory, 1, &model, true).generate(1).unwrap();
    assert!(!next.steps.iter().any(|step| matches!(step.completion, Some(Completion::ItemizedVistaSale { .. }))));
}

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
    let goal = super::super::goal::exploration_fortune_fixture();
    let mut snapshot = save(&mut store, &owner, 0, Command::CreateActive(goal));
    let advance = |plan: &PlanProposal| plan.revision.guidance.as_ref().unwrap().text(plan.goal());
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
            observed_at: Timestamp(3),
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
    event(&mut model, 3, "Scan", r#"{"ScanType":"Detailed","StarSystem":"Sol","SystemAddress":10477373803,"BodyID":8,"BodyName":"Fixture 8","StarType":"K","StellarMass":1.0}"#);
    let game = model.active_mut().unwrap();
    let system = game
        .exploration
        .system_mut(game.location.system_address, "Sol", Timestamp(2));
    system.fss_body_count = Some(2);
    system.fss_progress = 0.5;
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
            plan.revision
                .guidance
                .as_ref()
                .unwrap()
                .text(plan.goal())
                .contains(text)
        );
        if let Some(mission) = plan.mission {
            assert!(mission.summary().contains("Cartographic discoveries held"), "{}", mission.summary());
            assert!(plan.steps.is_empty());
        } else {
            assert!(
                plan.steps
                    .iter()
                    .any(|step| plan.step_text(step).contains(text))
            );
        }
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
        completion: None,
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
        validate_and_order(&(0..=MAX_PREREQUISITES).map(|_| fact()).collect::<Vec<_>>(), &mut vec![]),
        Err(PlanError::ExcessiveInput)
    );
}

#[test]
fn core11_shortlists_the_whole_system_and_keeps_biology_as_a_preference() {
    let (mut model, mut memory) = mapping_fixture();
    let draft = &mut memory.objectives[0].draft;
    draft.description = "Exploration and exobiology around Sol".into();
    draft.constraints = "Prioritize high-value biology".into();
    event(&mut model, 6, "Location", r#"{"StarSystem":"Sol","SystemAddress":10477373803,"StarPos":[0,0,0]}"#);
    for id in 3..=35 {
        event(&mut model, 7 + id, "Scan", &serde_json::json!({
            "ScanType":"Detailed","StarSystem":"Sol","SystemAddress":10477373803_u64,
            "BodyID":id,"BodyName":format!("Sol {id}"),"MassEM":1.0,"DistanceFromArrivalLS":30,
            "PlanetClass": if id == 35 { "Earthlike body" } else { "Icy body" },
            "WasMapped":false,"WasDiscovered":false,"Landable": id == 34
        }).to_string());
    }
    event(&mut model, 44, "FSSBodySignals", r#"{"SystemAddress":10477373803,"BodyID":34,"BodyName":"Sol 34","Signals":[{"Type":"$SAA_SignalType_Biological;","Count":3}]}"#);
    let plan = fixture_input(&memory, 1, &model, true).generate(1).unwrap();
    let mission = plan.mission.unwrap();
    assert!(mission.summary().contains("Sol 34") && mission.summary().contains("3 recorded biological"), "{}", mission.summary());
    let context = mission.decision_context.unwrap();
    assert!(context.offers.iter().any(|o| o.id.starts_with("map/")));
    // Give the late-ID mapping candidate a dominant value/distance pair.
    let body = model.active_mut().unwrap().exploration.systems.get_mut(&10477373803).unwrap().bodies.get_mut(&35).unwrap();
    body.distance_ls = 1.0;
    body.value.mapped += 1_000_000;
    let mission = fixture_input(&memory, 1, &model, true).generate(1).unwrap().mission.unwrap();
    assert!(mission.options().iter().any(|line| line.contains("Sol 35") && line.contains("mapping value")));
    assert!(mission.options().iter().any(|line| line.contains("All bodies checked")));
    memory.objectives[0].draft.constraints.push_str(". Only land below 0.2 g.");
    assert!(fixture_input(&memory, 2, &model, true).generate(1).unwrap().mission.unwrap().decision_context.is_none());
}

#[test]
fn core11_owned_samples_cross_login_and_an_itemized_sale_starts_the_next_cycle() {
    let (mut model, mut memory) = mapping_fixture();
    memory.objectives[0].draft.description = "Exobiology".into();
    memory.objectives[0].draft.criterion = Criterion::CreditBalance(70_000_000);
    event(&mut model, 6, "ScanOrganic", &organic("Analyse"));
    event(&mut model, 7, "LoadGame", LOGIN);
    event(&mut model, 8, "Location", SOL);
    event(&mut model, 9, "Docked", r#"{"StarSystem":"Sol","SystemAddress":10477373803,"StationName":"Fixture Station","StationType":"Coriolis","MarketID":42,"StationServices":["vistagenomics"]}"#);
    let proposal = fixture_input(&memory, 1, &model, true).generate(1).unwrap();
    assert!(matches!(&proposal.steps[0].completion, Some(Completion::ItemizedVistaSale {market:42,samples}) if samples[0].analysed_at == Timestamp(6)));
    let before = memory.clone();
    event(&mut model, 10, "SellOrganicData", r#"{"MarketID":42,"BioData":[{"Species":"$Codex_Ent_Stratum_07_Name;","Value":19010800,"Bonus":0}]}"#);
    let mission = fixture_input(&memory, 1, &model, true).generate(1).unwrap().mission.unwrap();
    assert!(mission.summary().contains("Redemption recorded") && mission.summary().contains("next expedition"), "{}",mission.summary());
    assert_eq!(model.active().unwrap().exobio.sold_total, 19_010_800);
    assert_eq!(memory, before);
    assert!(!mission.options().iter().any(|line| line.contains("Listed samples 1")));
}
