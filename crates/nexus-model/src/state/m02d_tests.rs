use super::*;

#[test]
fn review_conflicting_visit_coordinates_prevent_consolidation() {
    for conflict_on_addressed_visit in [false, true] {
        let conflicting_address = if conflict_on_addressed_visit { 100 } else { 0 };
        for observations in [
            [(0, 1.0), (100, 1.0), (conflicting_address, 2.0)],
            [(0, 1.0), (conflicting_address, 2.0), (100, 1.0)],
            [(conflicting_address, 2.0), (100, 1.0), (0, if conflict_on_addressed_visit { 2.0 } else { 1.0 })],
        ] {
            let mut history = History::default();
            for (index, (address, x)) in observations.into_iter().enumerate() {
                history.visit(address, "Alpha", Some([x, 0.0, 0.0]), Timestamp(index as i64 + 1));
            }
            assert_eq!(history.visited_count(), 2);
            assert_eq!(history.visits_for_display().count(), 2);
            if !conflict_on_addressed_visit {
                assert_eq!(history.visits_for_display().filter(|visit| visit.pos.is_none()).count(), 1);
            }
            assert!(!history.visited.contains_key(&0));
            let first_addressed = observations.iter().find(|(address, _)| *address == 100).unwrap().1;
            assert_eq!(history.visited[&100].pos, Some([first_addressed, 0.0, 0.0]));
        }
    }
}

