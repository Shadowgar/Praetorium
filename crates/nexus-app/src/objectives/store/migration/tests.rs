use super::*;
use crate::objectives::store::{Store, relational::RelationalStore};
use crate::objectives::tests::Fixture;
use crate::objectives::{
    Author, Command, Criterion, Draft, EvidenceKind, HistoryKind, Memory, Note, NoteKind, Progress,
    Status, Step,
};
use nexus_journal::Timestamp;
use serde_json::json;

fn scope(fid: &str, directory: &str) -> Scope {
    Scope {
        fid: fid.into(),
        source: format!("/synthetic/{directory}"),
    }
}

fn draft(criterion: Criterion) -> Draft {
    Draft {
        title: "Survey route".into(),
        description: "Two stops".into(),
        constraints: "Arrive before returning".into(),
        criterion,
        steps: vec![Step {
            text: "Stop one".into(),
            milestone: true,
            done: false,
        }],
    }
}

fn legacy(name: &str) -> (Fixture, Store) {
    let fixture = Fixture::new(name);
    let store = Store::open(&fixture.db()).unwrap();
    (fixture, store)
}

fn insert(store: &Store, scope: &Scope, revision: i64, data: &[u8]) {
    store
        .0
        .execute(
            "INSERT INTO objective_memory VALUES (?1, ?2, ?3, ?4)",
            params![scope.fid, scope.source, revision, data],
        )
        .unwrap();
}

fn read_legacy(store: &mut Store, scope: &Scope) -> Snapshot {
    store
        .update(scope, None, Timestamp::ZERO, |_| Ok(false))
        .unwrap()
}

fn read_new(store: &mut RelationalStore, scope: &Scope) -> Snapshot {
    store
        .update(scope, None, Timestamp::ZERO, |_| Ok(false))
        .unwrap()
}

