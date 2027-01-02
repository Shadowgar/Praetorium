use super::*;
use crate::assistant::{
    AssistantService,
    mission::{Context, Target as Channel},
};
use crate::objectives::{AskMemory, PROPOSE, RETRIEVE, goal, tests::event};
use crate::settings::AiSettings;
use nexus_model::Model;
use std::io::{BufRead, BufReader, Read};
use std::net::TcpListener;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Only the remote model is simulated. Exercise the ordinary HTTP adapter,
/// worker, tool authorization, session accounting and offer delivery.
struct Thread {
    challenge: bool,
    repeat: bool,
    fail: bool,
    cancel: bool,
    sharing: bool,
    service: AssistantService,
    listener: TcpListener,
    settings: AiSettings,
    runtime: tokio::runtime::Runtime,
}

impl Thread {
    fn new() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let mut settings = AiSettings::default();
        settings.provider = nexus_ai::ProviderKind::Local;
        settings.base_url = format!("http://{}/v1", listener.local_addr().unwrap());
        settings.model = "fixture".into();
        settings.confirmed_tool_support = true;
        Self {
            service: AssistantService::default(),
            listener,
            challenge: false,
            repeat: false,
            fail: false,
            cancel: false,
            sharing: true,
            settings,
            runtime: tokio::runtime::Builder::new_multi_thread()
                .worker_threads(1)
                .enable_all()
                .build()
                .unwrap(),
        }
    }

    fn submit(
        &mut self,
        model: &Model,
        memory: &Memory,
        revision: i64,
        question: &str,
        proposal: bool,
    ) -> Vec<Value> {
        use crate::ai_tools::{Caller, NexusTools};
        let before = memory.clone();
        let context = Context {
            model,
            live: true,
            snapshot: Some((memory, revision)),
            plan: None,
            searches: None,
        };
        let ai = &self.settings;
        let service = &mut self.service;
        service.sync_scope(ai, model);
        service.retire_stale_mission(context, Channel::Ask);
        let prior = service.session_usage();
        let count = service.exchanges.len();
        service.submit_conversation(question.into(), Channel::Ask, context, |svc, q, id| {
            let caller = Caller::for_provider(ai.provider);
            let tools = NexusTools {
                model: Arc::new(RwLock::new(model.clone())),
                commander_scope: None,
                ask_work: None,
                db: None,
                index: Default::default(),
                rt: self.runtime.handle().clone(),
                spansh: nexus_spansh::Spansh::new(),
                routes: Default::default(),
                frontier: None,
                caller,
                budget: caller.budget(),
            };
            svc.ask(
                q,
                ai,
                false,
                tools,
                model,
                None,
                id.is_some(),
                || match id {
                    _ if !self.sharing => None,
                    Some(id) => context.shared_memory(id),
                    None => Some(AskMemory::new(memory, model.active())),
                },
                &egui::Context::default(),
            );
        });
        let mut requests = Vec::new();
        let deadline = Instant::now() + Duration::from_secs(12);
        while service.busy() || service.draining() {
            assert!(Instant::now() < deadline, "worker timeout for {question}");
            service.poll();
            let (mut socket, _) = match self.listener.accept() {
                Ok(pair) => pair,
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(5));
                    continue;
                }
                Err(e) => panic!("{e}"),
            };
            socket.set_nonblocking(false).unwrap();
            socket
                .set_read_timeout(Some(Duration::from_secs(3)))
                .unwrap();
            let mut reader = BufReader::new(&mut socket);
            let mut length = None;
            for line in reader.by_ref().lines() {
                let line = line.unwrap().to_lowercase();
                if line.is_empty() {
                    break;
                }
                if let Some(n) = line.strip_prefix("content-length: ") {
                    length = Some(n.parse().unwrap());
                }
            }
            let mut body = vec![0; length.unwrap()];
            reader.read_exact(&mut body).unwrap();
            let request: Value = serde_json::from_slice(&body).unwrap();
            let message = if request["messages"].to_string().contains("Pending proposal you previously made") {
                json!({"content":"Comparison for review only."})
            } else if self.challenge {
                if request.get("tools").is_some() {
                    let name = if self.repeat {
                        "commander"
                    } else {
                        ["commander", "exobiology_here", "fleet", "progress"][requests.len()]
                    };
                    json!({"tool_calls":[{"id":format!("t{}", requests.len()),"type":"function","function":{"name":name,"arguments":"{}"}}]})
                } else {
                    json!({"content":"Nearby targets may save time. Without current travel times I cannot verify an hourly winner."})
                }
            } else if requests.is_empty() {
                let (tool, args) = if proposal {
                    (
                        PROPOSE,
                        json!({"title":"Survey twelve systems","description":"Survey","constraints":"",
                        "criterion":{"kind":"scanned_systems","target":12}}),
                    )
                } else {
                    (RETRIEVE, json!({}))
                };
                json!({"tool_calls":[{"id":"t1","type":"function","function":{"name":tool,"arguments":args.to_string()}}]})
            } else {
                json!({"content": if proposal {"Review the survey goal."} else {"Check Target 4 before selling."}})
            };
            let final_request = request.get("tools").is_none();
            requests.push(request);
            if self.cancel && final_request {
                service.stop();
                continue;
            }
            let message = if self.fail && final_request {
                Value::Null
            } else {
                message
            };
            let reply = json!({"choices":[{"message":message}],"usage":{"prompt_tokens":50,"completion_tokens":10}}).to_string();
            write!(socket,"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{reply}",reply.len()).unwrap();
        }
        assert_eq!(service.exchanges.len(), count + 1);
        let exchange = service.exchanges.last().unwrap();
        let usage = exchange.usage.as_ref().unwrap();
        assert_eq!(usage.rounds.len(), requests.len());
        assert_eq!(
            service.session_usage(),
            (prior.0 + requests.len(), prior.1 + usage.tools_invoked)
        );
        assert_eq!(before, *memory);
        requests
    }

    fn answer(&self) -> &str {
        self.service
            .exchanges
            .last()
            .unwrap()
            .answer
            .as_ref()
            .unwrap()
            .as_ref()
            .unwrap()
    }
}

