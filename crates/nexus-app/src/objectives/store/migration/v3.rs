use super::*;
use serde::{Deserialize, Serialize};
use std::io::Write;

const V2: i32 = relational::VERSION;
const V3: i32 = relational::MISSION_VERSION;
const SUFFIXES: &[&str] = &[
    ".core03d-state",
    ".core03d-state.part",
    ".core03d-v2-backup",
    ".core03d-v2-backup.part",
    ".core03d-v3-retained",
    ".core03d-v3-retained.part",
    ".core03d-v2-export",
    ".core03d-v2-export.part",
    ".core03d-swap.part",
];

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Phase {
    Initialize,
    Convert,
    Ready,
    PrepareRollback,
    Rollback,
    RolledBack,
    Restore,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Receipt {
    version: i32,
    phase: Phase,
    origin: Option<String>,
    retained: Option<String>,
    export: Option<String>,
    prepared: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    generation: Option<u64>,
}

struct V3Files<'a> {
    base: &'a Files<'a>,
    state: PathBuf,
    backup: PathBuf,
    swap: PathBuf,
}

struct Snapshots {
    retained: PathBuf,
    export: PathBuf,
}

impl Snapshots {
    fn new(active: &Path, generation: Option<u64>) -> Result<Self, Error> {
        let prefix = match generation {
            Some(id) => format!(".core03d-generation-{id}"),
            None => ".core03d".into(),
        };
        Ok(Self {
            retained: suffixed(active, &format!("{prefix}-v3-retained"))?,
            export: suffixed(active, &format!("{prefix}-v2-export"))?,
        })
    }

