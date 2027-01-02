use super::*;
use crate::objectives::{Author, Memory, Objective, Status};
use crate::untouched::Footfall;
use nexus_spansh::records::Landmark;
use nexus_spansh::routes::riches::{ScanBody, ScanRoute, ScanSystem};

fn journal(model: &mut Model, line: &str) {
    use nexus_journal::{Event, EventCtx, raw::scan_line};
    let (ts, name) = scan_line(line).unwrap();
    model.apply(
        &EventCtx {
            ts,
            name,
            line,
            live: false,
        },
        &Event::parse(name, line).unwrap(),
        &mut nexus_model::Alerts::disabled(),
    );
}

fn colonia_model() -> Model {
    let mut model = Model::default();
    journal(
        &mut model,
        r#"{"timestamp":"2026-01-02T10:00:00Z","event":"LoadGame","FID":"F1","Commander":"Fixture","Credits":6096700000}"#,
    );
    journal(
        &mut model,
        r#"{"timestamp":"2026-01-02T10:01:00Z","event":"Location","StarSystem":"Colonia","SystemAddress":12345,"StarPos":[0,0,0]}"#,
    );
    model
}

fn example_tour() -> Tour {
    let systems = (1..=25)
        .map(|system| ScanSystem {
            name: format!("Fixture System {system:02}"),
            x: Some(f64::from(system)),
            y: Some(0.0),
            z: Some(0.0),
            bodies: (1..=if system == 25 { 2 } else { 3 })
                .map(|body| {
                    let value = if (system, body) == (1, 1) {
                        40_000_000
                    } else {
                        24_250_000
                    };
                    ScanBody {
                        name: format!("Fixture System {system:02} A {body}"),
                        landmark_value: value,
                        landmarks: vec![Landmark {
                            subtype: if (system, body) == (1, 1) { "Stratum Tectonicas" } else { "Bacterium Aurasus" }.into(),
                            value,
                            ..Default::default()
                        }],
                        ..Default::default()
                    }
                })
                .collect(),
            ..Default::default()
        })
        .collect();
    Tour {
        route: ScanRoute { systems },
        web_url: String::new(),
        radius: 50,
        widened_from: None,
    }
}

fn bonus_candidate() -> Candidate {
    Candidate {
        body_id: None,
        address: None,
        system: "Fixture Bonus System".into(),
        system_pos: Some([10.0, 0.0, 0.0]),
        body: "Fixture Bonus System B 2".into(),
        distance_ly: 10.0,
        distance_ls: Some(120.0),
        atmosphere: String::new(),
        temperature_k: None,
        gravity_g: Some(0.2),
        bio_signals: 1,
        evidence: Evidence::NoTrace,
        chance: 0.85,
        footfall: Footfall::NoReport,
        population_known: false,
        value_base: 19_000_000,
        value_first_logged: 95_000_000,
        last_data: None,
    }
}

pub(crate) fn colonia_fixture(include_bonus: bool) -> (Model, Memory, SearchEvidence) {
    let model = colonia_model();
    let mut ui = ExobioUi::default();
    ui.update_search_evidence(&model, AssessmentEvidence::capture(&model, true));
    let request = ui.search_context.unwrap();
    let tour = example_tour();
    assert_eq!(
        (
            tour.route.systems.len(),
            tour.route.body_count(),
            tour.route.total_value()
        ),
        (25, 74, 1_810_250_000)
    );
    let evidence = SearchEvidence {
        known: Some(recorded(&request, &tour, 50, 20.0, 25, 5_000_000)),
        bonus: include_bonus.then(|| {
            predicted(
                &request,
                "Fixture Predicted Species",
                250,
                Filters::default(),
                &[bonus_candidate()],
            )
        }),
        ..Default::default()
    };
    let mut draft = crate::objectives::goal::exploration_fortune_fixture();
    draft.constraints.push_str("; within 50 ly of Colonia");
    let mut memory = Memory::default();
    memory.active = Some(1);
    memory.objectives.push(Objective {
        id: 1,
        draft,
        author: Author::Commander,
        status: Status::Running,
        progress: None,
        history: Vec::new(),
    });
    (model, memory, evidence)
}

