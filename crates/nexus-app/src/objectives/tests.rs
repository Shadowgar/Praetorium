use super::store::{Error, Scope, Store};
use super::*;
use nexus_journal::{EventCtx, events::Event};
use nexus_model::{Alerts, Model};
use rusqlite::{Connection, params};
use serde_json::json;
use std::path::PathBuf;

mod assessment;

pub(crate) fn reopen_checklist(command: Command) -> Draft {
    let fixture = Fixture::new("editor-checklist");
    let owner = scope("F1", "editor");
    let mut store = Store::open(&fixture.db()).unwrap();
    store.update(&owner, Some((0, command)), Timestamp(100), |_| Ok(false)).unwrap();
    drop(store);
    let mut reopened = Store::open(&fixture.db()).unwrap();
    let memory = reopened.update(&owner, None, Timestamp(101), |_| Ok(false)).unwrap().memory;
    assert_eq!(memory.objectives.len(), 1);
    assert_eq!(memory.active, Some(memory.objectives[0].id));
    memory.objectives[0].draft.clone()
}

mod retrieval;

pub(super) struct Fixture(PathBuf);

impl Fixture {
    pub(super) fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "praetorium-objectives-{}-{name}",
            std::process::id()
        ));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }

    pub(super) fn db(&self) -> PathBuf {
        self.0.join("objectives.sqlite3")
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub(super) fn scope(fid: &str, source: &str) -> Scope {
    Scope {
        fid: fid.into(),
        source: source.into(),
    }
}

pub(super) fn draft(title: &str, criterion: Criterion) -> Draft {
    Draft {
        title: title.into(),
        criterion,
        ..Draft::default()
    }
}

pub(super) fn event(model: &mut Model, at: i64, name: &str, line: &str) {
    let ctx = EventCtx {
        ts: Timestamp(at),
        name,
        line,
        live: false,
    };
    model.apply(
        &ctx,
        &Event::parse(name, line).unwrap(),
        &mut Alerts::disabled(),
    );
}

#[test]
fn restart_keeps_objective_evidence_and_isolates_commander_and_source() {
    let fixture = Fixture::new("restart");
    let owner = scope("F1", "primary");
    let at = Timestamp(100);
    let mut store = Store::open(&fixture.db()).unwrap();
    let save = |store: &mut Store, revision, edit| {
        store
            .update(&owner, Some((revision, edit)), at, |_| Ok(false))
            .unwrap()
    };
    let recorded = save(
        &mut store,
        0,
        Command::Create(draft("DIFF-02 flight practice", Criterion::Manual(5))),
    );
    let id = recorded.memory.objectives[0].id;
    let selected = save(&mut store, recorded.revision, Command::Select(id));
    let progress = save(&mut store, selected.revision, Command::Report(id, 2));
    let saved = save(
        &mut store,
        progress.revision,
        Command::SaveNote(Note {
            id: 0,
            kind: NoteKind::Decision,
            text: "Practice near Sol".into(),
            share_with_ask: true,
        }),
    );
    drop(store);

    let mut store = Store::open(&fixture.db()).unwrap();
    let restored = store.update(&owner, None, at, |_| Ok(false)).unwrap();
    assert_eq!(restored.revision, saved.revision);
    assert_eq!(restored.memory.active, Some(id));
    let objective = restored.memory.objective(id).unwrap();
    assert_eq!(objective.progress.as_ref().unwrap().confirmed, 2);
    assert_eq!(
        objective.progress.as_ref().unwrap().source,
        EvidenceKind::CommanderReport
    );
    assert_eq!(objective.history.len(), 3);
    assert_eq!(restored.memory.notes[0].text, "Practice near Sol");
    let ask = AskMemory::new(&restored.memory, None);
    let result = ask.call(RETRIEVE, &json!({})).unwrap();
    assert_active_flight_practice(&result);
    owner_question_uses_persisted_progress_and_evidence(ask);
    for other in [scope("F2", "primary"), scope("F1", "alternate")] {
        assert!(
            store
                .update(&other, None, at, |_| Ok(false))
                .unwrap()
                .memory
                .objectives
                .is_empty()
        );
    }
    let paused = save(
        &mut store,
        restored.revision,
        Command::SetStatus(id, Status::Paused),
    );
    assert_eq!(paused.memory.active, None);
    assert!(matches!(
        store.update(
            &owner,
            Some((paused.revision, Command::Report(id, 9))),
            at,
            |_| Ok(false)
        ),
        Err(Error::Rejected(_))
    ));
    let resumed = save(
        &mut store,
        paused.revision,
        Command::SetStatus(id, Status::Running),
    );
    let completed = save(
        &mut store,
        resumed.revision,
        Command::SetStatus(id, Status::Completed),
    );
    assert!(matches!(
        store.update(
            &owner,
            Some((paused.revision, Command::Delete(id))),
            at,
            |_| Ok(false)
        ),
        Err(Error::Rejected(_))
    ));
    save(&mut store, completed.revision, Command::Delete(id));
    drop(store);
    let mut store = Store::open(&fixture.db()).unwrap();
    let deleted = store.update(&owner, None, at, |_| Ok(false)).unwrap();
    assert!(deleted.memory.objectives.is_empty() && deleted.memory.active.is_none());
    assert_eq!(deleted.memory.notes.len(), 1);
    assert!(matches!(
        store.update(&owner, Some((-1, Command::ResetScope)), at, |_| Ok(false)),
        Err(Error::Rejected(_))
    ));
    assert!(matches!(
        store.update(
            &owner,
            Some((deleted.revision, Command::ResetScope)),
            at,
            |_| Err("Source was retired".into())
        ),
        Err(Error::Rejected(_))
    ));
    assert_eq!(
        store
            .update(&owner, None, at, |_| Ok(false))
            .unwrap()
            .memory
            .notes
            .len(),
        1
    );
}

#[test]
fn startup_routes_worker_through_v1_v2_and_verified_rollback() {
    use parking_lot::RwLock;
    use std::ffi::OsString;
    use std::path::Path;
    use std::sync::{Arc, mpsc};
    use std::time::{Duration, Instant};

    let fixture = Fixture::new("worker-startup");
    let profile = fixture.0.canonicalize().unwrap();
    let active = profile.join(store::OBJECTIVE_DB);
    let source = profile.join("synthetic-journals");
    let alternate = profile.join("other-synthetic-journals");
    let offline = |action: &str| {
        storage_cli(&[
            OsString::from("--objective-storage"),
            OsString::from(action),
            profile.clone().into_os_string(),
        ])
    };
    let version = || {
        Connection::open(&active)
            .unwrap()
            .pragma_query_value(None, "user_version", |row| row.get::<_, i32>(0))
            .unwrap()
    };
    let live = Arc::new(RwLock::new(Model::default()));
    let load = |fid: &str| {
        event(
            &mut live.write(),
            100,
            "LoadGame",
            &json!({"FID": fid, "Commander": fid}).to_string(),
        );
    };
    load("F1");
    let start = || {
        let lock = crate::lock_instance(&profile).unwrap();
        let (wake, ready) = mpsc::channel();
        let service = ObjectiveService::start(&profile, true, move || {
            let _ = wake.send(());
        });
        (lock, service, ready)
    };
    let read = |service: &mut ObjectiveService, ready: &mpsc::Receiver<()>, source: &Path| {
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            let model = live.read();
            service.tick(Some(source), &live, &model, Instant::now());
            assert!(service.issue().is_none(), "{:?}", service.issue());
            if let Some(memory) = service.local_memory(&model) {
                return memory.clone();
            }
            drop(model);
            ready
                .recv_timeout(deadline.saturating_duration_since(Instant::now()))
                .unwrap();
        }
    };
    let submit = |service: &mut ObjectiveService, command| {
        assert!(service.submit(command, &live, &live.read()));
    };
    assert_eq!(offline("migrate"), Some(2));
    assert!(!active.exists());
    {
        let (_lock, mut service, ready) = start();
        assert!(read(&mut service, &ready, &source).objectives.is_empty());
        assert_eq!(version(), 1);
        let mut goal = draft("Synthetic startup", Criterion::Manual(5));
        goal.steps.push(Step {
            text: "Check instruments".into(),
            milestone: false,
            done: false,
        });
        submit(&mut service, Command::CreateActive(goal));
        let memory = read(&mut service, &ready, &source);
        let id = memory.objectives[0].id;
        assert_eq!(memory.active, Some(id));
        submit(&mut service, Command::SetStepDone(id, 0, true));
        assert!(service.busy());
        assert!(!service.submit(Command::SetStepDone(id, 0, false), &live, &live.read()));
        let checked = read(&mut service, &ready, &source);
        assert!(checked.objective(id).unwrap().draft.steps[0].done);
        assert!(checked.objective(id).unwrap().progress.is_none());
        submit(
            &mut service,
            Command::SaveNote(Note {
                id: 0,
                kind: NoteKind::Preference,
                text: "Synthetic private note".into(),
                share_with_ask: false,
            }),
        );
        assert_eq!(read(&mut service, &ready, &source).notes.len(), 1);
        assert_eq!(offline("migrate"), Some(2));
        assert_eq!(version(), 1);
    }
    assert_eq!(offline("recover"), Some(2));
    assert_eq!(version(), 1);
    assert_eq!(offline("migrate"), Some(0));
    assert_eq!(version(), 2);
    {
        let (_lock, mut service, ready) = start();
        let memory = read(&mut service, &ready, &source);
        let id = memory.active.unwrap();
        assert_eq!(memory.notes[0].text, "Synthetic private note");
        assert!(memory.objective(id).unwrap().draft.steps[0].done);
        let mut native = crate::assistant::AssistantService::default();
        let settings = crate::settings::AiSettings::default();
        assert!(!settings.is_ready());
        let model = live.read();
        native.sync_scope(&settings, &model);
        native.submit_question(
            "What is my active objective?".into(),
            &model,
            false,
            service.local_snapshot(&model),
            |_, _| panic!("active objective should be answered locally"),
        );
        let exchange = native.exchanges.last().unwrap();
        assert!(
            exchange
                .answer
                .as_ref()
                .unwrap()
                .as_ref()
                .unwrap()
                .contains("Synthetic startup")
        );
        assert!(exchange.usage.as_ref().unwrap().provider.is_none());
        native.submit_question(
            "Show local preferences about synthetic".into(),
            &model,
            false,
            service.local_snapshot(&model),
            |_, _| panic!("private notes should be answered locally"),
        );
        let exchange = native.exchanges.last().unwrap();
        assert!(
            exchange
                .answer
                .as_ref()
                .unwrap()
                .as_ref()
                .unwrap()
                .contains("Synthetic private note")
        );
        assert!(exchange.usage.as_ref().unwrap().rounds.is_empty());
        drop(model);
        let ask = service.ask_memory(&live.read());
        let result = ask
            .call(RETRIEVE, &json!({"memory_query": "Synthetic private note"}))
            .unwrap();
        assert_eq!(result["active_status"], "found");
        assert!(!result.to_string().contains("Synthetic private note"));
        submit(&mut service, Command::Report(id, 3));
        let memory = read(&mut service, &ready, &source);
        assert_eq!(
            memory
                .objective(id)
                .unwrap()
                .progress
                .as_ref()
                .unwrap()
                .confirmed,
            3
        );
        assert!(read(&mut service, &ready, &alternate).objectives.is_empty());
        load("F2");
        assert!(!service.submit(Command::SetStepDone(id, 0, false), &live, &live.read()));
        assert!(read(&mut service, &ready, &source).notes.is_empty());
        load("F1");
        assert_eq!(read(&mut service, &ready, &source).active, Some(id));
    }
    {
        let (_lock, mut service, ready) = start();
        let memory = read(&mut service, &ready, &source);
        let id = memory.active.unwrap();
        assert_eq!(
            memory
                .objective(id)
                .unwrap()
                .progress
                .as_ref()
                .unwrap()
                .confirmed,
            3
        );
        submit(&mut service, Command::Report(id, 4));
        assert_eq!(
            read(&mut service, &ready, &source)
                .objective(id)
                .unwrap()
                .progress
                .as_ref()
                .unwrap()
                .confirmed,
            4
        );
    }
    assert_eq!(offline("rollback-original"), Some(2));
    assert_eq!(version(), 2);
    assert_eq!(offline("export"), Some(0));
    assert_eq!(offline("rollback-latest"), Some(0));
    assert_eq!(version(), 1);
    let before = std::fs::read(&active).unwrap();
    {
        let (_lock, mut service, ready) = start();
        let memory = read(&mut service, &ready, &source);
        let id = memory.active.unwrap();
        assert_eq!(
            memory
                .objective(id)
                .unwrap()
                .progress
                .as_ref()
                .unwrap()
                .confirmed,
            4
        );
        assert!(service.read_only_notice().is_some());
        assert!(memory.objective(id).unwrap().draft.steps[0].done);
        assert!(!service.submit(Command::SetStepDone(id, 0, false), &live, &live.read()));
        assert!(!service.submit(Command::Report(id, 5), &live, &live.read()));
    }
    assert_eq!(std::fs::read(&active).unwrap(), before);
    assert_eq!(offline("recover"), Some(0));
    assert_eq!(version(), 1);
}