    fn has_artifacts(&self) -> Result<bool, Error> {
        for path in [&self.retained, &self.export] {
            if occupied(path)? || occupied(&suffixed(path, ".part")?)? {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

fn occupied(path: &Path) -> Result<bool, Error> {
    Ok(exists(path)? || has_sidecars(path)?)
}

impl<'a> V3Files<'a> {
    fn new(base: &'a Files<'a>) -> Result<Self, Error> {
        let path = |suffix| suffixed(base.active, suffix);
        Ok(Self {
            base,
            state: path(".core03d-state")?,
            backup: path(".core03d-v2-backup")?,
            swap: path(".core03d-swap.part")?,
        })
    }

    fn snapshots(&self, receipt: &Receipt) -> Result<Snapshots, Error> {
        Snapshots::new(self.base.active, receipt.generation)
    }

    fn check_space(&self, receipt: Option<&Receipt>) -> Result<(), Error> {
        let mut largest = self.base.largest_file()?;
        let snapshots = Snapshots::new(self.base.active, receipt.and_then(|r| r.generation))?;
        for path in [
            &self.backup,
            &snapshots.retained,
            &snapshots.export,
            &self.swap,
        ] {
            if exists(path)? {
                largest = largest.max(disk::regular_file(path)?.len());
            }
        }
        #[cfg(test)]
        if let Some(available) = self.base.available_override {
            return disk::require_space(largest, available);
        }
        disk::require_space(largest, disk::free_space(self.base.parent())?)
    }

    fn read_receipt(&self) -> Result<Option<Receipt>, Error> {
        refuse_sidecars(&self.state)?;
        if !exists(&self.state)? {
            return Ok(None);
        }
        let meta = disk::regular_file(&self.state)?;
        if meta.len() > 2048 {
            return Err(inconsistent_state());
        }
        let data = fs::read(&self.state).map_err(io_error)?;
        let receipt: Receipt = serde_json::from_slice(&data).map_err(|_| inconsistent_state())?;
        let snapshot = receipt.retained.is_some() && receipt.export.is_some();
        let origin = receipt.origin.is_some();
        let pending = receipt.prepared.is_some();
        let valid = match receipt.phase {
            Phase::Initialize => !origin && !snapshot && pending,
            Phase::Convert => origin && !snapshot && pending,
            Phase::Ready => (!snapshot || origin) && !pending,
            Phase::PrepareRollback => {
                origin && !snapshot && pending && receipt.generation.is_some()
            }
            Phase::Rollback | Phase::Restore => origin && snapshot && pending,
            Phase::RolledBack => origin && snapshot && !pending,
        };
        let hashes = [
            &receipt.origin,
            &receipt.retained,
            &receipt.export,
            &receipt.prepared,
        ];
        if receipt.version != V3
            || !valid
            || receipt.generation == Some(0)
            || (receipt.generation.is_some()
                && !snapshot
                && receipt.phase != Phase::PrepareRollback)
            || receipt.retained.is_some() != receipt.export.is_some()
            || hashes.into_iter().flatten().any(|value| !valid_hash(value))
        {
            return Err(inconsistent_state());
        }
        Ok(Some(receipt))
    }

    fn write_receipt(&self, receipt: &Receipt, replace: bool) -> Result<(), Error> {
        let staging = suffixed(&self.state, ".part")?;
        reset_scratch(&staging)?;
        if replace {
            self.archive_receipt(&staging)?;
        }
        let mut file = create_private(&staging)?;
        serde_json::to_writer(&mut file, receipt).map_err(|_| inconsistent_state())?;
        file.flush().map_err(io_error)?;
        file.sync_all().map_err(io_error)?;
        drop(file);
        disk::publish(&staging, &self.state, replace)
    }

    fn archive_receipt(&self, staging: &Path) -> Result<(), Error> {
        let digest = hash(&self.state)?;
        let archive = suffixed(self.base.active, &format!(".core03d-receipt-{digest}"))?;
        refuse_sidecars(&archive)?;
        if !exists(&archive)? {
            let mut file = create_private(staging)?;
            io::copy(&mut File::open(&self.state).map_err(io_error)?, &mut file)
                .map_err(io_error)?;
            drop(file);
            if hash(staging)? != digest {
                return Err(inconsistent_state());
            }
            disk::publish(staging, &archive, false)?;
        }
        if hash(&archive)? != digest {
            return Err(inconsistent_state());
        }
        Ok(())
    }

    fn verify_artifacts(&self, receipt: &Receipt) -> Result<(), Error> {
        let snapshots = self.snapshots(receipt)?;
        for (path, expected, version) in [
            (&self.backup, &receipt.origin, V2),
            (&snapshots.retained, &receipt.retained, V3),
            (&snapshots.export, &receipt.export, V2),
        ] {
            if let Some(expected) = expected {
                verified_file(path, expected, version)?;
            } else if exists(path)? || has_sidecars(path)? {
                return Err(inconsistent_state());
            }
        }
        if receipt.origin.is_some() {
            verify_v2_receipts(self.base)?;
        } else if self.base.has_recovery_artifacts()? {
            return Err(inconsistent_state());
        }
        Ok(())
    }

    fn verify_clean_staging(&self, receipt: &Receipt) -> Result<(), Error> {
        for suffix in SUFFIXES.iter().filter(|suffix| suffix.ends_with(".part")) {
            let path = suffixed(self.base.active, suffix)?;
            if exists(&path)? || has_sidecars(&path)? {
                return Err(inconsistent_state());
            }
        }
        let snapshots = self.snapshots(receipt)?;
        for path in [&snapshots.retained, &snapshots.export] {
            if occupied(&suffixed(path, ".part")?)? {
                return Err(inconsistent_state());
            }
        }
        Ok(())
    }
}

pub(super) fn has_artifacts(files: &Files<'_>) -> Result<bool, Error> {
    for suffix in SUFFIXES {
        let path = suffixed(files.active, suffix)?;
        if exists(&path)? || has_sidecars(&path)? {
            return Ok(true);
        }
    }
    has_generation_evidence(files)
}

fn has_generation_evidence(files: &Files<'_>) -> Result<bool, Error> {
    let generation = suffixed(files.active, ".core03d-generation-")?;
    let archive = suffixed(files.active, ".core03d-receipt-")?;
    let generation = generation
        .file_name()
        .ok_or_else(inconsistent_state)?
        .to_string_lossy();
    let archive = archive
        .file_name()
        .ok_or_else(inconsistent_state)?
        .to_string_lossy();
    let entries = match fs::read_dir(files.parent()) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(io_error(error)),
    };
    for entry in entries {
        let name = entry.map_err(io_error)?.file_name();
        let name = name.to_string_lossy();
        if name.starts_with(generation.as_ref()) || name.starts_with(archive.as_ref()) {
            return Ok(true);
        }
    }
    Ok(false)
}

// Older readers validate all three receipt-bound snapshots, even when the
// active DB is compatible. Project only the isolated copy and re-seal changes.
pub(super) fn project_fallback_receipt(base: &Files<'_>) -> Result<(), Error> {
    let files = V3Files::new(base)?;
    let mut receipt = files.read_receipt()?.ok_or_else(inconsistent_state)?;
    files.verify_clean_staging(&receipt)?;
    files.verify_artifacts(&receipt)?;
    let snapshots = files.snapshots(&receipt)?;
    let mut changed = false;
    for (path, digest) in [
        (&files.backup, &mut receipt.origin),
        (&snapshots.retained, &mut receipt.retained),
        (&snapshots.export, &mut receipt.export),
    ] {
        if digest.is_some() && alpha35::project(path)? {
            *digest = Some(hash(path)?);
            changed = true;
        }
    }
    if changed {
        if receipt.retained.is_some() {
            compare(&snapshots.export, &snapshots.retained)?;
        }
        files.verify_artifacts(&receipt)?;
        files.write_receipt(&receipt, true)?;
    }
    Ok(())
}

pub(super) fn startup(base: &Files<'_>) -> Result<Startup, Error> {
    let files = V3Files::new(base)?;
    let receipt = files.read_receipt()?.ok_or_else(inconsistent_state)?;
    files.verify_clean_staging(&receipt)?;
    files.verify_artifacts(&receipt)?;
    let version = match receipt.phase {
        Phase::Ready => V3,
        Phase::RolledBack => V2,
        _ => return Err(inconsistent_state()),
    };
    let conn = open_existing(base.active, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    verify_relational(&conn, version)?;
    Ok(Startup::Relational(conn))
}

pub(super) fn offline(base: &Files<'_>, action: StorageAction) -> Result<&'static str, Error> {
    let files = V3Files::new(base)?;
    let receipt = files.read_receipt()?;
    files.check_space(receipt.as_ref())?;
    match action {
        StorageAction::InitializeV3 | StorageAction::MigrateV3 => {
            if receipt.is_some() {
                return Err(storage("V3 operation already recorded. Use recover-v3."));
            }
            prepare_conversion(&files, matches!(action, StorageAction::MigrateV3))?;
            Ok("V3 objective storage is verified and active.")
        }
        StorageAction::RecoverV3 => {
            let active = base.active;
            let Some(receipt) = receipt else {
                if !has_artifacts(base)? {
                    return Err(inconsistent_state());
                }
                prepare_conversion(&files, exists(active)?)?;
                return Ok("The interrupted V3 preparation was verified and completed.");
            };
            if receipt.phase == Phase::PrepareRollback
                || (receipt.phase == Phase::Ready
                    && receipt.retained.is_none()
                    && files.snapshots(&receipt)?.has_artifacts()?)
            {
                prepare_rollback(&files, receipt)?;
                return Ok("The interrupted V3 rollback was verified and completed.");
            }
            if receipt.phase == Phase::RolledBack && occupied(&files.swap)? {
                prepare_restore(&files, receipt)?;
                return Ok("The interrupted V3 restoration was verified and completed.");
            }
            if matches!(receipt.phase, Phase::Ready | Phase::RolledBack) {
                files.verify_artifacts(&receipt)?;
                let version = if receipt.phase == Phase::Ready {
                    V3
                } else {
                    V2
                };
                // Never replay a journal against an unrecognized canonical file.
                if has_sidecars(active)? {
                    let mut header = [0; 72];
                    File::open(active)
                        .and_then(|mut file| file.read_exact(&mut header))
                        .map_err(io_error)?;
                    if &header[..16] != b"SQLite format 3\0"
                        || header[60..64] != version.to_be_bytes()
                        || header[68..72] != APP_ID.to_be_bytes()
                    {
                        return Err(inconsistent_state());
                    }
                    replay_journal(active, || files.check_space(Some(&receipt)))?;
                }
                let conn = open_existing(active, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
                verify_relational(&conn, version)?;
                drop(conn);
                reset_scratch(&suffixed(&files.state, ".part")?)?;
                startup(base)?;
            } else {
                finish(&files, receipt)?;
            }
            Ok("V3 recovery state and active objective storage verified.")
        }
        StorageAction::RollbackV3 | StorageAction::RestoreV3 => {
            let receipt = receipt.ok_or_else(inconsistent_state)?;
            files.verify_clean_staging(&receipt)?;
            if matches!(action, StorageAction::RestoreV3) {
                prepare_restore(&files, receipt)?;
                Ok("Retained V3 is verified and active.")
            } else {
                let receipt = begin_rollback(&files, receipt)?;
                prepare_rollback(&files, receipt)?;
                Ok(
                    "Latest V2 objective records are active. Mission history is preserved separately and unavailable in alpha.6.",
                )
            }
        }
        _ => unreachable!("only V3 commands are dispatched here"),
    }
}

fn prepare_conversion(files: &V3Files<'_>, migrate: bool) -> Result<(), Error> {
    let active = files.base.active;
    if Snapshots::new(active, None)?.has_artifacts()? || has_generation_evidence(files.base)? {
        return Err(inconsistent_state());
    }
    let origin = if migrate {
        verify_v2_receipts(files.base)?;
        let conn = open_existing(active, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        verify_relational(&conn, V2)?;
        drop(conn);
        Some(retain(active, &files.backup, V2)?)
    } else {
        if exists(active)? || has_sidecars(active)? || files.base.has_recovery_artifacts()? {
            return Err(storage(
                "Fresh V3 requires an empty objective storage profile.",
            ));
        }
        None
    };
    if let Some(origin) = &origin {
        copy_stage(&files.backup, &files.swap, origin, V2)?;
    } else {
        reset_scratch(&files.swap)?;
        drop(create_private(&files.swap)?);
    }
    let mut conn = open_existing(&files.swap, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    relational::configure(&conn)?;
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if !migrate {
        relational::create_schema(&tx)?;
        tx.pragma_update(None, "application_id", APP_ID)?;
    }
    tx.execute_batch(relational::MISSION_SCHEMA)?;
    tx.pragma_update(None, "user_version", V3)?;
    verify_format(&tx, V3)?;
    tx.commit()?;
    drop(conn);
    if migrate {
        compare(&files.backup, &files.swap)?;
    } else {
        let conn = open_existing(&files.swap, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        verify_relational(&conn, V3)?;
    }
    disk::flush_file(&files.swap)?;
    let receipt = Receipt {
        version: V3,
        phase: if migrate {
            Phase::Convert
        } else {
            Phase::Initialize
        },
        origin,
        retained: None,
        export: None,
        prepared: Some(hash(&files.swap)?),
        generation: None,
    };
    files.write_receipt(&receipt, false)?;
    finish(files, receipt)
}

fn retain(from: &Path, dest: &Path, version: i32) -> Result<String, Error> {
    let digest = hash(from)?;
    if !exists(dest)? {
        let staging = suffixed(dest, ".part")?;
        copy_stage(from, &staging, &digest, version)?;
        refuse_sidecars(dest)?;
        disk::publish(&staging, dest, false)?;
    }
    verified_file(dest, &digest, version)?;
    Ok(digest)
}

fn compare(v2: &Path, v3: &Path) -> Result<(), Error> {
    let old = open_existing(v2, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let new = open_existing(v3, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    verify_format(&old, V2)?;
    verify_format(&new, V3)?;
    let old = old.unchecked_transaction()?;
    let new = new.unchecked_transaction()?;
    let keys = scopes(&old, V2)?;
    if keys != scopes(&new, V3)? {
        return Err(equivalence_error());
    }
    for key in keys {
        if relational::read_scope(&old, &key)? != relational::read_scope(&new, &key)? {
            return Err(equivalence_error());
        }
    }
    Ok(())
}

fn begin_rollback(files: &V3Files<'_>, mut receipt: Receipt) -> Result<Receipt, Error> {
    if receipt.phase != Phase::Ready {
        return Err(inconsistent_state());
    }
    if receipt.origin.is_none() {
        return Err(storage(
            "This fresh V3 profile has no verified alpha.6 rollback origin.",
        ));
    }
    files.verify_artifacts(&receipt)?;
    let conn = open_existing(files.base.active, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    verify_relational(&conn, V3)?;
    drop(conn);
    let id = receipt
        .generation
        .unwrap_or(0)
        .checked_add(1)
        .ok_or_else(inconsistent_state)?;
    if Snapshots::new(files.base.active, Some(id))?.has_artifacts()? {
        return Err(inconsistent_state());
    }
    // Publish the generation identity before creating any of its snapshots.
    receipt.phase = Phase::PrepareRollback;
    receipt.generation = Some(id);
    receipt.retained = None;
    receipt.export = None;
    receipt.prepared = Some(hash(files.base.active)?);
    files.write_receipt(&receipt, true)?;
    Ok(receipt)
}

fn prepare_rollback(files: &V3Files<'_>, mut receipt: Receipt) -> Result<(), Error> {
    let active = files.base.active;
    let origin = receipt.origin.as_deref().ok_or_else(inconsistent_state)?;
    verify_v2_receipts(files.base)?;
    verified_file(&files.backup, origin, V2)?;
    let conn = open_existing(active, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    verify_relational(&conn, V3)?;
    drop(conn);
    if receipt.phase == Phase::PrepareRollback
        && receipt.prepared.as_deref() != Some(hash(active)?.as_str())
    {
        return Err(inconsistent_state());
    }
    let snapshots = files.snapshots(&receipt)?;
    let retained = retain(active, &snapshots.retained, V3)?;
    let export = export_v2(&snapshots, &retained)?;
    copy_stage(&snapshots.export, &files.swap, &export, V2)?;
    receipt.phase = Phase::Rollback;
    receipt.retained = Some(retained);
    receipt.export = Some(export);
    record_swap(files, receipt)
}

fn prepare_restore(files: &V3Files<'_>, mut receipt: Receipt) -> Result<(), Error> {
    if receipt.phase != Phase::RolledBack {
        return Err(inconsistent_state());
    }
    files.verify_artifacts(&receipt)?;
    let snapshots = files.snapshots(&receipt)?;
    let retained = receipt.retained.as_deref().ok_or_else(inconsistent_state)?;
    let export = receipt.export.as_deref().ok_or_else(inconsistent_state)?;
    verified_file(files.base.active, export, V2).map_err(|_| {
        storage("The active V2 database diverged from its rollback snapshot. Restoration would lose edits.")
    })?;
    copy_stage(&snapshots.retained, &files.swap, retained, V3)?;
    receipt.phase = Phase::Restore;
    record_swap(files, receipt)
}

fn record_swap(files: &V3Files<'_>, mut receipt: Receipt) -> Result<(), Error> {
    receipt.prepared = Some(hash(&files.swap)?);
    files.write_receipt(&receipt, true)?;
    finish(files, receipt)
}

fn export_v2(files: &Snapshots, retained: &str) -> Result<String, Error> {
    if !exists(&files.export)? {
        let staging = suffixed(&files.export, ".part")?;
        copy_stage(&files.retained, &staging, retained, V3)?;
        let mut conn = open_existing(&staging, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
        relational::configure(&conn)?;
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute_batch(
            "DROP TABLE mission_evidence; DROP TABLE mission_step; DROP TABLE mission_plan;",
        )?;
        tx.pragma_update(None, "user_version", V2)?;
        verify_format(&tx, V2)?;
        tx.commit()?;
        drop(conn);
        compare(&staging, &files.retained)?;
        refuse_sidecars(&files.export)?;
        disk::publish(&staging, &files.export, false)?;
    }
    compare(&files.export, &files.retained)?;
    hash(&files.export)
}

fn finish(files: &V3Files<'_>, mut receipt: Receipt) -> Result<(), Error> {
    files.verify_artifacts(&receipt)?;
    let active = files.base.active;
    refuse_sidecars(active)?;
    let prepared = receipt.prepared.as_deref().ok_or_else(inconsistent_state)?;
    if receipt.phase == Phase::Rollback && receipt.export.as_deref() != Some(prepared)
        || receipt.phase == Phase::Restore && receipt.retained.as_deref() != Some(prepared)
    {
        return Err(inconsistent_state());
    }
    if matches!(receipt.phase, Phase::Rollback | Phase::Restore) {
        let snapshots = files.snapshots(&receipt)?;
        compare(&snapshots.export, &snapshots.retained)?;
    }
    let (before, replacement_version, initial) = match receipt.phase {
        Phase::Initialize => (None, V3, true),
        Phase::Convert => (receipt.origin.as_deref(), V3, false),
        Phase::Rollback => (receipt.retained.as_deref(), V2, false),
        Phase::Restore => (receipt.export.as_deref(), V3, false),
        _ => return Err(inconsistent_state()),
    };
    let current = exists(active)?.then(|| hash(active)).transpose()?;
    if current.as_deref() != Some(prepared) {
        if current.as_deref() != before {
            return Err(inconsistent_state());
        }
        verified_file(&files.swap, prepared, replacement_version)?;
        if receipt.phase == Phase::Convert {
            compare(&files.backup, &files.swap)?;
        }
        if matches!(receipt.phase, Phase::Initialize | Phase::Convert) {
            let conn = open_existing(&files.swap, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
            let populated: bool =
                conn.query_row("SELECT EXISTS(SELECT 1 FROM mission_plan)", [], |row| {
                    row.get(0)
                })?;
            if populated {
                return Err(inconsistent_state());
            }
        }
        if initial {
            disk::publish_initial(&files.swap, active)?;
        } else {
            disk::publish(&files.swap, active, true)?;
        }
    }
    // A Unix interrupted initial publish can leave both hard links in place.
    if exists(&files.swap)? {
        verified_file(&files.swap, prepared, replacement_version)?;
        reset_scratch(&files.swap)?;
    }
    verified_file(active, prepared, replacement_version)?;
    if receipt.phase == Phase::Convert {
        compare(&files.backup, active)?;
    }
    let conn = open_existing(active, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    verify_relational(&conn, replacement_version)?;
    drop(conn);
    receipt.phase = if replacement_version == V2 {
        Phase::RolledBack
    } else {
        Phase::Ready
    };
    receipt.prepared = None;
    files.write_receipt(&receipt, true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::objectives::store::Store;
    use crate::objectives::tests::Fixture;

    fn converted(active: &Path) -> Files<'_> {
        drop(Store::open(active).unwrap());
        migrate(active).unwrap();
        let base = Files::lock(active).unwrap();
        offline(&base, StorageAction::MigrateV3).unwrap();
        base
    }

    #[test]
    fn core03d_recovers_interrupted_generation_publication() {
        let fixture = Fixture::new("core03d-interrupted-generation");
        let active = fixture.db();
        let base = converted(&active);
        let files = V3Files::new(&base).unwrap();
        let initial = hash(&active).unwrap();
        let receipt = begin_rollback(&files, files.read_receipt().unwrap().unwrap()).unwrap();
        let snapshots = files.snapshots(&receipt).unwrap();
        retain(&active, &snapshots.retained, V3).unwrap();
        fs::write(
            suffixed(&snapshots.export, ".part").unwrap(),
            b"partial export",
        )
        .unwrap();
        assert!(startup(&base).is_err());
        assert_eq!(hash(&active).unwrap(), initial);
        offline(&base, StorageAction::RecoverV3).unwrap();
        let mut receipt = files.read_receipt().unwrap().unwrap();
        assert!(receipt.phase == Phase::RolledBack && receipt.generation == Some(1));
        assert_eq!(hash(&active).unwrap(), receipt.export.unwrap());
        receipt.export = Some(hash(&snapshots.export).unwrap());

        // Interrupt restoration after canonical replacement, before its final receipt.
        copy_stage(&snapshots.retained, &files.swap, &initial, V3).unwrap();
        receipt.phase = Phase::Restore;
        receipt.prepared = Some(initial.clone());
        files.write_receipt(&receipt, true).unwrap();
        disk::publish(&files.swap, &active, true).unwrap();
        fs::write(suffixed(&files.state, ".part").unwrap(), b"partial receipt").unwrap();
        assert!(startup(&base).is_err());
        offline(&base, StorageAction::RecoverV3).unwrap();
        assert_eq!(hash(&active).unwrap(), initial);
        assert!(matches!(startup(&base), Ok(Startup::Relational(_))));
    }

    #[test]
    fn core03d_resumes_legacy_rollback_and_preserves_its_evidence() {
        let fixture = Fixture::new("core03d-legacy-generation");
        let active = fixture.db();
        let base = converted(&active);
        let files = V3Files::new(&base).unwrap();
        let mut legacy = files.read_receipt().unwrap().unwrap();
        let snapshots = files.snapshots(&legacy).unwrap();
        let retained = retain(&active, &snapshots.retained, V3).unwrap();
        let export = export_v2(&snapshots, &retained).unwrap();
        copy_stage(&snapshots.export, &files.swap, &export, V2).unwrap();
        legacy.phase = Phase::Rollback;
        legacy.retained = Some(retained.clone());
        legacy.export = Some(export.clone());
        legacy.prepared = Some(export.clone());
        files.write_receipt(&legacy, true).unwrap();
        assert!(startup(&base).is_err());
        offline(&base, StorageAction::RecoverV3).unwrap();
        assert_eq!(hash(&active).unwrap(), export);
        offline(&base, StorageAction::RestoreV3).unwrap();
        assert_eq!(hash(&active).unwrap(), retained);
        let ready_digest = hash(&files.state).unwrap();
        offline(&base, StorageAction::RollbackV3).unwrap();
        let archive = suffixed(&active, &format!(".core03d-receipt-{ready_digest}")).unwrap();
        assert_eq!(hash(&archive).unwrap(), ready_digest);
        assert_eq!(hash(&snapshots.retained).unwrap(), retained);
        assert_eq!(hash(&snapshots.export).unwrap(), export);
    }

    #[test]
    fn core03d_pending_receipt_blocks_startup_until_explicit_recovery() {
        let fixture = Fixture::new("core03d-pending");
        let active = fixture.db();
        let base = Files::lock(&active).unwrap();
        offline(&base, StorageAction::InitializeV3).unwrap();
        let files = V3Files::new(&base).unwrap();
        let expected = hash(&active).unwrap();
        let mut receipt = files.read_receipt().unwrap().unwrap();
        receipt.phase = Phase::Initialize;
        receipt.prepared = Some(expected.clone());
        files.write_receipt(&receipt, true).unwrap();
        assert!(startup(&base).is_err());
        offline(&base, StorageAction::RecoverV3).unwrap();
        assert!(matches!(startup(&base), Ok(Startup::Relational(_))));
        assert_eq!(hash(&active).unwrap(), expected);
    }
}
