use super::{APP_ID, Error, MAX_SCOPES, Scope, Snapshot, encode_legacy};
use crate::objectives::{
    Author, Command, Criterion, Draft, EvidenceKind, HistoryEntry, HistoryKind, Id, MAX_HISTORY,
    MAX_NOTES, MAX_OBJECTIVES, MAX_PROPOSALS, MAX_STEPS, Memory, Note, NoteKind, Objective,
    Outcome, Progress, ProposalDecision, Status, Step,
};
use nexus_journal::Timestamp;
use rusqlite::types::{FromSql, FromSqlError, FromSqlResult, ToSqlOutput, ValueRef};
use rusqlite::{
    Connection, OptionalExtension, Row, ToSql, Transaction, TransactionBehavior, params,
};
use std::time::Duration;

pub(super) const PENDING_SCHEMA: &str = "CREATE TABLE pending_plan (
    scope_id INTEGER PRIMARY KEY REFERENCES memory_scope(scope_id) ON DELETE CASCADE,
    data BLOB NOT NULL CHECK(length(data) <= 131072)
) STRICT";

pub(super) fn has_pending_table(conn: &Connection) -> rusqlite::Result<bool> {
    conn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='pending_plan')", [], |row| row.get(0))
}

pub(super) const VERSION: i32 = 2;
pub(super) const MISSION_VERSION: i32 = 3;
pub(super) const MISSION_SCHEMA: &str = include_str!("mission.sql");

// Call outside a transaction, on a connection that the caller exclusively owns.
pub(in crate::objectives) fn configure(conn: &Connection) -> Result<(), Error> {
    conn.busy_timeout(Duration::from_millis(750))?;
    conn.pragma_update(None, "foreign_keys", true)?;
    verify_foreign_keys(conn)?;
    let journal: String = conn.query_row("PRAGMA journal_mode = DELETE", [], |row| row.get(0))?;
    if journal != "delete" {
        return Err(Error::Storage(
            "Objective storage requires rollback journaling.".into(),
        ));
    }
    conn.pragma_update(None, "synchronous", "EXTRA")?;
    conn.pragma_update(None, "secure_delete", true)?;
    conn.pragma_update(None, "temp_store", "MEMORY")?;
    Ok(())
}

fn verify_foreign_keys(conn: &Connection) -> Result<(), Error> {
    let enabled: bool = conn.pragma_query_value(None, "foreign_keys", |row| row.get(0))?;
    if !enabled {
        return Err(Error::Storage(
            "Objective storage requires foreign keys.".into(),
        ));
    }
    Ok(())
}

// The migration sets the format marker after verifying the typed projection.
pub(in crate::objectives) fn create_schema(tx: &Transaction<'_>) -> Result<(), Error> {
    verify_foreign_keys(tx)?;
    tx.execute_batch(include_str!("relational.sql"))?;
    Ok(())
}

pub(in crate::objectives) struct RelationalStore(Connection, i32);

impl RelationalStore {
    pub fn open(conn: Connection) -> Result<Self, Error> {
        let id: i32 = conn.pragma_query_value(None, "application_id", |row| row.get(0))?;
        let version: i32 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
        if id != APP_ID || !matches!(version, VERSION | MISSION_VERSION) {
            return Err(Error::Storage(
                "Objective storage uses an unsupported format. The file was preserved.".into(),
            ));
        }
        configure(&conn)?;
        Ok(Self(conn, version))
    }

    #[cfg(test)]
    pub fn update(
        &mut self,
        scope: &Scope,
        edit: Option<(i64, Command)>,
        at: Timestamp,
        observe: impl FnOnce(&mut Memory) -> Outcome<bool>,
    ) -> Result<Snapshot, Error> {
        self.update_with_missions(scope, edit, at, observe, || Ok(()), None, || Ok(()))
    }

    #[cfg(test)]
    pub(super) fn update_checked(
        &mut self,
        scope: &Scope,
        edit: Option<(i64, Command)>,
        at: Timestamp,
        observe: impl FnOnce(&mut Memory) -> Outcome<bool>,
        authorize_write: impl FnOnce() -> Result<(), Error>,
    ) -> Result<Snapshot, Error> {
        self.update_with_missions(scope, edit, at, observe, authorize_write, None, || Ok(()))
    }

