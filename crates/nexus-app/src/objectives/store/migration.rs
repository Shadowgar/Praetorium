use super::{
    APP_ID, Error, MAX_SCOPES, Scope, Snapshot, V1_SCHEMA, VERSION, decode_legacy, encode_legacy,
    legacy_row,
};
use super::{OBJECTIVE_DB, StorageAction, relational};
use rusqlite::{Connection, OpenFlags, Transaction, TransactionBehavior, params};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::time::Duration;

mod disk;
mod alpha35;
mod rollback;
mod v3;

#[derive(Debug, PartialEq, Eq)]
pub(super) enum MigrationResult {
    Converted,
    VerifiedPending,
    AlreadyVerified,
    RolledBack,
}

struct Files<'a> {
    active: &'a Path,
    backup: PathBuf,
    state: PathBuf,
    export: PathBuf,
    #[cfg(test)]
    _lock: Option<File>,
    #[cfg(test)]
    available_override: Option<u64>,
}

impl<'a> Files<'a> {
    fn new(active: &'a Path) -> Result<Self, Error> {
        active
            .parent()
            .filter(|path| path.is_absolute())
            .ok_or_else(inconsistent_state)?;
        Ok(Self {
            active,
            backup: suffixed(active, ".core01-v1-backup")?,
            state: suffixed(active, ".core01-state")?,
            export: suffixed(active, ".core01-v1-export")?,
            #[cfg(test)]
            _lock: None,
            #[cfg(test)]
            available_override: None,
        })
    }

    #[cfg(test)]
    fn lock(active: &'a Path) -> Result<Self, Error> {
        let mut files = Self::new(active)?;
        let lock = crate::lock_instance(files.parent())
            .ok_or_else(|| storage("Objective recovery requires exclusive profile ownership."))?;
        files._lock = Some(lock);
        Ok(files)
    }

    fn parent(&self) -> &Path {
        self.active
            .parent()
            .expect("database directory was checked")
    }

    fn largest_file(&self) -> Result<u64, Error> {
        let mut largest = 0;
        for path in [self.active, &self.backup, &self.export] {
            if exists(path)? {
                largest = largest.max(disk::regular_file(path)?.len());
            }
        }
        Ok(largest)
    }

    fn check_space(&self) -> Result<(), Error> {
        let largest = self.largest_file()?;
        #[cfg(test)]
        if let Some(available) = self.available_override {
            return disk::require_space(largest, available);
        }
        disk::require_space(largest, disk::free_space(self.parent())?)
    }

