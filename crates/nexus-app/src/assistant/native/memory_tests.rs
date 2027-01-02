use super::super::AssistantService;
use super::tests::{model_with_evidence, replay_line};
use crate::objectives::{Author, Criterion, Draft, Memory, Note, NoteKind, Objective, Status};
use crate::settings::AiSettings;
use nexus_model::Model;

const PRIVATE: &str = "Mining preference: synthetic private flight marker";

#[test]
fn mission_conversation_uses_the_same_native_thread_and_keeps_approval_local() {
    use crate::assistant::mission::{Context, Target};
    use crate::objectives::plan::{fixture_input, mapping_fixture};

    let (model, mut memory) = mapping_fixture();
    crate::objectives::populate_mission_fixture(&mut memory, false);
    let id = memory.active.unwrap();
    let mut assistant = AssistantService::default();
    assistant.sync_scope(&AiSettings::default(), &model);
    let context = Context {
        snapshot: Some((&memory, 1)), model: &model, live: true,
        plan: Some(fixture_input(&memory, 1, &model, true)), searches: None,
    };
    for (target, question) in [
        (Target::Objectives(Some(id)), "What should I do next?"),
        (Target::Ask, "Have I actually earned those credits yet?"),
        (Target::Ask, "Can we change the current plan?"),
    ] {
        assistant.submit_conversation(question.into(), target, context, |_, _, _| {
            panic!("mission evidence and approval guidance are local");
        });
    }
    assert_eq!(assistant.exchanges.len(), 3);
    let answer = |index: usize| assistant.exchanges[index].answer.as_ref().unwrap().as_ref().unwrap();
    assert!(answer(0).contains("Fixture destination"));
    assert!(answer(1).contains("Current accepted mission · Fixture destination"));
    assert!(!answer(1).contains("Current opportunity"));
    for line in memory.mission_view(id).unwrap().rewards {
        assert!(answer(1).contains(&line));
    }
    assert!(answer(2).contains("approve"));
    assert!(assistant.objective_offer(&model, std::time::Instant::now()).is_none());
    assert_eq!(assistant.session_usage(), (0, 0));
}

#[test]
fn mission_conversation_shows_the_objectives_recommendation_as_an_unearned_opportunity() {
    use crate::assistant::mission::{Context, Target};
    use crate::objectives::plan::fixture_input;
    let (model, memory, searches) = crate::pages::exobio::evidence::colonia_fixture(true);
    let id = memory.active.unwrap();
    let plan = fixture_input(&memory, 1, &model, true).with_searches(&searches);
    let mission = plan.generate(id).unwrap().mission.unwrap();
    let opportunities = mission.ranked_opportunities();
    let first = opportunities.first().expect("fixture has a recommendation");
    let context = Context {
        snapshot: Some((&memory, 1)), model: &model, live: true, plan: Some(plan),
        searches: Some(&searches),
    };
    let mut assistant = AssistantService::default();
    assistant.sync_scope(&AiSettings::default(), &model);
    for question in ["What should I do next?", "Have I actually earned those credits yet?"] {
        assistant.submit_conversation(question.into(), Target::Objectives(Some(id)), context,
            |_, _, _| panic!("the existing evidence supports a native answer"));
    }
    let answer = |index: usize| assistant.exchanges[index].answer.as_ref().unwrap().as_ref().unwrap();
    assert!(answer(0).contains(&first.destination));
    assert!(answer(1).contains("no accepted mission with recorded rewards"));
    assert!(answer(1).contains("Current opportunity"));
    assert!(answer(1).contains("Opportunity values are estimates"));
}

#[test]
fn mission_conversation_keeps_inactive_objective_and_hosted_evidence_scoped() {
    use crate::assistant::mission::{Context, Target};
    let (model, mut memory) = crate::objectives::plan::mapping_fixture();
    crate::objectives::populate_mission_fixture(&mut memory, false);
    let active = memory.active.unwrap();
    let mut other = memory.objective(active).unwrap().clone();
    other.id = active + 1;
    other.draft.title = PRIVATE.into();
    other.draft.constraints = PRIVATE.into();
    let other_id = other.id;
    memory.objectives.push(other);
    let context = Context { snapshot: Some((&memory, 1)), model: &model, live: true, plan: None, searches: None };
    let mut service = AssistantService::default();
    service.sync_scope(&AiSettings::default(), &model);
    service.submit_conversation("Show mission progress".into(), Target::Objectives(Some(other_id)), context,
        |_, _, _| panic!("the selected objective has no accepted mission"));
    service.submit_conversation("What about the payout?".into(), Target::Ask, context,
        |_, _, _| panic!("Ask should retain the selected objective"));
    for exchange in &service.exchanges {
        assert!(exchange.mission.as_ref().unwrap().starts_with("Selected inactive objective"));
        assert!(!exchange.answer.as_ref().unwrap().as_ref().unwrap().contains("Fixture destination"));
    }
    let tools = context.shared_memory(other_id).unwrap();
    assert_eq!(tools.specs().map(|tool| tool.name).collect::<Vec<_>>(), [crate::objectives::RETRIEVE]);
    let payload = tools.call(crate::objectives::RETRIEVE, &serde_json::json!({})).unwrap().to_string();
    assert!(payload.contains("selected_inactive"));
    assert!(!payload.contains(PRIVATE) && !payload.contains("Fixture destination"));
    assert!(tools.call(crate::objectives::RETRIEVE, &serde_json::json!({"active": true})).is_err());
    assert!(tools.call(crate::objectives::PROPOSE, &serde_json::json!({})).is_err());

    service.submit_conversation("Compare the likely travel and preparation costs".into(),
        Target::Objectives(Some(other_id)), context, |service, _, id| {
            assert_eq!(id, Some(other_id));
            let (events, _) = super::super::tests::pending(service);
            events.send(super::super::tests::done("Fixture provider answer")).unwrap();
            service.poll();
        });
    let mut continued = false;
    service.submit_conversation("Can you elaborate?".into(), Target::Ask, context, |service, _, id| {
        assert_eq!(id, Some(other_id));
        assert!(matches!(service.conv.as_slice(), [nexus_ai::Turn::User(text)] if text == "Fixture provider answer"));
        continued = true;
    });
    assert!(continued);
    service.replace_source();
    assert!(service.exchanges.is_empty());
}

