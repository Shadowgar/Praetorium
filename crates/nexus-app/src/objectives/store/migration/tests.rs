use super::rollback::{Rollback, rollback};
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
        fitting: None,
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
fn m1_pending_fallback_preserves_profiles_and_recovery_chain() {
    use crate::objectives::{ObjectiveOffer, PendingPlan, PlanEvidence};
    let root = Fixture::new("pending-fallback");
    let profile = root.db().parent().unwrap().join("source");
    fs::create_dir(&profile).unwrap();
    let active = profile.join(OBJECTIVE_DB);
    let owner = scope("F100", "journals");
    let other = scope("F200", "journals");
    let mut old = Store::open(&active).unwrap();
    let proposal = Box::new(PendingPlan {
        offer: ObjectiveOffer {
            draft: draft(Criterion::Manual(4)),
        },
        explanation: "Workshop review".into(),
        native: true,
        trip: None,
        evidence: PlanEvidence::capture(&crate::assistant::type11_model()),
    });
    for key in [&owner, &other] {
        old.update(
            key,
            Some((0, Command::CreateActive(draft(Criterion::Manual(2))))),
            Timestamp(1),
            |_| Ok(false),
        )
        .unwrap();
    }
    old.update(
        &owner,
        Some((1, Command::StagePlan(proposal.clone()))),
        Timestamp(2),
        |_| Ok(false),
    )
    .unwrap();
    drop(old);
    // A profile may still use the original JSON store. Exercise its projection
    // separately, without creating a sibling beside the later V3 test case.
    let legacy = profile.with_file_name("legacy");
    fs::create_dir(&legacy).unwrap();
    fs::copy(&active, legacy.join(OBJECTIVE_DB)).unwrap();
    offline(&legacy, StorageAction::PrepareAlpha36).unwrap();
    let projected = legacy
        .with_file_name("legacy.alpha36-fallback")
        .join(OBJECTIVE_DB);
    let db = Connection::open(&projected).unwrap();
    assert!(read_v1(&db, &owner).unwrap().memory.pending_plan.is_none());
    assert_eq!(read_v1(&db, &other).unwrap().memory.objectives.len(), 1);
    drop(db);
    let damaged = profile.with_file_name("damaged");
    fs::create_dir(&damaged).unwrap();
    let path = damaged.join(OBJECTIVE_DB);
    fs::copy(&active, &path).unwrap();
    Connection::open(&path)
        .unwrap()
        .execute_batch("CREATE TABLE unknown_schema(x)")
        .unwrap();
    let before = hash(&path).unwrap();
    assert!(offline(&damaged, StorageAction::PrepareAlpha36).is_err());
    assert_eq!(hash(&path).unwrap(), before);
    assert!(!damaged.with_file_name("damaged.alpha36-fallback").exists());
    offline(&profile, StorageAction::Migrate).unwrap();
    offline(&profile, StorageAction::MigrateV3).unwrap();
    let preserved = hash(&active).unwrap();
    offline(&profile, StorageAction::RollbackV3).unwrap();
    offline(&profile, StorageAction::RestoreV3).unwrap();
    assert_eq!(hash(&active).unwrap(), preserved);
    let open = |db: &Path| {
        let Startup::Relational(conn) = startup(db).unwrap() else {
            panic!()
        };
        RelationalStore::open(conn).unwrap()
    };
    let mut current = open(&active);
    let mut expected = read_new(&mut current, &owner);
    assert_eq!(expected.memory.pending_plan.take(), Some(proposal.clone()));
    let second = read_new(&mut current, &other);
    drop(current);
    for (action, label, env) in [
        (
            StorageAction::PrepareAlpha36,
            "alpha36",
            "PRAETORIUM_TEST_ALPHA36",
        ),
        (
            StorageAction::PrepareAlpha35,
            "alpha35",
            "PRAETORIUM_TEST_ALPHA35",
        ),
    ] {
        offline(&profile, action).unwrap();
        let sibling = profile.with_file_name(format!("source.{label}-fallback"));
        let db = sibling.join(OBJECTIVE_DB);
        let conn = Connection::open(&db).unwrap();
        assert!(!relational::has_pending_table(&conn).unwrap());
        let version = db_version(&conn).unwrap();
        assert_eq!(version, if label == "alpha36" { 3 } else { 2 });
        drop(conn);
        if let Some(exe) = std::env::var_os(env) {
            let result = std::process::Command::new(exe)
                .args(["--objective-storage", "recover-v3"])
                .arg(&sibling)
                .output()
                .unwrap();
            assert!(result.status.success(), "{label} {result:?}");
        }
        if label == "alpha35" {
            offline(&sibling, StorageAction::RestoreV3).unwrap();
        }
        let mut restored = open(&db);
        assert_eq!(read_new(&mut restored, &owner), expected);
        assert_eq!(read_new(&mut restored, &other), second);
        assert_eq!(hash(&active).unwrap(), preserved);
    }
    assert_eq!(
        read_new(&mut open(&active), &owner).memory.pending_plan,
        Some(proposal)
    );
}

