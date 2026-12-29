use super::{Command, Memory, Outcome};
use nexus_journal::Timestamp;
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use std::path::Path;
use std::time::Duration;

mod migration;
mod relational;
pub(super) use relational::MissionContext;

pub(super) const OBJECTIVE_DB: &str = "objectives.sqlite3";

const APP_ID: i32 = 0x50524F42; // PROB
const VERSION: i32 = 1;
const MAX_BYTES: usize = 1024 * 1024;
const MAX_SCOPES: i64 = 128;
const V1_SCHEMA: &str = "CREATE TABLE objective_memory (
                    fid TEXT NOT NULL,
                    source TEXT NOT NULL,
                    revision INTEGER NOT NULL CHECK(revision > 0),
                    data BLOB NOT NULL,
                    PRIMARY KEY(fid, source)
                ) STRICT, WITHOUT ROWID;";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Scope {
    pub fid: String,
    pub source: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Snapshot {
    pub revision: i64,
    pub memory: Memory,
}

#[derive(Debug)]
pub(super) enum Error {
    Storage(String),
    DamagedScope,
    Rejected(String),
}

impl Error {
    pub(super) fn message(self) -> String {
        match self {
            Self::Storage(message) | Self::Rejected(message) => message,
            Self::DamagedScope => "A saved objective scope failed validation.".into(),
        }
    }
}

pub(super) enum StorageAction {
    Migrate,
    Recover,
    Export,
    RollbackOriginal,
    RollbackLatest,
    InitializeV3,
    MigrateV3,
    RecoverV3,
    RollbackV3,
    RestoreV3,
    PrepareAlpha35,
    PrepareAlpha36,
}

pub(super) fn offline(profile: &Path, action: StorageAction) -> Result<&'static str, Error> {
    migration::offline(profile, action)
}

pub(super) const ROLLED_BACK: &str = "Objectives and notes are read-only after rollback. Use the preserved previous Praetorium executable to resume editing.";

pub(super) enum ProfileStore {
    New,
    Legacy(Store),
    Relational(relational::RelationalStore),
    RolledBack(Store),
}

impl ProfileStore {
    pub fn open(path: &Path) -> Result<Self, Error> {
        let selected = migration::startup(path).map_err(|error| {
            Error::Storage(format!(
                "{} Close Praetorium and follow the offline objective storage recovery procedure.",
                error.message(),
            ))
        })?;
        Ok(match selected {
            migration::Startup::New => Self::New,
            migration::Startup::Legacy(conn) => Self::Legacy(Store::legacy(conn)?),
            migration::Startup::Relational(conn) => {
                Self::Relational(relational::RelationalStore::open(conn)?)
            }
            migration::Startup::RolledBack(conn) => Self::RolledBack(Store(conn)),
        })
    }

    pub fn read_only(&self) -> bool {
        matches!(self, Self::RolledBack(_))
    }

    pub fn update<Guard>(
        &mut self,
        path: &Path,
        scope: &Scope,
        edit: Option<(i64, Command)>,
        at: Timestamp,
        mission_context: Option<MissionContext<'_>>,
        guard_commit: impl FnOnce() -> Result<Guard, Error>,
        observe: impl FnOnce(&mut Memory) -> Outcome<bool>,
    ) -> Result<Snapshot, Error> {
        let authorize_write = || migration::check_write_space(path);
        if matches!(self, Self::New) {
            authorize_write()?;
            *self = Self::Legacy(Store::initialize(path)?);
        }
        match self {
            Self::Legacy(store) => store.update_checked(scope, edit, at, observe, authorize_write, guard_commit),
            Self::Relational(store) => {
                store.update_with_missions(scope, edit, at, observe, authorize_write, mission_context, guard_commit)
            }
            Self::RolledBack(store) => {
                if edit.is_some() {
                    return Err(Error::Rejected(ROLLED_BACK.into()));
                }
                store.read_only(scope, observe)
            }
            Self::New => unreachable!("the store was initialized"),
        }
    }
}

impl From<rusqlite::Error> for Error {
    fn from(error: rusqlite::Error) -> Self {
        // SQL and row contents can include private data. Keep detailed values out of the UI and logs.
        let detail = error
            .sqlite_error_code()
            .map_or_else(|| "unexpected format".into(), |code| format!("{code:?}"));
        Self::Storage(format!("Objective storage is unavailable ({detail})."))
    }
}

fn legacy_row(
    conn: &Connection,
    scope: &Scope,
) -> rusqlite::Result<Option<(i64, Option<Vec<u8>>)>> {
    conn.query_row(
        "SELECT revision, CASE WHEN length(data) <= ?3 THEN data END FROM objective_memory WHERE fid = ?1 AND source = ?2",
        params![scope.fid, scope.source, MAX_BYTES as i64],
        |row| Ok((row.get(0)?, row.get(1)?)),
    ).optional()
}

fn decode_legacy(data: Option<&[u8]>) -> Option<Memory> {
    serde_json::from_slice::<Memory>(data?)
        .ok()
        .filter(|memory| memory.validate().is_ok())
}

