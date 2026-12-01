use super::{Command, Memory, Outcome};
use nexus_journal::Timestamp;
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use std::path::Path;
use std::time::Duration;

// CORE-01A supplies the typed store without wiring it to the production worker.
#[cfg_attr(not(test), allow(dead_code))]
mod relational;
// CORE-01 recovery is exercised by disposable fixtures and has no startup entry point.
#[cfg_attr(not(test), allow(dead_code))]
mod migration;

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
    pub fn open(path: &Path) -> Result<Self, Error> {
        // The application holds its normal profile-wide instance lock.
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            let mut create = std::fs::OpenOptions::new();
            match create.write(true).create_new(true).mode(0o600).open(path) {
                Ok(_) => {}
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(_) => {
                    return Err(Error::Storage(
                        "Couldn't create private objective storage.".into(),
                    ));
                }
            }
        }
        let mut conn = Connection::open(path)?;
        conn.busy_timeout(Duration::from_millis(750))?;
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let id: i32 = tx.pragma_query_value(None, "application_id", |row| row.get(0))?;
        let version: i32 = tx.pragma_query_value(None, "user_version", |row| row.get(0))?;
        if id == 0 && version == 0 {
            let tables: i64 =
                tx.query_row("SELECT count(*) FROM sqlite_schema", [], |row| row.get(0))?;
            if tables != 0 {
                return Err(Error::Storage(
                    "Objective storage has an unknown format. The file was preserved.".into(),
                ));
            }
            tx.execute_batch(V1_SCHEMA)?;
            tx.pragma_update(None, "application_id", APP_ID)?;
            tx.pragma_update(None, "user_version", VERSION)?;
        } else if id != APP_ID || version != VERSION {
            return Err(Error::Storage(
                "Objective storage uses an unsupported format. The file was preserved.".into(),
            ));
        }
        tx.commit()?;
        // SQLite's rollback journal recovers interrupted transactions. Delete overwritten payloads from freed pages.
        conn.pragma_update(None, "synchronous", "EXTRA")?;
        conn.pragma_update(None, "secure_delete", true)?;
        Ok(Self(conn))
    }

    pub fn update(
        &mut self,
        scope: &Scope,
        edit: Option<(i64, Command)>,
        at: Timestamp,
        observe: impl FnOnce(&mut Memory) -> Outcome<bool>,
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
        tx.commit()?;
        Ok(Snapshot { revision, memory })
    }
}
