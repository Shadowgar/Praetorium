use super::*;
use crate::objectives::mission::{
    Accepted, Activity, Choice, Cursor, Evidence, Kind, Lifecycle, MAX_EVIDENCE, MAX_PLANS,
    Observed, Provenance, Step as MissionStep, Target, Task, definition, journal,
};
use nexus_journal::JournalIndex;
use parking_lot::RwLock;
use serde::{Serialize, de::DeserializeOwned};
use std::path::Path;

const MAX_PAYLOAD_BYTES: i64 = 1024 * 1024;

pub(in crate::objectives) struct Context<'a> {
    pub index: &'a RwLock<JournalIndex>,
    pub generation: u64,
    pub more: &'a mut bool,
}

pub(super) fn no_boundary() -> Error {
    Error::Rejected(
        "Wait for the journal to finish loading or writing, then try accepting the mission again."
            .into(),
    )
}

impl Context<'_> {
    pub fn boundary(&self, scope: &Scope) -> Result<Cursor, Error> {
        journal::boundary(
            self.index,
            Path::new(&scope.source),
            self.generation,
            &scope.fid,
        )
        .ok_or_else(no_boundary)
    }
}

pub(super) fn replace(
    memory: &mut Memory,
    objective: Id,
    previous_id: u8,
    revision: i64,
    choice: Choice,
    activation: Cursor,
) -> Result<(), Error> {
    let previous = memory.missions.iter_mut().find(|plan| {
        plan.objective == objective && plan.id == previous_id
            && matches!(plan.state, Lifecycle::Running | Lifecycle::Blocked)
            && plan.choice.activity == choice.activity
            && !plan.same_destination(&choice)
    }).ok_or_else(|| Error::Rejected("The mission changed. Reload its recovery options.".into()))?;
    let covered = if previous.state == Lifecycle::Blocked {
        activation.order() > previous.cursor.order()
    } else {
        activation == previous.cursor
    };
    if !covered {
        return Err(Error::Rejected("Journal coverage changed. Reload the mission before approving a replacement.".into()));
    }
    previous.state = Lifecycle::Abandoned;
    let replacement = Accepted::new(memory, objective, revision, choice, activation)
        .map_err(Error::Rejected)?;
    memory.missions.push(replacement);
    Ok(())
}

pub(super) fn advance(
    memory: &mut Memory,
    scope: &Scope,
    mut context: Option<&mut Context<'_>>,
) -> Result<(), Error> {
    let mut plans = std::mem::take(&mut memory.missions);
    plans.retain(|plan| memory.objective(plan.objective).is_some());
    for plan in plans.iter_mut().filter(|plan| !plan.state.terminal()) {
        let objective = memory
            .objective(plan.objective)
            .ok_or(Error::DamagedScope)?;
        if definition(objective.draft.clone()) != plan.definition {
            plan.state = Lifecycle::Retired;
            continue;
        }
        let selected = memory.active == Some(plan.objective) && objective.status == Status::Running;
        if !selected {
            if plan.state == Lifecycle::Running {
                plan.state = Lifecycle::Suspended;
                plan.paused_at = context
                    .as_deref()
                    .and_then(|context| context.boundary(scope).ok());
                if plan.paused_at.is_none() {
                    plan.state = Lifecycle::Blocked;
                }
            }
            continue;
        }
        let Some(context) = context.as_deref_mut() else {
            continue;
        };
        if plan.state == Lifecycle::Blocked {
            continue;
        }
        let path = Path::new(&scope.source);
        let Some(batch) = journal::after(
            context.index,
            path,
            context.generation,
            &scope.fid,
            &plan.cursor,
        ) else {
            plan.state = Lifecycle::Blocked;
            continue;
        };
        if plan.state == Lifecycle::Suspended {
            let Some(pause) = plan.paused_at.clone() else {
                return Err(Error::DamagedScope);
            };
            apply_batch(
                plan,
                batch
                    .events
                    .into_iter()
                    .take_while(|event| event.cursor.order() <= pause.order()),
            );
            if plan.state != Lifecycle::Suspended {
                continue;
            }
            if plan.cursor != pause {
                if batch.more {
                    *context.more = true;
                } else {
                    plan.state = Lifecycle::Blocked;
                }
                continue;
            }
            // Exclude the entire suspended interval, including a partial
            // sampling chain. A cut that is still being written stays suspended.
            if let Ok(boundary) = context.boundary(scope) {
                if boundary != plan.cursor {
                    plan.sample_floor = Some(boundary.clone());
                    plan.cursor = boundary;
                }
                plan.paused_at = None;
                plan.state = Lifecycle::Running;
            }
            continue;
        }
        apply_batch(plan, batch.events);
        *context.more |= batch.more && plan.state == Lifecycle::Running;
    }
    memory.missions = plans;
    Ok(())
}

fn apply_batch(plan: &mut Accepted, events: impl IntoIterator<Item = journal::Observation>) {
    for event in events {
        let next = event.cursor.clone();
        if plan.apply(event).is_err() {
            plan.state = Lifecycle::Blocked;
            break;
        }
        plan.cursor = next;
        if plan.state == Lifecycle::Completed {
            break;
        }
    }
}