#[test]
fn core0307_native_ask_uses_shared_committed_recovery_without_model_requests() {
    let (model, mut memory) = crate::objectives::plan::mapping_fixture();
    crate::objectives::populate_recovery_fixture(&mut memory, &model);
    let mut service = AssistantService::default();
    service.sync_scope(&AiSettings::default(), &model);
    service.submit_question(
        "Show my active objective mission outcome".into(), &model, true, Some((&memory, 1)),
        |_, _| panic!("native mission requested a model"),
    );
    let exchange = service.exchanges.last().unwrap();
    let usage = exchange.usage.as_ref().unwrap();
    assert!(usage.provider.is_none() && usage.rounds.is_empty());
    assert_eq!(usage.tools_invoked, 0);
    let answer = exchange.answer.as_ref().unwrap().as_ref().unwrap();
    assert!(answer.contains("Journal coverage could not be verified"));
    for line in memory.mission_lines(memory.active.unwrap()).unwrap() {
        assert!(answer.contains(&line), "{answer}");
    }
    assert!(service.worker.is_none() && service.conv.is_empty());
}

#[test]
fn objective_mission_native_ask_matches_desktop_proposal_without_model_requests() {
    use crate::objectives::plan::{fixture_input, mapping_fixture};
    let (model, memory) = mapping_fixture();
    let mut svc = AssistantService::default();
    svc.sync_scope(&AiSettings::default(), &model);
    for live in [true, false] {
        let plan = fixture_input(&memory, 1, &model, live).generate(1).unwrap();
        let mission = plan.mission.unwrap();
        svc.submit_question("What's the next step for my active objective?".into(), &model, live, Some((&memory, 1)), |_, _| {
            panic!("native mission requested a model");
        });
        let exchange = svc.exchanges.last().unwrap();
        let usage = exchange.usage.as_ref().unwrap();
        assert!(usage.provider.is_none() && usage.rounds.is_empty());
        assert_eq!(usage.tools_invoked, 0);
        let answer = exchange.answer.as_ref().unwrap().as_ref().unwrap();
        for line in std::iter::once(mission.summary()).chain(mission.action_lines()).chain(mission.options()) {
            assert!(answer.contains(&line), "{answer}");
        }
    }
    assert!(svc.worker.is_none() && svc.conv.is_empty());
}

#[test]
fn objective_mission_search_native_ask_matches_desktop_without_requests() {
    use crate::objectives::plan::fixture_input;
    let (model, memory, searches) = crate::pages::exobio::evidence::colonia_fixture(true);
    let mut svc = AssistantService::default();
    svc.sync_scope(&AiSettings::default(), &model);
    let mission = fixture_input(&memory, 1, &model, true)
        .with_searches(&searches).generate(1).unwrap().mission.unwrap();
    svc.submit_question_with_searches(
        "What's the next step for my active objective?".into(),
        &model,
        true,
        Some((&memory, 1)),
        Some(&searches),
        |_, _| panic!("native objective survey requested a model"),
    );
    let exchange = svc.exchanges.last().unwrap();
    let usage = exchange.usage.as_ref().unwrap();
    assert!(usage.provider.is_none() && usage.rounds.is_empty());
    assert_eq!(usage.tools_invoked, 0);
    let answer = exchange.answer.as_ref().unwrap().as_ref().unwrap();
    assert!(answer.contains("903,300,000"), "{answer}");
    assert!(answer.contains("Community-recorded species") && answer.contains("40,000,000 Cr"));
    assert!(answer.contains("Full catalog base estimate") && answer.contains("estimated base for species still listed"));
    assert!(answer.contains("Predicted species") && answer.contains("95,000,000 Cr only if first logged"));
    assert!(answer.contains("First-logged eligibility unknown"));
    for label in std::iter::once(mission.summary()).chain(mission.options()) {
        assert!(answer.contains(&label), "{answer}");
    }
    assert!(svc.worker.is_none() && svc.conv.is_empty());
}

fn fixture() -> Memory {
    let mut memory = Memory::default();
    for (id, title) in [
        (1, "Mining Practice"),
        (2, "Mining Practice"),
        (3, "Survey Sol"),
        (4, "Survey Debris"),
    ] {
        memory.objectives.push(Objective {
            id,
            draft: Draft {
                title: title.into(),
                constraints: format!("Use training ship {id}"),
                criterion: Criterion::Destination("Sol".into()),
                ..Draft::default()
            },
            author: Author::Commander,
            status: Status::Running,
            progress: None,
            history: Vec::new(),
        });
    }
    memory.active = Some(1);
    for (id, kind, text, share_with_ask) in [
        (5, NoteKind::Preference, PRIVATE, false),
        (
            6,
            NoteKind::Decision,
            "Mining only on practice nights",
            true,
        ),
        (
            7,
            NoteKind::Preference,
            "Use a quiet station for surveys",
            true,
        ),
    ] {
        memory.notes.push(Note {
            id,
            kind,
            text: text.into(),
            share_with_ask,
        });
    }
    memory
}

fn native(
    svc: &mut AssistantService,
    model: &Model,
    memory: Option<(&Memory, i64)>,
    question: &str,
) -> String {
    svc.submit_question(question.into(), model, false, memory, |_, _| {
        panic!("model fallback for {question}")
    });
    let exchange = svc.exchanges.last().unwrap();
    let usage = exchange.usage.as_ref().unwrap();
    assert!(usage.provider.is_none() && usage.rounds.is_empty());
    assert_eq!((usage.tools_offered, usage.tools_invoked), (Some(0), 0));
    assert!(!svc.busy());
    exchange.answer.as_ref().unwrap().as_ref().unwrap().clone()
}