fn assert_active_flight_practice(result: &serde_json::Value) {
    assert_eq!(result["active_status"], "found");
    let objective = &result["objective"];
    assert_eq!(objective["title"], "DIFF-02 flight practice");
    assert_eq!(objective["criterion"], json!({"kind":"manual","target":5}));
    assert_eq!(objective["progress"]["confirmed"], 2);
    assert_eq!(objective["progress"]["source"], "commander_report");
    assert_eq!(objective["progress"]["observed_at"], json!(Timestamp(100)));
    assert_eq!(objective["evidence_status"], "available");
}

fn owner_question_uses_persisted_progress_and_evidence(memory: AskMemory) {
    use nexus_ai::{AiError, Backend, Reply, ToolCall, ToolHost, ToolSpec, Turn};
    use serde_json::Value;
    use std::sync::atomic::AtomicBool;
    use std::time::{Duration, Instant};

    const QUESTION: &str =
        "What is my active objective, how much progress have I made, and how do you know?";

    struct Fixture(AskMemory);
    impl ToolHost for Fixture {
        fn tools(&self) -> Vec<ToolSpec> {
            self.0.specs().collect()
        }

        fn call(&self, name: &str, args: &Value) -> Outcome<Value> {
            self.0.call(name, args)
        }
    }
    impl Backend for Fixture {
        fn complete(&self, _: &str, tools: &[ToolSpec], turns: &[Turn]) -> Result<Reply, AiError> {
            assert!(tools.iter().any(|tool| tool.name == RETRIEVE));
            assert!(matches!(&turns[0], Turn::User(question) if question == QUESTION));
            let mut reply = Reply {
                text: String::new(),
                calls: Vec::new(),
                raw: Value::Null,
                usage: Default::default(),
                truncated: false,
            };
            if let Some(Turn::ToolResult {
                content, is_error, ..
            }) = turns.last()
            {
                assert!(!is_error);
                let result = serde_json::from_str(content).unwrap();
                assert_active_flight_practice(&result);
                assert_eq!(result["memory_status"], "found");
                assert!(result["notes"].as_array().unwrap().is_empty());
                reply.text =
                    "DIFF-02 flight practice is at 2 of 5, based on your Commander report.".into();
            } else {
                // Exercise the formerly ambiguous notes query even though the question asks about the active goal.
                reply.calls.push(ToolCall {
                    id: "objective-call".into(),
                    name: RETRIEVE.into(),
                    args: json!({"memory_query":"DIFF-02 flight practice"}),
                });
            }
            Ok(reply)
        }
    }
    let fixture = Fixture(memory);
    let answer = nexus_ai::ask(
        &fixture,
        nexus_ai::SYSTEM_PROMPT,
        &fixture,
        &mut Vec::new(),
        QUESTION.into(),
        &AtomicBool::new(false),
        Instant::now() + Duration::from_secs(5),
        |_| {},
    )
    .unwrap();
    assert_eq!(answer.tools_used, [RETRIEVE]);
}