#[test]
fn recovery02_conversational_income_directives() {
    let (model, mut memory) = crate::objectives::plan::mapping_fixture();
    memory.objectives[0].draft = goal::interpret("Maximize my income.").unwrap();
    let mut thread = Thread::new();
    for (question, restricted) in [
        ("Can you maximize my income?", false),
        ("Could you help me make as much money as possible?", false),
        ("I would like you to maximize my income.", false),
        ("Can you maximize my income without doing combat?", true),
    ] {
        let requests = thread.submit(&model, &Memory::default(), 0, question, false);
        assert!(
            requests.is_empty(),
            "{question} unexpectedly needed {} model calls",
            requests.len()
        );
        let (offer, local) = thread
            .service
            .objective_offer(&model, Instant::now())
            .unwrap();
        assert!(local);
        let expected = goal::interpret(if restricted {
            "Maximize income without combat"
        } else {
            "Maximize income"
        })
        .unwrap();
        assert!(
            goal::same_income_goal(&offer.draft, &expected)
                && goal::same_income_goal(&expected, &offer.draft)
        );
        // Model the ordinary persisted review boundary before switching from
        // an empty profile to one with an already activated objective.
        let mut pending = Memory::default();
        pending.pending_plan = thread.service.objective_offer.clone();
        assert!(thread.service.sync_plan(&pending).is_none());
        assert_eq!(thread.service.objective_offer,pending.pending_plan);
        assert!(thread.service.sync_plan(&memory).is_none());
        assert!(
            thread
                .submit(&model, &memory, 1, question, false)
                .is_empty()
        );
        assert_eq!(
            thread
                .service
                .objective_offer(&model, Instant::now())
                .is_some(),
            restricted
        );
        if !restricted {
            assert!(thread.answer().contains("Continuing"));
        }
    }
}