#[test]
fn native_memory_ask_reads_scoped_records_without_a_provider() {
    let model = model_with_evidence(None, false);
    let ai = AiSettings::default();
    assert!(!ai.is_ready());
    let mut svc = AssistantService::default();
    svc.sync_scope(&ai, &model);
    let memory = fixture();
    let snapshot = Some((&memory, 1));
    for (question, expected) in [
        ("Please list my saved preferences.", "note:5"),
        ("What is my preference for mining?", PRIVATE),
        ("Which decisions have I saved about mining?", "note:6"),
        ("Show me the stored decisions related to mining", "note:6"),
        ("What do you remember about quiet station?", "note:7"),
        (
            "Look up the saved objective called \"Survey Sol\"",
            "objective:3",
        ),
        ("Find the objective named survey sol", "objective:3"),
        ("Tell me about note:5", PRIVATE),
        ("Show saved decisions note:5", "No matching"),
        ("Find objective:999", "No matching"),
        (
            "List saved preferences about xylophones",
            "No saved records",
        ),
        ("Show the active objective", "objective:1"),
        ("What about that objective?", "Use training ship 1"),
        (
            "objective:3",
            "Progress unavailable without a verified journal arrival",
        ),
    ] {
        let answer = native(&mut svc, &model, snapshot, question);
        assert!(answer.contains(expected), "{question}: {answer}");
    }
    assert!(
        svc.exchanges.last().unwrap().native_evidence[0]
            .contains("objective saved by the commander")
    );
    let long = format!("List my preferences about {}", "é".repeat(51));
    assert!(native(&mut svc, &model, snapshot, &long).contains("100 bytes"));
    let all = native(&mut svc, &model, snapshot, "List saved objectives");
    assert!(all.contains("More matches") && !all.contains("objective:4"));
    assert!(
        native(&mut svc, &model, snapshot, "What about the fourth one?")
            .contains("No saved record was displayed")
    );
    assert!(native(&mut svc, &model, None, "Show my saved preferences").contains("unavailable"));
    assert!(svc.conv.is_empty() && svc.worker.is_none());

    for question in [
        "Did I reach my objective destination?",
        "What is my active objective, how much progress have I made, and how do you know?",
        "What objective should I pursue next?",
        "Propose an objective for practicing landing",
    ] {
        let mut fell_back = false;
        svc.submit_question(question.into(), &model, false, snapshot, |_, _| {
            fell_back = true
        });
        assert!(fell_back, "existing model route for {question}");
    }
}

#[test]
fn native_memory_ask_revalidates_anchors_and_refuses_unsupported_intents() {
    let mut model = model_with_evidence(None, false);
    let ai = AiSettings::default();
    let mut svc = AssistantService::default();
    svc.sync_scope(&ai, &model);
    let mut memory = fixture();
    let list = "Show saved objectives named Mining Practice";
    let second = "Tell me more about the second one";
    let generic = "Tell me more about it";
    let initial = Some((&memory, 1));
    let answer = native(&mut svc, &model, initial, list);
    assert!(
        answer.contains("More than one saved record")
            && answer.contains("1. Objective (objective:1)")
            && answer.contains("2. Objective (objective:2)")
    );
    assert!(native(&mut svc, &model, initial, generic).contains("Which saved record"));
    native(&mut svc, &model, initial, list);
    assert!(native(&mut svc, &model, initial, second).contains("Use training ship 2"));
    // Only the detail just shown is now eligible.
    assert!(native(&mut svc, &model, initial, generic).contains("objective:2"));
    native(&mut svc, &model, initial, list);
    memory.objectives[1].draft.title = "Revised Mining Practice".into();
    assert!(native(&mut svc, &model, Some((&memory, 2)), second).contains("Saved memory changed"));
    assert!(
        native(
            &mut svc,
            &model,
            Some((&memory, 2)),
            "Tell me more about objective:2"
        )
        .contains("Revised Mining Practice")
    );
    memory.objectives.remove(1);
    let snapshot = Some((&memory, 3));
    assert!(native(&mut svc, &model, snapshot, generic).contains("no longer in your saved memory"));
    assert!(native(&mut svc, &model, snapshot, "objective:2").contains("No matching"));
    native(&mut svc, &model, snapshot, "note:5");
    native(&mut svc, &model, snapshot, "Credit balance");
    assert!(native(&mut svc, &model, snapshot, generic).contains("Look up a saved record first"));
    native(&mut svc, &model, snapshot, "note:5");
    svc.clear();
    assert!(native(&mut svc, &model, snapshot, generic).contains("Look up a saved record first"));
    let unchanged = memory.clone();
    for question in [
        "Show my preferences about mining and tell me where to buy tritium",
        "Show my preferences and credit balance",
        "What do you remember about mining and where should I go?",
        "Don't show saved decisions about mining",
        "Show saved preferences about mining except the first one",
        "What were my saved mining preferences yesterday?",
        "Delete note:5",
        "Save this as my preference",
        "Tell me about it and send it to my model",
    ] {
        native(&mut svc, &model, snapshot, "note:5");
        let answer = native(&mut svc, &model, snapshot, question);
        assert!(
            answer.contains("isn’t supported") && !answer.contains(PRIVATE),
            "{question}: {answer}"
        );
    }
    assert_eq!(memory, unchanged);
    native(&mut svc, &model, snapshot, "note:5");
    model.set_source_generation(1);
    assert!(native(&mut svc, &model, snapshot, generic).contains("verified commander"));
    assert!(svc.sync_scope(&ai, &model));
    assert!(native(&mut svc, &model, None, "note:5").contains("unavailable"));
    replay_line(
        &mut model,
        r#"{"timestamp":"2026-01-03T10:00:00Z","event":"LoadGame","FID":"F2","Commander":"Other"}"#,
    );
    assert!(svc.sync_scope(&ai, &model));
    let other = Memory::default();
    assert!(native(&mut svc, &model, Some((&other, 3)), "note:5").contains("No matching"));
}