fn encode_legacy(memory: &Memory) -> Result<Vec<u8>, Error> {
    let data = serde_json::to_vec(memory)
        .map_err(|_| Error::Rejected("Couldn't encode objective memory.".into()))?;
    if data.len() > MAX_BYTES {
        return Err(Error::Rejected(
            "Objective memory reached its storage limit.".into(),
        ));
    }
    Ok(data)
}

pub(super) struct Store(Connection);

impl Store {
    #[cfg(test)]
    pub fn open(path: &Path) -> Result<Self, Error> {
        if path.exists() {
            let conn = Connection::open(path)?;
            let id: i32 = conn.pragma_query_value(None, "application_id", |row| row.get(0))?;
            let version: i32 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
            if id != APP_ID || version != VERSION {
                return Err(Error::Storage(
                    "Objective storage uses an unsupported format.".into(),
                ));
            }
            return Self::legacy(conn);
        }
        Self::initialize(path)
    }

    fn initialize(path: &Path) -> Result<Self, Error> {
        Self::legacy(migration::initialize_legacy(path)?)
    }

    fn initialize_schema(conn: &mut Connection) -> Result<(), Error> {
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute_batch(V1_SCHEMA)?;
        tx.pragma_update(None, "application_id", APP_ID)?;
        tx.pragma_update(None, "user_version", VERSION)?;
        tx.commit()?;
        Ok(())
    }

    fn legacy(conn: Connection) -> Result<Self, Error> {
        conn.busy_timeout(Duration::from_millis(750))?;
        conn.pragma_update(None, "synchronous", "EXTRA")?;
        conn.pragma_update(None, "secure_delete", true)?;
        Ok(Self(conn))
    }

    fn read_only(
        &self,
        scope: &Scope,
        observe: impl FnOnce(&mut Memory) -> Outcome<bool>,
    ) -> Result<Snapshot, Error> {
        let mut snapshot = match legacy_row(&self.0, scope)? {
            Some((revision, data)) => Snapshot {
                revision,
                memory: decode_legacy(data.as_deref()).ok_or(Error::DamagedScope)?,
            },
            None => Snapshot::default(),
        };
        // Current-session observation still applies to the in-memory view.
        observe(&mut snapshot.memory).map_err(Error::Rejected)?;
        Ok(snapshot)
    }

    #[cfg(test)]
    pub fn update(
        &mut self,
        scope: &Scope,
        edit: Option<(i64, Command)>,
        at: Timestamp,
        observe: impl FnOnce(&mut Memory) -> Outcome<bool>,
    ) -> Result<Snapshot, Error> {
        self.update_checked(scope, edit, at, observe, || Ok(()), || Ok(()))
    }

    fn update_checked<Guard>(
        &mut self,
        scope: &Scope,
        edit: Option<(i64, Command)>,
        at: Timestamp,
        observe: impl FnOnce(&mut Memory) -> Outcome<bool>,
        authorize_write: impl FnOnce() -> Result<(), Error>,
        guard_commit: impl FnOnce() -> Result<Guard, Error>,
    ) -> Result<Snapshot, Error> {
        let tx = self
            .0
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let reset = matches!(edit, Some((_, Command::ResetScope)));
        let row = legacy_row(&tx, scope)?;
        let (revision, mut memory, damaged) = match row {
            Some((revision, data)) => match decode_legacy(data.as_deref()) {
                Some(memory) => (revision, memory, false),
                _ if reset => (revision, Memory::default(), true),
                _ => return Err(Error::DamagedScope),
            },
            None => (0, Memory::default(), false),
        };

        let edited = edit.is_some();
        if let Some((expected, command)) = edit {
            // -1 is only sent when a failed read surfaced a damaged row to the owner.
            if revision != expected && !(expected == -1 && damaged) {
                return Err(Error::Rejected(
                    "Objective memory changed. Reload and try again.".into(),
                ));
            }
            memory.apply(command, at).map_err(Error::Rejected)?;
        }
        let observed = observe(&mut memory).map_err(Error::Rejected)?;
        let revision = if edited || observed {
            authorize_write()?;
            let data = encode_legacy(&memory)?;
            if revision == 0 {
                let count: i64 =
                    tx.query_row("SELECT count(*) FROM objective_memory", [], |row| {
                        row.get(0)
                    })?;
                if count >= MAX_SCOPES {
                    return Err(Error::Rejected(
                        "Objective storage reached its commander/source limit.".into(),
                    ));
                }
            }
            let next = revision.checked_add(1).ok_or_else(|| {
                Error::Storage("Objective storage exhausted its revision counter.".into())
            })?;
            tx.execute(
                "INSERT INTO objective_memory (fid, source, revision, data) VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(fid, source) DO UPDATE SET revision = excluded.revision, data = excluded.data",
                params![scope.fid, scope.source, next, data],
            )?;
            next
        } else {
            revision
        };
        let _guard = guard_commit()?;
        tx.commit()?;
        Ok(Snapshot { revision, memory })
    }
}