#[test]
fn core03d_conversion_round_trips_latest_v2() {
    let (fixture, mut old) = legacy("core03d-roundtrip");
    let active = fixture.db();
    let journals = active.parent().unwrap().join("journals");
    fs::create_dir(&journals).unwrap();
    fs::write(
        journals.join("Journal.2026-12-03T120000.01.log"),
        concat!(
            "{\"timestamp\":\"2026-12-03T12:00:00Z\",\"event\":\"Fileheader\",\"part\":1}\n",
            "{\"timestamp\":\"2026-12-03T12:00:01Z\",\"event\":\"LoadGame\",\"FID\":\"F100\",\"Commander\":\"Synthetic CORE03D\"}\n",
        ),
    ).unwrap();
    let owner = Scope { fid: "F100".into(), source: journals.canonicalize().unwrap().to_str().unwrap().into() };
    old.update(&owner, Some((0, Command::CreateActive(draft(Criterion::Manual(5))))), Timestamp(1), |_| Ok(false)).unwrap();
    drop(old);
    migrate(&active).unwrap();
    let core01_export = reverse_export(&active).unwrap();
    let mut files = Files::lock(&active).unwrap();
    let v2_hash = hash(&active).unwrap();
    let core01_hash = hash(&files.backup).unwrap();
    files.available_override = Some(1);
    assert!(v3::offline(&files, StorageAction::MigrateV3).is_err());
    assert_eq!(hash(&active).unwrap(), v2_hash);
    files.available_override = None;
    v3::offline(&files, StorageAction::MigrateV3).unwrap();
    assert_eq!(hash(&files.backup).unwrap(), core01_hash);
    let Startup::Relational(conn) = startup(&active).unwrap() else { panic!("expected V3") };
    let mut store = RelationalStore::open(conn).unwrap();
    let saved = read_new(&mut store, &owner);
    let id = saved.memory.active.unwrap();
    assert!(saved.memory.mission_available());
    let latest = store.update(
        &owner, Some((saved.revision, Command::Report(id, 3))), Timestamp(2), |_| Ok(false),
    ).unwrap();
    drop(store);
    let v3_hash = hash(&active).unwrap();
    v3::offline(&files, StorageAction::RollbackV3).unwrap();
    let Startup::Relational(conn) = startup(&active).unwrap() else { panic!("expected V2") };
    assert_eq!(db_version(&conn).unwrap(), 2);
    let mut store = RelationalStore::open(conn).unwrap();
    let restored = read_new(&mut store, &owner);
    assert_eq!(restored.revision, latest.revision);
    assert_eq!(restored.memory.objective(id), latest.memory.objective(id));
    assert!(!restored.memory.mission_available());
    drop(store);
    // Opt-in compatibility rehearsal with the preserved alpha.6 binary.
    if let (Some(executable), Some(screenshot)) = (
        std::env::var_os("CORE03D_ALPHA6"),
        std::env::var_os("CORE03D_ALPHA6_SCREENSHOT"),
    ) {
        assert!(Path::new(&executable).is_absolute() && Path::new(&screenshot).is_absolute());
        assert!(!Path::new(&screenshot).exists());
        drop(files);
        let result = std::process::Command::new(executable)
            .env("PRAETORIUM_HOME", active.parent().unwrap())
            .args(["--isolated", "--mute", "--page", "Objectives", "--shot-delay", "4"])
            .arg("--journal-dir").arg(&journals)
            .arg("--screenshot").arg(&screenshot)
            .output().unwrap();
        assert!(result.status.success(), "alpha.6 exit: {}", result.status);
        assert!(Path::new(&screenshot).is_file());
        files = Files::lock(&active).unwrap();
    }
    v3::offline(&files, StorageAction::RestoreV3).unwrap();
    assert_eq!(hash(&active).unwrap(), v3_hash);
    v3::offline(&files, StorageAction::RecoverV3).unwrap();

    let state = suffixed(&active, ".core03d-state").unwrap();
    let first_receipt = hash(&state).unwrap();
    let evidence: Vec<_> = fs::read_dir(files.parent())
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            let name = path.file_name().unwrap().to_str().unwrap();
            name.contains(".core03d-generation-1-") || name.contains(".core03d-receipt-")
        })
        .chain([
            files.backup.clone(),
            files.state.clone(),
            core01_export,
            suffixed(&active, ".core03d-v2-backup").unwrap(),
        ])
        .map(|path| (hash(&path).unwrap(), path))
        .collect();

    let Startup::Relational(conn) = startup(&active).unwrap() else { panic!("expected V3") };
    let mut store = RelationalStore::open(conn).unwrap();
    let second = store.update(
        &owner, Some((latest.revision, Command::Report(id, 4))), Timestamp(3), |_| Ok(false),
    ).unwrap();
    drop(store);
    let second_v3 = hash(&active).unwrap();
    assert_ne!(second_v3, v3_hash);
    v3::offline(&files, StorageAction::RollbackV3).unwrap();
    let second_export = fs::read(&active).unwrap();
    let rolled_back_receipt = hash(&state).unwrap();
    let Startup::Relational(conn) = startup(&active).unwrap() else { panic!("expected V2") };
    assert_eq!(db_version(&conn).unwrap(), 2);
    let mut store = RelationalStore::open(conn).unwrap();
    let projected = read_new(&mut store, &owner);
    assert_eq!(projected.revision, second.revision);
    assert_eq!(projected.memory.objective(id), second.memory.objective(id));
    store.update(
        &owner, Some((projected.revision, Command::Report(id, 5))), Timestamp(4), |_| Ok(false),
    ).unwrap();
    drop(store);
    let divergent = hash(&active).unwrap();
    let result = v3::offline(&files, StorageAction::RestoreV3).unwrap_err();
    assert!(matches!(result, Error::Storage(message) if message.contains("diverged")));
    assert_eq!(hash(&active).unwrap(), divergent);
    assert_eq!(hash(&state).unwrap(), rolled_back_receipt);

    // Discard the synthetic edit explicitly to rehearse the second exact restore.
    fs::write(&active, second_export).unwrap();
    v3::offline(&files, StorageAction::RestoreV3).unwrap();
    assert_eq!(hash(&active).unwrap(), second_v3);
    for (digest, path) in evidence {
        assert_eq!(hash(&path).unwrap(), digest, "{}", path.display());
    }
    let archive = suffixed(&active, &format!(".core03d-receipt-{first_receipt}")).unwrap();
    assert_eq!(hash(&archive).unwrap(), first_receipt);
}