#[test]
fn native_memory_ask_keeps_private_questions_and_answers_off_the_provider_wire() {
    use crate::ai_tools::{Caller, NexusTools};
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::TcpListener;
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let mut ai = AiSettings::default();
    ai.provider = nexus_ai::ProviderKind::Local;
    ai.base_url = format!("http://{}/v1", listener.local_addr().unwrap());
    ai.model = "fixture".into();
    ai.confirmed_tool_support = true;
    assert!(ai.is_ready());
    let model = parking_lot::RwLock::new(model_with_evidence(None, false));
    let model = Arc::new(model);
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(1)
        .enable_all()
        .build()
        .unwrap();
    let mut svc = AssistantService::default();
    let live = model.read();
    svc.sync_scope(&ai, &live);
    let memory = fixture();
    let snapshot = Some((&memory, 1));
    let private_question = "Show local preferences about synthetic private flight marker";
    assert!(native(&mut svc, &live, snapshot, private_question).contains(PRIVATE));
    let assessment_question = "What's the next step for my active objective?";
    assert!(native(&mut svc, &live, snapshot, assessment_question).contains("Use training ship 1"));
    assert!(
        native(
            &mut svc,
            &live,
            snapshot,
            "Share that preference with the model"
        )
        .contains("isn’t supported")
    );
    assert!(!svc.busy() && svc.worker.is_none() && svc.conv.is_empty());
    assert_eq!(
        listener.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );

    for question in ["Tell me about neutron stars", "Tell me more about it"] {
        let server = std::thread::spawn({
            let listener = listener.try_clone().unwrap();
            move || {
                let deadline = Instant::now() + Duration::from_secs(5);
                let mut socket = loop {
                    match listener.accept() {
                        Ok((socket, _)) => break socket,
                        Err(error)
                            if error.kind() == std::io::ErrorKind::WouldBlock
                                && Instant::now() < deadline =>
                        {
                            std::thread::sleep(Duration::from_millis(10))
                        }
                        Err(error) => panic!("fixture request failed: {error}"),
                    }
                };
                socket.set_nonblocking(false).unwrap();
                socket
                    .set_read_timeout(Some(Duration::from_secs(3)))
                    .unwrap();
                let mut reader = BufReader::new(&mut socket);
                let mut length = None;
                loop {
                    let mut line = String::new();
                    assert_ne!(reader.read_line(&mut line).unwrap(), 0);
                    if line == "\r\n" {
                        break;
                    }
                    if let Some((name, value)) = line.split_once(':')
                        && name.eq_ignore_ascii_case("content-length")
                    {
                        length = Some(value.trim().parse().unwrap());
                    }
                }
                let mut request = vec![0; length.unwrap()];
                reader.read_exact(&mut request).unwrap();
                let reply = r#"{"choices":[{"message":{"content":"Fixture answer"}}],"usage":{"prompt_tokens":13,"completion_tokens":2}}"#;
                write!(
                    socket,
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{reply}",
                    reply.len()
                )
                .unwrap();
                String::from_utf8(request).unwrap()
            }
        });
        svc.submit_question(question.into(), &live, false, snapshot, |svc, question| {
            let caller = Caller::for_provider(ai.provider);
            let tools = NexusTools {
                model: model.clone(),
                commander_scope: None,
                ask_work: None,
                db: None,
                index: Default::default(),
                spansh: nexus_spansh::Spansh::new(),
                rt: rt.handle().clone(),
                routes: Default::default(),
                frontier: None,
                caller,
                budget: caller.budget(),
            };
            svc.ask(
                question,
                &ai,
                false,
                tools,
                &live,
                None,
                false,
                || None,
                &egui::Context::default(),
            );
        });
        let request = server.join().unwrap();
        assert!(request.contains(question));
        assert!(
            !request.contains("synthetic private flight marker") && !request.contains("note:5")
                && !request.contains("Use training ship 1")
                && !request.contains(assessment_question)
        );
        if question.starts_with("Tell me more") {
            assert!(request.contains("Fixture answer"));
        }
        svc.worker.take().unwrap().join().unwrap();
        svc.poll();
        let exchange = svc.exchanges.last().unwrap();
        assert_eq!(
            exchange.answer.as_ref().unwrap().as_deref(),
            Ok("Fixture answer")
        );
        assert_eq!(exchange.usage.as_ref().unwrap().rounds.len(), 1);
    }
    assert!(
        native(
            &mut svc,
            &live,
            snapshot,
            "What about the first preference?"
        )
        .contains("Look up a saved record first")
    );
}

