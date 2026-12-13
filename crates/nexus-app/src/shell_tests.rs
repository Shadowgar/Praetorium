use super::*;
use crate::interaction::Screen;
use egui::{Event, Key, pos2, vec2};

#[test]
fn design07_sheets_and_confirmation() {
    let mut screen = Screen::new(720.0, 420.0);
    let mut card = crate::support::at_start(false, false, false, Some("support-close")).unwrap();
    let mut closed = None;
    let mut draw = |ui: &mut Ui| {
        if closed.is_none() { closed = card.show(ui.ctx(), false, egui::TextureId::default()); }
    };
    screen.settle(&mut draw);
    screen.key(Key::Escape, &mut draw);
    screen.click("Close", &mut draw);
    assert!(matches!(closed, Some(crate::support::Close::ThisTime)));

    for (label, accept) in [("Accept route", true), ("Reject route", false)] {
        let route = pages::navigation::PlannedRoute::new("Tour", "1 jump".into(), String::new(), vec![
            pages::navigation::Waypoint {
                system: "Altair".into(), pos: None, star_class: None, jumps: 1, neutron: false,
                refuel: false, scoopable: None, value: None, note: String::new(),
            },
        ]);
        let mut result = None;
        let mut screen = Screen::new(242.0, 360.0);
        let mut draw = |ui: &mut Ui| {
            result = pages::ask::confirm_route(ui, &route).or(result);
        };
        screen.settle(&mut draw);
        screen.rect("Altair");
        screen.click(label, &mut draw);
        assert_eq!(result, Some(accept));
    }
}

#[derive(Default)]
struct Store(std::collections::HashMap<String, String>);

impl eframe::Storage for Store {
    fn get_string(&self, key: &str) -> Option<String> { self.0.get(key).cloned() }
    fn set_string(&mut self, key: &str, value: String) { self.0.insert(key.into(), value); }
    fn remove_string(&mut self, key: &str) { self.0.remove(key); }
    fn flush(&mut self) {}
}

