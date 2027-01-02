use super::*;
use crate::objectives::tests::Fixture;
use crate::objectives::{AskMemory, RETRIEVE};
use serde_json::json;

fn database(name: &str) -> (Fixture, RelationalStore) {
    let fixture = Fixture::new(name);
    let mut conn = Connection::open(fixture.db()).unwrap();
    configure(&conn).unwrap();
    let tx = conn.transaction().unwrap();
    create_schema(&tx).unwrap();
    tx.pragma_update(None, "application_id", APP_ID).unwrap();
    tx.pragma_update(None, "user_version", VERSION).unwrap();
    tx.commit().unwrap();
    (fixture, RelationalStore::open(conn).unwrap())
}

fn scope(fid: &str, source: &str) -> Scope {
    Scope {
        fid: fid.into(),
        source: source.into(),
    }
}

fn primary() -> Scope {
    scope("F100", "/synthetic/Journals/Élite")
}

fn draft(title: &str, criterion: Criterion) -> Draft {
    Draft {
        title: title.into(),
        description: "Description\nwith a second line".into(),
        constraints: "Keep the original wording".into(),
        criterion,
        fitting: None,
        steps: vec![
            Step {
                text: "Survey".into(),
                milestone: false,
                done: true,
            },
            Step {
                text: "Return".into(),
                milestone: true,
                done: false,
            },
        ],
    }
}

fn note(text: &str, share_with_ask: bool) -> Note {
    Note {
        id: 0,
        kind: if share_with_ask {
            NoteKind::Preference
        } else {
            NoteKind::Decision
        },
        text: text.into(),
        share_with_ask,
    }
}

fn edit(store: &mut RelationalStore, scope: &Scope, rev: i64, command: Command) -> Snapshot {
    store
        .update(scope, Some((rev, command)), Timestamp(-20), |_| Ok(false))
        .unwrap()
}

fn read(store: &mut RelationalStore, scope: &Scope) -> Snapshot {
    store
        .update(scope, None, Timestamp::ZERO, |_| Ok(false))
        .unwrap()
}

#[test]
fn proposal_continuity_relational_restart_and_atomic_resolution() {
    use crate::objectives::{ObjectiveOffer, PendingPlan, PlanEvidence};
    let (model, _) = crate::objectives::plan::mapping_fixture();
    let (fixture, mut store) = database("pending-plan");
    let owner = primary();
    let plan = Box::new(PendingPlan {
        offer: ObjectiveOffer {
            draft: draft("Proposed", Criterion::Manual(1)),
        },
        native: false,
        explanation: String::new(),
        trip: None,
        evidence: PlanEvidence::capture(&model),
    });
    let saved = edit(&mut store, &owner, 0, Command::StagePlan(plan.clone()));
    drop(store);
    let conn = Connection::open(fixture.db()).unwrap();
    super::super::migration::verify_format(&conn, VERSION).unwrap();
    let mut store = RelationalStore::open(conn).unwrap();
    assert_eq!(
        read(&mut store, &owner).memory.pending_plan,
        Some(plan.clone())
    );
    assert!(
        read(&mut store, &scope("F200", "/other"))
            .memory
            .pending_plan
            .is_none()
    );
    let mut next = plan.clone();
    next.offer.draft.title = "Alternative".into();
    let replaced = edit(
        &mut store,
        &owner,
        saved.revision,
        Command::StagePlan(next.clone()),
    );
    assert!(
        store
            .update(
                &owner,
                Some((
                    replaced.revision,
                    Command::ResolvePlan {
                        expected: plan,
                        accept: true
                    }
                )),
                Timestamp(7),
                |_| Ok(false)
            )
            .is_err()
    );
    assert_eq!(
        read(&mut store, &owner).memory.pending_plan,
        Some(next.clone())
    );
    let accepted = edit(
        &mut store,
        &owner,
        replaced.revision,
        Command::ResolvePlan {
            expected: next,
            accept: true,
        },
    );
    assert!(accepted.memory.pending_plan.is_none());
    assert_eq!(accepted.memory.proposals.len(), 1);
    assert_eq!(accepted.memory.objectives[0].draft.title, "Alternative");
    assert!(accepted.memory.active.is_none());
}

