use super::*;
use crate::objectives::store::{
    MissionContext, OBJECTIVE_DB, ProfileStore, Scope, StorageAction, offline,
};
use crate::objectives::tests::{Fixture, draft};
use crate::objectives::{Command, Criterion, Note, NoteKind};
use nexus_journal::index::IndexedObservation;
use nexus_journal::{JournalIndex, LineSource};
use parking_lot::RwLock;
use serde_json::{Value, json};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

const TIME: &str = "2026-12-03T17:00:00Z";
const SEGMENT: &str = "Journal.2026-12-03T170000.01.log";

struct Journal {
    path: PathBuf,
    observations: Vec<(&'static str, u64)>,
}

impl Journal {
    fn new(parent: &Path) -> Self {
        let dir = parent.join("journal");
        fs::create_dir(&dir).unwrap();
        let mut journal = Self {
            path: dir.join(SEGMENT),
            observations: Vec::new(),
        };
        journal.write("F100", 1, json!({"event":"Fileheader","part":1}));
        journal
    }

    fn write(&mut self, owner: &'static str, system: u64, mut value: Value) {
        value["timestamp"] = TIME.into();
        let mut out = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
            .unwrap();
        writeln!(out, "{value}\r").unwrap();
        self.observations.push((owner, system));
    }