#[test]
fn objective_assessment_native_matches_selected_detail_without_model_requests() {
    use crate::objectives::assessment::{AssessmentEvidence, AssessmentResult, Selection, assess};

    let mut model = model_with_evidence(Some(0), true);
    let mut svc = AssistantService::default();
    svc.sync_scope(&AiSettings::default(), &model);
    let mut memory = fixture();

    for criterion in [
        Criterion::CreditBalance(500),
        Criterion::ScannedSystems(3),
        Criterion::ExobiologyEarnings(1000),
        Criterion::Destination("Sol".into()),
        Criterion::Manual(2),
    ] {
        memory.objectives[0].draft.criterion = criterion;
        let snapshot = Some((&memory, 14));
        let AssessmentResult::Assessed(detail) = assess(
            snapshot,
            Selection::Selected(1),
            AssessmentEvidence::capture(&model, false),
        ) else {
            panic!("expected selected objective");
        };
        for question in [
            "Show my active objective assessment",
            "What is the progress on my active objective?",
            "What's the next step for my active objective?",
        ] {
            let answer = native(&mut svc, &model, snapshot, question);
            for expected in [
                detail.progress_text(),
                detail.next_text(),
                "objective:1".into(),
                detail.objective.draft.constraints.clone(),
            ] {
                assert!(answer.contains(&expected), "{question}: {answer}");
            }
            let evidence = &svc.exchanges.last().unwrap().native_evidence;
            assert!(evidence[0].contains("revision 14"));
            if let Some(source) = detail.evidence_source() {
                assert!(evidence[1].contains(source));
            }
        }
    }
    model.active_mut().unwrap().exobio.cleared = Some(nexus_journal::Timestamp(1));
    memory.objectives[0].draft = crate::objectives::goal::exploration_fortune_fixture();
    let snapshot = Some((&memory, 15));
    let AssessmentResult::Assessed(detail) = assess(
        snapshot,
        Selection::Selected(1),
        AssessmentEvidence::capture(&model, false),
    ) else {
        panic!("expected the selected exploration goal");
    };
    let answer = native(&mut svc, &model, snapshot, "What's the next step for my active objective?");
    assert!(answer.contains("The available sample list may be incomplete."));
    assert!(answer.contains("Mission blocked. No current journal location is verified."));
    assert!(answer.contains(detail.evidence_notice().as_deref().unwrap()));
    let question = "Show my active objective progress";
    assert!(native(&mut svc, &model, None, question).contains("unavailable"));
    memory.active = None;
    assert!(
        native(&mut svc, &model, Some((&memory, 15)), question).contains("no active objective")
    );
    assert!(native(&mut svc, &Model::default(), None, question).contains("verified commander"));
    assert!(svc.conv.is_empty() && svc.worker.is_none());
}

#[test]
fn objective_assessment_grammar_requires_the_whole_active_objective_request() {
    use super::memory::{Intent, parse};

    for question in [
        "Show my active objective progress and my balance",
        "What's the next step for my active objective, including jump costs?",
        "Assess every saved objective",
        "What objective should I pursue next?",
    ] {
        assert!(
            !matches!(parse(question, false, true), Some(Intent::AssessActive)),
            "{question}"
        );
    }
}

#[test]
fn income_restatement_preserves_the_restricted_goal_and_accepted_destination() {
    use crate::assistant::mission::{Context, Target};
    let (model, mut memory) = crate::objectives::plan::mapping_fixture();
    memory.objectives[0].draft = crate::objectives::goal::interpret("Maximize income without mining.").unwrap();
    crate::objectives::populate_mission_fixture(&mut memory, false);
    let mut service = AssistantService::default();
    service.sync_scope(&AiSettings::default(), &model);
    let context = Context { snapshot: Some((&memory, 1)), model: &model, live: true, plan: None, searches: None };
    for target in [Target::Ask, Target::Objectives(memory.active)] {
        service.submit_conversation("Maximize income".into(), target, context,
            |_, _, _| panic!("existing commitment must stay local"));
        assert!(service.objective_offer(&model, std::time::Instant::now()).is_none());
        let text = service.exchanges.last().unwrap().answer.as_ref().unwrap().as_ref().unwrap();
        assert!(text.contains("Fixture destination"), "{text}");
    }
    let input = crate::objectives::plan::fixture_input(&memory, 1, &model, true);
    let before = memory.clone();
    let mut routed = None;
    service.submit_conversation("Can I earn more credits instead?".into(), Target::Ask,
        Context { plan: Some(input), ..context }, |_, _, id| routed = id);
    assert_eq!(routed, memory.active);
    assert_eq!(memory, before);
    assert!(input.recommendation(memory.active.unwrap()).is_none());
    let other = crate::objectives::goal::interpret("Maximize income. Only mining.").unwrap();
    assert!(!crate::objectives::goal::same_income_goal(&memory.objectives[0].draft, &other));
}

#[test]
fn m301_compound_gameplay_and_explicit_work_do_not_become_private_lookups() {
    use crate::assistant::mission::{Context, Target};
    let (model, memory) = crate::objectives::plan::mapping_fixture();
    let context = Context {
        snapshot: Some((&memory, 1)),
        model: &model,
        live: true,
        plan: None,
        searches: None,
    };
    let mut service = AssistantService::default();
    service.sync_scope(&AiSettings::default(), &model);
    for text in [
        "Research my mining objective and plan a mission for Tritium",
        "Create an objective to engineer my distributor and find materials for this ship",
        "Plan my engineering objective and compare materials for the distributor",
    ] {
        let mut routed = false;
        service.submit_conversation(text.into(), Target::Ask, context, |_, _, _| routed = true);
        assert!(routed, "{text}");
    }
    service.submit_conversation(
        "Show mission context".into(),
        Target::Ask,
        context,
        |_, _, _| panic!("local context"),
    );
    let text = service
        .exchanges
        .last()
        .unwrap()
        .answer
        .as_ref()
        .unwrap()
        .as_ref()
        .unwrap();
    assert!(
        text.contains("ships recorded") && text.contains("Held data") && text.contains("main fuel")
    );
    for text in [
        "Create a mining mission for Tritium",
        "Acquire 1,200 tonnes of Tritium and deliver it to my fleet carrier",
    ] {
        service.submit_conversation(text.into(), Target::Ask, context, |_, _, _| {
            panic!("expected local draft")
        });
        let (offer, local) = service
            .objective_offer(&model, std::time::Instant::now())
            .unwrap();
        assert!(local);
        if text.starts_with("Acquire") {
            assert_eq!(offer.draft.criterion, Criterion::Manual(1200));
            assert!(offer.draft.title.contains("tritium to my fleet carrier"));
            assert!(offer.draft.steps.iter().all(|s| !s.done));
        } else {
            let intent = crate::objectives::goal::IncomeIntent::from_draft(&offer.draft).unwrap();
            assert_eq!(intent.commodity.as_deref(), Some("tritium"));
            assert!(!intent.allows(crate::objectives::goal::IncomeDomain::Exobiology));
        }
        service.dismiss_objective_offer();
    }
    assert_eq!(memory.active, Some(1));
    let order =
        crate::objectives::goal::interpret("Acquire and deliver 200t of Tritium to Carrier A")
            .unwrap();
    assert_eq!(order.criterion, Criterion::Manual(200));
    assert!(order.title.contains("Carrier A"));
    assert!(crate::objectives::goal::interpret("Mine 0 t Tritium and deliver to Sol").is_err());
    assert!(
        crate::objectives::goal::interpret("Buy 10 t Gold and deliver to Sol or Achenar").is_err()
    );
}