#[test]
fn ongoing_income_survives_reopen_in_the_existing_schema() {
    let (fixture, mut store) = database("ongoing-income");
    let owner = primary();
    let draft = crate::objectives::goal::interpret("Earn as many credits as possible without trading.").unwrap();
    let saved = edit(&mut store, &owner, 0, Command::CreateActive(draft.clone()));
    drop(store);

    let mut reopened = RelationalStore::open(Connection::open(fixture.db()).unwrap()).unwrap();
    let loaded = read(&mut reopened, &owner);
    assert_eq!(loaded.memory.active, saved.memory.active);
    let goal = loaded.memory.objective(loaded.memory.active.unwrap()).unwrap();
    assert_eq!(goal.draft, draft);
    assert_eq!(goal.status, Status::Running);
    assert!(goal.progress.is_none());
    assert!(read(&mut reopened, &scope("F200", "/other")).memory.active.is_none());
}

#[test]
fn regional_income_writes_an_alpha11_readable_numbered_objective() {
    let (fixture, mut store) = database("compatible-income");
    let owner = primary();
    let draft = crate::objectives::goal::interpret("Earn as many credits as possible without trading.").unwrap();
    edit(&mut store, &owner, 0, Command::CreateActive(draft.clone()));
    let db = Connection::open(fixture.db()).unwrap();
    let (criterion, number, constraints): (String, Unsigned, String) = db.query_row(
        "SELECT criterion, target_number, constraints FROM memory_record WHERE kind = 'objective'",
        [], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?))
    ).unwrap();
    assert_eq!(criterion, "manual");
    assert_eq!(number.0, i64::MAX as u64);
    assert!(constraints.len() <= crate::objectives::MAX_TEXT);
    let compatible = draft.compatibility_form();
    let encoded = serde_json::to_string(compatible.as_ref()).unwrap();
    assert!(encoded.contains("manual"));
    let decoded: Draft = serde_json::from_str(&encoded).unwrap();
    assert_eq!(decoded.from_storage(), draft);
}

#[test]
fn retrieval_reflects_edits_deletion_and_scope_across_reopen() {
    let (fixture, mut store) = database("v2-retrieval");
    let owner = primary();
    let lookup = |snapshot: &Snapshot, query: &str| {
        AskMemory::new(&snapshot.memory, None)
            .call(RETRIEVE, &json!({"memory_query":query}))
            .unwrap()
    };
    let created = edit(
        &mut store,
        &owner,
        0,
        Command::Create(draft("Aurora Sweep", Criterion::Manual(2))),
    );
    let id = created.memory.objectives[0].id;
    let saved = edit(
        &mut store,
        &owner,
        created.revision,
        Command::SaveNote(note("Aurora Sweep route", true)),
    );
    let note_id = saved.memory.notes[0].id;
    let objective_id = format!("objective:{id}");
    let note_query = format!("note:{note_id}");
    assert_eq!(
        lookup(&saved, "Aurora Sweep")["related_objectives"][0]["id"],
        id
    );
    assert_eq!(
        lookup(&saved, &note_query)["notes"][0]["text"],
        "Aurora Sweep route"
    );

    let changed = edit(
        &mut store,
        &owner,
        saved.revision,
        Command::Edit(id, draft("Lumen Circuit", Criterion::Manual(2))),
    );
    let mut updated_note = note("Lumen Circuit route", true);
    updated_note.id = note_id;
    let changed = edit(
        &mut store,
        &owner,
        changed.revision,
        Command::SaveNote(updated_note),
    );
    let expected = lookup(&changed, "Lumen Circuit");
    assert_eq!(expected["related_objectives"][0]["id"], id);
    assert_eq!(expected["notes"][0]["id"], note_id);
    assert_eq!(
        lookup(&changed, "Aurora Sweep")["memory_status"],
        "no_matching_evidence"
    );

    drop(store);
    let reopen = || RelationalStore::open(Connection::open(fixture.db()).unwrap()).unwrap();
    let mut store = reopen();
    let restored = read(&mut store, &owner);
    assert_eq!(lookup(&restored, "Lumen Circuit"), expected);
    assert_eq!(
        lookup(&restored, &objective_id)["related_objectives"][0]["title"],
        "Lumen Circuit"
    );
    for other in [
        scope("F101", &owner.source),
        scope(&owner.fid, "/synthetic/Journals/Other"),
    ] {
        let snapshot = read(&mut store, &other);
        for query in ["Lumen Circuit", &objective_id, &note_query] {
            assert_eq!(
                lookup(&snapshot, query)["memory_status"],
                "no_matching_evidence"
            );
        }
    }
    let removed = edit(&mut store, &owner, restored.revision, Command::Delete(id));
    let removed = edit(
        &mut store,
        &owner,
        removed.revision,
        Command::DeleteNote(note_id),
    );
    drop(store);
    let deleted = read(&mut reopen(), &owner);
    assert_eq!(deleted.revision, removed.revision);
    for query in ["Lumen Circuit", &objective_id, &note_query] {
        assert_eq!(
            lookup(&deleted, query)["memory_status"],
            "no_matching_evidence"
        );
    }
}

