use super::*;
use crate::interaction::Screen;
use crate::testutil::{good, station};
use serde_json::json;
use std::time::{Duration, Instant};

struct Market {
    service: MarketService,
    state: MarketUi,
    game: GameState,
    runtime: tokio::runtime::Runtime,
    dir: std::path::PathBuf,
}

impl Market {
    fn new(screen: &Screen, tab: Tab) -> Self {
        // Windows can return the same clock sample to concurrent tests.
        // Claim a fresh directory atomically, including across process ID reuse.
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let dir = loop {
            let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!("praetorium-comparison-{}-{n}", std::process::id()));
            match std::fs::create_dir(&path) {
                Ok(()) => break path,
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("cannot create fixture directory: {e}"),
            }
        };
        let service = MarketService::open(&dir, &screen.ctx);
        let state = MarketUi::new(MarketPrefs { tab, ..Default::default() });
        let mut game = GameState::default();
        game.location.system = "Sol".into();
        game.journal_arrival_in_session = true;
        game.location.star_pos = Some([0.0; 3]);
        let runtime = tokio::runtime::Builder::new_current_thread().build().unwrap();
        Self { service, state, game, runtime, dir }
    }

    fn draw(&mut self, ui: &mut Ui) {
        show(ui, &self.game, &mut self.service, &mut self.state, self.runtime.handle(), &mut Vec::new());
    }

    fn ready(&mut self, screen: &mut Screen) {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            screen.settle(|ui| self.draw(ui));
            if !self.state.sell.busy() && !self.state.detail.busy() && !self.state.page.busy() && !self.state.trip.busy() && !self.state.plan.busy()
                && !self.service.import().is_some_and(ImportJob::running) {
                screen.settle(|ui| self.draw(ui));
                break;
            }
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    fn gold(&mut self, qty: i64, port: &str) {
        let db = self.service.db.as_ref().unwrap();
        station(db, ("Alpha", 1001, 5.0), port, 501, json!([good("gold", 0, 0, 60_000, 12)]));
        station(db, ("Beta", 1002, 10.0), "Meridian Terminal", 502, json!([good("gold", 0, 0, 55_000, qty * 2)]));
        db.flush().unwrap();
        self.game.inventory.cargo.items.push(nexus_model::inventory::CargoEntry {
            symbol: "gold".into(), name: "Gold".into(), count: qty, stolen: 0, mission_id: None,
        });
    }
}

#[test]
fn sell_short_scroll_menu_and_market_links() {
    let mut s = Screen::new(688.0, 320.0);
    let mut m = Market::new(&s, Tab::Sell);
    m.gold(32, "Summit Exchange");
    m.ready(&mut s);
    let mut seen = std::collections::HashSet::new();
    for _ in 0..16 {
        for label in ["Meridian Terminal", "Summit Exchange", "1,760,000 Cr", "720,000 Cr", "20 t above demand", "Quote age", "64 t demand"] {
            if s.find(label).is_some() {
                seen.insert(label);
            }
        }
        s.scroll(310.0, 210.0, -80.0, |ui| m.draw(ui));
    }
    assert_eq!(seen.len(), 7, "{seen:?} {:?}", s.labels());
    s.click(&format!("{} 12 t", icon::WARNING), |ui| m.draw(ui));
    s.rect("Insufficient reported demand");
    s.rect("20 t above demand");
    s.rect("Highest-paying observed buyer");
    s.key(egui::Key::Escape, |ui| m.draw(ui));
    assert!(s.find("Insufficient reported demand").is_none());
    s.click("Alpha", |ui| m.draw(ui));
    s.click("Beta", |ui| m.draw(ui));
    assert_eq!(s.copied, ["Alpha", "Beta"]);
    s.whole("64 t demand");
    s.scroll(310.0, 210.0, 55.0, |ui| m.draw(ui));
    s.click("Summit Exchange", |ui| m.draw(ui));
    assert_eq!(m.state.tab, Tab::Docked);
    assert!(m.state.prefs.tiles.contains(&501));
    s.click("Sell my cargo", |ui| m.draw(ui));
    s.click("Gold", |ui| m.draw(ui));
    assert_eq!(m.state.tab, Tab::Commodity);
    assert_eq!(m.state.side, Side::Sell);
}

#[test]
fn sell_sort_and_full_buyer_actions() {
    let mut s = Screen::new(1380.0, 900.0);
    let mut m = Market::new(&s, Tab::Sell);
    m.gold(32, "Summit Exchange");
    m.ready(&mut s);
    for first in [true, false, false] {
        s.click("Distance", |ui| m.draw(ui));
        assert_eq!(s.rect("Summit Exchange").top() < s.rect("Meridian Terminal").top(), first);
    }
    s.click("Demand", |ui| m.draw(ui));
    s.frame(vec![], |ui| assert_eq!(TableSort::load(ui, "sell-items").column, Some(6)));
    s.settle(|ui| m.draw(ui));
    s.click(&format!("{} 12 t", icon::WARNING), |ui| m.draw(ui));
    s.rect("Highest-paying observed buyer");
    let last = |s: &Screen, label: &str| s.text.iter().rev().find(|t| t.0 == label).unwrap().1.center();
    s.click_at(last(&s, "Beta"), |ui| m.draw(ui));
    assert_eq!(s.copied, ["Beta"]);
    s.click_at(last(&s, "Meridian Terminal"), |ui| m.draw(ui));
    assert!(m.state.prefs.tiles.contains(&502));
}