#[test]
fn core03d_fresh_v3_has_no_compatible_v2_origin() {
    let fixture = Fixture::new("core03d-fresh");
    let active = fixture.db();
    let files = Files::lock(&active).unwrap();
    v3::offline(&files, StorageAction::InitializeV3).unwrap();
    assert!(matches!(startup(&active), Ok(Startup::Relational(_))));
    assert!(v3::offline(&files, StorageAction::RollbackV3).is_err());
    let state = suffixed(&active, ".core03d-state").unwrap();
    fs::write(state, br#"{"version":2}"#).unwrap();
    assert!(startup(&active).is_err());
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
    drop(reopened);
    assert!(rollback(&active, Rollback::OriginalCheckpoint).is_err());
    // A later revision makes the staged export stale, even if the typed memory
    // content did not change.
    let conn = Connection::open(&active).unwrap();
    conn.execute(
        "UPDATE memory_scope SET revision = 43 WHERE fid = 'F100' AND revision = 42",
        [],
    )
    .unwrap();
    drop(conn);
    assert!(rollback(&active, Rollback::LatestExport).is_err());
    assert_eq!(hash(&export).unwrap(), export_hash);
    assert!(!exists(&suffixed(&active, ".core01-v2-retained").unwrap()).unwrap());
    reverse_export(&active).unwrap();
    expected[0].1.revision = 43;
    let latest = hash(&active).unwrap();
    rollback(&active, Rollback::LatestExport).unwrap();
    assert_eq!(hash(&backup).unwrap(), initial_hash);
    assert_eq!(
        hash(&suffixed(&active, ".core01-v2-retained").unwrap()).unwrap(),
        latest
    );
    assert_eq!(migrate(&active).unwrap(), MigrationResult::RolledBack);
    let mut reopened = Store::open(&active).unwrap();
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
        let legacy_hash = hash(&active).unwrap();
        assert!(startup(&active).is_err());
        assert_eq!(hash(&active).unwrap(), legacy_hash);
        convert(&active).unwrap();
        assert!(!read_state(&files.state).unwrap().unwrap().verified);
        let converted_hash = hash(&active).unwrap();
        assert!(startup(&active).is_err());
        assert_eq!(hash(&active).unwrap(), converted_hash);
    }
    assert_eq!(migrate(&active).unwrap(), MigrationResult::VerifiedPending);
    let export = reverse_export(&active).unwrap();
    let legacy = open_existing(&export, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    assert!(scopes(&legacy, VERSION).unwrap().is_empty());
    let state = suffixed(&active, ".core01-state").unwrap();
    fs::rename(&state, suffixed(&state, ".held").unwrap()).unwrap();
    assert!(migrate(&active).is_err());
    assert!(startup(&active).is_err());
    fs::rename(&active, suffixed(&active, ".held").unwrap()).unwrap();
    assert!(startup(&active).is_err());
    assert!(!exists(&active).unwrap());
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
    let staging = suffixed(&active, ".core01-v1-export.part").unwrap();
    let file = open_existing(&staging, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    assert!(db_version(&file).is_err());
}

#[test]
fn resumes_unpublished_backup_state_and_export() {
    let (fixture, old) = legacy("interrupted-artifacts");
    let active = fixture.db();
    drop(old);
    let original = hash(&active).unwrap();
    let backup = suffixed(&active, ".core01-v1-backup").unwrap();
    let backup_part = suffixed(&backup, ".part").unwrap();
    fs::write(&backup_part, b"incomplete copy").unwrap();
    let state = suffixed(&active, ".core01-state").unwrap();
    let state_part = suffixed(&state, ".part").unwrap();
    fs::write(&state_part, []).unwrap();
    fs::write(suffixed(&state_part, "-journal").unwrap(), [0; 8]).unwrap();
    assert_eq!(migrate(&active).unwrap(), MigrationResult::Converted);
    assert_eq!(hash(&backup).unwrap(), original);
    let export_part = suffixed(&active, ".core01-v1-export.part").unwrap();
    fs::write(&export_part, []).unwrap();
    fs::write(suffixed(&export_part, "-journal").unwrap(), [0; 8]).unwrap();
    let export = reverse_export(&active).unwrap();
    assert!(
        scopes(&Store::open(&export).unwrap().0, VERSION)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn recovers_published_backup_before_state_creation_and_blocks_low_capacity() {
    let (fixture, old) = legacy("backup-before-state");
    let active = fixture.db();
    drop(old);
    let original = hash(&active).unwrap();
    let mut files = Files::lock(&active).unwrap();
    files.available_override = Some(0);
    assert!(
        matches!(migrate_locked(&files), Err(Error::Storage(message)) if message.contains("insufficient"))
    );
    assert!(!exists(&files.backup).unwrap());
    assert_eq!(hash(&active).unwrap(), original);
    let part = suffixed(&files.backup, ".part").unwrap();
    copy_stage(&active, &part, &original, VERSION).unwrap();
    disk::publish(&part, &files.backup, false).unwrap();
    drop(files);
    assert_eq!(migrate(&active).unwrap(), MigrationResult::Converted);
    let mut files = Files::lock(&active).unwrap();
    files.available_override = Some(0);
    let v2_hash = hash(&active).unwrap();
    assert!(
        matches!(reverse_export_locked(&files), Err(Error::Storage(message)) if message.contains("insufficient"))
    );
    assert!(
        matches!(rollback::rollback_locked(&files, Rollback::OriginalCheckpoint),
        Err(Error::Storage(message)) if message.contains("insufficient"))
    );
    assert!(rollback::read_swap(&files).unwrap().is_none());
    assert!(!exists(&files.export).unwrap());
    assert_eq!(hash(&active).unwrap(), v2_hash);
}

#[test]
fn low_capacity_aborts_relational_update_without_changing_snapshot() {
    let (fixture, old) = legacy("low-capacity-worker");
    let active = fixture.db();
    drop(old);
    migrate(&active).unwrap();
    let mut files = Files::lock(&active).unwrap();
    files.available_override = Some(1);
    let Startup::Relational(conn) = startup(&active).unwrap() else {
        panic!("expected V2")
    };
    let before = hash(&active).unwrap();
    let mut store = RelationalStore::open(conn).unwrap();
    let key = scope("F100", "Journals");
    let result = store.update_checked(
        &key,
        Some((0, Command::Create(draft(Criterion::Manual(5))))),
        Timestamp(42),
        |_| Ok(false),
        || files.check_space(),
    );
    assert!(matches!(result, Err(Error::Storage(_))));
    assert_eq!(read_new(&mut store, &key), Snapshot::default());
    assert_eq!(hash(&active).unwrap(), before);
}

#[test]
fn resumes_rollback_on_both_sides_of_replacement() {
    let (fixture, old) = legacy("rollback-pending");
    let active = fixture.db();
    drop(old);
    let original = hash(&active).unwrap();
    migrate(&active).unwrap();
    let v2_hash = hash(&active).unwrap();
    {
        let files = Files::lock(&active).unwrap();
        rollback::prepare(&files, &files.backup).unwrap();
        assert!(startup(&active).is_err());
        assert_eq!(hash(&active).unwrap(), v2_hash);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        // A third-party reader can block deletion on Windows. The failed
        // replacement must leave the V2 pathname intact and pending.
        let blocking = OpenOptions::new()
            .read(true)
            .share_mode(3)
            .open(&active)
            .unwrap();
        assert!(migrate(&active).is_err());
        assert_eq!(hash(&active).unwrap(), v2_hash);
        drop(blocking);
    }
    assert_eq!(migrate(&active).unwrap(), MigrationResult::RolledBack);
    let backup = suffixed(&active, ".core01-v1-backup").unwrap();
    let retained = suffixed(&active, ".core01-v2-retained").unwrap();
    assert_eq!(hash(&active).unwrap(), original);
    assert_eq!(hash(&backup).unwrap(), original);
    assert_eq!(hash(&retained).unwrap(), v2_hash);
    {
        let files = Files::lock(&active).unwrap();
        // Model a restart after the rename, before the final state commit.
        rollback::set_pending_for_test(&files).unwrap();
        assert!(startup(&active).is_err());
        assert_eq!(hash(&active).unwrap(), original);
    }
    assert_eq!(migrate(&active).unwrap(), MigrationResult::RolledBack);
    assert_eq!(migrate(&active).unwrap(), MigrationResult::RolledBack);
    assert!(matches!(startup(&active), Ok(Startup::RolledBack(_))));
    fs::write(&retained, b"corrupt").unwrap();
    assert!(migrate(&active).is_err());
    assert!(startup(&active).is_err());
    assert_eq!(hash(&active).unwrap(), original);
}

#[test]
fn rollback_restores_original_before_writes() {
    let (fixture, old) = legacy("rollback-original");
    let active = fixture.db();
    let key = scope("F100", "Journals");
    insert(&old, &key, 7, &encode_legacy(&Memory::default()).unwrap());
    drop(old);
    migrate(&active).unwrap();
    rollback(&active, Rollback::OriginalCheckpoint).unwrap();
    assert_eq!(
        read_legacy(&mut Store::open(&active).unwrap(), &key).revision,
        7
    );
}

#[test]
#[ignore = "creates isolated profiles for a manual legacy-executable check"]
fn prepare_legacy_executable_profiles() {
    let root = PathBuf::from(std::env::var_os("CORE01_COMPAT_FIXTURE_ROOT").unwrap());
    assert!(root.is_absolute());
    fs::create_dir(&root).unwrap();
    for (profile, mode) in [
        ("startup", None),
        ("pre-write", Some(Rollback::OriginalCheckpoint)),
        ("post-write", Some(Rollback::LatestExport)),
    ] {
        let dir = root.join(profile);
        let journals = dir.join("journals");
        fs::create_dir_all(&journals).unwrap();
        let key = Scope {
            fid: "F100".into(),
            source: journals.canonicalize().unwrap().to_str().unwrap().into(),
        };
        fs::write(
            journals.join("Journal.2026-12-01T120000.01.log"),
            concat!(
                "{\"timestamp\":\"2026-12-01T12:00:00Z\",\"event\":\"Fileheader\",\"part\":1}\n",
                "{\"timestamp\":\"2026-12-01T12:00:01Z\",\"event\":\"LoadGame\",\"FID\":\"F100\",\"Commander\":\"Synthetic CORE01\"}\n",
            ),
        )
        .unwrap();
        let active = dir.join("objectives.sqlite3");
        let old = Store::open(&active).unwrap();
        let mut memory = Memory::default();
        memory
            .create(
                Timestamp(42),
                draft(Criterion::Manual(5)),
                Author::Commander,
            )
            .unwrap();
        insert(&old, &key, 7, &encode_legacy(&memory).unwrap());
        drop(old);
        let Some(mode) = mode else { continue };
        migrate(&active).unwrap();
        if matches!(mode, Rollback::LatestExport) {
            let mut v2 = RelationalStore::open(Connection::open(&active).unwrap()).unwrap();
            let mut edited = draft(Criterion::Manual(5));
            edited.title = "Survey route after migration".into();
            v2.update(
                &key,
                Some((7, Command::Edit(1, edited))),
                Timestamp(43),
                |_| Ok(false),
            )
            .unwrap();
            drop(v2);
            reverse_export(&active).unwrap();
        }
        rollback(&active, mode).unwrap();
    }
}

#[test]
fn measures_bounded_storage_peaks() {
    use crate::objectives::{
        MAX_HISTORY, MAX_NOTES, MAX_OBJECTIVES, MAX_PROPOSALS, MAX_STEPS, MAX_TEXT, MAX_TITLE,
        ProposalDecision,
    };
    use std::sync::atomic::{AtomicBool, Ordering};

    fn measure(dir: &Path, action: impl FnOnce()) {
        let stop = AtomicBool::new(false);
        let peak = std::thread::scope(|scope| {
            let sampler = scope.spawn(|| {
                let mut peak = [0; 4];
                loop {
                    let mut sample = [0; 4];
                    for entry in fs::read_dir(dir).unwrap().flatten() {
                        if let Ok(meta) = entry.metadata() {
                            let bytes = meta.len();
                            let name = entry.file_name();
                            let name = name.to_string_lossy();
                            sample[0] += bytes;
                            if name.ends_with("-journal") {
                                sample[1] += bytes;
                            }
                            if name.ends_with(".part") {
                                sample[2] += bytes;
                            }
                            if name == "objectives.sqlite3.core01-v1-export" {
                                sample[3] += bytes;
                            }
                        }
                    }
                    for (peak, sample) in peak.iter_mut().zip(sample) {
                        *peak = (*peak).max(sample);
                    }
                    if stop.load(Ordering::Acquire) {
                        return peak;
                    }
                    std::thread::sleep(Duration::from_millis(1));
                }
            });
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(action));
            stop.store(true, Ordering::Release);
            let peak = sampler.join().unwrap();
            if let Err(error) = result {
                std::panic::resume_unwind(error);
            }
            peak
        });
        eprintln!("storage peak bytes [total, journals, staging, published export]: {peak:?}");
    }

    let (fixture, old) = legacy("storage-peak");
    let active = fixture.db();
    let large_draft = Draft {
        title: "\"".repeat(MAX_TITLE),
        description: "\"".repeat(MAX_TEXT),
        constraints: "\"".repeat(MAX_TEXT),
        criterion: Criterion::Manual(i64::MAX as u64),
        fitting: None,
        steps: vec![
            Step {
                text: "\"".repeat(MAX_TITLE),
                milestone: true,
                done: true
            };
            MAX_STEPS
        ],
    };
    let at = Timestamp(42);
    let mut memory = Memory::default();
    for _ in 0..MAX_OBJECTIVES {
        let id = memory
            .create(at, large_draft.clone(), Author::Commander)
            .unwrap();
        let objective = memory.objective_mut(id).unwrap();
        for _ in 0..MAX_HISTORY {
            objective.record(
                at,
                HistoryKind::Progress(Progress {
                    confirmed: u64::MAX,
                    estimate: Some(u64::MAX),
                    source: EvidenceKind::CommanderReport,
                    observed_at: Some(at),
                }),
            );
        }
    }
    for _ in 0..MAX_NOTES {
        memory
            .apply(
                Command::SaveNote(Note {
                    id: 0,
                    kind: NoteKind::Decision,
                    text: "\"".repeat(MAX_TEXT),
                    share_with_ask: false,
                }),
                at,
            )
            .unwrap();
    }
    for _ in 0..MAX_PROPOSALS {
        memory.last_id += 1;
        memory.proposals.push(ProposalDecision {
            id: memory.last_id,
            draft: large_draft.clone(),
            at,
            accepted_objective: None,
        });
    }
    let mut payload = encode_legacy(&memory).unwrap();
    eprintln!("canonical bytes per scope: {}", payload.len());
    payload.resize(super::super::MAX_BYTES, b' ');
    let tx = old.0.unchecked_transaction().unwrap();
    for id in 1..=MAX_SCOPES {
        tx.execute(
            "INSERT INTO objective_memory VALUES (?1, ?2, ?3, ?4)",
            params![format!("F{id}"), "/synthetic/storage", id, &payload],
        )
        .unwrap();
    }
    tx.execute_batch(
        "PRAGMA secure_delete = OFF;
        CREATE TABLE expanded (padding BLOB);
        INSERT INTO expanded VALUES (zeroblob(67108864));
        DROP TABLE expanded;",
    )
    .unwrap();
    tx.commit().unwrap();
    drop(old);
    let dir = active.parent().unwrap();
    eprintln!(
        "expanded V1 bytes: {}",
        fs::metadata(&active).unwrap().len()
    );
    measure(dir, || {
        migrate(&active).unwrap();
    });
    measure(dir, || {
        reverse_export(&active).unwrap();
    });
    measure(dir, || {
        rollback(&active, Rollback::LatestExport).unwrap();
    });
}

#[test]
fn crash_mid_conversion() {
    let Some(path) = std::env::var_os("CORE01_TEST_CRASH_DB") else {
        return;
    };
    let path = PathBuf::from(path);
    let files = Files::lock(&path).unwrap();
    let state_only = std::env::var_os("CORE01_TEST_CRASH_STATE").is_some();
    let target = if state_only { &files.state } else { &path };
    let conn = open_existing(target, OpenFlags::SQLITE_OPEN_READ_WRITE).unwrap();
    relational::configure(&conn).unwrap();
    let tx = conn.unchecked_transaction().unwrap();
    if state_only {
        tx.execute("UPDATE migration_state SET verified = 1", [])
            .unwrap();
    } else {
        relational::create_schema(&tx).unwrap();
        tx.execute("DROP TABLE objective_memory", []).unwrap();
        tx.pragma_update(None, "user_version", relational::VERSION)
            .unwrap();
    }
    tx.cache_flush().unwrap();
    std::process::exit(71);
}

#[test]
fn replays_hot_conversion_journal_without_initializing_missing_store() {
    let (fixture, old) = legacy("hot-conversion");
    let active = fixture.db();
    let key = scope("F100", "Journals");
    insert(&old, &key, 9, &encode_legacy(&Memory::default()).unwrap());
    drop(old);
    {
        let files = Files::lock(&active).unwrap();
        prepare_backup(&files).unwrap();
    }
    let state_journal = suffixed(&active, ".core01-state-journal").unwrap();
    let active_journal = suffixed(&active, "-journal").unwrap();
    let (_, module) = module_path!().split_once("::").unwrap();
    let test = format!("{module}::crash_mid_conversion");
    for (state_only, journal) in [(true, &state_journal), (false, &active_journal)] {
        let mut child = std::process::Command::new(std::env::current_exe().unwrap());
        child
            .args(["--exact", &test])
            .env("CORE01_TEST_CRASH_DB", &active);
        if state_only {
            child.env("CORE01_TEST_CRASH_STATE", "1");
        } else {
            child.env_remove("CORE01_TEST_CRASH_STATE");
        }
        assert_eq!(child.status().unwrap().code(), Some(71));
        assert!(!cold_journal(journal).unwrap());
    }
    assert_eq!(migrate(&active).unwrap(), MigrationResult::Converted);
    assert!(!exists(&state_journal).unwrap());
    assert!(!exists(&active_journal).unwrap());
    let moved = suffixed(&active, ".held").unwrap();
    fs::rename(&active, &moved).unwrap();
    assert!(migrate(&active).is_err());
    assert!(rollback(&active, Rollback::OriginalCheckpoint).is_err());
    assert!(!exists(&active).unwrap());
    assert!(exists(&moved).unwrap());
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

#[test]
fn interrupted_initialization_rebuilds_stage_and_restarts_as_v1() {
    for committed in [false, true] {
        let fixture = Fixture::new(if committed {
            "init-committed"
        } else {
            "init-incomplete"
        });
        let active = fixture.db();
        let _lock = Files::lock(&active).unwrap();
        let staging = suffixed(&active, ".init.part").unwrap();
        drop(create_private(&staging).unwrap());
        if committed {
            let mut conn = open_existing(&staging, OpenFlags::SQLITE_OPEN_READ_WRITE).unwrap();
            Store::initialize_schema(&mut conn).unwrap();
        } else {
            fs::write(
                suffixed(&staging, "-journal").unwrap(),
                b"interrupted scratch",
            )
            .unwrap();
        }

        assert!(matches!(startup(&active), Ok(Startup::New)));
        assert!(!active.exists());
        drop(initialize_legacy(&active).unwrap());
        assert!(matches!(startup(&active), Ok(Startup::Legacy(_))));
        let before = hash(&active).unwrap();
        assert!(initialize_legacy(&active).is_err());
        assert_eq!(hash(&active).unwrap(), before);
    }
}

#[test]
fn interrupted_initialization_preserves_recovery_artifacts_and_invalid_canonical_files() {
    let fixture = Fixture::new("init-blocked");
    let active = fixture.db();
    let files = Files::lock(&active).unwrap();
    let staging = suffixed(&active, ".init.part").unwrap();
    fs::write(&staging, b"scratch").unwrap();
    for artifact in [
        &files.backup,
        &files.state,
        &suffixed(&active, ".core01-v2-retained").unwrap(),
    ] {
        fs::write(artifact, b"recovery evidence").unwrap();
        assert!(startup(&active).is_err());
        assert!(initialize_legacy(&active).is_err());
        assert!(!active.exists());
        assert_eq!(fs::read(artifact).unwrap(), b"recovery evidence");
        fs::remove_file(artifact).unwrap();
    }
    for invalid in [b"damaged database".as_slice(), b"".as_slice()] {
        fs::write(&active, invalid).unwrap();
        assert!(startup(&active).is_err());
        assert!(initialize_legacy(&active).is_err());
        assert_eq!(fs::read(&active).unwrap(), invalid);
        assert_eq!(fs::read(&staging).unwrap(), b"scratch");
    }
}