#[test]
fn complete_typed_round_trip_after_reopen() {
    let (fixture, mut store) = database("v2-round-trip");
    let scope = primary();
    let mut memory = Memory::default();
    let criteria = [
        Criterion::CreditBalance(i64::MAX as u64),
        Criterion::ScannedSystems(12),
        Criterion::ExobiologyEarnings(45),
        Criterion::Destination("Lalande 21185".into()),
        Criterion::Manual(4),
    ];
    let sources = [
        EvidenceKind::BalanceSnapshot,
        EvidenceKind::FullSystemScan,
        EvidenceKind::VistaGenomicsSale,
        EvidenceKind::JournalArrival,
        EvidenceKind::CommanderReport,
    ];
    for (criterion, source) in criteria.into_iter().zip(sources) {
        let id = memory
            .create(
                Timestamp(10),
                draft(source.label(), criterion),
                Author::Commander,
            )
            .unwrap();
        let objective = memory.objective_mut(id).unwrap();
        objective.record(Timestamp(10), HistoryKind::Edited);
        objective.record(Timestamp(10), HistoryKind::Selected);
        for status in [Status::Running, Status::Paused, Status::Completed] {
            objective.record(Timestamp(-5), HistoryKind::Status(status));
        }
        objective.update(
            Timestamp(-10),
            Progress {
                confirmed: if id == 1 { 0 } else { u64::MAX },
                estimate: match id {
                    1 => Some(0),
                    2 => None,
                    _ => Some(u64::MAX),
                },
                source,
                observed_at: match id {
                    1 => Some(Timestamp::ZERO),
                    2 => None,
                    _ => Some(Timestamp(i64::MIN)),
                },
            },
        );
    }
    memory.active = Some(1);
    memory.objectives[1].status = Status::Paused;
    memory.objectives[2].status = Status::Completed;
    memory.objectives.swap(0, 4);
    for note in [
        note("Prefer private coordinates", false),
        note("Prefer public summaries", true),
    ] {
        memory
            .apply(Command::SaveNote(note), Timestamp::ZERO)
            .unwrap();
    }
    for accept in [true, false] {
        let draft = draft("Proposed route", Criterion::Destination("Sol".into()));
        memory
            .apply(
                Command::DecideProposal { draft, accept },
                Timestamp(i64::MAX),
            )
            .unwrap();
    }
    let model_id = memory.proposals[0].accepted_objective.unwrap();
    memory.objective_mut(model_id).unwrap().draft.title = "Edited route".into();
    memory.notes[0].id = u64::MAX - 3;
    memory.last_id = u64::MAX;
    let expected = Snapshot {
        revision: i64::MAX,
        memory,
    };
    let tx = store.0.transaction().unwrap();
    write_scope(&tx, &scope, &expected).unwrap();
    tx.commit().unwrap();
    drop(store);

    assert!(matches!(
        super::super::Store::open(&fixture.db()),
        Err(Error::Storage(_))
    ));
    let mut reopened = RelationalStore::open(Connection::open(fixture.db()).unwrap()).unwrap();
    let tx = reopened.0.transaction().unwrap();
    let actual = read_scope(&tx, &scope).unwrap();
    assert_eq!(actual.revision, expected.revision);
    assert_eq!(actual.memory, expected.memory);
    assert!(
        actual
            .memory
            .objective(4)
            .unwrap()
            .current_progress(None)
            .is_none()
    );
    for (key, expected) in [
        ("foreign_keys", 1),
        ("secure_delete", 1),
        ("synchronous", 3),
    ] {
        let actual: i64 = tx.pragma_query_value(None, key, |row| row.get(0)).unwrap();
        assert_eq!(actual, expected);
    }
    assert!(
        tx.prepare("PRAGMA foreign_key_check")
            .unwrap()
            .query([])
            .unwrap()
            .next()
            .unwrap()
            .is_none()
    );
    tx.commit().unwrap();
    assert!(matches!(
        reopened.update(
            &scope,
            Some((i64::MAX, Command::ResetScope)),
            Timestamp::ZERO,
            |_| Ok(false)
        ),
        Err(Error::Storage(_))
    ));
    assert_eq!(read(&mut reopened, &scope).revision, i64::MAX);
}