text_tags!(Lifecycle {
    Running => "running", Suspended => "suspended", Blocked => "blocked",
    Completed => "completed", Abandoned => "abandoned", Retired => "retired",
});
text_tags!(Task { Arrive => "arrive", Survey => "survey", Map => "map", Sample => "sample" });
text_tags!(Kind {
    Arrival => "arrival", Scan => "scan", Mapping => "mapping",
    Log => "log", Sample => "sample", Analyse => "analyse",
});

fn load<T: DeserializeOwned>(row: &Row<'_>, key: &str) -> Result<T, Error> {
    let blob = row
        .get_ref(key)?
        .as_blob()
        .map_err(|_| Error::DamagedScope)?;
    serde_json::from_slice(blob).map_err(|_| Error::DamagedScope)
}

fn bytes<T: Serialize>(value: &T) -> Result<Vec<u8>, Error> {
    serde_json::to_vec(value).map_err(|_| Error::DamagedScope)
}

fn check_size(tx: &Transaction<'_>, scope: i64, writing: bool) -> Result<(), Error> {
    let size: i64 = tx.query_row(
        "SELECT
            (SELECT coalesce(sum(160 + length(definition) + length(destination) + length(provenance)
                + length(activation) + length(cursor)), 0) FROM mission_plan WHERE scope_id = ?1)
          + (SELECT coalesce(sum(96 + length(predicate) + length(dependencies) + length(prerequisites)), 0)
                FROM mission_step WHERE scope_id = ?1)
          + (SELECT coalesce(sum(160 + length(segment) + length(observation)), 0)
                FROM mission_evidence WHERE scope_id = ?1)",
        [scope],
        |row| row.get(0),
    )?;
    if size > MAX_PAYLOAD_BYTES {
        if writing {
            return Err(Error::Rejected(
                "Mission history reached its storage limit.".into(),
            ));
        }
        return Err(Error::DamagedScope);
    }
    Ok(())
}

pub(super) fn read(
    tx: &Transaction<'_>,
    scope: i64,
    revision: i64,
    memory: &Memory,
) -> Result<Vec<Accepted>, Error> {
    check_size(tx, scope, false)?;
    let mut statement = tx
        .prepare("SELECT * FROM mission_plan WHERE scope_id = ?1 ORDER BY objective_id, plan_id")?;
    let mut rows = statement.query([scope])?;
    let mut plans: Vec<Accepted> = Vec::new();
    while let Some(row) = rows.next()? {
        let objective = row.get::<_, Unsigned>("objective_id")?.0;
        let id = row.get("plan_id")?;
        let owner = memory.objective(objective).ok_or(Error::DamagedScope)?;
        let target: Target = load(row, "destination")?;
        let (provenance, activity): (Provenance, Activity) = load(row, "provenance")?;
        let (cursor, paused_at, sample_floor) = load(row, "cursor")?;
        let plan = Accepted {
            objective,
            id,
            accepted_revision: row.get("accepted_revision")?,
            revision: row.get("revision")?,
            definition: load(row, "definition")?,
            choice: Choice {
                target,
                provenance,
                activity,
            },
            activation: load(row, "activation")?,
            cursor,
            paused_at,
            sample_floor,
            state: row.get::<_, Tagged<Lifecycle>>("status")?.0,
            steps: read_steps(tx, scope, objective, id)?,
        };
        if plan.revision > revision
            || id > MAX_PLANS
            || plans
                .last()
                .filter(|previous| previous.objective == objective)
                .map_or(1, |previous| previous.id + 1)
                != id
            || !plan.state.terminal()
                && (definition(owner.draft.clone()) != plan.definition
                    || plans
                        .iter()
                        .any(|other| other.objective == objective && !other.state.terminal()))
            || plan.state == Lifecycle::Running
                && (memory.active != Some(objective) || owner.status != Status::Running)
        {
            return Err(Error::DamagedScope);
        }
        plan.validate().map_err(|_| Error::DamagedScope)?;
        plans.push(plan);
    }
    Ok(plans)
}

fn read_steps(
    tx: &Transaction<'_>,
    scope: i64,
    objective: Id,
    plan: u8,
) -> Result<Vec<MissionStep>, Error> {
    let mut statement = tx.prepare(
        "SELECT * FROM mission_step WHERE scope_id = ?1 AND objective_id = ?2 AND plan_id = ?3 ORDER BY position",
    )?;
    let mut rows = statement.query(params![scope, Unsigned(objective), plan])?;
    let mut steps = Vec::new();
    while let Some(row) = rows.next()? {
        let id: u8 = row.get("step_id")?;
        let task = row.get::<_, Tagged<Task>>("action")?.0;
        let status: String = row.get("status")?;
        let step = MissionStep {
            task,
            after: load(row, "dependencies")?,
            completed_at: row.get::<_, Option<i64>>("completed_at")?.map(Timestamp),
            evidence: read_evidence(tx, scope, objective, plan, id)?,
        };
        if usize::from(row.get::<_, u8>("position")?) != steps.len()
            || usize::from(id) != steps.len() + 1
            || load::<Task>(row, "predicate")? != task
            || !load::<Vec<()>>(row, "prerequisites")?.is_empty()
            || status != step_status(&step)
        {
            return Err(Error::DamagedScope);
        }
        steps.push(step);
    }
    Ok(steps)
}

