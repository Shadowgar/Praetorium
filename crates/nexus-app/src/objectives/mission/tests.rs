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
        if value.get("timestamp").is_none() {
            value["timestamp"] = TIME.into();
        }
        let mut out = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
            .unwrap();
        writeln!(out, "{value}\r").unwrap();
        self.observations.push((owner, system));
    }

    fn index(&self, generation: u64) -> RwLock<JournalIndex> {
        let mut index = JournalIndex::default();
        index.source_generation = generation;
        self.append_index(&mut index, generation);
        RwLock::new(index)
    }

    fn append_index(&self, index: &mut JournalIndex, generation: u64) {
        let events = nexus_journal::reader::read_journal_file(&self.path, 0).unwrap();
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
                    fid: (!owner.is_empty()).then_some(owner),
                    name: events.name(event),
                    line,
                },
                system,
                chain,
            );
        }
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
            collection: None,
        },
        activity: Activity::SurveyAndSample,
        estimate: None,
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
    journal.write("F100", 2, json!({"event":"SAAScanComplete","SystemAddress":2,"BodyName":"Target 3 a","BodyID":8}));
    journal.write("F100", 2, json!({"event":"SupercruiseExit","SystemAddress":2,"Body":"Target 3 a","BodyID":7}));
    let unrelated = update(&mut storage, &journal.index(1), 1, None);
    assert!(unrelated.memory.missions[0].steps[2].evidence.is_empty());
    journal.write("F100", 2, map());
    journal.write("F100", 2, json!({"event":"Touchdown", "SystemAddress":2,
        "Body":"Target 3 a","BodyID":7,"PlayerControlled":true,"Latitude":1.0,"Longitude":2.0}));
    let landed = update(&mut storage, &journal.index(1), 1, None);
    assert!(landed.memory.has_current_mission(objective));
    let (background, _) = crate::objectives::plan::mapping_fixture();
    assert!(crate::objectives::plan::fixture_input(&landed.memory, landed.revision, &background, true)
        .recommendation(objective).is_none());
    let mapped = landed.memory.current_mission(objective).unwrap();
    assert!(mapped.action.unwrap().contains("Genetic Sampler"));
    assert!(mapped.destination.contains("Target 3 a"));
    assert!(landed.memory.missions[0].steps[2].completed_at.is_some());
    assert!(landed.memory.missions[0].steps[3].evidence.is_empty());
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
    let sampled = update(&mut storage, &journal.index(2), 2, None);
    assert!(sampled.memory.has_current_mission(objective));
    assert_eq!(sampled.memory.missions[0].steps[3].completed_at, None);
    journal.write("F100", 2, sample("Analyse", 7));
    let completed = update(&mut storage, &journal.index(2), 2, None);
    assert_eq!(completed.memory.missions[0].state, Lifecycle::Completed);
    assert!(
        completed
            .memory
            .mission_lines(objective)
            .unwrap()
            .iter()
            .any(|line| line.contains("held"))
    );
    drop(storage);
    let mut storage = ProfileStore::open(&db).unwrap();
    let reopened = update(&mut storage, &journal.index(2), 2, None);
    assert_eq!(reopened, completed);
    assert!(!reopened.memory.has_current_mission(objective));
    assert!(reopened.memory.current_mission(objective).is_none());
    assert!(reopened.memory.mission_heading(objective).is_none());
    assert!(reopened.memory.earlier_missions(objective).next().is_some());
    let history = reopened.memory.mission_view(objective).unwrap();
    assert!(history.historical && history.completed && history.status.contains("Target 3 a"));

    // A separate mapping-only acceptance legitimately finishes without organic evidence.
    let mut mapping = choice();
    mapping.activity = Activity::Mapping;
    mapping.provenance = Provenance::Local { observed_at: Timestamp(42) };
    mapping.target.system_id = Some(2);
    mapping.target.body_id = Some(7);
    let accepted = update(&mut storage, &journal.index(2), 2,
        Some((reopened.revision, Command::AcceptMission(objective, mapping))));
    assert!(accepted.memory.has_current_mission(objective));
    journal.write("F100", 2, map());
    let mapped = update(&mut storage, &journal.index(2), 2, None);
    assert_eq!(mapped.memory.missions[1].state, Lifecycle::Completed);
    assert_eq!(mapped.memory.missions[1].analyses().count(), 0);
    assert_eq!(mapped.memory.missions[0].analyses().count(), 1);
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
    alternative.estimate = Some(outcome::Estimate::BodyBiology(500));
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
    assert!(prior.lines()[0].contains("Replaced"));
    assert!(new.lines().iter().any(|line| line.contains("500 Cr")));
    assert!(prior.lines().iter().all(|line| !line.contains("500 Cr")));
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

#[test]
fn core0609_reconciles_only_covered_mission_rewards_and_keeps_goal_semantics() {
    for case in ["system receipt", "unique", "music", "unknown spend", "missing cost", "multiple costs", "no inventory proof", "competing before acceptance", "competing after analysis",
        "unlisted", "missing bonus", "duplicate sale rows", "expense", "death", "cartographic batch", "later cartographic batch", "legacy checkpoint", "coverage gap",
        "unowned analysis before", "unowned sale before", "unowned death before",
        "unowned analysis after", "unowned sale after", "unowned death after"] {
        let fixture = Fixture::new("core0609-outcome");
        let db = fixture.db();
        let profile = db.parent().unwrap();
        let _lock = crate::lock_instance(profile).unwrap();
        offline(profile, StorageAction::InitializeV3).unwrap();
        let mut store = ProfileStore::open(&db).unwrap();
        let mut journal = Journal::new(profile);
        if case != "no inventory proof" {
            journal.write("F100", 1, json!({"event":"Died"}));
        }
        if case == "competing before acceptance" {
            journal.write("F100", 2, sample("Analyse", 8));
        }
        match case {
            "unowned analysis before" => journal.write("", 2, sample("Analyse", 8)),
            "unowned sale before" => journal.write("", 2, json!({"event":"SellOrganicData"})),
            "unowned death before" => journal.write("", 2, json!({"event":"Died"})),
            _ => {}
        }
        if case.ends_with("before") && case.starts_with("unowned") {
            journal.write("F100", 2, jump());
        }
        let scope = Scope {
            fid: "F100".into(),
            source: journal.path.parent().unwrap().to_str().unwrap().to_owned(),
        };
        let update = |store: &mut ProfileStore, journal: &Journal, generation, edit| {
            store.update(
                &db, &scope, edit, Timestamp::parse(TIME).unwrap(),
                Some(MissionContext { index: &journal.index(generation), generation, more: &mut false }),
                || Ok(()), |_| Ok(false),
            ).unwrap()
        };
        let start = update(&mut store, &journal, 1, Some((0, Command::CreateActive(
            draft("Vista receipts", Criterion::ExobiologyEarnings(5_000))
        ))));
        let id = start.memory.active.unwrap();
        let reference = &nexus_data::exobio::all_species()[0];
        let mut proposed = choice();
        proposed.estimate = Some(outcome::Estimate::Species {
            name: reference.name.into(), base: 100, conditional: Some(500),
        });
        let accepted = update(&mut store, &journal, 1, Some((start.revision, Command::AcceptMission(id, proposed))));
        let analysis = |stage, body| {
            let mut line = sample(stage, body);
            line["Species"] = reference.codex.into();
            line
        };
        for line in [jump(), scan(), map(), analysis("Log", 7), analysis("Sample", 7), analysis("Analyse", 7)] {
            journal.write("F100", 2, line);
        }
        let held = update(&mut store, &journal, 1, None);
        assert_eq!(held.memory.missions[0].state, Lifecycle::Completed);
        assert!(held.memory.mission_lines(id).unwrap().join("\n").contains("Biology reward · held"));
        let view = held.memory.mission_view(id).unwrap();
        let row = view.reward_rows.iter().find(|row| row.label == "Held biological data estimate").unwrap();
        assert_eq!(row.value, crate::widgets::credits(reference.value));
        assert!(view.reward_rows.iter().filter(|row| row.label.starts_with("Observed")).all(|row| row.value == "—"));
        assert_eq!(held.memory.objective(id).unwrap().progress, accepted.memory.objective(id).unwrap().progress);
        drop(store);
        if case == "legacy checkpoint" {
            let conn = rusqlite::Connection::open(&db).unwrap();
            let payload = conn.query_row("SELECT cursor FROM mission_plan", [], |row| row.get::<_, Vec<u8>>(0)).unwrap();
            let mut legacy: Vec<Value> = serde_json::from_slice(&payload).unwrap();
            legacy.truncate(3);
            conn.execute("UPDATE mission_plan SET cursor = ?1", [serde_json::to_vec(&legacy).unwrap()]).unwrap();
        }
        let mut store = ProfileStore::open(&db).unwrap();
        if case == "coverage gap" {
            let blocked = store.update(
                &db, &scope, None, Timestamp::parse(TIME).unwrap(),
                Some(MissionContext { index: &journal.index(1), generation: 2, more: &mut false }),
                || Ok(()), |_| Ok(false),
            ).unwrap();
            assert_eq!(blocked.memory.missions[0].steps, held.memory.missions[0].steps);
        }

        let item = json!({"Species":reference.codex,"Value":120,"Bonus":30});
        let mut sale = json!({"event":"SellOrganicData","MarketID":1,"BioData":[item.clone()],
            "timestamp":"2026-12-03T17:30:00Z"});
        journal.write("F200", 8, sale.clone());
        let foreign = update(&mut store, &journal, 2, None);
        assert!(foreign.memory.mission_lines(id).unwrap().join("\n").contains("Biology reward · held"));
        match case {
            "competing after analysis" => journal.write("F100", 2, analysis("Analyse", 8)),
            "unowned analysis after" => journal.write("", 2, analysis("Analyse", 8)),
            "unowned sale after" => journal.write("", 2, sale.clone()),
            "unowned death after" => journal.write("", 2, json!({"event":"Died"})),
            "unlisted" => sale["BioData"] = json!([]),
            "missing bonus" => { sale["BioData"][0].as_object_mut().unwrap().remove("Bonus"); }
            "duplicate sale rows" => sale["BioData"] = json!([item.clone(), item]),
            "music" => journal.write("F100", 2, json!({"event":"Music","MusicTrack":"Docking"})),
            "unknown spend" => journal.write("F100", 2, json!({"event":"UnrecognizedPurchase","Cost":12})),
            "missing cost" => journal.write("F100", 2, json!({"event":"RefuelAll"})),
            "multiple costs" => {
                journal.write("F100", 2, json!({"event":"RepairAll","Cost":10}));
                journal.write("F100", 2, json!({"event":"BuyAmmo","Cost":15}));
            }
            "expense" => journal.write("F100", 2, json!({"event":"RefuelAll","Cost":25})),
            "death" => journal.write("F100", 2, json!({"event":"Died"})),
            "cartographic batch" => journal.write("F100", 2, json!({
                "event":"MultiSellExplorationData","TotalEarnings":999,"Discovered":[{"SystemName":"Target","NumBodies":1}]
            })),
            _ => {}
        }
        journal.write("F100", 2, sale);
        let mut settled = update(&mut store, &journal, 2, None);
        let lines = settled.memory.mission_lines(id).unwrap().join("\n");
        match case {
            "system receipt" => {
                journal.write("F100", 2, json!({"event":"SellExplorationData","Systems":["Other"],"TotalEarnings":999}));
                let other = update(&mut store, &journal, 2, None);
                assert!(other.memory.pending_sale(id).unwrap().contains("Universal Cartographics"));
                for _ in 0..2 {
                    journal.write("F100", 2, json!({"event":"SellExplorationData","Systems":["Target"],"TotalEarnings":888}));
                }
                let sold = update(&mut store, &journal, 2, None);
                let view = sold.memory.mission_view(id).unwrap();
                assert_eq!(view.reward_rows.iter().filter(|r|r.value=="888 Cr").count(),1);
                assert!(view.reward_rows.iter().any(|r|r.label=="Objective-attributed cartographic payout" && r.value=="Unknown"));
                assert_eq!(view.settlement.net_rate.as_deref(),Some("300"));
                continue;
            }
            "unique" => {
                assert!(lines.contains("redeemed 150 Cr (120 Cr base, 30 Cr bonus)"), "{lines}");
                assert!(lines.contains("estimated base · +20 Cr"), "{lines}");
                assert!(lines.contains("Net 150 Cr · Net Cr/h 300"), "{lines}");
                let view = settled.memory.mission_view(id).unwrap();
                assert_eq!(view.settlement.net_rate.as_deref(), Some("300"));
                assert_eq!(view.settlement.recorded_expenses.as_deref(), Some("0 Cr recorded through Vista sale"));
                assert!(view.settlement.work_time.is_some());
                assert!(view.reward_rows.iter().any(|row| row.label == "Objective-attributed Vista payout" && row.value == "150 Cr"));
                assert!(view.reward_rows.iter().any(|row| row.label == "Observed Vista sale" && row.basis.starts_with("Vista Genomics journal")));
                assert!(view.reward_rows.iter().any(|row| row.label == "Observed cartographic sale" && row.value == "—"));
                journal.write("", 2, json!({"event":"Died"}));
                let after_uncertainty = update(&mut store, &journal, 2, None);
                let history = after_uncertainty.memory.mission_lines(id).unwrap().join("\n");
                assert!(history.contains("redeemed 150 Cr") && history.contains("Net Cr/h 300"), "{history}");
                continue;
            }
            "later cartographic batch" => {
                assert!(lines.contains("Net 150 Cr · Net Cr/h 300"), "{lines}");
                // Same timestamp as the Vista sale. Journal cursor order breaks the tie.
                journal.write("F100", 2, json!({
                    "event":"MultiSellExplorationData","TotalEarnings":999,
                    "Discovered":[{"SystemName":"Target","NumBodies":1}],
                    "timestamp":"2026-12-03T17:30:00Z"
                }));
                let after_sale = update(&mut store, &journal, 2, None);
                let history = after_sale.memory.mission_lines(id).unwrap().join("\n");
                assert!(history.contains("Mapping reward · unknown attribution"), "{history}");
                assert!(history.contains("Net 150 Cr · Net Cr/h 300"), "{history}");
                settled = after_sale;
            }
            "unknown spend" | "missing cost" => {
                assert!(lines.contains("redeemed 150 Cr"), "{lines}");
                assert!(settled.memory.mission_view(id).unwrap().settlement.net_rate.is_none());
            }
            "music" | "multiple costs" | "expense" | "cartographic batch" => {
                assert!(lines.contains("redeemed 150 Cr"), "{lines}");
                assert!(!lines.contains("999 Cr"),"{lines}");
                assert_eq!(settled.memory.mission_view(id).unwrap().settlement.net_rate.as_deref(),
                    Some(if matches!(case, "expense" | "multiple costs") {"250"} else {"300"}),"{lines}");
            }
            "death" => {
                assert!(lines.contains("Biology reward · lost") && lines.contains("Confirmed Vista receipts 0 Cr"), "{lines}");
            }
            "legacy checkpoint" | "coverage gap" | "unowned sale after" | "unowned death after" => {
                assert!(lines.contains("held when recorded · current status unknown"), "{lines}");
                assert!(!lines.contains("redeemed"), "{lines}");
            }
            _ => assert!(lines.contains("Biology reward · unknown attribution") && !lines.contains("150 Cr"), "{lines}"),
        }
        assert_eq!(settled.memory.objective(id).unwrap().progress, accepted.memory.objective(id).unwrap().progress);
        // Replay and a new index generation must preserve outcome and revision.
        drop(store);
        let mut store = ProfileStore::open(&db).unwrap();
        assert_eq!(update(&mut store, &journal, 3, None), settled, "{case}");
    }
}