#[test]
fn m301_compound_objective_reaches_proposal_tools_only_with_review() {
    let (model, memory) = crate::objectives::plan::mapping_fixture();
    let mut thread = Thread::new();
    let question =
        "Create an objective to engineer my distributor and find materials for this ship";
    let requests = thread.submit(&model, &memory, 1, question, true);
    assert_eq!(requests.len(), 2, "{}", thread.answer());
    assert!(
        requests[0]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .any(|t| t["function"]["name"] == PROPOSE)
    );
    assert!(
        requests[1]["messages"]
            .to_string()
            .contains("awaiting_commander_confirmation")
    );
    // This intentionally unrelated scripted reply can only produce an unapproved draft.
    assert_eq!(memory.active, Some(1));
    assert!(!memory.has_current_mission(1));
}

#[test]
fn proposal_continuity_native_to_model_and_revocation() {
    let model = crate::assistant::type11_model();
    let (_, memory) = crate::objectives::plan::mapping_fixture();
    let mut thread = Thread::new();
    let native = thread.submit(&model,&memory,1,
        "Help me engineer my Type-11 for mining. Check my current modules, engineers and materials. Calculate what I need, find feasible acquisition options, compare routes and prepare a mission for my approval.",false);
    assert!(native.is_empty());
    let pending = thread.service.objective_offer.clone().unwrap();
    let calls = thread.submit(
        &model,
        &memory,
        1,
        "Are there any alternative strategies?",
        false,
    );
    assert_eq!(calls.len(), 1);
    let context = calls[0]["messages"].to_string();
    for fact in [
        "Charge Enhanced",
        "G5",
        "Retain Super Conduits",
        "short",
        "The Dweller",
        "trader - give",
    ] {
        assert!(context.contains(fact), "{fact}: {context}");
    }
    assert!(!calls[0]["tools"].to_string().contains(RETRIEVE));
    assert!(!calls[0]["tools"].to_string().contains(PROPOSE));
    assert_eq!(thread.service.objective_offer.as_ref(), Some(&pending));
    thread.sharing = false;
    assert!(
        thread
            .submit(&model, &memory, 1, "What other options are there?", false)
            .is_empty()
    );
    assert!(thread.answer().contains("Pending proposal"));
    let generic = thread.submit(&model, &memory, 1, "What is a neutron star?", false);
    assert!(!generic.is_empty());
    assert!(
        !generic[0]["messages"]
            .to_string()
            .contains("Super Conduits")
    );
}

#[test]
fn recovery02_non_income_provider_proposal() {
    let (model, fixture) = crate::objectives::plan::mapping_fixture();
    let mut memory = Memory::default();
    memory
        .apply(
            Command::CreateActive(fixture.objectives[0].draft.clone()),
            Timestamp(1),
        )
        .unwrap();
    let mut thread = Thread::new();
    for question in [
        "Propose an objective to survey 12 systems.",
        "Can you create an objective to survey 12 systems?",
        "Fully survey 12 systems total",
    ] {
        let requests = thread.submit(&model, &memory, 1, question, true);
        assert_eq!(requests.len(), 2, "{}", thread.answer());
        assert!(
            requests[0]["tools"]
                .as_array()
                .unwrap()
                .iter()
                .any(|t| t["function"]["name"] == PROPOSE)
        );
        assert!(
            requests[1]["messages"]
                .to_string()
                .contains("awaiting_commander_confirmation")
        );
        let (offer, local) = thread
            .service
            .objective_offer(&model, Instant::now())
            .unwrap();
        assert!(!local);
        assert_eq!(offer.draft.criterion, Criterion::ScannedSystems(12));
        for accept in [false, true] {
            let mut reviewed = memory.clone();
            reviewed
                .apply(
                    Command::DecideProposal {
                        draft: offer.draft.clone(),
                        accept,
                    },
                    Timestamp(2),
                )
                .unwrap();
            assert_eq!(reviewed.active, memory.active);
            assert_eq!(reviewed.objectives.len(), 1 + usize::from(accept));
            assert_eq!(reviewed.proposals[0].accepted_objective.is_some(), accept);
        }
    }
}

