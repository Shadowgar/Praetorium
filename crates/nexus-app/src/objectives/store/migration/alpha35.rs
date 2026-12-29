//! Offline fallback on an isolated sibling. The original profile stays authoritative.
use super::*;

fn contents(dir: &Path, root: &Path, files: &mut Vec<(PathBuf, String)>) -> Result<(), Error> {
    for entry in fs::read_dir(dir).map_err(io_error)? {
        let path = entry.map_err(io_error)?.path();
        let meta = fs::symlink_metadata(&path).map_err(io_error)?;
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            if meta.file_attributes() & 0x400 != 0 {
                return Err(storage("A profile reparse point prevents a safe copy."));
            }
        }
        if meta.is_symlink() {
            return Err(storage("A profile link prevents a safe copy."));
        }
        if meta.is_dir() {
            contents(&path, root, files)?;
            continue;
        }
        if path == root.join("instance.lock") {
            continue;
        }
        if !meta.is_file() {
            return Err(storage("Unexpected profile object."));
        }
        let name = path.to_string_lossy();
        if ["-wal", "-shm", "-journal"].iter().any(|s| name.ends_with(s)) {
            return Err(storage(
                "Close the application and recover pending database writes first.",
            ));
        }
        let relative = path.strip_prefix(root).map_err(|_| inconsistent_state())?;
        files.push((relative.to_path_buf(), hash(&path)?));
    }
    files.sort();
    Ok(())
}

pub(super) fn prepare(profile: &Path) -> Result<&'static str, Error> {
    let active = profile.join(OBJECTIVE_DB);
    let files = Files::new(&active)?;
    let staging = suffixed(profile, ".alpha35-preparing")?;
    let target = suffixed(profile, ".alpha35-fallback")?;
    if staging.try_exists().map_err(io_error)? || target.try_exists().map_err(io_error)? {
        return Err(storage(
            "Fallback or unfinished copy exists. Preserve it separately before retrying.",
        ));
    }
    let mut inventory = vec![];
    contents(profile, profile, &mut inventory)?;
    let total = inventory
        .iter()
        .try_fold(0u64, |n, (rel, _)| -> Result<u64, Error> {
            n.checked_add(fs::metadata(profile.join(rel)).map_err(io_error)?.len())
                .ok_or_else(inconsistent_state)
        })?;
    disk::require_space(
        files.largest_file()?,
        disk::available_space(profile)?.saturating_sub(total),
    )?;
    fs::create_dir(&staging).map_err(io_error)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&staging, fs::Permissions::from_mode(0o700)).map_err(io_error)?;
    }
    let _lock = crate::lock_instance(&staging).ok_or_else(inconsistent_state)?;
    for (rel, digest) in &inventory {
        let path = staging.join(rel);
        fs::create_dir_all(path.parent().ok_or_else(inconsistent_state)?).map_err(io_error)?;
        let mut out = create_private(&path)?;
        io::copy(&mut File::open(profile.join(rel)).map_err(io_error)?, &mut out).map_err(io_error)?;
        out.sync_all().map_err(io_error)?;
        drop(out);
        if hash(&path)? != *digest {
            return Err(inconsistent_state());
        }
    }
    let copy = staging.join(OBJECTIVE_DB);
    let projected = Files::new(&copy)?;
    v3::offline(&projected, StorageAction::RollbackV3)?;
    drop(v3::startup(&projected)?);
    let mut after = vec![];
    contents(profile, profile, &mut after)?;
    if after != inventory {
        return Err(storage(
            "Source changed during fallback preparation. Keep the original profile.",
        ));
    }
    drop(_lock);
    if target.try_exists().map_err(io_error)? {
        return Err(inconsistent_state());
    }
    fs::rename(&staging, &target).map_err(io_error)?;
    Ok(
        "Isolated .alpha35-fallback sibling prepared. Newer missions remain in the original and retained V3 generation. Keep profiles separate. Changes do not merge.",
    )
}