    pub(super) fn update_with_missions<Guard>(
        &mut self,
        scope: &Scope,
        edit: Option<(i64, Command)>,
        at: Timestamp,
        observe: impl FnOnce(&mut Memory) -> Outcome<bool>,
        authorize_write: impl FnOnce() -> Result<(), Error>,
        mut mission_context: Option<MissionContext<'_>>,
        guard_commit: impl FnOnce() -> Result<Guard, Error>,
    ) -> Result<Snapshot, Error> {
        let tx = self
            .0
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let header = read_header(&tx, scope)?;
        let revision = header.as_ref().map_or(0, |header| header.revision);
        let reset = matches!(edit, Some((_, Command::ResetScope)));
        let mission_storage = self.1 == MISSION_VERSION;
        let loaded = header
            .map(|header| {
                let memory = project(&tx, header)?;
                let plans = if mission_storage {
                    missions::read(&tx, header.scope_id, revision, &memory)?
                } else {
                    Vec::new()
                };
                Ok((memory, plans))
            })
            .transpose();
        let (mut memory, previous, damaged) = match loaded {
            Ok(loaded) => {
                let (memory, plans) = loaded.unwrap_or_default();
                (memory, plans, false)
            }
            Err(Error::DamagedScope) if reset => (
                Memory {
                    last_id: header.ok_or(Error::DamagedScope)?.last_id,
                    ..Memory::default()
                },
                Vec::new(),
                true,
            ),
            Err(error) => return Err(error),
        };
        let edited = edit.is_some();
        let edited_memory = edit.as_ref().is_some_and(|(_, command)| {
            !matches!(command, Command::AcceptMission(..) | Command::ReplaceMission(..) | Command::AbandonMission(_))
        });
        memory.missions = previous.clone();
        if let Some((expected, command)) = edit {
            let authorized_revision = if expected == -1 {
                reset && damaged
            } else {
                revision == expected
            };
            if !authorized_revision {
                return Err(Error::Rejected(
                    "Objective memory changed. Reload and try again.".into(),
                ));
            }
            // Both mutations share this revision check, journal boundary and transaction.
            // A stale choice or a missing boundary must leave the old objective intact.
            let mut acceptance_revision = revision;
            let command = match command {
                Command::ApproveIncomeTrip { draft, choice } if mission_storage => {
                    if memory.active.is_some_and(|id| memory.has_current_mission(id))
                        || !choice.matches_income_draft(&draft) {
                        return Err(Error::Rejected("Review the current mission and income conditions again.".into()));
                    }
                    if let Some(plan) = &memory.pending_plan {
                        if plan.trip.as_ref() != Some(&choice) || plan.offer.draft != draft {
                            return Err(Error::Rejected("Pending mission changed. Review it again.".into()));
                        }
                        memory.pending_plan = None;
                    }
                    memory.apply(Command::CreateActive(draft), at).map_err(Error::Rejected)?;
                    // A newly created objective first exists in the committed revision.
                    acceptance_revision = revision.checked_add(1).ok_or(Error::DamagedScope)?;
                    Command::AcceptMission(memory.active.ok_or(Error::DamagedScope)?, choice)
                }
                other => other,
            };
            match command {
                Command::AcceptMission(id, choice) if mission_storage => {
                    let context = mission_context.as_ref().ok_or_else(missions::no_boundary)?;
                    let activation = context.boundary(scope)?;
                    let mut accepted = crate::objectives::mission::Accepted::new(&memory, id, acceptance_revision, choice, activation)
                        .map_err(Error::Rejected)?;
                    accepted.outcome = Some(context.outcome(scope, &accepted, at));
                    memory.missions.push(accepted);
                }
                Command::ReplaceMission(id, previous_id, choice) if mission_storage => {
                    let context = mission_context.as_ref().ok_or_else(missions::no_boundary)?;
                    missions::replace(&mut memory, id, previous_id, revision, choice, scope, context, at)?;
                }
                Command::AbandonMission(id) if mission_storage => {
                    let current = memory.missions.iter().find(|plan| plan.objective == id && !plan.state.terminal())
                        .ok_or_else(|| Error::Rejected("No current mission to abandon.".into()))?;
                    let plan_id = current.id;
                    missions::advance(&mut memory, scope, at, mission_context.as_mut())?;
                    if let Some(plan) = memory.missions.iter_mut().find(|plan| {
                        plan.objective == id && plan.id == plan_id && !plan.state.terminal()
                    }) {
                        plan.state = crate::objectives::mission::Lifecycle::Abandoned;
                        if let Some(track) = &mut plan.outcome {
                            track.close(at, false);
                            if plan.paused_at.is_some() {
                                track.interrupt();
                            }
                        }
                    }
                }
                command => memory.apply(command, at).map_err(Error::Rejected)?,
            }
        }
        memory.mission_storage = mission_storage;
        let observed = observe(&mut memory).map_err(Error::Rejected)?;
        if mission_storage {
            missions::advance(&mut memory, scope, at, mission_context.as_mut())?;
        }
        let mut snapshot = Snapshot { revision, memory };
        if edited || observed || snapshot.memory.missions != previous {
            authorize_write()?;
            snapshot.revision = revision.checked_add(1).ok_or_else(|| {
                Error::Storage("Objective storage exhausted its revision counter.".into())
            })?;
            if mission_storage && let Some(header) = header {
                missions::remove_deleted(&tx, header.scope_id, reset, &previous, &snapshot.memory)?;
            }
            if !edited_memory && !observed && let Some(header) = header {
                tx.execute(
                    "UPDATE memory_scope SET revision = ?1 WHERE scope_id = ?2",
                    params![snapshot.revision, header.scope_id],
                )?;
            } else {
                write_scope(&tx, scope, &snapshot)?;
            }
            if mission_storage {
                let header = read_header(&tx, scope)?.ok_or(Error::DamagedScope)?;
                missions::write(&tx, header.scope_id, &previous, &mut snapshot)?;
            }
        }
        let _guard = guard_commit()?;
        tx.commit()?;
        Ok(snapshot)
    }
}