    fn index(&self, generation: u64) -> RwLock<JournalIndex> {
        let events = nexus_journal::reader::read_journal_file(&self.path, 0).unwrap();
        let mut index = JournalIndex::default();
        index.source_generation = generation;
        let file = index.bind_file(
            self.path.clone(),
            events.checkpoint.as_ref().unwrap().identity,
        );
        let mut chain = [0; 32];
        for (event, &(owner, system)) in events.events.iter().zip(&self.observations) {
            let line = events.line(event);
            chain =
                nexus_update::sha256_bytes(&[&chain, &event.offset.to_be_bytes(), line.as_bytes()]);
            index.push_contextual_observation(
                IndexedObservation {
                    timestamp: event.ts,
                    source: LineSource {
                        file,
                        offset: event.offset,
                    },
                    scope: generation,
                    fid: Some(owner),
                    name: events.name(event),
                    line,
                },
                system,
                chain,
            );
        }
        RwLock::new(index)
    }
}

fn choice() -> Choice {
    Choice {
        target: Target {
            system: "Target".into(),
            body: "Target 3 a".into(),
            system_id: None,
            body_id: None,
        },
        provenance: Provenance::Search {
            origin: "Origin".into(),
            requested_radius: 50,
            radius: 50,
            summary: "Fixture search".into(),
            requested_at: Timestamp(42),
            observed_at: None,
        },
        activity: Activity::SurveyAndSample,
    }
}

fn jump() -> Value {
    json!({"event":"FSDJump", "StarSystem":"Target", "SystemAddress":2})
}

fn scan() -> Value {
    json!({"event":"Scan", "ScanType":"Detailed", "StarSystem":"Target", "SystemAddress":2,
        "BodyName":"Target 3 a","BodyID":7})
}

fn map() -> Value {
    json!({"event":"SAAScanComplete","SystemAddress":2,"BodyName":"Target 3 a","BodyID":7})
}

fn sample(kind: &str, body: u32) -> Value {
    json!({"event":"ScanOrganic","ScanType":kind,"SystemAddress":2,"Body":body,
        "Species":"$test_species;","Variant":"$test_variant;"})
}

#[test]
fn core03d_matching_evidence_survives_writes_pause_resume_and_restart() {
    let fixture = Fixture::new("core03d-progress");
    let db = fixture.db();
    let profile = db.parent().unwrap();
    let _lock = crate::lock_instance(profile).unwrap();
    offline(profile, StorageAction::InitializeV3).unwrap();
    let mut storage = ProfileStore::open(&db).unwrap();
    let mut journal = Journal::new(profile);
    journal.write("F100", 2, jump());
    let scope = Scope {
        fid: "F100".into(),
        source: journal.path.parent().unwrap().to_str().unwrap().to_owned(),
    };
    let update = |storage: &mut ProfileStore, index: &RwLock<JournalIndex>, generation, edit| {
        storage
            .update(
                &profile.join(OBJECTIVE_DB),
                &scope,
                edit,
                Timestamp(42),
                Some(MissionContext {
                    index,
                    generation,
                    more: &mut false,
                }),
                || Ok(()),
                |_| Ok(false),
            )
            .unwrap()
    };
    let start = update(
        &mut storage,
        &journal.index(1),
        1,
        Some((
            0,
            Command::CreateActive(draft("Mission fixture", Criterion::Manual(1))),
        )),
    );
    let objective = start.memory.active.unwrap();
    let accepted = update(
        &mut storage,
        &journal.index(1),
        1,
        Some((start.revision, Command::AcceptMission(objective, choice()))),
    );
    assert!(
        accepted.memory.missions[0]
            .steps
            .iter()
            .all(|step| step.evidence.is_empty())
    );

    journal.write("F200", 2, jump());
    journal.write("F100", 2, scan());
    let wrong = update(&mut storage, &journal.index(1), 1, None);
    assert!(
        wrong.memory.missions[0]
            .steps
            .iter()
            .all(|step| step.evidence.is_empty())
    );

    journal.write("F100", 2, jump());
    journal.write("F100", 3, scan());
    journal.write("F100", 2, scan());
    journal.write("F100", 2, map());
    journal.write("F100", 2, sample("Log", 7));
    let partial = update(&mut storage, &journal.index(1), 1, None);
    assert_eq!(
        partial.memory.missions[0]
            .steps
            .iter()
            .map(|step| step.evidence.len())
            .collect::<Vec<_>>(),
        [1, 1, 1, 1]
    );

    let note = Command::SaveNote(Note {
        id: 0,
        kind: NoteKind::Preference,
        text: "Fixture note".into(),
        share_with_ask: false,
    });
    let saved = update(
        &mut storage,
        &journal.index(1),
        1,
        Some((partial.revision, note)),
    );
    assert_eq!(saved.memory.missions, partial.memory.missions);
    let paused = update(
        &mut storage,
        &journal.index(1),
        1,
        Some((
            saved.revision,
            Command::SetStatus(objective, Status::Paused),
        )),
    );
    assert_eq!(paused.memory.missions[0].state, Lifecycle::Suspended);
    journal.write("F100", 2, sample("Sample", 7));
    journal.write("F100", 2, sample("Analyse", 7));
    let running = update(
        &mut storage,
        &journal.index(1),
        1,
        Some((
            paused.revision,
            Command::SetStatus(objective, Status::Running),
        )),
    );
    let resumed = update(
        &mut storage,
        &journal.index(1),
        1,
        Some((running.revision, Command::Select(objective))),
    );
    assert_eq!(resumed.memory.missions[0].steps[3].evidence.len(), 1);
    drop(storage);
    let mut storage = ProfileStore::open(&db).unwrap();
    journal.write("F100", 2, sample("Log", 7));
    journal.write("F100", 2, sample("Sample", 8));
    journal.write("F100", 2, sample("Analyse", 7));
    let wrong_sample = update(&mut storage, &journal.index(2), 2, None);
    assert_eq!(wrong_sample.memory.missions[0].steps[3].completed_at, None);
    journal.write("F100", 2, sample("Log", 7));
    journal.write("F100", 2, sample("Sample", 7));
    journal.write("F100", 2, sample("Analyse", 7));
    let completed = update(&mut storage, &journal.index(2), 2, None);
    assert_eq!(completed.memory.missions[0].state, Lifecycle::Completed);
    assert!(
        completed
            .memory
            .mission_lines(objective)
            .unwrap()
            .last()
            .unwrap()
            .contains("held")
    );
    assert_eq!(update(&mut storage, &journal.index(2), 2, None), completed);
}

#[test]
fn core03d_boundary_refuses_partial_and_changed_bytes() {
    let fixture = Fixture::new("core03d-boundary");
    let db = fixture.db();
    let mut journal = Journal::new(db.parent().unwrap());
    journal.write("F100", 2, jump());
    let source = journal.path.parent().unwrap();
    let index = journal.index(1);
    let boundary = journal::boundary(&index, source, 1, "F100").unwrap();
    let mut tail = OpenOptions::new().append(true).open(&journal.path).unwrap();
    write!(tail, "{{\"event\":").unwrap();
    drop(tail);
    assert!(journal::boundary(&index, source, 1, "F100").is_none());
    let modified = fs::read_to_string(&journal.path)
        .unwrap()
        .replace("Target", "Tamper");
    fs::write(&journal.path, modified).unwrap();
    assert!(journal::after(&journal.index(2), source, 2, "F100", &boundary).is_none());
}


#[test]
fn core0307_replacement_requires_a_current_boundary_and_retains_evidence() {
    let fixture = Fixture::new("core0307-replace");
    let db = fixture.db();
    let profile = db.parent().unwrap();
    let _lock = crate::lock_instance(profile).unwrap();
    offline(profile, StorageAction::InitializeV3).unwrap();
    let mut storage = ProfileStore::open(&db).unwrap();
    let mut journal = Journal::new(profile);
    journal.write("F100", 2, jump());
    let scope = Scope {
        fid: "F100".into(),
        source: journal.path.parent().unwrap().to_str().unwrap().to_owned(),
    };
    let update = |store: &mut ProfileStore, journal: &Journal, edit| {
        store.update(
            &db, &scope, edit, Timestamp(42),
            Some(MissionContext { index: &journal.index(1), generation: 1, more: &mut false }),
            || Ok(()), |_| Ok(false),
        )
    };
    let mut goal = draft("Fixture objective", Criterion::Manual(1));
    goal.constraints = "Avoid combat".into();
    let start = update(&mut storage, &journal, Some((0, Command::CreateActive(goal.clone())))).unwrap();
    let id = start.memory.active.unwrap();
    let accepted = update(&mut storage, &journal,
        Some((start.revision, Command::AcceptMission(id, choice())))).unwrap();
    let plan = &accepted.memory.missions[0];
    let mut alternative = choice();
    alternative.target.system = "Second system".into();
    alternative.target.body = "Second system 2 b".into();
    let confirm = Command::ReplaceMission(id, plan.id, alternative.clone());

    journal.write("F100", 2, jump());
    journal.write("F100", 2, scan());
    assert!(update(&mut storage, &journal, Some((accepted.revision, confirm.clone()))).is_err());
    let progressed = update(&mut storage, &journal, None).unwrap();
    assert!(progressed.memory.missions[0].steps[1].completed_at.is_some());
    assert!(update(&mut storage, &journal, Some((accepted.revision, confirm.clone()))).is_err());
    let replaced = update(&mut storage, &journal, Some((progressed.revision, confirm.clone()))).unwrap();
    let (prior, new) = (&replaced.memory.missions[0], &replaced.memory.missions[1]);
    assert_eq!(prior.state, Lifecycle::Abandoned);
    assert_eq!(prior.steps, progressed.memory.missions[0].steps);
    assert_eq!(new.definition, definition(goal));
    assert_eq!(new.activation, prior.cursor);
    assert_eq!(new.choice, alternative);
    assert!(new.steps.iter().all(|step| step.evidence.is_empty()));
    assert!(update(&mut storage, &journal, Some((replaced.revision, confirm))).is_err());

    drop(storage);
    let mut storage = ProfileStore::open(&db).unwrap();
    assert_eq!(update(&mut storage, &journal, None).unwrap(), replaced);
    journal.write("F100", 3, json!({"event":"FSDJump","StarSystem":"Second system","SystemAddress":3}));
    let continued = update(&mut storage, &journal, None).unwrap();
    assert!(continued.memory.missions[1].steps[0].completed_at.is_some());
    assert_eq!(continued.memory.missions[0].steps, prior.steps);
}