pub(crate) fn colonia_income_searches(model: &Model, exclude: Option<&str>) -> Vec<Search> {
    let mut ui = ExobioUi::default();
    ui.update_search_evidence(model, AssessmentEvidence::capture(model, true));
    let request = ui.search_context.unwrap();
    let [x, y, z] = request.position.unwrap();
    let mut biology = recorded(&request, &example_tour(), 50, 20.0, 25, 5_000_000);
    let expedition = &mut biology.leads[0];
    expedition.species_names = [
        "Tussock Virgam", "Fungoida Gelata", "Osseus Discus", "Frutexa Sponsae",
        "Bacterium Tela", "Cactoida Vermis", "Clypeus Lacrimam", "Concha Renibus",
    ].into_iter().map(str::to_owned).collect();
    expedition.species = expedition.species_names.join(", ");
    expedition.base = 67_709_100;
    biology.leads.retain(|lead| Some(lead.system.as_str()) != exclude);
    let tour = Tour {
        route: ScanRoute { systems: vec![ScanSystem {
            name: "Colonia mapping fixture".into(),
            x: Some(x + 6.0), y: Some(y), z: Some(z),
            bodies: vec![ScanBody {
                name: "Colonia mapping fixture A 1".into(),
                estimated_mapping_value: 650_000, ..Default::default()
            }],
            ..Default::default()
        }]},
        web_url: String::new(), radius: 50, widened_from: None,
    };
    vec![mapping(&request, &tour), biology]
}

#[test]
fn objective_mission_search_evidence_survives_jump_and_retires_on_scope_session_and_expiry() {
    let mut model = colonia_model();
    let mut ui = ExobioUi::default();
    ui.update_search_evidence(&model, AssessmentEvidence::capture(&model, true));
    let request = ui.search_context.clone().unwrap();
    let now = request.started;
    let tour = example_tour();
    let mut searches = SearchEvidence {
        known: Some(recorded(&request, &tour, 50, 20.0, 25, 5_000_000)),
        ..Default::default()
    };
    let count = |searches: &SearchEvidence, model: &Model, live, time| {
        let scope = Scope::capture(model, AssessmentEvidence::capture(model, live));
        searches
            .searches(scope.as_ref(), model.active().unwrap(), time)
            .count()
    };
    assert_eq!(count(&searches, &model, true, now), 1);
    assert_eq!(count(&searches, &model, false, now), 0);
    assert_eq!(count(&searches, &model, true, now + MAX_AGE), 0);

    journal(
        &mut model,
        r#"{"timestamp":"2026-01-02T10:02:00Z","event":"FSDJump","StarSystem":"Elsewhere","SystemAddress":12346,"StarPos":[1,0,0]}"#,
    );
    assert_eq!(count(&searches, &model, true, now), 1);
    journal(
        &mut model,
        r#"{"timestamp":"2026-01-02T10:03:00Z","event":"FSDJump","StarSystem":"Colonia","SystemAddress":12345,"StarPos":[0,0,0]}"#,
    );
    model.set_source_generation(model.source_generation() + 1);
    assert_eq!(count(&searches, &model, true, now), 0);
    model = colonia_model();
    journal(
        &mut model,
        r#"{"timestamp":"2026-01-02T11:00:00Z","event":"LoadGame","FID":"F1","Commander":"Fixture","Credits":6096700000}"#,
    );
    assert_eq!(count(&searches, &model, true, now), 0);

    model = colonia_model();
    ui.known.request = Some(request.clone());
    ui.known.searched = Some(("Colonia".into(), 20.0, 50, 25, 5_000_000));
    ui.known.job.last = Some(Ok(tour));
    ui.search_evidence.known = searches.known.take();
    journal(
        &mut model,
        r#"{"timestamp":"2026-01-02T11:01:00Z","event":"LoadGame","FID":"F2","Commander":"Other","Credits":0}"#,
    );
    ui.update_search_evidence(&model, AssessmentEvidence::capture(&model, true));
    assert!(
        ui.known.request.is_none()
            && ui.known.job.last.is_none()
            && ui.search_evidence.known.is_none()
    );
}