fn read_evidence(
    tx: &Transaction<'_>,
    scope: i64,
    objective: Id,
    plan: u8,
    step: u8,
) -> Result<Vec<Evidence>, Error> {
    let mut statement = tx.prepare(
        "SELECT * FROM mission_evidence WHERE scope_id = ?1 AND objective_id = ?2 AND plan_id = ?3 AND step_id = ?4 LIMIT ?5",
    )?;
    let mut rows = statement.query(params![
        scope,
        Unsigned(objective),
        plan,
        step,
        (MAX_EVIDENCE + 1) as i64
    ])?;
    let mut evidence = Vec::new();
    while let Some(row) = rows.next()? {
        let (observation, end, coverage): (Observed, u64, [u8; 32]) = load(row, "observation")?;
        evidence.push(Evidence {
            locator: Cursor {
                segment: row.get("segment")?,
                identity: row.get("file_identity")?,
                prefix: row.get("prefix_digest")?,
                offset: row.get::<_, Unsigned>("byte_offset")?.0,
                len: row.get("byte_length")?,
                digest: row.get("line_digest")?,
                end,
                coverage,
            },
            at: Timestamp(row.get("observed_at")?),
            kind: row.get::<_, Tagged<Kind>>("kind")?.0,
            observation,
        });
    }
    evidence.sort_by_key(|value| value.locator.order());
    Ok(evidence)
}

pub(super) fn remove_deleted(
    tx: &Transaction<'_>,
    scope: i64,
    reset: bool,
    previous: &[Accepted],
    memory: &Memory,
) -> Result<(), Error> {
    if reset {
        tx.execute("DELETE FROM mission_plan WHERE scope_id = ?1", [scope])?;
    } else {
        for plan in previous
            .iter()
            .filter(|plan| memory.objective(plan.objective).is_none())
        {
            tx.execute(
                "DELETE FROM mission_plan WHERE scope_id = ?1 AND objective_id = ?2 AND plan_id = ?3",
                params![scope, Unsigned(plan.objective), plan.id],
            )?;
        }
    }
    Ok(())
}

pub(super) fn write(
    tx: &Transaction<'_>,
    scope: i64,
    previous: &[Accepted],
    snapshot: &mut Snapshot,
) -> Result<(), Error> {
    for plan in &mut snapshot.memory.missions {
        let old = previous
            .iter()
            .find(|old| old.objective == plan.objective && old.id == plan.id);
        if old == Some(plan) {
            continue;
        }
        plan.revision = snapshot.revision;
        plan.validate().map_err(Error::Rejected)?;
        let objective = Unsigned(plan.objective);
        tx.execute(
            "INSERT INTO mission_plan VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
             ON CONFLICT(scope_id, objective_id, plan_id) DO UPDATE SET
             revision=excluded.revision, cursor=excluded.cursor, status=excluded.status",
            params![
                scope,
                objective,
                plan.id,
                plan.accepted_revision,
                plan.revision,
                bytes(&plan.definition)?,
                bytes(&plan.choice.target)?,
                bytes(&(&plan.choice.provenance, plan.choice.activity))?,
                bytes(&plan.activation)?,
                bytes(&(&plan.cursor, &plan.paused_at, &plan.sample_floor))?,
                Tagged(plan.state)
            ],
        )?;
        for (position, step) in plan.steps.iter().enumerate() {
            let old_step = old.and_then(|old| old.steps.get(position));
            if old_step == Some(step) {
                continue;
            }
            let id = (position + 1) as u8;
            tx.execute(
                "INSERT INTO mission_step VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
                 ON CONFLICT(scope_id, objective_id, plan_id, step_id) DO UPDATE SET
                 status=excluded.status, completed_at=excluded.completed_at",
                params![
                    scope,
                    objective,
                    plan.id,
                    id,
                    position as i64,
                    Tagged(step.task),
                    bytes(&step.task)?,
                    bytes(&step.after)?,
                    b"[]",
                    step_status(step),
                    step.completed_at.map(|at| at.0)
                ],
            )?;
            for evidence in step
                .evidence
                .iter()
                .skip(old_step.map_or(0, |old| old.evidence.len()))
            {
                let locator = &evidence.locator;
                tx.execute(
                    "INSERT INTO mission_evidence VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
                    params![scope, objective, plan.id, id, locator.segment, locator.identity.as_slice(), locator.prefix.as_slice(),
                        Unsigned(locator.offset), locator.len, locator.digest.as_slice(), Tagged(evidence.kind), evidence.at.0,
                        bytes(&(&evidence.observation, locator.end, locator.coverage))?],
                )?;
            }
        }
    }
    check_size(tx, scope, true)
}

fn step_status(step: &MissionStep) -> &'static str {
    if step.completed_at.is_some() {
        "complete"
    } else if step.evidence.is_empty() {
        "pending"
    } else {
        "partial"
    }
}
