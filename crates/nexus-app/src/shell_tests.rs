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

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Store(std::collections::HashMap<String, String>);

impl eframe::Storage for Store {
    fn get_string(&self, key: &str) -> Option<String> { self.0.get(key).cloned() }
    fn set_string(&mut self, key: &str, value: String) { self.0.insert(key.into(), value); }
    fn remove_string(&mut self, key: &str) { self.0.remove(key); }
    fn flush(&mut self) {}
}

#[test]
fn recovery_startup_lock() {
    let dir = std::env::temp_dir().join(format!("startup-lock-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = crate::single_instance(&dir, false).unwrap();
    for phase in [0, 1, 2] {
        file.set_len(phase).unwrap();
        assert!(crate::single_instance(&dir, false).is_none());
        assert_eq!(std::fs::File::open(dir.join("instance.lock")).unwrap().metadata().unwrap().len(), phase);
    }
    drop(file);
    assert_eq!(crate::single_instance(&dir, false).unwrap().metadata().unwrap().len(), 0);
}

impl NexusApp {
    fn new(cc: &eframe::CreationContext<'_>, dir: PathBuf, page: Option<Page>, shot: Option<ScreenshotJob>, ov: Overrides, owns: bool) -> Self {
        crate::theme::install(&cc.egui_ctx);
        let market = crate::market::MarketService::open(&dir, &cc.egui_ctx);
        Self::finish_startup(cc.egui_ctx.clone(), cc.storage, dir, page, shot, ov, owns, market)
    }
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
    screen.settle(|ui| app.draw(ui));
    screen.click_at(pos2(42.,106.), |ui| app.draw(ui));
    assert!(app.closed_nav_groups.contains("Command"));
    screen.click("OPERATIONS", |ui| app.draw(ui));
    assert_eq!(app.closed_nav_groups.len(), 2);
    screen.click_at(pos2(42.,106.), |ui| app.draw(ui));
    assert!(app.closed_nav_groups.contains("Operations"));
    screen.click("Objectives", |ui| app.draw(ui));
    assert_eq!(app.page, Page::Objectives);
    let search = egui::Id::new("workspace-search");
    // Empty journals otherwise exercise only the setup fallback on most routes.
    let start = std::time::Instant::now();
    while !matches!(app.core.status.read().phase, Phase::Live) {
        assert!(start.elapsed().as_secs() < 10);
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let empty = std::mem::take(&mut *app.core.model.write());
    for line in [
        r#"{"timestamp":"2026-12-10T18:00:01Z","event":"Commander","FID":"F1","Name":"Fixture"}"#,
        r#"{"timestamp":"2026-12-10T18:00:02Z","event":"LoadGame","FID":"F1","Commander":"Fixture","Ship":"anaconda","ShipID":1,"FuelLevel":16.0,"FuelCapacity":32.0,"GameMode":"Solo","Credits":950000,"Loan":0}"#,
        r#"{"timestamp":"2026-12-10T18:00:03Z","event":"Location","StarSystem":"Alpha","SystemAddress":1001,"Docked":false}"#,
    ] {
        let (ts, name) = nexus_journal::raw::scan_line(line).unwrap();
        let event = nexus_journal::Event::parse(name, line).unwrap();
        app.core.model.write().apply(
            &nexus_journal::EventCtx { ts, name, line, live: false },
            &event, &mut nexus_model::Alerts::disabled(),
        );
    }
    assert_eq!(app.core.model.read().active().unwrap().location.system, "Alpha");
    app.open_workspace(Page::Dashboard);
    let draft = "Review route\nKeep this unsent";
    app.ask_ui.input = draft.to_owned();
    let mut visited = Vec::new();
    for &(_, pages) in Page::GROUPS {
        for &page in pages {
            assert!(!visited.contains(&page));
            screen.settle(|ui| app.draw(ui));
            screen.click_at(pos2(43., 73.), |ui| app.draw(ui));
            assert!(app.directory_open && screen.ctx.memory(|m| m.has_focus(search)), "{page:?}");
            screen.frame(vec![Event::Text(page.label().into())], |ui| app.draw(ui));
            assert_eq!(app.workspace_search, page.label());
            screen.key(Key::Enter, |ui| app.draw(ui));
            assert_eq!(app.page, page);
            assert!(app.workspace_search.is_empty() && !app.directory_open);
            screen.settle(|ui| app.draw(ui));
            assert_eq!(app.ask_ui.input, draft, "opening {page:?}");
            if page == Page::Navigation {
                let x = screen.size.x - 65.;
                screen.click_at(pos2(x, 24.), |ui| app.draw(ui));
                screen.settle(|ui| app.draw(ui));
                screen.whole("Commander profile");
                assert_eq!(app.page, page);
                screen.key(Key::Escape, |ui| app.draw(ui));
                screen.settle(|ui| app.draw(ui));
                assert_eq!(app.page, page);
                assert_eq!(app.ask_ui.input, draft);
            }
            screen.click_at(pos2(43., 73.), |ui| app.draw(ui));
            assert!(app.directory_open && screen.ctx.memory(|m| m.has_focus(search)));
            screen.frame(vec![Event::Text("Dashboard".into())], |ui| app.draw(ui));
            screen.key(Key::Enter, |ui| app.draw(ui));
            screen.settle(|ui| app.draw(ui));
            assert_eq!(app.page, Page::Dashboard, "return from {page:?}");
            assert!(!app.directory_open && app.workspace_search.is_empty());
            assert_eq!(app.ask_ui.input, draft, "return from {page:?}");
            visited.push(page);
            eprintln!("Directory round trip with draft preserved: {page:?}");
        }
    }
    assert_eq!(visited.len(), 22);
    screen.size = vec2(1440., 760.);
    screen.settle(|ui| app.draw(ui));
    screen.click("Preferences", |ui| app.draw(ui));
    screen.click("Manage favorites", |ui| app.draw(ui));
    screen.click(&format!("{}  {}", Page::Ask.icon(), Page::Ask.label()), |ui| app.draw(ui));
    assert_eq!(app.settings.dashboard.favorites, vec![Page::Ask]);
    screen.click("Manage favorites", |ui| app.draw(ui));
    screen.click("Open terminology guide", |ui| app.draw(ui));
    screen.click("Back to preferences", |ui| app.draw(ui));
    screen.click("Collapsed sidebar", |ui| app.draw(ui));
    assert_eq!(app.appearance.collapsed, Some(true));
    let mut saved = Store::default();
    eframe::App::save(&mut app, &mut saved);
    assert_eq!(eframe::get_value::<crate::theme::Appearance>(&saved, "appearance").unwrap().collapsed, Some(true));
    screen.click("Reset display preferences", |ui| app.draw(ui));
    assert_eq!(app.appearance.collapsed, None);
    assert!(app.settings.dashboard.favorites.is_empty());
    screen.key(Key::Escape, |ui| app.draw(ui));
    assert_eq!(app.ask_ui.input, draft);
    *app.core.model.write() = empty;
    screen.size = vec2(1152., 520.);
    screen.settle(|ui| app.draw(ui));
    app.ask_ui.input.clear();
    let shortcut = Event::Key {key: Key::K, physical_key: None, pressed: true, repeat: false,
        modifiers: egui::Modifiers::CTRL | egui::Modifiers::COMMAND};
    screen.frame(vec![shortcut.clone()], |ui| app.draw(ui));
    screen.settle(|ui| app.draw(ui));
    assert!(app.directory_open);
    screen.frame(vec![Event::Text("fleet".into())], |ui| app.draw(ui));
    screen.key(Key::ArrowDown, |ui| app.draw(ui));
    assert_eq!(app.workspace_match, 1);
    screen.key(Key::ArrowUp, |ui| app.draw(ui));
    assert_eq!(app.workspace_match, 0);
    screen.key(Key::ArrowDown, |ui| app.draw(ui));
    screen.key(Key::Tab, |ui| app.draw(ui));
    screen.key(Key::Enter, |ui| app.draw(ui));
    assert_eq!(app.page, Page::Carrier);
    assert!(!app.directory_open);
    screen.frame(vec![shortcut.clone()], |ui| app.draw(ui));
    screen.settle(|ui| app.draw(ui));
    screen.key(Key::Escape, |ui| app.draw(ui));
    assert!(app.workspace_search.is_empty() && !app.directory_open);
    screen.click_at(pos2(43.,73.), |ui| app.draw(ui));
    screen.frame(vec![Event::Text("missing".into())], |ui| app.draw(ui));
    screen.settle(|ui| app.draw(ui));
    screen.whole("No matching workspaces.");
    screen.key(Key::Enter, |ui| app.draw(ui));
    assert!(app.directory_open);
    screen.key(Key::Escape, |ui| app.draw(ui));

    screen.size = vec2(1152.0, 360.0);
    screen.settle(|ui| app.draw(ui));
    screen.scroll(90.0, 150.0, -1800.0, |ui| app.draw(ui));
    screen.rect("HUD & cockpit");
    screen.click("Settings", |ui| app.draw(ui));
    assert_eq!(app.page, Page::Settings);
    screen.click("Accounts & sync", |ui| app.draw(ui));
    assert_eq!(app.page, Page::Accounts);
    screen.click("Welcome / About", |ui| app.draw(ui));
    assert_eq!(app.page, Page::Settings);
    assert!(app.settings.welcomed);
    screen.size = vec2(1152., 720.);
    screen.settle(|ui| app.draw(ui));
    screen.click_at(pos2(32., 20.), |ui| app.draw(ui));
    screen.click("Commander overview", |ui| app.draw(ui));
    assert_eq!(app.page, Page::Dashboard);
    screen.click_at(pos2(48., 702.), |ui| app.draw(ui));
    let account = screen.text.iter().rev().find(|(t,_,_,_)| t.ends_with("Accounts & Sync")).unwrap().1;
    screen.click_at(account.center(), |ui| app.draw(ui));
    assert_eq!(app.page, Page::Accounts);
    app.assistant.exchanges.push(crate::assistant::Exchange {
        question: "Fixture".into(), mission: None, answer: Some(Ok("Local".into())),
        tools: vec![], usage: None, usage_open: false, native_evidence: vec![],
        presentation: Default::default(), stopped: false,
    });
    screen.scroll(80., 220., 1800., |ui| app.draw(ui));
    screen.click_at(pos2(41.,159.), |ui| app.draw(ui));
    assert_eq!(app.page, Page::Ask);
    assert_eq!(app.assistant.exchanges.len(), 1);
    screen.click_at(pos2(32., 20.), |ui| app.draw(ui));
    screen.click("New conversation", |ui| app.draw(ui));
    assert_eq!(app.page, Page::Ask);
    assert!(app.assistant.exchanges.is_empty());

    screen.click_at(pos2(43.,73.), |ui| app.draw(ui));
    // Centered dialog has an 840 point outer width and a 24 point maximized inset.
    screen.click_at(pos2(925., 59.), |ui| app.draw(ui));
    assert!(app.directory_maximized);
    screen.click_at(pos2(1057., 59.), |ui| app.draw(ui));
    assert!(!app.directory_maximized);
    screen.click_at(pos2(485.,128.), |ui| app.draw(ui));
    screen.key(Key::ArrowDown, |ui| app.draw(ui));
    screen.key(Key::ArrowUp, |ui| app.draw(ui));
    assert!(app.highlight_match && app.workspace_match == 0);
    let star=screen.rect("☆").center();
    screen.click_at(star, |ui| app.draw(ui));
    assert_eq!(app.settings.dashboard.favorites, vec![Page::Ask]);
    screen.click_at(star, |ui| app.draw(ui));
    assert!(app.settings.dashboard.favorites.is_empty());
    screen.key(Key::Escape, |ui| app.draw(ui));
    screen.click_at(pos2(142.,73.), |ui| app.draw(ui));
    assert_eq!(app.appearance.collapsed, Some(true));
    screen.click_at(pos2(27.,205.), |ui| app.draw(ui));
    assert_eq!(app.page, Page::Objectives);
    screen.click_at(pos2(27.,70.), |ui| app.draw(ui));
    assert!(app.directory_open);
    let trigger = app.drawer_trigger.unwrap();
    screen.frame(vec![Event::Text("market".into())], |ui| app.draw(ui));
    assert_eq!(app.workspace_search, "market");
    screen.key(Key::Escape, |ui| app.draw(ui));
    assert!(!app.directory_open);
    assert!(screen.ctx.memory(|m| m.has_focus(trigger)));
    assert!(app.workspace_search.is_empty());
    screen.frame(vec![shortcut.clone()], |ui| app.draw(ui));
    screen.size = vec2(680.0, 600.0);
    screen.settle(|ui| app.draw(ui));
    assert!(app.directory_open);
    screen.key(Key::Escape, |ui| app.draw(ui));
    let anchor = app.navigation_anchor.unwrap();
    assert_ne!(anchor, trigger);
    assert!(screen.ctx.memory(|m| m.has_focus(anchor)));
    screen.click_at(pos2(55.0, 16.0), |ui| app.draw(ui));
    assert!(app.drawer_open);
    screen.frame(vec![shortcut], |ui| app.draw(ui));
    assert!(app.drawer_open && !app.directory_open);
    screen.click_at(pos2(43.,73.), |ui| app.draw(ui));
    screen.settle(|ui| app.draw(ui));
    assert!(app.directory_open);
    let dashboard=screen.text.iter().rev().find(|(t,_,_,_)| t=="Dashboard").unwrap().1;
    screen.click_at(dashboard.center(), |ui| app.draw(ui));
    assert_eq!(app.page, Page::Dashboard);
    assert!(!app.drawer_open);
    assert!(!app.directory_open);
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
    // Empty isolated journals must still expose the toolbar and setup actions.
    screen.size = vec2(1440., 760.);
    screen.settle(|ui| app.draw(ui));
    for (label, title) in [("GAME & SERVICES", "Connections & services"), ("BALANCE", "Credits, session & holdings"), ("COMMANDER", "Commander profile"), ("Session unknown", "Credits, session & holdings")] {
        assert!(screen.rect(label).bottom() < 48.);
        screen.click(label, |ui| app.draw(ui));
        screen.whole(title);
        screen.key(Key::Escape, |ui| app.draw(ui));
        assert!(screen.find(title).is_none());
    }
    screen.size = vec2(1040., 680.);
    screen.settle(|ui| app.draw(ui));
    assert!(screen.find("Session unknown").is_none());
    let options = screen.rect("GAME & SERVICES").left() - 38.;
    screen.click_at(pos2(options, 24.), |ui| app.draw(ui));
    screen.whole(icon::BELL);
    screen.click(icon::BELL, |ui| app.draw(ui));
    assert!(app.alert_history.is_open());
    screen.click_at(pos2(800., 620.), |ui| app.draw(ui));
    assert!(!app.alert_history.is_open());
    app.drain_alerts();
    app.notify(demo_alerts().into_iter().next().unwrap());
    assert_eq!(app.alert_history.unseen(), 1);
    app.core.model.write().set_source_generation(991);
    app.drain_alerts();
    assert_eq!(app.alert_history.unseen(), 0);
    assert!(app.toasts.is_empty());
    screen.settle(|ui| app.draw(ui));
    if screen.find(icon::BELL).is_none() {
        screen.click_at(pos2(options, 24.), |ui| app.draw(ui));
    }
    let enabled = app.settings.overlay.enabled;
    let locked = app.settings.overlay.locked;
    if !enabled { screen.click(icon::PICTURE_IN_PICTURE, |ui| app.draw(ui)); }
    assert!(app.settings.overlay.enabled);
    screen.click(if locked { icon::LOCK_SIMPLE } else { icon::LOCK_SIMPLE_OPEN }, |ui| app.draw(ui));
    eframe::App::save(&mut app, &mut Store::default());
    let (saved, problem) = crate::settings::Settings::load(&dir);
    assert!(problem.is_none());
    assert!(saved.overlay.enabled);
    assert_eq!(saved.overlay.locked, !locked);
    screen.click(icon::PICTURE_IN_PICTURE, |ui| app.draw(ui));
    assert!(!app.settings.overlay.enabled);
    for (glyph, choice) in [
        (icon::SUN, egui::ThemePreference::Light),
        (icon::MOON, egui::ThemePreference::Dark),
        (icon::MONITOR, egui::ThemePreference::System),
    ] {
        screen.click(glyph, |ui| app.draw(ui));
        assert_eq!(app.appearance.theme, choice);
        crate::theme::apply(&screen.ctx, app.appearance);
        screen.settle(|ui| app.draw(ui));
    }
    screen.click("Accent", |ui| app.draw(ui));
    screen.settle(|ui| app.draw(ui));
    for (_, label) in crate::theme::Accent::OPTIONS { screen.rect(label); }
    screen.click("Blue", |ui| app.draw(ui));
    assert_eq!(app.appearance.accent, crate::theme::Accent::Blue);
    let mut prefs = Store::default();
    eframe::App::save(&mut app, &mut prefs);
    let restored = eframe::get_value::<crate::theme::Appearance>(&prefs, "appearance").unwrap();
    assert_eq!(restored.theme, egui::ThemePreference::System);
    assert_eq!(restored.accent, crate::theme::Accent::Blue);
    assert_eq!(restored.collapsed, Some(true));
    screen.settle(|ui| app.draw(ui));
    if screen.find(icon::BELL).is_none() {
        screen.click_at(pos2(options, 24.), |ui| app.draw(ui));
    }
    screen.click(icon::CHART_BAR, |ui| app.draw(ui));
    screen.whole("Model attempts");
    screen.key(Key::Escape, |ui| app.draw(ui));
    screen.click("GAME & SERVICES", |ui| app.draw(ui));
    screen.key(Key::PageDown, |ui| app.draw(ui));
    screen.click("Open Accounts & sync", |ui| app.draw(ui));
    assert_eq!(app.page, Page::Accounts);
    app.settings_ui.show_about(&screen.ctx);
    app.open_workspace(Page::Dashboard);
    screen.settle(|ui| app.draw(ui));
    screen.click_at(pos2(options, 24.), |ui| app.draw(ui));
    screen.click(icon::PALETTE, |ui| app.draw(ui));
    assert_eq!(app.page, Page::Settings);
    screen.settle(|ui| app.draw(ui));
    screen.rect("Choose how Praetorium looks");
    screen.click("Light", |ui| app.draw(ui));
    assert_eq!(app.appearance.theme, egui::ThemePreference::Light);
    app.open_workspace(Page::Dashboard);
    app.settings_ui.show_about(&screen.ctx);
    app.log.tab = pages::logbook::Tab::Jumps;
    app.log.filter = "private search".into();
    app.closed_nav_groups.insert("Operations".into());
    app.objective_ui.conversation_hidden = true;
    let mut store = Store::default();
    eframe::App::save(&mut app, &mut store);
    let path = dir.join("fixture-ui.json");
    std::fs::write(&path, serde_json::to_vec(&store).unwrap()).unwrap();
    drop(app);
    let store: Store = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let mut cc = eframe::CreationContext::_new_kittest(egui::Context::default());
    cc.storage = Some(&store);
    let ov = Overrides { journal_dir: Some(dir.join("fixture-journals")), mute: true, ..Default::default() };
    let app = NexusApp::new(&cc, dir, None, None, ov, false);
    assert_eq!(app.log.tab, pages::logbook::Tab::Jumps);
    assert!(app.log.filter.is_empty());
    assert_eq!(cc.egui_ctx.data(|d| d.get_temp::<&'static str>(egui::Id::new("settings-section-jump"))), Some("About & support"));
    assert!(app.closed_nav_groups.contains("Operations"));
    assert!(app.objective_ui.conversation_hidden);
    assert_eq!(app.appearance.theme, egui::ThemePreference::Light);
    assert_eq!(app.appearance.accent, crate::theme::Accent::Blue);
    assert_eq!(eframe::get_value::<Page>(&store, "page"), Some(Page::Dashboard));
    assert_eq!(eframe::get_value::<crate::theme::Appearance>(&store, "appearance").unwrap().collapsed, Some(true));
}