#[derive(Clone, Copy)]
struct ScopeHeader {
    scope_id: i64,
    revision: i64,
    last_id: Id,
    active: Option<Id>,
}

fn read_header(tx: &Transaction<'_>, scope: &Scope) -> Result<Option<ScopeHeader>, Error> {
    Ok(tx.query_row(
        "SELECT scope_id, revision, last_id, active_id FROM memory_scope WHERE fid = ?1 AND source = ?2",
        params![scope.fid, scope.source],
        |row| Ok(ScopeHeader {
            scope_id: row.get(0)?,
            revision: row.get(1)?,
            last_id: row.get::<_, Unsigned>(2)?.0,
            active: row.get::<_, Option<Unsigned>>(3)?.map(|id| id.0),
        }),
    ).optional()?)
}

// Transaction-level mapping shared with future bulk conversion and equivalence checks.
pub(in crate::objectives) fn read_scope(
    tx: &Transaction<'_>,
    scope: &Scope,
) -> Result<Snapshot, Error> {
    match read_header(tx, scope)? {
        Some(header) => Ok(Snapshot {
            revision: header.revision,
            memory: project(tx, header)?,
        }),
        None => Ok(Snapshot::default()),
    }
}

pub(super) fn project_legacy_trades(tx: &Transaction<'_>, scope: &Scope) -> Result<(), Error> {
    let Some(header) = read_header(tx, scope)? else {
        return Ok(());
    };
    let mut saved = read_scope(tx, scope)?;
    let previous = missions::read(tx, header.scope_id, header.revision, &saved.memory)?;
    saved.memory.missions = previous.clone();
    for plan in &mut saved.memory.missions {
        plan.project_trade().ok_or(Error::DamagedScope)?;
    }
    if previous != saved.memory.missions {
        missions::write(tx, header.scope_id, &previous, &mut saved)?;
        if missions::read(tx, header.scope_id, header.revision, &saved.memory)?
            != saved.memory.missions
        {
            return Err(Error::DamagedScope);
        }
    }
    Ok(())
}