#[test]
fn commands_conflicts_isolation_and_private_notes() {
    let (_fixture, mut store) = database("v2-commands");
    let main = primary();
    assert_eq!(read(&mut store, &main).revision, 0);
    let manual = draft("Synthetic route", Criterion::Manual(2));
    let mut run = |rev, command| edit(&mut store, &main, rev, command);
    assert_eq!(
        run(
            0,
            Command::DecideProposal {
                draft: manual.clone(),
                accept: true
            }
        )
        .revision,
        1
    );
    run(1, Command::Select(1));
    assert_eq!(
        run(2, Command::Report(1, 0))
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
        run(3, Command::SetStatus(1, Status::Paused)).memory.active,
        None
    );
    run(
        4,
        Command::SaveNote(note("Prefer private coordinates", false)),
    );
    run(5, Command::SaveNote(note("Prefer public summaries", true)));
    assert!(matches!(
        store.update(
            &main,
            Some((5, Command::ResetScope)),
            Timestamp::ZERO,
            |_| panic!("stale edit observed")
        ),
        Err(Error::Rejected(_))
    ));
    assert!(matches!(
        store.update(
            &main,
            Some((6, Command::Delete(1))),
            Timestamp::ZERO,
            |_| Err("scope retired".into())
        ),
        Err(Error::Rejected(_))
    ));
    let snapshot = read(&mut store, &main);
    assert_eq!(snapshot.revision, 6);
    assert_eq!(snapshot.memory.notes[0].text, "Prefer private coordinates");
    let lookup = AskMemory::new(&snapshot.memory, None)
        .call(RETRIEVE, &json!({"active":false,"memory_query":"prefer"}))
        .unwrap();
    assert_eq!(lookup["notes"].as_array().unwrap().len(), 1);
    assert!(lookup.to_string().contains("Prefer public summaries"));
    assert!(!lookup.to_string().contains("private coordinates"));

    for other in [
        scope("F101", &main.source),
        scope(&main.fid, "/synthetic/journals/Élite"),
        scope(&main.fid, "/synthetic/Journals/E\u{301}lite"),
    ] {
        assert_eq!(read(&mut store, &other).revision, 0);
        let snapshot = edit(&mut store, &other, 0, Command::Create(manual.clone()));
        assert_eq!(snapshot.memory.objectives[0].id, 1);
        assert!(snapshot.memory.notes.is_empty());
        assert_eq!(snapshot.memory.active, None);
    }
    assert_eq!(read(&mut store, &main).revision, 6);
    let after_delete = edit(&mut store, &main, 6, Command::Delete(1));
    assert!(after_delete.memory.proposals.is_empty());
    let reset = edit(&mut store, &main, 7, Command::ResetScope);
    assert_eq!(reset.memory.last_id, 4);
    let recreated = edit(&mut store, &main, 8, Command::Create(manual));
    assert_eq!(recreated.memory.objectives[0].id, 5);
}