#[test]
fn objective_mission_search_evidence_preserves_filters_uncertainty_and_bounds() {
    let model = colonia_model();
    let mut ui = ExobioUi::default();
    ui.update_search_evidence(&model, AssessmentEvidence::capture(&model, true));
    let request = ui.search_context.clone().unwrap();
    let valid = bonus_candidate();
    let missing_gravity = Candidate {
        gravity_g: None,
        ..valid.clone()
    };
    let too_far = Candidate {
        system_pos: Some([800.0, 0.0, 0.0]),
        ..valid.clone()
    };
    let invalid_score = Candidate {
        chance: f32::NAN,
        ..valid.clone()
    };
    let filters = Filters {
        max_g: 0.5,
        min_chance: 0.8,
        ..Default::default()
    };
    let mut candidates = vec![valid.clone(), missing_gravity, too_far, invalid_score];
    candidates.extend(std::iter::repeat_n(valid, MAX_LEADS));
    let bonus = predicted(&request, "Predicted", 250, filters, &candidates);
    assert_eq!(bonus.leads.len(), MAX_LEADS - 3);
    assert!(bonus.limited);
    assert!(bonus.leads[0].detail.contains("eligibility unknown"));
    assert_eq!(bonus.leads[0].conditional, Some(95_000_000));
    assert!(bonus.provenance().contains("Species score at least 80%"));

    ui.bonus_request = Some(request);
    ui.searched = Some(("Predicted", 250, [0.0, 0.0, 0.0]));
    ui.job.last = Some(Ok((candidates, Default::default())));
    ui.search_evidence.bonus = Some(bonus);
    ui.filters.no_record = false;
    ui.refresh_search_evidence(Instant::now());
    assert!(ui.search_evidence.bonus.as_ref().unwrap().leads.is_empty());
    ui.retire_commander_results();
    assert!(ui.search_evidence.bonus.is_none() && ui.job.last.is_none());
}

#[test]
fn objective_mission_search_refuses_automatically_widened_results() {
    let (model, memory, mut searches) = colonia_fixture(false);
    searches.known.as_mut().unwrap().radius = 100;
    let proposal = crate::objectives::plan::fixture_input(&memory, 1, &model, true)
        .with_searches(&searches)
        .generate(1)
        .unwrap();
    assert!(proposal.steps.is_empty());
    assert!(
        proposal
            .mission
            .unwrap()
            .summary()
            .contains("requested range")
    );
}