pub(super) fn verify_missions(tx: &Transaction<'_>, scope: &Scope) -> Result<(), Error> {
    if let Some(header) = read_header(tx, scope)? {
        missions::read(tx, header.scope_id, header.revision, &project(tx, header)?)?;
    }
    Ok(())
}

fn project(tx: &Transaction<'_>, header: ScopeHeader) -> Result<Memory, Error> {
    let scope_id = header.scope_id;
    let mut memory = Memory {
        last_id: header.last_id,
        active: header.active,
        ..Memory::default()
    };
    if has_pending_table(tx)? {
        let data: Option<Vec<u8>> = tx.query_row(
            "SELECT data FROM pending_plan WHERE scope_id=?1", [scope_id], |row| row.get(0)
        ).optional()?;
        if let Some(data) = data {
            memory.pending_plan = Some(serde_json::from_slice(&data).map_err(|_| Error::DamagedScope)?);
        }
    }
    let mut records = tx.prepare(
        "SELECT r.*,
            EXISTS(SELECT 1 FROM draft_step s WHERE s.scope_id = r.scope_id AND s.record_id = r.id) AS has_steps,
            EXISTS(SELECT 1 FROM objective_history h WHERE h.scope_id = r.scope_id AND h.objective_id = r.id) AS has_history
         FROM memory_record r WHERE scope_id = ?1 ORDER BY kind, position",
    )?;
    let mut rows = records.query([scope_id])?;
    while let Some(row) = rows.next()? {
        let id: Unsigned = row.get("id")?;
        let kind = row
            .get_ref("kind")?
            .as_str()
            .map_err(|_| Error::DamagedScope)?;
        if (kind != "objective" && row.get::<_, bool>("has_history")?)
            || (kind == "note" && row.get::<_, bool>("has_steps")?)
        {
            return Err(Error::DamagedScope);
        }
        match kind {
            "objective" => {
                check_position(row, memory.objectives.len(), MAX_OBJECTIVES)?;
                memory.objectives.push(Objective {
                    id: id.0,
                    draft: read_draft(tx, row, scope_id, id)?,
                    author: row.get::<_, Tagged<Author>>("author")?.0,
                    status: row.get::<_, Tagged<Status>>("status")?.0,
                    progress: read_progress(row)?,
                    history: read_history(tx, scope_id, id)?,
                });
            }
            "note" => {
                check_position(row, memory.notes.len(), MAX_NOTES)?;
                memory.notes.push(Note {
                    id: id.0,
                    kind: row.get::<_, Tagged<NoteKind>>("note_kind")?.0,
                    text: row.get("note_text")?,
                    share_with_ask: row.get("share_with_ask")?,
                });
            }
            "proposal" => {
                check_position(row, memory.proposals.len(), MAX_PROPOSALS)?;
                memory.proposals.push(ProposalDecision {
                    id: id.0,
                    draft: read_draft(tx, row, scope_id, id)?,
                    at: Timestamp(row.get("at")?),
                    accepted_objective: row
                        .get::<_, Option<Unsigned>>("accepted_objective_id")?
                        .map(|id| id.0),
                });
            }
            _ => return Err(Error::DamagedScope),
        }
    }
    validate_memory(&memory).map_err(|_| Error::DamagedScope)?;
    Ok(memory)
}

fn check_position(row: &Row<'_>, len: usize, max: usize) -> Result<(), Error> {
    if len >= max || row.get::<_, i64>("position")? != len as i64 {
        return Err(Error::DamagedScope);
    }
    Ok(())
}