#[test]
fn recovery02_continuous_gameplay() {
    let fixture = Fixture::new("continuous-ask");
    let db = fixture.db();
    let profile = db.parent().unwrap();
    let _lock = crate::lock_instance(profile).unwrap();
    offline(profile, StorageAction::InitializeV3).unwrap();
    let mut store = ProfileStore::open(&db).unwrap();
    let mut journal = Journal::new(profile);
    let scope = Scope {
        fid: "F100".into(),
        source: journal.path.parent().unwrap().to_str().unwrap().into(),
    };
    let mut update = |journal: &Journal, edit| {
        store
            .update(
                &db,
                &scope,
                edit,
                Timestamp::parse(TIME).unwrap(),
                Some(MissionContext {
                    index: &journal.index(1),
                    generation: 1,
                    more: &mut false,
                }),
                || Ok(()),
                |_| Ok(false),
            )
            .unwrap()
    };
    let mut model = Model::default();
    let mut thread = Thread::new();
    let login = json!({"event":"LoadGame","Commander":"Fixture","FID":"F100","Credits":1000});
    event(&mut model, 1, "LoadGame", &login.to_string());
    journal.write("F100", 1, login);
    let empty = update(&journal, None);
    assert!(
        thread
            .submit(
                &model,
                &empty.memory,
                empty.revision,
                "Can you maximize my income?",
                false
            )
            .is_empty()
    );
    let (offer, local) = thread
        .service
        .objective_offer(&model, Instant::now())
        .unwrap();
    assert!(local && empty.memory.active.is_none());
    let command = Command::CreateActive(offer.draft.clone());
    thread.service.dismiss_objective_offer();
    let active = update(&journal, Some((empty.revision, command)));
    let id = active.memory.active.unwrap();
    assert!(
        thread
            .submit(
                &model,
                &active.memory,
                active.revision,
                "Maximize income",
                false
            )
            .is_empty()
    );
    let mut target = choice();
    target.activity = Activity::Survey;
    let mut snapshot = update(
        &journal,
        Some((active.revision, Command::AcceptMission(id, target))),
    );
    thread.service.retire_objective_context();
    let identity = snapshot.memory.missions[0].id;
    assert!(
        thread
            .submit(
                &model,
                &snapshot.memory,
                snapshot.revision,
                "Why did you recommend that mission?",
                false
            )
            .is_empty()
    );
    assert!(thread.answer().contains("context changed"));

    let planet = |body, name| {
        json!({"event":"Scan","ScanType":"Detailed","StarSystem":"Target","SystemAddress":2,
        "BodyName":name,"BodyID":body,"PlanetClass":"Earthlike body","MassEM":1.0,
        "DistanceFromArrivalLS":40.0,"WasMapped":false,"WasDiscovered":false})
    };
    let mut answers = Vec::new();
    for (i, line) in [
        json!({"event":"FSDJump","StarSystem":"Transit","SystemAddress":3}),
        jump(),
        planet(7, "Target 3 a"),
        planet(8, "Target 4"),
        map(),
    ]
    .into_iter()
    .enumerate()
    {
        event(
            &mut model,
            2 + i as i64,
            line["event"].as_str().unwrap(),
            &line.to_string(),
        );
        journal.write("F100", line["SystemAddress"].as_u64().unwrap(), line);
        snapshot = update(&journal, None);
        assert_eq!(snapshot.memory.active, Some(id));
        assert_eq!(snapshot.memory.missions[0].id, identity);
        assert_eq!(snapshot.memory.has_current_mission(id), i < 4);
        if i < 4 {
            thread.submit(
                &model,
                &snapshot.memory,
                snapshot.revision,
                "What should I do next?",
                false,
            );
            answers.push(thread.answer().to_owned());
            let task = [Task::Arrive, Task::Survey, Task::Map, Task::Map][i];
            assert!(
                thread.answer().contains(task.label()),
                "{}",
                thread.answer()
            );
        }
        if i == 3 {
            let calls = thread.submit(
                &model,
                &snapshot.memory,
                snapshot.revision,
                "Which planet should I map next?",
                false,
            );
            assert_eq!(calls.len(), 2);
            let body = survey_body(&calls, "Target 3 a");
            assert_eq!(body["commander_mapped"], false);
            assert!(body["estimated_extra_dss_cr"].as_u64().unwrap() > 0);
        }
    }
    assert!(snapshot.memory.pending_sale(id).is_some());
    let question = "Should I map any other planets in this system before returning to sell my exploration data to maximize my income?";
    let calls = thread.submit(&model, &snapshot.memory, snapshot.revision, question, false);
    assert_eq!(calls.len(), 2, "{answers:?} {}", thread.answer());
    assert!(
        answers.iter().all(|a| a.contains("Target 3 a")),
        "{answers:?}"
    );
    assert!(
        !calls[0]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .any(|t| t["function"]["name"] == PROPOSE)
    );
    let evidence = calls[1]["messages"].as_array().unwrap().last().unwrap()["content"]
        .as_str()
        .unwrap();
    assert!(
        evidence.contains("Target 4")
            && evidence.contains("No sale confirmed")
            && evidence.contains("estimated_extra_dss_cr"),
        "{evidence}"
    );
    assert_eq!(thread.answer(), "Check Target 4 before selling.");
    assert!(
        !calls[0]["messages"]
            .to_string()
            .contains("Check Target 4 before selling.")
    );
    let mapped = survey_body(&calls, "Target 3 a");
    assert_eq!(mapped["commander_mapped"], true);
    assert!(mapped["estimated_extra_dss_cr"].is_null());
    assert!(
        survey_body(&calls, "Target 4")["estimated_extra_dss_cr"]
            .as_u64()
            .unwrap()
            > 0
    );
    assert!(
        thread
            .submit(
                &model,
                &snapshot.memory,
                snapshot.revision,
                "What have I actually earned?",
                false
            )
            .is_empty()
    );
    assert!(thread.answer().contains("No sale confirmed"));
    assert_eq!(thread.service.session_usage(), (4, 2));
    assert_eq!(
        thread.service.exchanges.first().unwrap().question,
        "Can you maximize my income?"
    );
    assert!(
        thread
            .service
            .objective_offer(&model, Instant::now())
            .is_none()
    );
}