#[test]
fn migrates_all_scopes_and_exports_post_migration_edits() {
    let (fixture, mut old) = legacy("migration-and-export");
    let active = fixture.db();
    let primary = scope("F100", "Journals");
    let at = Timestamp(253_402_300_799); // 9999-12-31 23:59:59 UTC.
    let mut memory = Memory::default();
    let criteria = [
        Criterion::CreditBalance(i64::MAX as u64),
        Criterion::ScannedSystems(7),
        Criterion::ExobiologyEarnings(24),
        Criterion::Destination("Sol".into()),
        Criterion::Manual(5),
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
            .create(at, draft(criterion), Author::Commander)
            .unwrap();
        let objective = memory.objective_mut(id).unwrap();
        objective.record(at, HistoryKind::Edited);
        objective.update(
            Timestamp(-20),
            Progress {
                confirmed: if id == 1 { 0 } else { u64::MAX },
                estimate: if id == 1 { Some(0) } else { None },
                source,
                observed_at: if id == 1 { Some(Timestamp::ZERO) } else { None },
            },
        );
    }
    for status in [Status::Paused, Status::Running] {
        memory.apply(Command::SetStatus(1, status), at).unwrap();
    }
    memory.apply(Command::Select(1), at).unwrap();
    for share_with_ask in [false, true] {
        memory
            .apply(
                Command::SaveNote(Note {
                    id: 0,
                    kind: if share_with_ask {
                        NoteKind::Preference
                    } else {
                        NoteKind::Decision
                    },
                    text: "Synthetic commander note".into(),
                    share_with_ask,
                }),
                at,
            )
            .unwrap();
    }
    for accept in [true, false] {
        memory
            .apply(
                Command::DecideProposal {
                    draft: draft(Criterion::Manual(1)),
                    accept,
                },
                at,
            )
            .unwrap();
    }
    insert(&old, &primary, 41, &encode_legacy(&memory).unwrap());
    let mut expected = vec![(
        primary.clone(),
        Snapshot {
            revision: 41,
            memory,
        },
    )];
    for (index, (fid, dir)) in [
        ("F101", "Journals"),
        ("F100", "journals"),
        ("F101", "journals"),
    ]
    .into_iter()
    .enumerate()
    {
        let key = scope(fid, dir);
        let mut memory = Memory::default();
        memory
            .create(at, draft(Criterion::Manual(4)), Author::Commander)
            .unwrap();
        memory.last_id = u64::MAX;
        if index == 2 {
            memory.objectives[0].id = u64::MAX;
        }
        insert(&old, &key, i64::MAX, &encode_legacy(&memory).unwrap());
        expected.push((
            key,
            Snapshot {
                revision: i64::MAX,
                memory,
            },
        ));
    }
    for (scope, snapshot) in &expected {
        assert_eq!(read_legacy(&mut old, scope), *snapshot);
    }
    drop(old);
    let initial_hash = hash(&active).unwrap();

    assert_eq!(migrate(&active).unwrap(), MigrationResult::Converted);
    let backup = suffixed(&active, ".core01-v1-backup").unwrap();
    assert_eq!(hash(&backup).unwrap(), initial_hash);
    let mut new = RelationalStore::open(Connection::open(&active).unwrap()).unwrap();
    for (scope, snapshot) in &expected {
        assert_eq!(read_new(&mut new, scope), *snapshot);
    }
    let edited = new
        .update(
            &primary,
            Some((41, Command::Report(5, 0))),
            Timestamp(-1),
            |_| Ok(false),
        )
        .unwrap();
    drop(new);
    expected[0].1 = edited;
    let edited_hash = hash(&active).unwrap();
    assert_eq!(migrate(&active).unwrap(), MigrationResult::AlreadyVerified);
    let export = reverse_export(&active).unwrap();
    let export_hash = hash(&export).unwrap();
    assert!(reverse_export(&active).is_err()); // Existing staging file stays intact.
    assert_eq!(hash(&export).unwrap(), export_hash);
    assert_eq!(hash(&active).unwrap(), edited_hash);
    let mut reopened = Store::open(&export).unwrap();
    for (scope, snapshot) in &expected {
        assert_eq!(read_legacy(&mut reopened, scope), *snapshot);
    }
}