#[test]
fn core09a_regional_leads_require_confirmed_geometry_and_skip_collected_species() {
    use crate::objectives::plan::fixture_input;
    let (mut model, mut memory, searches) = colonia_fixture(false);
    let options = |model: &Model, memory: &Memory| {
        let proposal = fixture_input(memory, 1, model, true)
            .with_searches(&searches).generate(1).unwrap();
        let mission = proposal.mission.unwrap();
        (mission.summary(), mission.options().join("\n"))
    };
    journal(&mut model, r#"{"timestamp":"2026-01-02T10:02:00Z","event":"FSDJump","StarSystem":"Nearby","SystemAddress":12346,"StarPos":[2,0,0]}"#);
    assert!(options(&model, &memory).1.contains("current system"));
    {
        let game = model.active_mut().unwrap();
        game.exploration.system_mut(12347, "Fixture System 01", Timestamp(4))
            .body_mut(1, "Fixture System 01 A 1");
        game.exobio.latest_analysis.insert((12347, 1, "Stratum Tectonicas".into(), None), Timestamp(4));
    }
    let after_collection = options(&model, &memory).1;
    assert!(!after_collection.contains("Fixture System 01 A 1"));
    assert!(after_collection.contains("estimated base for species still listed"));
    journal(&mut model, r#"{"timestamp":"2026-01-02T10:03:00Z","event":"ScanOrganic","ScanType":"Log","SystemAddress":12346,"Body":8,"Species":"$Fixture;","Species_Localised":"Active specimen","Genus":"$Fixture;"}"#);
    model.active_mut().unwrap().location.body_id = Some(8);
    let plan = fixture_input(&memory, 1, &model, true).with_searches(&searches).generate(1).unwrap();
    assert!(plan.mission.unwrap().action_lines().any(|line| line.contains("1/3 recorded")));
    model.active_mut().unwrap().exobio.current = None;
    memory.objectives[0].draft.constraints.clear();
    let (summary, candidates) = options(&model, &memory);
    assert!(summary.contains("Confirm the area"));
    assert!(!candidates.contains("Survey candidate"));
    memory.objectives[0].draft.description = "Earn credits through exobiology in Colonia".into();
    let (_, candidates) = options(&model, &memory);
    assert!(!candidates.contains("Survey candidate"));
    memory.objectives[0].draft.description = "Earn credits through exobiology near Colonia".into();
    memory.objectives[0].draft.constraints = "within 50 ly of Colonia".into();
    model.active_mut().unwrap().exploration.systems.get_mut(&12345).unwrap().star_pos = None;
    assert!(options(&model, &memory).0.contains("verified coordinates"));
}

#[test]
fn core09a_automatic_search_is_deduplicated_and_cooled_down() {
    let now = Instant::now();
    let previous = Some((now, Timestamp(1)));
    assert!(opportunity_due(None, now, Timestamp(1)));
    assert!(!opportunity_due(previous, now + MAX_AGE, Timestamp(1)));
    assert!(!opportunity_due(previous, now + Duration::from_secs(299), Timestamp(2)));
    assert!(opportunity_due(previous, now + Duration::from_secs(300), Timestamp(2)));
}

#[test]
fn core09a_discovery_uses_planner_local_and_cache_eligibility() {
    use crate::objectives::plan::{mapping_fixture, opportunity_needed};
    let (mut model, mut memory, mut searches) = colonia_fixture(false);
    assert!(!opportunity_needed(&model, (&memory, 1), &searches));
    searches.known.as_mut().unwrap().leads.retain(|lead| lead.body == "Fixture System 01 A 1");
    memory.objectives[0].draft.constraints = "within 1 ly of Colonia".into();
    searches.known.as_mut().unwrap().leads[0].position = Some([2.0_f64.to_bits(), 0, 0]);
    assert!(opportunity_needed(&model, (&memory, 2), &searches));
    searches.known.as_mut().unwrap().leads[0].position = Some([1.0_f64.to_bits(), 0, 0]);
    let game = model.active_mut().unwrap();
    game.exploration.system_mut(12347, "Fixture System 01", Timestamp(4))
        .body_mut(1, "Fixture System 01 A 1");
    game.exobio.latest_analysis.insert((12347, 1, "Stratum Tectonicas".into(), None), Timestamp(4));
    assert!(opportunity_needed(&model, (&memory, 2), &searches));

    let (mut model, mut memory) = mapping_fixture();
    memory.objectives[0].draft.description = "exploration and exobiology".into();
    let empty = SearchEvidence::default();
    assert!(!opportunity_needed(&model, (&memory, 1), &empty));
    model.active_mut().unwrap().location.on_foot = true;
    assert!(opportunity_needed(&model, (&memory, 1), &empty));
}

#[test]
fn core09a_survey_ranks_remaining_value_and_keeps_unknown_incomparable() {
    let (mut model, memory, mut searches) = colonia_fixture(false);
    let leads = &mut searches.known.as_mut().unwrap().leads;
    leads.truncate(3);
    leads[0].species_names.push("Bacterium Aurasus".into());
    leads[1].species_names = vec!["Stratum Tectonicas".into()];
    leads[2].species_names = vec!["Unpriced fixture species".into()];
    let game = model.active_mut().unwrap();
    game.exploration.system_mut(12347, "Fixture System 01", Timestamp(4))
        .body_mut(1, "Fixture System 01 A 1");
    game.exobio.latest_analysis.insert((12347, 1, "Stratum Tectonicas".into(), None), Timestamp(4));
    let mission = crate::objectives::plan::fixture_input(&memory, 1, &model, true)
        .with_searches(&searches).generate(1).unwrap().mission.unwrap();
    let options = mission.options().join("\n");
    assert!(!options.contains("Fixture System 01 A 1"), "{options}");
    assert!(options.contains("Fixture System 01 A 2"), "{options}");
    assert!(options.contains("Fixture System 01 A 3") && options.contains("remaining collectible value unknown"), "{options}");
}

#[test]
fn regional_income_maps_only_verified_in_range_provider_candidates_into_missions() {
    use crate::objectives::{goal::interpret, plan::fixture_input};
    let (mut model, mut memory, _) = colonia_fixture(false);
    journal(&mut model, r#"{"timestamp":"2026-01-02T10:02:00Z","event":"Loadout","Ship":"sidewinder","ShipID":7,"MaxJumpRange":8.0,"Modules":[{"Slot":"Slot01_Size2","Item":"Int_DetailedSurfaceScanner_Tiny","On":true,"Health":1.0}]}"#);
    journal(&mut model, r#"{"timestamp":"2026-01-02T10:02:05Z","event":"FSDJump","SystemAddress":12345,"StarSystem":"Colonia","StarPos":[0,0,0],"FuelUsed":2.0,"JumpDist":7.0}"#);
    journal(&mut model, r#"{"timestamp":"2026-01-02T10:02:08Z","event":"RefuelPartial","Amount":4.0,"Cost":200}"#);
    let fuel = crate::objectives::valuation::Fuel::capture(model.active().unwrap()).unwrap();
    memory.objectives[0].draft = interpret("Maximize income within 10 ly. Only exploration.").unwrap();
    let mut ui = ExobioUi::default();
    ui.update_search_evidence(&model, AssessmentEvidence::capture(&model, true));
    let request = ui.search_context.unwrap();
    let [x, y, z] = request.position.unwrap();
    let make_system = |name: &str, ly, value| ScanSystem {
        name: name.into(), x: Some(x + ly), y: Some(y), z: Some(z),
        bodies: vec![ScanBody {
            name: format!("{name} A 1"), estimated_mapping_value: value, ..Default::default()
        }], ..Default::default()
    };
    let tour = Tour {
        route: ScanRoute { systems: vec![make_system("Nearby", 7.0, 650_000), make_system("Closer", 4.0, 630_000), make_system("Distant", 11.0, 900_000)] },
        web_url: String::new(), radius: 10, widened_from: None,
    };
    let cartography = mapping(&request, &tour);
    assert_eq!(cartography.kind, Kind::Cartography);
    assert_eq!(cartography.leads.len(), 2);
    let target = cartography.leads.iter().find(|lead| lead.system == "Nearby").unwrap();
    let scenario = crate::objectives::valuation::survey(target,Kind::Cartography,Some(8.),None).unwrap();
    let budget = scenario.budget(Some(650_000), Some(fuel), None).unwrap();
    assert_eq!(scenario.total, [14, 39]);
    assert_eq!(budget.fuel, [200, 400]);
    assert_eq!(budget.net, [649_600, 649_800]);
    assert_eq!(budget.hourly, [649_600*60/39, 649_800*60/14]);
    assert!(scenario.budget(Some(650_000),None,None).is_none());
    let mut evidence = SearchEvidence::default();
    let gameplay = AssessmentEvidence::capture(&model, true);
    use crate::objectives::assessment::{AssessmentResult, Selection, assess};
    let AssessmentResult::Assessed(assessment) = assess(Some((&memory, 1)), Selection::Active, gameplay) else {
        panic!("active fixture objective");
    };
    let key = crate::objectives::executive::DecisionContext::income(&assessment, gameplay).unwrap();
    evidence.set_regional(Some((key, vec![cartography])));
    let input = fixture_input(&memory, 1, &model, true).with_searches(&evidence);
    let proposal = input.generate(1).unwrap();
    let choices = input.mission_choices(&proposal);
    assert_eq!(choices.len(), 2);
    assert_eq!(proposal.mission.as_ref().unwrap().net_hourly(&choices[1].opportunity_id()),Some(budget.hourly));
    assert!(choices[0].destination().contains("Closer"), "{choices:?}");
    assert!(choices.iter().all(|choice|choice.preview_steps().any(|line|line.contains("net after fuel"))));
    assert!(choices.iter().any(|choice| {
        let line = format!("{choice:?}");
        line.contains("Nearby A 1") && line.contains("Survey") && line.contains("650,000 Cr")
    }));
    assert!(!choices.iter().any(|choice| format!("{choice:?}").contains("Distant")));

    memory.objectives[0].draft = interpret("Maximize income within 5 ly. Only exploration.").unwrap();
    let input = fixture_input(&memory, 2, &model, true).with_searches(&evidence);
    let proposal = input.generate(1).unwrap();
    assert!(!input.mission_choices(&proposal).iter().any(|choice| format!("{choice:?}").contains("Nearby")));
}

#[test]
fn regional_income_redemption_schedules_a_fresh_attempt_and_retires_old_leads() {
    use crate::objectives::assessment::{AssessmentResult, Selection, assess};
    use crate::objectives::executive::{DecisionContext, Schedule};
    let (mut model, mut memory, mut searches) = colonia_fixture(false);
    memory.objectives[0].draft = crate::objectives::goal::interpret("Maximize my income.").unwrap();
    let key = |model: &Model| {
        let evidence = AssessmentEvidence::capture(model, true);
        let AssessmentResult::Assessed(assessment) = assess(Some((&memory, 1)), Selection::Active, evidence) else {
            panic!("active fixture objective");
        };
        DecisionContext::income(&assessment, evidence).unwrap()
    };
    let before = key(&model);
    let now = Instant::now();
    let mut schedule = Schedule::default();
    schedule.observe(Some(before.clone()), now);
    schedule.started(now);
    searches.set_regional(Some((before.clone(), vec![searches.known.clone().unwrap()])));
    assert_eq!(searches.regional(Some(&before), now).count(), 1);

    journal(&mut model, r#"{"timestamp":"2026-01-02T10:02:00Z","event":"SellOrganicData","MarketID":1,"BioData":[{"Species":"fixture","Value":120,"Bonus":30}]}"#);
    let after = key(&model);
    assert_eq!(searches.regional(Some(&after), now).count(), 0);
    schedule.observe(Some(after.clone()), now + Duration::from_secs(120));
    assert_eq!(schedule.wait(now + Duration::from_secs(123)), Some(Duration::ZERO));
    schedule.started(now + Duration::from_secs(123));
    schedule.observe(Some(after), now + Duration::from_secs(124));
    assert_eq!(schedule.wait(now + Duration::from_secs(300)), None);
}

#[test]
fn m301_personal_completion_zero_alias_and_partial_rates() {
    use crate::objectives::{evidence::PersonalSurvey, valuation};
    let (mut model, _, mut searches) = colonia_fixture(false);
    let mut lead = searches.known.take().unwrap().leads.remove(0);
    lead.species_names = vec!["Stratum Tectonicas".into(), "Bacterium Aurasus".into()];
    lead.complete_species_list = true;
    let game = model.active_mut().unwrap();
    game.exploration
        .system_mut(12347, &lead.system, Timestamp(4))
        .body_mut(0, &lead.body);
    game.exobio
        .latest_analysis
        .insert((12347, 0, "Stratum Tectonicas".into(), None), Timestamp(4));
    let personal = PersonalSurvey::new(game);
    assert!(personal.remaining(Kind::Recorded, &mut lead));
    assert_eq!(lead.species_names, ["Bacterium Aurasus"]);
    let base = lead.remaining.unwrap();
    assert!(base > 0 && lead.partly_collected);
    // Reapplying a cached result cannot revive the full estimate.
    assert!(personal.remaining(Kind::Recorded, &mut lead));
    let scenario = valuation::survey(&lead, Kind::Recorded, Some(20.), Some(60)).unwrap();
    assert_eq!(scenario.activity, [15, 60]);
    assert_eq!(
        scenario.gross_hourly.unwrap()[0],
        base * 60 / scenario.total[1]
    );
    lead.complete_species_list = false;
    assert!(personal.remaining(Kind::Recorded, &mut lead));
    assert!(
        valuation::survey(&lead, Kind::Recorded, Some(20.), None)
            .unwrap()
            .gross_hourly
            .is_none()
    );
    game.exploration
        .system_mut(12348, &lead.system, Timestamp(8));
    assert!(!PersonalSurvey::new(game).remaining(Kind::Recorded, &mut lead));
}

#[test]
fn timed_biology_filters_before_approval_and_builds_navigation() {
    use crate::objectives::{goal::interpret, plan::fixture_input};
    let (mut model, mut memory, searches) = colonia_fixture(true);
    journal(&mut model, r#"{"timestamp":"2026-01-02T10:02:00Z","event":"Loadout","Ship":"sidewinder","ShipID":7,"MaxJumpRange":20.0,"Modules":[{"Slot":"Slot01_Size2","Item":"Int_DetailedSurfaceScanner_Tiny","On":true,"Health":1.0}]}"#);
    // A timed mission needs the same funding and cost evidence as the live preview.
    memory.objectives[0].draft = interpret("Plan a 120-minute exobiology expedition").unwrap();
    let unfunded = fixture_input(&memory, 1, &model, true).with_searches(&searches);
    assert!(unfunded.mission_choices(&unfunded.generate(1).unwrap()).is_empty());
    journal(&mut model, r#"{"timestamp":"2026-01-02T10:02:01Z","event":"Loadout","Ship":"sidewinder","ShipID":7,"MaxJumpRange":20.0,"Rebuy":300,"Modules":[{"Slot":"Slot01_Size2","Item":"Int_DetailedSurfaceScanner_Tiny","On":true,"Health":1.0},{"Slot":"FrameShiftDrive","Item":"int_hyperdrive_size2_class5","On":true,"Health":1.0}]}"#);
    journal(&mut model, r#"{"timestamp":"2026-01-02T10:02:02Z","event":"RefuelAll","Cost":100,"Amount":10.0}"#);
    journal(&mut model, r#"{"timestamp":"2026-01-02T10:02:03Z","event":"RepairAll","Cost":200}"#);
    let request = &searches.bonus.as_ref().unwrap().request;
    let game = model.active().unwrap();
    let candidates = [bonus_candidate(), Candidate {
        system: "Further".into(), body: "Further 1".into(), system_pos: Some([20.,0.,0.]),
        distance_ly: 20., ..bonus_candidate()
    }];
    let strict = Filters { max_g: 1.0, max_ls: 5000, ..Default::default() };
    assert!(!strict.keep(&Candidate { gravity_g: None, ..bonus_candidate() }));
    assert!(!strict.keep(&Candidate { distance_ls: None, ..bonus_candidate() }));
    let off_plane = [bonus_candidate(), Candidate {
        system: "Off plane".into(), body: "Off plane 1".into(), system_pos: Some([0., 15., 0.]),
        distance_ly: 15., ..bonus_candidate()
    }];
    let select = |extra| budget_tour(game, request, "Stratum Tectonicas", 50,
        Filters { quiet_detour_ly: extra, ..Default::default() }, &off_plane, 120, false).unwrap().0;
    assert_eq!(select(4).waypoints[0].system, "Fixture Bonus System");
    assert_eq!(select(5).waypoints[0].system, "Off plane");
    let trip = |limit| budget_tour(game, request, "Stratum Tectonicas", 50, Filters::default(), &candidates, limit, false);
    assert!(trip(55).is_none());
    assert_eq!(trip(60).unwrap().0.waypoints.len(), 1);
    let (route, _) = trip(120).unwrap();
    assert_eq!(route.waypoints.len(), 2);
    assert_eq!(route.waypoints[0].value, Some(19_000_000));
    for (minutes, fits) in [(30, false), (120, true)] {
        memory.objectives[0].draft = interpret(&format!("Plan a {minutes}-minute exobiology expedition")).unwrap();
        let input = fixture_input(&memory, 1, &model, true).with_searches(&searches);
        let plan = input.generate(1).unwrap();
        assert_eq!(!input.mission_choices(&plan).is_empty(), fits);
    }
}
