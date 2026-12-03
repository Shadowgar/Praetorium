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
                            subtype: "Fixture Recorded Species".into(),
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
    let mut memory = Memory::default();
    memory.active = Some(1);
    memory.objectives.push(Objective {
        id: 1,
        draft: crate::objectives::goal::exploration_fortune_fixture(),
        author: Author::Commander,
        status: Status::Running,
        progress: None,
        history: Vec::new(),
    });
    (model, memory, evidence)
}

#[test]
fn objective_mission_search_evidence_retires_on_scope_origin_session_and_expiry() {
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
    assert_eq!(count(&searches, &model, true, now), 0);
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