    fn has_recovery_artifacts(&self) -> Result<bool, Error> {
        for suffix in [
            ".core01-v1-backup",
            ".core01-v1-backup.part",
            ".core01-state",
            ".core01-state.part",
            ".core01-v1-export",
            ".core01-v1-export.part",
            ".core01-v2-retained",
            ".core01-v2-retained.part",
            ".core01-swap.part",
        ] {
            let path = suffixed(self.active, suffix)?;
            if exists(&path)? || has_sidecars(&path)? {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

fn suffixed(path: &Path, suffix: &str) -> Result<PathBuf, Error> {
    let mut name = path
        .file_name()
        .ok_or_else(|| storage("Objective recovery requires a database filename."))?
        .to_os_string();
    name.push(suffix);
    Ok(path.with_file_name(name))
}

// The caller acquired the normal profile instance lock before dispatch. No
// settings, journal, worker, window or network service is started on this path.
pub(super) fn offline(profile: &Path, action: StorageAction) -> Result<&'static str, Error> {
    if matches!(
        action,
        StorageAction::PrepareAlpha35 | StorageAction::PrepareAlpha36
    ) {
        return alpha35::prepare(profile, matches!(action, StorageAction::PrepareAlpha35));
    }
    let active = profile.join(OBJECTIVE_DB);
    let files = Files::new(&active)?;
    if matches!(
        action,
        StorageAction::InitializeV3 | StorageAction::MigrateV3 | StorageAction::RecoverV3
            | StorageAction::RollbackV3 | StorageAction::RestoreV3
    ) {
        return v3::offline(&files, action);
    }
    if v3::has_artifacts(&files)? {
        return Err(storage("Use a V3-specific objective storage command for this profile."));
    }
    disk::free_space(profile)?;
    disk::regular_file(&active)?;
    match action {
        StorageAction::Migrate | StorageAction::Recover => {
            if matches!(action, StorageAction::Recover)
                && !exists(&files.state)?
                && !exists(&files.backup)?
            {
                return Err(storage(
                    "No published objective migration or rollback recovery state was found.",
                ));
            }
            if matches!(action, StorageAction::Migrate) && rollback::read_swap(&files)?.is_some() {
                return Err(storage(
                    "A rollback receipt exists. Use the offline recover command.",
                ));
            }
            Ok(match migrate_locked(&files)? {
                MigrationResult::Converted => "Objective storage converted and verified as V2.",
                MigrationResult::VerifiedPending => {
                    "Pending objective storage conversion verified as V2."
                }
                MigrationResult::AlreadyVerified => "V2 objective storage is already verified.",
                MigrationResult::RolledBack => "Rollback verified. V1 objective storage is active.",
            })
        }
        StorageAction::Export => {
            reverse_export_locked(&files)?;
            Ok("A verified V1 export is ready.")
        }
        StorageAction::RollbackOriginal | StorageAction::RollbackLatest => {
            let mode = if matches!(action, StorageAction::RollbackOriginal) {
                rollback::Rollback::OriginalCheckpoint
            } else {
                rollback::Rollback::LatestExport
            };
            rollback::rollback_locked(&files, mode)?;
            Ok("Rollback verified. V1 objective storage is active.")
        }
        _ => unreachable!("V3 commands were dispatched"),
    }
}

#[cfg(test)]
fn migrate(active: &Path) -> Result<MigrationResult, Error> {
    let files = Files::lock(active)?;
    migrate_locked(&files)
}

fn migrate_locked(files: &Files<'_>) -> Result<MigrationResult, Error> {
    disk::regular_file(files.active)?;
    if rollback::resume_if_recorded(files)? {
        return Ok(MigrationResult::RolledBack);
    }
    rollback::refuse_untracked_retained(files)?;
    let state = load_state(files)?;
    recover_database(files, files.active)?;
    let conn = open_existing(files.active, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let version = db_version(&conn)?;
    verify_format(&conn, version)?;

    if version == relational::VERSION {
        let state = state.ok_or_else(inconsistent_state)?;
        if state.verified {
            open_backup(files, &state)?;
            let tx = conn.unchecked_transaction()?;
            for scope in scopes(&tx, version)? {
                relational::read_scope(&tx, &scope)?;
            }
            return Ok(MigrationResult::AlreadyVerified);
        }
        drop(conn);
        verify_and_mark(files, &state)?;
        return Ok(MigrationResult::VerifiedPending);
    }
    drop(conn);

    files.check_space()?;
    let state = match state {
        Some(state) if !state.verified => {
            open_backup(files, &state)?;
            if hash(files.active)? != state.backup_hash {
                return Err(inconsistent_state());
            }
            state
        }
        Some(_) => return Err(inconsistent_state()),
        None => prepare_backup(files)?,
    };

    convert(files.active)?;
    verify_and_mark(files, &state)?;
    Ok(MigrationResult::Converted)
}

pub(super) enum Startup {
    New,
    Legacy(Connection),
    Relational(Connection),
    RolledBack(Connection),
}

pub(super) fn initialize_legacy(active: &Path) -> Result<Connection, Error> {
    // Recheck the canonical path and recovery artifacts under the profile lock
    // before touching the scratch file. Only this unpublished file can be rebuilt.
    if !matches!(startup(active)?, Startup::New) {
        return Err(inconsistent_state());
    }
    let staging = suffixed(active, ".init.part")?;
    reset_scratch(&staging)?;
    drop(create_private(&staging)?);
    let mut conn = open_existing(&staging, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    super::Store::initialize_schema(&mut conn)?;
    drop(conn);
    let verified = open_existing(&staging, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    verify_format(&verified, VERSION)?;
    drop(verified);
    disk::publish_initial(&staging, active)?;
    open_existing(active, OpenFlags::SQLITE_OPEN_READ_WRITE)
}

pub(super) fn startup(active: &Path) -> Result<Startup, Error> {
    let files = Files::new(active)?;
    if v3::has_artifacts(&files)? {
        return v3::startup(&files);
    }
    let recovering = files.has_recovery_artifacts()?;
    if !exists(active)? {
        if recovering || has_sidecars(active)? {
            return Err(inconsistent_state());
        }
        return Ok(Startup::New);
    }
    disk::regular_file(active)?;
    if !recovering {
        // Keep normal legacy SQLite crash recovery. Verify capacity before
        // SQLite can replay a journal, and reject a V2 file without its state.
        if has_sidecars(active)? {
            // Opening SQLite can replay a hot journal before inspecting its
            // format. Only a known V1 header may take the ordinary path.
            let mut header = [0; 72];
            File::open(active)
                .and_then(|mut file| file.read_exact(&mut header))
                .map_err(io_error)?;
            if &header[..16] != b"SQLite format 3\0"
                || header[60..64] != VERSION.to_be_bytes()
                || header[68..72] != APP_ID.to_be_bytes()
            {
                return Err(inconsistent_state());
            }
            replay_journal(active, || check_write_space(active))?;
        }
        let conn = open_existing(active, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
        verify_format(&conn, VERSION)?;
        return Ok(Startup::Legacy(conn));
    }

    let state = read_state(&files.state)?
        .filter(|state| state.verified)
        .ok_or_else(inconsistent_state)?;
    open_backup(&files, &state)?;
    let swap = rollback::read_swap(&files)?;
    if let Some(swap) = swap {
        rollback::verify_completed(&files, &state, &swap)?;
        let conn = open_existing(active, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        return Ok(Startup::RolledBack(conn));
    }
    verify_v2_receipts(&files)?;
    let conn = open_existing(active, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    verify_relational(&conn, relational::VERSION)?;
    Ok(Startup::Relational(conn))
}

fn verify_v2_receipts(files: &Files<'_>) -> Result<(), Error> {
    let state = read_state(&files.state)?
        .filter(|state| state.verified)
        .ok_or_else(inconsistent_state)?;
    open_backup(files, &state)?;
    if rollback::read_swap(files)?.is_some() {
        return Err(inconsistent_state());
    }
    rollback::refuse_untracked_retained(&files)?;
    for path in [&files.backup, &files.state] {
        let staging = suffixed(path, ".part")?;
        if exists(&staging)? || has_sidecars(&staging)? {
            return Err(inconsistent_state());
        }
    }
    for suffix in [".core01-v2-retained.part", ".core01-swap.part"] {
        let staging = suffixed(files.active, suffix)?;
        if exists(&staging)? || has_sidecars(&staging)? {
            return Err(inconsistent_state());
        }
    }
    if exists(&files.export)? {
        let export = open_existing(&files.export, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        verify_format(&export, VERSION)?;
    } else {
        refuse_sidecars(&files.export)?;
    }
    Ok(())
}

fn verify_relational(conn: &Connection, version: i32) -> Result<(), Error> {
    verify_format(conn, version)?;
    {
        let tx = conn.unchecked_transaction()?;
        for scope in scopes(&tx, version)? {
            relational::read_scope(&tx, &scope)?;
            if version == relational::MISSION_VERSION {
                relational::verify_missions(&tx, &scope)?;
            }
        }
    }
    Ok(())
}

pub(super) fn check_write_space(active: &Path) -> Result<(), Error> {
    let files = Files::new(active)?;
    disk::require_space(
        files.largest_file()?,
        disk::available_space(files.parent())?,
    )
}

fn prepare_backup(files: &Files<'_>) -> Result<State, Error> {
    refuse_sidecars(&files.backup)?;
    let source = open_existing(files.active, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    for scope in scopes(&source, VERSION)? {
        read_v1(&source, &scope)?;
    }
    drop(source);
    let state = State {
        backup_hash: hash(files.active)?,
        verified: false,
    };
    if !exists(&files.backup)? {
        let staging = suffixed(&files.backup, ".part")?;
        copy_stage(files.active, &staging, &state.backup_hash, VERSION)?;
        disk::publish(&staging, &files.backup, false)?;
    }
    open_backup(files, &state)?;
    disk::flush_file(&files.backup)?;
    create_state(&files.state, &state)?;
    Ok(state)
}

fn convert(path: &Path) -> Result<(), Error> {
    let mut conn = open_existing(path, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    relational::configure(&conn)?;
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    verify_format(&tx, VERSION)?;
    relational::create_schema(&tx)?;
    for scope in scopes(&tx, VERSION)? {
        relational::write_scope(&tx, &scope, &read_v1(&tx, &scope)?)?;
    }
    verify_equivalence(&tx, &tx)?;
    tx.execute("DROP TABLE objective_memory", [])?;
    tx.pragma_update(None, "user_version", relational::VERSION)?;
    verify_format(&tx, relational::VERSION)?;
    tx.commit()?;
    Ok(())
}

fn verify_and_mark(files: &Files<'_>, state: &State) -> Result<(), Error> {
    let backup = open_backup(files, state)?;
    let mut reopened = open_existing(files.active, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let tx = reopened.transaction()?;
    verify_format(&tx, relational::VERSION)?;
    verify_equivalence(&backup, &tx)?;
    tx.commit()?;
    drop(reopened);
    disk::flush_file(files.active)?;

    let mut conn = open_existing(&files.state, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    relational::configure(&conn)?;
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let changed = tx.execute(
        "UPDATE migration_state SET verified = 1 WHERE id = 1 AND verified = 0 AND backup_hash = ?1",
        [&state.backup_hash],
    )?;
    if changed != 1 {
        return Err(inconsistent_state());
    }
    tx.commit()?;
    drop(conn);
    disk::flush_file(&files.state)
}

// A stale published export can be refreshed explicitly. It stays in place
// until the new export passes both typed comparisons.
#[cfg(test)]
fn reverse_export(active: &Path) -> Result<PathBuf, Error> {
    let files = Files::lock(active)?;
    reverse_export_locked(&files)?;
    Ok(files.export)
}

fn reverse_export_locked(files: &Files<'_>) -> Result<(), Error> {
    let state = load_state(files)?
        .filter(|state| state.verified)
        .ok_or_else(inconsistent_state)?;
    open_backup(files, &state)?;
    rollback::refuse_untracked_retained(files)?;
    if rollback::read_swap(files)?.is_some() {
        return Err(inconsistent_state());
    }
    recover_database(files, files.active)?;
    files.check_space()?;
    let mut source = open_existing(files.active, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let snapshot = source.transaction()?;
    verify_format(&snapshot, relational::VERSION)?;
    refuse_sidecars(&files.export)?;
    let refresh = exists(&files.export)?;
    if refresh {
        let prior = open_existing(&files.export, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        verify_format(&prior, VERSION)?;
        if verify_equivalence(&prior, &snapshot).is_ok() {
            return Err(storage("A current reverse export already exists."));
        }
        for scope in scopes(&prior, VERSION)? {
            read_v1(&prior, &scope)?;
        }
    }
    let staging = suffixed(&files.export, ".part")?;
    reset_scratch(&staging)?;
    drop(create_private(&staging)?);
    let mut dest = open_existing(&staging, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    relational::configure(&dest)?;
    let tx = dest.transaction_with_behavior(TransactionBehavior::Immediate)?;
    tx.execute_batch(V1_SCHEMA)?;
    tx.pragma_update(None, "application_id", APP_ID)?;
    tx.pragma_update(None, "user_version", VERSION)?;
    for scope in scopes(&snapshot, relational::VERSION)? {
        let memory = relational::read_scope(&snapshot, &scope)?;
        let data = encode_legacy(&memory.memory)?;
        tx.execute(
            "INSERT INTO objective_memory (fid, source, revision, data) VALUES (?1, ?2, ?3, ?4)",
            params![scope.fid, scope.source, memory.revision, data],
        )?;
    }
    // Use the same bounded row query, decoder and validation as the legacy worker.
    // ISO formatting can collapse distinct epoch seconds, so compare decoded types.
    verify_equivalence(&tx, &snapshot)?;
    verify_format(&tx, VERSION)?;
    tx.commit()?;
    drop(dest);
    let reopened = open_existing(&staging, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    verify_format(&reopened, VERSION)?;
    verify_equivalence(&reopened, &snapshot)?;
    drop(reopened);
    disk::publish(&staging, &files.export, refresh)?;
    snapshot.commit()?;
    Ok(())
}

fn scopes(conn: &Connection, version: i32) -> Result<Vec<Scope>, Error> {
    let sql = if version == VERSION {
        "SELECT fid, source FROM objective_memory ORDER BY fid, source LIMIT ?1"
    } else {
        "SELECT fid, source FROM memory_scope ORDER BY fid, source LIMIT ?1"
    };
    let mut stmt = conn.prepare(sql)?;
    let keys = stmt
        .query_map([MAX_SCOPES + 1], |row| {
            Ok(Scope {
                fid: row.get(0)?,
                source: row.get(1)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    if keys.len() > MAX_SCOPES as usize {
        return Err(storage(
            "Objective storage exceeds its commander/source limit.",
        ));
    }
    Ok(keys)
}

fn read_v1(conn: &Connection, scope: &Scope) -> Result<Snapshot, Error> {
    let (revision, data) = legacy_row(conn, scope)?.ok_or(Error::DamagedScope)?;
    let memory = decode_legacy(data.as_deref()).ok_or(Error::DamagedScope)?;
    if revision <= 0 {
        return Err(Error::DamagedScope);
    }
    Ok(Snapshot { revision, memory })
}

fn verify_equivalence(v1: &Connection, v2: &Transaction<'_>) -> Result<(), Error> {
    let keys = scopes(v1, VERSION)?;
    if keys != scopes(v2, relational::VERSION)? {
        return Err(equivalence_error());
    }
    for scope in keys {
        if read_v1(v1, &scope)? != relational::read_scope(v2, &scope)? {
            return Err(equivalence_error());
        }
    }
    verify_links(v2)
}

fn equivalence_error() -> Error {
    storage("The objective databases did not preserve the same typed records.")
}

fn db_version(conn: &Connection) -> Result<i32, Error> {
    let id: i32 = conn.pragma_query_value(None, "application_id", |row| row.get(0))?;
    let version: i32 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
    if id != APP_ID || !matches!(version, VERSION | relational::VERSION | relational::MISSION_VERSION) {
        return Err(storage("Objective storage has an unsupported format."));
    }
    Ok(version)
}

pub(super) fn verify_format(conn: &Connection, version: i32) -> Result<(), Error> {
    if db_version(conn)? != version {
        return Err(inconsistent_state());
    }
    let tables: &[&str] = if version == VERSION {
        &["objective_memory"]
    } else if version == relational::VERSION {
        &[
            "draft_step",
            "memory_record",
            "memory_scope",
            "objective_history",
        ]
    } else {
        &[
            "draft_step",
            "memory_record",
            "memory_scope",
            "mission_evidence",
            "mission_plan",
            "mission_step",
            "objective_history",
        ]
    };
    let mut tables = tables.to_vec();
    let pending = version != VERSION && relational::has_pending_table(conn)?;
    if pending {
        tables.push("pending_plan");
    }
    verify_tables(conn, &tables)?;
    if version == VERSION {
        let sql: String = conn.query_row(
            "SELECT sql FROM sqlite_schema WHERE name = 'objective_memory'",
            [],
            |row| row.get(0),
        )?;
        if !sql
            .split_whitespace()
            .eq(V1_SCHEMA.trim_end_matches(';').split_whitespace())
        {
            return Err(storage(
                "Objective storage has an unexpected legacy table definition.",
            ));
        }
    }
    integrity(conn)?;
    if version != VERSION {
        let expected = Connection::open_in_memory()?;
        expected.pragma_update(None, "foreign_keys", true)?;
        let tx = expected.unchecked_transaction()?;
        relational::create_schema(&tx)?;
        if version == relational::MISSION_VERSION {
            tx.execute_batch(relational::MISSION_SCHEMA)?;
        }
        if pending {
            tx.execute_batch(relational::PENDING_SCHEMA)?;
        }
        if table_definitions(conn)? != table_definitions(&tx)? {
            return Err(storage(
                "Objective storage has unexpected relational table definitions.",
            ));
        }
        verify_links(conn)?;
    }
    Ok(())
}

fn table_definitions(conn: &Connection) -> Result<Vec<String>, Error> {
    let mut stmt = conn.prepare(
        "SELECT sql FROM sqlite_schema WHERE type = 'table' AND name NOT GLOB 'sqlite_*' ORDER BY name",
    )?;
    Ok(stmt
        .query_map([], |row| row.get(0))?
        .collect::<rusqlite::Result<_>>()?)
}

fn verify_links(conn: &Connection) -> Result<(), Error> {
    let mut check = conn.prepare("PRAGMA foreign_key_check")?;
    if check.query([])?.next()?.is_some() {
        return Err(storage("Objective storage failed its foreign-key check."));
    }
    Ok(())
}

fn verify_tables(conn: &Connection, expected: &[&str]) -> Result<(), Error> {
    let mut stmt = conn.prepare(
        "SELECT name FROM sqlite_schema WHERE name NOT GLOB 'sqlite_*' AND type = 'table' ORDER BY name",
    )?;
    let tables = stmt
        .query_map([], |row| row.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let other: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name NOT GLOB 'sqlite_*' AND type <> 'table')",
        [], |row| row.get(0),
    )?;
    if tables != expected || other {
        return Err(storage("Objective storage has an unexpected schema."));
    }
    Ok(())
}

fn integrity(conn: &Connection) -> Result<(), Error> {
    let result: String = conn.query_row("PRAGMA main.integrity_check(1)", [], |row| row.get(0))?;
    if result != "ok" {
        return Err(storage("Objective storage failed its integrity check."));
    }
    Ok(())
}

struct State {
    backup_hash: String,
    verified: bool,
}

fn create_state(path: &Path, state: &State) -> Result<(), Error> {
    let staging = suffixed(path, ".part")?;
    reset_scratch(&staging)?;
    drop(create_private(&staging)?);
    let mut conn = open_existing(&staging, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    relational::configure(&conn)?;
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    tx.execute_batch(
        "CREATE TABLE migration_state (
            id INTEGER PRIMARY KEY CHECK(id = 1),
            backup_hash TEXT NOT NULL,
            verified INTEGER NOT NULL CHECK(verified IN (0, 1))
        ) STRICT;",
    )?;
    tx.execute(
        "INSERT INTO migration_state VALUES (1, ?1, 0)",
        [&state.backup_hash],
    )?;
    tx.commit()?;
    drop(conn);
    let reopened = read_state(&staging)?.ok_or_else(inconsistent_state)?;
    if reopened.verified || reopened.backup_hash != state.backup_hash {
        return Err(inconsistent_state());
    }
    disk::publish(&staging, path, false)
}

fn load_state(files: &Files<'_>) -> Result<Option<State>, Error> {
    if exists(&files.state)? {
        recover_database(files, &files.state)?;
    }
    read_state(&files.state)
}

fn read_state(path: &Path) -> Result<Option<State>, Error> {
    if !exists(path)? {
        refuse_sidecars(path)?;
        return Ok(None);
    }
    let conn = open_existing(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let with_swap: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name = 'rollback_state')",
        [],
        |row| row.get(0),
    )?;
    if with_swap {
        verify_tables(&conn, &["migration_state", "rollback_state"])?;
    } else {
        verify_tables(&conn, &["migration_state"])?;
    }
    integrity(&conn)?;
    let (backup_hash, phase): (String, i64) = conn.query_row(
        "SELECT backup_hash, verified FROM migration_state WHERE id = 1
         AND (SELECT count(*) FROM migration_state) = 1",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    if !valid_hash(&backup_hash) || !matches!(phase, 0 | 1) || (with_swap && phase != 1) {
        return Err(inconsistent_state());
    }
    Ok(Some(State {
        backup_hash,
        verified: phase == 1,
    }))
}

fn valid_hash(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|b| b.is_ascii_hexdigit())
}

fn open_backup(files: &Files<'_>, state: &State) -> Result<Connection, Error> {
    let backup = open_existing(&files.backup, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    if hash(&files.backup)? != state.backup_hash {
        return Err(inconsistent_state());
    }
    verify_format(&backup, VERSION)?;
    Ok(backup)
}

fn open_existing(path: &Path, flags: OpenFlags) -> Result<Connection, Error> {
    disk::regular_file(path)?;
    refuse_sidecars(path)?;
    open_sqlite(path, flags)
}

fn open_sqlite(path: &Path, flags: OpenFlags) -> Result<Connection, Error> {
    let conn = Connection::open_with_flags(path, flags)?;
    conn.busy_timeout(Duration::from_millis(750))?;
    if flags.contains(OpenFlags::SQLITE_OPEN_READ_WRITE) {
        conn.pragma_update(None, "synchronous", "EXTRA")?;
    }
    conn.pragma_update(None, "foreign_keys", true)?;
    let foreign_keys: bool = conn.pragma_query_value(None, "foreign_keys", |row| row.get(0))?;
    if !foreign_keys {
        return Err(inconsistent_state());
    }
    conn.pragma_update(None, "temp_store", "MEMORY")?;
    let journal: String = conn.pragma_query_value(None, "journal_mode", |row| row.get(0))?;
    if journal != "delete" {
        return Err(storage(
            "Objective recovery requires a closed rollback-journal database.",
        ));
    }
    Ok(conn)
}

fn recover_database(files: &Files<'_>, path: &Path) -> Result<(), Error> {
    replay_journal(path, || files.check_space())
}

fn replay_journal(
    path: &Path,
    authorize_write: impl FnOnce() -> Result<(), Error>,
) -> Result<(), Error> {
    disk::regular_file(path)?;
    refuse_wal(path)?;
    let journal = suffixed(path, "-journal")?;
    if !exists(&journal)? {
        return Ok(());
    }
    authorize_write()?;
    let cold = cold_journal(&journal)?;
    let conn = open_sqlite(path, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    // Reading the database lets SQLite replay a hot rollback journal itself.
    integrity(&conn)?;
    drop(conn);
    if cold && exists(&journal)? && cold_journal(&journal)? {
        fs::remove_file(&journal).map_err(io_error)?;
    }
    refuse_sidecars(path)
}

fn cold_journal(path: &Path) -> Result<bool, Error> {
    const MAGIC: [u8; 8] = [0xd9, 0xd5, 0x05, 0xf9, 0x20, 0xa1, 0x63, 0xd7];
    let len = disk::regular_file(path)?.len();
    if len == 0 {
        return Ok(true);
    }
    let mut header = [0; 8];
    File::open(path)
        .and_then(|mut file| file.read_exact(&mut header))
        .map_err(io_error)?;
    match header {
        [0, 0, 0, 0, 0, 0, 0, 0] => Ok(true),
        MAGIC => Ok(false),
        _ => Err(inconsistent_state()),
    }
}

fn refuse_wal(path: &Path) -> Result<(), Error> {
    for suffix in ["-wal", "-shm"] {
        if exists(&suffixed(path, suffix)?)? {
            return Err(storage(
                "Objective recovery found an unexpected SQLite WAL sidecar.",
            ));
        }
    }
    Ok(())
}

fn has_sidecars(path: &Path) -> Result<bool, Error> {
    for suffix in ["-journal", "-wal", "-shm"] {
        if exists(&suffixed(path, suffix)?)? {
            return Ok(true);
        }
    }
    Ok(false)
}

fn refuse_sidecars(path: &Path) -> Result<(), Error> {
    if has_sidecars(path)? {
        return Err(storage(
            "Objective recovery found an outstanding SQLite sidecar.",
        ));
    }
    Ok(())
}

fn exists(path: &Path) -> Result<bool, Error> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(io_error(error)),
    }
}

fn create_private(path: &Path) -> Result<File, Error> {
    refuse_sidecars(path)?;
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(path).map_err(io_error)
}

fn hash(path: &Path) -> Result<String, Error> {
    disk::regular_file(path)?;
    nexus_update::sha256_reader(File::open(path).map_err(io_error)?).map_err(io_error)
}

fn copy_stage(from: &Path, staging: &Path, expected: &str, version: i32) -> Result<(), Error> {
    verified_file(from, expected, version)?;
    reset_scratch(staging)?;
    let mut dest = create_private(staging)?;
    io::copy(&mut File::open(from).map_err(io_error)?, &mut dest).map_err(io_error)?;
    dest.sync_all().map_err(io_error)?;
    drop(dest);
    verified_file(staging, expected, version)
}

fn verified_file(path: &Path, expected: &str, version: i32) -> Result<(), Error> {
    let conn = open_existing(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    if hash(path)? != expected {
        return Err(inconsistent_state());
    }
    verify_format(&conn, version)
}

// Only unpublished, deterministically named scratch files are disposable.
// A failed first transaction can leave its own rollback journal behind.
fn reset_scratch(path: &Path) -> Result<(), Error> {
    refuse_wal(path)?;
    let journal = suffixed(path, "-journal")?;
    if exists(&journal)? {
        disk::regular_file(path)?;
        disk::regular_file(&journal)?;
        fs::remove_file(&journal).map_err(io_error)?;
    }
    if exists(path)? {
        disk::regular_file(path)?;
        fs::remove_file(path).map_err(io_error)?;
    }
    Ok(())
}

fn inconsistent_state() -> Error {
    storage("Objective recovery state is missing or inconsistent.")
}

fn io_error(error: io::Error) -> Error {
    Error::Storage(format!(
        "Objective recovery file operation failed ({:?}).",
        error.kind()
    ))
}

fn storage(message: &str) -> Error {
    Error::Storage(message.into())
}

#[cfg(test)]
mod tests;