fn survey_body(calls: &[Value], name: &str) -> Value {
    let content = calls[1]["messages"].as_array().unwrap().last().unwrap()["content"]
        .as_str()
        .unwrap();
    let evidence: Value = serde_json::from_str(content).unwrap();
    evidence["mission_evidence"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|line| serde_json::from_str::<Value>(line.as_str()?).ok())
        .find(|body| body["body"] == name)
        .unwrap_or_else(|| panic!("Missing {name} in {content}"))
}

const CHALLENGE: &str = "Why would you recommend mapping A 5 first when I'm currently near B 4? Wouldn't mapping the nearby planets first maximize my income per hour?";

#[test]
fn recovery02_mapping_challenge_synthesizes_on_fourth_request() {
    let (model, mut memory) = crate::objectives::plan::mapping_fixture();
    memory.objectives[0].draft = goal::interpret("Maximize income").unwrap();
    let mut thread = Thread::new();
    thread.settings.usage_limits.question_requests = 4;
    thread.submit(&model, &memory, 1, "Which planet should I map next?", false);
    thread.challenge = true;
    let requests = thread.submit(&model, &memory, 1, CHALLENGE, false);
    let exchange = thread.service.exchanges.last().unwrap();
    let usage = exchange.usage.as_ref().unwrap();
    assert_eq!((requests.len(), usage.tools_invoked), (4, 3));
    assert!(
        requests[3].get("tools").is_none(),
        "fourth round offered tools: {:?}",
        exchange.answer
    );
    assert!(thread.answer().contains("cannot verify"));
    assert_eq!(usage.totals().input_tokens, Some(200));
    assert_eq!(usage.totals().output_tokens, Some(40));
    assert!(usage.tools_offered.unwrap() > 0);
    let prompt = requests[0]["messages"].to_string();
    assert!(prompt.contains("estimated_extra_dss_cr") && prompt.contains("Check Target 4"));
    assert!(!prompt.contains("mission_evidence"));
    assert!(
        requests[3]["messages"][0]["content"]
            .as_str()
            .unwrap()
            .contains("identify missing information")
    );
    assert!(requests[3].get("tool_choice").is_none());
    assert_eq!(
        requests[3]["messages"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|m| m["role"] == "tool")
            .count(),
        3
    );
    assert!(
        !requests[0]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .any(|t| matches!(
                t["function"]["name"].as_str(),
                Some(PROPOSE | "journal_search")
            ))
    );
}

