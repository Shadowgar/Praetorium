use super::{Cursor, Evidence, Kind, Observed, Target, Task};
use nexus_journal::index::JournalLineReader;
use nexus_journal::paths::parse_journal_file_name;
use nexus_journal::watcher::file_identity;
use nexus_journal::{Event, IndexEntry, JournalIndex, Timestamp, list_journal_files};
use parking_lot::RwLock;
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

const BATCH: usize = 128;
pub const MAX_LINE: u32 = 1024 * 1024;

pub struct Observation {
    pub cursor: Cursor,
    pub scoped: bool,
    at: Timestamp,
    event: Event,
    system: u64,
    sampling_boundary: bool,
}

impl Observation {
    pub fn organic(&self) -> bool {
        matches!(self.event, Event::ScanOrganic(_))
    }

    pub fn breaks_sampling(&self) -> bool {
        !self.scoped || self.sampling_boundary
    }

    pub fn evidence(&self, target: &Target, task: Task) -> Option<Evidence> {
        if !self.scoped || self.system == 0 {
            return None;
        }
        let mut observation = Observed {
            system: self.system,
            body: None,
            species: None,
            variant: None,
        };
        let kind = match (task, &self.event) {
            (
                Task::Arrive,
                Event::Location(arrival) | Event::FSDJump(arrival) | Event::CarrierJump(arrival),
            ) if arrival.star_system == target.system && arrival.system_address == self.system => {
                Kind::Arrival
            }
            (Task::Survey, Event::Scan(scan))
                if scan.star_system == target.system
                    && scan.body_name == target.body
                    && scan.system_address == self.system
                    && matches!(scan.scan_type.as_str(), "Detailed" | "Basic" | "AutoScan") =>
            {
                observation.body = Some(scan.body_id);
                Kind::Scan
            }
            (Task::Map, Event::SAAScanComplete(scan))
                if scan.body_name == target.body && scan.system_address == self.system =>
            {
                observation.body = Some(scan.body_id);
                Kind::Mapping
            }
            (Task::Sample, Event::ScanOrganic(scan)) if scan.system_address == self.system => {
                observation.body = Some(scan.body);
                observation.species = Some(scan.species.clone());
                observation.variant = scan.variant.clone();
                match scan.scan_type.as_str() {
                    "Log" => Kind::Log,
                    "Sample" => Kind::Sample,
                    "Analyse" => Kind::Analyse,
                    _ => return None,
                }
            }
            _ => return None,
        };
        Some(Evidence {
            locator: self.cursor.clone(),
            at: self.at,
            kind,
            observation,
        })
    }
}

struct VerifiedSegment {
    name: String,
    identity: [u8; 16],
    prefix: [u8; 32],
    handle: File,
    size: u64,
}

impl VerifiedSegment {
    fn open(path: PathBuf, identity: [u8; 16]) -> Option<Self> {
        let name = path.file_name()?.to_str()?.to_owned();
        let (_, part) = parse_journal_file_name(&name)?;
        if !std::fs::symlink_metadata(&path).ok()?.file_type().is_file() {
            return None;
        }
        let mut handle = File::open(&path).ok()?;
        if file_identity(&handle).ok()?.bytes() != identity {
            return None;
        }
        let size = handle.metadata().ok()?.len();
        let mut header = Vec::new();
        BufReader::new((&mut handle).take(4096))
            .read_until(b'\n', &mut header)
            .ok()?;
        if header.pop() != Some(b'\n') {
            return None;
        }
        if header.last() == Some(&b'\r') {
            header.pop();
        }
        let line = std::str::from_utf8(&header).ok()?;
        let (_, "Fileheader") = nexus_journal::raw::scan_line(line)? else {
            return None;
        };
        let Event::Fileheader(header_event) = Event::parse("Fileheader", line).ok()? else {
            return None;
        };
        if header_event.part != part || part == 0 {
            return None;
        }
        let prefix = nexus_update::sha256_bytes(&[line.as_bytes()]);
        Some(Self {
            name,
            identity,
            prefix,
            handle,
            size,
        })
    }

    fn cursor(&mut self, entry: &IndexEntry, line: &str) -> Option<Cursor> {
        let end_of_text = entry.offset.checked_add(u64::from(entry.len))?;
        self.handle.seek(SeekFrom::Start(end_of_text)).ok()?;
        let mut byte = [0];
        self.handle.read_exact(&mut byte).ok()?;
        let end = match byte[0] {
            b'\n' => end_of_text.checked_add(1)?,
            b'\r' => {
                self.handle.read_exact(&mut byte).ok()?;
                (byte[0] == b'\n').then_some(end_of_text.checked_add(2)?)?
            }
            _ => return None,
        };
        let digest = nexus_update::sha256_bytes(&[line.as_bytes()]);
        Some(Cursor {
            segment: self.name.clone(),
            identity: self.identity,
            prefix: self.prefix,
            offset: entry.offset,
            len: entry.len,
            end,
            digest,
            coverage: entry.coverage,
        })
    }

    fn followed_by(&self, next: &Self, line: &str) -> Option<()> {
        let (started, part) = parse_journal_file_name(&self.name)?;
        let (next_started, next_part) = parse_journal_file_name(&next.name)?;
        let (_, kind) = nexus_journal::raw::scan_line(line)?;
        if self.identity == next.identity || self.prefix == next.prefix {
            return None;
        }
        if started == next_started && part.checked_add(1) == Some(next_part) && kind == "Continued"
        {
            let continued: serde_json::Value = serde_json::from_str(line).ok()?;
            (continued.get("Part")?.as_u64()? == u64::from(next_part)).then_some(())
        } else {
            (started < next_started && next_part == 1 && kind == "Shutdown").then_some(())
        }
    }
}