pub(crate) fn type11_model() -> Model {
    let mut model = model_with_evidence(Some(200_000_000), true);
    replay_line(
        &mut model,
        r#"{"timestamp":"2026-01-02T10:02:00Z","event":"Loadout","Ship":"lakonminer","ShipID":7,"MaxJumpRange":30.0,"Modules":[{"Slot":"PowerDistributor","Item":"Int_PowerDistributor_Size7_Class5","On":true,"Health":1.0,"Engineering":{"BlueprintName":"PowerDistributor_HighFrequency","Level":3,"Quality":1.0,"ExperimentalEffect":"special_powerdistributor_fast"}}]}"#,
    );
    replay_line(
        &mut model,
        r#"{"timestamp":"2026-01-02T10:03:00Z","event":"Materials","Raw":[],"Manufactured":[{"Name":"chemicalstorageunits","Count":283},{"Name":"chemicalmanipulators","Count":90},{"Name":"biotechconductors","Count":90}],"Encoded":[]}"#,
    );
    model
}

#[test]
fn proposal_continuity_type11_alternatives() {
    use crate::assistant::mission::{Context, Target};
    let mut model = type11_model();
    let (_, memory) = crate::objectives::plan::mapping_fixture();
    let context = Context {
        snapshot: Some((&memory, 1)),
        model: &model,
        live: true,
        plan: None,
        searches: None,
    };
    let mut svc = AssistantService::default();
    svc.sync_scope(&AiSettings::default(), &model);
    svc.submit_conversation("Help me engineer my Type-11 for mining. Check my current modules, engineers and materials. Calculate what I need, find feasible acquisition options, compare routes and prepare a mission for my approval.".into(),
        Target::Ask, context, |_,_,_| panic!("expected native proposal"));
    let original = svc.objective_offer.clone().unwrap();
    assert!(original.current(&model));
    let restored = crate::objectives::reopen_pending(original.clone());
    svc.sending_draft = true;
    let mut sent = false;
    svc.submit_conversation(
        "What alternatives do I have?".into(),
        Target::Ask,
        context,
        |service, q, id| {
            assert!(id.is_none());
            assert!(service.plan_prompt(&q, false).is_none());
            let prompt = service.plan_prompt(&q, true).unwrap();
            assert!(prompt.len() <= nexus_ai::agent::MAX_QUESTION_BYTES);
            for fact in [
                "Charge Enhanced",
                "G5",
                "Retain Super Conduits",
                "short",
                "The Dweller",
                "trader - give",
                "Visit",
            ] {
                assert!(prompt.contains(fact), "{fact}: {prompt}");
            }
            let mut shortages = original
                .explanation
                .lines()
                .filter(|line| line.contains(", short "));
            let first = shortages.next().expect("itemized shortage");
            assert!(prompt.contains(first));
            assert!(shortages.all(|line| prompt.contains(line)));
            assert!(
                !prompt.contains(
                    &memory
                        .objective(memory.active.unwrap())
                        .unwrap()
                        .draft
                        .title
                )
            );
            service.record_native(&q, "Discussion".into(), vec![], std::time::Instant::now());
            sent = true;
        },
    );
    assert!(sent);
    svc.retire_stale_mission(context, Target::Objectives(memory.active));
    svc.stop();
    svc.clear();
    assert_eq!(svc.objective_offer.as_ref(), Some(&original));
    let mut reopened = AssistantService::default();
    reopened.sync_scope(&AiSettings::default(), &model);
    assert!(reopened.sync_plan(&restored).is_none());
    reopened.submit_conversation(
        "Remind me of the proposed itinerary".into(),
        Target::Ask,
        context,
        |_, _, _| panic!(),
    );
    assert!(
        reopened
            .exchanges
            .last()
            .unwrap()
            .answer
            .as_ref()
            .unwrap()
            .as_ref()
            .unwrap()
            .contains(&original.explanation)
    );
    reopened.stage_native(
        Some(
            memory
                .objective(memory.active.unwrap())
                .unwrap()
                .draft
                .clone(),
        ),
        &model,
    );
    assert!(reopened.alternative.is_some());
    assert_eq!(reopened.objective_offer.as_ref(), Some(&original));
    replay_line(
        &mut model,
        r#"{"timestamp":"2026-01-02T10:04:00Z","event":"MaterialCollected","Category":"Raw","Name":"phosphorus","Count":2}"#,
    );
    assert!(!original.current(&model));
    assert!(!reopened.alternative.as_ref().unwrap().current(&model));
    reopened.recall_plan("Recall the proposal", &model);
    let recalled = reopened.exchanges.last().unwrap().answer.as_ref().unwrap().as_ref().unwrap();
    assert!(recalled.starts_with("Commander evidence changed"));
    assert!(recalled.contains(&original.explanation));
    reopened.replace_source();
    assert!(reopened.objective_offer.is_none() && reopened.alternative.is_none());
}