#[test]
fn rejects_sql_constraints_and_damaged_projection_without_losing_allocator() {
    let (_fixture, mut store) = database("v2-constraints");
    let scope = primary();
    edit(
        &mut store,
        &scope,
        0,
        Command::Create(draft("Route", Criterion::Manual(1))),
    );
    edit(
        &mut store,
        &scope,
        1,
        Command::SaveNote(note("Local only", false)),
    );
    for sql in [
        "UPDATE memory_scope SET last_id = X'0001'",
        "UPDATE memory_record SET target_number = 1 WHERE kind = 'objective'",
        "UPDATE memory_record SET status = NULL WHERE kind = 'objective'",
        "UPDATE memory_record SET observed_at = 0 WHERE kind = 'objective'",
        "UPDATE memory_record SET share_with_ask = 2 WHERE kind = 'note'",
        "UPDATE memory_record SET accepted_objective_id = id WHERE kind = 'note'",
        "UPDATE draft_step SET done = -1",
        "UPDATE objective_history SET change_kind = 'progress'",
    ] {
        assert_eq!(
            store.0.execute(sql, []).unwrap_err().sqlite_error_code(),
            Some(rusqlite::ErrorCode::ConstraintViolation),
            "{sql}"
        );
    }
    let tx = store.0.transaction().unwrap();
    tx.execute("UPDATE memory_scope SET active_id = ?1", [Unsigned(100)])
        .unwrap();
    assert_eq!(
        tx.commit().unwrap_err().sqlite_error_code(),
        Some(rusqlite::ErrorCode::ConstraintViolation)
    );
    assert!(read(&mut store, &scope).memory.active.is_none());

    let tx = store.0.transaction().unwrap();
    let mut bad = read_scope(&tx, &scope).unwrap();
    bad.memory.active = Some(2);
    assert!(matches!(
        write_scope(&tx, &scope, &bad),
        Err(Error::Rejected(_))
    ));
    let mut bad = read_scope(&tx, &scope).unwrap();
    bad.memory.objectives[0].draft.steps[0].text = "x".repeat(101);
    assert!(matches!(
        write_scope(&tx, &scope, &bad),
        Err(Error::Rejected(_))
    ));
    let mut bad = read_scope(&tx, &scope).unwrap();
    bad.memory
        .objectives
        .resize(MAX_OBJECTIVES + 1, bad.memory.objectives[0].clone());
    assert!(matches!(
        write_scope(&tx, &scope, &bad),
        Err(Error::Rejected(_))
    ));
    tx.commit().unwrap();

    store
        .0
        .execute("UPDATE draft_step SET position = 4 WHERE position = 1", [])
        .unwrap();
    assert!(matches!(
        store.update(&scope, None, Timestamp::ZERO, |_| Ok(false)),
        Err(Error::DamagedScope)
    ));
    let reset = edit(&mut store, &scope, -1, Command::ResetScope);
    assert_eq!(reset.revision, 3);
    assert_eq!(reset.memory.last_id, 2);
    assert!(reset.memory.objectives.is_empty());
}

#[test]
fn core03d_reset_requires_confirmed_scope_damage() {
    let (_fixture, store) = database("v3-damaged-mission-reset");
    store.0.execute_batch(MISSION_SCHEMA).unwrap();
    store.0.pragma_update(None, "user_version", MISSION_VERSION).unwrap();
    let mut store = RelationalStore::open(store.0).unwrap();
    let key = primary();
    let other = scope("F200", &key.source);
    let objective = || Command::Create(draft("Route", Criterion::Manual(1)));
    edit(&mut store, &key, 0, objective());
    let untouched = edit(&mut store, &other, 0, objective());

    for (revision, command) in [
        (-1, Command::ResetScope),
        (0, objective()),
    ] {
        assert!(matches!(
            store.update(&key, Some((revision, command)), Timestamp::ZERO, |_| Ok(false)),
            Err(Error::Rejected(_))
        ));
    }
    // The row satisfies SQLite constraints, but its mission payload is invalid.
    store.0.execute(
        "INSERT INTO mission_plan
         SELECT scope_id, id, 1, 1, 1, X'00', X'00', X'00', X'00', X'00', 'abandoned'
         FROM memory_record WHERE scope_id = (SELECT scope_id FROM memory_scope WHERE fid = ?1)",
        [&key.fid],
    ).unwrap();
    for revision in [1, -1] {
        assert!(matches!(
            store.update(&key, Some((revision, objective())), Timestamp::ZERO, |_| Ok(false)),
            Err(Error::DamagedScope)
        ));
    }
    let reset = edit(&mut store, &key, -1, Command::ResetScope);
    assert_eq!(reset.revision, 2);
    assert_eq!(reset.memory.last_id, 1);
    assert!(reset.memory.objectives.is_empty());
    assert_eq!(read(&mut store, &key), reset);
    assert_eq!(read(&mut store, &other), untouched);
    assert_eq!(edit(&mut store, &key, 2, objective()).memory.last_id, 2);
}