fn read_draft(
    tx: &Transaction<'_>,
    row: &Row<'_>,
    scope_id: i64,
    id: Unsigned,
) -> Result<Draft, Error> {
    let mut statement = tx.prepare_cached(
        "SELECT position, text, milestone, done FROM draft_step
         WHERE scope_id = ?1 AND record_id = ?2 ORDER BY position",
    )?;
    let mut rows = statement.query(params![scope_id, id])?;
    let mut steps = Vec::new();
    while let Some(step) = rows.next()? {
        check_position(step, steps.len(), MAX_STEPS)?;
        steps.push(Step {
            text: step.get("text")?,
            milestone: step.get("milestone")?,
            done: step.get("done")?,
        });
    }
    let criterion = match row
        .get_ref("criterion")?
        .as_str()
        .map_err(|_| Error::DamagedScope)?
    {
        "destination" => Criterion::Destination(row.get("target_system")?),
        tag => {
            let target = row.get::<_, Unsigned>("target_number")?.0;
            match tag {
                "credit_balance" => Criterion::CreditBalance(target),
                "scanned_systems" => Criterion::ScannedSystems(target),
                "exobiology_earnings" => Criterion::ExobiologyEarnings(target),
                "manual" => Criterion::Manual(target),
                _ => return Err(Error::DamagedScope),
            }
        }
    };
    let raw:String=row.get("constraints")?;
    let (constraints,fitting)=if let Some(data)=raw.strip_prefix(crate::refit::PREFIX) {
        let (label,order):(String,crate::refit::Order)=serde_json::from_str(data).map_err(|_|Error::DamagedScope)?;
        (label,Some(order))
    } else {(raw,None)};
    Ok(Draft {
        fitting,
        title: row.get("title")?,
        description: row.get("description")?,
        constraints,
        criterion,
        steps,
    }.from_storage())
}

fn read_history(
    tx: &Transaction<'_>,
    scope_id: i64,
    id: Unsigned,
) -> Result<Vec<HistoryEntry>, Error> {
    let mut statement = tx.prepare_cached(
        "SELECT * FROM objective_history WHERE scope_id = ?1 AND objective_id = ?2 ORDER BY position",
    )?;
    let mut rows = statement.query(params![scope_id, id])?;
    let mut history = Vec::new();
    while let Some(row) = rows.next()? {
        check_position(row, history.len(), MAX_HISTORY)?;
        let change = match row
            .get_ref("change_kind")?
            .as_str()
            .map_err(|_| Error::DamagedScope)?
        {
            "created" => HistoryKind::Created,
            "edited" => HistoryKind::Edited,
            "selected" => HistoryKind::Selected,
            "status" => HistoryKind::Status(row.get::<_, Tagged<Status>>("status")?.0),
            "progress" => HistoryKind::Progress(read_progress(row)?.ok_or(Error::DamagedScope)?),
            _ => return Err(Error::DamagedScope),
        };
        history.push(HistoryEntry {
            at: Timestamp(row.get("at")?),
            change,
        });
    }
    Ok(history)
}

fn read_progress(row: &Row<'_>) -> Result<Option<Progress>, rusqlite::Error> {
    let Some(Unsigned(confirmed)) = row.get("confirmed")? else {
        return Ok(None);
    };
    Ok(Some(Progress {
        confirmed,
        estimate: row
            .get::<_, Option<Unsigned>>("estimate")?
            .map(|value| value.0),
        source: row.get::<_, Tagged<EvidenceKind>>("progress_source")?.0,
        observed_at: row.get::<_, Option<i64>>("observed_at")?.map(Timestamp),
    }))
}

fn validate_memory(memory: &Memory) -> Result<(), Error> {
    memory.validate().map_err(Error::Rejected)?;
    encode_legacy(memory)?;
    Ok(())
}