#[test]
fn m302_compound_ask_and_journal_recalculation() {
    use crate::assistant::mission::{Context, Target};
    use crate::objectives::assessment::AssessmentEvidence;
    let mut model = model_with_evidence(Some(1000), true);
    let loadout = r#"{"timestamp":"2026-01-02T10:02:00Z","event":"Loadout","Ship":"lakonminer","ShipID":7,"MaxJumpRange":30.0,"Modules":[{"Slot":"PowerDistributor","Item":"Int_PowerDistributor_Size7_Class5","On":true,"Health":1.0,"Engineering":{"BlueprintName":"PowerDistributor_HighFrequency","Level":3,"Quality":1.0}}]}"#;
    let unmodified = loadout.replace(r#","Engineering":{"BlueprintName":"PowerDistributor_HighFrequency","Level":3,"Quality":1.0}"#, "");
    replay_line(&mut model, &unmodified);
    let answer=crate::ai_tools::engineering::proposal("What is the fastest way to engineer my distributor?",
        AssessmentEvidence::capture(&model,true)).unwrap();
    assert!(answer.0.contains("The Dweller") && answer.0.contains("Charge Enhanced") && answer.1.is_none());
    let question = "Help me engineer my Type-11 for mining. Check my current modules, engineers and materials. Calculate what I need, find feasible acquisition options, compare routes and prepare a mission for my approval.";
    let mut service = AssistantService::default();
    service.sync_scope(&AiSettings::default(), &model);
    let (_, memory) = crate::objectives::plan::mapping_fixture();
    let original = memory.active.unwrap();
    assert!(service.dispatch_native(question, &model, true, Some((&memory, 1))));
    assert!(service.objective_offer(&model, std::time::Instant::now()).is_none());
    replay_line(&mut model, r#"{"timestamp":"2026-01-02T10:03:00Z","event":"Materials","Raw":[],"Manufactured":[{"Name":"chemicalstorageunits","Count":283}],"Encoded":[]}"#);
    let context = Context { snapshot: Some((&memory, 1)), model: &model, live: true, plan: None, searches: None };
    service.submit_conversation(question.into(), Target::Ask, context, |_,_,_| panic!("must stay local"));
    let answer = service.exchanges.last().unwrap().answer.as_ref().unwrap().as_ref().unwrap();
    assert!(answer.contains("from G1") && answer.contains("Phosphorus") && answer.contains("The Dweller"),"{answer}");
    assert_eq!(memory.active, Some(original));
    let d = service.objective_offer(&model, std::time::Instant::now()).unwrap().0.draft.clone();
    let saved = crate::objectives::reopen_engineering(d.clone());
    let accepted = &saved.objective(saved.active.unwrap()).unwrap().draft;
    assert_eq!(accepted, &d);
    service.submit_conversation("Show mission progress".into(), Target::Ask,
        Context { snapshot: Some((&saved, 2)), ..context }, |_,_,_| panic!("must stay local"));
    assert!(service.exchanges.last().unwrap().answer.as_ref().unwrap().as_ref().unwrap().contains("from G1"));
    let report = |model:&Model| crate::ai_tools::engineering::progress(accepted, AssessmentEvidence::capture(model,true)).unwrap();
    replay_line(&mut model, &loadout.replace("10:02","10:03"));
    assert!(report(&model).contains("from G4"));
    replay_line(&mut model, &loadout.replace("10:02","10:03").replace("1.0}}]", "0.42}}]"));
    assert!(report(&model).contains("from G3"));
    replay_line(&mut model, r#"{"timestamp":"2026-01-02T10:04:00Z","event":"MaterialCollected","Category":"Raw","Name":"phosphorus","Count":2}"#);
    assert!(report(&model).contains("held 2, allocate 2, short 3"));
    replay_line(&mut model, r#"{"timestamp":"2026-01-02T10:05:00Z","event":"EngineerCraft","BlueprintName":"PowerDistributor_HighFrequency","Level":5}"#);
    assert!(report(&model).contains("Await a new Loadout"));
    replay_line(&mut model, &loadout.replace("10:02","10:06").replace(r#""Level":3"#,r#""Level":5,"ExperimentalEffect":"special_powerdistributor_fast""#));
    assert!(report(&model).contains("confirms the target"));
    replay_line(&mut model, &loadout.replace("10:02","10:07").replace("ID\":7","ID\":8"));
    assert!(report(&model).contains("approved ship"));
}

#[test]
fn integrated_mining_type11_reopens_and_replans() {
    use nexus_data::fitting::{Plan,hull};
    let mut model=model_with_evidence(Some(200_000_000),true);
    let mut raw=Plan::stock(hull("lakonminer").unwrap()).to_loadout();
    raw["ShipID"]=7.into();
    raw["Rebuy"]=1_000_000.into();
    raw["event"]="Loadout".into();
    raw["timestamp"]="2026-01-02T10:02:00Z".into();
    raw["ShipName"]="Test Prospector".into();
    replay_line(&mut model,&raw.to_string());
    replay_line(&mut model,r#"{"timestamp":"2026-01-02T10:03:00Z","event":"Materials","Raw":[],"Manufactured":[{"Name":"chemicalstorageunits","Count":283}],"Encoded":[]}"#);
    let q="Optimize my Type-11 for mining and tell me the fastest way to complete the engineering.";
    let mut svc=AssistantService::default();
    svc.sync_scope(&AiSettings::default(),&model);
    assert!(svc.dispatch_native(q,&model,true,None));
    let text=svc.exchanges.last().unwrap().answer.as_ref().unwrap().as_ref().unwrap().clone();
    let proposal=svc.objective_offer(&model,std::time::Instant::now()).unwrap_or_else(||panic!("{text}")).0.draft.clone();
    let recalled = crate::objectives::reopen_pending(svc.objective_offer.clone().unwrap());
    assert_eq!(recalled.pending_plan.as_ref().unwrap().offer.draft, proposal);
    assert!(text.contains("Verify") && text.contains("access") && text.contains("Weapon recharge"),"{text}");
    let saved=crate::objectives::reopen_engineering(proposal);
    let draft=&saved.objective(saved.active.unwrap()).unwrap().draft;
    let order=draft.fitting.as_ref().unwrap();
    let before=order.itinerary(model.active().unwrap()).unwrap();
    replay_line(&mut model,r#"{"timestamp":"2026-01-02T10:04:00Z","event":"MaterialCollected","Category":"Raw","Name":"phosphorus","Count":2}"#);
    let after=order.itinerary(model.active().unwrap()).unwrap();
    assert_ne!(before,after,"{after}");
    replay_line(&mut model,r#"{"timestamp":"2026-01-02T10:04:15Z","event":"MaterialTrade","Paid":{"Category":"Manufactured","Material":"chemicalstorageunits","Quantity":6},"Received":{"Category":"Manufactured","Material":"chemicalprocessors","Quantity":1}}"#);
    assert_eq!(model.active().unwrap().inventory.materials.count("chemicalprocessors"),1);
    assert_eq!(model.active().unwrap().inventory.materials.count("chemicalstorageunits"),277);
    replay_line(&mut model,r#"{"timestamp":"2026-01-02T10:04:30Z","event":"ModuleBuy","ShipID":7,"BuyPrice":1250,"BuyItem":"int_refinery_size1_class1"}"#);
    assert!(order.itinerary(model.active().unwrap()).unwrap().contains("Loadout"));
    raw["timestamp"]="2026-01-02T10:04:45Z".into();
    replay_line(&mut model,&raw.to_string());
    assert!(order.itinerary(model.active().unwrap()).unwrap().contains("1250 Cr"));
    assert!(!order.confirmed(&draft.steps,model.active().unwrap()));
    replay_line(&mut model,r#"{"timestamp":"2026-01-02T10:05:00Z","event":"EngineerCraft","BlueprintName":"PowerDistributor_HighFrequency","Level":3}"#);
    assert!(order.itinerary(model.active().unwrap()).unwrap().contains("Loadout"));
    assert!(!order.confirmed(&draft.steps,model.active().unwrap()));
}

#[test]
fn acquisition_chain_fits_roles_and_requires_pin_access(){
    use nexus_data::fitting::{Plan,hull};
    for (ship,role) in [("python","hauling"),("anaconda","exploration"),("asp","exobiology"),("python","combat"),("anaconda","multirole"),("python","mining")]{
        let mut model=model_with_evidence(Some(900_000_000),true);
        let mut raw=Plan::stock(hull(ship).unwrap()).to_loadout();
        raw["ShipID"]=7.into();
        raw["Rebuy"]=1_000_000.into();
        raw["event"]="Loadout".into();
        raw["timestamp"]="2026-01-02T10:02:00Z".into();
        replay_line(&mut model,&raw.to_string());
        let q=format!("optimize my current ship for {role} and engineer it");
        let gs=model.active_mut().unwrap();
        let d=crate::refit::Order::role_order(gs,&q).unwrap_or_else(|e|panic!("{ship} {role} {e}"));
        let order=d.fitting.as_ref().unwrap();
        assert!(crate::refit::Order::role_order(gs,&format!("{q} under 100 Cr")).is_err());
        assert!(crate::refit::Order::role_order(gs,&format!("{q} in 45 minutes")).is_err());
        let text=order.itinerary(gs).unwrap();
        assert!(text.contains("Remote eligibility unconfirmed"),"{text}");
        assert!(!order.remote_only(gs));
        if role=="exploration"{
            let (name,_)=order.pending_workshops(gs).remove(0);
            let e=nexus_data::engineering::engineer_by_name(&name).unwrap();
            let q=format!("{q}. i have pinned increased fsd range with {}",name.to_lowercase());
            let pinned=crate::refit::Order::role_order(gs,&q).unwrap().fitting.unwrap();
            assert!(!pinned.remote_only(gs));
            gs.cmdr.engineers.insert(e.id,nexus_model::commander::EngineerStatus{id:e.id,name,progress:"Unlocked".into(),rank:Some(5),rank_progress:None});
            assert!(pinned.remote_only(gs),"{:?}",pinned.itinerary(gs));
            assert!(pinned.pending_workshops(gs).is_empty());
            gs.cmdr.last_login=nexus_journal::Timestamp(gs.cmdr.last_login.0+1);
            assert!(!pinned.remote_only(gs));
        }
    }
}

#[test]
fn acquisition_chain_transfer_requires_destination_storage(){
    let mut model=model_with_evidence(Some(1_000_000),true);
    let gs=model.active_mut().unwrap();
    gs.location.docked=true;
    gs.location.station=Some(Default::default());
    gs.location.station.as_mut().unwrap().market_id=70;
    let request=r#"{"timestamp":"2026-01-02T10:02:00Z","event":"FetchRemoteModule","StoredItem":"$int_refinery_size2_class1_name;","StorageSlot":3,"TransferCost":500,"TransferTime":120}"#;
    replay_line(&mut model,request);
    replay_line(&mut model,request);
    let key="int_refinery_size2_class1";
    let gs=model.active().unwrap();
    let pending=gs.fleet.pending_transfer(key).unwrap();
    assert_eq!(pending.expected.unwrap().0,pending.requested.0+120);
    assert_eq!(gs.fitting_expenses.len(),1);
    let snapshot=r#"{"timestamp":"2026-01-02T10:05:00Z","event":"StoredModules","MarketID":70,"StarSystem":"Fixture","Items":[{"Name":"int_refinery_size2_class1","StorageSlot":3,"MarketID":70,"InTransit":false}]}"#;
    replay_line(&mut model,&snapshot.replace("70","71"));
    assert!(model.active().unwrap().fleet.pending_transfer(key).is_some());
    replay_line(&mut model,&snapshot.replace("false","true"));
    assert!(model.active().unwrap().fleet.pending_transfer(key).is_some());
    replay_line(&mut model,&snapshot.replace("10:05","10:06"));
    assert!(model.active().unwrap().fleet.pending_transfer(key).is_none());
}