#[test]
fn scope_capacity_allows_existing_edits_and_rejects_new_scope() {
    let (_fixture, mut store) = database("v2-capacity");
    let primary = primary();
    for idx in 0..MAX_SCOPES {
        let key = scope(&format!("F{idx}"), &primary.source);
        edit(&mut store, &key, 0, Command::ResetScope);
    }
    assert_eq!(read(&mut store, &primary).revision, 1); // F100 exists.
    edit(
        &mut store,
        &primary,
        1,
        Command::SaveNote(note("Still local", false)),
    );
    let other = scope("Fnew", &primary.source);
    assert!(matches!(
        store.update(
            &other,
            Some((0, Command::ResetScope)),
            Timestamp::ZERO,
            |_| Ok(false)
        ),
        Err(Error::Rejected(_))
    ));
    assert_eq!(read(&mut store, &other).revision, 0);
}

#[test]
fn create_active_and_checklist_edits_are_scoped_and_revision_checked() {
    let (_fixture, mut store) = database("v2-activation-checklist");
    let owner = primary();
    let goal = draft("First goal", Criterion::Manual(5));
    let first = edit(&mut store, &owner, 0, Command::CreateActive(goal.clone()));
    let first_id = first.memory.active.unwrap();
    let second = edit(
        &mut store,
        &owner,
        first.revision,
        Command::Create(goal.clone()),
    );
    assert_eq!(second.memory.active, Some(first_id));
    let next = edit(
        &mut store,
        &owner,
        second.revision,
        Command::CreateActive(goal.clone()),
    );
    let id = next.memory.active.unwrap();
    assert_ne!(id, first_id);
    assert_eq!(
        next.memory.objective(first_id).unwrap().status,
        Status::Running
    );
    assert_eq!(
        next.memory
            .objective(id)
            .unwrap()
            .history
            .iter()
            .map(|entry| &entry.change)
            .collect::<Vec<_>>(),
        [&HistoryKind::Created, &HistoryKind::Selected]
    );
    let reported = edit(&mut store, &owner, next.revision, Command::Report(id, 2));
    assert!(matches!(
        store.update(
            &owner,
            Some((next.revision, Command::SetStepDone(id, 0, true))),
            Timestamp(4),
            |_| panic!("stale checklist edit")
        ),
        Err(Error::Rejected(_))
    ));
    assert_eq!(
        read(&mut store, &owner).memory.objective(id).unwrap(),
        reported.memory.objective(id).unwrap()
    );

    let original = reported.memory.objective(id).unwrap();
    let done = !original.draft.steps[0].done;
    let changed = edit(
        &mut store,
        &owner,
        reported.revision,
        Command::SetStepDone(id, 0, done),
    );
    let mut expected = original.clone();
    expected.draft.steps[0].done = done;
    let saved = read(&mut store, &owner);
    let updated = saved.memory.objective(id).unwrap();
    assert_eq!(updated.draft, expected.draft);
    assert_eq!(updated.progress, expected.progress);
    assert_eq!(
        &updated.history[..original.history.len()],
        original.history.as_slice()
    );
    assert_eq!(updated.history.last().unwrap().change, HistoryKind::Edited);
    assert_eq!(saved.revision, changed.revision);

    let other = scope(&owner.fid, "/another/synthetic/journal");
    assert!(matches!(
        store.update(
            &other,
            Some((0, Command::SetStepDone(id, 0, false))),
            Timestamp(4),
            |_| panic!("objective could not be found in this scope")
        ),
        Err(Error::Rejected(_))
    ));
    assert_eq!(read(&mut store, &other).revision, 0);
}