#[test]
fn tab_keyboard_and_pointer_selection() {
    let mut s = Screen::new(688.0, 320.0);
    let mut m = Market::new(&s, Tab::Sell);
    s.settle(|ui| m.draw(ui));
    s.key(egui::Key::Tab, |ui| m.draw(ui));
    s.key(egui::Key::Enter, |ui| m.draw(ui));
    assert_eq!(m.state.tab, Tab::Commodity);
    for (tab, label) in [
        (Tab::Trip, "Shopping trip"), (Tab::Abnormal, "Abnormal prices"), (Tab::Plan, "Run planner"),
        (Tab::Sell, "Sell my cargo"), (Tab::Routes, "Trade routes"), (Tab::Services, "Services"),
        (Tab::Hotspots, "Mining hotspots"), (Tab::Alerts, "Price alerts"), (Tab::Docked, "Station"),
        (Tab::Database, "Database & feed"), (Tab::Commodity, "Find commodity"),
    ] {
        s.click(label, |ui| m.draw(ui));
        assert_eq!(m.state.prefs.tab, tab);
    }
}

#[test]
fn sell_nested_commodity_table() {
    let mut s = Screen::new(688.0, 320.0);
    let mut m = Market::new(&s, Tab::Commodity);
    let db = m.service.db.as_ref().unwrap();
    for i in 1..=36 {
        station(db, ("Alpha", 1001, 5.0), &format!("Port {i:02}"), 500 + i, json!([good("gold", 0, 0, 60_000 - i as i64, 64)]));
    }
    db.flush().unwrap();
    m.state.go(db, Nav::Commodity { name: "Gold".into(), side: Some(Side::Sell) });
    m.ready(&mut s);
    for _ in 0..8 {
        s.scroll(340.0, 120.0, -80.0, |ui| m.draw(ui));
        if s.find("Port 02").is_some() { break; }
    }
    let point = s.rect("Port 01").center();
    s.rect("Port 02");
    let clip = s.text.iter().find(|t| t.0 == "Port 01").unwrap().2;
    let mut seen = std::collections::HashSet::new();
    for _ in 0..74 {
        for i in 1..=36 {
            if s.find(&format!("Port {i:02}")).is_some() {
                seen.insert(i);
            }
        }
        if seen.contains(&36) { break; }
        s.scroll(point.x, point.y, -35.0, |ui| m.draw(ui));
    }
    assert_eq!(seen.len(), 36, "{point:?} {clip:?} {seen:?} {:?}", s.labels());
    // Station text is selectable. Use the row hit area beside it, outside the system copy link.
    let last = s.rect("Port 36");
    s.click_at(egui::pos2(clip.right() - 16.0, last.center().y), |ui| m.draw(ui));
    assert_eq!(m.state.pick.as_ref().map(|p| p.0), Some(536));
    m.ready(&mut s);
    for _ in 0..8 {
        s.scroll(320.0, 120.0, -80.0, |ui| m.draw(ui));
    }
    s.rect("Sell for");
    s.rect("Port 36");
    // Scroll back within the table after the inspector has opened, then return to filters.
    let p = egui::pos2(point.x, s.rect("Sell for").bottom() + 45.0);
    for _ in 0..74 {
        s.scroll(p.x, p.y, 35.0, |ui| m.draw(ui));
        if s.find("Port 01").is_some() { break; }
    }
    // Unconsumed wheel movement passes to the outer scroll area at the list edge.
    if s.find("Port 01").is_none() {
        for _ in 0..18 {
            s.scroll(320.0, 120.0, -60.0, |ui| m.draw(ui));
            if s.find("Port 01").is_some() { break; }
        }
    }
    s.rect("Port 01");
    for _ in 0..6 {
        s.scroll(310.0, 120.0, 200.0, |ui| m.draw(ui));
    }
    s.rect("Search");
    for _ in 0..10 {
        if s.find("Latest prices").is_some() { break; }
        s.scroll(320.0, 120.0, -65.0, |ui| m.draw(ui));
    }
    s.click("Latest prices", |ui| m.draw(ui));
    assert_eq!(m.state.side, Side::Latest);
    for _ in 0..12 {
        s.scroll(320.0, 120.0, -85.0, |ui| m.draw(ui));
    }
    s.rect("Buy for");
    s.rect("Sell for");
    let first = |s: &Screen| s.text.iter().find(|t| t.0.starts_with("Port ") && t.2.contains_rect(t.1)).unwrap().clone();
    let (name, bounds, ..) = first(&s);
    let pos = bounds.center();
    s.scroll(pos.x, pos.y, -160.0, |ui| m.draw(ui));
    assert_ne!(first(&s).0, name);
}

