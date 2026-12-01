use super::*;

pub(in crate::objectives::store) enum Rollback {
    OriginalCheckpoint,
    LatestExport,
}

#[cfg(test)]
pub(in crate::objectives::store) fn rollback(active: &Path, mode: Rollback) -> Result<(), Error> {
    let files = Files::lock(active)?;
    rollback_locked(&files, mode)
}

pub(super) fn rollback_locked(files: &Files<'_>, mode: Rollback) -> Result<(), Error> {
    if resume_if_recorded(files)? {
        return Ok(());
    }
    refuse_untracked_retained(files)?;
    let state = read_state(&files.state)?
        .filter(|state| state.verified)
        .ok_or_else(inconsistent_state)?;
    open_backup(files, &state)?;
    recover_database(files, files.active)?;
    let v1 = match mode {
        Rollback::OriginalCheckpoint => &files.backup,
        Rollback::LatestExport => &files.export,
    };
    files.check_space()?;
    let swap = prepare(files, v1)?;
    finish(files, &state, &swap)
}

pub(super) struct Swap {
    source_hash: String,
    replacement_hash: String,
    done: bool,
}

pub(super) fn read_swap(files: &Files<'_>) -> Result<Option<Swap>, Error> {
    if !exists(&files.state)? {
        return Ok(None);
    }
    let conn = open_existing(&files.state, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let present: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name = 'rollback_state')",
        [],
        |row| row.get(0),
    )?;
    if !present {
        return Ok(None);
    }
    let (source_hash, replacement_hash, done): (String, String, i64) = conn.query_row(
        "SELECT source_hash, replacement_hash, done FROM rollback_state WHERE id = 1
         AND (SELECT count(*) FROM rollback_state) = 1",
        [],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )?;
    if !valid_hash(&source_hash)
        || !valid_hash(&replacement_hash)
        || source_hash == replacement_hash
        || !matches!(done, 0 | 1)
    {
        return Err(inconsistent_state());
    }
    Ok(Some(Swap {
        source_hash,
        replacement_hash,
        done: done == 1,
    }))
}

pub(super) fn verify_completed(files: &Files<'_>, state: &State, swap: &Swap) -> Result<(), Error> {
    if !swap.done {
        return Err(inconsistent_state());
    }
    if swap.replacement_hash != state.backup_hash {
        verified_file(&files.export, &swap.replacement_hash, VERSION)?;
    }
    verified_file(files.active, &swap.replacement_hash, VERSION)?;
    verified_file(&retained_v2(files)?, &swap.source_hash, relational::VERSION)
}

pub(super) fn resume_if_recorded(files: &Files<'_>) -> Result<bool, Error> {
    disk::regular_file(files.active)?;
    if let Some(state) = load_state(files)?
        && let Some(swap) = read_swap(files)?
    {
        finish(files, &state, &swap)?;
        return Ok(true);
    }
    Ok(false)
}

pub(super) fn refuse_untracked_retained(files: &Files<'_>) -> Result<(), Error> {
    let retained = retained_v2(files)?;
    refuse_sidecars(&retained)?;
    if exists(&retained)? && read_swap(files)?.is_none() {
        return Err(inconsistent_state());
    }
    Ok(())
}

fn retained_v2(files: &Files<'_>) -> Result<PathBuf, Error> {
    suffixed(files.active, ".core01-v2-retained")
}

fn compare(v1: &Path, v2: &Path) -> Result<(), Error> {
    let legacy = open_existing(v1, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let source = open_existing(v2, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let snapshot = source.unchecked_transaction()?;
    verify_format(&legacy, VERSION)?;
    verify_format(&snapshot, relational::VERSION)?;
    verify_equivalence(&legacy, &snapshot)
}

pub(super) fn prepare(files: &Files<'_>, v1: &Path) -> Result<Swap, Error> {
    // Compare against the current source under the profile lock. Comparing with
    // the original checkpoint doubles as the no-domain-writes precondition.
    compare(v1, files.active)?;
    disk::flush_file(v1)?;
    disk::flush_file(files.active)?;
    let swap = Swap {
        source_hash: hash(files.active)?,
        replacement_hash: hash(v1)?,
        done: false,
    };

    let conn = open_existing(&files.state, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    relational::configure(&conn)?;
    let tx = conn.unchecked_transaction()?;
    tx.execute_batch(
        "CREATE TABLE rollback_state (
            id INTEGER PRIMARY KEY CHECK(id = 1),
            source_hash TEXT NOT NULL,
            replacement_hash TEXT NOT NULL,
            done INTEGER NOT NULL CHECK(done IN (0, 1))
        ) STRICT;",
    )?;
    tx.execute(
        "INSERT INTO rollback_state VALUES (1, ?1, ?2, 0)",
        params![swap.source_hash, swap.replacement_hash],
    )?;
    tx.commit()?;
    drop(conn);
    disk::flush_file(&files.state)?;
    Ok(swap)
}

#[cfg(test)]
pub(super) fn set_pending_for_test(files: &Files<'_>) -> Result<(), Error> {
    let conn = open_existing(&files.state, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    conn.execute("UPDATE rollback_state SET done = 0", [])?;
    Ok(())
}

fn finish(files: &Files<'_>, state: &State, swap: &Swap) -> Result<(), Error> {
    open_backup(files, state)?;
    refuse_sidecars(files.active)?;
    let retained = retained_v2(files)?;
    let current = hash(files.active)?;
    if current == swap.source_hash {
        files.check_space()?;
        let v1 = if swap.replacement_hash == state.backup_hash {
            &files.backup
        } else {
            &files.export
        };
        verified_file(v1, &swap.replacement_hash, VERSION)?;
        if !exists(&retained)? {
            let staging = suffixed(&retained, ".part")?;
            copy_stage(
                files.active,
                &staging,
                &swap.source_hash,
                relational::VERSION,
            )?;
            refuse_sidecars(&retained)?;
            disk::publish(&staging, &retained, false)?;
        }
        verified_file(&retained, &swap.source_hash, relational::VERSION)?;
        let staging = suffixed(files.active, ".core01-swap.part")?;
        copy_stage(v1, &staging, &swap.replacement_hash, VERSION)?;
        compare(&staging, files.active)?;
        if hash(files.active)? != swap.source_hash {
            return Err(inconsistent_state());
        }
        refuse_sidecars(files.active)?;
        disk::publish(&staging, files.active, true)?;
    } else if current != swap.replacement_hash {
        return Err(inconsistent_state());
    }
    verified_file(files.active, &swap.replacement_hash, VERSION)?;
    verified_file(&retained, &swap.source_hash, relational::VERSION)?;
    compare(files.active, &retained)?;
    if !swap.done {
        disk::flush_file(files.active)?;
        let conn = open_existing(&files.state, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
        relational::configure(&conn)?;
        let changed = conn.execute(
            "UPDATE rollback_state SET done = 1 WHERE id = 1 AND done = 0",
            [],
        )?;
        if changed != 1 {
            return Err(inconsistent_state());
        }
        drop(conn);
        disk::flush_file(&files.state)?;
    }
    Ok(())
}
