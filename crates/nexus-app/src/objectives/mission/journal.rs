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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Financial {
    Neutral,
    Receipt,
    Fuel(u64),
    Service(u64),
    Unresolved,
}

impl Financial {
    fn classify(name: &str, line: &str, event: &Event, itemized: bool) -> Self {
        match event {
            Event::SellOrganicData(_) if itemized => Self::Receipt,
            Event::SellExplorationData(s) if s.total_earnings > 0 => Self::Receipt,
            Event::MultiSellExplorationData(s) if s.total_earnings > 0 => Self::Receipt,
            Event::RefuelAll(f) | Event::RefuelPartial(f) => {
                serde_json::from_str::<serde_json::Value>(line).ok()
                    .and_then(|row| row["Cost"].as_u64())
                    .filter(|amount| u64::try_from(f.cost) == Ok(*amount))
                    .map_or(Self::Unresolved, Self::Fuel)
            }
            _ if credit_neutral(name) => Self::Neutral,
            _ => service_cost(name, line).map_or(Self::Unresolved, Self::Service),
        }
    }
}

pub struct Observation {
    pub cursor: Cursor,
    pub scoped: bool,
    pub at: Timestamp,
    pub event: Event,
    pub financial: Financial,
    pub unowned: bool,
    pub organic_sale: bool,
    pub itemized_sale: bool,
    pub cartographic_sale: bool,
    pub cargo_uncertainty: bool,
    system: u64,
    sampling_boundary: bool,
}

impl Observation {
    pub(super) fn system(&self) -> u64 { self.system }

    pub fn may_add_organic_reward(&self) -> bool {
        matches!(&self.event, Event::ScanOrganic(scan)
            if !matches!(scan.scan_type.as_str(), "Log" | "Sample"))
    }

