use super::*;
use crate::interaction::Screen;
use crate::pages::mining::{Deposit, Mark, MarkKind, MiningPrefs, RadarView, surface_radar};

fn sample() -> Found {
    let body = |system: &str, x: f64, locations| Candidate {
        system: system.into(), system_pos: Some([x, 0.0, 0.0]), system_address: None,
        body: format!("{system} B 12"), body_id: None, class: "Rocky body".into(),
        ground: Some(Ground { class: Class::Rocky, volcanism: Volcanism::RockyMagma }),
        volcanism: Some("Rocky magma".into()), atmosphere: None, locations,
        distance_ly: x, distance_ls: Some(1_234_567.0), gravity_g: Some(1.25), reported: None,
    };
    Found {
        list: vec![body("Synuefe AB-C d1234-56789", 10.0, 14), body("Beta", 75.0, 29)],
        matched: 2, reach_ly: 75.0, ends: Some(([0.0; 3], [100.0, 0.0, 0.0])),
    }
}

#[test]
fn populated_search_and_route_actions() {
    let mut gs = GameState::default();
    gs.location.star_pos = Some([0.0; 3]);
    gs.location.system = "Sol".into();
    gs.journal_arrival_in_session = true;
    let mut st = WhereUi { material: Some("Monazite"), to: "Finish".into(), ..Default::default() };
    let query = Query { around: Around::Here([0.0; 3]), radius_ly: 100.0, class: None, volcanism: None, min_locations: 1, max_ls: 0, material: st.material };
    st.near_query = Some(query.clone());
    st.near.last = Some(Ok(sample()));
    st.route_query = Some((Query { around: Around::Route { from: "Sol".into(), to: "Finish".into() }, radius_ly: 25.0, ..query }, st.stops));
    st.route.last = Some(Ok(sample()));
    let rt = tokio::runtime::Builder::new_current_thread().build().unwrap();
    let sp = nexus_spansh::Spansh::new();
    let mut s = Screen::new(688.0, 1900.0);
    let mut actions = Vec::new();
    let mut draw = |ui: &mut Ui| {
        if let Some(a) = show(ui, &gs, &mut st, &sp, rt.handle(), None) {
            actions.push(a);
        }
    };
    s.settle(&mut draw);
    s.rect("58%");
    s.click("Most locations", &mut draw);
    assert!(s.rect("Beta").top() < s.rect("Synuefe").top());
    s.click(icon::COPY, &mut draw);
    assert_eq!(s.copied, ["Beta"]);
    s.click_at(s.text.iter().find(|t| t.0 == icon::PATH).unwrap().1.center(), &mut draw);
    s.click("Tour 2 systems", &mut draw);
    s.click("Along a route", &mut draw);
    s.rect("Off the line");
    s.rect("14 locations");
    s.click("Synuefe", &mut draw);
    assert_eq!(s.copied.last().unwrap(), "Synuefe AB-C d1234-56789");
    s.click(icon::PATH, &mut draw);
    s.click("Follow this route", &mut draw);
    gs.location.hyperspace = true;
    s.settle(|ui| {
        assert!(show(ui, &gs, &mut st, &sp, rt.handle(), None).is_none());
    });
    s.rect("In transit");
    assert!(s.find("Follow this route").is_none());
    assert!(st.near.last.is_none() && st.route.last.is_none());
    assert_eq!(st.to, "Finish");
    assert_eq!(actions.len(), 4);
    assert!(matches!(&actions[0], Action::PlotTo(name) if name == "Beta"));
    assert!(matches!(&actions[1], Action::Follow(route) if route.waypoints.len() == 2));
    assert!(matches!(&actions[2], Action::PlotTo(name) if name.starts_with("Synuefe")));
    let Action::Follow(route) = &actions[3] else { panic!("missing route") };
    assert_eq!(route.waypoints.iter().map(|p| p.system.as_str()).collect::<Vec<_>>(), ["Synuefe AB-C d1234-56789", "Beta", "Finish"]);
}

#[test]
fn mining_comparison_boundaries() {
    let gs = GameState::default();
    let found = sample();
    let list = found.list.iter().collect::<Vec<_>>();
    let stops = sf::route_stops(&found, 10, Some("Monazite"));
    let mut s = Screen::new(688.0, 1600.0);
    for edge in [548, 698, 838, 930, 1018, 1100, 1440] {
        for delta in [-1, 0, 1] {
            s.size.x = (edge + delta) as f32;
            s.settle(|ui| {
                bodies_table(ui, &gs, &list, Some("Monazite"), &mut None);
                stops_table(ui, &gs, &stops, Some("Monazite"), &mut None);
            });
            for label in ["1,234,567 ls", "1.25 g", "58%", "75 ly"] {
                s.whole(label);
            }
            s.rect("Synuefe AB-C d1234-56789");
            s.rect("Monazite 58%");
        }
    }
}

#[test]
fn radar_map_and_edit() {
    let mut prefs = MiningPrefs { deposits: vec![Deposit::default()], ..Default::default() };
    let v = RadarView {
        heading: 20.0,
        marks: vec![Mark {
            kind: MarkKind::Deposit, tag: "1".into(), label: "Gold".into(), dist_m: 125.0,
            bearing: 42.0, location: Some(3), number: Some(1), deposit: Some(0), outline: None,
        }],
    };
    let mut s = Screen::new(548.0, 1650.0);
    let mut changed = false;
    let mut draw = |ui: &mut Ui| changed |= surface_radar(ui, &v, &mut prefs);
    s.settle(&mut draw);
    s.rect("North up");
    s.rect("Placing rigs");
    s.rect("bearing 042");
    s.click("Note: rigs", &mut draw);
    s.frame(vec![egui::Event::Text("Three rigs".into())], &mut draw);
    s.size.x = 1040.0;
    s.settle(draw);
    assert!(changed);
    assert_eq!(prefs.deposits[0].note, "Three rigs");
    s.rect("Three rigs");
}
