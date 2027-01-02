use std::path::{Path, PathBuf};
use zeroize::Zeroizing;

use super::{Endpoint, Error, Payload, Reading, Scope};
use std::collections::HashMap;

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

    pub(super) fn read_snapshots(&self, scope: &Scope) -> Result<HashMap<Endpoint, Reading>, Error> {
        use std::io::Read as _;
        let snapshot = self.0.with_extension("snapshots");
        let file = match std::fs::File::open(snapshot) {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(HashMap::new()),
            Err(_) => return Err(Error::Credential),
        };
        let mut sealed = String::new();
        file.take(16_777_217)
            .read_to_string(&mut sealed)
            .map_err(|_| Error::Credential)?;
        if sealed == DISCONNECTED {
            return Ok(HashMap::new());
        }
        if sealed.len() > 16_777_216 || !sealed.starts_with("dpapi:") {
            return Err(Error::Credential);
        }
        let plain = Zeroizing::new(crate::secrets::open(&sealed));
        let (binding, snapshots): (String, HashMap<Endpoint, Reading>) =
            serde_json::from_str(&plain).map_err(|_| Error::Malformed)?;
        if binding != scope.binding {
            return Err(Error::Identity);
        }
        for (endpoint, reading) in &snapshots {
            if let Some(obs) = &reading.observation {
                match (endpoint, &obs.payload) {
                    (Endpoint::Profile, Payload::Profile(p)) => {
                        if !p.commander_name().eq_ignore_ascii_case(&scope.commander) {
                            return Err(Error::Identity);
                        }
                    }
                    (Endpoint::Directory, Payload::Directory(_))
                    | (Endpoint::Market, Payload::Market(_))
                    | (Endpoint::Shipyard, Payload::Shipyard(_))
                    | (Endpoint::Carrier, Payload::Carrier(_)) => {}
                    _ => return Err(Error::Malformed),
                }
            }
        }
        Ok(snapshots)
    }

    fn write_snapshots(
        &self,
        scope: &Scope,
        snapshots: &HashMap<Endpoint, Reading>,
    ) -> Result<(), Error> {
        let plain = Zeroizing::new(
            serde_json::to_string(&(&scope.binding, snapshots)).map_err(|_| Error::Malformed)?,
        );
        if plain.len() > 8_388_608 {
            return Err(Error::TooLarge);
        }
        let sealed = crate::secrets::seal(&plain).map_err(|_| Error::Credential)?;
        if !sealed.starts_with("dpapi:") {
            return Err(Error::Credential);
        }
        Self(self.0.with_extension("snapshots")).replace(&sealed)
    }

    fn replace(&self, sealed: &str) -> Result<(), Error> {
        use std::io::Write as _;
        let mut tmp = self.0.as_os_str().to_owned();
        tmp.push(".tmp");
        let tmp = PathBuf::from(tmp);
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

/// A single FIFO for this profile. Work already accepted for a scope finishes before
/// a later disconnect or load, even when the UI has retired its reply.
pub(super) struct Worker {
    requests: Option<crossbeam_channel::Sender<Request>>,
    thread: Option<std::thread::JoinHandle<()>>,
    pub(super) replies: crossbeam_channel::Receiver<(u64, Reply)>,
}

pub(super) enum Operation {
    Load,
    Save(Zeroizing<String>),
    Clear(Option<Error>),
    ReadSnapshots,
    WriteSnapshots(HashMap<Endpoint, Reading>),
}

pub(super) enum Reply {
    Loaded(Result<Stored, Error>),
    Saved(Result<(), Error>),
    Cleared(Result<(), Error>, Option<Error>),
    Snapshots(Result<HashMap<Endpoint, Reading>, Error>),
    SnapshotsWritten(Result<(), Error>),
}

struct Request {
    generation: u64,
    scope: Scope,
    op: Operation,
    ctx: egui::Context,
}

impl Worker {
    pub(super) fn start(profile: PathBuf) -> Result<Self, Error> {
        let (requests, rx) = crossbeam_channel::unbounded::<Request>();
        let (tx, replies) = crossbeam_channel::unbounded();
        let thread = std::thread::Builder::new()
            .name("frontier-credentials".into())
            .spawn(move || {
                for Request {
                    generation,
                    scope,
                    op,
                    ctx,
                } in rx
                {
                    let store = Store::new(&profile, &scope);
                    let reply = match op {
                        Operation::Load => Reply::Loaded(store.load(&scope)),
                        Operation::Save(refresh) => Reply::Saved(store.save(&scope, &refresh)),
                        Operation::Clear(reason) => {
                            let result = store.disconnect();
                            let cleared =
                                Store(store.0.with_extension("snapshots")).replace(DISCONNECTED);
                            Reply::Cleared(result.and(cleared), reason)
                        }
                        Operation::ReadSnapshots => Reply::Snapshots(store.read_snapshots(&scope)),
                        Operation::WriteSnapshots(snapshots) => {
                            Reply::SnapshotsWritten(store.write_snapshots(&scope, &snapshots))
                        }
                    };
                    let _ = tx.send((generation, reply));
                    ctx.request_repaint();
                }
            })
            .map_err(|_| Error::Credential)?;
        Ok(Self {
            requests: Some(requests),
            thread: Some(thread),
            replies,
        })
    }

    pub(super) fn submit(
        &self,
        generation: u64,
        scope: Scope,
        op: Operation,
        ctx: &egui::Context,
    ) -> Result<(), Error> {
        self.requests
            .as_ref()
            .ok_or(Error::Credential)?
            .send(Request {
                generation,
                scope,
                op,
                ctx: ctx.clone(),
            })
            .map_err(|_| Error::Credential)
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        // The UI is closing. Finish accepted writes before releasing the profile instance lock.
        drop(self.requests.take());
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