    pub fn may_remove_organic_reward(&self) -> bool {
        self.organic_sale || matches!(self.event, Event::Died(_))
    }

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
            folded: vec![], commerce: None,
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
            todo.push((*entry, index.belongs_to(entry, fid), index.owner(entry).is_none()));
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
    for (entry, scoped, unowned) in pending.into_iter().skip(1) {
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
            "RefuelAll" | "RefuelPartial" if has_nonnegative_cost(&line) =>
                Event::parse(name, &line).unwrap_or(Event::Other),
            "Touchdown" if has_body_id(&line, "BodyID") => Event::parse(name, &line).unwrap_or(Event::Other),
            "SellExplorationData" | "MultiSellExplorationData" => Event::parse(name, &line).unwrap_or(Event::Other),
            "Cargo" | "CargoTransfer" | "CargoDepot" | "Undocked" | "Died" | "SellOrganicData" | "MarketBuy" | "MarketSell" | "MiningRefined"
            | "Docked" | "LoadGame" | "Loadout" | "SupercruiseEntry" | "SupercruiseExit" | "CollectCargo" | "EjectCargo" => Event::parse(name, &line).unwrap_or(Event::Other),
            _ => Event::Other,
        };
        let organic_sale = name == "SellOrganicData";
        let itemized_sale = organic_sale && sale_has_required_fields(&line);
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
            unowned,
            organic_sale,
            itemized_sale,
            cartographic_sale: matches!(name, "SellExplorationData" | "MultiSellExplorationData"),
            cargo_uncertainty: matches!(name,
                "Died" | "Resurrect" | "ShipyardSwap" | "ShipyardBuy"
                | "ColonisationContribution")
                || matches!(name, "CargoDepot" | "Cargo" | "CargoTransfer" | "MarketBuy" | "MarketSell" | "MiningRefined" | "LoadGame" | "Loadout" | "CollectCargo" | "EjectCargo"
                   | "SupercruiseEntry" | "SupercruiseExit")
                   && matches!(event, Event::Other),
            financial: Financial::classify(name, &line, &event, itemized_sale),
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

fn has_nonnegative_cost(line: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(line).ok()
        .and_then(|value| value["Cost"].as_u64())
        .is_some()
}

// A debit without a link to this mission makes cost coverage unknown. Use only
// journal events that describe observations or free actions for zero coverage.
fn service_cost(name: &str, line: &str) -> Option<u64> {
    if !matches!(name, "Repair" | "RepairAll" | "RestockVehicle" | "BuyAmmo" | "ShipyardTransfer") {
        return None;
    }
    let row: serde_json::Value = serde_json::from_str(line).ok()?;
    row[if name == "ShipyardTransfer" { "TransferPrice" } else { "Cost" }].as_u64()
}

// Only explicitly recognized free actions and observations belong here.
fn credit_neutral(name: &str) -> bool {
    matches!(name,
        "Music" | "ReceiveText" | "SendText" | "FSSBodySignals" | "FSSSignalDiscovered"
        | "Friends" | "SquadronStartup" | "Progress" | "Rank" | "Reputation" | "Statistics"
        | "EngineerProgress" | "Powerplay" | "Materials" | "Cargo" | "Missions" | "Passengers"
        | "LoadoutEquipModule" | "LoadoutRemoveModule" | "ShipLocker" | "Backpack" | "SuitLoadout"
        | "SwitchSuitLoadout" | "StoredModules" | "StoredShips" | "Market" | "Outfitting" | "Shipyard"
        | "ApproachSettlement" | "NavBeaconScan" | "ReservoirReplenished" | "HeatWarning"
        | "HeatDamage" | "HullDamage" | "ShieldState" | "UnderAttack" | "ShipTargeted"
        | "SRVHandbrake" | "LaunchVessel" | "LaunchSRV" | "DockSRV" | "VehicleSwitch" | "SurfaceSignalsFound"
        | "MaterialCollected" | "MaterialDiscovered" | "MaterialDiscarded" | "Screenshot"
        | "Scanned" | "JetConeBoost" | "DockingCancelled" | "DockingDenied" | "DockingTimeout"
        | "Continued" | "NewCommander" | "Fileheader" | "Commander" | "LoadGame" | "Loadout" | "Shutdown"
        | "NavRoute" | "NavRouteClear" | "Location" | "FSDJump" | "StartJump" | "FSDTarget" | "FuelScoop"
        | "SupercruiseEntry" | "SupercruiseExit" | "DiscoveryScan" | "FSSDiscoveryScan"
        | "FSSAllBodiesFound" | "Scan" | "ScanBaryCentre" | "SAAScanComplete"
        | "SAASignalsFound" | "ApproachBody" | "LeaveBody" | "Touchdown" | "Liftoff"
        | "Embark" | "Disembark" | "ScanOrganic" | "CodexEntry" | "Died"
        | "DockingRequested" | "DockingGranted" | "Docked" | "Undocked"
        | "ShipyardSwap" | "GameModeChange" | "CarrierLocation" | "SquadronStartupComplete"
    )
}

fn sale_has_required_fields(line: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(line).ok().is_some_and(|sale| {
        sale["MarketID"].as_u64().is_some_and(|id| id > 0)
            && sale["BioData"].as_array().is_some_and(|rows| !rows.is_empty() && rows.iter().all(|row| {
                row["Species"].as_str().is_some_and(|species| !species.is_empty())
                    && row["Value"].as_i64().is_some_and(|value| value >= 0)
                    && row["Bonus"].as_i64().is_some_and(|bonus| bonus >= 0)
            }))
    })
}

/// Reconstruct from the durable commander journal. Each session transition
/// must pass the same identity, shutdown, header and byte checks as execution.
#[cfg(test)]
pub(in crate::objectives) fn empty_biology(
    shared: &RwLock<JournalIndex>, source: &Path, generation: u64, fid: &str, activation: &Cursor,
) -> bool {
    inventory_clear_for(shared, source, generation, fid, activation, None)
}

#[derive(serde::Serialize,serde::Deserialize)]
struct Balance {
    cursor: Cursor,
    held: Vec<nexus_model::exobio::BioRecord>,
    last_sale: Option<Timestamp>,
}

pub(in crate::objectives) fn inventory_clear_for(
    shared: &RwLock<JournalIndex>,
    source: &Path,
    generation: u64,
    fid: &str,
    activation: &Cursor,
    collection: Option<&super::Collection>,
) -> bool {
    inventory_with_store(shared, source, generation, fid, activation, collection, crate::archive::connection())
}

pub(super) fn inventory_with_store(
    shared: &RwLock<JournalIndex>,
    source: &Path,
    generation: u64,
    fid: &str,
    activation: &Cursor,
    collection: Option<&super::Collection>,
    db: Option<rusqlite::Connection>,
) -> bool {
    let owner=crate::archive::owner(fid,&source.to_string_lossy());
    let saved=db.as_ref().and_then(|db|db.query_row(
        "SELECT checkpoint FROM balances WHERE owner=?",[&owner],|r|r.get::<_,Vec<u8>>(0)).ok())
        .and_then(|bytes|serde_json::from_slice::<Balance>(&bytes).ok())
        .filter(|b|b.cursor.valid() && b.cursor.order()<=activation.order() &&
            after(shared,source,generation,fid,&b.cursor).is_some());
    let marker = || {
        let index = shared.read();
        if index.source_generation != generation {
            return None;
        }
        let latest = index.entries.last()?;
        let path = index.files.get(latest.file as usize)?.clone();
        if path != source.join(&activation.segment) || latest.offset != activation.offset {
            return None;
        }
        let marker = *index.entries.iter().rev()
            .find(|entry| index.belongs_to(entry, fid)
                && matches!(index.name(entry.name), "Died" | "NewCommander"))?;
        let marker_path = index.files.get(marker.file as usize)?.clone();
        Some((marker, marker_path, index.file_identity(marker.file)?.bytes(), index.line_reader()))
    };
    // A saved position older than a later validated loss is no longer the
    // best anchor, especially when the preceding journal was truncated.
    let saved=saved.filter(|b|marker().is_none_or(|(entry,path,_,_)|{
        path.file_name().and_then(|x|x.to_str()).is_some_and(|name|
            (name,entry.offset)<=(b.cursor.segment.as_str(),b.cursor.offset))
    }));
    let mut inventory=nexus_model::exobio::ExoBio::default();
    let mut last_sale=None;
    let mut cursor=if let Some(saved)=saved {
        inventory.unsold=saved.held;
        last_sale=saved.last_sale;
        saved.cursor
    }else{
        let Some((marker,path,identity,mut reader))=marker() else{return false};
        let anchor=entry_line(&mut reader,&marker).and_then(|line|{
            let (_,name)=nexus_journal::raw::scan_line(&line)?;
            match Event::parse(name,&line).ok()?{
                Event::Died(_)=>{}
                Event::NewCommander(c) if c.fid==fid && !c.name.is_empty()=>{}
                _=>return None,
            }
            VerifiedSegment::open(path,identity)?.cursor(&marker,&line)
        });
        let Some(anchor)=anchor else{return false};anchor
    };
    let clear = |inventory: &nexus_model::exobio::ExoBio| {
        inventory.unsold.iter().all(|sample| collection.is_some_and(|scope| {
            scope.species.iter().all(|name| !super::Collection::matches(name, &sample.species_symbol))
        }))
    };
    loop {
        if cursor == *activation {
            let proven=clear(&inventory);
            if let Some(db)=&db {
                let snapshot=Balance{cursor,held:inventory.unsold,last_sale};
                let Ok(payload)=serde_json::to_vec(&snapshot) else{return false};
                if db.execute("INSERT INTO balances VALUES(?,?) ON CONFLICT(owner) DO UPDATE SET checkpoint=excluded.checkpoint",
                    rusqlite::params![owner,payload]).is_err(){return false;}
            }
            return proven;
        }
        let Some(batch) = after(shared, source, generation, fid, &cursor) else { return false };
        for event in batch.events {
            if event.cursor.order() > activation.order() {
                return false;
            }
            if event.unowned && (event.may_add_organic_reward() || event.may_remove_organic_reward()) {
                return false;
            }
            if event.scoped && matches!(event.event,Event::Died(_)){
                inventory.on_death();last_sale=None;
            }else if event.scoped && event.organic_sale {
                let Event::SellOrganicData(sale) = &event.event else { return false };
                if !event.itemized_sale || last_sale.is_some_and(|at| at >= event.at)
                    || !inventory_sale_matches(&inventory, sale)
                {
                    return false;
                }
                inventory.on_sell(sale, event.at);
                last_sale = Some(event.at);
            } else if event.scoped && event.may_add_organic_reward() {
                let Event::ScanOrganic(scan) = &event.event else { return false };
                if scan.scan_type != "Analyse" || scan.system_address == 0
                    || scan.system_address != event.system() || scan.species.is_empty()
                {
                    return false;
                }
                if !inventory.unsold.iter().any(|s|s.ts==event.at && s.system_address==scan.system_address
                    && s.body_id==scan.body && s.species_symbol==scan.species && s.variant_symbol==scan.variant){
                    inventory.on_scan_organic(scan, event.at, None, "", "", false);
                }
            }
            cursor = event.cursor;
            if cursor == *activation {
                break;
            }
        }
        if !batch.more && cursor != *activation {return false;}
    }
}

fn inventory_sale_matches(
    inventory: &nexus_model::exobio::ExoBio,
    sale: &nexus_journal::events::SellOrganicData,
) -> bool {
    let mut samples = inventory.unsold.iter().collect::<Vec<_>>();
    let mut proceeds = inventory.sold_total;
    // Resolve explicit variants first. A species-only remainder is
    // unambiguous when the receipt consumes every remaining variant.
    let mut rows = sale.bio_data.iter().collect::<Vec<_>>();
    rows.sort_by_key(|row| row.variant.is_none());
    for (i, row) in rows.iter().enumerate() {
        if row.value<0 || row.bonus<0 || row.species.is_empty() { return false; }
        // A partial species-only sale cannot identify which variant remains.
        if row.variant.is_none() {
            let mut eligible=samples.iter().filter(|s|s.species_symbol==row.species);
            if let Some(first)=eligible.next() && eligible.any(|s|s.variant_symbol!=first.variant_symbol)
                && samples.iter().filter(|s|s.species_symbol==row.species).count()
                    !=rows[i..].iter().filter(|r|r.species==row.species).count() {
                return false;
            }
        }
        let Some(total) = proceeds.checked_add(row.value).and_then(|value| value.checked_add(row.bonus))
            else { return false };
        proceeds = total;
        let Some(index) = samples.iter().position(|sample| {
            row.species == sample.species_symbol
                && row.variant.as_ref().is_none_or(|variant| sample.variant_symbol.as_ref() == Some(variant))
        }) else { return false };
        samples.swap_remove(index);
    }
    true
}

#[test]
fn financial_evidence_is_explicit() {
    assert!(!credit_neutral("UnexpectedFutureEvent"));
    assert!(!credit_neutral("MarketBuy"));
    assert_eq!(service_cost("Repair", r#"{"Cost":-1}"#), None);
    assert_eq!(service_cost("Repair", r#"{"Cost":45}"#), Some(45));
}