#[test]
fn damaged_row_requires_explicit_scoped_reset_and_unknown_database_is_preserved() {
    let fixture = Fixture::new("damage");
    let owner = scope("F1", "primary");
    let other = scope("F2", "primary");
    let at = Timestamp(100);
    let mut store = Store::open(&fixture.db()).unwrap();
    for scope in [&owner, &other] {
        store
            .update(
                scope,
                Some((0, Command::Create(draft("Keep", Criterion::Manual(1))))),
                at,
                |_| Ok(false),
            )
            .unwrap();
    }
    drop(store);
    let raw = Connection::open(fixture.db()).unwrap();
    raw.execute(
        "UPDATE objective_memory SET data = ?1 WHERE fid = ?2",
        params![&b"broken"[..], owner.fid],
    )
    .unwrap();
    drop(raw);
    let mut store = Store::open(&fixture.db()).unwrap();
    assert!(matches!(
        store.update(&owner, None, at, |_| Ok(false)),
        Err(Error::DamagedScope)
    ));
    assert!(matches!(
        store.update(
            &owner,
            Some((1, Command::ResetNotesAndHistory)),
            at,
            |_| Ok(false)
        ),
        Err(Error::DamagedScope)
    ));
    let reset = store
        .update(&owner, Some((-1, Command::ResetScope)), at, |_| Ok(false))
        .unwrap();
    assert!(reset.memory.objectives.is_empty());
    assert_eq!(
        store
            .update(&other, None, at, |_| Ok(false))
            .unwrap()
            .memory
            .objectives
            .len(),
        1
    );
    drop(store);

    let broken = fixture.0.join("broken.sqlite3");
    let bytes = b"corrupted SQLite header fixture";
    std::fs::write(&broken, bytes).unwrap();
    assert!(matches!(Store::open(&broken), Err(Error::Storage(_))));
    assert_eq!(std::fs::read(&broken).unwrap(), bytes);
    let raw = Connection::open(fixture.db()).unwrap();
    raw.pragma_update(None, "user_version", 99).unwrap();
    drop(raw);
    assert!(matches!(Store::open(&fixture.db()), Err(Error::Storage(_))));
    let raw = Connection::open(fixture.db()).unwrap();
    let version: i32 = raw
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap();
    assert_eq!(version, 99);
    let integrity: String = raw
        .pragma_query_value(None, "integrity_check", |row| row.get(0))
        .unwrap();
    assert_eq!(integrity, "ok");
}