#[test]
fn review_subtype_status_protects_ship_until_cockpit_returns() {
    for subtype in [flags2::TELEPRESENCE_MULTICREW, flags2::PHYSICAL_MULTICREW] {
        let mut model = Model::default();
        let mut alerts = Alerts::disabled();
        journal(&mut model, &mut alerts, 1, "LoadGame", r#"{"Commander":"A","FID":"F1","Ship":"sidewinder","ShipID":7,"FuelLevel":4}"#);
        journal(&mut model, &mut alerts, 2, "Cargo", r#"{"Vessel":"Ship","Inventory":[{"Name":"gold","Count":2}]}"#);
        journal(&mut model, &mut alerts, 3, "HullDamage", r#"{"Health":0.8,"PlayerPilot":true}"#);
        let status = |ts, flags2, fuel| {
            let mut status = Status::parse(&format!(
                r#"{{"Flags":{},"Flags2":{flags2},"Fuel":{{"FuelMain":{fuel}}}}}"#, flags::IN_MAIN_SHIP
            )).unwrap();
            status.timestamp = Timestamp(ts);
            Companion::Status(Arc::new(status))
        };
        model.apply_companion(&status(4, subtype, 0.5), false, &mut alerts);
        let cargo = Companion::parse(nexus_journal::companion::CompanionKind::Cargo,
            r#"{"timestamp":"2026-10-01T10:00:00Z","Vessel":"Ship","Inventory":[]}"#).unwrap();
        model.apply_companion(&cargo, false, &mut alerts);
        journal(&mut model, &mut alerts, 5, "Cargo", r#"{"Vessel":"Ship","Inventory":[{"Name":"silver","Count":1}]}"#);
        journal(&mut model, &mut alerts, 6, "HullDamage", r#"{"Health":0.1,"PlayerPilot":true}"#);
        let state = model.active().unwrap();
        assert_eq!(state.fleet.fuel_main, 4.0);
        assert_eq!(state.fleet.measurements.hull_health, Some(0.8));
        assert_eq!(state.inventory.cargo.count("gold"), 2);
        journal(&mut model, &mut alerts, 7, "Died", "{}");
        let state = model.active().unwrap();
        assert_eq!(state.history.deaths[0].ship, None);
        assert_eq!(state.inventory.cargo.count("gold"), 2);
        model.apply_companion(&status(8, 0, 3.0), false, &mut alerts);
        let state = model.active().unwrap();
        assert_eq!(state.aboard(), Some(7));
        assert_eq!(state.fleet.measurements.fuel, Some(3.0));
        assert!(state.fleet.measurements.fuel_current);
    }
}

#[test]
fn review_passenger_does_not_get_own_ship_scoop_warning() {
    let mut model = Model::default();
    let mut quiet = Alerts::disabled();
    journal(&mut model, &mut quiet, 1, "LoadGame", r#"{"Commander":"A","FID":"F1","Ship":"sidewinder","ShipID":7,"FuelLevel":1}"#);
    let state = model.active_mut().unwrap();
    state.fleet.current_mut().unwrap().fuel_main_capacity = 4.0;
    let mut alerts = Alerts::live();
    state.star_class_alert(Timestamp(2), "Alpha", "L", &mut alerts);
    assert_eq!(alerts.items[0].title, "Next star is not scoopable");
    journal(&mut model, &mut quiet, 3, "Embark", r#"{"Taxi":true}"#);
    let mut alerts = Alerts::live();
    let state = model.active_mut().unwrap();
    state.star_class_alert(Timestamp(4), "Alpha", "L", &mut alerts);
    assert!(alerts.items.is_empty());
    state.star_class_alert(Timestamp(5), "Beta", "N", &mut alerts);
    assert_eq!(alerts.items.len(), 1);
}

fn journal(model: &mut Model, alerts: &mut Alerts, ts: i64, name: &str, line: &str) {
    let event = Event::parse(name, line).unwrap();
    model.apply(&EventCtx { ts: Timestamp(ts), name, line, live: false }, &event, alerts);
}

#[test]
fn historical_scan_identity_and_sales_stay_with_the_journal_system() {
    let mut model = Model::default();
    let mut alerts = Alerts::disabled();
    for (ts, name, line) in [
        (1, "LoadGame", r#"{"Commander":"A","FID":"F1"}"#),
        (2, "Location", r#"{"StarSystem":"Legacy Alpha"}"#),
        (3, "FSDJump", r#"{"StarSystem":"Legacy Beta","SystemAddress":0}"#),
        (4, "Scan", r#"{"BodyName":"Legacy Beta 1","BodyID":1,"PlanetClass":"Earthlike body","WasDiscovered":false}"#),
        (5, "FSDJump", r#"{"StarSystem":"Legacy Alpha","SystemAddress":100}"#),
        (6, "Scan", r#"{"BodyName":"Legacy Alpha","BodyID":0,"SystemAddress":100,"StarType":"K"}"#),
        (7, "Scan", r#"{"BodyName":"Legacy Alpha 1","BodyID":1,"StarSystem":"Legacy Alpha","PlanetClass":"Earthlike body","WasDiscovered":false}"#),
        (8, "Scan", r#"{"BodyName":"Legacy Alpha 2","SystemAddress":100,"PlanetClass":"Earthlike body","WasDiscovered":false}"#),
        (9, "Scan", r#"{"BodyName":"Legacy Beta 2","BodyID":2,"StarSystem":"Legacy Beta","PlanetClass":"Earthlike body","WasDiscovered":false}"#),
        (10, "FSSAllBodiesFound", r#"{"SystemName":"Legacy Alpha","Count":2}"#),
        (11, "SellExplorationData", r#"{"Systems":["Legacy Alpha"],"BaseValue":1000,"Bonus":0,"TotalEarnings":1000}"#),
    ] {
        journal(&mut model, &mut alerts, ts, name, line);
    }
    let state = model.active().unwrap();
    assert!(!state.exploration.systems.contains_key(&0));
    let alpha = &state.exploration.systems[&100];
    assert_eq!(alpha.bodies.len(), 2);
    assert_eq!(alpha.bodies[&0].name, "Legacy Alpha");
    assert_eq!(alpha.bodies[&1].name, "Legacy Alpha 1");
    assert!(alpha.sold);
    assert_eq!(state.exploration.sold_total, 1000);
    assert!(state.objective_facts.scanned_systems.is_empty());
    assert!(alerts.items.is_empty());
}

#[test]
fn historical_visits_resolve_only_to_a_unique_address() {
    let mut history = History::default();
    history.visit(0, "Alpha", Some([1.0, 0.0, 0.0]), Timestamp(1));
    history.visit(0, "Beta", None, Timestamp(2));
    history.visit(0, "", None, Timestamp(3));
    assert_eq!(history.visited_count(), 2);
    assert!(history.visited.is_empty());

    history.visit(100, "Alpha", None, Timestamp(4));
    assert_eq!(history.visited_count(), 2);
    let alpha = history.visits_for_display().find(|v| v.name == "Alpha").unwrap();
    assert_eq!((alpha.first, alpha.last, alpha.visits, alpha.pos),
        (Timestamp(1), Timestamp(4), 2, Some([1.0, 0.0, 0.0])));
    assert_eq!(history.visited[&100].pos, None);

    history.visit(101, "Alpha", None, Timestamp(5));
    assert_eq!(history.visited_count(), 4);
    assert!(history.visits_for_display().filter(|v| v.name == "Alpha").all(|v| v.visits == 1));
}

#[test]
fn historical_visits_do_not_reconcile_conflicting_commander_names() {
    let mut model = Model::default();
    let mut alerts = Alerts::disabled();
    for (start, owner, system, fid) in [
        (1, r#"{"Commander":"A","FID":"F1"}"#, r#"{"StarSystem":"First"}"#, Some("F1")),
        (3, r#"{"Commander":"A","FID":"F2"}"#, r#"{"StarSystem":"Second"}"#, Some("F2")),
        (5, r#"{"Commander":"A"}"#, r#"{"StarSystem":"Unverified"}"#, None),
    ] {
        model.begin_journal_session(Timestamp(start));
        journal(&mut model, &mut alerts, start, "LoadGame", owner);
        journal(&mut model, &mut alerts, start + 1, "Location", system);
        assert_eq!(model.verified_fid(), fid);
        assert_eq!(model.active().unwrap().history.visited_count(), 1);
    }
    assert_eq!(model.commanders.len(), 3);
    for (fid, name) in [("F1", "First"), ("F2", "Second")] {
        assert_eq!(model.commanders[fid].history.visits_for_display().next().unwrap().name, name);
    }
}

#[test]
fn passenger_death_and_snapshots_leave_the_own_ship_alone() {
    for (enter, enter_line, leave, leave_line, status_flags) in [
        ("Embark", r#"{"Taxi":true}"#, "Disembark", r#"{"Taxi":true}"#, flags2::IN_TAXI),
        ("JoinACrew", r#"{"Captain":"Guest's host"}"#, "QuitACrew", "{}", flags2::IN_MULTICREW),
    ] {
        let mut model = Model::default();
        let mut alerts = Alerts::disabled();
        for (ts, name, line) in [
            (1, "LoadGame", r#"{"Commander":"A","FID":"F1","Ship":"sidewinder","ShipID":7,"FuelLevel":4}"#),
            (2, "Location", r#"{"StarSystem":"Home","SystemAddress":100}"#),
            (3, "ReservoirReplenished", r#"{"FuelMain":4,"FuelReservoir":0.75}"#),
            (4, "Cargo", r#"{"Vessel":"Ship","Inventory":[{"Name":"gold","Count":2}]}"#),
            (4, "HullDamage", r#"{"Health":0.8,"PlayerPilot":true}"#),
            (5, enter, enter_line),
            (6, "FSDJump", r#"{"StarSystem":"Away","SystemAddress":200,"FuelLevel":1}"#),
            (7, "FuelScoop", r#"{"Total":1}"#),
            (8, "ReservoirReplenished", r#"{"FuelMain":1,"FuelReservoir":0.1}"#),
            (9, "Cargo", r#"{"Vessel":"Ship","Inventory":[]}"#),
            (10, "HullDamage", r#"{"Health":0.1,"PlayerPilot":true}"#),
        ] {
            journal(&mut model, &mut alerts, ts, name, line);
        }
        let status = Status {
            timestamp: Timestamp(11),
            ..serde_json::from_str(&format!(
                r#"{{"Flags":{},"Flags2":{},"Fuel":{{"FuelMain":0.5,"FuelReservoir":0.1}}}}"#,
                flags::IN_MAIN_SHIP, status_flags
            )).unwrap()
        };
        model.apply_companion(&Companion::Status(Arc::new(status)), false, &mut alerts);
        let cargo = Companion::parse(nexus_journal::companion::CompanionKind::Cargo,
            r#"{"timestamp":"2026-10-01T10:00:00Z","Vessel":"Ship","Inventory":[]}"#).unwrap();
        model.apply_companion(&cargo, false, &mut alerts);
        let state = model.active().unwrap();
        assert_eq!(state.fleet.left_at.as_ref().unwrap().system.as_deref(), Some("Home"));
        assert_eq!(state.fleet.measurements.hull_health, Some(0.8));
        assert_eq!(state.inventory.cargo.count("gold"), 2);
        journal(&mut model, &mut alerts, 12, "Died", "{}");
        journal(&mut model, &mut alerts, 13, leave, leave_line);
        journal(&mut model, &mut alerts, 14, "Location", r#"{"StarSystem":"Home","SystemAddress":100,"OnFoot":false}"#);
        journal(&mut model, &mut alerts, 15, "Resurrect", r#"{"Option":"rebuy","Cost":100}"#);
        let state = model.active().unwrap();
        assert_eq!((state.fleet.fuel_main, state.fleet.fuel_reservoir), (4.0, 0.75));
        assert!(!state.inventory.cargo.items.is_empty());
        assert_eq!(state.history.deaths[0].ship, None);
        assert_eq!(state.history.ledger.last().unwrap().ship, None);

        journal(&mut model, &mut alerts, 16, "Died", "{}");
        journal(&mut model, &mut alerts, 17, "Resurrect", r#"{"Option":"rebuy","Cost":200}"#);
        let state = model.active().unwrap();
        assert!(state.inventory.cargo.items.is_empty());
        assert_eq!(state.history.deaths[1].ship, Some(7));
        assert_eq!(state.history.ledger.last().unwrap().ship, Some(7));
    }
}

#[test]
fn hosting_crew_keeps_current_cockpit_measurements() {
    let mut model = Model::default();
    let mut alerts = Alerts::disabled();
    journal(&mut model, &mut alerts, 1, "LoadGame", r#"{"Commander":"A","FID":"F1","Ship":"sidewinder","ShipID":7,"FuelLevel":4}"#);
    journal(&mut model, &mut alerts, 2, "CrewMemberJoins", r#"{"Crew":"Visitor"}"#);
    journal(&mut model, &mut alerts, 3, "Location", r#"{"StarSystem":"Alpha","SystemAddress":100,"Multicrew":true}"#);
    let mut status = Status::parse(&format!(
        r#"{{"Flags":{},"Flags2":{},"Fuel":{{"FuelMain":2,"FuelReservoir":0.4}}}}"#,
        flags::IN_MAIN_SHIP, flags2::IN_MULTICREW
    )).unwrap();
    status.timestamp = Timestamp(4);
    model.apply_companion(&Companion::Status(Arc::new(status)), false, &mut alerts);
    journal(&mut model, &mut alerts, 5, "Cargo", r#"{"Vessel":"Ship","Inventory":[{"Name":"gold","Count":2}]}"#);
    journal(&mut model, &mut alerts, 6, "HullDamage", r#"{"Health":0.7,"PlayerPilot":true}"#);
    let state = model.active().unwrap();
    assert_eq!((state.fleet.fuel_main, state.fleet.fuel_reservoir), (2.0, 0.4));
    assert_eq!((state.fleet.measurements.fuel, state.fleet.measurements.fuel_current), (Some(2.0), true));
    assert_eq!(state.fleet.measurements.hull_health, Some(0.7));
    assert_eq!(state.inventory.cargo.count("gold"), 2);
    assert_eq!(state.aboard(), Some(7));
}

#[test]
fn station_display_prefers_localized_text_and_keeps_journal_identity() {
    let mut model = Model::default();
    let mut alerts = Alerts::disabled();
    journal(&mut model, &mut alerts, 1, "LoadGame", r#"{"Commander":"A","FID":"F1"}"#);
    journal(&mut model, &mut alerts, 2, "Docked", r#"{"StarSystem":"Alpha","MarketID":91,"StationName":"$Megaship_Runner_Name:#index=1;","StationName_Localised":"Frontline Runner"}"#);
    let location = &model.active().unwrap().location;
    let station = location.station.as_ref().unwrap();
    assert_eq!(station.journal_name, "$Megaship_Runner_Name:#index=1;");
    assert_eq!(station.name, "Name:#index=1");
    assert_eq!(station.market_id, 91);
    assert_eq!(location.situation(), "Docked at Frontline Runner");
    journal(&mut model, &mut alerts, 3, "DockingGranted", r#"{"MarketID":91,"StationName":"$Megaship_FrontlineRunner_Name:#index=1;"}"#);
    let grant = model.active().unwrap().location.docking.as_ref().unwrap();
    assert_eq!((&*grant.station, grant.market_id), ("Frontline Runner", 91));
}

#[test]
fn inbound_remote_scan_does_not_move_commander_or_rebind_body_zero() {
    let mut model = Model::default();
    let mut alerts = Alerts::disabled();
    for (ts, name, line) in [
        (1, "LoadGame", r#"{"Commander":"A","FID":"F1"}"#),
        (2, "Location", r#"{"StarSystem":"Alpha","SystemAddress":100}"#),
        (5, "Scan", r#"{"StarSystem":"Alpha B","SystemAddress":200,"BodyName":"Alpha B","BodyID":0,"StarType":"K"}"#),
        (6, "Scan", r#"{"StarSystem":"Alpha","SystemAddress":200,"BodyName":"Alpha B","BodyID":0,"StarType":"F"}"#),
        (4, "Scan", r#"{"StarSystem":"Alpha B","SystemAddress":200,"BodyName":"Alpha B","BodyID":0,"StarType":"M"}"#),
    ] {
        journal(&mut model, &mut alerts, ts, name, line);
    }
    let gs = model.active().unwrap();
    assert_eq!(gs.location.system_address, 100);
    assert_eq!(gs.exploration.systems[&200].bodies[&0].scanned, Timestamp(5));
    assert!(!gs.history.visited.contains_key(&200));
}