pub(in crate::objectives) fn write_scope(
    tx: &Transaction<'_>,
    scope: &Scope,
    snapshot: &Snapshot,
) -> Result<(), Error> {
    verify_foreign_keys(tx)?;
    let memory = &snapshot.memory;
    validate_memory(memory)?;
    let exists: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM memory_scope WHERE fid = ?1 AND source = ?2)",
        params![scope.fid, scope.source],
        |row| row.get(0),
    )?;
    if !exists {
        let count: i64 = tx.query_row("SELECT count(*) FROM memory_scope", [], |row| row.get(0))?;
        if count >= MAX_SCOPES {
            return Err(Error::Rejected(
                "Objective storage reached its commander/source limit.".into(),
            ));
        }
    }
    let scope_id: i64 = tx.query_row(
        "INSERT INTO memory_scope (fid, source, revision, last_id, active_id)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(fid, source) DO UPDATE SET revision = excluded.revision,
            last_id = excluded.last_id, active_id = excluded.active_id
         RETURNING scope_id",
        params![
            scope.fid,
            scope.source,
            snapshot.revision,
            Unsigned(memory.last_id),
            memory.active.map(Unsigned)
        ],
        |row| row.get(0),
    )?;
    // Replace this bounded projection atomically. Deferred links survive replacement
    // of their targets within the transaction. Child rows cascade on removal.
    if let Some(plan) = &memory.pending_plan {
        if !has_pending_table(tx)? {
            tx.execute_batch(PENDING_SCHEMA)?;
        }
        let data = serde_json::to_vec(plan).map_err(|_| Error::DamagedScope)?;
        tx.execute("INSERT INTO pending_plan(scope_id,data) VALUES (?1,?2)
                    ON CONFLICT(scope_id) DO UPDATE SET data=excluded.data", params![scope_id, data])?;
    } else if has_pending_table(tx)? {
        tx.execute("DELETE FROM pending_plan WHERE scope_id=?1", [scope_id])?;
    }
    tx.execute("DELETE FROM memory_record WHERE scope_id = ?1", [scope_id])?;
    for (position, objective) in memory.objectives.iter().enumerate() {
        let id = Unsigned(objective.id);
        write_draft(
            tx,
            scope_id,
            id,
            position,
            &objective.draft,
            DraftOwner::Objective(objective),
        )?;
        write_history(tx, scope_id, id, &objective.history)?;
    }
    for (position, note) in memory.notes.iter().enumerate() {
        tx.prepare_cached(
            "INSERT INTO memory_record (scope_id, id, kind, position, note_kind, note_text, share_with_ask)
             VALUES (?1, ?2, 'note', ?3, ?4, ?5, ?6)",
        )?.execute(params![scope_id, Unsigned(note.id), position as i64, Tagged(note.kind), note.text, note.share_with_ask])?;
    }
    for (position, proposal) in memory.proposals.iter().enumerate() {
        write_draft(
            tx,
            scope_id,
            Unsigned(proposal.id),
            position,
            &proposal.draft,
            DraftOwner::Proposal(proposal),
        )?;
    }
    Ok(())
}