#[test]
fn recovery02_synthesis_session_and_question_limits() {
    let (model, memory) = crate::objectives::plan::mapping_fixture();
    for (question, session, expected) in [(1, 8, 1), (4, 1, 1), (4, 2, 2), (4, 0, 0), (0, 8, 0)] {
        let mut thread = Thread::new();
        thread.challenge = true;
        thread.settings.usage_limits.question_requests = question;
        thread.settings.usage_limits.session_requests = session;
        let calls = thread.submit(&model, &memory, 1, CHALLENGE, false);
        assert_eq!(calls.len(), expected);
        let exchange = thread.service.exchanges.last().unwrap();
        if expected == 0 {
            assert!(
                exchange
                    .answer
                    .as_ref()
                    .unwrap()
                    .as_ref()
                    .unwrap_err()
                    .contains("model requests")
            );
            assert_eq!(thread.service.session_usage(), (0, 0));
        } else {
            assert!(calls.last().unwrap().get("tools").is_none());
            assert_eq!(thread.service.session_usage(), (expected, expected - 1));
            assert!(thread.answer().contains("Without current travel times"));
        }
    }
}

#[test]
fn recovery02_synthesis_repeats_errors_and_stop() {
    let (model, memory) = crate::objectives::plan::mapping_fixture();
    for (fail, cancel) in [(false, false), (true, false), (false, true)] {
        let mut thread = Thread::new();
        thread.challenge = true;
        thread.repeat = true;
        thread.fail = fail;
        thread.cancel = cancel;
        let calls = thread.submit(&model, &memory, 1, CHALLENGE, false);
        assert_eq!(calls.len(), 3);
        assert!(calls[2].get("tools").is_none());
        assert!(
            calls[2]["messages"]
                .to_string()
                .contains("identical tool call")
        );
        assert_eq!(thread.service.session_usage(), (3, 1));
        let exchange = thread.service.exchanges.last().unwrap();
        if cancel {
            assert!(exchange.stopped && exchange.answer.is_none());
        } else if fail {
            assert!(exchange.answer.as_ref().unwrap().is_err());
            assert_eq!(
                exchange.usage.as_ref().unwrap().totals().output_tokens,
                Some(30)
            );
        } else {
            assert!(thread.answer().contains("cannot verify"));
        }
    }
}

#[test]
fn recovery02_survey_reuse_requires_fresh_scope_and_consent() {
    for revoke in [false, true] {
        let (model, mut memory) = crate::objectives::plan::mapping_fixture();
        memory.objectives[0].draft = goal::interpret("Maximize income").unwrap();
        let mut thread = Thread::new();
        thread.submit(&model, &memory, 1, "Which planet should I map next?", false);
        thread.challenge = true;
        thread.settings.usage_limits.session_requests = 3;
        thread.sharing = !revoke;
        let calls = thread.submit(
            &model,
            &memory,
            if revoke { 1 } else { 2 },
            CHALLENGE,
            false,
        );
        assert_eq!(calls.len(), 1);
        assert!(calls[0].get("tools").is_none());
        let prompt = calls[0]["messages"].to_string();
        assert!(!prompt.contains("estimated_extra_dss_cr") && !prompt.contains("Check Target 4"));
        assert!(
            thread
                .submit(&model, &memory, 2, CHALLENGE, false)
                .is_empty()
        );
        assert_eq!(thread.service.session_usage(), (3, 1));
    }
}

#[test]
fn prospective_income_question_stays_local_and_does_not_activate_a_goal() {
    let (model, mut memory) = crate::objectives::plan::mapping_fixture();
    memory.objectives[0].draft = goal::interpret("Maximize income").unwrap();
    let mut thread = Thread::new();
    for snapshot in [&Memory::default(), &memory] {
        let q = "How can I maximize my income without combat?";
        assert!(thread.submit(&model, snapshot, 1, q, false).is_empty());
        let text = thread.answer();
        assert!(text.contains("Prospective trips") && text.contains("Trading")
            && text.contains("Mining") && text.contains("Exploration")
            && text.contains("Exobiology")
            && !text.lines().any(|line| line.starts_with("Combat") || line.contains(". Combat ·")), "{text}");
        assert!(thread.service.objective_offer(&model, Instant::now()).is_none());
    }
}