#[test]
fn design07_navigation() {
    // Launch isolation and the data directory are process-wide OnceLocks.
    // Exercise the real shell without changing either for unrelated tests.
    const CHILD: &str = "PRAETORIUM_SHELL_TEST_CHILD";
    if std::env::var_os(CHILD).is_none() {
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "app::shell_tests::design07_navigation", "--nocapture"])
            .env_remove(crate::launch::DATA_HOME).env(CHILD, "1").status().unwrap();
        assert!(status.success());
        return;
    }
    assert!(std::env::var_os(crate::launch::DATA_HOME).is_none());
    assert!(crate::launch::initialize(&["--isolated".into()]));
    let dir = crate::settings::initialize_data_dir(true).unwrap();
    let journal = dir.join("fixture-journals");
    std::fs::create_dir(&journal).unwrap();
    let mut screen = Screen::new(1152.0, 520.0);
    let cc = eframe::CreationContext::_new_kittest(screen.ctx.clone());
    let ov = Overrides { journal_dir: Some(journal), mute: true, ..Default::default() };
    let mut app = NexusApp::new(&cc, dir.clone(), Some(Page::Settings), None, ov, false);
    app.settings.welcomed = true;
    app.appearance.collapsed = Some(false);
    let expanded = |ui: &mut Ui, app: &mut NexusApp| {
        ui.set_width(254.0);
        app.sidebar(ui, true, false, true);
    };
    screen.settle(|ui| expanded(ui, &mut app));
    screen.click("Workspace", |ui| expanded(ui, &mut app));
    assert!(app.closed_nav_groups.contains("Workspace"));
    screen.click("Specialists", |ui| expanded(ui, &mut app));
    assert_eq!(app.closed_nav_groups.len(), 2);
    screen.click("Workspace", |ui| expanded(ui, &mut app));
    assert!(app.closed_nav_groups.contains("Specialists"));
    screen.click("Objectives", |ui| expanded(ui, &mut app));
    assert_eq!(app.page, Page::Objectives);
    let search = egui::Id::new("workspace-search");
    for &(_, pages) in Page::GROUPS {
        for &page in pages {
            screen.ctx.memory_mut(|m| m.request_focus(search));
            screen.frame(vec![Event::Text(page.label().into())], |ui| expanded(ui, &mut app));
            assert_eq!(app.workspace_search, page.label());
            screen.key(Key::Enter, |ui| expanded(ui, &mut app));
            assert_eq!(app.page, page);
            assert!(app.workspace_search.is_empty());
        }
    }
    screen.ctx.memory_mut(|m| m.request_focus(search));
    screen.frame(vec![Event::Text("fleet".into())], |ui| expanded(ui, &mut app));
    screen.key(Key::ArrowDown, |ui| expanded(ui, &mut app));
    assert_eq!(app.workspace_match, 1);
    screen.key(Key::ArrowUp, |ui| expanded(ui, &mut app));
    assert_eq!(app.workspace_match, 0);
    screen.key(Key::Escape, |ui| expanded(ui, &mut app));
    assert!(app.workspace_search.is_empty());
    screen.size = vec2(1152.0, 360.0);
    screen.settle(|ui| expanded(ui, &mut app));
    screen.scroll(90.0, 150.0, -1800.0, |ui| expanded(ui, &mut app));
    screen.rect("HUD & cockpit");
    screen.click("Settings", |ui| expanded(ui, &mut app));
    assert_eq!(app.page, Page::Settings);
    screen.click("Accounts & sync", |ui| expanded(ui, &mut app));
    assert_eq!(app.page, Page::Accounts);
    let account = screen.rect("Accounts & sync");
    screen.click_at(pos2(36.0, account.center().y - 10.0), |ui| expanded(ui, &mut app));
    assert_eq!(app.page, Page::Dashboard);
    screen.click_at(pos2(223.0, account.center().y - 10.0), |ui| expanded(ui, &mut app));
    screen.click("Accounts & Sync", |ui| expanded(ui, &mut app));
    assert_eq!(app.page, Page::Accounts);

    app.page = Page::Settings;
    app.appearance.collapsed = Some(true);
    screen.size = vec2(1152.0, 600.0);
    screen.settle(|ui| app.draw(ui));
    screen.click(icon::STACK, |ui| app.draw(ui));
    screen.click("Objectives", |ui| app.draw(ui));
    assert_eq!(app.page, Page::Objectives);
    screen.click(icon::STACK, |ui| app.draw(ui));
    screen.key(Key::Escape, |ui| app.draw(ui));
    assert!(screen.find("Fleet & inventory").is_none());
    assert!(screen.ctx.memory(|m| m.focused().is_some()));
    screen.click(icon::MAGNIFYING_GLASS, |ui| app.draw(ui));
    assert!(app.drawer_open);
    assert_eq!(app.appearance.collapsed, Some(true));
    let trigger = app.drawer_trigger.unwrap();
    screen.frame(vec![Event::Text("market".into())], |ui| app.draw(ui));
    assert_eq!(app.workspace_search, "market");
    screen.key(Key::Escape, |ui| app.draw(ui));
    assert!(!app.drawer_open);
    assert!(screen.ctx.memory(|m| m.has_focus(trigger)));
    assert!(app.workspace_search.is_empty());
    screen.size = vec2(720.0, 600.0);
    screen.settle(|ui| app.draw(ui));
    screen.click_at(pos2(55.0, 16.0), |ui| app.draw(ui));
    assert!(app.drawer_open);
    let row = screen.text.iter().find(|(label, rect, _, _)| label == "Dashboard" && rect.left() < 254.0).unwrap().1;
    screen.click_at(row.center(), |ui| app.draw(ui));
    assert_eq!(app.page, Page::Dashboard);
    assert!(!app.drawer_open);
    app.settings_save_failed = true;
    screen.settle(|ui| app.draw(ui));
    screen.click("Retry saving settings", |ui| app.draw(ui));
    assert!(!app.settings_save_failed && dir.join("settings.json").is_file());
    app.notices.push(crate::notices::Notice {
        title: "Fixture recovery", text: "Synthetic warning".into(), closable: true, action: None,
    });
    screen.settle(|ui| app.draw(ui));
    screen.click("Close", |ui| app.draw(ui));
    assert!(app.notices.is_empty());
    let mut store = Store::default();
    eframe::App::save(&mut app, &mut store);
    assert_eq!(eframe::get_value::<Page>(&store, "page"), Some(Page::Dashboard));
    assert_eq!(eframe::get_value::<crate::theme::Appearance>(&store, "appearance").unwrap().collapsed, Some(true));
}
