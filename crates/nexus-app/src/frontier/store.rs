use std::path::{Path, PathBuf};
use zeroize::Zeroizing;

use super::{Error, Scope};

const DISCONNECTED: &str = "disconnected";

pub(super) enum Stored {
    Missing,
    Disconnected,
    Refresh(Zeroizing<String>),
}

pub(super) struct Store(PathBuf);

impl Store {
    pub(super) fn new(profile: &Path, scope: &Scope) -> Self {
        Self(profile.join(format!("frontier-{}.credential", scope.binding)))
    }

    pub(super) fn load(&self, scope: &Scope) -> Result<Stored, Error> {
        use std::io::Read as _;
        let file = match std::fs::File::open(&self.0) {
            Ok(file) => file,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Stored::Missing),
            Err(_) => return Err(Error::Credential),
        };
        let mut sealed = String::new();
        file.take(65_537)
            .read_to_string(&mut sealed)
            .map_err(|_| Error::Credential)?;
        if sealed == DISCONNECTED {
            return Ok(Stored::Disconnected);
        }
        if sealed.len() > 65_536 || !sealed.starts_with("dpapi:") {
            return Err(Error::Credential);
        }
        let plain = Zeroizing::new(crate::secrets::open(&sealed));
        let refresh = plain
            .strip_prefix(&scope.binding)
            .and_then(|s| s.strip_prefix('\n'))
            .filter(|s| {
                !s.is_empty() && s.len() <= 16_384 && s.bytes().all(|b| b.is_ascii_graphic())
            })
            .ok_or(Error::Credential)?;
        Ok(Stored::Refresh(Zeroizing::new(refresh.to_owned())))
    }

    pub(super) fn save(&self, scope: &Scope, refresh: &str) -> Result<(), Error> {
        let plain = Zeroizing::new(format!("{}\n{refresh}", scope.binding));
        let sealed = crate::secrets::seal(&plain).map_err(|_| Error::Credential)?;
        if !sealed.starts_with("dpapi:") {
            return Err(Error::Credential);
        }
        self.replace(&sealed)
    }

    pub(super) fn disconnect(&self) -> Result<(), Error> {
        self.replace(DISCONNECTED)
    }

    fn replace(&self, sealed: &str) -> Result<(), Error> {
        use std::io::Write as _;
        let tmp = self.0.with_extension("tmp");
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .open(&tmp)
            .map_err(|_| Error::Credential)?;
        file.write_all(sealed.as_bytes())
            .and_then(|_| file.sync_all())
            .map_err(|_| Error::Credential)?;
        drop(file);
        std::fs::rename(tmp, &self.0).map_err(|_| Error::Credential)
    }
}