fn entry_line(reader: &mut JournalLineReader, entry: &IndexEntry) -> Option<String> {
    (entry.len > 0 && entry.len <= MAX_LINE).then_some(())?;
    reader.read_line(entry)
}

pub fn boundary(
    shared: &RwLock<JournalIndex>,
    source: &Path,
    generation: u64,
    fid: &str,
) -> Option<Cursor> {
    let (entry, path, identity, mut reader) = {
        let index = shared.read();
        if index.source_generation != generation {
            return None;
        }
        let entry = *index.entries.last()?;
        if !index.belongs_to(&entry, fid) {
            return None;
        }
        let path = index.files.get(entry.file as usize)?.clone();
        (
            entry,
            path,
            index.file_identity(entry.file)?.bytes(),
            index.line_reader(),
        )
    };
    let latest = list_journal_files(source).ok()?.pop()?;
    if latest.path != path || path.parent() != Some(source) {
        return None;
    }
    let mut segment = VerifiedSegment::open(path, identity)?;
    let boundary = segment.cursor(&entry, &entry_line(&mut reader, &entry)?)?;
    // Exclude all bytes already on disk. A lagging watcher or an unfinished
    // journal line has no verified cut and the commander can retry once caught up.
    (boundary.end == segment.handle.metadata().ok()?.len()).then_some(boundary)
}

pub struct Batch {
    pub events: Vec<Observation>,
    pub more: bool,
}

pub fn after(
    shared: &RwLock<JournalIndex>,
    source: &Path,
    generation: u64,
    fid: &str,
    cursor: &Cursor,
) -> Option<Batch> {
    let (anchor, pending, segments, mut reader, more) = {
        let index = shared.read();
        if index.source_generation != generation {
            return None;
        }
        let path = source.join(&cursor.segment);
        let file = u32::try_from(
            index
                .files
                .iter()
                .position(|candidate| *candidate == path)?,
        )
        .ok()?;
        let anchor = index
            .entries
            .binary_search_by_key(&(file, cursor.offset), |entry| (entry.file, entry.offset))
            .ok()?;
        let entry = index.entries[anchor];
        let pending = &index.entries[anchor + 1..];
        let mut segments = Vec::new();
        let mut todo = Vec::new();
        for entry in std::iter::once(&entry).chain(pending.iter().take(BATCH)) {
            if segments
                .last()
                .is_none_or(|(file, _, _)| *file != entry.file)
            {
                let path = index.files.get(entry.file as usize)?;
                if path.parent() != Some(source) {
                    return None;
                }
                segments.push((
                    entry.file,
                    path.clone(),
                    index.file_identity(entry.file)?.bytes(),
                ));
            }
            todo.push((*entry, index.belongs_to(entry, fid)));
        }
        (
            entry,
            todo,
            segments,
            index.line_reader(),
            pending.len() > BATCH,
        )
    };
    let mut segments = segments.into_iter();
    let (_, path, identity) = segments.next()?;
    let mut segment = VerifiedSegment::open(path, identity)?;
    let mut previous_line = entry_line(&mut reader, &anchor)?;
    let mut previous = segment.cursor(&anchor, &previous_line)?;
    if previous != *cursor {
        return None;
    }
    let mut previous_file = anchor.file;
    let mut events = Vec::new();
    for (entry, scoped) in pending.into_iter().skip(1) {
        if entry.file != previous_file {
            let (file, path, identity) = segments.next()?;
            if file != entry.file
                || file != previous_file.checked_add(1)?
                || previous.end != segment.size
                || entry.offset != 0
            {
                return None;
            }
            let successor = VerifiedSegment::open(path, identity)?;
            segment.followed_by(&successor, &previous_line)?;
            segment = successor;
            previous_file = file;
        } else if entry.offset != previous.end {
            return None;
        }
        let line = entry_line(&mut reader, &entry)?;
        let (_, name) = nexus_journal::raw::scan_line(&line)?;
        let event = match name {
            "Location" | "FSDJump" | "CarrierJump" => Event::parse(name, &line).ok()?,
            "Scan" | "SAAScanComplete" | "ScanOrganic" => {
                let event = nexus_journal::raw::parse_event_lenient(name, &line).ok()?;
                let key = if name == "ScanOrganic" {
                    "Body"
                } else {
                    "BodyID"
                };
                if !has_body_id(&line, key) {
                    return None;
                }
                event
            }
            _ => Event::Other,
        };
        let next = segment.cursor(&entry, &line)?;
        let prior = if entry.offset == 0 {
            [0; 32]
        } else {
            previous.coverage
        };
        if next.coverage
            != nexus_update::sha256_bytes(&[&prior, &entry.offset.to_be_bytes(), line.as_bytes()])
        {
            return None;
        }
        previous = next.clone();
        events.push(Observation {
            cursor: next,
            scoped,
            at: Timestamp(entry.ts),
            event,
            system: entry.system_address,
            sampling_boundary: matches!(name, "Shutdown" | "LoadGame" | "Died" | "Resurrect"),
        });
        previous_line = line;
    }
    Some(Batch { events, more })
}

fn has_body_id(line: &str, key: &str) -> bool {
    let fixed = nexus_journal::raw::sanitize_non_finite(line);
    serde_json::from_str::<serde_json::Value>(fixed.as_deref().unwrap_or(line))
        .ok()
        .and_then(|value| value.get(key)?.as_u64())
        .is_some_and(|id| u32::try_from(id).is_ok())
}