enum DraftOwner<'a> {
    Objective(&'a Objective),
    Proposal(&'a ProposalDecision),
}

fn write_draft(
    tx: &Transaction<'_>,
    scope_id: i64,
    id: Unsigned,
    position: usize,
    draft: &Draft,
    owner: DraftOwner<'_>,
) -> Result<(), rusqlite::Error> {
    // Save the typed contract together with the human-facing conditions and
    // progress in the same scope transaction. Legacy untagged rows stay intact.
    let conditions=if let Some(order)=&draft.fitting {
        Some(format!("{}{}",crate::refit::PREFIX,serde_json::to_string(&(&draft.constraints,order))
            .map_err(|e|rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?))
    } else {None};
    let compatible = draft.compatibility_form();
    let draft = compatible.as_ref();
    let (criterion, target_number, target_system) = match &draft.criterion {
        Criterion::CreditBalance(value) => ("credit_balance", Some(Unsigned(*value)), None),
        Criterion::ScannedSystems(value) => ("scanned_systems", Some(Unsigned(*value)), None),
        Criterion::ExobiologyEarnings(value) => {
            ("exobiology_earnings", Some(Unsigned(*value)), None)
        }
        Criterion::Manual(value) => ("manual", Some(Unsigned(*value)), None),
        Criterion::OngoingIncome => unreachable!("ongoing income uses the compatible manual representation"),
        Criterion::Destination(system) => ("destination", None, Some(system.as_str())),
    };
    let (kind, author, status, progress, at, accepted) = match owner {
        DraftOwner::Objective(objective) => (
            "objective",
            Some(Tagged(objective.author)),
            Some(Tagged(objective.status)),
            ProgressColumns::from(objective.progress.as_ref()),
            None,
            None,
        ),
        DraftOwner::Proposal(proposal) => (
            "proposal",
            None,
            None,
            ProgressColumns::default(),
            Some(proposal.at.0),
            proposal.accepted_objective.map(Unsigned),
        ),
    };
    tx.prepare_cached(
        "INSERT INTO memory_record (
            scope_id, id, kind, position, title, description, constraints, criterion, target_number, target_system,
            author, status, confirmed, estimate, progress_source, observed_at, at, accepted_objective_id
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18)",
    )?.execute(params![
        scope_id, id, kind, position as i64, draft.title, draft.description, conditions.as_ref().unwrap_or(&draft.constraints), criterion,
        target_number, target_system, author, status, progress.confirmed, progress.estimate,
        progress.source, progress.observed_at, at, accepted,
    ])?;
    let mut steps = tx.prepare_cached(
        "INSERT INTO draft_step (scope_id, record_id, position, text, milestone, done)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
    )?;
    for (position, step) in draft.steps.iter().enumerate() {
        steps.execute(params![
            scope_id,
            id,
            position as i64,
            step.text,
            step.milestone,
            step.done
        ])?;
    }
    Ok(())
}

fn write_history(
    tx: &Transaction<'_>,
    scope_id: i64,
    id: Unsigned,
    history: &[HistoryEntry],
) -> Result<(), rusqlite::Error> {
    let mut statement = tx.prepare_cached(
        "INSERT INTO objective_history (
            scope_id, objective_id, position, at, change_kind, status, confirmed, estimate, progress_source, observed_at
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
    )?;
    for (position, entry) in history.iter().enumerate() {
        let (change, status, progress) = match &entry.change {
            HistoryKind::Created => ("created", None, None),
            HistoryKind::Edited => ("edited", None, None),
            HistoryKind::Selected => ("selected", None, None),
            HistoryKind::Status(status) => ("status", Some(Tagged(*status)), None),
            HistoryKind::Progress(progress) => ("progress", None, Some(progress)),
        };
        let progress = ProgressColumns::from(progress);
        statement.execute(params![
            scope_id,
            id,
            position as i64,
            entry.at.0,
            change,
            status,
            progress.confirmed,
            progress.estimate,
            progress.source,
            progress.observed_at,
        ])?;
    }
    Ok(())
}

#[derive(Default)]
struct ProgressColumns {
    confirmed: Option<Unsigned>,
    estimate: Option<Unsigned>,
    source: Option<Tagged<EvidenceKind>>,
    observed_at: Option<i64>,
}

impl From<Option<&Progress>> for ProgressColumns {
    fn from(progress: Option<&Progress>) -> Self {
        progress.map_or_else(Self::default, |progress| Self {
            confirmed: Some(Unsigned(progress.confirmed)),
            estimate: progress.estimate.map(Unsigned),
            source: Some(Tagged(progress.source)),
            observed_at: progress.observed_at.map(|at| at.0),
        })
    }
}

#[derive(Clone, Copy)]
struct Unsigned(u64);

impl ToSql for Unsigned {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(self.0.to_be_bytes().to_vec().into())
    }
}

impl FromSql for Unsigned {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        let bytes = value
            .as_blob()?
            .try_into()
            .map_err(|_| FromSqlError::InvalidType)?;
        Ok(Self(u64::from_be_bytes(bytes)))
    }
}

struct Tagged<T>(T);

macro_rules! text_tags {
    ($kind:ident { $($variant:ident => $tag:literal),+ $(,)? }) => {
        impl ToSql for Tagged<$kind> {
            fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
                let tag = match self.0 {
                    $($kind::$variant => $tag),+
                };
                Ok(tag.into())
            }
        }

        impl FromSql for Tagged<$kind> {
            fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
                match value.as_str()? {
                    $($tag => Ok(Self($kind::$variant)),)+
                    _ => Err(FromSqlError::InvalidType),
                }
            }
        }
    };
}

text_tags!(Author { Commander => "commander", Model => "model" });
text_tags!(Status { Running => "running", Paused => "paused", Completed => "completed" });
text_tags!(NoteKind { Preference => "preference", Decision => "decision" });
text_tags!(EvidenceKind {
    CommanderReport => "commander_report",
    BalanceSnapshot => "balance_snapshot",
    FullSystemScan => "full_system_scan",
    VistaGenomicsSale => "vista_genomics_sale",
    JournalArrival => "journal_arrival",
});

mod missions;
pub(in crate::objectives) use missions::Context as MissionContext;
#[cfg(test)]
mod tests;