#[test]
fn researched_income_mission_reopens_and_reconciles_scoped_sale() {
    use crate::objectives::{plan::fixture_input, tests::event};
    let (mut model, mut memory, _) = crate::pages::exobio::evidence::colonia_fixture(false);
    let mut searches = crate::pages::exobio::evidence::SearchEvidence::default();
    let goal = crate::objectives::goal::interpret("I am in Colonia and need to make the most money possible.").unwrap();
    memory.objectives[0].draft = goal.clone();
    let arrival = model.active().unwrap().location.last_arrival.0;
    event(&mut model, arrival + 1, "Loadout", r#"{"Ship":"sidewinder","ShipID":7,"CargoCapacity":20,
        "Modules":[{"Slot":"Slot01_Size2","Item":"Int_CargoRack_Size2_Class1","On":true,"Health":1.0},
        {"Slot":"Slot02_Size1","Item":"Int_DetailedSurfaceScanner_Tiny","On":true,"Health":1.0}]}"#);
    event(&mut model, arrival + 2, "Docked",
        r#"{"StarSystem":"Colonia","SystemAddress":12345,"StationName":"Fixture Pickup","MarketID":50}"#);
    model.active_mut().unwrap().inventory.cargo.updated = Timestamp(arrival + 2);
    let selected = crate::assistant::colonia_decide(&model, &memory, 1, &mut searches, None);
    let input = fixture_input(&memory, 1, &model, true).with_searches(&searches);
    let plan = input.generate(1).unwrap();
    assert!(input.is_current(&plan));
    {
        use crate::assistant::{AssistantService, mission};
        use crate::presentation::Block;
        let mut assistant = AssistantService::default();
        assistant.sync_scope(&crate::settings::AiSettings::default(), &model);
        let context = mission::Context {
            snapshot: Some((&memory, 1)), model: &model, live: true, plan: Some(input), searches: Some(&searches),
        };
        for question in ["What are the alternatives?", "What should I do next?"] {
            assistant.submit_conversation(question.into(), mission::Target::Objectives(Some(1)), context,
                |_, _, _| panic!("the fixture has verified native decision evidence"));
        }
        let mission = plan.mission.as_ref().unwrap();
        let alternatives = &assistant.exchanges[0];
        let [Block::Text { text, .. }, Block::Table(table)] = alternatives.presentation.blocks.as_slice() else {
            panic!("expected an ordered answer and comparison");
        };
        assert!(text.contains(&mission.opportunity_summary()));
        assert!(text.contains("Alternatives in Objectives"));
        assert!(text.len() <= mission.opportunity_summary().len() + 100);
        assert_eq!(table.rows.len(), mission.ranked_opportunities().len());
        assert!(table.rows.len() > 1);
        assert!(table.rows.iter().zip(mission.ranked_opportunities()).all(|(row, option)| row[0] == option.destination && row[1] == option.action));
        let recommendation = &assistant.exchanges[1];
        let [Block::Recommendation(next), Block::Evidence(evidence), Block::Action(_)] = recommendation.presentation.blocks.as_slice() else {
            panic!("expected a recommendation with the selected candidate's evidence");
        };
        let ranked = mission.ranked_opportunities();
        assert!(next.text.contains(&ranked[0].destination));
        assert!(evidence.source.contains(&ranked[0].evidence));
        assert_eq!(assistant.session_usage(), (0, 0));
    }
    let mut choices = input.mission_choices(&plan).into_iter();
    let choice = choices.next().expect("selected mission is first in preview");
    assert_eq!(choice.opportunity_id(), selected);
    assert_eq!(choice.activity, Activity::SurveyAndSample);
    assert!(choice.preview_steps().any(|step| step.contains("Vista Genomics")));
    assert!(choices.any(|choice| choice.activity == Activity::Trade));
    let system = choice.target.system.clone();
    let body = choice.target.body.clone();

    let fixture = Fixture::new("researched-income");
    let db = fixture.db();
    let profile = db.parent().unwrap();
    let _lock = crate::lock_instance(profile).unwrap();
    offline(profile, StorageAction::InitializeV3).unwrap();
    let mut journal = Journal::new(profile);
    journal.write("F1", 1, json!({"event":"LoadGame","Commander":"Fixture","FID":"F1","Credits":1000}));
    journal.write("F1", 1, json!({"event":"Died"}));
    let scope = Scope { fid: "F1".into(), source: journal.path.parent().unwrap().to_str().unwrap().into() };
    let update = |store: &mut ProfileStore, journal: &Journal, edit| {
        store.update(
            &db, &scope, edit, Timestamp::parse(TIME).unwrap(),
            Some(MissionContext { index: &journal.index(1), generation: 1, more: &mut false }),
            || Ok(()), |_| Ok(false),
        ).unwrap()
    };
    let mut store = ProfileStore::open(&db).unwrap();
    let saved = update(&mut store, &journal, Some((0, Command::CreateActive(goal.clone()))));
    let id = saved.memory.active.unwrap();
    assert_eq!(model.verified_fid(), Some(scope.fid.as_str()));
    let verify = |memory: &crate::objectives::Memory, revision, expected: &str| {
        use crate::assistant::{AssistantService, mission};
        let mut assistant=AssistantService::default();
        assistant.sync_scope(&crate::settings::AiSettings::default(), &model);
        let context=mission::Context {snapshot:Some((memory,revision)),model:&model,live:true,
            plan:Some(fixture_input(memory,revision,&model,true)), searches:None};
        let dashboard=crate::pages::dashboard::mission_state_for_test(model.active().unwrap(),memory);
        assert_eq!(dashboard,expected);
        let current=memory.current_mission(id);
        assert_eq!(current.is_some(),expected!="Active");
        for target in [mission::Target::Ask,mission::Target::Objectives(Some(id))] {
            assistant.submit_conversation("Show mission progress".into(),target,context,|_,_,_|panic!("native"));
            let exchange=assistant.exchanges.last().unwrap();
            let answer=exchange.answer.as_ref().unwrap().as_ref().unwrap();
            if let Some(view)=&current {
                assert!(answer.contains(&view.status));
                assert!(view.collection.as_ref().is_none_or(|c|answer.contains(c)));
                assert_eq!(view.destination,choice.destination());
            } else {
                assert!(answer.contains("Mission history"));
            }
        }
        assert_eq!(assistant.session_usage(),(0,0));
    };
    assert!(saved.memory.current_mission(id).is_none());
    let accepted = update(&mut store, &journal, Some((saved.revision, Command::AcceptMission(id, choice.clone()))));
    assert_eq!(accepted.memory.missions[0].choice, choice);
    verify(&accepted.memory,accepted.revision,"Accepted");
    drop(store);

    let raw: Vec<u8> = rusqlite::Connection::open(&db).unwrap().query_row(
        "SELECT definition FROM mission_plan", [], |row| row.get(0),
    ).unwrap();
    let rollback_definition: Draft = serde_json::from_slice(&raw).unwrap();
    assert!(matches!(rollback_definition.criterion, Criterion::Manual(target) if target > 0));
    assert_eq!(rollback_definition.from_storage(), goal);

    let mut store = ProfileStore::open(&db).unwrap();
    assert_eq!(update(&mut store, &journal, None).memory.missions[0].choice, choice);
    journal.write("F1", 2, json!({"event":"FSDJump","SystemAddress":2,"StarSystem":system}));
    journal.write("F1", 2, json!({"event":"Scan","ScanType":"Detailed","SystemAddress":2,"StarSystem":system,"BodyID":7,"BodyName":body}));
    journal.write("F1", 2, json!({"event":"SAAScanComplete","SystemAddress":2,"BodyID":7,"BodyName":body}));
    journal.write("F1", 2, json!({"event":"Touchdown","Body":body,"StarSystem":system,"BodyID":8,"SystemAddress":2}));
    journal.write("F1", 2, json!({"event":"NavRouteClear"}));
    journal.write("F1", 2, json!({"event":"RefuelPartial","Amount":2.0,"Cost":84}));
    journal.write("F1", 2, json!({"event":"Loadout","Ship":"asp","ShipID":87}));
    assert!(!update(&mut store, &journal, None).memory.mission_lines(id).unwrap().join(" ").contains("Target touchdown"));
    journal.write("F1", 2, json!({"event":"Touchdown","Body":body,"StarSystem":system,"BodyID":7,"SystemAddress":2}));
    // Reopen after the correct scan, map and touchdown. None are biological analyses.
    let landed = update(&mut store, &journal, None);
    assert!(landed.memory.has_current_mission(id));
    assert_eq!(landed.memory.missions[0].analyses().count(), 0);
    drop(store);
    store = ProfileStore::open(&db).unwrap();
    assert!(update(&mut store, &journal, None).memory.has_current_mission(id));
    let scope = choice.collection().unwrap();
    assert_eq!(scope.species.len(), 8);
    let species: Vec<_> = scope.species.iter().map(|name| nexus_data::exobio::species(name).unwrap()).collect();
    let trip_start = Timestamp::parse(TIME).unwrap().0;
    let timestamp = |offset| nexus_journal::Timestamp(trip_start + offset).to_iso();
    let analysis_times = [1_016, 1_263, 1_543, 2_154, 2_985, 3_282, 3_588, 3_969];
    for (index, (species, end)) in species.iter().zip(analysis_times).enumerate() {
        if index == 4 {
            journal.write("F1", 2, json!({"event":"Liftoff","timestamp":timestamp(2_250)}));
            journal.write("F1", 2, json!({"event":"StartJump","JumpType":"Supercruise","timestamp":timestamp(2_448)}));
            journal.write("F1", 2, json!({"event":"SupercruiseEntry","StarSystem":system,"SystemAddress":2,"timestamp":timestamp(2_453)}));
            journal.write("F1", 2, json!({"event":"SupercruiseExit","StarSystem":system,"SystemAddress":2,"Body":body,"BodyID":7,"timestamp":timestamp(2_540)}));
            journal.write("F1", 2, json!({"event":"Touchdown","Body":body,"BodyID":7,"timestamp":timestamp(2_640)}));
        }
        for (kind, offset) in [("Log", end - 150), ("Sample", end - 65), ("Sample", end - 5), ("Analyse", end)] {
            let mut line = sample(kind, 7);
            line["Species"] = species.codex.into();
            line["timestamp"] = timestamp(offset).into();
            journal.write("F1", 2, line);
        }
        let progress = update(&mut store, &journal, None);
        let plan = &progress.memory.missions[0];
        assert_eq!(plan.analyses().count(), index + 1);
        assert_eq!(progress.memory.has_current_mission(id), index < 7);
        if index == 0 {
            drop(store);
            store = ProfileStore::open(&db).unwrap();
            let restored=update(&mut store,&journal,None);
            assert_eq!(restored.memory.missions,progress.memory.missions);
            verify(&restored.memory,restored.revision,"Executing");
            let view = progress.memory.mission_view(id).unwrap();
            assert_eq!(view.collection.as_deref(), Some("1 of 8 species analysed · 7 outstanding"));
            assert!(view.timeline.iter().any(|step| matches!(step.state, StepState::Completed)));
            assert!(view.timeline.iter().any(|step| matches!(step.state, StepState::Current)));
        }
    }
    let held = update(&mut store, &journal, None);
    assert!(held.memory.mission_lines(id).unwrap().join("\n").contains("held"));
    assert!(held.memory.awaiting_collection_redemption(id));
    verify(&held.memory,held.revision,"Active");
    assert!(held.memory.mission_view(id).unwrap().reward_rows.iter()
        .any(|row| row.label == "Held biological data estimate" && row.value == "67,709,100 Cr"));
    drop(store);
    let mut store = ProfileStore::open(&db).unwrap();
    assert_eq!(update(&mut store, &journal, None).memory.missions, held.memory.missions);
    journal.write("F1", 2, json!({"event":"MultiSellExplorationData","TotalEarnings":600,
        "Discovered":[{"SystemName":"Unrelated","NumBodies":1}],"timestamp":timestamp(4_890)}));
    journal.write("F1", 2, json!({"event":"RefuelAll","Cost":416,"timestamp":timestamp(4_894)}));
    let items: Vec<_> = species.iter().map(|species|
        json!({"Species":species.codex,"Value":species.value,"Bonus":0,"Variant":"$test_variant;"})
    ).collect();
    let sale = json!({"event":"SellOrganicData","MarketID":1,
        "BioData":items,"timestamp":timestamp(5_017)});
    journal.write("F200", 2, sale.clone());
    assert!(update(&mut store, &journal, None).memory.mission_lines(id).unwrap().join("\n").contains("held"));
    journal.write("F1", 2, sale.clone());
    journal.write("F1", 2, json!({"event":"MultiSellExplorationData","TotalEarnings":1_198_918,
        "Discovered":[{"SystemName":system,"NumBodies":1},{"SystemName":"Other fixture system","NumBodies":1}],
        "timestamp":timestamp(5_170)}));
    let settled = update(&mut store, &journal, None);
    let lines = settled.memory.mission_lines(id).unwrap().join("\n");
    assert!(lines.contains("Target touchdown confirmed") && lines.contains("Vista base versus accepted estimate"),"{lines}");
    assert!(lines.contains("redeemed 67,709,100 Cr across 8 species"), "{lines}");
    assert!(lines.contains("Fuel purchases since approval · 500 Cr"), "{lines}");
    assert!(lines.contains("1 h 23 min 37 s"), "{lines}");
    assert!(lines.contains("Mapping reward · unknown attribution") && !lines.contains("1,198,918 Cr"), "{lines}");
    let view = settled.memory.mission_view(id).unwrap();
    assert!(view.reward_rows.iter().any(|r| r.label.starts_with("Unallocated batch") && r.value == "1,198,918 Cr"));
    assert!(view.reward_rows.iter().any(|row| row.label == "Observed cartographic sale" && row.basis.starts_with("Universal Cartographics journal")));
    assert!(view.reward_rows.iter().any(|row| row.label == "Objective-attributed cartographic payout" && row.value == "Unknown"));
    assert!(view.reward_rows.iter().any(|row| row.label == "Objective-attributed Vista payout" && row.value == "67,709,100 Cr"));
    verify(&settled.memory,settled.revision,"Active");
    assert_eq!(settled.memory.objective(id).unwrap().status, Status::Running);
    assert!(!settled.memory.has_current_mission(id));
    assert!(!settled.memory.awaiting_collection_redemption(id));
    assert_eq!(settled.memory.observed_collection_minutes(8), Some(67));
    assert!(settled.memory.pending_sale(id).is_none());
    assert!(held.memory.pending_sale(id).unwrap().contains("Vista Genomics"));
    let (fuel, seconds, rate) = outcome::settled_collection(&settled.memory.missions[0]).unwrap();
    assert_eq!(fuel, 500);
    assert_eq!(rate, (67_709_100 - 500) * 3600_i128 / i128::from(seconds));
    assert_eq!(view.settlement.net_rate, Some(rate.to_string()), "{lines}");
    assert!(outcome::settled_collection(&held.memory.missions[0]).is_none());
    assert_eq!(update(&mut store, &journal, None).memory.missions, settled.memory.missions);
    event(&mut model, arrival + 3, "SellOrganicData", &sale.to_string());
    let following = crate::assistant::colonia_decide(
        &model, &settled.memory, settled.revision, &mut searches, Some(&system),
    );
    assert_ne!(following, selected);
    let next = fixture_input(&settled.memory, settled.revision, &model, true).with_searches(&searches);
    assert_eq!(next.mission_choices(&next.generate(id).unwrap())[0].opportunity_id(), following);
}

#[test]
fn live_format_vista_sale_preserves_inventory_attribution_boundary() {
    use crate::objectives::tests::event;
    use nexus_model::Model;

    // Localized labels and variant symbols are sufficient to preserve the sale
    // shape. Commander, location, market and timestamp are fixture values.
    let specimens = [
        ("Concha Renibus", "Conchas_01_Niobium", 4_572_400, 1_042),
        ("Cactoida Vermis", "Cactoid_03_F", 16_202_800, 1_307),
        ("Fungoida Gelata", "Fungoids_04_Niobium", 3_330_300, 1_569),
        ("Frutexa Sponsae", "Shrubs_06_F", 5_988_000, 1_736),
        ("Stratum Paleas", "Stratum_02_F", 1_362_000, 2_469),
        ("Tussock Virgam", "Tussocks_14_F", 14_313_700, 2_622),
        ("Clypeus Lacrimam", "Clypeus_01_F", 8_418_000, 2_769),
        ("Bacterium Tela", "Bacterial_07_Mercury", 1_949_000, 3_081),
    ];
    let symbols = |index: usize| {
        let (name, variant, _, _) = specimens[index];
        let species = nexus_data::exobio::species(name).unwrap().codex;
        let genus = variant.split('_').next().unwrap();
        (species, format!("$Codex_Ent_{variant}_Name;"), format!("$Codex_Ent_{genus}_Genus_Name;"))
    };
    let arrival = Timestamp::parse(TIME).unwrap().0 + 100;
    let timestamp = |elapsed| Timestamp(arrival + elapsed).to_iso();
    let sample_at = |index, kind, body, elapsed| {
        let (species, variant, genus) = symbols(index);
        let mut line = sample(kind, body);
        line["Species"] = species.into();
        line["Variant"] = variant.into();
        line["Genus"] = genus.into();
        line["timestamp"] = timestamp(elapsed).into();
        line
    };
    let items: Vec<_> = [7, 4, 5, 0, 2, 3, 1, 6].into_iter().map(|index| {
        let (name, _, value, _) = specimens[index];
        let (species, variant, genus) = symbols(index);
        json!({"Genus":genus,"Genus_Localised":name.split(' ').next().unwrap(),
            "Species":species,"Species_Localised":name,"Variant":variant,
            "Variant_Localised":format!("{name} - Fixture colour"),"Value":value,"Bonus":0})
    }).collect();
    let sale = json!({"event":"SellOrganicData","MarketID":1,"BioData":items,"timestamp":timestamp(5_338)});

    for (case, clearance, competing) in [
        ("verified", true, false), ("unknown", false, false), ("mixed", true, true),
    ] {
        let fixture = Fixture::new(case);
        let db = fixture.db();
        let profile = db.parent().unwrap();
        let _lock = crate::lock_instance(profile).unwrap();
        offline(profile, StorageAction::InitializeV3).unwrap();
        let mut journal = Journal::new(profile);
        if clearance {
            journal.write("F100", 1, json!({"event":"Died"}));
        }
        let mut model = Model::default();
        event(&mut model, arrival - 100, "Commander", r#"{"Name":"Fixture","FID":"F100"}"#);
        if competing {
            let line = sample_at(0, "Analyse", 6, -90);
            journal.write("F100", 2, line.clone());
            event(&mut model, arrival - 90, "ScanOrganic", &line.to_string());
        }
        let scope = Scope { fid: "F100".into(), source: journal.path.parent().unwrap().to_str().unwrap().into() };
        let apply = |store: &mut ProfileStore, journal: &Journal, edit| {
            store.update(&db, &scope, edit, Timestamp::parse(TIME).unwrap(),
                Some(MissionContext { index: &journal.index(1), generation: 1, more: &mut false }),
                || Ok(()), |_| Ok(false)).unwrap()
        };
        let mut choice = choice();
        if let Provenance::Search { collection, .. } = &mut choice.provenance {
            *collection = Some(Collection {
                species: specimens.iter().map(|(name, ..)| (*name).into()).collect(), predicted: true,
            });
        }
        let mut store = ProfileStore::open(&db).unwrap();
        let goal = crate::objectives::goal::interpret("Maximize income.").unwrap();
        let created = apply(&mut store, &journal, Some((0, Command::CreateActive(goal))));
        let id = created.memory.active.unwrap();
        apply(&mut store, &journal, Some((created.revision, Command::AcceptMission(id, choice))));
        for (mut line, elapsed) in [(jump(), 0), (scan(), 204), (map(), 624)] {
            line["timestamp"] = timestamp(elapsed).into();
            journal.write("F100", 2, line);
        }
        for (index, &(_, _, _, end)) in specimens.iter().enumerate() {
            for (kind, elapsed) in [("Log", end - 100), ("Sample", end - 50), ("Sample", end - 5), ("Analyse", end)] {
                let line = sample_at(index, kind, 7, elapsed);
                journal.write("F100", 2, line.clone());
                event(&mut model, arrival + elapsed, "ScanOrganic", &line.to_string());
            }
        }
        let held = apply(&mut store, &journal, None);
        assert_eq!(held.memory.missions[0].state, Lifecycle::Completed, "{case}");
        assert_eq!(held.memory.missions[0].analyses().count(), 8, "{case}");
        assert!(held.memory.awaiting_collection_redemption(id), "{case}");
        assert!(held.memory.mission_lines(id).unwrap().join("\n").contains("held 8 · 56,136,200 Cr"));
        assert_eq!(model.active().unwrap().exobio.unsold.len(), if competing { 9 } else { 8 });
        for name in ["Music", "ReceiveText", "FSSBodySignals"] {
            journal.write("F100", 2, json!({"event":name,"timestamp":timestamp(5_260)}));
        }
        journal.write("F100", 2, json!({"event":"RepairAll","Cost":300,"timestamp":timestamp(5_261)}));
        journal.write("F100", 2, json!({"event":"MultiSellExplorationData","BaseValue":647_560,
            "Bonus":0,"TotalEarnings":647_560,"Discovered":[{"SystemName":"Target","NumBodies":1},
            {"SystemName":"Other fixture system","NumBodies":1}],"timestamp":timestamp(5_268)}));
        assert!(apply(&mut store, &journal, None).memory.awaiting_collection_redemption(id));
        journal.write("F100", 2, sale.clone());
        let settled = apply(&mut store, &journal, None);
        let lines = settled.memory.mission_lines(id).unwrap().join("\n");
        let expected = if clearance && !competing { "redeemed 56,136,200 Cr across 8 species" } else { "8 unknown · 0 lost" };
        assert!(lines.contains(expected), "{case}: {lines}");
        assert!(lines.contains("51 min 21 s") && lines.contains("Mapping reward · unknown attribution"), "{lines}");
        assert!(!lines.contains("647,560 Cr"), "{lines}");
        if clearance && !competing {
            let (_, seconds, rate) = outcome::settled_collection(&settled.memory.missions[0]).unwrap();
            assert_eq!(rate, (56_136_200 - 300) * 3600_i128 / i128::from(seconds));
        }
        assert!(!settled.memory.awaiting_collection_redemption(id), "{case}");
        drop(store);
        let mut store = ProfileStore::open(&db).unwrap();
        journal.write("F100", 2, sale.clone());
        assert_eq!(apply(&mut store, &journal, None).memory.missions, settled.memory.missions, "{case}");
        for _ in 0..2 {
            event(&mut model, arrival + 5_338, "SellOrganicData", &sale.to_string());
        }
        let inventory = &model.active().unwrap().exobio;
        assert_eq!(inventory.sold_total, 56_136_200, "{case}");
        assert_eq!(inventory.unsold.len(), usize::from(competing), "{case}");
    }
}

#[test]
fn collection_inventory_requires_a_verified_clearance_and_complete_itemized_history() {
    let fixture = Fixture::new("collection-inventory-proof");
    let mut journal = Journal::new(fixture.db().parent().unwrap());
    let proof = |journal: &Journal| {
        let source = journal.path.parent().unwrap();
        let index = journal.index(1);
        let boundary = journal::boundary(&index, source, 1, "F100").unwrap();
        journal::empty_biology(&index, source, 1, "F100", &boundary)
    };
    journal.write("F100", 1, json!({"event":"Location","StarSystem":"Origin","SystemAddress":1}));
    assert!(!proof(&journal), "a login and empty local history do not clear existing samples");
    journal.write("F100", 2, json!({"event":"Died"}));
    journal.write("F100", 2, sample("Analyse", 7));
    for _ in 0..150 {
        journal.write("F100", 2, json!({"event":"Music"}));
    }
    assert!(!proof(&journal), "a prior unsold sample could duplicate a mission specimen");
    journal.write("F100", 2, json!({"event":"SellOrganicData","MarketID":1,"BioData":[
        {"Species":"$test_species;","Variant":"$test_variant;","Value":100,"Bonus":20}
    ]}));
    assert!(proof(&journal), "verified itemized sales cleared the known inventory");
    journal.write("F100", 2, sample("Analyse", 8));
    journal.write("F100", 2, json!({"event":"SellOrganicData","MarketID":1,"timestamp":"2026-12-03T17:00:01Z","BioData":[
        {"Species":"$test_species;","Variant":"$different_variant;","Value":100,"Bonus":20}
    ]}));
    assert!(!proof(&journal), "a mismatched sale cannot clear the sample");
}

#[test]
fn collection_can_finish_early_and_redeem_only_the_analysed_species() {
    let fixture = Fixture::new("partial-collection");
    let db = fixture.db();
    let profile = db.parent().unwrap();
    let _lock = crate::lock_instance(profile).unwrap();
    offline(profile, StorageAction::InitializeV3).unwrap();
    let mut journal = Journal::new(profile);
    let scope = Scope { fid: "F100".into(), source: journal.path.parent().unwrap().to_str().unwrap().into() };
    let apply = |store: &mut ProfileStore, journal: &Journal, edit| {
        store.update(&db, &scope, edit, Timestamp::parse(TIME).unwrap(),
            Some(MissionContext {
                index: &journal.index(1), generation: 1, more: &mut false,
            }),
            || Ok(()), |_| Ok(false)).unwrap()
    };
    let mut choice = choice();
    if let Provenance::Search { collection, .. } = &mut choice.provenance {
        *collection = Some(Collection { species: vec!["Species A".into(), "Species B".into()], predicted: true });
    }
    let mut store = ProfileStore::open(&db).unwrap();
    let goal = crate::objectives::goal::interpret("Maximize income.").unwrap();
    let created = apply(&mut store, &journal, Some((0, Command::CreateActive(goal))));
    let id = created.memory.active.unwrap();
    journal.write("F100", 1, json!({"event":"Died"}));
    apply(&mut store, &journal, Some((created.revision, Command::AcceptMission(id, choice))));
    for line in [jump(), scan(), map()] {
        journal.write("F100", 2, line);
    }
    let organic = |kind, species: &str| {
        let mut line = sample(kind, 7);
        line["Species"] = species.into();
        line
    };
    journal.write("F100", 2, organic("Log", "Species B"));
    let provisional = apply(&mut store, &journal, None);
    assert_eq!(provisional.memory.missions[0].steps[3].evidence.len(), 1);
    drop(store);
    let mut store = ProfileStore::open(&db).unwrap();
    for kind in ["Log", "Sample", "Analyse"] {
        journal.write("F100", 2, organic(kind, "Species A"));
    }
    let collected = apply(&mut store, &journal, None);
    assert_eq!(collected.memory.missions[0].steps[3].evidence.len(), 3);
    let view = collected.memory.mission_view(id).unwrap();
    assert!(view.finish_early);
    assert!(view.action.as_deref().unwrap().contains("Species B"));
    assert_eq!(view.collection.as_deref(), Some("1 of 2 species analysed · 1 outstanding"));
    assert!(view.rewards.iter().any(|line| line.contains("held")));
    let closed = apply(&mut store, &journal, Some((collected.revision, Command::AbandonMission(id))));
    assert!(!closed.memory.has_current_mission(id));
    assert!(closed.memory.mission_lines(id).unwrap()[0].contains("Finished early"));
    journal.write("F100", 2, json!({"event":"SellOrganicData","MarketID":1,"BioData":[
        {"Species":"Species A","Value":100,"Bonus":20},{"Species":"Species B","Value":999,"Bonus":0}
    ]}));
    let sold = apply(&mut store, &journal, None);
    let lines = sold.memory.mission_lines(id).unwrap().join("\n");
    assert!(lines.contains("redeemed 120 Cr across 1 species") && !lines.contains("999 Cr"), "{lines}");
    assert!(lines.contains("Predicted species outstanding · Species B"), "{lines}");
    assert_eq!(sold.memory.missions, apply(&mut store, &journal, None).memory.missions);
}

#[test]
fn researched_trade_mission_verifies_markets_reopens_and_attributes_margin() {
    trade_mission_fixture(false, false);
}

#[test]
fn researched_trade_mission_tracks_travel_to_the_pickup() {
    trade_mission_fixture(true, false);
}

#[test]
fn researched_trade_mission_shows_interrupted_attribution() {
    trade_mission_fixture(false, true);
}

#[test]
fn trade_receipt_boundary_reopens_both_steps_and_rejects_folded_replay() {
    trade_mission_fixture(true, true);
}

fn trade_mission_fixture(travelling: bool, interrupt: bool) {
    use crate::objectives::assessment::{AssessmentEvidence, AssessmentResult, Selection, assess};
    use crate::objectives::executive::DecisionContext;
    use crate::objectives::{plan::fixture_input, tests::event};

    let (mut model, mut memory, mut searches) =
        crate::pages::exobio::evidence::colonia_fixture(false);
    let arrived = model.active().unwrap().location.last_arrival.0;
    event(
        &mut model,
        arrived + 1,
        "Loadout",
        r#"{"Ship":"sidewinder","ShipID":7,"CargoCapacity":20,"MaxJumpRange":20.0,"Rebuy":200,"Modules":[{"Slot":"Slot01_Size2","Item":"Int_CargoRack_Size2_Class1","On":true,"Health":1.0}]}"#,
    );
    event(
        &mut model,
        arrived + 2,
        "Docked",
        r#"{"StarSystem":"Colonia","SystemAddress":12345,"StationName":"Fixture Port","MarketID":50}"#,
    );
    if travelling {
        event(
            &mut model,
            arrived + 3,
            "FSDJump",
            r#"{"StarSystem":"Origin","SystemAddress":12346,"StarPos":[-2,0,0]}"#,
        );
    }
    model.active_mut().unwrap().inventory.cargo.updated = Timestamp(arrived + 2);
    memory.objectives[0].draft =
        crate::objectives::goal::interpret("Maximize income. Only trading.").unwrap();
    let gameplay = AssessmentEvidence::capture(&model, true);
    let AssessmentResult::Assessed(assessment) =
        assess(Some((&memory, 1)), Selection::Active, gameplay)
    else {
        panic!("active fixture");
    };
    let key = DecisionContext::income(&assessment, gameplay).unwrap();
    let now = Timestamp::now().0;
    searches.set_income_report(key, crate::assistant::research::Report::trade_fixture(&json!({
        "commodity":"Gold", "commodity_symbol":"gold", "tonnes":10, "hop_ly":4.0,
        "buy_at":{"station":"Fixture Port","system":"Colonia","system_address":12345,"market_id":50,
            "observed_unix":now-600,"stock":10,"price":100,"distance_ly":0.0,"age_hours":0.2},
        "sell_at":{"station":"Buyer Port","system":"Fixture Buyer","system_address":2,"market_id":70,
            "observed_unix":now-600,"demand":10,"price":250,"age_hours":0.2}
    })));
    let input = fixture_input(&memory, 1, &model, true).with_searches(&searches);
    let offer = input.generate(1).unwrap();
    let generated = input.mission_choices(&offer);
    assert_eq!(generated.len(), 1, "{offer:?}");
    assert_eq!(
        offer
            .mission
            .as_ref()
            .unwrap()
            .decision_context
            .as_ref()
            .unwrap()
            .offers[0]
            .id,
        "trade/50/70/gold/10"
    );
    let saved = memory.clone();
    let preview = |text| {
        crate::objectives::comparison::answer(
            text,
            gameplay.with_searches(Some(&searches)),
            Some((&memory, 1)),
        )
        .unwrap()
    };
    let (too_short, _) = preview(
        "Replan my income objective within 30 minutes ship 7 destination Fixture Buyer without combat",
    );
    assert!(
        too_short.contains("exceeds") && !too_short.contains("Buy 10 t Gold"),
        "{too_short}"
    );
    let (review, draft) = preview(
        "Replan my income objective within 33 minutes ship 7 destination Fixture Buyer without combat and propose an objective",
    );
    assert!(
        review.contains("Buy 10 t Gold") && review.contains("33 min"),
        "{review}"
    );
    let draft = draft.unwrap();
    let intent = crate::objectives::goal::IncomeIntent::from_draft(&draft).unwrap();
    for d in crate::objectives::goal::IncomeDomain::ALL {
        assert_eq!(
            intent.allows(d),
            d == crate::objectives::goal::IncomeDomain::Trading
        );
    }
    assert_eq!(draft.description, memory.objectives[0].draft.description);
    assert_eq!(intent.minutes, Some(33));
    assert_eq!(intent.destination.as_deref(), Some("fixture buyer"));
    for (text, why) in [
        ("Replan my income objective within 20 minutes", "exceeds"),
        (
            "Replan my income objective ship 13",
            "ship condition failed",
        ),
        (
            "Replan my income objective destination Sol",
            "buyer system differs",
        ),
        (
            "Replan my income objective budget 500 Cr",
            "purchase alone exceeds",
        ),
        (
            "Replan my income objective budget 2 million Cr",
            "fuel spending unverified",
        ),
    ] {
        let (out, offer) = preview(text);
        assert!(
            !out.contains("Buy 10 t Gold") && out.contains(why) && offer.is_none(),
            "{out}"
        );
    }
    assert_eq!(memory, saved);
    let choice = generated[0].clone();
    let mut cache = crate::objectives::plan::Recommendations::default();
    cache.refresh(input, 1);
    let displayed = input
        .with_recommendations(&cache)
        .recommendation(1)
        .unwrap();
    assert_eq!(input.mission_choices(&displayed), vec![choice.clone()]);
    let mut changed = model.clone();
    changed.set_source_generation(model.source_generation() + 1);
    let switched = fixture_input(&memory, 1, &changed, true).with_searches(&searches);
    assert!(
        switched
            .with_recommendations(&cache)
            .recommendation(1)
            .is_none()
    );
    assert!(memory.missions.is_empty());
    let steps = choice.preview_steps().collect::<Vec<_>>();
    assert_eq!(
        choice.preview_system_name(),
        if travelling {
            "Colonia"
        } else {
            "Fixture Buyer"
        }
    );
    assert_eq!(
        steps[0].starts_with("Travel to Fixture Port in Colonia"),
        travelling
    );
    assert!(steps[usize::from(travelling)].contains("buy 10 t Gold at Fixture Port in Colonia"));
    assert!(
        steps
            .iter()
            .any(|step| step.contains("Buyer Port in Fixture Buyer"))
    );

    let name = match (travelling, interrupt) {
        (true, true) => "trade-receipt-boundary",
        (false, true) => "researched-trade-interrupted",
        (true, false) => "researched-trade-travel",
        (false, false) => "researched-trade",
    };
    let fixture = Fixture::new(name);
    let db = fixture
        .db()
        .parent()
        .unwrap()
        .join("trade")
        .join(OBJECTIVE_DB);
    let profile = db.parent().unwrap();
    fs::create_dir(profile).unwrap();
    let _lock = crate::lock_instance(profile).unwrap();
    offline(profile, StorageAction::InitializeV3).unwrap();
    let mut journal = Journal::new(profile);
    let scope = Scope {
        fid: "F100".into(),
        source: journal.path.parent().unwrap().to_str().unwrap().into(),
    };
    let update = |store: &mut ProfileStore, journal: &Journal, edit| {
        store
            .update(
                &db,
                &scope,
                edit,
                Timestamp::parse(TIME).unwrap(),
                Some(MissionContext {
                    index: &journal.index(1),
                    generation: 1,
                    more: &mut false,
                }),
                || Ok(()),
                |_| Ok(false),
            )
            .unwrap()
    };
    let mut store = ProfileStore::open(&db).unwrap();
    let saved = update(
        &mut store,
        &journal,
        Some((0, Command::CreateActive(memory.objectives[0].draft.clone()))),
    );
    let id = saved.memory.active.unwrap();
    if travelling && interrupt {
        let Provenance::Trade { mut route } = choice.provenance else { panic!() };
        route.tonnes = 25;
        route.quoted_cost = 2500;
        route.quoted_gross = 6250;
        update(&mut store, &journal, Some((saved.revision, Command::AcceptMission(id, route.choice()))));
        for (sale, market, system, step) in [(false, 50, 12345, 1), (true, 70, 2, 3)] {
            journal.write("F100", system, json!({"event":"Docked","MarketID":market,"SystemAddress":system,
                "StationName": if sale {"Buyer Port"} else {"Fixture Port"}}));
            let line = |i: u64| {
                let mut event = if sale {
                    json!({"event":"MarketSell","MarketID":70,"Type":"Gold","Count":1,"SellPrice":250+i,"TotalSale":250+i})
                } else {
                    json!({"event":"MarketBuy","MarketID":50,"Type":"Gold","Count":1,"BuyPrice":100+i,"TotalCost":100+i})
                };
                event["timestamp"] = json!(format!("2026-12-03T17:0{}:{i:02}Z", u8::from(sale)));
                event
            };
            for n in 1..=25 {
                journal.write("F100", system, line(n));
                if n < 23 { continue; }
                let snapshot = update(&mut store, &journal, None);
                let plan = &snapshot.memory.missions[0];
                let s = &plan.steps[step];
                let total = n * if sale {250} else {100} + n*(n+1)/2;
                assert_eq!(s.totals(), Some((n, total)), "{:?}",plan.state);
                assert_eq!(s.evidence.len(), (n as usize).min(MAX_EVIDENCE));
                assert_eq!(s.completed_at.is_some(), n == 25);
                if n == 25 {
                    let mut invalid = plan.clone();
                    let row = &mut invalid.steps[step].evidence[0];
                    assert_eq!(row.observation.folded.len(), 1);
                    row.observation.folded[0] = row.locator.digest;
                    assert!(invalid.validate().is_err());
                }
                assert_eq!(plan.state == Lifecycle::Completed, sale && n == 25);
                let view = snapshot.memory.mission_view(id).unwrap();
                assert_eq!(view.acquisition_cost, Some(if sale {2825} else {total}));
                assert_eq!(view.gross_sale, sale.then_some(total));
                drop(store);
                store = ProfileStore::open(&db).unwrap();
                journal.write("F100", system, line(1));
                let replay = update(&mut store, &journal, None);
                assert_eq!(replay.memory.missions[0].steps, plan.steps);
                assert_eq!(replay.memory.missions[0].state, plan.state);
            }
        }
        let done = update(&mut store, &journal, None);
        let view = done.memory.mission_view(id).unwrap();
        assert!(view.completed && view.historical && view.leg.is_none());
        assert!(view.rewards.join(" ").contains("3750 Cr commodity margin"));
        assert_eq!(done.memory.active, Some(id));
        assert_eq!(view.reward_rows.iter().filter(|row| row.basis.contains("2 receipts through")).count(), 2);
        drop(store);
        offline(profile, StorageAction::PrepareAlpha36).unwrap();
        if let Some(exe) = std::env::var_os("PRAETORIUM_TEST_ALPHA36") {
            let result = std::process::Command::new(exe)
                .args(["--objective-storage", "recover-v3"])
                .arg(profile.with_file_name("trade.alpha36-fallback"))
                .output().unwrap();
            assert!(result.status.success(), "{result:?}");
        }
        return;
    }
    let approval = if !travelling && !interrupt {
        Command::ApproveIncomeTrip {
            draft,
            choice: choice.clone(),
        }
    } else {
        Command::AcceptMission(id, choice.clone())
    };
    let accepted = update(&mut store, &journal, Some((saved.revision, approval)));
    let id = accepted.memory.active.unwrap();
    if !travelling && !interrupt {
        assert_ne!(Some(id), saved.memory.active);
        assert!(
            accepted
                .memory
                .objective(saved.memory.active.unwrap())
                .is_some()
        );
    }
    let view = accepted.memory.mission_view(id).unwrap();
    let action = view.action.as_deref().unwrap();
    assert!(
        action.contains("Buy 10 t Gold at Fixture Port in Colonia"),
        "{action}"
    );
    assert!(
        action.contains("sell at Buyer Port in Fixture Buyer"),
        "{action}"
    );
    assert!(view.rewards.is_empty(), "{:?}", view.rewards);
    let pickup = view.leg.clone().unwrap();
    assert_eq!(pickup.system, "Colonia");
    assert_eq!(pickup.site, "Fixture Port");
    assert_eq!(view.confirmed, 0);
    let ask = |snapshot: &Memory, question: &str, expected: &str| {
        use crate::assistant::{
            AssistantService,
            mission::{Context, Target as Channel},
        };
        let mut svc = AssistantService::default();
        svc.sync_scope(&crate::settings::AiSettings::default(), &model);
        let context = Context {
            model: &model,
            live: true,
            snapshot: Some((snapshot, 1)),
            plan: None,
            searches: None,
        };
        svc.submit_conversation(question.into(), Channel::Ask, context, |_, _, _| {
            panic!("local evidence required")
        });
        let answer = svc
            .exchanges
            .last()
            .unwrap()
            .answer
            .as_ref()
            .unwrap()
            .as_ref()
            .unwrap();
        assert!(answer.contains(expected), "{answer}");
    };
    let purchase_step = usize::from(travelling);
    if travelling {
        journal.write("F100", 12345, json!({"event":"Docked","MarketID":51,"SystemAddress":12345,"StationName":"Wrong dock"}));
        assert!(
            update(&mut store, &journal, None).memory.missions[0].steps[0]
                .completed_at
                .is_none()
        );
        journal.write("F100", 12345, json!({"event":"Docked","MarketID":50,"SystemAddress":12345,"StationName":"Fixture Port"}));
        assert!(
            update(&mut store, &journal, None).memory.missions[0].steps[0]
                .completed_at
                .is_some()
        );
    }
    let before_purchase = update(&mut store, &journal, None);
    let buy = json!({"event":"MarketBuy","MarketID":50,"Type":"Gold","Count":10,"BuyPrice":105,"TotalCost":1050});
    journal.write("F200", 12345, buy.clone());
    journal.write("F100",12345,json!({"event":"MarketBuy","timestamp":"2026-12-03T16:59:00Z","MarketID":50,"Type":"Gold","Count":10,"BuyPrice":105,"TotalCost":1050}));
    assert!(
        update(&mut store, &journal, None).memory.missions[0].steps[purchase_step]
            .completed_at
            .is_none()
    );
    if travelling {
        let partial = json!({"event":"MarketBuy","MarketID":50,"Type":"Gold","Count":4,"BuyPrice":90,"TotalCost":360});
        journal.write("F100", 12345, partial.clone());
        journal.write("F100",12345,json!({"event":"Cargo","Vessel":"Ship","Count":6,"Inventory":[{"Name":"Gold","Count":4},{"Name":"Gold","Count":2,"MissionID":42}]}));
        journal.write("F100",12345,json!({"event":"CargoDepot","MissionID":42,"CargoType":"Silver","UpdateType":"Deliver","Count":2}));
        journal.write(
            "F100",
            12345,
            json!({"event":"MissionCompleted","MissionID":42,"Reward":3000}),
        );
        journal.write("F100",12345,json!({"event":"MarketBuy","MarketID":50,"Type":"Silver","Count":2,"BuyPrice":90,"TotalCost":180}));
        journal.write(
            "F100",
            12345,
            json!({"event":"RefuelAll","Cost":25,"Amount":1.0}),
        );
        let part = update(&mut store, &journal, None);
        let stop = part.memory.current_mission(id).unwrap().leg.unwrap().stop.unwrap();
        assert_eq!(stop.remaining, stop.route.tonnes - 4);
        ask(
            &part.memory,
            "What is the next mission step?",
            "Buy 6 t more",
        );
        let v = part.memory.current_mission(id).unwrap();
        assert_eq!(v.acquisition_cost, Some(360));
        assert_eq!(v.held_cost, Some((4,360)));
        assert!(v.action.unwrap().contains("Buy 6 t more"));
        assert_eq!(v.leg.unwrap().system, "Colonia");
        drop(store);
        store = ProfileStore::open(&db).unwrap();
        journal.write("F100", 12345, partial);
        journal.write("F100",12345,json!({"event":"MarketBuy","MarketID":50,"Type":"Gold","Count":6,"BuyPrice":115,"TotalCost":690}));
    } else {
        journal.write("F100", 12345, buy);
    }
    let bought = update(&mut store, &journal, None);
    assert!(
        bought.memory.missions[0].steps[purchase_step]
            .completed_at
            .is_some()
    );
    let delivery = bought.memory.current_mission(id).unwrap();
    assert_eq!(delivery.confirmed, purchase_step + 1);
    assert!(delivery.route_warning("Detour").is_some());
    assert!(delivery.route_warning("Fixture Buyer").is_none());
    let leg = delivery.leg.unwrap();
    assert_eq!(leg.system, "Fixture Buyer");
    assert_eq!(leg.site, "Buyer Port");
    let mut navigation = crate::pages::navigation::NavUi::default();
    let mut other_source = bought.memory.clone();
    other_source.missions[0].activation.identity[0] ^= 1;
    assert!(!navigation.prepare_mission_leg(&other_source, &leg));
    let mut stale = leg.clone();
    stale.version.1 -= 1;
    assert!(!navigation.prepare_mission_leg(&bought.memory, &stale));
    assert!(!navigation.prepare_mission_leg(&bought.memory, &pickup));
    assert!(navigation.prepare_mission_leg(&bought.memory, &leg));
    if interrupt {
        journal.write("F100", 12345, json!({"event":"MarketSell","MarketID":50,"Type":"Gold","Count":10,"SellPrice":120,"TotalSale":1200}));
        let interrupted = update(&mut store, &journal, None);
        assert_eq!(interrupted.memory.missions[0].state, Lifecycle::Blocked);
        let view = interrupted.memory.mission_view(id).unwrap();
        assert!(view.leg.is_none());
        assert!(!navigation.prepare_mission_leg(&interrupted.memory, &leg));
        let action = view.action.as_deref().unwrap();
        assert!(
            action.contains("Cargo attribution is interrupted")
                && action.contains("hold and journal"),
            "{action}"
        );
        assert_eq!(view.rewards, ["Journal purchase · 1,050 Cr"]);
        return;
    }
    drop(store);
    let mut store = ProfileStore::open(&db).unwrap();
    let reopened = update(&mut store, &journal, None);
    assert_eq!(reopened.memory.missions[0].choice, choice);
    assert_eq!(
        reopened.memory.current_mission(id).unwrap().leg.as_ref(),
        Some(&leg)
    );
    journal.write(
        "F100",
        99,
        json!({"event":"FSDJump","StarSystem":"Detour","SystemAddress":99}),
    );
    let detour = update(&mut store, &journal, None);
    let current = detour.memory.current_mission(id).unwrap().leg.unwrap();
    assert_eq!(current.target(), leg.target());
    let buyer = current.stop.as_ref().unwrap();
    assert!(!buyer.pickup);
    assert_eq!(buyer.route.delivery.id, 70);
    assert_eq!(buyer.remaining, buyer.route.tonnes);
    assert!(!navigation.prepare_mission_leg(&detour.memory, &leg));
    assert!(navigation.prepare_mission_leg(&detour.memory, &current));
    journal.write(
        "F100",
        2,
        json!({"event":"Docked","MarketID":71,"SystemAddress":2,"StationName":"Other Port"}),
    );
    assert!(
        update(&mut store, &journal, None).memory.missions[0].steps[purchase_step + 1]
            .completed_at
            .is_none()
    );
    journal.write(
        "F100",
        2,
        json!({"event":"Docked","MarketID":70,"SystemAddress":2,"StationName":"Buyer Port"}),
    );
    let arrived = update(&mut store, &journal, None);
    assert!(!arrived.memory.mission_view(id).unwrap().completed);
    assert!(
        arrived
            .memory
            .mission_view(id)
            .unwrap()
            .gross_sale
            .is_none()
    );
    if travelling {
        let sale = json!({"event":"MarketSell","MarketID":70,"Type":"Gold","Count":3,"SellPrice":170,"TotalSale":510});
        journal.write("F100", 2, sale.clone());
        let part = update(&mut store, &journal, None);
        ask(
            &part.memory,
            "Show mission rewards",
            "195 Cr realized margin",
        );
        crate::pages::dashboard::trade_results_for_test(
            model.active().unwrap(),
            &part.memory,
            "195 Cr realized margin",
        );
        let v = part.memory.current_mission(id).unwrap();
        assert!(v.action.unwrap().contains("Sell 7 t more"));
        assert!(v.rewards.join(" ").contains("195 Cr realized margin"));
        assert!(v.settlement.recorded_expenses.unwrap().contains("25 Cr"));
        drop(store);
        offline(profile, StorageAction::PrepareAlpha36).unwrap();
        let sibling = profile.with_file_name("trade.alpha36-fallback");
        if let Some(exe) = std::env::var_os("PRAETORIUM_TEST_ALPHA36") {
            let result = std::process::Command::new(exe)
                .args(["--objective-storage", "recover-v3"])
                .arg(&sibling)
                .output()
                .unwrap();
            assert!(result.status.success(), "{result:?}");
        }
        let mut legacy = ProfileStore::open(&sibling.join(OBJECTIVE_DB)).unwrap();
        let projected = legacy
            .update(
                &sibling.join(OBJECTIVE_DB),
                &scope,
                None,
                Timestamp::parse(TIME).unwrap(),
                None,
                || Ok(()),
                |_| Ok(false),
            )
            .unwrap();
        assert_eq!(projected.memory.missions[0].state, Lifecycle::Blocked);
        assert_eq!(
            projected.memory.mission_view(id).unwrap().acquisition_cost,
            Some(1050)
        );
        drop(legacy);
        store = ProfileStore::open(&db).unwrap();
        journal.write("F100", 2, sale);
        journal.write("F100",2,json!({"event":"MarketSell","MarketID":70,"Type":"Gold","Count":7,"SellPrice":270,"TotalSale":1890}));
    } else {
        journal.write("F100", 2, json!({"event":"MarketSell","MarketID":70,"Type":"Gold","Count":10,"SellPrice":240,"TotalSale":2400}));
    }
    let settled = update(&mut store, &journal, None);
    assert!(
        settled
            .memory
            .mission_lines(id)
            .unwrap()
            .join("\n")
            .contains("1350 Cr commodity margin")
    );
    let mut receipts = vec![
        "Journal purchase · 1,050 Cr",
        "Journal sale · 2,400 Cr gross · 1350 Cr commodity margin before operating costs",
    ];
    if travelling {
        receipts.push("1325 Cr after 25 Cr recorded fuel and services. Other costs may apply.");
    }
    assert_eq!(settled.memory.mission_view(id).unwrap().rewards, receipts);
    assert_eq!(settled.memory.missions[0].state, Lifecycle::Completed);
    assert!(!navigation.prepare_mission_leg(&settled.memory, &leg));
    if travelling {
        ask(
            &settled.memory,
            "Show mission rewards",
            "1350 Cr commodity margin",
        );
        crate::pages::dashboard::trade_results_for_test(
            model.active().unwrap(),
            &settled.memory,
            "1350 Cr commodity margin",
        );
        assert_eq!(
            crate::pages::dashboard::mission_state_for_test(
                model.active().unwrap(),
                &settled.memory
            ),
            "Active"
        );
    }
    let history = settled.memory.mission_view(id).unwrap();
    assert_eq!(history.confirmed, history.timeline.len());
    assert!(history.historical && history.leg.is_none() && history.last_confirmed.is_some());
    assert_eq!(
        settled.memory.objective(id).unwrap().status,
        Status::Running
    );
    if travelling {
        let plan = &before_purchase.memory.missions[0];
        let src = journal.path.parent().unwrap().to_owned();
        let anchor = journal::boundary(&journal.index(1), &src, 1, "F100").unwrap();
        assert!(journal::after(&journal.index(1), &src, 2, "F100", &anchor).is_none());
        assert!(journal::after(&journal.index(1), profile, 1, "F100", &anchor).is_none());
        // Replay each contradictory event against the saved purchase step.
        for row in [
            json!({"event":"Cargo","Vessel":"Ship","Count":10,"Inventory":[{"Name":"Gold","Count":10}]}),
            json!({"event":"MarketBuy","MarketID":50,"Type":"Gold","Count":10,"BuyPrice":90,"TotalCost":901}),
            json!({"event":"MarketBuy","MarketID":50,"Type":"Gold","Count":11,"BuyPrice":90,"TotalCost":990}),
            json!({"event":"Loadout","ShipID":91}),
            json!({"event":"MarketSell","MarketID":70,"Type":"Gold","Count":10,"SellPrice":240,"TotalSale":2400}),
        ] {
            journal.write("F100", 12345, row);
        }
        let batch = journal::after(&journal.index(1), &src, 1, "F100", &anchor).unwrap();
        assert_eq!(batch.events.len(), 5);
        let mut probe = plan.clone();
        for event in &batch.events {
            assert!(probe.apply(event).is_err());
            assert_eq!(&probe, plan);
        }
    }
    assert_eq!(
        update(&mut store, &journal, None).memory.missions,
        settled.memory.missions
    );
}

#[test]
fn researched_mining_mission_runs_and_survives_offline_rollback_and_restore() {
    use crate::objectives::assessment::{AssessmentEvidence, AssessmentResult, Selection, assess};
    use crate::objectives::executive::DecisionContext;
    use crate::objectives::{plan::fixture_input, tests::event};

    let (mut model, mut memory, mut searches) = crate::pages::exobio::evidence::colonia_fixture(false);
    let arrived = model.active().unwrap().location.last_arrival.0;
    event(&mut model, arrived + 1, "Loadout",
        r#"{"Ship":"sidewinder","ShipID":7,"CargoCapacity":20,"Modules":[{"Slot":"SmallHardpoint1","Item":"Hpt_MiningLaser_Fixed_Small","On":true,"Health":1.0},{"Slot":"Slot01","Item":"Int_Refinery_Size2_Class1","On":true,"Health":1.0}]}"#);
    model.active_mut().unwrap().inventory.cargo.updated = Timestamp(arrived + 1);
    model.active_mut().unwrap().inventory.cargo.items.push(nexus_model::inventory::CargoEntry {
        symbol:"platinum".into(),count:2,..Default::default()
    });
    let goal = crate::objectives::goal::interpret("Create a mining mission for 3 t Platinum").unwrap();
    memory.objectives[0].draft = goal.clone();
    let gameplay = AssessmentEvidence::capture(&model, true);
    let AssessmentResult::Assessed(assessment) = assess(Some((&memory, 1)), Selection::Active, gameplay) else { panic!("active fixture") };
    let at = Timestamp::now().0 - 60;
    searches.set_income_report(DecisionContext::income(&assessment, gameplay).unwrap(),
        crate::assistant::research::Report::mining_fixture(&json!({
            "commodity":"Platinum","commodity_symbol":"platinum",
            "hotspots":[{"ring":"Fixture A Ring","system":"Fixture Ring","system_address":10,"ring_type":"Metallic","distance_ly":4.0}],
            "best_sell_prices":[{"station":"Buyer Port","system":"Fixture Buyer","system_address":2,"market_id":70,
                "observed_unix":at,"demand":20,"price":200000,"distance_ly":5.0,"fleet_carrier":false}]
        })));
    let input = fixture_input(&memory, 1, &model, true).with_searches(&searches);
    let plan = input.generate(1).unwrap();
    let choices = input.mission_choices(&plan);
    assert_eq!(choices.len(), 1);
    assert_eq!(choices[0].activity, Activity::Mining);
    let primary = plan.primary().unwrap();
    assert_eq!(primary.id,choices[0].opportunity_id());
    assert!(!primary.action.contains("Vista"));
    {
        use crate::assistant::{AssistantService, mission};
        let mut assistant=AssistantService::default();
        assistant.sync_scope(&crate::settings::AiSettings::default(), &model);
        let context=mission::Context{snapshot:Some((&memory,1)),model:&model,live:true,
            plan:Some(input),searches:Some(&searches)};
        assistant.submit_conversation("Make that a mission".into(),mission::Target::Ask,context,|_,_,_|panic!("native review"));
        let answer=assistant.exchanges.last().unwrap().answer.as_ref().unwrap().as_ref().unwrap();
        assert!(answer.contains("Fixture A Ring") && answer.contains("Buyer Port") && answer.contains("Nothing has been accepted"),"{answer}");
        assert!(!memory.has_current_mission(1));
    }
    let choice = choices[0].clone();
    let steps = choice.preview_steps().collect::<Vec<_>>();
    let Provenance::Trade { route } = &choice.provenance else { panic!("mining route expected") };
    assert_eq!(choice.preview_system_name(), route.pickup.system);
    assert!(steps[0].contains("Fixture A Ring"));
    assert!(steps.iter().any(|step| step.contains("Buyer Port")));

    let fixture = Fixture::new("mining-mission-recovery");
    let nested=fixture.db().parent().unwrap().join("source");
    fs::create_dir(&nested).unwrap();
    let db = nested.join(OBJECTIVE_DB);
    let profile = db.parent().unwrap();
    let _lock = crate::lock_instance(profile).unwrap();
    let mut journal = Journal::new(profile);
    let scope = Scope { fid: "F100".into(), source: journal.path.parent().unwrap().to_str().unwrap().into() };
    let mut legacy = crate::objectives::store::Store::open(&db).unwrap();
    legacy.update(&scope, Some((0, Command::CreateActive(draft("Legacy fixture", Criterion::Manual(1))))),
        Timestamp::parse(TIME).unwrap(), |_| Ok(false)).unwrap();
    drop(legacy);
    offline(profile, StorageAction::Migrate).unwrap();
    offline(profile, StorageAction::MigrateV3).unwrap();
    // Optional offline compatibility probe. The executable only sees the
    // disposable migrated fixture, never the ordinary commander profile.
    let probe = |newer: bool| {
        let Some(exe) = std::env::var_os("PRAETORIUM_TEST_ALPHA35") else {return};
        let original = fs::read(&db).unwrap();
        for op in if newer { &["recover-v3","rollback-v3"][..] } else { &["recover-v3"][..] } {
            let result = std::process::Command::new(&exe)
                .args(["--objective-storage",op]).arg(profile).output().unwrap();
            assert_eq!(result.status.code(), Some(if newer {2} else {0}), "{op} {result:?}");
            assert_eq!(fs::read(&db).unwrap(),original,"older reader changed the fixture");
        }
    };
    drop(_lock);
    probe(false);
    let _lock=crate::lock_instance(profile).unwrap();
    let update = |store: &mut ProfileStore, journal: &Journal, edit| {
        store.update(&db, &scope, edit, Timestamp::parse(TIME).unwrap(),
            Some(MissionContext { index: &journal.index(1), generation: 1, more: &mut false }),
            || Ok(()), |_| Ok(false)).unwrap()
    };
    let mut store = ProfileStore::open(&db).unwrap();
    let prior = update(&mut store, &journal, None);
    let saved = update(&mut store, &journal, Some((prior.revision, Command::CreateActive(goal.clone()))));
    let id = saved.memory.active.unwrap();
    let accepted = update(&mut store, &journal, Some((saved.revision, Command::AcceptMission(id, choice.clone()))));
    let view = accepted.memory.mission_view(id).unwrap();
    let action = view.action.as_deref().unwrap();
    assert!(action.starts_with("Enter the mining ring."), "{action}");
    assert!(action.contains("Enter Fixture A Ring in Fixture Ring, refine 3 t Platinum"), "{action}");
    assert!(action.contains("sell at Buyer Port in Fixture Buyer"), "{action}");
    assert!(view.rewards.is_empty(), "{:?}", view.rewards);
    assert_eq!(route.reserved,2);
    let mut stale=accepted.memory.missions[0].clone();
    stale.objective=memory.active.unwrap();
    assert!(crate::assistant::research::can_start_mining(route, model.active().unwrap(), Timestamp::now()));
    let mut changed=route.clone();
    changed.reserved+=1;
    assert!(!crate::assistant::research::can_start_mining(&changed, model.active().unwrap(), Timestamp::now()));
    if let Provenance::Trade {route}=&mut stale.choice.provenance {route.oldest_quote_at=Timestamp(1);}
    let recovery=recovery::Inputs::capture(&stale,gameplay).expect("stale quote review")
        .recommend(||input.recovery_choices(&stale));
    assert_eq!(recovery.choices,vec![choice.clone()]);
    assert!(matches!(recovery.command(&choice),Command::ReplaceMission(..)));
    assert_eq!(accepted.memory.missions[0].choice,choice);
    journal.write("F100", 10, json!({"event":"SupercruiseExit","SystemAddress":10,"Body":"Fixture A Ring","BodyType":"PlanetaryRing"}));
    journal.write("F100", 10, json!({"event":"MiningRefined","Type":"Platinum"}));
    journal.write("F100", 10, json!({"event":"MiningRefined","Type":"Gold"}));
    journal.write("F100", 10, json!({"event":"MiningRefined","Type":"Platinum"}));
    journal.write("F100", 10, json!({"event":"MiningRefined","Type":"Platinum","timestamp":"2026-12-03T17:00:01Z"}));
    journal.write("F100", 10, json!({"event":"EjectCargo","timestamp":"2026-12-03T17:00:02Z","Type":"Platinum","Count":1}));
    journal.write("F100", 10, json!({"event":"Cargo","Vessel":"Ship","Count":4,"Inventory":[{"Name":"Gold","Count":1},{"Name":"Platinum","Count":3}]}));
    let partial = update(&mut store, &journal, None);
    assert!(partial.memory.mission_view(id).unwrap().action.unwrap().contains("1/3 t"));
    assert!(partial.memory.missions[0].steps[1].completed_at.is_none());
    drop(store);
    let mut store = ProfileStore::open(&db).unwrap();
    journal.write("F100", 10, json!({"event":"LoadGame","ShipID":7,"FID":"F100"}));
    for t in [3,4,5] { journal.write("F100", 10, json!({"event":"MiningRefined","Type":"Platinum","timestamp":format!("2026-12-03T17:00:0{t}Z")})); }
    let refined = update(&mut store, &journal, None);
    assert!(refined.memory.missions[0].steps[1].completed_at.is_some());
    drop(store);
    let mut store = ProfileStore::open(&db).unwrap();
    assert_eq!(update(&mut store, &journal, None).memory.missions[0].choice, choice);
    journal.write("F100", 2, json!({"event":"Docked","SystemAddress":2,"MarketID":70,"StationName":"Buyer Port"}));
    journal.write("F100", 2, json!({"event":"MarketSell","MarketID":70,"Type":"platinum","timestamp":"2026-12-03T17:00:06Z","Count":1,"SellPrice":170000,"TotalSale":170000}));
    journal.write("F100", 2, json!({"event":"MarketSell","MarketID":70,"Type":"platinum","timestamp":"2026-12-03T17:00:06Z","Count":1,"SellPrice":170000,"TotalSale":170000}));
    journal.write("F100", 2, json!({"event":"MarketSell","MarketID":70,"Type":"gold","Count":2,"SellPrice":10,"TotalSale":20}));
    let part = update(&mut store, &journal, None);
    assert!(part.memory.mission_view(id).unwrap().action.unwrap().contains("Sold 1/3 t"));
    assert_eq!(part.memory.mission_view(id).unwrap().gross_sale, Some(170000));
    journal.write("F100", 2, json!({"event":"CargoTransfer","timestamp":"2026-12-03T17:00:07Z","Transfers":[{"Type":"platinum","Count":2,"Direction":"ToCarrier"}]}));
    let loss=update(&mut store,&journal,None);
    let v=loss.memory.mission_view(id).unwrap();
    assert!(v.action.unwrap().contains("Refine 1 t more"));
    assert_eq!(v.gross_sale,Some(170000));
    drop(store);
    let preserved=fs::read(&db).unwrap();
    fs::create_dir(profile.join("other")).unwrap();
    fs::write(profile.join("other/records"),b"records and receipts").unwrap();
    offline(profile,StorageAction::PrepareAlpha35).unwrap();
    assert!(offline(profile,StorageAction::PrepareAlpha35).is_err());
    let copy=profile.with_file_name("source.alpha35-fallback");
    assert_eq!(fs::read(copy.join("other/records")).unwrap(),b"records and receipts");
    assert_eq!(fs::read(&db).unwrap(),preserved);
    if let Some(exe)=std::env::var_os("PRAETORIUM_TEST_ALPHA35"){
        let check=std::process::Command::new(exe).args(["--objective-storage","recover-v3"]).arg(&copy).output().unwrap();
        assert!(check.status.success(),"{check:?}");
    }
    let _copy_lock=crate::lock_instance(&copy).unwrap();
    offline(&copy,StorageAction::RestoreV3).unwrap();
    assert_eq!(fs::read(copy.join(OBJECTIVE_DB)).unwrap(),preserved);
    assert_eq!(fs::read(copy.join("other/records")).unwrap(),b"records and receipts");
    drop(_lock);
    probe(true);
    let _lock=crate::lock_instance(profile).unwrap();
    // Alpha.35 verifies every mission at startup before writing or projecting V3.
    // Its untagged cursor decoder must reject this newer checkpoint in full.
    {
        let conn=rusqlite::Connection::open_with_flags(&db,rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
        let bytes:Vec<u8>=conn.query_row("SELECT cursor FROM mission_plan",[],|r|r.get(0)).unwrap();
        type Legacy=(Cursor,Option<Cursor>,Option<Cursor>);
        type Measured=(Cursor,Option<Cursor>,Option<Cursor>,Value);
        assert!(serde_json::from_slice::<Legacy>(&bytes).is_err());
        assert!(serde_json::from_slice::<Measured>(&bytes).is_err());
        let checkpoint:Value=serde_json::from_slice(&bytes).unwrap();
        assert_eq!(checkpoint[4]["gross"],170000);
        assert_eq!(checkpoint[4]["lost"],3);
    }
    let mut store=ProfileStore::open(&db).unwrap();
    assert_eq!(update(&mut store,&journal,None).memory.missions,loss.memory.missions);
    journal.write("F100", 10, json!({"event":"SupercruiseExit","SystemAddress":10,"Body":"Fixture A Ring"}));
    journal.write("F100", 10, json!({"event":"MiningRefined","Type":"Platinum","timestamp":"2026-12-03T17:00:08Z"}));
    journal.write("F100", 2, json!({"event":"Docked","SystemAddress":2,"MarketID":70,"StationName":"Buyer Port"}));
    journal.write("F100", 2, json!({"event":"MarketSell","timestamp":"2026-12-03T17:00:09Z","MarketID":70,"Type":"platinum","Count":2,"SellPrice":160000,"TotalSale":320000}));
    let settled = update(&mut store, &journal, None);
    assert_eq!(settled.memory.missions[0].state, Lifecycle::Completed);
    assert!(settled.memory.mission_lines(id).unwrap().join("\n").contains("490,000 Cr gross"));
    assert_eq!(settled.memory.mission_view(id).unwrap().rewards, [
        "Journal mining sale · 490,000 Cr gross. Operating costs are unverified.",
    ]);
    drop(store);

    offline(profile, StorageAction::RollbackV3).unwrap();
    let mut fallback = ProfileStore::open(&db).unwrap();
    let projected = fallback.update(&db, &scope, None, Timestamp::ZERO, None, || Ok(()), |_| Ok(false)).unwrap();
    assert!(projected.memory.missions.is_empty());
    assert_eq!(projected.memory.objective(id).unwrap().draft, goal);
    drop(fallback);
    offline(profile, StorageAction::RestoreV3).unwrap();
    let mut restored = ProfileStore::open(&db).unwrap();
    assert_eq!(update(&mut restored, &journal, None).memory.missions, settled.memory.missions);
}

#[test]
fn recovery02_mapping_advice_after_completion() {
    use crate::assistant::{AssistantService, mission::{Context, Target as Channel}};
    use crate::objectives::{goal, plan::{fixture_input, mapping_fixture}, tests::event};
    let (mut model, mut memory) = mapping_fixture();
    memory.objectives[0].draft = goal::interpret("Maximize my income.").unwrap();
    populate_mission_fixture(&mut memory, false);
    let accepted = &mut memory.missions[0];
    accepted.choice.target = Target { system: "Sol".into(), body: "Sol A".into(),
        system_id: Some(10477373803), body_id: Some(1) };
    accepted.outcome = Some(outcome::Track::new(&accepted.choice, Timestamp(5), true));
    accepted.steps[0].evidence.push(Evidence {
        locator: accepted.cursor.clone(), at: Timestamp(6), kind: Kind::Mapping,
        observation: Observed { system: 10477373803, body: Some(1), species: None, variant: None, folded: vec![], commerce: None },
    });
    accepted.steps[0].completed_at = Some(Timestamp(6));
    accepted.state = Lifecycle::Completed;
    event(&mut model, 6, "SAAScanComplete", r#"{"SystemAddress":10477373803,"BodyID":1,"BodyName":"Sol A","ProbesUsed":3,"EfficiencyTarget":5}"#);
    let question = "Should I map any other planets in this system before returning to sell my exploration data to maximize my income?";
    let context = Context { model: &model, live: true, snapshot: Some((&memory, 1)),
        plan: Some(fixture_input(&memory, 1, &model, true)), searches: None };
    let before = memory.clone();
    let mut service = AssistantService::default();
    service.sync_scope(&crate::settings::AiSettings::default(), &model);
    let mut calls = Vec::new();
    service.submit_conversation(question.into(), Channel::Ask, context, |_, _, id| calls.push(id));
    assert!(!nexus_ai::budget::TaskClass::is_income_objective(question));
    let shared = context.shared_memory(1).unwrap().call(crate::objectives::RETRIEVE, &serde_json::json!({})).unwrap();
    assert!(shared.to_string().contains("No sale confirmed"), "{shared}");
    let scans: Vec<serde_json::Value> = shared["mission_evidence"].as_array().unwrap().iter()
        .filter_map(|fact| serde_json::from_str(fact.as_str()?).ok()).collect();
    assert_eq!(scans[0]["body"], "Sol B");
    assert!(scans[0]["estimated_extra_dss_cr"].as_u64().unwrap() > 0);
    assert_eq!(scans[1]["body"], "Sol A");
    assert_eq!(scans[1]["commander_mapped"], true);
    assert!(scans[1]["estimated_extra_dss_cr"].is_null());
    service.submit_conversation("What have I actually earned?".into(), Channel::Ask, context,
        |_, _, _| panic!("reward evidence is local"));
    let answer = service.exchanges.last().unwrap().answer.as_ref().unwrap().as_ref().unwrap();
    assert!(answer.contains("No sale confirmed"), "{answer}");
    assert_eq!(service.session_usage(), (0, 0));
    assert_eq!(before, memory);
    assert_eq!(calls, [Some(1)], "the entire question requires scoped advice");
    assert!(service.objective_offer(&model, std::time::Instant::now()).is_none());
}

mod conversation;

#[test]
fn recovery03_cluster_and_commitment() {
    for transition in [None, Some("SupercruiseExit"), Some("Location"), Some("LoadGame")] {
        check_cluster_transition(transition);
    }
}

fn check_cluster_transition(transition: Option<&str>) {
    use crate::assistant::mission::Context;
    use crate::objectives::{
        goal,
        plan::{fixture_input, mapping_fixture},
        tests::event,
    };
    let (mut model, mut memory) = mapping_fixture();
    memory.objectives[0].draft = goal::interpret("Maximize my income.").unwrap();
    for (id, name, mass, ls) in [
        (3, "Sol A 5", 10., 1920.),
        (4, "Sol B 4", 1., 41029.),
        (5, "Sol B 1", 1., 40900.),
        (6, "Sol B 2", 0.8, 42000.),
    ] {
        event(
            &mut model,
            6 + id,
            "Scan",
            &serde_json::json!({
                "ScanType":"Detailed","SystemAddress":10477373803_u64,"StarSystem":"Sol",
                "BodyID":id,"BodyName":name,"PlanetClass":"Earthlike body","MassEM":mass,
                "DistanceFromArrivalLS":ls,"WasMapped":false,"WasDiscovered":false
            })
            .to_string(),
        );
    }
    event(
        &mut model,
        13,
        "ApproachBody",
        r#"{"StarSystem":"Sol","SystemAddress":10477373803,"Body":"Sol B 4","BodyID":4}"#,
    );
    event(
        &mut model,
        14,
        "SAAScanComplete",
        r#"{"SystemAddress":10477373803,"BodyID":4,"BodyName":"Sol B 4","ProbesUsed":3,"EfficiencyTarget":5}"#,
    );
    let here = r#"{"StarSystem":"Sol","SystemAddress":10477373803,"Body":"Sol B 4","BodyID":4,"BodyType":"Planet","Docked":false}"#;
    if let Some(name) = transition {
        if name == "LoadGame" {
            event(&mut model, 15, "LoadGame", r#"{"Commander":"Fixture","FID":"F1","Credits":1000}"#);
            event(&mut model, 15, "Loadout", r#"{"Ship":"sidewinder","ShipID":7,"Modules":[{"Slot":"Slot01_Size2","Item":"Int_DetailedSurfaceScanner_Tiny","On":true,"Health":1.0}]}"#);
            assert!(model.active().unwrap().survey_reference.is_none());
            event(&mut model, 16, "Location", here);
        } else {
            event(&mut model, 16, name, here);
        }
    }
    let input = fixture_input(&memory, 1, &model, true);
    let mut cache = crate::objectives::plan::Recommendations::default();
    cache.refresh(input, 1);
    let input = input.with_recommendations(&cache);
    let proposal = input.recommendation(1).unwrap();
    let plan = proposal.mission.as_ref().unwrap();
    let context = Context {
        model: &model,
        live: true,
        snapshot: Some((&memory, 1)),
        plan: Some(input),
        searches: None,
    };
    let shared = context.shared_memory(1).unwrap();
    if transition == Some("LoadGame") {
        // Reconstructed history remains conditional. Never export old scans as current.
        assert_eq!(model.active().unwrap().survey_reference.unwrap().1, 4);
        assert!(shared.survey_excerpt().is_none());
        assert!(plan.ranked_opportunities().is_empty());
        let game = model.active().unwrap();
        let system = game.exploration.current_system().unwrap();
        let local = crate::objectives::plan::spatial::LocalSurvey::new(game, system);
        assert!(local.rank(&system.bodies[&5]) < local.rank(&system.bodies[&3]));
        return;
    }
    let rows: serde_json::Value = serde_json::from_str(&shared.survey_excerpt().unwrap()).unwrap();
    let offers = plan.ranked_opportunities();
    assert_eq!(rows[0]["body"], "Sol B 1", "{rows} {offers:?}");
    assert_eq!(rows[1]["body"], "Sol B 2");
    assert_eq!(offers[0].destination, "Sol B 1");
    assert_eq!(
        crate::objectives::plan::spatial::LocalSurvey::break_even_percent(835600, 1210000),
        Some(69)
    );
    assert!(offers[0].outcome.contains("cartography held"));
    assert_eq!(rows[0]["last_body"], "Sol B 4");
    assert_eq!(rows[0]["arrival_star_ls"], 40900.0);
    assert_eq!(rows[0]["cluster"], "same group by name only");
    for key in ["ship_ls", "eta_min", "net_cr_h"] {
        assert_eq!(rows[0].get(key), Some(&serde_json::Value::Null));
    }
    let facts = shared
        .call(crate::objectives::RETRIEVE, &serde_json::json!({}))
        .unwrap();
    assert!(
        facts["mission_evidence"][1]
            .as_str()
            .unwrap()
            .contains(&proposal.primary().unwrap().destination),
        "{facts}"
    );
    populate_mission_fixture(&mut memory, false);
    let before = memory.clone();
    for (at, name) in [(17, "Touchdown"), (18, "Liftoff")] {
        event(&mut model, at, name, here);
        let game = model.active().unwrap();
        assert_eq!(game.location.landed, name == "Touchdown");
        assert_eq!(game.survey_reference.unwrap().1, 4);
    }
    cache.refresh(fixture_input(&memory, 2, &model, true), 1);

    let input = fixture_input(&memory, 2, &model, true).with_recommendations(&cache);
    assert!(input.recommendation(1).is_none());
    let context = Context {
        model: &model,
        live: true,
        snapshot: Some((&memory, 2)),
        plan: Some(input),
        searches: None,
    };
    let facts = context
        .shared_memory(1)
        .unwrap()
        .call(crate::objectives::RETRIEVE, &serde_json::json!({}))
        .unwrap();
    assert!(
        facts.to_string().contains("Fixture destination") && facts.to_string().contains("Sol B 1"),
        "{facts}"
    );
    let other = r#"{"StarSystem":"Sol","SystemAddress":10477373803,"Body":"Sol A 5","BodyID":3}"#;
    event(&mut model, 19, "ApproachBody", other);
    event(&mut model, 20, "LeaveBody", here);
    event(&mut model, 21, "SAAScanComplete", r#"{"SystemAddress":10477373803,"BodyID":3,"BodyName":"Sol B 4"}"#);
    let game = model.active().unwrap();
    assert_eq!(game.survey_reference.unwrap().1, 3);
    assert!(!game.exploration.systems[&10477373803].bodies[&3].mapped);
    event(&mut model, 22, "LeaveBody", other);
    assert!(model.active().unwrap().location.body_id.is_none());
    event(&mut model, 23, "FSDJump", r#"{"StarSystem":"Next","SystemAddress":42}"#);
    event(&mut model, 24, "Touchdown", here);
    assert!(model.active().unwrap().survey_reference.is_none());
    assert!(model.active().unwrap().location.body_id.is_none());
    assert_eq!(before, memory);
}

#[test]
fn inventory_history_across_sessions_requires_a_clean_handoff() {
    for clean in [true, false] {
        let fixture = Fixture::new(if clean { "clean-handoff" } else { "gap-handoff" });
        let mut first = Journal::new(fixture.db().parent().unwrap());
        first.write("F100", 1, json!({"event":"NewCommander","FID":"F100","Name":"Fixture"}));
        first.write("F100", 2, sample("Analyse", 7));
        first.write("F100", 2, json!({"event":if clean { "Shutdown" } else { "Music" }}));
        let mut second = Journal {
            path: first.path.with_file_name("Journal.2026-12-03T180000.01.log"),
            observations: Vec::new(),
        };
        let time = "2026-12-03T18:00:00Z";
        second.write("", 0, json!({"event":"Fileheader","part":1,"timestamp":time}));
        second.write("F100", 2, json!({"event":"LoadGame","FID":"F100","timestamp":time}));
        second.write("F100", 2, json!({"event":"ShipyardSwap","timestamp":time}));
        let proof = |journal: &Journal| {
            let index = first.index(1);
            journal.append_index(&mut index.write(), 1);
            let source = journal.path.parent().unwrap();
            let cut = journal::boundary(&index, source, 1, "F100").unwrap();
            let store = source.join("biology.db");
            let db = crate::archive::open(&store).unwrap();
            let verified = journal::inventory_with_store(&index,source,1,"F100",&cut,None,Some(db));
            let db = crate::archive::open(&store).unwrap();
            assert!(!journal::inventory_with_store(&index,source,1,"F200",&cut,None,Some(db)));
            verified
        };
        assert!(!proof(&second));
        second.write("F100", 2, json!({"event":"SellOrganicData","MarketID":1,"timestamp":time,"BioData":[
            {"Species":"$test_species;","Variant":"$test_variant;","Value":100,"Bonus":0}
        ]}));
        assert_eq!(proof(&second), clean);
    }
}

#[test]
fn biology_checkpoints_survive_partial_sale_loss_reacquisition_and_failed_write(){
    let fixture=Fixture::new("inventory-checkpoint");
    let mut j=Journal::new(fixture.db().parent().unwrap());
    let db_path=fixture.db().with_extension("local");
    let saved=|j:&Journal,deny:bool|{
        let dir=j.path.parent().unwrap();
        let index=j.index(1);
        let cut=journal::boundary(&index,dir,1,"F100").unwrap();
        let db=crate::archive::open(&db_path).unwrap();
        if deny{db.execute_batch("PRAGMA query_only=ON").unwrap();}
        let clear=journal::inventory_with_store(&index,dir,1,"F100",&cut,None,Some(db));
        let db=crate::archive::open(&db_path).unwrap();
        let bytes:Vec<u8>=db.query_row("SELECT checkpoint FROM balances",[],|r|r.get(0)).unwrap();
        let value:Value=serde_json::from_slice(&bytes).unwrap();
        (clear,value["held"].as_array().unwrap().len())
    };
    j.write("F100",1,json!({"event":"NewCommander","FID":"F100","Name":"Pilot"}));
    j.write("F100",2,sample("Analyse",1));
    j.write("F100",2,sample("Analyse",1));
    let mut other=sample("Analyse",2);
    other["Species"]=json!("$other;");
    j.write("F100",2,other);
    assert_eq!(saved(&j,false),(false,2));
    j.write("F100",2,json!({"event":"SellOrganicData","MarketID":1,"BioData":[
        {"Species":"$other;","Variant":"$test_variant;","Value":111,"Bonus":0}]}));
    assert_eq!(saved(&j,true),(false,2));
    assert_eq!(saved(&j,false),(false,1));
    j.write("F100",2,json!({"event":"Died"}));
    assert_eq!(saved(&j,false),(true,0));
    j.write("F100",2,sample("Analyse",1));
    assert_eq!(saved(&j,false),(false,1));
}