#[test]
fn approved_fitting_reopens_and_needs_new_ship_and_exact_journal_evidence(){
    use nexus_model::{GameState,fleet::Ship};
    let (fixture,mut store)=database("outfitting");
    let owner=primary();
    let (draft,line)=crate::refit::fixture_order();
    let mut raw:serde_json::Value=serde_json::from_str(&line).unwrap();
    raw["ShipID"]=12.into();
    raw["Rebuy"]=4_000_000.into();
    let line=raw.to_string();
    let accepted=store.update(&owner,Some((0,Command::CreateActive(draft))),Timestamp(20),|_|Ok(false)).unwrap();
    let id=accepted.memory.active.unwrap();
    assert!(store.update(&owner,Some((1,Command::SetStepDone(id,0,true))),Timestamp(21),|_|Ok(false)).is_err());
    assert!(store.update(&owner,Some((1,Command::Report(id,1))),Timestamp(21),|_|Ok(false)).is_err());
    drop(store);
    let mut store=RelationalStore::open(Connection::open(fixture.db()).unwrap()).unwrap();
    assert_eq!(read(&mut store,&owner).memory,accepted.memory);
    assert!(read(&mut store,&scope("F200",&owner.source)).memory.objectives.is_empty());
    let mut game=GameState::default();
    game.fleet.current_ship_id=Some(12);
    let mut ship=Ship::new(12,"python");
    ship.loadout_ts=Timestamp(22);
    ship.loadout_json=Some(line.clone());
    game.fleet.ships.insert(12,ship);
    game.history.credit_samples.push((Timestamp(22),180_000_000));
    game.cmdr.credits=180_000_000;
    let sync=|store:&mut RelationalStore,game:&GameState|store.update(&owner,None,Timestamp(30),|memory|Ok(memory.observe(Timestamp(30),game))).unwrap();
    assert_eq!(sync(&mut store,&game).revision,1,"No acquisition evidence");
    game.fleet.current_mut().unwrap().acquired=Timestamp(21);
    game.history.credit_observed_at=Timestamp(25);
    game.purchased_hulls.push((Timestamp(21),12,Some(60_000_000)));
    let mut partial:serde_json::Value=serde_json::from_str(&line).unwrap();
    partial["Modules"].as_array_mut().unwrap().retain(|m|!m["Slot"].as_str().unwrap().starts_with("Slot"));
    game.fleet.current_mut().unwrap().loadout_json=Some(partial.to_string());
    let a=sync(&mut store,&game);
    assert!(!a.memory.objectives[0].draft.steps.last().unwrap().done);
    game.fleet.current_mut().unwrap().loadout_json=Some(line);
    game.fleet.current_mut().unwrap().loadout_ts=Timestamp(24);
    for quote in [0, 140_000_000] {
        game.fleet.current_mut().unwrap().rebuy=quote;
        raw["Rebuy"]=quote.into();
        game.fleet.current_mut().unwrap().loadout_json=Some(raw.to_string());
        let unverified=sync(&mut store,&game);
        assert!(!unverified.memory.objectives[0].draft.steps.last().unwrap().done);
    }
    raw["Rebuy"]=4_000_000.into();
    game.fleet.current_mut().unwrap().loadout_json=Some(raw.to_string());
    game.fleet.current_mut().unwrap().rebuy=4_000_000;
    for amount in [None,Some(100_000_000)] {
        game.fitting_expenses.push((Timestamp(23),Some(12),amount));
        assert!(!sync(&mut store,&game).memory.objectives[0].draft.steps.last().unwrap().done);
        game.fitting_expenses.pop();
    }
    game.fleet.current_mut().unwrap().loadout_ts=Timestamp(25);
    let b=sync(&mut store,&game);
    assert!(b.memory.objectives[0].draft.steps.iter().all(|s|s.done),"{:?}",b.memory.objectives[0].draft.steps);
    assert_eq!(sync(&mut store,&game).revision,b.revision);
    drop(store);
    let mut store=RelationalStore::open(Connection::open(fixture.db()).unwrap()).unwrap();
    assert_eq!(read(&mut store,&owner).memory,b.memory);
    game.fleet.current_ship_id=Some(99);
    assert!(!sync(&mut store,&game).memory.objectives[0].draft.steps.last().unwrap().done);
    game.fleet.current_ship_id=Some(12);
    game.purchased_hulls[0].1=99;
    assert!(!sync(&mut store,&game).memory.objectives[0].draft.steps.last().unwrap().done);
    game.purchased_hulls[0].1=12;
    assert!(sync(&mut store,&game).memory.objectives[0].draft.steps.last().unwrap().done);
    game.fitting_changed=Timestamp(25);
    game.awaiting_loadout=true;
    game.history.credit_observed_at=Timestamp(26);
    assert!(!sync(&mut store,&game).memory.objectives[0].draft.steps.last().unwrap().done);
    game.awaiting_loadout=false;
    game.history.credit_observed_at=Timestamp(25);
    assert!(!sync(&mut store,&game).memory.objectives[0].draft.steps.last().unwrap().done);
    game.history.credit_observed_at=Timestamp(26);
    assert!(sync(&mut store,&game).memory.objectives[0].draft.steps.last().unwrap().done);
    game.fitting_changed=Timestamp(26);
    assert!(!sync(&mut store,&game).memory.objectives[0].draft.steps.last().unwrap().done);
}