#[test]
fn pinned_run_copy_and_follow() {
    let mut s = Screen::new(1040.0, 1100.0);
    let mut m = Market::new(&s, Tab::Plan);
    m.gold(32, "Summit Exchange");
    m.state.prefs.pins.push(Pin {
        market_id: 502, station: "Meridian Terminal".into(), system: "Beta".into(),
        symbol: "gold".into(), name: "Gold".into(), price: 55_000, qty: 64, ..Default::default()
    });
    m.ready(&mut s);
    s.click("Copy Beta", |ui| m.draw(ui));
    assert_eq!(s.copied, ["Beta"]);
    s.click("Follow this run", |ui| m.draw(ui));
    let route = m.state.follow.unwrap();
    assert_eq!(route.waypoints[0].system, "Beta");
    assert!(route.waypoints[0].note.contains("sell 32 t Gold"));
}

#[test]
fn shopping_trip_copy_and_follow() {
    let mut s = Screen::new(688.0, 960.0);
    let mut m = Market::new(&s, Tab::Trip);
    let db = m.service.db.as_ref().unwrap();
    station(db, ("Beta", 1002, 10.0), "Meridian Terminal", 502, json!([good("gold", 55_000, 64, 0, 0)]));
    db.flush().unwrap();
    m.state.add_trip_good(db, "Gold");
    m.ready(&mut s);
    s.click("Copy Beta", |ui| m.draw(ui));
    assert_eq!(s.copied, ["Beta"]);
    s.click("Follow this trip", |ui| m.draw(ui));
    let route = m.state.follow.unwrap();
    assert_eq!(route.waypoints[0].system, "Beta");
}

#[test]
fn sell_whole_values() {
    let mut s = Screen::new(688.0, 1500.0);
    let mut m = Market::new(&s, Tab::Sell);
    let port = "Henderson Interstellar Prospecting Cooperative";
    m.gold(123_456_789, port);
    m.ready(&mut s);
    for w in [548, 688, 698, 838, 930, 1018, 1100, 1440] {
        for delta in [-1, 0, 1] {
            s.size.x = (w + delta) as f32;
            s.settle(|ui| m.draw(ui));
            s.rect(port);
            for label in ["6,790,123,395,000 Cr", "1/1 items · 123,456,789 t", "123,456,777 t above demand", "12 t", "246,913,578 t demand"] {
                s.whole(label);
            }
        }
    }
}

#[test]
fn cancel_import() {
    let mut s = Screen::new(688.0, 500.0);
    let mut m = Market::new(&s, Tab::Database);
    let fixture = m.dir.join("cancel.json");
    // More than one parser batch. Only the first record creates a system.
    let first = r#"{"name":"Keep","id64":552,"coords":{"x":1,"y":2,"z":3},"stations":[]}"#;
    std::fs::write(&fixture, format!("{first}\n{}", "{}\n".repeat(250_000))).unwrap();
    m.service.start_import(ImportSource::File(fixture), &s.ctx, m.runtime.handle());
    let job = m.service.import().unwrap();
    s.settle(|ui| import_progress(ui, job));
    s.click("Cancel", |ui| import_progress(ui, job));
    m.ready(&mut s);
    let job = m.service.import().unwrap();
    s.settle(|ui| import_progress(ui, job));
    s.rect("Cancelled after");
    assert!(job.status.lock().finished.as_ref().unwrap().as_ref().unwrap().cancelled);
    assert!(m.service.db.as_ref().unwrap().system_by_id(552).unwrap().is_some());
}

#[test]
fn file_import_and_error() {
    let mut s = Screen::new(1200.0, 1600.0);
    let mut m = Market::new(&s, Tab::Database);
    let fixture = m.dir.join("fixture.json");
    std::fs::write(&fixture, r#"{"name":"Fixture System","id64":551,"coords":{"x":1,"y":2,"z":3},"stations":[]}"#).unwrap();
    m.state.import_path = fixture.display().to_string();
    m.ready(&mut s);
    s.click("Import file", |ui| m.draw(ui));
    m.ready(&mut s);
    s.rect("Done");
    assert!(m.service.db.as_ref().unwrap().system_by_id(551).unwrap().is_some());
    m.state.import_path = m.dir.join("absent.json").display().to_string();
    s.click("Import file", |ui| m.draw(ui));
    m.ready(&mut s);
    let status = m.service.import().unwrap().status.lock();
    assert!(status.finished.as_ref().unwrap().as_ref().err().unwrap().contains("absent.json"));
    assert!(s.labels().iter().any(|t| t.contains("absent.json") && t.contains("os error")));
}