#[test]
fn resumes_pending_empty_store_and_rejects_missing_recovery_state() {
    let (fixture, old) = legacy("migration-pending-empty");
    let active = fixture.db();
    drop(old);
    {
        let files = Files::lock(&active).unwrap();
        let state = prepare_backup(&files).unwrap();
        assert!(!state.verified);
        convert(&active).unwrap();
        assert!(!read_state(&files.state).unwrap().unwrap().verified);
    }
    assert_eq!(migrate(&active).unwrap(), MigrationResult::VerifiedPending);
    let export = reverse_export(&active).unwrap();
    let legacy = open_existing(&export, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    assert!(scopes(&legacy, VERSION).unwrap().is_empty());
    let state = suffixed(&active, ".core01-state").unwrap();
    fs::rename(&state, suffixed(&state, ".held").unwrap()).unwrap();
    assert!(migrate(&active).is_err());
}

#[test]
fn migrates_and_exports_the_scope_limit() {
    let (fixture, old) = legacy("migration-scope-limit");
    let active = fixture.db();
    let data = encode_legacy(&Memory::default()).unwrap();
    for id in 1..=MAX_SCOPES {
        insert(&old, &scope(&format!("F{id}"), "Journals"), id, &data);
    }
    drop(old);
    assert_eq!(migrate(&active).unwrap(), MigrationResult::Converted);
    let export = reverse_export(&active).unwrap();
    let mut old = Store::open(&export).unwrap();
    assert_eq!(scopes(&old.0, VERSION).unwrap().len(), MAX_SCOPES as usize);
    assert_eq!(
        read_legacy(&mut old, &scope(&format!("F{MAX_SCOPES}"), "Journals")).revision,
        MAX_SCOPES,
    );
}

#[test]
fn preserves_extreme_legacy_values_forward_and_blocks_lossy_reverse_export() {
    let (fixture, mut old) = legacy("migration-extreme");
    let active = fixture.db();
    let primary = scope("F100", "Journals");
    let mut memory = Memory::default();
    memory
        .create(
            Timestamp::ZERO,
            draft(Criterion::Manual(1)),
            Author::Commander,
        )
        .unwrap();
    memory.apply(Command::Report(1, 0), Timestamp(42)).unwrap();
    let mut raw = serde_json::to_value(memory).unwrap();
    raw["objectives"][0]["history"][0]["at"] = json!(i64::MIN);
    raw["objectives"][0]["progress"]["observed_at"] = json!(i64::MAX);
    insert(&old, &primary, 7, &serde_json::to_vec(&raw).unwrap());
    let expected = read_legacy(&mut old, &primary);
    assert_eq!(
        expected.memory.objectives[0].history[0].at,
        Timestamp(i64::MIN)
    );
    assert_eq!(
        expected.memory.objectives[0]
            .progress
            .as_ref()
            .unwrap()
            .observed_at,
        Some(Timestamp(i64::MAX))
    );
    drop(old);
    assert_eq!(migrate(&active).unwrap(), MigrationResult::Converted);
    let mut new = RelationalStore::open(Connection::open(&active).unwrap()).unwrap();
    assert_eq!(read_new(&mut new, &primary), expected);
    drop(new);

    let before = hash(&active).unwrap();
    assert!(
        matches!(reverse_export(&active), Err(Error::Storage(message)) if message.contains("same typed"))
    );
    assert_eq!(hash(&active).unwrap(), before);
    let staging = suffixed(&active, ".core01-v1-export").unwrap();
    let file = open_existing(&staging, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    assert!(db_version(&file).is_err());
}

#[test]
fn invalid_input_rolls_back_and_failed_post_commit_equivalence_stays_pending() {
    let (fixture, old) = legacy("migration-invalid");
    let active = fixture.db();
    let first = scope("F100", "Journals");
    let second = scope("F101", "Journals");
    insert(&old, &first, 1, &encode_legacy(&Memory::default()).unwrap());
    insert(&old, &second, 2, b"bad payload");
    drop(old);
    assert!(matches!(migrate(&active), Err(Error::DamagedScope)));
    assert!(!exists(&suffixed(&active, ".core01-v1-backup").unwrap()).unwrap());
    // Exercise failure after conversion has started inserting scopes.
    assert!(matches!(convert(&active), Err(Error::DamagedScope)));
    let conn = Connection::open(&active).unwrap();
    verify_format(&conn, VERSION).unwrap();
    conn.execute(
        "UPDATE objective_memory SET data = ?1 WHERE fid = ?2",
        params![encode_legacy(&Memory::default()).unwrap(), second.fid],
    )
    .unwrap();
    drop(conn);

    {
        let files = Files::lock(&active).unwrap();
        prepare_backup(&files).unwrap();
        convert(&active).unwrap();
        let conn = Connection::open(&active).unwrap();
        conn.execute(
            "UPDATE memory_scope SET revision = 3 WHERE fid = ?1",
            [&first.fid],
        )
        .unwrap();
    }
    assert!(
        matches!(migrate(&active), Err(Error::Storage(message)) if message.contains("same typed"))
    );
    let state = suffixed(&active, ".core01-state").unwrap();
    assert!(!read_state(&state).unwrap().unwrap().verified);
    assert!(reverse_export(&active).is_err());
    let conn = Connection::open(&active).unwrap();
    conn.execute(
        "UPDATE memory_scope SET revision = 1 WHERE fid = ?1",
        [&first.fid],
    )
    .unwrap();
    drop(conn);
    assert_eq!(migrate(&active).unwrap(), MigrationResult::VerifiedPending);
}
