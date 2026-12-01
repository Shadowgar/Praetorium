use super::{Error, inconsistent_state, io_error, storage};
use std::fs::{self, OpenOptions};
use std::path::Path;

// Additional free space, beyond the files already on disk. The source-length
// term covers previously expanded files and page/journal copies.
pub(super) fn require_space(length: u64, available: u64) -> Result<(), Error> {
    let required = (2u64 << 30).saturating_add(length.saturating_mul(6));
    if available < required {
        return Err(storage(
            "Objective storage has insufficient free space. Free disk space and try again.",
        ));
    }
    Ok(())
}

pub(super) fn regular_file(path: &Path) -> Result<fs::Metadata, Error> {
    let meta = fs::symlink_metadata(path).map_err(io_error)?;
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;
        if meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return Err(inconsistent_state());
        }
    }
    if !meta.is_file() {
        return Err(storage(
            "Objective recovery requires a regular database file.",
        ));
    }
    Ok(meta)
}

pub(super) fn flush_file(path: &Path) -> Result<(), Error> {
    regular_file(path)?;
    OpenOptions::new()
        .write(true)
        .open(path)
        .and_then(|file| file.sync_all())
        .map_err(io_error)
}

// The profile lock serializes publishers. An existing destination is only
// replaced when the caller has verified it or identified it as scratch.
pub(super) fn publish(from: &Path, to: &Path, replace: bool) -> Result<(), Error> {
    if from == to || from.parent() != to.parent() {
        return Err(inconsistent_state());
    }
    flush_file(from)?;
    rename(from, to, replace)?;
    flush_file(to)?;
    #[cfg(unix)]
    fs::File::open(to.parent().ok_or_else(inconsistent_state)?)
        .and_then(|dir| dir.sync_all())
        .map_err(io_error)?;
    Ok(())
}

#[cfg(windows)]
pub(super) fn publish_initial(from: &Path, to: &Path) -> Result<(), Error> {
    publish(from, to, false)
}

#[cfg(unix)]
pub(super) fn publish_initial(from: &Path, to: &Path) -> Result<(), Error> {
    let parent = to.parent().ok_or_else(inconsistent_state)?;
    if from.parent() != Some(parent) {
        return Err(inconsistent_state());
    }
    flush_file(from)?;
    // A hard link publishes the verified inode atomically and fails if the
    // destination exists. Keep the canonical link durable before removing scratch.
    fs::hard_link(from, to).map_err(io_error)?;
    let dir = fs::File::open(parent).map_err(io_error)?;
    dir.sync_all().map_err(io_error)?;
    fs::remove_file(from).map_err(io_error)?;
    dir.sync_all().map_err(io_error)
}

#[cfg(unix)]
fn rename(from: &Path, to: &Path, replace: bool) -> Result<(), Error> {
    if !replace && super::exists(to)? {
        return Err(inconsistent_state());
    }
    fs::rename(from, to).map_err(io_error)
}

#[cfg(windows)]
fn rename(from: &Path, to: &Path, replace: bool) -> Result<(), Error> {
    use windows_sys::Win32::Storage::FileSystem::{
        MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH, MoveFileExW,
    };
    let from = wide(from)?;
    let to = wide(to)?;
    let flags = MOVEFILE_WRITE_THROUGH
        | if replace {
            MOVEFILE_REPLACE_EXISTING
        } else {
            0
        };
    // No COPY_ALLOWED. Both paths are in the same verified local NTFS directory.
    // SAFETY: both UTF-16 buffers are NUL terminated and live through the call.
    if unsafe { MoveFileExW(from.as_ptr(), to.as_ptr(), flags) } == 0 {
        return Err(io_error(std::io::Error::last_os_error()));
    }
    Ok(())
}

#[cfg(windows)]
fn wide(path: &Path) -> Result<Vec<u16>, Error> {
    use std::os::windows::ffi::OsStrExt;
    let mut wide: Vec<_> = path.as_os_str().encode_wide().collect();
    if wide.contains(&0) {
        return Err(inconsistent_state());
    }
    wide.push(0);
    Ok(wide)
}

#[cfg(windows)]
pub(super) fn free_space(parent: &Path) -> Result<u64, Error> {
    use std::ptr::null_mut;
    use windows_sys::Win32::Storage::FileSystem::{
        GetDriveTypeW, GetVolumeInformationW, GetVolumePathNameW,
    };
    let wide_parent = wide(parent)?;
    let mut root = vec![0u16; 32_768];
    let mut filesystem = [0u16; 32];
    // SAFETY: all input paths are NUL terminated; writable buffers use their
    // declared sizes. Optional unused outputs are null.
    unsafe {
        if GetVolumePathNameW(wide_parent.as_ptr(), root.as_mut_ptr(), root.len() as u32) == 0 {
            return Err(io_error(std::io::Error::last_os_error()));
        }
        // DRIVE_FIXED is 3. Reject remote and removable volumes.
        if GetDriveTypeW(root.as_ptr()) != 3
            || GetVolumeInformationW(
                root.as_ptr(),
                null_mut(),
                0,
                null_mut(),
                null_mut(),
                null_mut(),
                filesystem.as_mut_ptr(),
                filesystem.len() as u32,
            ) == 0
            || !filesystem.starts_with(&[78, 84, 70, 83, 0])
        // NTFS
        {
            return Err(storage(
                "Windows objective recovery requires a local NTFS volume.",
            ));
        }
    }
    available_space(parent)
}

#[cfg(windows)]
pub(super) fn available_space(parent: &Path) -> Result<u64, Error> {
    use std::ptr::null_mut;
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    let parent = wide(parent)?;
    let mut available = 0;
    // SAFETY: the input is NUL terminated and available is writable.
    if unsafe { GetDiskFreeSpaceExW(parent.as_ptr(), &mut available, null_mut(), null_mut()) } == 0
    {
        return Err(io_error(std::io::Error::last_os_error()));
    }
    Ok(available)
}

#[cfg(unix)]
pub(super) use free_space as available_space;

#[cfg(unix)]
pub(super) fn free_space(parent: &Path) -> Result<u64, Error> {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;
    let path = CString::new(parent.as_os_str().as_bytes()).map_err(|_| inconsistent_state())?;
    let mut info = std::mem::MaybeUninit::<libc::statvfs>::uninit();
    // SAFETY: path is NUL terminated and info is initialized on success.
    unsafe {
        if libc::statvfs(path.as_ptr(), info.as_mut_ptr()) != 0 {
            return Err(io_error(std::io::Error::last_os_error()));
        }
        let info = info.assume_init();
        Ok((info.f_bavail as u64).saturating_mul(info.f_frsize as u64))
    }
}