#[test]
fn deterministic_gameplay_uses_owned_evidence_and_ignores_duplicate_progress() {
    let mut model = Model::default();
    event(&mut model, 1, "Commander", r#"{"Name":"Test"}"#);
    event(
        &mut model,
        2,
        "FSSAllBodiesFound",
        r#"{"SystemName":"Old","SystemAddress":99,"Count":1}"#,
    );
    let sale = r#"{"MarketID":1,"BioData":[{"Species":"species","Value":500,"Bonus":100}]}"#;
    event(&mut model, 3, "SellOrganicData", sale);
    event(&mut model, 4, "Commander", r#"{"Name":"Test","FID":"F1"}"#);
    assert_eq!(model.verified_fid(), Some("F1"));
    let game = model.active().unwrap();
    assert!(evaluate(&Criterion::CreditBalance(1), game).is_none());
    assert_eq!(
        evaluate(&Criterion::ScannedSystems(1), game)
            .unwrap()
            .confirmed,
        0
    );
    assert_eq!(
        evaluate(&Criterion::ExobiologyEarnings(1), game)
            .unwrap()
            .confirmed,
        0
    );
    event(
        &mut model,
        10,
        "LoadGame",
        r#"{"Commander":"Test","FID":"F1","Credits":1000}"#,
    );
    event(
        &mut model,
        11,
        "Location",
        r#"{"StarSystem":"Sol","SystemAddress":10477373803}"#,
    );
    let scan = r#"{"SystemName":"Sol","SystemAddress":10477373803,"Count":3}"#;
    event(&mut model, 12, "FSSAllBodiesFound", scan);
    event(&mut model, 13, "FSSAllBodiesFound", scan);
    event(&mut model, 14, "SellOrganicData", sale);
    event(&mut model, 14, "SellOrganicData", sale);
    event(
        &mut model,
        15,
        "SellOrganicData",
        r#"{"MarketID":1,"BioData":[]}"#,
    );
    let mut memory = Memory::default();
    let at = Timestamp(16);
    for (name, criterion) in [
        ("Credit", Criterion::CreditBalance(1200)),
        ("Exploration", Criterion::ScannedSystems(2)),
        ("Biology", Criterion::ExobiologyEarnings(1000)),
        ("Travel", Criterion::Destination("sol".into())),
    ] {
        memory
            .apply(Command::Create(draft(name, criterion)), at)
            .unwrap();
    }
    assert!(memory.observe(at, model.active().unwrap()));
    assert_eq!(
        memory
            .objectives
            .iter()
            .map(|o| o.progress.as_ref().unwrap().confirmed)
            .collect::<Vec<_>>(),
        [1000, 1, 600, 1]
    );
    assert!(!memory.observe(Timestamp(17), model.active().unwrap()));
    assert!(memory.objectives.iter().all(|o| o.history.len() == 2));
    model.begin_journal_session(Timestamp(18));
    assert!(model.verified_fid().is_none());
    event(
        &mut model,
        19,
        "Commander",
        r#"{"Name":"Other","FID":"F2"}"#,
    );
    assert!(
        evaluate(
            &Criterion::Destination("Sol".into()),
            model.active().unwrap()
        )
        .is_none()
    );
}

#[test]
fn destination_progress_clears_across_sessions_and_restores_with_arrivals() {
    let fixture = Fixture::new("destination");
    let owner = scope("F1", "primary");
    let mut store = Store::open(&fixture.db()).unwrap();
    let mut model = Model::default();
    let login = r#"{"Commander":"Test","FID":"F1"}"#;
    let sol = r#"{"StarSystem":"Sol","SystemAddress":10477373803}"#;
    event(&mut model, 1, "LoadGame", login);
    event(&mut model, 2, "Location", sol);

    let mut revision = 0;
    let mut save = |store: &mut Store, model: &Model, at, command: Option<Command>| {
        let snapshot = store
            .update(
                &owner,
                command.map(|command| (revision, command)),
                Timestamp(at),
                |memory| Ok(memory.observe(Timestamp(at), model.active().unwrap())),
            )
            .unwrap();
        revision = snapshot.revision;
        snapshot
    };
    for title in ["Running travel", "Paused travel", "Completed travel"] {
        save(
            &mut store,
            &model,
            3,
            Some(Command::Create(draft(
                title,
                Criterion::Destination("Sol".into()),
            ))),
        );
    }
    let frozen = save(
        &mut store,
        &model,
        4,
        Some(Command::SetStatus(2, Status::Paused)),
    );
    assert_eq!(frozen.memory.objective(2).unwrap().status, Status::Paused);
    let previous = save(
        &mut store,
        &model,
        5,
        Some(Command::SetStatus(3, Status::Completed)),
    );

    event(&mut model, 6, "LoadGame", login);
    assert_eq!(model.verified_fid(), Some("F1"));
    let lookup = |memory: &Memory, model: &Model, title| {
        AskMemory::new(memory, model.active())
            .call(ask::RETRIEVE, &json!({"title": title}))
            .unwrap()["objective"]
            .clone()
    };
    // Reads must already reflect the live session while the worker snapshot still has old evidence.
    let unavailable = lookup(&previous.memory, &model, "Running travel");
    assert_eq!(unavailable["progress"], json!(null));
    assert_eq!(unavailable["evidence_status"], "unavailable");
    assert_eq!(
        unavailable["progress_unavailable_reason"],
        Objective::ARRIVAL_UNAVAILABLE
    );

    let missing = save(&mut store, &model, 7, None);
    assert!(missing.revision > previous.revision);
    let running = missing.memory.objective(1).unwrap();
    assert!(running.progress.is_none());
    assert!(matches!(
        &running.history.last().unwrap().change,
        HistoryKind::Progress(progress)
            if progress.confirmed == 1 && progress.observed_at == Some(Timestamp(2))
    ));
    assert_eq!(
        lookup(&missing.memory, &model, "Paused travel")["progress"]["confirmed"],
        1
    );
    assert_eq!(
        lookup(&missing.memory, &model, "Completed travel")["progress"]["confirmed"],
        1
    );

    drop(store);
    let mut store = Store::open(&fixture.db()).unwrap();
    let still_missing = save(&mut store, &model, 8, None);
    assert_eq!(still_missing.revision, missing.revision);
    assert!(
        still_missing
            .memory
            .objective(1)
            .unwrap()
            .progress
            .is_none()
    );

    event(
        &mut model,
        9,
        "Location",
        r#"{"StarSystem":"Achenar","SystemAddress":1}"#,
    );
    let elsewhere = save(&mut store, &model, 10, None);
    assert_eq!(
        elsewhere
            .memory
            .objective(1)
            .unwrap()
            .progress
            .as_ref()
            .unwrap()
            .confirmed,
        0
    );
    assert_eq!(
        lookup(&elsewhere.memory, &model, "Running travel")["progress"]["confirmed"],
        0
    );
    event(&mut model, 11, "Location", sol);
    let restored = save(&mut store, &model, 12, None);
    let progress = restored
        .memory
        .objective(1)
        .unwrap()
        .progress
        .as_ref()
        .unwrap();
    assert_eq!(progress.confirmed, 1);
    assert_eq!(progress.observed_at, Some(Timestamp(11)));
    assert_eq!(progress.source, EvidenceKind::JournalArrival);
    assert_eq!(
        lookup(&restored.memory, &model, "Running travel")["progress"]["confirmed"],
        1
    );
    assert_eq!(restored.memory.objective(1).unwrap().history.len(), 4);
}

#[test]
fn ask_returns_bounded_consented_data_and_cannot_save_or_accept() {
    let mut memory = Memory::default();
    let at = Timestamp(100);
    memory
        .apply(
            Command::Create(draft("Public title", Criterion::CreditBalance(20))),
            at,
        )
        .unwrap();
    memory
        .apply(
            Command::Create(draft("Other title", Criterion::Manual(1))),
            at,
        )
        .unwrap();
    memory
        .apply(Command::Select(memory.objectives[0].id), at)
        .unwrap();
    for (text, share_with_ask) in [
        ("Prefer a blue ship", true),
        ("Prefer my private plan", false),
    ] {
        memory
            .apply(
                Command::SaveNote(Note {
                    id: 0,
                    kind: NoteKind::Preference,
                    text: text.into(),
                    share_with_ask,
                }),
                at,
            )
            .unwrap();
    }
    let ask = AskMemory::new(&memory, None);
    let result = ask
        .call(
            RETRIEVE,
            &json!({"title":"Public title","memory_query":"prefer"}),
        )
        .unwrap();
    assert_eq!(result["objective"]["title"], "Public title");
    assert_eq!(result["active_status"], "not_requested");
    assert_eq!(result["title_status"], "found");
    assert_eq!(result["memory_status"], "found");
    assert_eq!(result["objective"]["evidence_status"], "unavailable");
    assert_eq!(result["notes"].as_array().unwrap().len(), 1);
    assert_eq!(
        ask.call(RETRIEVE, &json!({})).unwrap()["objective"]["title"],
        "Public title"
    );
    let notes_only = ask
        .call(RETRIEVE, &json!({"active":false,"memory_query":"prefer"}))
        .unwrap();
    assert_eq!(notes_only["active_status"], "not_requested");
    assert_eq!(notes_only["notes"].as_array().unwrap().len(), 1);
    assert!(notes_only.get("objective").is_none());
    let combined = ask
        .call(RETRIEVE, &json!({"active":true,"memory_query":"prefer"}))
        .unwrap();
    assert_eq!(combined["active_status"], "found");
    assert_eq!(combined["objective"]["title"], "Public title");
    assert_eq!(combined["notes"], notes_only["notes"]);
    let missed_title = ask
        .call(
            RETRIEVE,
            &json!({"title":"Missing","memory_query":"prefer"}),
        )
        .unwrap();
    assert_eq!(missed_title["active_status"], "not_requested");
    assert_eq!(missed_title["title_status"], "title_not_found");
    assert_eq!(missed_title["notes"], notes_only["notes"]);
    assert!(missed_title.get("objective").is_none());
    let empty = AskMemory::new(&Memory::default(), None);
    assert_eq!(
        empty.call(RETRIEVE, &json!({})).unwrap()["active_status"],
        "no_active_objective"
    );
    for reason in ["scope_not_ready", "storage_not_ready"] {
        let unavailable = AskMemory::unavailable(reason);
        assert_eq!(
            unavailable
                .specs()
                .map(|tool| tool.name)
                .collect::<Vec<_>>(),
            [RETRIEVE]
        );
        let result = unavailable
            .call(RETRIEVE, &json!({"memory_query":"prefer"}))
            .unwrap();
        assert_eq!(result["storage_status"], reason);
        assert_eq!(result["active_status"], "unavailable");
        assert_eq!(result["memory_status"], "unavailable");
        assert!(result.get("objective").is_none());
    }
    assert!(ask.call(RETRIEVE, &json!({"active":"true"})).is_err());
    assert!(
        ask.call(RETRIEVE, &json!({"active":true,"title":"Public title"}))
            .is_err()
    );
    assert!(!result.to_string().contains("Other title"));
    assert!(!result.to_string().contains("private plan"));
    let private_query = ask
        .call(
            RETRIEVE,
            &json!({"active":false,"memory_query":"private plan"}),
        )
        .unwrap();
    assert!(!private_query.to_string().contains("Prefer my private plan"));
    assert!(ask.call(RETRIEVE, &json!({"dump_all":true})).is_err());
    assert!(
        ask.call(RETRIEVE, &json!({"memory_query":"a".repeat(3000)}))
            .is_err()
    );
    assert!(ask.call("accept_objective", &json!({})).is_err());
    let candidate = json!({
        "title":"Inspect Sol","description":"Travel to check the area","constraints":"",
        "criterion":{"kind":"destination","target":"Sol"}
    });
    let mut invalid = candidate.clone();
    invalid["confirm"] = json!(true);
    assert!(ask.call(PROPOSE, &invalid).is_err());
    invalid = candidate.clone();
    invalid["criterion"]["confirm"] = json!(true);
    assert!(ask.call(PROPOSE, &invalid).is_err());
    invalid = candidate.clone();
    invalid["description"] = json!("Bearer synthetic-credential");
    assert!(ask.call(PROPOSE, &invalid).is_err());
    assert!(ask.call(PROPOSE, &candidate).is_ok());
    assert!(ask.call(PROPOSE, &candidate).is_err());
    assert_eq!(memory.objectives.len(), 2);
    let active = memory.active;
    assert!(active.is_some());
    let staged = ask.staged.lock().take().unwrap().draft;
    memory
        .apply(
            Command::DecideProposal {
                draft: staged.clone(),
                accept: false,
            },
            at,
        )
        .unwrap();
    assert_eq!(memory.objectives.len(), 2);
    assert_eq!(memory.proposals[0].accepted_objective, None);
    assert_eq!(memory.active, active);
    assert_eq!(
        AskMemory::new(&memory, None)
            .call(RETRIEVE, &json!({"proposal_title":"Inspect Sol"}))
            .unwrap()["commander_decision"],
        "rejected"
    );
    memory
        .apply(
            Command::DecideProposal {
                draft: staged,
                accept: true,
            },
            at,
        )
        .unwrap();
    let id = memory.proposals[1].accepted_objective.unwrap();
    let accepted = memory.objective(id).unwrap();
    assert_eq!(accepted.author, Author::Model);
    assert_eq!(accepted.status, Status::Running);
    assert_eq!(
        accepted.draft.criterion,
        Criterion::Destination("Sol".into())
    );
    assert!(accepted.draft.steps.is_empty());
    assert_eq!(memory.active, active);
    assert_eq!(
        AskMemory::new(&memory, None)
            .call(RETRIEVE, &json!({"proposal_title":"Inspect Sol"}))
            .unwrap()["commander_decision"],
        "accepted"
    );
    memory.apply(Command::Delete(id), at).unwrap();
    assert_eq!(memory.proposals.len(), 1);
}

pub(crate) fn reopen_pending(plan: Box<PendingPlan>) -> Memory {
    static CASE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let fixture = Fixture::new(&format!(
        "pending-restart-{}",
        CASE.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    let owner = scope("F1", "primary");
    let mut store = Store::open(&fixture.db()).unwrap();
    let previous = store
        .update(
            &owner,
            Some((
                0,
                Command::CreateActive(draft("Unrelated objective", Criterion::Manual(1))),
            )),
            Timestamp(100),
            |_| Ok(false),
        )
        .unwrap();
    let saved = store
        .update(
            &owner,
            Some((previous.revision, Command::StagePlan(plan.clone()))),
            Timestamp(101),
            |_| Ok(false),
        )
        .unwrap();
    drop(store);
    let mut store = Store::open(&fixture.db()).unwrap();
    for other in [scope("F2", "primary"), scope("F1", "secondary")] {
        assert!(
            store
                .update(&other, None, Timestamp(102), |_| Ok(false))
                .unwrap()
                .memory
                .pending_plan
                .is_none()
        );
    }
    let loaded = store
        .update(&owner, None, Timestamp(102), |_| Ok(false))
        .unwrap();
    assert_eq!(loaded.memory.pending_plan.as_ref(), Some(&plan));
    assert_eq!(loaded.memory.active, previous.memory.active);
    assert!(loaded.memory.proposals.is_empty());
    let resolve = Command::ResolvePlan {
        expected: plan,
        accept: false,
    };
    assert!(
        store
            .update(
                &owner,
                Some((previous.revision, resolve.clone())),
                Timestamp(103),
                |_| Ok(false)
            )
            .is_err()
    );
    let cancelled = store
        .update(
            &owner,
            Some((saved.revision, resolve)),
            Timestamp(104),
            |_| Ok(false),
        )
        .unwrap();
    assert!(cancelled.memory.pending_plan.is_none());
    assert_eq!(cancelled.memory.active, previous.memory.active);
    loaded.memory
}

pub(crate) fn reopen_engineering(draft: Draft) -> Memory {
    let fixture = Fixture::new("engineering-restart");
    let owner = scope("F1", "primary");
    let at = Timestamp(100);
    let mut store = Store::open(&fixture.db()).unwrap();
    let previous = store.update(&owner, Some((0, Command::CreateActive(
        super::tests::draft("Previous objective", Criterion::Manual(1))
    ))), at, |_| Ok(false)).unwrap();
    let old = previous.memory.active.unwrap();
    store.update(&owner, Some((previous.revision, Command::CreateActive(draft))),
        Timestamp(101), |_| Ok(false)).unwrap();
    drop(store);
    let mut store = Store::open(&fixture.db()).unwrap();
    let memory = store.update(&owner, None, Timestamp(102), |_| Ok(false)).unwrap().memory;
    assert!(memory.objective(old).is_some());
    assert_ne!(memory.active, Some(old));
    memory
}
