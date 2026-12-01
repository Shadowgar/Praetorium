use super::relational;
use super::{
    APP_ID, Error, MAX_SCOPES, Scope, Snapshot, V1_SCHEMA, VERSION, decode_legacy, encode_legacy,
    legacy_row,
};
use rusqlite::{Connection, OpenFlags, Transaction, TransactionBehavior, params};
use std::fs::{self, File, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Debug, PartialEq, Eq)]
pub(super) enum MigrationResult {
    Converted,
    VerifiedPending,
    AlreadyVerified,
}

struct Files<'a> {
    active: &'a Path,
    backup: PathBuf,
    state: PathBuf,
    export: PathBuf,
    _lock: File,
}

impl<'a> Files<'a> {
    fn lock(active: &'a Path) -> Result<Self, Error> {
        let parent = active
            .parent()
            .filter(|path| !path.as_os_str().is_empty())
            .ok_or_else(|| {
                storage("Objective recovery requires an explicit database directory.")
            })?;
        let lock = crate::lock_instance(parent)
            .ok_or_else(|| storage("Objective recovery requires exclusive profile ownership."))?;
        Ok(Self {
            active,
            backup: suffixed(active, ".core01-v1-backup")?,
            state: suffixed(active, ".core01-state")?,
            export: suffixed(active, ".core01-v1-export")?,
            _lock: lock,
        })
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

// The worker must be stopped. Paths come from disposable fixtures until recovery
// orchestration and the production capacity gate have been implemented and accepted.
pub(super) fn migrate(active: &Path) -> Result<MigrationResult, Error> {
    let files = Files::lock(active)?;
    let conn = open_existing(active, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let version = db_version(&conn)?;
    verify_format(&conn, version)?;
    drop(conn);

    let state = read_state(&files.state)?;
    if version == relational::VERSION {
        let state = state.ok_or_else(inconsistent_state)?;
        if state.verified {
            open_backup(&files, &state)?;
            return Ok(MigrationResult::AlreadyVerified);
        }
        verify_and_mark(&files, &state)?;
        return Ok(MigrationResult::VerifiedPending);
    }

    let state = match state {
        Some(state) if !state.verified => {
            open_backup(&files, &state)?;
            if hash(active)? != state.backup_hash {
                return Err(inconsistent_state());
            }
            state
        }
        Some(_) => return Err(inconsistent_state()),
        None if exists(&files.backup)? => return Err(inconsistent_state()),
        None => prepare_backup(&files)?,
    };

    convert(active)?;
    verify_and_mark(&files, &state)?;
    Ok(MigrationResult::Converted)
}

fn prepare_backup(files: &Files<'_>) -> Result<State, Error> {
    let source = open_existing(files.active, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    for scope in scopes(&source, VERSION)? {
        read_v1(&source, &scope)?;
    }
    drop(source);
    let mut backup = create_private(&files.backup)?;
    io::copy(
        &mut File::open(files.active).map_err(io_error)?,
        &mut backup,
    )
    .map_err(io_error)?;
    backup.sync_all().map_err(io_error)?;
    drop(backup);
    sync_parent(&files.backup)?;
    let state = State {
        backup_hash: hash(files.active)?,
        verified: false,
    };
    open_backup(files, &state)?;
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
    Ok(())
}

// Stages a verified legacy database beside the source. The caller must keep both
// binaries stopped. A failed export is left in place for diagnosis.
pub(super) fn reverse_export(active: &Path) -> Result<PathBuf, Error> {
    let files = Files::lock(active)?;
    let state = read_state(&files.state)?
        .filter(|state| state.verified)
        .ok_or_else(inconsistent_state)?;
    open_backup(&files, &state)?;
    let mut source = open_existing(active, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let snapshot = source.transaction()?;
    verify_format(&snapshot, relational::VERSION)?;
    drop(create_private(&files.export)?);
    let mut dest = open_existing(&files.export, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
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
    sync_parent(&files.export)?;
    let reopened = open_existing(&files.export, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    verify_format(&reopened, VERSION)?;
    verify_equivalence(&reopened, &snapshot)?;
    snapshot.commit()?;
    Ok(files.export)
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
    if id != APP_ID || !matches!(version, VERSION | relational::VERSION) {
        return Err(storage("Objective storage has an unsupported format."));
    }
    Ok(version)
}

fn verify_format(conn: &Connection, version: i32) -> Result<(), Error> {
    if db_version(conn)? != version {
        return Err(inconsistent_state());
    }
    let tables: &[&str] = if version == VERSION {
        &["objective_memory"]
    } else {
        &[
            "draft_step",
            "memory_record",
            "memory_scope",
            "objective_history",
        ]
    };
    verify_tables(conn, tables)?;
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
    if version == relational::VERSION {
        verify_links(conn)?;
    }
    Ok(())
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
    drop(create_private(path)?);
    let mut conn = open_existing(path, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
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
    sync_parent(path)
}

fn read_state(path: &Path) -> Result<Option<State>, Error> {
    if !exists(path)? {
        refuse_sidecars(path)?;
        return Ok(None);
    }
    let conn = open_existing(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    verify_tables(&conn, &["migration_state"])?;
    integrity(&conn)?;
    let (backup_hash, phase): (String, i64) = conn.query_row(
        "SELECT backup_hash, verified FROM migration_state WHERE id = 1
         AND (SELECT count(*) FROM migration_state) = 1",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    if backup_hash.len() != 64
        || !backup_hash.bytes().all(|b| b.is_ascii_hexdigit())
        || !matches!(phase, 0 | 1)
    {
        return Err(inconsistent_state());
    }
    Ok(Some(State {
        backup_hash,
        verified: phase == 1,
    }))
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
    if !fs::symlink_metadata(path).map_err(io_error)?.is_file() {
        return Err(storage(
            "Objective recovery requires a regular database file.",
        ));
    }
    refuse_sidecars(path)?;
    let conn = Connection::open_with_flags(path, flags)?;
    conn.busy_timeout(Duration::from_millis(750))?;
    conn.pragma_update(None, "foreign_keys", true)?;
    let journal: String = conn.pragma_query_value(None, "journal_mode", |row| row.get(0))?;
    if journal != "delete" {
        return Err(storage(
            "Objective recovery requires a closed rollback-journal database.",
        ));
    }
    Ok(conn)
}

fn refuse_sidecars(path: &Path) -> Result<(), Error> {
    for suffix in ["-journal", "-wal", "-shm"] {
        if exists(&suffixed(path, suffix)?)? {
            return Err(storage(
                "Objective recovery found an outstanding SQLite sidecar.",
            ));
        }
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
    nexus_update::sha256_reader(File::open(path).map_err(io_error)?).map_err(io_error)
}

fn sync_parent(_path: &Path) -> Result<(), Error> {
    #[cfg(unix)]
    {
        let parent = _path.parent().ok_or_else(inconsistent_state)?;
        File::open(parent)
            .and_then(|dir| dir.sync_all())
            .map_err(io_error)?;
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
