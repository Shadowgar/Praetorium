//! Native workspace shell, page routing, application status and alerts.

use crate::core::{Core, Phase};
use crate::pages::{self, Page};
use crate::settings::Settings;
use crate::theme::{display, pal, size};
use crate::tts::Speaker;
use crate::widgets;
use egui::{Align, Align2, Color32, CornerRadius, Frame, Layout, Margin, Rect, RichText, Sense, Stroke, Ui, Vec2};
use egui_phosphor::regular as icon;
use nexus_model::{Alert, Model, Priority};
use std::path::PathBuf;
use std::time::{Duration, Instant};

#[path = "shell/mod.rs"]
pub(crate) mod shell;
use shell::shell_capacity;
mod startup;
pub use startup::Startup;

struct Toast {
    alert: Alert,
    born: Instant,
}

/// `--screenshot <file>`: render once the journals are loaded, save a PNG, exit (for docs/tests).
/// Command-line overrides (testing / special setups).
#[derive(Default)]
pub struct Overrides {
    pub journal_dir: Option<PathBuf>,
    /// Never speak (tests).
    pub mute: bool,
    /// Sub-tab to open on the start page (screenshots), e.g. `sell` for Market.
    pub tab: Option<String>,
    /// `--demo` (screenshot runs only): sample content for pages that need an account, e.g. Ask.
    pub demo: bool,
    /// Disposable screenshot appearance override.
    pub shot_appearance: Option<crate::theme::Appearance>,
    /// `--overlay <moment>`: the overlay with sample content (see `overlay::DEMOS`), and in the main window the moment
    /// compact and expanded, for screenshots.
    pub overlay_demo: Option<String>,
    /// The window renderer was set up for a see-through overlay (Settings › Overlay, read at start).
    pub overlay_see_through: bool,
    /// `--updated <version>`: an update's Restart now started this run, from that version.
    pub updated_from: Option<String>,
    /// `--gpu-reset`: the last run lost its graphics device and started this one (gpu.rs).
    pub gpu_reset: bool,
}

pub struct ScreenshotJob {
    pub path: PathBuf,
    pub frames: u32,
    pub requested: bool,
    pub delay: Duration,
    pub started: Instant,
}

impl ScreenshotJob {
    pub fn new(path: PathBuf, delay: Duration) -> Self {
        ScreenshotJob { path, frames: 0, requested: false, delay, started: Instant::now() }
    }
}

fn save_png(path: &std::path::Path, img: &egui::ColorImage) {
    let bytes: Vec<u8> = img.pixels.iter().flat_map(|c| c.to_srgba_unmultiplied()).collect();
    match image::RgbaImage::from_raw(img.size[0] as u32, img.size[1] as u32, bytes) {
        Some(buf) => match buf.save(path) {
            Ok(()) => tracing::info!(path = %path.display(), "screenshot saved"),
            Err(e) => tracing::error!(path = %path.display(), "screenshot save failed: {e}"),
        },
        None => tracing::error!("screenshot buffer size mismatch"),
    }
}

pub struct NexusApp {
    appearance: crate::theme::Appearance,
    workspace_search: String,
    workspace_match: usize,
    highlight_match: bool,
    closed_nav_groups: std::collections::HashSet<String>,
    drawer_open: bool,
    directory_open: bool,
    directory_maximized: bool,
    drawer_trigger: Option<egui::Id>,
    restore_navigation_focus: bool,
    navigation_anchor: Option<egui::Id>,
    focus_directory: bool,
    board: pages::dashboard::Board,
    #[cfg(debug_assertions)]
    objective_review: Option<pages::dashboard::ObjectiveReview>,
    brand_icon: egui::TextureHandle,
    game_media: crate::game_media::Catalogue,
    core: Core,
    settings: Settings,
    /// What the commander should know from the start (settings file, last run, …), above every page until closed.
    notices: Vec<crate::notices::Notice>,
    /// settings.json couldn't be read (or copied aside), so it isn't saved over this run.
    settings_read_only: bool,
    data_dir: PathBuf,
    page: Page,
    reveal_workspace: Option<Page>,
    toasts: Vec<Toast>,
    /// Every alert of this run, behind the bell in the toolbar.
    alert_scope: Option<(u64, u64)>,
    alert_ship: Option<u64>,
    alert_history: crate::alert_history::AlertHistory,
    speaker: Speaker,
    applied_scale: f32,
    settings_dirty: Option<Instant>,
    settings_save_failed: bool,
    support_restore_failed: bool,
    explo: pages::exploration::ExplorationUi,
    exo: pages::exobio::ExobioUi,
    mining_ui: pages::mining::MiningUi,
    fleet: pages::fleet::FleetUi,
    eng: pages::engineering::EngineeringUi,
    missions: pages::missions::MissionsUi,
    combat: pages::combat::CombatUi,
    log: pages::logbook::LogbookUi,
    navigation_scope: Option<(u64, u64)>,
    itineraries: Option<pages::navigation::recovery::Store>,
    map: pages::galaxy_map::MapUi,
    binds: pages::bindings::BindsUi,
    hud: pages::hud::HudUi,
    settings_ui: pages::settings::SettingsUi,
    nav: pages::navigation::NavUi,
    /// Shared async runtime for network services (Spansh, EDDN, uploads).
    rt: tokio::runtime::Runtime,
    spansh: nexus_spansh::Spansh,
    accounts: pages::accounts::AccountsUi,
    /// EDDN / EDSM / Inara / EDAstro uploads (all off until enabled in Accounts).
    sync: crate::sync::SyncService,
    frontier: crate::frontier::Frontier,
    /// The game's screenshots saved again as PNG (off until enabled in Settings).
    shots: crate::screenshots::ScreenshotService,
    /// Local galaxy/market database + live EDDN feed.
    market: crate::market::MarketService,
    buyers: crate::finder::BuyerBook,
    market_ui: pages::market::MarketUi,
    station_lookup: crate::station::Lookup,
    colo: pages::colonisation::ColonisationUi,
    /// The "Ask" assistant and its page state.
    assistant: crate::assistant::AssistantService,
    ask_ui: pages::ask::AskUi,
    objectives: crate::objectives::ObjectiveService,
    objective_ui: pages::objectives::ObjectiveUi,
    /// AI agents on this computer, over MCP (Settings › AI agents; off by default), and their own Spansh client: one
    /// request at a time, so they never hold up the app's own searches.
    mcp: crate::mcp::McpService,
    agents_spansh: nexus_spansh::Spansh,
    // Command-line overrides: applied at runtime, never written to settings.json.
    overrides: Overrides,
    shot: Option<ScreenshotJob>,
    /// The commander (FID) and their number of jumps at the last look: one more is a jump, which puts the next system
    /// on the clipboard (`jumped`). None until the first look after the journals are read.
    last_jump_count: Option<(String, usize)>,
    /// What the commander was doing at the last Status.json update or journal event (Settings › Follow my flight).
    flight: crate::follow::Follower,
    /// Whether the game's process runs on this computer, for a game that ends without a `Shutdown` (a crash).
    game_process: crate::game_process::GameProcess,
    /// The game's process has been seen on this computer since the journals were read: when it goes, so has the game.
    game_seen_here: bool,
    /// The journal folder in use is the one Praetorium found by itself, this computer's own (not one set in Settings or
    /// on the command line): on Windows, the game's process missing then means the game isn't running.
    own_journals: bool,
    clipboard: Option<arboard::Clipboard>,
    /// The overlay: the island at the top of the game's screen, in a window of its own.
    overlay: crate::overlay::window::Overlay,
    /// Alerts to XSOverlay (Settings › Overlay; off by default).
    xsoverlay: crate::overlay::xsoverlay::XsOverlay,
    /// Looking for a cockpit-light dimmer from 0.3.0 in the game folders (a notice if there is one).
    dimmer_check: Option<crate::jobs::Job<bool>>,
    /// When this frame's work began, and when a slow frame was last logged.
    frame_started: Option<Instant>,
    slow_frame_logged: Option<Instant>,
    /// The commander and their model's `mining.spots_rev` and `drops_rev` when the Rhino's deposits and hover drops
    /// were last copied into the settings.
    deposits_rev: (String, u64, u64),
    /// The support card shown at start (`support::at_start`) until it's closed.
    support: Option<crate::support::Card>,
    /// Newer versions: the checks, the banner, the download (update.rs).
    update: crate::update::Updater,
}

impl NexusApp {
    fn finish_startup(ctx: egui::Context, storage: Option<&dyn eframe::Storage>, data_dir: PathBuf, start_page: Option<Page>, shot: Option<ScreenshotJob>, ov: Overrides, owns_profile: bool, mut market: crate::market::MarketService) -> Self {
        let appearance = ov.shot_appearance.or_else(|| storage.and_then(|s| eframe::get_value(s, "appearance"))).unwrap_or_default();
        let (mut settings, settings_problem) = Settings::load(&data_dir);
        if crate::launch::tracing_cockpit() {
            settings.accounts.eddn_listen = false;
            settings.updates.check = false;
            settings.auto_copy_next_system = false;
            settings.tts_enabled = false;
            settings.welcomed = true;
        }
        let wake = ctx.clone();
        let mut objectives = crate::objectives::ObjectiveService::start(&data_dir, owns_profile, move || wake.request_repaint());
        let settings_read_only = settings_problem.as_ref().is_some_and(|p| !p.can_save);
        let mut notices = Vec::new();
        if let Some(p) = settings_problem {
            // While nothing is saved it stays: changes made then would otherwise be lost without a word.
            notices.push(crate::notices::Notice { title: "Your settings file couldn't be read as it was", text: p.what, closable: p.can_save, action: Some(crate::notices::Action::DataFolder) });
        }
        // Test runs (screenshots) leave the marker and the notices of real runs alone.
        if shot.is_none() {
            notices.extend(crate::notices::last_run(&data_dir, ov.gpu_reset));
            notices.extend(crate::notices::running_from_zip());
        }
        let isolated = crate::launch::local_only();
        #[cfg(windows)]
        if !isolated && std::env::var_os(crate::launch::DATA_HOME).is_none() {
            notices.extend(crate::notices::legacy_windows_profile(&data_dir));
        }
        if !crate::launch::isolated() && !crate::launch::tracing_cockpit() { nexus_hud::install::set_game_dir(settings.game_dir.as_deref()); }
        let page = start_page.or_else(|| storage.and_then(|s| eframe::get_value(s, "page"))).unwrap_or(Page::Dashboard);
        let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(2).thread_name("nexus-net").enable_all().build().expect("tokio runtime");
        market.set_watches(&settings.price_watches);
        let own_journals = ov.journal_dir.is_none() && settings.journal_dir.is_none();
        let core = start_core(&ctx, ov.journal_dir.as_ref().or(settings.journal_dir.as_ref()), market.history_sink(), &settings);
        objectives.set_journal(core.index.clone());
        market.attach(&core);
        market.set_listen(!isolated && settings.accounts.eddn_listen, rt.handle());
        // Test runs (CLI journal folder, screenshots) never upload, and never touch the game's screenshots: replayed
        // journals must not reach the services or the Pictures folder.
        let follow_game = !crate::launch::isolated() && ov.journal_dir.is_none() && shot.is_none();
        let live_run = !isolated && follow_game;
        if owns_profile && follow_game && (live_run || crate::launch::offline()) {
            crate::archive::start(&data_dir);
        }
        let sync = if live_run { crate::sync::SyncService::start(&core, &settings.accounts, &data_dir, rt.handle()) } else { crate::sync::SyncService::disabled() };
        let shots = if live_run { crate::screenshots::ScreenshotService::start(&core, &settings.screenshots, &ctx) } else { crate::screenshots::ScreenshotService::disabled() };
        let mut market_ui = pages::market::MarketUi::new(settings.market.clone());
        if let Some(t) = ov.tab.as_deref().and_then(pages::market::Tab::from_name) {
            market_ui.tab = t;
            // Trade routes search, the Station tab opens this system's markets side by side, and `browse` opens Find
            // commodity's whole list.
            market_ui.autorun = shot.is_some() && matches!(t, pages::market::Tab::Routes | pages::market::Tab::Docked);
            market_ui.browse = shot.is_some() && ov.tab.as_deref().is_some_and(|n| n.eq_ignore_ascii_case("browse"));
        }
        let map = pages::galaxy_map::MapUi::new(ov.tab.as_deref() == Some("galaxy"));
        pages::stats::open_tab(&ctx, ov.tab.as_deref());
        let speaker = Speaker::start();
        speaker.set_rate(settings.tts_rate);
        speaker.set_volume(settings.tts_volume);
        speaker.set_voice(&settings.tts_voice);
        speaker.set_engine(settings.tts_engine);
        // Screenshot runs never open it: nothing may pop up over the game.
        let overlay = crate::overlay::window::Overlay::new(ov.overlay_see_through, shot.is_none(), ov.overlay_demo.as_deref().and_then(crate::overlay::demo));
        if let Some(name) = ov.overlay_demo.as_deref()
            && crate::overlay::demo(name).is_none()
        {
            tracing::warn!("--overlay {name}: no such moment (one of {})", crate::overlay::DEMOS.join(", "));
        }
        let agents_spansh = nexus_spansh::Spansh::gen2(isolated, 1);
        let mut mcp = crate::mcp::McpService::default();
        // Screenshot runs never answer agents.
        mcp.apply(!isolated && settings.ai.agents && shot.is_none(), || agent_tools(&core, market.db.clone(), rt.handle(), &agents_spansh), rt.handle());
        // `--demo` screenshots fill the alert history, and `--tab bell` opens it, so its design can be checked (not
        // "alerts": Market has a tab of that name).
        let demo = ov.demo && shot.is_some();
        let shot_tab = ov.tab.clone().filter(|_| shot.is_some());
        let mut alert_history = crate::alert_history::AlertHistory::default();
        if demo {
            // As if Praetorium had been running for an hour.
            alert_history = crate::alert_history::AlertHistory::since(nexus_journal::Timestamp(nexus_journal::Timestamp::now().0 - 3600));
            for a in demo_alerts() {
                alert_history.push(&a);
            }
            if ov.tab.as_deref() == Some("bell") {
                alert_history.toggle();
            }
        }
        // Test runs never check for updates; `--tab update` and its siblings show the update's states.
        let update = crate::update::Updater::new(live_run, &mut settings.updates, ov.updated_from.clone(), &data_dir, rt.handle().clone(), shot_tab.as_deref());
        let restarted = ov.updated_from.is_some();
        let brand_icon = ctx.load_texture(
            "praetorium-emblem",
            egui::ColorImage::from_rgba_unmultiplied([64, 64], &crate::icon::rgba(64)),
            egui::TextureOptions::LINEAR,
        );
        let support = crate::support::at_start(live_run, restarted, settings.support_reminder_dismissed, shot_tab.as_deref());
        let frontier = crate::frontier::Frontier::new(data_dir.clone(), owns_profile && live_run);
        let mut settings_ui = pages::settings::SettingsUi::default();
        if let Some(storage) = storage {
            settings_ui.restore_section(&ctx, storage);
        }
        let mut log = pages::logbook::LogbookUi::default();
        log.tab = storage.and_then(|s| eframe::get_value(s, "logbook-tab")).unwrap_or_default();
        log.retire_scope();
        let mut objective_ui = pages::objectives::ObjectiveUi::default();
        objective_ui.narrow_conversation = shot_tab.as_deref() == Some("conversation");
        objective_ui.conversation_hidden = storage
            .and_then(|s| eframe::get_value(s, "hide-objective-conversation")).unwrap_or(false);
        NexusApp {
            brand_icon,
            game_media: crate::game_media::Catalogue::load(&ctx),
            core,
            appearance,
            workspace_search: String::new(),
            workspace_match: 0,
            highlight_match: false,
            closed_nav_groups: storage.and_then(|s| eframe::get_value(s, "closed-nav-groups")).unwrap_or_default(),
            drawer_open: false,
            directory_open: false,
            directory_maximized: false,
            drawer_trigger: None,
            restore_navigation_focus: false,
            navigation_anchor: None,
            focus_directory: false,
            board: Default::default(),
            #[cfg(debug_assertions)]
            objective_review: None,
            settings,
            notices,
            settings_read_only,
            data_dir,
            page,
            reveal_workspace: None,
            // `--demo` screenshots show one banner so its design can be checked.
            toasts: if demo {
                vec![Toast {
                    alert: Alert::new(nexus_journal::Timestamp::now(), nexus_model::AlertKind::Exploration, Priority::High, "Earth-like world")
                        .detail("Brestla A 1 · 3.2 M Cr if mapped, first discovery"),
                    born: Instant::now().checked_sub(Duration::from_secs(1)).unwrap_or_else(Instant::now),
                }]
            } else {
                Vec::new()
            },
            alert_scope: None,
            alert_ship: None,
            alert_history,
            speaker,
            applied_scale: 0.0,
            // The version that ran last (and a waiting update) is saved soon, so a crash doesn't announce an update twice.
            settings_dirty: live_run.then(Instant::now),
            settings_save_failed: false,
            support_restore_failed: false,
            explo: pages::exploration::ExplorationUi::new(ov.tab.as_deref(), shot.is_some()),
            exo: pages::exobio::ExobioUi::new(ov.tab.as_deref(), shot.is_some()),
            mining_ui: pages::mining::MiningUi::new(ov.tab.as_deref(), shot.is_some()),
            fleet: pages::fleet::FleetUi::new(ov.tab.as_deref(), shot.is_some()),
            eng: pages::engineering::EngineeringUi::new(ov.tab.as_deref()),
            missions: pages::missions::MissionsUi::default(),
            combat: pages::combat::CombatUi::new(ov.tab.as_deref()),
            log,
            navigation_scope: None,
            itineraries: (owns_profile && live_run).then(Default::default),
            map,
            binds: Default::default(),
            hud: pages::hud::HudUi::new(ov.tab.as_deref()),
            settings_ui,
            nav: pages::navigation::NavUi::new(ov.tab.as_deref()),
            rt,
            spansh: nexus_spansh::Spansh::gen2(isolated, 2),
            accounts: Default::default(),
            sync,
            frontier,
            shots,
            market,
            buyers: Default::default(),
            market_ui,
            station_lookup: Default::default(),
            colo: Default::default(),
            assistant: match shot_tab.as_deref() {
                Some("r3-pending") => crate::assistant::AssistantService::screenshot_pending(false),
                Some("r3-cancelled") => crate::assistant::AssistantService::screenshot_pending(true),
                _ if demo => crate::assistant::AssistantService::demo(),
                _ => Default::default(),
            },
            ask_ui: pages::ask::AskUi::new(shot.is_some() && ov.tab.as_deref() == Some("tools")),
            objectives,
            objective_ui,
            mcp,
            agents_spansh,
            overrides: ov,
            shot,
            last_jump_count: None,
            flight: Default::default(),
            // Test runs read journals nobody is writing: whether the game runs here says nothing about them.
            game_process: crate::game_process::GameProcess::start(follow_game),
            game_seen_here: false,
            own_journals,
            clipboard: None,
            overlay,
            xsoverlay: Default::default(),
            dimmer_check: (!isolated).then(|| crate::jobs::Job::spawn(&ctx, crate::notices::old_dimmer_installed)),
            frame_started: None,
            // The first frames load fonts and textures: nothing is logged in the first 10 seconds.
            slow_frame_logged: Some(Instant::now()),
            deposits_rev: (String::new(), 0, 0),
            support,
            update,
        }
    }

    /// Keeps the deposits the Rhino refined at and the locations of Rhinos dropped from a hover: both come from
    /// Status.json, so only a live run has them.
    fn remember_deposits(&mut self) {
        let model = self.core.model.read();
        let Some(gs) = model.active() else { return };
        let rev = (gs.cmdr.fid.clone(), gs.mining.spots_rev, gs.mining.drops_rev);
        if self.deposits_rev == rev {
            return;
        }
        self.deposits_rev = rev;
        if pages::mining::remember(gs, &mut self.settings.mining) {
            self.settings_dirty = Some(Instant::now());
        }
    }

    /// After every jump, put the next route system on the clipboard (paste into the galaxy map).
    fn auto_copy_next(&mut self) {
        let next = {
            let model = self.core.model.read();
            let Some(gs) = model.active() else { return };
            if self.navigation_scope != Some((model.source_generation(), model.active_generation())) {
                return;
            }
            self.nav.sync_flight(gs);
            self.nav.advance_routes(gs);
            if crate::launch::local_only() {
                return;
            }
            // Counted with the setting off too, so switching it on never acts on an old jump.
            let jumped = jumped(&mut self.last_jump_count, &gs.cmdr.fid, gs.history.jumps.len());
            if !(jumped && self.settings.auto_copy_next_system) {
                return;
            }
            match pages::navigation::active_route(gs, self.nav.planned.as_ref()).first() {
                Some(w) => w.system.clone(),
                None => return,
            }
        };
        if self.clipboard.is_none() {
            self.clipboard = arboard::Clipboard::new().ok();
        }
        if let Some(cb) = self.clipboard.as_mut() {
            match cb.set_text(next.clone()) {
                Ok(()) => self.notify(Alert::new(nexus_journal::Timestamp::now(), nexus_model::AlertKind::Navigation, Priority::Low, format!("Next: {next}")).detail("Copied to clipboard")),
                Err(e) => tracing::warn!("clipboard: {e}"),
            }
        }
    }

    /// Shows an alert as a banner and keeps it in the alert history; a repeat within 20 seconds is left out of both.
    fn notify(&mut self, a: Alert) {
        if self.alert_history.push(&a) {
            self.banner(a);
        }
    }

    fn banner(&mut self, a: Alert) {
        self.toasts.push(Toast { alert: a, born: Instant::now() });
        if self.toasts.len() > 5 {
            self.toasts.remove(0);
        }
    }

    /// A run that follows the game: not a test run, which reads journals nobody is writing (`--journal-dir`, a replay,
    /// screenshots).
    fn live_run(&self) -> bool {
        self.overrides.journal_dir.is_none() && self.shot.is_none()
    }

    /// A crash writes no `Shutdown`, so the journal alone would have the game running forever: whether it still runs
    /// comes from its process on this computer, or from a journal quiet since Praetorium started (`game_process::gone`).
    /// The verdict goes into the model, where pages, the overlay and Ask's tools read it. Never in a test run.
    fn watch_game(&mut self) {
        let watch = if self.live_run() {
            let process = self.game_process.running();
            self.game_seen_here |= process == Some(true);
            // Read and let go before the model is locked: the core thread takes the two the other way round.
            let live_lines = self.core.status.read().live_events > 0;
            Some(crate::game_process::Watch { process, seen_here: self.game_seen_here, absence_final: cfg!(windows) && self.own_journals, live_lines })
        } else {
            None
        };
        let now = nexus_journal::Timestamp::now();
        let gone = {
            let model = self.core.model.read();
            let Some(gs) = model.active() else { return };
            let gone = watch.and_then(|w| crate::game_process::gone(gs, w, now));
            if gone == gs.game_gone {
                return;
            }
            gone
        };
        let mut model = self.core.model.write();
        if gone == Some(nexus_model::state::GameGone::Process) {
            self.core.status.write().cockpit.process_ended(&model);
        }
        if let Some(gs) = model.active_mut() {
            gs.game_gone = gone;
        }
    }

    /// Follow my flight: when what the commander is doing changes, open the page that fits (`follow::Follower`). Only
    /// moves between Navigation, Exploration and Exobiology. The snapshot is kept even with the setting off, so
    /// switching it on never acts on an old transition, and the history read at start never switches.
    fn follow_flight(&mut self) {
        let target = {
            let model = self.core.model.read();
            let Some(gs) = model.active() else { return };
            self.flight.step(gs, f64::from(self.settings.auto_page_altitude_km) * 1000.0, self.settings.high_value_threshold)
        };
        let Some(target) = target else { return };
        let following = matches!(self.page, Page::Navigation | Page::Exploration | Page::Exobiology);
        if self.settings.auto_page && following && self.page != target && self.shot.is_none() && matches!(self.core.status.read().phase, Phase::Live) {
            self.page = target;
            // The page's live view, not a planner or another system left open there.
            match target {
                Page::Exploration => {
                    self.explo.tab = pages::exploration::Tab::Current;
                    self.explo.follow_current();
                }
                Page::Exobiology => self.exo.tab = pages::exobio::Tab::ThisSystem,
                _ => {}
            }
        }
    }

    fn screenshot_tick(&mut self, ctx: &egui::Context) {
        let Some(job) = self.shot.as_mut() else { return };
        job.frames += 1;
        // Once the journals are read, or couldn't be (to check the journal problem screen).
        let ready = matches!(self.core.status.read().phase, Phase::Live | Phase::Error(_));
        if ready && !job.requested && job.frames > 40 && job.started.elapsed() >= job.delay {
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
            job.requested = true;
        }
        let img = ctx.input(|i| {
            i.events.iter().find_map(|e| match e {
                egui::Event::Screenshot { image, .. } => Some(image.clone()),
                _ => None,
            })
        });
        if let Some(img) = img {
            save_png(&job.path, &img);
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        ctx.request_repaint();
    }

    fn drain_alerts(&mut self) {
        // Journal alerts first, then price alerts from the market watcher.
        let mut incoming = Vec::new();
        {
            let model = self.core.model.read();
            let scope = (model.source_generation(), model.active_generation());
            let changed = self.alert_scope.replace(scope).is_some_and(|old| old != scope);
            let ship = model.active().and_then(|gs| gs.fleet.current_ship_id);
            if changed || model.verified_fid().is_none() {
                self.speaker.retire_below(u8::MAX);
            }
            if ship != self.alert_ship {
                self.speaker.retire_ship();
                self.alert_history.ship_changed();
                self.overlay.retire_ship();
                self.toasts.retain(|t| !crate::alert_history::ship_specific(&t.alert));
                self.alert_ship = ship;
            }
            if changed {
                self.alert_history = Default::default();
                self.toasts.clear();
                self.overlay.retire_scope();
            }
            for (origin, origin_ship, alert) in self.core.alerts.try_iter() {
                if origin == scope && model.verified_fid().is_some()
                    && (origin_ship == ship || !crate::alert_history::ship_specific(&alert))
                {
                    incoming.push(alert);
                }
            }
            self.market.set_watch_scope(Some(&model));
            self.market.drain_price_alerts(&mut incoming);
        }
        for mut a in incoming {
            if !self.settings.exobio.apply_notice(&mut a) { continue; }
            // Apply the same duplicate decision to speech, overlay and history.
            if !self.alert_history.push(&a) { continue; }
            let prio = match a.priority {
                Priority::Low => 0,
                Priority::Normal => 1,
                Priority::High => 2,
                Priority::Critical => 3,
            };
            if self.settings.tts_enabled && !self.overrides.mute && prio >= self.settings.tts_min_priority
                && let Some(s) = &a.speech {
                    self.speaker.alert(prio, crate::alert_history::ship_specific(&a), s.clone());
                }
            self.overlay.alert(&a);
            if !crate::launch::local_only()
                && self.settings.overlay.xsoverlay
                && self.shot.is_none()
            {
                self.xsoverlay.send(&a);
            }
            self.banner(a);
        }
    }

    fn commander_menu(&mut self, ui: &Ui, trigger: &egui::Response) {
        let about = concat!("Praetorium ", env!("CARGO_PKG_VERSION"), "\nBased on Elite Nexus by CMDR Alka Uruskan and contributors.");
        workspace_popup(ui, trigger, |ui| {
            let status = self.core.status.read().clone();
            let model = self.core.model.clone();
            let model = model.read();
            let gs = model.active().filter(|_| matches!(status.phase, Phase::Live));
            let live = self.live_run() && game_live(true, status.last_live, gs);
            if nav_row(ui, icon::NOTE_PENCIL, "New conversation", false).clicked() {
                self.assistant.clear();
                self.open_workspace(Page::Ask);
                ui.close();
            }
            if let Some(gs) = gs {
                ui.strong(format!("CMDR {}", gs.cmdr.name));
                if let Some(ship) = gs.fleet.current() {
                    let name = if ship.name.trim().is_empty() { ship.type_name.clone() } else { format!("{} · {}", ship.name, ship.type_name) };
                    let kind = if live && gs.in_own_main_ship() { "Current ship" } else { "Last recorded ship" };
                    widgets::footnote(ui, &format!("{kind} · {name}"));
                    if let Some((fraction, reading)) = pages::dashboard::recorded_fuel(gs) {
                        let color = if fraction < 0.25 { pal::bad() } else if fraction < 0.5 { pal::warn() } else { pal::cyan() };
                        widgets::bar(ui, fraction, color, 3.0, None);
                        widgets::footnote(ui, &reading);
                    }
                }
                let location = pages::dashboard::commander_location(gs, live);
                widgets::footnote(ui, &format!("{location} · {}", gs.location.system));
                if model.verified_fid().is_none() {
                    widgets::footnote(ui, "Commander identity unverified");
                }
            }
            widgets::footnote(ui, "To switch commanders, sign in to the other commander in Elite. Praetorium follows the active journal.");
            widgets::footnote(ui, about);
            if gs.is_some() && nav_row(ui, icon::USER_CIRCLE, "Commander profile", false).clicked() {
                pages::dashboard::request_profile(ui.ctx());
                ui.close();
            }
            for (page, label) in [(Page::Dashboard, "Commander overview"), (Page::Accounts, "Accounts & Sync"), (Page::Settings, "Settings")] {
                if nav_row(ui, page.icon(), label, page == self.page).clicked() {
                    self.open_workspace(page);
                    ui.close();
                }
            }
        });
    }

    fn open_workspace(&mut self, page: Page) {
        self.page = page;
        self.drawer_open = false;
        self.directory_open = false;
        self.workspace_search.clear();
        self.workspace_match = 0;
    }

    // The toolbar and Dashboard render the same records. Both must select the
    // consuming tab, even when a different ship or historical receipt was open.
    fn inspect_holdings(&mut self, page: Page) {
        match page {
            Page::Exploration => self.explo.inspect_sales(None),
            Page::Exobiology => self.exo.inspect_sales(None),
            Page::Logbook => self.log.inspect_history(true),
            Page::Fleet => self.fleet.inspect_active(),
            _ => {}
        }
        self.reveal_workspace = Some(page);
        self.open_workspace(page);
    }

    fn inspect_claims(&mut self, bond: Option<bool>) {
        self.combat.inspect_claims(bond);
        self.reveal_workspace = Some(Page::Combat);
        self.open_workspace(Page::Combat);
    }

    fn workspace_heading(&self, ui: &mut Ui, title: &str, subtitle: &str) {
        if matches!(self.page, Page::Dashboard | Page::Ask) { return; }
        ui.add_space(10.);
        ui.label(RichText::new(title).font(display(20.)).color(pal::text()));
        if !subtitle.is_empty() {
            ui.add(egui::Label::new(RichText::new(subtitle).size(size::FOOTNOTE).color(pal::dim())).wrap());
        }
        ui.add_space(8.);
    }

    fn sharing_controls(&self, narrow: bool, items: &mut Vec<CapItem>) {
        if let Some((connected, per_min)) = self.market.feed_state() {
            let text = match (connected, narrow) {
                (true, false) => format!("{} EDDN {per_min}/min", icon::BROADCAST),
                (true, true) => format!("{} {per_min}/min", icon::BROADCAST),
                (false, _) => format!("{} EDDN…", icon::BROADCAST),
            };
            items.push(CapItem::new(text, if connected { pal::dim() } else { pal::warn() }, false).action(CapAction::MarketDb).tip(if connected { "Live market feed from EDDN. Click for the market database." } else { "EDDN disconnected. Click for the market database." }));
        }
        if self.sync.any_enabled() {
            let st = self.sync.status();
            let all = [&st.eddn, &st.edsm, &st.inara, &st.edastro];
            let sent: u64 = all.iter().map(|x| x.sent).sum();
            let queued: usize = all.iter().map(|x| x.queued).sum();
            let trouble = all.iter().any(|x| x.paused.is_some() || (x.last_error.is_some() && x.last_success.is_none()));
            let text = if queued > 0 { format!("{} {sent} · {queued} queued", icon::CLOUD_ARROW_UP) } else { format!("{} {sent}", icon::CLOUD_ARROW_UP) };
            items.push(CapItem::new(text, if trouble { pal::warn() } else { pal::dim() }, false).action(CapAction::Accounts).tip("Uploads sent this session (EDDN / EDSM / Inara / EDAstro). Click for details."));
        }
        // One button pauses or resumes every upload that's on; Accounts & sync has a switch for each.
        let uploads = self.sync.uploads();
        if !uploads.is_empty() {
            let names: Vec<&str> = uploads.iter().map(|(service, _)| service.name()).collect();
            let paused: Vec<&str> = uploads.iter().filter(|(_, paused)| *paused).map(|(service, _)| service.name()).collect();
            let what = if let [(one, _)] = uploads.as_slice() { one.name() } else { "uploads" };
            let item = if paused.is_empty() {
                let mut tip = format!("Stop sharing with {}, e.g. to keep where you are to yourself. What happens while paused is dropped, not sent later.", crate::settings::and_list(&names));
                if names.contains(&"EDDN") {
                    tip += " Prices go to EDDN only when you undock, so pausing while docked keeps a market you just found to yourself.";
                }
                CapItem::new(format!("{} Pause {what}", icon::PAUSE), pal::text(), false).tip(tip)
            } else {
                let tip = format!("Paused: {}. What happens meanwhile is dropped, not sent later. Click to share again.", crate::settings::and_list(&paused));
                CapItem::new(format!("{} Resume {what}", icon::PLAY), pal::warn(), false).tip(tip)
            };
            items.push(item.action(CapAction::TogglePause));
        }
    }

    fn toolbar_tools(&mut self, ui: &mut Ui, items: &[CapItem]) -> (Option<CapAction>, bool) {
        let mut action = None;
        let mut settings = false;
        Frame::new().stroke(Stroke::new(1.0, pal::separator())).corner_radius(10).inner_margin(3).show(ui, |ui| {
            self.accent_controls(ui);
        });
        Frame::new().stroke(Stroke::new(1.0, pal::separator())).corner_radius(10).inner_margin(2).show(ui, |ui| {
            for (theme, glyph, label) in [
                (egui::ThemePreference::System, icon::MONITOR, "Follow system appearance"),
                (egui::ThemePreference::Light, icon::SUN, "Light appearance"),
                (egui::ThemePreference::Dark, icon::MOON, "Dark appearance"),
            ] {
                if toolbar_button(ui, glyph, label, self.appearance.theme == theme).clicked() {
                    self.appearance.theme = theme;
                }
            }
        });
        if crate::launch::tracing_cockpit() {
            ui.label("Local diagnostics");
        } else if crate::launch::isolated() {
            ui.add(egui::Label::new(RichText::new(format!("{}  Isolated test mode", icon::FLASK)).size(12.0))
                .sense(Sense::hover())).on_hover_text("Services and protected actions disabled; default test profile is temporary.");
        }
        for item in items.iter().rev() {
            action = toolbar_capsule(ui, std::slice::from_ref(item)).or(action);
        }
        settings |= toolbar_button(ui, icon::PALETTE, "Appearance settings", false).clicked();
        // The alert history, at the far right as macOS keeps its notifications.
        let unseen = self.alert_history.unseen();
        let tip = match unseen {
            0 => "Alerts: every banner in the current alert log, newest first, with its time".to_string(),
            1 => "1 new alert since you last looked. Click for the alert history.".to_string(),
            n => format!("{n} new alerts since you last looked. Click for the alert history."),
        };
        let bell = toolbar_button(ui, icon::BELL, &tip, self.alert_history.is_open());
        if unseen > 0 {
            bell_badge(ui.painter(), bell.rect, unseen);
        }
        if bell.clicked() {
            self.alert_history.toggle();
        }
        self.alert_history.show(&bell);
        ui.add_space(6.0);
        let ai = &self.settings.ai;
        let background = !crate::launch::local_only() && self.objectives.ask_scope(&self.core.model.read())
            .is_some_and(|(fid, source)| ai.proactive_enabled(fid, source));
        let activity = if self.assistant.busy() { "Ask request in progress" }
            else if self.assistant.draining() { "Stopping Ask request" }
            else { self.assistant.executive.activity() };
        let usage_button = toolbar_button(ui, icon::CHART_BAR, &format!("AI usage / {activity}"), false);
        egui::Popup::menu(&usage_button).frame(widgets::popover_frame(ui.style())).gap(6.0).show(|ui| {
            let bounds = ui.ctx().content_rect().size() - Vec2::splat(48.0);
            egui::ScrollArea::both().max_width(bounds.x.min(520.0)).max_height(bounds.y)
                .show(ui, |ui| pages::ask::session_usage(ui, &self.assistant, ai, background, activity));
        });
        ui.add_space(6.0);
        let ov = &mut self.settings.overlay;
        // Wayland doesn't let a window keep itself above the others; XWayland does.
        let wayland = cfg!(target_os = "linux") && std::env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty());
        let tip = match (ov.enabled, wayland) {
            (true, _) => "Overlay on: the island at the top of the game's screen. Click to switch it off.",
            (false, true) => {
                "Overlay: a small island at the top of the game's screen that says what's going on. Wayland doesn't let apps stay on top: to keep it above the game, start Praetorium as WAYLAND_DISPLAY= ./Praetorium (it then runs through XWayland)."
            }
            (false, false) => "Overlay: a small island at the top of the game's screen that says what's going on",
        };
        if toolbar_button(ui, icon::PICTURE_IN_PICTURE, tip, ov.enabled).clicked() {
            ov.enabled = !ov.enabled;
            self.settings_dirty = Some(Instant::now());
        }
        if ov.enabled {
            ui.add_space(6.0);
            let (glyph, tip) = if ov.locked {
                (icon::LOCK_SIMPLE, "Locked: clicks go to the game. Click to unlock the overlay, then drag it where you want it.")
            } else {
                (icon::LOCK_SIMPLE_OPEN, "Unlocked: drag the overlay to move it, or click it to open its page here. Click to lock it again.")
            };
            if toolbar_button(ui, glyph, tip, !ov.locked).clicked() {
                ov.locked = !ov.locked;
                self.settings_dirty = Some(Instant::now());
            }
        }
        (action, settings)
    }

    fn toolbar_action(&mut self, ui: &Ui, action: Option<CapAction>) {
        match action {
            Some(item @ (CapAction::Profile | CapAction::Finance | CapAction::Connections)) => {
                pages::dashboard::toolbar(ui.ctx(), matches!(item, CapAction::Finance), matches!(item, CapAction::Connections));
            }
            Some(CapAction::MarketDb) => {
                self.page = Page::Market;
                self.market_ui.tab = pages::market::Tab::Database;
            }
            Some(CapAction::Accounts) => self.page = Page::Accounts,
            Some(CapAction::TogglePause) => {
                // Nothing paused: pause them all. Anything paused: resume them all.
                self.sync.toggle_pause(&mut self.settings.accounts);
                self.settings_dirty = Some(Instant::now());
            }
            None => {}
        }
    }

    fn accent_controls(&mut self, ui: &mut Ui) {
        use crate::theme::Accent;
        let selected = self.appearance.accent;
        let glyph = |accent: Accent| {
            RichText::new(if selected == accent { icon::RADIO_BUTTON } else { icon::CIRCLE })
                .size(16.0).color(accent.colors(ui.ctx().theme()).0)
        };
        let entries: Vec<_> = [Accent::Gold, Accent::Violet, Accent::Orange].into_iter()
            .map(|accent| (accent, glyph(accent))).collect();
        for (accent, symbol) in entries {
            let title = Accent::OPTIONS.iter().find(|(option, _)| *option == accent).map_or("Accent", |(_, name)| name);
            if ui.add(egui::Button::new(symbol).frame(false).min_size(Vec2::new(21.0, 24.0)))
                .on_hover_text(title).clicked()
            {
                self.appearance.accent = accent;
            }
        }
        // Keep the hit target stable even when a non-shortcut accent is active.
        let name = Accent::OPTIONS.iter().find(|(a, _)| *a == selected).map_or("Accent", |(_, name)| *name);
        let trigger = ui.add(egui::Button::new(RichText::new("Accent").size(12.0).color(selected.colors(ui.ctx().theme()).0))
            .frame(false).min_size(Vec2::new(50., 24.))).on_hover_text(format!("Accent · {name}"));
        trigger.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), format!("Accent · {name}")));
        egui::Popup::menu(&trigger).frame(widgets::popover_frame(ui.style())).show(|ui| {
            for (accent, label) in Accent::OPTIONS {
                if ui.selectable_label(selected == accent, label).clicked() {
                    self.appearance.accent = accent;
                    ui.close();
                }
            }
        });
    }

    /// Writes settings.json, unless it couldn't be read at start (then the file stays as the commander left it).
    fn save_settings(&mut self) {
        if self.settings_read_only {
            return;
        }
        match self.settings.save(&self.data_dir) {
            Ok(()) => {
                self.settings_dirty = None;
                self.settings_save_failed = false;
            }
            Err(error) => {
                self.settings_dirty.get_or_insert_with(Instant::now);
                if !self.settings_save_failed {
                    tracing::warn!(kind = ?error.kind(), "settings.json not saved");
                }
                self.settings_save_failed = true;
            }
        }
    }

    /// The notices, above every page until closed.
    fn notices(&mut self, ui: &mut Ui) {
        if self.settings_save_failed {
            ui.colored_label(pal::warn(), "Praetorium couldn't save settings. Changes are still in memory. Check that the profile is writable and retry before closing.");
            if widgets::button(ui, "Retry saving settings").clicked() {
                self.save_settings();
            }
        }
        if let Some(found) = self.dimmer_check.as_mut().and_then(crate::jobs::Job::poll_outcome) {
            self.dimmer_check = None;
            match found {
                Ok(true) => self.notices.push(crate::notices::old_dimmer()),
                Ok(false) => {}
                Err(e) => tracing::warn!("Could not check for the old dimmer: {e}"),
            }
        }
        if crate::notices::show(ui, &mut self.notices, &self.data_dir) == Some(crate::notices::Action::CockpitLights) {
            self.hud.show_cockpit();
            self.page = Page::Hud;
        }
    }

    fn content(&mut self, ui: &mut Ui) {
        if self.settings_save_failed || self.dimmer_check.is_some() || !self.notices.is_empty() {
            egui::ScrollArea::vertical().id_salt("application-notices")
                .max_height(ui.available_height() * 0.4).min_scrolled_height(0.0)
                .show(ui, |ui| self.notices(ui));
        }
        self.update.banner(ui, &self.settings.updates);
        let status = self.core.status.read().clone();
        if self.page == Page::Settings {
            self.settings_or_journal_setup(ui, &status, None);
            return;
        }
        if self.page == Page::Accounts {
            self.accounts_page(ui, &status.phase);
            return;
        }
        if crate::launch::isolated() && (!matches!(status.phase, Phase::Live) || self.core.model.read().active().is_none()) {
            widgets::footnote(ui, "Isolated test mode · services and protected actions disabled.");
        }
        match &status.phase {
            Phase::Loading { done, total } => {
                ui.add_space(80.0);
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new("Reading your journals…").font(display(22.0)));
                    ui.add_space(8.0);
                    ui.scope(|ui| {
                        ui.set_max_width(400.0);
                        widgets::bar(ui, *done as f32 / (*total).max(1) as f32, pal::accent(), 10.0, None);
                    });
                    ui.label(RichText::new(format!("{done} / {total} files")).color(pal::dim()));
                });
                return;
            }
            Phase::Error(e) => {
                let hint = format!("{e} If the game runs on another computer, share its journal folder and pick it here.");
                self.settings_or_journal_setup(ui, &status, Some((icon::WARNING, "Journal problem", &hint)));
                return;
            }
            Phase::Starting => {
                ui.vertical_centered(|ui| {
                    ui.spinner();
                    ui.label("Starting journal reader…");
                });
                return;
            }
            Phase::Live => {}
        }
        let model = self.core.model.clone();
        let model = model.read();
        // A journal switch after logic() needs a fresh objective, itinerary and Ask binding.
        // Never render or checkpoint the previous commander's controls under the new identity.
        if self.navigation_scope.is_some_and(|scope| scope != (model.source_generation(), model.active_generation())) {
            ui.ctx().request_repaint();
            ui.spinner();
            return;
        }
        let Some(gs) = model.active() else {
            let session_started = !model.journal_session_start().is_zero();
            drop(model);
            let indexed = !self.core.index.read().is_empty();
            if self.page == Page::Logbook && indexed {
                self.workspace_heading(ui, "Logbook", "No current commander");
                pages::logbook::show_without_commander(ui, &mut self.log, &self.core.index);
                return;
            }
            let (title, hint) = if session_started && indexed {
                ("Waiting for commander identity", "The latest journal has no active commander yet. Praetorium will update when the game records one. You can review earlier events in Logbook.")
            } else {
                ("No commander found", "Praetorium watches for a commander in your game journals. If the game runs on another computer, share its journal folder and pick it here.")
            };
            self.settings_or_journal_setup(ui, &status, Some((icon::USER, title, hint)));
            return;
        };
        #[cfg(debug_assertions)]
        if crate::launch::isolated() && self.overrides.journal_dir.is_some() {
            pages::dashboard::ObjectiveReview::sync(&mut self.objective_review, ui.ctx(),
                self.overrides.tab.as_deref(), &model, self.shot.is_some());
        }
        let (title, mut subtitle) = page_heading(self.page, gs);
        if self.page == Page::Objectives
            && let Some(memory) = self.objectives.memory(&model)
            && let Some(objective) = self.objective_ui.conversation_objective(memory)
        {
            let scope = if memory.active == Some(objective.id) { "Active objective" } else { "Selected objective" };
            subtitle = format!("{scope} / {}", objective.draft.title);
        }
        #[cfg(debug_assertions)]
        if self.page == Page::Objectives && self.objective_review.is_some() {
            subtitle = "Isolated objective review · read-only".into();
        }
        self.workspace_heading(ui, &title, &subtitle);
        self.sync_navigation_scope(&model);
        let live = self.live_run() && game_live(true, status.last_live, Some(gs));
        // Whose unsold exobiology list a Clear on the Exobiology page clears, as the model keys its commanders.
        let cmdr_key = model.active.clone();
        let mut clear_exobio = None;
        let scroll = !matches!(self.page, Page::Dashboard | Page::Objectives | Page::Ask | Page::Exploration | Page::Logbook | Page::GalaxyMap | Page::Fleet | Page::Navigation | Page::Bindings | Page::Market);
        #[cfg(debug_assertions)]
        if crate::launch::isolated() && gs.cmdr.fid == "F2002A"
            && gs.cmdr.name == "Mara Voss (Fixture)"
            && let Some(n) = std::env::var("PRAETORIUM_ASK_FIXTURE").ok().and_then(|v| v.parse::<u8>().ok())
        {
            let id = egui::Id::new("ask-review-initialized");
            if !ui.data(|d| d.get_temp::<bool>(id).unwrap_or_default()) {
                ui.data_mut(|d| d.insert_temp(id, true));
                if n == 14 { self.ask_ui.preview_context(); }
                pages::dashboard::ask_review(ui, n, &mut self.board, &mut self.ask_ui.input, &mut self.assistant);
            }
        }
        let page = self.page;
        let entered = ui.ctx().data_mut(|data| {
            let key=egui::Id::new("last-workspace-scroll");
            let prior=data.get_temp::<u8>(key);
            data.insert_temp(key,page as u8);
            prior!=Some(page as u8)
        });
        let high_value = self.settings.high_value_threshold;
        let mut settings_changed = false;
        let mut map_action = None;
        let mut follow = None;
        // A "where to get it" panel (Engineering, Missions) opens the Market page on its answer.
        let mut market_goto = None;
        // The Fleet carrier page asks Navigation for a route to the carrier, or its planner.
        let mut carrier_action = None;
        let mut ask_submission = None;
        let route = if page == Page::GalaxyMap { pages::navigation::active_route(gs, self.nav.planned.as_ref()) } else { Vec::new() };
        let station_brief = if matches!(page, Page::Dashboard | Page::Navigation | Page::Objectives | Page::Market) {
            let active = self.objectives.memory(&model).and_then(|m| m.current_mission(m.active?));
            self.station_lookup.read(ui.ctx(), self.market.db.as_ref(),
                (model.source_generation(), model.active_generation()), gs, active.as_ref(), live)
        } else { None };
        if page != Page::Dashboard && let Some(stop) = &station_brief
            && stop.show(ui, self.market.db.is_some())
        {
            self.market_ui.inspect_stop(stop.market);
            self.page = Page::Market;
        }
        let pending_review = self.objectives.memory(&model).and_then(|m|m.pending_plan.as_ref())
            .is_some_and(|plan|plan.native || conversation_memory_enabled(&self.settings.ai,&self.objectives,&model));
        if matches!(page, Page::Objectives | Page::Navigation) && pending_review
            && ui.button("Review pending proposal in Ask").clicked() {
            self.page = Page::Ask;
        }
        if matches!(page, Page::Navigation | Page::Exploration | Page::Exobiology | Page::Mining | Page::Market) {
            if let Some(memory) = self.objectives.memory(&model)
                && let Some(id) = memory.active
            {
                if let Some(view) = memory.current_mission(id) {
                    if page == Page::Navigation {
                        if let Some(link) = pages::navigation::mission_strip(ui, &view, &self.nav, gs.route_remaining().last().map(|h| h.star_system.as_str())) {
                            match link {
                                pages::navigation::MissionLink::Prepare(leg) => {
                                    prepare_leg(&mut self.nav, self.objectives.local_memory(&model), &leg, &mut self.notices);
                                }
                                pages::navigation::MissionLink::Evidence => {
                                    if !self.objective_ui.review_evidence(id) {
                                        self.notices.push(objective_draft_notice());
                                    }
                                    self.page = Page::Objectives;
                                }
                            }
                        }
                    } else {
                        ui.horizontal_wrapped(|ui| {
                            ui.strong(format!("Accepted mission / {}", view.status));
                            if let Some(action) = view.action {
                                ui.label(action);
                            }
                        });
                    }
                } else {
                    if page == Page::Navigation
                        && let Some(view) = memory.mission_view(id).filter(|v| v.historical)
                    {
                        ui.horizontal_wrapped(|ui| {
                            ui.strong(format!("Mission history / {}", view.status));
                            ui.label(view.journal_summary());
                            if ui.button("Review evidence").clicked() {
                                if !self.objective_ui.review_evidence(id) {
                                    self.notices.push(objective_draft_notice());
                                }
                                self.page = Page::Objectives;
                            }
                        });
                    }
                    if let Some(sale) = memory.pending_sale(id) {
                        ui.label(sale);
                    } else if let Some(plan) =
                        self.objectives.plan_input(&model, live).and_then(|p| {
                            p.with_searches(&self.exo.search_evidence)
                                .recommendation(id)
                        })
                        && let Some(g) = pages::objectives::ObjectiveUi::proposal_guidance(&plan)
                    {
                        ui.label(format!(
                            "Proposed · {} · {} · Review in Objectives",
                            g.target, g.action
                        ));
                    }
                }
            }
        }
        // Retain only the reviewed station snapshot, scoped to the current model and visit.
        type OutletReview = (u8, u64, String, bool);
        let outlet_key = egui::Id::new(("dashboard-outlet", model.source_generation(), model.active_generation(),
            &gs.cmdr.fid, &gs.cmdr.name, gs.session.start));
        if let Some((target, market, text, dual)) = ui.ctx().data(|d| d.get_temp::<OutletReview>(outlet_key)) {
            let mut close = target != page as u8;
            if !close {
                ui.horizontal_wrapped(|ui| {
                    ui.strong(format!("Dashboard snapshot · station #{market}"));
                    if dual && ui.button(if page == Page::Exobiology { "Cartography holdings" } else { "Biology holdings" }).clicked() {
                        self.page = if page == Page::Exobiology {
                            self.explo.inspect_sales(None);
                            Page::Exploration
                        } else {
                            self.exo.inspect_sales(None);
                            Page::Exobiology
                        };
                        ui.ctx().data_mut(|d| d.insert_temp(outlet_key, (self.page as u8, market, text.clone(), dual)));
                    }
                    if ui.button("Station market").clicked() {
                        self.market_ui.inspect_stop(market);
                        self.page = Page::Market;
                    }
                    close = ui.button("Dismiss").clicked();
                });
                ui.label(&text);
                ui.separator();
            }
            if close { ui.ctx().data_mut(|d| d.remove::<OutletReview>(outlet_key)); }
        }
        let reveal = self.reveal_workspace.take() == Some(page);
        let body = |ui: &mut Ui| match page {
            Page::Dashboard => {
                let memory = self.objectives.memory(&model);
                let active = memory.and_then(|memory| memory.objectives.iter().find(|objective| Some(objective.id) == memory.active));
                use pages::dashboard::{Access, Context};
                let access = if !self.objectives.is_bound(&model) { Access::Unbound }
                    else if self.objectives.issue().is_some() { Access::Unavailable }
                    else if self.objectives.busy() || memory.is_none() { Access::Loading }
                    else if self.objectives.read_only_notice().is_some() { Access::ReadOnly }
                    else { Access::Editable };
                let shared = active.and_then(|o| {
                    if memory?.has_current_mission(o.id) { return None; }
                    self.objectives.plan_input(&model,live)?.with_searches(&self.exo.search_evidence).recommendation(o.id)
                });
                let proposal = shared.as_ref();
                let mut guidance = shared.as_deref().and_then(pages::objectives::ObjectiveUi::proposal_guidance);
                if let (Some(g), Some(goal)) = (&mut guidance, active)
                    && let Some(change) = self.objectives.plan_input(&model, live)
                        .and_then(|p| p.with_searches(&self.exo.search_evidence).proposal_change(goal.id))
                {
                    g.reason = format!("{change} {}", g.reason);
                }
                // Read under the same model guard as the rest of this frame.
                let source = self.core.status.read().cockpit.view(
                    &model,
                    live,
                    self.game_process.running(),
                    nexus_journal::Timestamp::now(),
                );
                crate::cockpit_trace::display(&source);
                let context = Context { access, guidance, source };
                #[cfg(debug_assertions)]
                let context = if self.shot.is_some() && crate::launch::isolated() {
                    pages::dashboard::preview_panel(ui.ctx(), self.overrides.tab.as_deref());
                    if self.overrides.tab.as_deref() == Some("dashboard-r12-combat") {
                        self.board.preview_thread();
                        if self.ask_ui.input.is_empty() {
                            self.ask_ui.input = "Which warnings are current?\nWhat did the cockpit report?\nKeep retained data separate.".into();
                        }
                    }
                    pages::dashboard::preview(context, self.overrides.tab.as_deref().map(|v| if v == "dashboard-r12-combat" { "dashboard-r4-warning" } else { v }), &mut self.ask_ui.input)
                } else { context };
                #[cfg(debug_assertions)]
                let (memory, proposal, context) = if let Some(review) = &self.objective_review {
                    let guidance = review.plan.as_deref().and_then(pages::objectives::ObjectiveUi::proposal_guidance);
                    (Some(&review.memory), review.plan.as_ref(), Context { access: review.access(), guidance, ..context })
                } else { (memory, proposal, context) };
                #[cfg(debug_assertions)]
                if crate::launch::isolated() && self.shot.is_none() && access == Access::Editable
                    && self.overrides.tab.as_deref() == Some("dashboard-r12-objective-none")
                    && memory.is_some_and(|m| m.objectives.is_empty()) {
                    ui.data_mut(|d| {
                        let key = egui::Id::new("objective-empty-ready");
                        if d.get_temp::<bool>(key).is_none() {
                            d.insert_temp(key, true);
                            d.insert_temp(egui::Id::new("objective-review-ready"), true);
                        }
                    });
                }
                let previous = self.settings.dashboard.clone();
                self.board.pending_review = pending_review;
                self.board.sidebar_collapsed = self.appearance.collapsed;
                let mut connections = self.service_records(&model, live, &status, self.shell_colors(ui.ctx()));
                connections.station = station_brief.clone();
                let destination = pages::dashboard::render(
                    ui,
                    pages::dashboard::DashboardData {
                        gs, hidden_depots: &self.settings.colonisation.hidden, memory, live,
                        media: &self.game_media, planned: self.nav.planned.as_ref(),
                    },
                    &mut self.ask_ui.input, context, &mut self.board, &mut self.settings.dashboard,
                    &mut self.assistant, proposal, connections,
                );
                if std::mem::take(&mut self.board.reset_navigation_groups) {
                    self.closed_nav_groups.clear();
                } else if previous.favorites != self.settings.dashboard.favorites
                    || previous.about_pinned != self.settings.dashboard.about_pinned
                {
                    self.closed_nav_groups.remove(shell::PINNED);
                }
                if previous != self.settings.dashboard { self.settings_dirty = Some(Instant::now()); }
                self.appearance.collapsed = self.board.sidebar_collapsed.take();
                if let Some(destination) = destination {
                    match destination {
                        pages::dashboard::Action::Create | pages::dashboard::Action::Open(Page::Objectives) => {
                            self.objective_ui.dashboard_entry(matches!(destination, pages::dashboard::Action::Create) && access == Access::Editable);
                            self.page = Page::Objectives;
                        }
                        pages::dashboard::Action::CombatClaims(bond) => self.inspect_claims(bond),
                        pages::dashboard::Action::Receipt(page, at, amount) => {
                            match page {
                                Page::Exploration => self.explo.inspect_sales(Some((at, amount))),
                                Page::Exobiology => self.exo.inspect_sales(Some((at, amount))),
                                _ => {}
                            }
                            self.reveal_workspace = Some(page);
                            self.page = page;
                        }
                        pages::dashboard::Action::Outlet(page, market, text, dual) => {
                            ui.ctx().data_mut(|d| d.insert_temp(outlet_key, (page as u8, market, text, dual)));
                            match page {
                                Page::Exploration => self.explo.inspect_sales(None),
                                Page::Exobiology => self.exo.inspect_sales(None),
                                Page::Fleet => self.fleet.inspect_active(),
                                _ => {}
                            }
                            self.reveal_workspace = Some(page);
                            self.page = page;
                        }
                        pages::dashboard::Action::Holdings(page) => self.inspect_holdings(page),
                        pages::dashboard::Action::Open(Page::Fleet) => self.inspect_holdings(Page::Fleet),
                        pages::dashboard::Action::Open(Page::Logbook) => {
                            self.log.inspect_history(false);
                            self.page = Page::Logbook;
                        }
                        pages::dashboard::Action::SurveyBody(address, id) => {
                            self.explo.inspect_body(address, id);
                            self.page = Page::Exploration;
                        }
                        pages::dashboard::Action::SampleRecord(address, id, sample) => {
                            self.exo.inspect_sample(gs, address, id, sample);
                            self.page = Page::Exobiology;
                        }
                        pages::dashboard::Action::SampleBody(address, id) => {
                            self.exo.inspect_body(gs, address, id);
                            self.page = Page::Exobiology;
                        }
                        pages::dashboard::Action::Resource(symbol) => {
                            self.mining_ui.inspect_resource(symbol);
                            self.page = Page::Mining;
                        }
                        pages::dashboard::Action::ReviewDestination(system) => {
                            self.nav.prepare_destination(&system);
                            self.page = Page::Navigation;
                        }
                        pages::dashboard::Action::ReviewRing(address, system, ring, commodity) => {
                            self.mining_ui.inspect_ring(gs, address, system, ring, commodity);
                            self.page = Page::Mining;
                        }
                        pages::dashboard::Action::MarketGood(market, good) => {
                            self.market_ui.inspect_good(market, good);
                            self.page = Page::Market;
                        }
                        pages::dashboard::Action::InspectNavigation(target) => {
                            self.nav.reveal = Some(target);
                            self.page = Page::Navigation;
                        }
                        pages::dashboard::Action::Open(Page::Navigation) => {
                            self.nav.reveal = Some(pages::navigation::Reveal::Itinerary);
                            self.page = Page::Navigation;
                        }
                        pages::dashboard::Action::MissionEvidence => {
                            if let Some(id) = memory.and_then(|m| m.active)
                                && !self.objective_ui.review_evidence(id)
                            {
                                self.notices.push(objective_draft_notice());
                            }
                            self.page = Page::Objectives;
                        }
                        pages::dashboard::Action::LegalRecords => {
                            self.log.inspect_legal();
                            self.page = Page::Logbook;
                        }
                        pages::dashboard::Action::InspectStop => {
                            if let Some(stop) = station_brief {
                                self.market_ui.inspect_stop(stop.market);
                                self.page = Page::Market;
                            }
                        }
                        pages::dashboard::Action::PrepareLeg(leg) => {
                            if prepare_leg(&mut self.nav, self.objectives.local_memory(&model), &leg, &mut self.notices) {
                                self.page = Page::Navigation;
                            }
                        }
                        pages::dashboard::Action::Open(destination) => self.page = destination,
                        pages::dashboard::Action::Ask(question) => {
                            use crate::assistant::mission::Target;
                            let discussing_pending =
                                pending_review && self.assistant.discusses_plan(&question);
                            let target = active
                                .filter(|_| !self.board.general && !discussing_pending)
                                .map_or(Target::Ask, |objective| {
                                    Target::Objectives(Some(objective.id))
                                });
                            ask_submission = Some((question, false, target));
                        }
                        pages::dashboard::Action::JournalSettings => {
                            self.settings_ui.show_journal(ui.ctx());
                            self.page = Page::Settings;
                        }
                        pages::dashboard::Action::VoiceSettings => {
                            self.settings_ui.show_voice(ui.ctx());
                            self.page = Page::Settings;
                        }
                        pages::dashboard::Action::Voice | pages::dashboard::Action::Context => {}
                        pages::dashboard::Action::Preview(id, choice) => {
                            if self.objective_ui.has_draft() {
                                self.notices.push(crate::notices::Notice {
                                    title: "Objectives draft preserved", text: "Finish or discard the existing draft in Objectives before reviewing another candidate.".into(),
                                    closable: true, action: None,
                                });
                            } else if let Some(input) = self.objectives.plan_input(&model, live).map(|p| p.with_searches(&self.exo.search_evidence))
                                && let Some(current) = input.recommendation(id)
                                && input.is_current(&current) && input.mission_choices(&current).contains(&choice)
                                && memory.is_some_and(|m| m.active == Some(id) && m.mission_available() && !m.has_current_mission(id))
                            {
                                self.objective_ui.preview_candidate(id, choice);
                                self.page = Page::Objectives;
                            } else {
                                self.notices.push(crate::notices::Notice {
                                    title: "Mission preview unavailable", text: "The selected evidence changed. Review current alternatives again.".into(),
                                    closable: true, action: None,
                                });
                            }
                        }
                        pages::dashboard::Action::Review(id) => {
                            if memory.is_some_and(|m| m.objective(id).is_some()) {
                                if self.objective_ui.has_draft() {
                                    self.notices.push(objective_draft_notice());
                                } else {
                                    self.objective_ui.select_for_review(id);
                                }
                                self.page = Page::Objectives;
                            }
                        }
                        pages::dashboard::Action::OpenConversation => {
                            if self.objective_ui.has_draft() {
                                self.notices.push(objective_draft_notice());
                            } else {
                                self.objective_ui.show_active_conversation();
                            }
                            self.page = Page::Objectives;
                        }
                    }
                }
            }
            Page::Objectives => {
                #[cfg(debug_assertions)]
                if let Some(review) = &self.objective_review {
                    egui::ScrollArea::vertical().id_salt("objective-review").show(ui, |ui| {
                        if ui.button("Back to Dashboard").clicked() { self.page = Page::Dashboard; }
                        pages::objectives::show_review(ui, &mut self.objective_ui, &review.memory, &model);
                    });
                    return;
                }
                let memory = self.objectives.memory(&model);
                let objective = memory.and_then(|memory| self.objective_ui.conversation_objective(memory));
                let objective_id = objective.map(|objective| objective.id);
                if let Some(memory) = memory
                    && let Some(id) = memory
                        .active
                        .filter(|id| objective.is_some_and(|o| o.id == *id))
                    && let Some(leg) = memory.current_mission(id).and_then(|v| v.leg)
                    && ui
                        .button(format!("Prepare Navigation / {}", leg.system))
                        .clicked()
                    && prepare_leg(&mut self.nav, self.objectives.local_memory(&model), &leg, &mut self.notices)
                {
                    self.page = Page::Navigation;
                }
                let inspector = widgets::inspector_limit(ui.available_width(), 580.0, 420.0, 600.0);
                let narrow = inspector.is_none();
                if narrow {
                    ui.horizontal_wrapped(|ui| {
                        ui.selectable_value(&mut self.objective_ui.narrow_conversation, false, "Mission");
                        ui.selectable_value(&mut self.objective_ui.narrow_conversation, true, "Conversation");
                        if let Some(objective) = objective {
                            widgets::footnote(ui, &objective.draft.title);
                        }
                    });
                } else {
                    let action = if !self.objective_ui.conversation_hidden { "Hide conversation" } else { "Show conversation" };
                    if widgets::button(ui, action).clicked() {
                        self.objective_ui.conversation_hidden = !self.objective_ui.conversation_hidden;
                    }
                }
                if if narrow { self.objective_ui.narrow_conversation } else { !self.objective_ui.conversation_hidden } {
                    let conversation = |ui: &mut Ui| {
                        ui.scope_builder(egui::UiBuilder::new().id(egui::Id::new("objectives-conversation")), |ui| {
                            ui.set_height(ui.available_height());
                            ui.label(RichText::new("Conversation").font(display(19.0)));
                            ui.add_space(3.0);
                            if let (Some(objective), Some(memory)) = (objective, memory) {
                                let scope = if memory.active == Some(objective.id) { "Active objective" } else { "Selected inactive objective" };
                                widgets::footnote(ui, &format!("{scope} · {}", objective.draft.title));
                                if let Some(mission) = memory.mission_heading(objective.id) {
                                    widgets::footnote(ui, &mission);
                                }
                            } else {
                                widgets::footnote(ui, "No objective selected");
                            }
                            ui.add_space(6.0);
                            ui.separator();
                            let context = objective.map_or("No objective selected", |objective| objective.draft.title.as_str());
                            if let pages::ask::AskAction::Ask { question, allow_expanded } =
                                pages::ask::mission_chat(ui, &mut self.assistant, &mut self.ask_ui, &self.settings.ai, context, &self.game_media)
                            {
                                ask_submission = Some((question, allow_expanded, crate::assistant::mission::Target::Objectives(objective_id)));
                            }
                        });
                    };
                    if narrow {
                        widgets::card_frame().show(ui, conversation);
                        return;
                    }
                    let max_width = inspector.unwrap_or(420.0);
                    let min_width = 420.0;
                    egui::Panel::right("objectives-conversation-right").resizable(true)
                        .default_size(520.0_f32.clamp(min_width, max_width))
                        .min_size(min_width).max_size(max_width)
                        .frame(widgets::card_frame().outer_margin(Margin { left: 18, right: 0, top: 0, bottom: 0 }))
                        .show(ui, conversation);
                }
                let mut mission_scroll = egui::ScrollArea::vertical().id_salt(("page", page as u8))
                    .auto_shrink([false, false]);
                if std::mem::take(&mut self.objective_ui.reset_scroll) {
                    mission_scroll = mission_scroll.vertical_scroll_offset(0.);
                }
                if self.shot.is_some() && self.overrides.tab.as_deref() == Some("r3-rewards") {
                    mission_scroll = mission_scroll.vertical_scroll_offset(440.0);
                }
                let action = mission_scroll.show(ui, |ui| {
                        pages::objectives::show(ui, &mut self.objective_ui, &self.objectives, &model, live,
                            &self.exo.search_evidence, self.assistant.executive.planning_message())
                    }).inner;
                if std::mem::take(&mut self.objective_ui.open_tracked) {
                    self.page = Page::Missions;
                }
                match action {
                    Some(pages::objectives::Action::Write(command)) => {
                        if self.objectives.submit(command, &self.core.model, &model) {
                            self.assistant.retire_objective_context();
                        } else {
                            self.objective_ui.submission_failed();
                        }
                    }
                    Some(pages::objectives::Action::Reload) => self.objectives.reload(&self.core.model),
                    None => {}
                }
            }
            Page::Exploration => follow = pages::exploration::show(ui, gs, &mut self.explo, high_value, &self.spansh, self.rt.handle()),
            Page::Exobiology => match pages::exobio::show(ui, gs, &mut self.exo, &self.spansh, self.rt.handle(), self.market.db.as_ref()) {
                Some(pages::exobio::ExoAction::PlotTo(s)) => map_action = Some(pages::galaxy_map::MapAction::PlotTo(s)),
                Some(pages::exobio::ExoAction::Follow(r)) => follow = Some(r),
                Some(pages::exobio::ExoAction::ClearUnsold(upto)) => {
                    clear_exobio = Some((upto, model.source_generation(), model.active_generation(), pages::exobio::clear_identity(&gs.exobio)));
                }
                None => {}
            },
            Page::GalaxyMap => map_action = pages::galaxy_map::show(ui, gs, &mut self.map, &route),
            Page::Mining => {
                // Where to mine plans towards the end of the active route when no destination is typed.
                let route_end = match &self.nav.planned {
                    Some(p) if !p.complete() => p.remaining().last().map(|w| w.system.clone()),
                    _ => gs.route_remaining().last().map(|h| h.star_system.clone()),
                };
                let (changed, action, route) = pages::mining::show(ui, gs, &mut self.settings.mining, &mut self.mining_ui, &self.spansh, self.rt.handle(), route_end.as_deref());
                settings_changed |= changed;
                if action.is_some() {
                    map_action = action;
                }
                if route.is_some() {
                    follow = route;
                }
            }
            Page::Colonisation => settings_changed |= pages::colonisation::show(ui, gs, &self.market, &mut self.colo, &mut self.settings.colonisation),
            Page::Ask => {
                let navigation = crate::assistant::RouteContext::capture(&model, self.nav.route_revision);
                let now = Instant::now();
                let memory_enabled = conversation_memory_enabled(&self.settings.ai, &self.objectives, &model);
                if self.assistant.pending_trip() && self.assistant.alternative.is_none() {
                    let snapshot = self.objectives.local_snapshot(&model).filter(|(m,_)|
                        self.objectives.can_approve_trip() && m.pending_plan == self.assistant.objective_offer);
                    let decision = egui::CollapsingHeader::new("Pending mission / Review trip")
                        .id_salt(("trip", model.source_generation(), model.active_generation()))
                        .show(ui, |ui| {
                        self.assistant.trip_controls(ui, &model, live, snapshot, &mut self.ask_ui.input)
                    }).body_returned.flatten();
                    if let Some(command) = decision && snapshot.is_some() {
                        let accept = matches!(command, crate::objectives::Command::ApproveIncomeTrip {..});
                        if self.objectives.submit(command, &self.core.model, &model) && accept {
                            self.assistant.trip_submitted();
                            self.page = Page::Objectives;
                        }
                    }
                } else if let Some(plan) = self.assistant.objective_offer.as_ref()
                    && (plan.native || memory_enabled)
                {
                    let ready = self.objectives.read_only_notice().is_none()
                        && self.objectives.local_memory(&model).is_some_and(|m|m.pending_plan.as_ref()==Some(plan));
                    let alternative = self.assistant.alternative.as_deref().filter(|p|p.native || memory_enabled);
                    let action = pages::objectives::pending_review(ui, plan, alternative, ready, &model);
                    use pages::objectives::PlanAction;
                    use crate::objectives::Command;
                    match action {
                        Some(PlanAction::Fleet) => {
                            if let Some(order) = &plan.offer.draft.fitting {
                                self.fleet.review_order(order,gs);
                                self.page = Page::Fleet;
                            }
                        }
                        Some(PlanAction::Modify) => {
                            if self.ask_ui.input.is_empty() {
                                self.ask_ui.input = format!("Suggest changes to this proposal ({}) ", plan.offer.draft.title);
                            }
                        }
                        Some(PlanAction::Replace) => {
                            if let Some(next) = alternative {
                                self.objectives.submit(Command::StagePlan(Box::new(next.clone())), &self.core.model, &model);
                            }
                        }
                        Some(PlanAction::Keep) => self.assistant.alternative = None,
                        Some(PlanAction::Decide(accept)) => {
                            let native = plan.native;
                            let command = Command::ResolvePlan { expected: plan.clone(), accept };
                            if self.objectives.submit(command, &self.core.model, &model) {
                                // Keep the review until the worker commits the decision.
                                self.assistant.retire_objective_context();
                                if !native { self.objective_ui.proposal_submitted(accept); }
                                if accept || !native { self.page = Page::Objectives; }
                            } else {
                                self.objective_ui.submission_failed();
                            }
                        }
                        None => {}
                    }
                }
                if let Some(route) = self.assistant.route_proposal(navigation.as_ref(), now) {
                    if let Some(accept) = pages::ask::confirm_route(ui, route)
                        && let Some(route) = self.assistant.decide_route(accept, navigation.as_ref(), Instant::now())
                    {
                        self.nav.retire_pending_plot();
                        follow = Some(route);
                    }
                    ui.ctx().request_repaint_after(Duration::from_secs(1));
                }
                let objective = self.objectives.memory(&model)
                    .and_then(|m| m.active.and_then(|id| m.objective(id)))
                    .map(|o| (o.id, o.draft.title.as_str()));
                if self.ask_ui.context_open {
                    let source = status.cockpit.view(&model, live, self.game_process.running(), nexus_journal::Timestamp::now());
                    let links = self.service_records(&model, live, &status, self.shell_colors(ui.ctx()));
                    self.ask_ui.dashboard_records = Some(self.board.ask_records(
                        gs, &source, live, &links, self.objectives.memory(&model),
                    ));
                }
                self.ask_ui.spoken_alerts = self.settings.tts_enabled;
                match pages::ask::show(ui, &mut self.assistant, &mut self.ask_ui, &mut self.settings.ai,
                    &self.game_media, gs, objective, self.nav.planned.as_ref()) {
                    pages::ask::AskAction::Ask { question, allow_expanded } => {
                        ask_submission = Some((question, allow_expanded, crate::assistant::mission::Target::Ask));
                    }
                    pages::ask::AskAction::Presentation(crate::presentation::Action::OpenObjective(id)) => {
                        if self.objective_ui.has_draft() {
                            self.notices.push(crate::notices::Notice {
                                title: "Objectives draft preserved",
                                text: "Finish or discard the existing draft in Objectives before switching.".into(),
                                closable: true, action: None,
                            });
                        } else if self
                            .objectives
                            .memory(&model)
                            .is_some_and(|memory| memory.objective(id).is_some())
                        {
                            self.objective_ui.select_for_review(id);
                            self.page = Page::Objectives;
                        }
                    }
                    pages::ask::AskAction::SettingsChanged => {
                        if self.assistant.sync_scope(&self.settings.ai, &model) {
                            self.ask_ui.retire_draft(ui.ctx());
                            self.board = Default::default();
                        }
                        settings_changed = true;
                    }
                    pages::ask::AskAction::VoiceSettings => {
                        self.settings_ui.show_voice(ui.ctx());
                        self.page = Page::Settings;
                    }
                    pages::ask::AskAction::Dashboard => self.page = Page::Dashboard,
                    pages::ask::AskAction::SetupDone => self.save_settings(),
                    pages::ask::AskAction::None => {}
                }
            }
            Page::Carrier => {
                let (changed, action) = pages::carrier::show(ui, gs, &mut self.settings.carrier);
                settings_changed |= changed;
                carrier_action = action;
            }
            Page::Engineering => {
                let sources = pages::where_to_get::Sources { db: self.market.db.as_ref(), spansh: &self.spansh, rt: self.rt.handle() };
                let mut refit_goto=None;
                if let Some((memory,_))=self.objectives.local_snapshot(&model)
                    && let Some(order)=memory.active.and_then(|id|memory.objective(id)).and_then(|obj|obj.draft.fitting.as_ref())
                    && order.journey.is_some(){
                    ui.collapsing("Active refit",|ui|{
                        egui::ScrollArea::vertical().max_height(165.).show(ui,|ui|{
                            if let Some(text)=order.itinerary(gs){ui.label(text);}
                            for (symbol,n) in order.shortages(gs) {
                                ui.push_id(("refit",&symbol),|ui|{
                                    ui.horizontal_wrapped(|ui|{
                                        ui.label(format!("{} × {n}",nexus_data::materials::display_name(&symbol)));
                                        self.eng.get_list.button(ui,&symbol);
                                    });
                                    if self.eng.get_list.is_open(&symbol){
                                        refit_goto=self.eng.get_list.panel(ui,gs,&sources,&symbol);
                                    }
                                });
                            }
                            if ui.button("Review equipment and routes").clicked(){
                                self.fleet.review_order(order,gs);
                                self.page=Page::Fleet;
                            }
                        });
                    });
                }
                let (changed, goto) = pages::engineering::show(ui, gs, &mut self.eng, &mut self.settings.wishlist, &mut self.settings.engineering, &sources);
                settings_changed |= changed;
                market_goto = refit_goto.or(goto);
            }
            Page::Fleet => {
                if let Some((memory,_))=self.objectives.local_snapshot(&model)
                    && let Some(order)=memory.active.and_then(|id|memory.objective(id)).and_then(|obj|obj.draft.fitting.as_ref())
                    && ui.button("Review purchases for active fitting objective").clicked(){
                    self.fleet.review_order(order,gs);
                }
                self.fleet.update_traders(ui,gs,self.market.db.as_ref());
                if let Some(action) = pages::fleet::show(ui, gs, &mut self.fleet, &self.game_media, &self.spansh, self.rt.handle()) {
                    match action {
                        pages::fleet::FleetAction::PlotTo(s) => map_action = Some(pages::galaxy_map::MapAction::PlotTo(s)),
                        pages::fleet::FleetAction::Workshop(s, order) => {
                            self.nav.prepare_workshop(&s,order);
                            self.page = Page::Navigation;
                        }
                    }
                }
            }
            Page::Missions => {
                let sources = pages::where_to_get::Sources { db: self.market.db.as_ref(), spansh: &self.spansh, rt: self.rt.handle() };
                let (changed, goto) = pages::missions::show(ui, gs, &mut self.missions, &mut self.settings.missions, &sources);
                settings_changed |= changed;
                market_goto = goto;
            }
            Page::Combat => {
                let feed = self.market.eddn_reception(self.settings.accounts.eddn_listen, crate::launch::local_only());
                match pages::combat::show(ui, gs, self.market.db.as_ref(), feed, &mut self.combat) {
                    Some(pages::combat::CombatAction::PlotTo(s)) => map_action = Some(pages::galaxy_map::MapAction::PlotTo(s)),
                    Some(pages::combat::CombatAction::ReviewLoadout) => {
                        self.fleet.review_combat(gs);
                        self.page = Page::Fleet;
                    }
                    None => {}
                }
            }
            Page::Bgs => settings_changed |= pages::bgs::show(ui, gs, &mut self.settings.bgs),
            Page::Logbook => pages::logbook::show(ui, gs, &mut self.log, &self.core.index),
            Page::Statistics => pages::stats::show_scoped(ui, gs, (model.source_generation(), model.active_generation())),
            Page::Settings | Page::Accounts => {}
            Page::Navigation => {
                let source = status.cockpit.view(&model, live, self.game_process.running(), nexus_journal::Timestamp::now());
                self.nav.refill.overheating = pages::dashboard::navigation_heat(&source);
                self.nav.refill.sample = pages::dashboard::navigation_fuel(gs, &source, live);
                settings_changed |= pages::navigation::show(ui, gs, &mut self.nav, &mut self.settings.auto_copy_next_system, &mut self.settings.carrier, &self.spansh, self.market.db.as_ref(), self.rt.handle())
            }
            Page::Bindings | Page::Hud if crate::launch::isolated() || crate::launch::tracing_cockpit() => {
                widgets::footnote(ui, "Game files are unavailable during replay or diagnostics.");
            }
            Page::Hud if crate::launch::offline() => {
                pages::hud::offline_preview(ui, &mut self.hud);
            }
            Page::Bindings => settings_changed |= pages::bindings::show(ui, &mut self.binds, &self.data_dir, &mut self.settings.game_dir),
            Page::Hud => {
                let s = &mut self.settings;
                // Running unless surely stopped: a calibration of the cockpit lights finishes only once the game has closed,
                // never on a journal that's merely quiet (`GameState::game_stopped`).
                settings_changed |= pages::hud::show(ui, &mut self.hud, &mut s.hud_themes, &mut s.game_dir, !gs.game_stopped(), (&gs.cmdr.game_version, &gs.cmdr.game_build), self.rt.handle());
            }
            Page::Market => {
                if self.market_ui.tab == pages::market::Tab::Database {
                    ui.horizontal_wrapped(|ui| {
                        if ui.link("EDDN outbound · Accounts & Sync").clicked() { self.page = Page::Accounts; }
                        ui.small("Review consent, queue, failures and gateway receipts separately.");
                    });
                }
                settings_changed |= pages::market::show(ui, gs, &mut self.market, &mut self.market_ui, self.rt.handle(), &mut self.settings.price_watches);
                // A planned trade run becomes the active route.
                if let Some(r) = self.market_ui.follow.take() {
                    follow = Some(r);
                }
                // Searches, filters and pins are kept for the next run.
                if self.market_ui.prefs != self.settings.market {
                    self.settings.market.clone_from(&self.market_ui.prefs);
                    self.settings_dirty = Some(Instant::now());
                }
                // The feed's counters move every second or so.
                ui.ctx().request_repaint_after(Duration::from_millis(1000));
            }
        };
        if scroll {
            let area = egui::ScrollArea::vertical().id_salt(("page", page as u8)).auto_shrink([false, false]);
            let area=if reveal || (entered && matches!(page,Page::Hud|Page::Carrier)) {area.vertical_scroll_offset(0.)}else{area};
            area.show(ui, |ui| body(ui));
        } else {
            body(ui);
        }
        if self.shot.is_some() && self.assistant.exchanges.is_empty() {
            use crate::assistant::mission::Target;
            match (page, self.overrides.tab.as_deref()) {
                (Page::Ask, Some("r3-rich")) => {
                    ask_submission = Some(("What is my credit balance and current system?".into(), false, Target::Ask));
                }
                (Page::Objectives, Some("r3-mission" | "r3-rewards")) => {
                    if let Some(objective) = self.objectives.memory(&model).and_then(|memory| self.objective_ui.conversation_objective(memory)) {
                        ask_submission = Some(("What's the next mission step?".into(), false, Target::Objectives(Some(objective.id))));
                    }
                }
                _ => {}
            }
        }
        if let Some((question, allow_expanded, target)) = ask_submission {
            let ai = &self.settings.ai;
            let context = conversation_context(&self.objectives, &model, live, &self.exo.search_evidence);
            self.assistant.sync_scope(ai, &model);
            self.assistant.retire_stale_mission(context, target);
            let owner = model.active().filter(|_| model.verified_fid().is_some()).map_or("", |g| g.cmdr.name.as_str());
            let version = model.active().map(|g| g.cmdr.game_version.as_str());
            if let Some(answer) = self.sync.reporting_answer(&question, owner, &self.settings.accounts, live && !owner.is_empty(), version) {
                self.assistant.record_native(&question, answer, Vec::new(), Instant::now());
            } else {
                self.assistant.submit_conversation(question, target, context, |assistant, question, mission| {
                    let caller = crate::ai_tools::Caller::for_provider(ai.provider);
                    let mut tools = agent_tools(&self.core, self.market.db.clone(), self.rt.handle(), &self.spansh);
                    tools.caller = caller;
                    tools.budget = caller.budget();
                    tools.frontier = (caller == crate::ai_tools::Caller::LocalAsk).then(|| self.frontier.cache());
                    let navigation = crate::assistant::RouteContext::capture(&model, self.nav.route_revision);
                    let mission_question = mission.is_some() || matches!(target, crate::assistant::mission::Target::Objectives(_));
                    assistant.ask(question, ai, allow_expanded, tools, &model, navigation, mission_question, || {
                        if !conversation_memory_enabled(ai, &self.objectives, &model) {
                            return None;
                        }
                        match mission {
                            Some(id) => self.objectives.local_memory(&model).and_then(|_| context.shared_memory(id)),
                            None if mission_question => None,
                            None => Some(self.objectives.ask_memory(&model)),
                        }
                    }, ui.ctx());
                });
            }
            // R12 keeps ordinary conversation inline. Objective confirmation
            // still lives in Ask. Only a newly generated proposal should redirect navigation.
            if self.page == Page::Dashboard
                && self.assistant.new_native_plan()
            {
                self.page = Page::Ask;
            }
        }
        if let Some(pages::galaxy_map::MapAction::PlotTo(system)) = map_action {
            self.nav.prepare_destination(&system);
            self.page = Page::Navigation;
        }
        match carrier_action {
            Some(pages::carrier::CarrierAction::Review(system)) => {
                self.nav.prepare_destination(&system);
                self.page = Page::Navigation;
            }
            Some(pages::carrier::CarrierAction::RouteShipTo(system)) => {
                self.nav.route_ship_to(&system);
                self.page = Page::Navigation;
            }
            Some(pages::carrier::CarrierAction::Plan) => {
                self.nav.pick(pages::navigation::Planner::Carrier);
                self.page = Page::Navigation;
            }
            None => {}
        }
        // A route explicitly picked on a page becomes the active Praetorium route.
        if let Some(mut route) = follow {
            route.advance_for(gs);
            self.nav.set_planned(Some(route));
            self.nav.pick(pages::navigation::Planner::InGame);
            self.page = Page::Navigation;
        }
        drop(model);
        if let Some(to) = market_goto {
            self.market_ui.open_source(self.market.db.as_ref(), to);
            self.page = Page::Market;
        }
        // Clear list: the list empties at once, and settings.json keeps how far, for the next time the journals are read.
        if let (Some((upto, source, generation, reviewed)), Some(cmdr)) = (clear_exobio, cmdr_key) {
            let mut model = self.core.model.write();
            if model.source_generation() == source && model.active_generation() == generation
                && model.active.as_ref() == Some(&cmdr)
                && model.active().is_some_and(|gs| pages::exobio::clear_identity(&gs.exobio) == reviewed)
            {
                model.clear_exobio_unsold(&cmdr, upto);
                self.settings.exobio.clear(&cmdr, upto);
                settings_changed = true;
            } else {
                self.exo.clear_changed = true;
            }
        }
        match self.nav.goto.take() {
            Some(pages::navigation::Goto::Exploration) => {
                self.explo.tab = pages::exploration::Tab::Find;
                self.page = Page::Exploration;
            }
            Some(pages::navigation::Goto::Exobiology) => {
                self.exo.tab = pages::exobio::Tab::Find;
                self.page = Page::Exobiology;
            }
            None => {}
        }
        self.after_settings(ui.ctx(), settings_changed, false, false);
    }

    fn accounts_page(&mut self, ui: &mut Ui, phase: &Phase) {
        let (name, journal_version) = if matches!(phase, Phase::Live) {
            self.core.model.read().active().map(|gs| (
                (!gs.cmdr.name.is_empty()).then(|| gs.cmdr.name.clone()),
                (!gs.cmdr.game_version.is_empty()).then(|| gs.cmdr.game_version.clone()),
            )).unwrap_or_default()
        } else {
            (None, None)
        };
        let commander_ready = name.is_some() && self.objectives.ask_scope(&self.core.model.read()).is_some();
        let isolated = crate::launch::local_only();
        let status = pages::accounts::StatusView {
            receipts: crate::sync::UploadService::ALL.map(|s| self.sync.receipts(s, name.as_deref().unwrap_or(""), None)),
            eddn_reception: self.market.eddn_reception(self.settings.accounts.eddn_listen, isolated),
            eddn_feed: self.market.feed_summary().map(|(_, line)| line),
            uplink: if commander_ready { self.sync.status() } else { Default::default() },
            commander_ready,
            live_upload_source: !isolated && commander_ready && self.overrides.journal_dir.is_none() && self.shot.is_none(),
            journal_version,
        };
        let frontier_preview = self.shot.is_some() && self.overrides.tab.as_deref() == Some("r5-frontier");
        self.workspace_heading(ui, "Accounts & Sync", "Frontier connection, market reception and sharing preferences");
        let changed = egui::ScrollArea::vertical().id_salt(("page", Page::Accounts as u8)).auto_shrink([false, false]).show(ui, |ui| {
            self.accounts.quarantine(ui, name.as_deref().filter(|_|commander_ready), self.sync.reporting());
            pages::accounts::show(ui, &mut self.settings.accounts, &mut self.accounts, name.as_deref(), &status, |ui| {
                self.frontier.show_accounts(ui, &self.core.model.read(), self.rt.handle(), frontier_preview);
            })
        }).inner;
        if changed {
            if status.live_upload_source {
                let model=self.core.model.read();
                self.settings.accounts.bind_sharing(self.objectives.ask_scope(&model),true);
            }
            self.save_settings();
            if self.settings_save_failed || self.settings_read_only {
                self.settings.accounts.bind_sharing(None,false);
            }
            self.sync.apply(&self.settings.accounts);
            if commander_ready {
                self.market.set_listen(!isolated && self.settings.accounts.eddn_listen, self.rt.handle());
            }
        }
        if std::mem::take(&mut self.accounts.check_inara)
            && pages::accounts::inara_available(&self.settings.accounts, &status)
            && self.objectives.ask_scope(&self.core.model.read()).is_some()
        {
            self.sync.check_inara();
        }
        if commander_ready && self.sync.any_enabled() {
            ui.ctx().request_repaint_after(Duration::from_millis(500));
        }
    }

    /// Draw application settings or journal setup for a gameplay page without a loaded commander.
    fn settings_or_journal_setup(&mut self, ui: &mut Ui, status: &crate::core::CoreStatus, journal_problem: Option<(&str, &str, &str)>) {
        let settings_page = journal_problem.is_none();
        if settings_page {
            self.workspace_heading(ui, "Settings", "Appearance and application controls");
            if self.shot.is_some() && self.overrides.tab.as_deref() == Some("r5-provider") {
                self.settings_ui.show_provider_fixture(ui.ctx());
            }
        }
        let ai = &self.settings.ai;
        let memory_scope = if settings_page
            && !crate::launch::local_only()
            && ai.is_ready()
            && !(ai.provider == nexus_ai::ProviderKind::OpenAi && ai.openai_text_only)
        {
            self.objectives.ask_scope(&self.core.model.read())
                .map(|(fid, source)| (fid.to_owned(), source.to_owned()))
        } else { None };
        let can_save_support = self.live_run() && !crate::launch::local_only() && !self.settings_read_only;
        let save_state = if self.settings_read_only { "Read-only profile · edits apply for this run" }
            else if self.settings_save_failed { "Settings could not be saved · see the notice above" }
            else if self.settings_dirty.is_some() { "Saving settings…" }
            else { "Application settings saved on this device" };
        let proactive = memory_scope.as_ref().is_some_and(|(fid, source)| ai.proactive_enabled(fid, source));
        let mut cx = pages::settings::SettingsCtx {
            can_save_support,
            restore_support: false,
            support_restore_failed: self.support_restore_failed,
            settings: &mut self.settings,
            ui: &mut self.settings_ui,
            status,
            data_dir: &self.data_dir,
            changed: false,
            test_voice: false,
            restart_core: false,
            voice: self.speaker.status(),
            voices: self.speaker.voices(),
            refresh_voices: false,
            overlay_see_through: self.overlay.see_through(),
            last_screenshot: self.shots.last(),
            agents: self.mcp.status(),
            update: &mut self.update,
            live: self.overrides.journal_dir.is_none() && self.shot.is_none(),
            memory_scope: memory_scope.as_ref().map(|(fid, source)| (fid.as_str(), source.as_str())),
            memory_sharing_changed: false,
        };
        let index = widgets::inspector_limit(ui.available_width(), 674.0, 238.0, 358.0);
        if let Some(limit) = index.filter(|_| settings_page) {
            let width = (ui.available_width() * 0.22).clamp(238.0, limit);
            egui::Panel::left("settings-index").exact_size(width).resizable(false)
                .show_separator_line(false).frame(Frame::new().inner_margin(Margin { left: 0, right: 18, top: 0, bottom: 0 }))
                .show(ui, |ui| {
                    if let Some(page) = pages::settings::index(ui, cx.ui, false) { self.page = page; }
                });
        } else if settings_page {
            if let Some(page) = pages::settings::index(ui, cx.ui, true) { self.page = page; }
        }
        // Scrolls: with the settings banner above it, a short window would otherwise cut off the folder's buttons.
        let mut ai_changed = false;
        let mut scroll = egui::ScrollArea::vertical().id_salt(("page", Page::Settings as u8, settings_page)).auto_shrink([false, false]);
        if settings_page && cx.ui.opening_appearance(ui.ctx()) {
            scroll = scroll.vertical_scroll_offset(0.);
        }
        scroll.show(ui, |ui| {
            if let Some((icon, title, hint)) = journal_problem {
                widgets::empty(ui, icon, title, hint);
                ui.vertical_centered(|ui| {
                    ui.set_max_width(640.0);
                    widgets::card(ui, "Journal folder", |ui| pages::settings::journal_setup(ui, &mut cx));
                });
            } else {
                pages::settings::appearance(ui, &mut self.appearance);
                widgets::footnote(ui, save_state);
                ai_changed = pages::settings::assistant_settings(ui, &mut self.ask_ui, &mut cx.settings.ai, &self.assistant, proactive);
                pages::settings::show(ui, &mut cx);
            }
        });
        let (changed, test_voice, restart) = (cx.changed, cx.test_voice, cx.restart_core);
        if cx.memory_sharing_changed {
            self.assistant.retire_objective_context();
        }
        if cx.refresh_voices {
            self.speaker.refresh_voices();
        }
        if cx.restore_support {
            self.support_restore_failed = self.settings.save_support_reminder(&self.data_dir, false).is_err();
        }
        if ai_changed {
            if self.assistant.sync_scope(&self.settings.ai, &self.core.model.read()) {
                self.ask_ui.retire_draft(ui.ctx());
                self.board = Default::default();
            }
            // Keep the same local save path as changes made from Ask.
            self.settings_dirty = Some(Instant::now());
        }
        self.after_settings(ui.ctx(), changed, test_voice, restart);
    }

    /// Applies what the Settings page changed: services, voice, and reading the journals again from a new folder.
    fn after_settings(&mut self, ctx: &egui::Context, changed: bool, test_voice: bool, restart: bool) {
        if changed {
            self.settings_dirty = Some(Instant::now());
            self.core.set_scan_alert_threshold(self.settings.high_value_threshold);
            let threshold = if self.settings.tts_enabled && !self.overrides.mute {
                self.settings.tts_min_priority
            } else { u8::MAX };
            self.speaker.retire_below(threshold);
            self.speaker.set_rate(self.settings.tts_rate);
            self.speaker.set_volume(self.settings.tts_volume);
            self.speaker.set_voice(&self.settings.tts_voice);
            self.speaker.set_engine(self.settings.tts_engine);
            self.sync.apply(&self.settings.accounts);
            self.shots.apply(&self.settings.screenshots);
            self.market.set_watches(&self.settings.price_watches);
            self.market.set_listen(
                !crate::launch::local_only() && self.settings.accounts.eddn_listen,
                self.rt.handle(),
            );
            let on = !crate::launch::local_only() && self.settings.ai.agents && self.shot.is_none();
            self.mcp.apply(on, || agent_tools(&self.core, self.market.db.clone(), self.rt.handle(), &self.agents_spansh), self.rt.handle());
        }
        if test_voice && !self.overrides.mute {
            self.speaker.say("Praetorium voice check. All systems nominal, commander.");
        }
        if restart {
            self.speaker.retire_below(u8::MAX);
            self.settings.accounts.upload_consent.fill(false);
            self.settings.accounts.inara_profile_consent = false;
            self.sync.apply(&self.settings.accounts);
            self.market.set_watch_scope(None);
            self.retire_navigation_results();
            self.assistant.replace_source();
            self.frontier.retire_source();
            self.ask_ui.retire_draft(ctx);
            pages::dashboard::retire_inspector(ctx);
            self.board = Default::default();
            #[cfg(debug_assertions)]
            { self.objective_review = None; }
            self.objective_ui.retire_scope();
            self.objectives.clear_scope();
            self.core = start_core(ctx, self.overrides.journal_dir.as_ref().or(self.settings.journal_dir.as_ref()), self.market.history_sink(), &self.settings);
            self.objectives.set_journal(self.core.index.clone());
            self.sync.attach(&self.core);
            self.shots.attach(&self.core);
            self.market.attach(&self.core);
            self.mcp.attach(agent_tools(&self.core, self.market.db.clone(), self.rt.handle(), &self.agents_spansh));
            // A new model: Follow my flight starts afresh instead of comparing it with the old one.
            self.flight = Default::default();
            // Another journal folder may be another computer's: the game seen here says nothing about it.
            self.game_seen_here = false;
            self.own_journals = self.overrides.journal_dir.is_none() && self.settings.journal_dir.is_none();
            // Nor does the old count of jumps: one more in the journals read now isn't a jump just made.
            self.last_jump_count = None;
        }
    }

    fn retire_navigation_results(&mut self) {
        if let Some(store) = &mut self.itineraries { store.unbind(); }
        self.nav = Default::default();
        self.reveal_workspace = None;
        self.log.retire_scope();
        self.colo = Default::default();
        self.map = Default::default();
        self.exo.retire_commander_results();
        self.explo.retire_commander_results();
        self.mining_ui = Default::default();
        self.fleet.retire_commander_results();
        self.combat.retire_commander_results();
        self.eng.get_blueprint.retire_results();
        self.eng.get_list.retire_results();
        self.missions = Default::default();
        self.market_ui.retire_requests();
    }

    fn sync_navigation_scope(&mut self, model: &nexus_model::Model) {
        let scope = (model.source_generation(), model.active_generation());
        if self.navigation_scope != Some(scope) {
            if self.navigation_scope.is_some_and(|old| old.0 != 0) {
                self.retire_navigation_results();
            }
            self.navigation_scope = Some(scope);
            self.last_jump_count = None;
        }
        if let Some(gs) = model.active() {
            self.nav.sync_flight(gs);
        }
    }

    /// Alerts as macOS-style notification banners, top right, newest first. None over the open alert history, which
    /// lists them at its top anyway.
    fn toasts(&mut self, ctx: &egui::Context) {
        let life = Duration::from_secs_f32(self.settings.toast_seconds.max(1.0));
        self.toasts.retain(|t| t.born.elapsed() < life);
        if self.toasts.is_empty() || self.alert_history.is_open() {
            return;
        }
        ctx.request_repaint_after(Duration::from_millis(100));
        egui::Area::new(egui::Id::new("toasts"))
            .anchor(Align2::RIGHT_TOP, [-18.0, 74.0])
            .order(egui::Order::Foreground)
            .interactable(false)
            .show(ctx, |ui| {
                ui.set_width(360.0);
                for t in self.toasts.iter().rev() {
                    let age = t.born.elapsed().as_secs_f32();
                    // Slide in from the right, fade out at the end.
                    let fade = ((life.as_secs_f32() - age) / 0.5).clamp(0.0, 1.0);
                    let enter = (age / 0.25).clamp(0.0, 1.0);
                    let slide = (1.0 - enter).powi(3) * 40.0;
                    let tint = crate::alert_history::tint(t.alert.priority);
                    let top = ui.cursor().min;
                    let width = 360.0;
                    // Measure first so the glass is drawn under the text.
                    let title = ui.painter().layout(t.alert.title.clone(), display(size::BODY), pal::text().gamma_multiply(fade), width - 76.0);
                    let detail = (!t.alert.detail.is_empty()).then(|| ui.painter().layout(t.alert.detail.clone(), egui::FontId::proportional(size::FOOTNOTE), pal::dim().gamma_multiply(fade), width - 76.0));
                    let h = 14.0 + 18.0 + title.size().y + detail.as_ref().map_or(0.0, |d| d.size().y + 2.0) + 14.0;
                    let rect = Rect::from_min_size(top + Vec2::new(slide, 0.0), Vec2::new(width, h));
                    let p = ui.painter();
                    p.add(egui::Shadow { offset: [0, 10], blur: 30, spread: 0, color: Color32::from_black_alpha((120.0 * fade) as u8) }.as_shape(rect, CornerRadius::same(18)));
                    p.rect_filled(rect, CornerRadius::same(18), Color32::from_rgb(52, 52, 56).gamma_multiply(fade));
                    p.rect_stroke(rect, CornerRadius::same(18), Stroke::new(1.0, Color32::from_white_alpha((20.0 * fade) as u8)), egui::StrokeKind::Inside);
                    // App icon, kind and time, then the message.
                    let icon_rect = Rect::from_min_size(rect.min + Vec2::new(14.0, 14.0), Vec2::splat(34.0));
                    paint_app_tile(p, self.brand_icon.id(), icon_rect, fade);
                    let x = icon_rect.right() + 12.0;
                    p.text(egui::pos2(x, rect.top() + 14.0), Align2::LEFT_TOP, t.alert.kind.label().to_uppercase(), display(size::CAPTION), tint.gamma_multiply(fade));
                    p.text(egui::pos2(rect.right() - 14.0, rect.top() + 14.0), Align2::RIGHT_TOP, "now", egui::FontId::proportional(size::CAPTION), pal::dim().gamma_multiply(fade));
                    let mut y = rect.top() + 14.0 + 18.0;
                    let th = title.size().y;
                    p.galley(egui::pos2(x, y), title, pal::text());
                    y += th + 2.0;
                    if let Some(d) = detail {
                        p.galley(egui::pos2(x, y), d, pal::dim());
                    }
                    ui.allocate_space(Vec2::new(width, h));
                    ui.add_space(10.0);
                }
            });
    }
}

/// The tools AI agents get over MCP: the commander's model and journal, the market database, a Spansh client of their
/// own. They plan no routes, so theirs go nowhere.
fn conversation_context<'a>(
    objectives: &'a crate::objectives::ObjectiveService, model: &'a Model, live: bool,
    searches: &'a crate::pages::exobio::evidence::SearchEvidence,
) -> crate::assistant::mission::Context<'a> {
    crate::assistant::mission::Context {
        snapshot: objectives.local_snapshot(model), model, live, searches: Some(searches),
        plan: objectives.plan_input(model, live).map(|input| input.with_searches(searches)),
    }
}

fn conversation_memory_enabled(ai: &crate::settings::AiSettings, objectives: &crate::objectives::ObjectiveService, model: &Model) -> bool {
    !(ai.provider == nexus_ai::ProviderKind::OpenAi && ai.openai_text_only)
        && !crate::launch::local_only()
        && objectives.ask_scope(model).is_some_and(|(fid, source)| ai.memory_enabled(fid, source))
}

fn agent_tools(core: &Core, db: Option<nexus_galaxy::GalaxyDb>, rt: &tokio::runtime::Handle, spansh: &nexus_spansh::Spansh) -> crate::ai_tools::NexusTools {
    crate::ai_tools::NexusTools {
        model: core.model.clone(),
        commander_scope: None,
        ask_work: None,
        db,
        index: core.index.clone(),
        spansh: spansh.clone(),
        rt: rt.clone(),
        routes: Default::default(),
        frontier: None,
        caller: crate::ai_tools::Caller::Mcp,
        budget: crate::ai_tools::Caller::Mcp.budget(),
    }
}

/// Reads the journals into a new model, which starts with what the settings keep from earlier runs: the Rhino drops
/// and how far each commander cleared their unsold exobiology list.
fn start_core(ctx: &egui::Context, journal_dir: Option<&PathBuf>, history: Option<crate::core::HistorySink>, settings: &Settings) -> Core {
    let repaint_ctx = ctx.clone();
    Core::start(
        journal_dir.cloned(),
        move || repaint_ctx.request_repaint(),
        history,
        pages::mining::drops(&settings.mining),
        settings.exobio.cleared.clone(),
        settings.high_value_threshold,
    )
}

#[derive(Clone, Copy)]
enum CapAction {
    Profile, Finance, Connections,
    MarketDb,
    Accounts,
    TogglePause,
}

/// One item in the toolbar capsule.
struct CapItem {
    text: String,
    color: Color32,
    strong: bool,
    tip: String,
    action: Option<CapAction>,
}

impl CapItem {
    fn new(text: String, color: Color32, strong: bool) -> Self {
        CapItem { text, color, strong, tip: String::new(), action: None }
    }
    fn tip(mut self, t: impl Into<String>) -> Self {
        self.tip = t.into();
        self
    }
    fn action(mut self, a: CapAction) -> Self {
        self.action = Some(a);
        self
    }
}

/// A toolbar capsule (macOS 26 glass) sized to its items, with hairline dividers between them.
/// Returns the action of the item clicked.
fn toolbar_capsule(ui: &mut Ui, items: &[CapItem]) -> Option<CapAction> {
    const PAD: f32 = 10.0;
    const GAP: f32 = 12.0;
    const H: f32 = 34.0;
    let galleys: Vec<_> = items
        .iter()
        .map(|it| {
            let font = if it.strong { display(size::FOOTNOTE) } else { egui::FontId::proportional(size::FOOTNOTE) };
            ui.painter().layout_no_wrap(it.text.clone(), font, it.color)
        })
        .collect();
    let widths: Vec<f32> = galleys.iter().map(|g| g.size().x).collect();
    let n = items.len();
    let total = 2.0 * PAD + widths.iter().sum::<f32>() + (n.saturating_sub(1)) as f32 * (2.0 * GAP + 1.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(total, H), Sense::hover());
    let p = ui.painter().clone();
    p.rect_filled(rect, CornerRadius::same(8), pal::card());
    p.rect_stroke(rect, CornerRadius::same(8), if resp.has_focus() { Stroke::new(2.0, pal::focus()) } else { Stroke::new(1.0, pal::separator()) }, egui::StrokeKind::Inside);
    let mut clicked = None;
    let mut x = rect.left() + PAD;
    for (i, (it, g)) in items.iter().zip(galleys).enumerate() {
        if i > 0 {
            p.vline(x + GAP, (rect.center().y - 8.0)..=(rect.center().y + 8.0), Stroke::new(1.0, Color32::from_white_alpha(26)));
            x += 2.0 * GAP + 1.0;
        }
        let w = widths[i];
        let hit = Rect::from_min_size(egui::pos2(x - GAP / 2.0, rect.top()), Vec2::new(w + GAP, H));
        let r = ui.interact(hit, resp.id.with(i), if it.action.is_some() { Sense::click() } else { Sense::hover() });
        if it.action.is_some() {
            let name = match it.action {
                Some(CapAction::Profile) => "Commander profile",
                Some(CapAction::Connections) => "Game and services",
                Some(CapAction::Finance) => "Session finances and holdings",
                _ => &it.text,
            };
            r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), name));
            if r.has_focus() {
                p.rect_stroke(hit.shrink(2.0), 8, Stroke::new(2.0, pal::focus()), egui::StrokeKind::Inside);
            }
        }
        if it.action.is_some() && r.hovered() {
            p.rect_filled(hit.shrink2(Vec2::new(0.0, 4.0)), CornerRadius::same(8), Color32::from_white_alpha(12));
        }
        p.galley(egui::pos2(x, rect.center().y - g.size().y / 2.0), g, it.color);
        let r = if it.tip.is_empty() { r } else { r.on_hover_text(it.tip.as_str()) };
        if r.clicked() {
            clicked = it.action;
        }
        x += w;
    }
    clicked
}

/// A round glass toolbar button; its glyph is orange while what it switches is `on`.
fn toolbar_button(ui: &mut Ui, glyph: &str, tip: &str, on: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Button, ui.is_enabled(), on, tip));
    let p = ui.painter();
    let fill = if resp.hovered() { pal::card_hi() } else { pal::card() };
    p.rect_filled(rect, CornerRadius::same(8), fill);
    p.rect_stroke(rect, CornerRadius::same(8), if resp.has_focus() { Stroke::new(2.0, pal::focus()) } else { Stroke::new(1.0, pal::separator()) }, egui::StrokeKind::Inside);
    p.text(rect.center(), Align2::CENTER_CENTER, glyph, egui::FontId::proportional(17.0), if on { pal::accent() } else { pal::text() });
    resp.on_hover_text(tip)
}

/// A jump since the last look (`last`): one more than then, by the same commander. The first look (after the journals
/// are read, or read again) and another commander only take the count, so loading one with more jumps copies nothing.
fn jumped(last: &mut Option<(String, usize)>, fid: &str, jumps: usize) -> bool {
    let more = last.as_ref().is_some_and(|(f, n)| f == fid && jumps > *n);
    if last.as_ref().is_none_or(|(f, n)| *n != jumps || f != fid) {
        *last = Some((fid.to_string(), jumps));
    }
    more
}

/// The game is running and its journal followed live (`phase_live`): it has neither closed nor ended without a
/// `Shutdown` (`GameState::game_running`), or, between a `Shutdown` and its next `LoadGame`, it wrote something in the
/// last two minutes (`last_live`). A game found gone after a crash isn't live, however recent its last line.
fn game_live(phase_live: bool, last_live: Option<Instant>, gs: Option<&nexus_model::GameState>) -> bool {
    let fresh = last_live.is_some_and(|t| t.elapsed() < Duration::from_secs(120));
    phase_live && gs.is_none_or(|g| g.game_gone.is_none()) && (fresh || gs.is_some_and(|g| g.game_running()))
}

/// The number of alerts that came in since the alert history was last open, as a pill on the bell's top-right corner.
fn bell_badge(p: &egui::Painter, bell: Rect, n: usize) {
    let text = if n > 99 { "99+".to_string() } else { n.to_string() };
    let g = p.layout_no_wrap(text, display(size::CAPTION), pal::on_accent());
    let w = (g.size().x + 10.0).max(18.0);
    let pill = Rect::from_min_size(egui::pos2(bell.right() - w, bell.top()), Vec2::new(w, 18.0));
    p.rect_filled(pill, CornerRadius::same(9), pal::accent());
    p.galley(pill.center() - g.size() / 2.0, g, pal::on_accent());
}

/// Sample alerts for `--demo` screenshots of the alert history, oldest first.
fn demo_alerts() -> Vec<Alert> {
    use nexus_model::AlertKind;
    let ago = |min: i64| nexus_journal::Timestamp(nexus_journal::Timestamp::now().0 - min * 60);
    vec![
        Alert::new(ago(52), AlertKind::Exploration, Priority::Low, "System scan complete").detail("23 bodies, ~4.1 M Cr"),
        Alert::new(ago(47), AlertKind::Exploration, Priority::High, "Earth-like world").detail("Brestla A 1 · 3.2 M Cr if mapped, first discovery"),
        Alert::new(ago(31), AlertKind::Exobiology, Priority::Normal, "Stratum Tectonicas: sample 1 of 3").detail("Move at least 500 m before the next sample"),
        Alert::new(ago(12), AlertKind::Combat, Priority::High, "Interdiction").detail("By Lucan Ward"),
        Alert::new(ago(9), AlertKind::Navigation, Priority::High, "Next star is not scoopable").detail("Brestla AB-C d14 — White dwarf; fuel 38%"),
        Alert::new(ago(2), AlertKind::Navigation, Priority::Low, "Next: Brestla AB-C d14").detail("Copied to clipboard"),
    ]
}

fn paint_app_tile(painter: &egui::Painter, texture: egui::TextureId, rect: Rect, fade: f32) {
    let uv = Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0));
    painter.image(texture, rect, uv, Color32::WHITE.gamma_multiply(fade));
}

fn workspace_popup(ui: &Ui, trigger: &egui::Response, content: impl FnOnce(&mut Ui)) {
    let id = trigger.id.with("workspace-popup");
    let was_open = egui::Popup::is_id_open(ui.ctx(), id);
    let popup = egui::Popup::menu(trigger);
    popup.id(id).gap(6.0).width(228.0)
        .frame(widgets::popover_frame(ui.style())).show(|ui| {
            egui::ScrollArea::vertical().id_salt("popup-scroll")
                .max_height((ui.ctx().content_rect().height() - 40.0).max(40.0))
                .auto_shrink([false, true]).show(ui, content);
        });
    if was_open && !egui::Popup::is_id_open(ui.ctx(), id)
        && !ui.input(|input| input.pointer.any_click())
    {
        trigger.request_focus();
    }
}

fn nav_row(ui: &mut Ui, glyph: &str, label: &str, selected: bool) -> egui::Response {
    ui.add(egui::Button::selectable(selected, format!("{glyph}  {label}"))
        .min_size(Vec2::new(ui.available_width(), 32.0)))
}

fn prepare_leg(nav: &mut pages::navigation::NavUi, memory: Option<&crate::objectives::Memory>,
    leg: &crate::objectives::mission::MissionLeg, notices: &mut Vec<crate::notices::Notice>) -> bool {
    if memory.is_some_and(|current| nav.prepare_mission_leg(current, leg)) {
        return true;
    }
    notices.push(crate::notices::Notice {
        title: "Mission target unavailable",
        text: "Wait for objective updates to finish and check the current journal step before preparing Navigation.".into(),
        closable: true, action: None,
    });
    false
}

fn objective_draft_notice() -> crate::notices::Notice {
    crate::notices::Notice {
        title: "Objectives draft preserved",
        text: "Finish or close the open edit or confirmation in Objectives, then retry the handoff.".into(),
        closable: true, action: None,
    }
}

fn page_heading(page: Page, gs: &nexus_model::GameState) -> (String, String) {
    let sub = match page {
        Page::Dashboard => gs.location.situation(),
        Page::Exploration => format!("{} systems explored", gs.exploration.systems.len()),
        Page::Exobiology => format!("Exobiologist: {}", gs.cmdr.rank_name(nexus_data::ranks::RankKind::Exobiologist)),
        Page::Fleet => format!("{} ships", gs.fleet.ships.len()),
        Page::Missions => format!("{} active", gs.missions.active.len()),
        Page::Combat => format!("Combat rank: {}", gs.cmdr.rank_name(nexus_data::ranks::RankKind::Combat)),
        _ => String::new(),
    };
    let title = match page {
        Page::Dashboard => "Dashboard",
        Page::Ask => "Ask Praetorium",
        _ => page.label(),
    };
    (title.to_owned(), sub)
}

impl eframe::App for NexusApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.frame_started = Some(Instant::now());
        self.screenshot_tick(ctx);
        self.drain_alerts();
        {
            let (source, last_live) = {
                let status = self.core.status.read();
                let source = (status.phase == crate::core::Phase::Live)
                    .then(|| status.journal_dir.clone()).flatten();
                (source, status.last_live)
            };
            let model = self.core.model.clone();
            let model = model.read();
            crate::archive::tick(&model,source.as_deref());
            self.frontier.tick(&model, source.as_deref(), ctx, self.rt.handle());
            let epoch = self.objectives.scope_epoch();
            if let Some(delay) = self.objectives.tick(source.as_deref(), &self.core.model, &model, Instant::now()) {
                ctx.request_repaint_after(delay);
            }
            self.sync_navigation_scope(&model);
            if let (Some(store), Some(dir), Some(gs), Some(scope)) =
                (&mut self.itineraries, source.as_deref(), model.active(), self.navigation_scope)
            {
                store.bind(&self.data_dir, dir, scope, gs, &mut self.nav);
            }
            self.buyers.update(ctx, (model.source_generation(), model.active_generation()), model.active(),
                self.market.db.as_ref(), self.market_ui.prefs.sell_radius, self.market_ui.prefs.max_age_h);
            let live = self.live_run() && game_live(source.is_some(), last_live, model.active());
            self.exo.update_search_evidence(&model, crate::objectives::assessment::AssessmentEvidence::capture(&model, live));
            let evidence = crate::objectives::assessment::AssessmentEvidence::capture(&model, live);
            let station_key = self.objectives.local_snapshot(&model).and_then(|(memory, _)| memory.active)
                .and_then(|_| crate::pages::exobio::evidence::Scope::capture(&model, evidence))
                .zip(model.active()).filter(|(_, g)| g.journal_arrival_in_session && !g.location.hyperspace && g.location.system_address != 0)
                .map(|(scope, g)| (scope, g.location.system_address, g.location.last_arrival));
            self.exo.search_evidence.update_outlets(ctx, station_key, model.active().and_then(crate::station::departure_pos), self.market.db.as_ref());
            if live && !crate::launch::local_only()
                && let Some(snapshot) = self.objectives.local_snapshot(&model)
                && snapshot.0.active.is_some_and(|id| !snapshot.0.has_current_mission(id))
                && let Some(game) = model.active()
            {
                self.exo.discover_opportunity(ctx, self.rt.handle(), &self.spansh, game, &model, snapshot);
            }
            self.objectives.refresh_recovery(&model, live, &self.exo.search_evidence);
            self.objectives.refresh_recommendations(&model, live, &self.exo.search_evidence);
            if epoch != self.objectives.scope_epoch() {
                if epoch != 0 {
                    pages::dashboard::retire_inspector(ctx);
                    self.board = Default::default();
                }
                let initial_conversation = epoch == 0 && self.objective_ui.narrow_conversation;
                self.objective_ui.retire_scope();
                self.objective_ui.narrow_conversation = initial_conversation;
                self.assistant.invalidate_native_memory();
                self.assistant.dismiss_objective_offer();
                self.assistant.retire_objective_context();
            }
            if let Some(gs) = model.active() {
                self.nav.sync_carrier_selection(gs, self.settings.carrier, nexus_journal::Timestamp::now());
            }
            if self.assistant.sync_scope(&self.settings.ai, &model) {
                self.ask_ui.retire_draft(ctx);
                self.board = Default::default();
            }
            self.assistant.retire_if_game_context_changed(&model, self.nav.route_revision);
            let mut research_tools = agent_tools(&self.core, self.market.db.clone(), self.rt.handle(), &self.spansh);
            research_tools.caller = crate::ai_tools::Caller::LocalAsk;
            research_tools.budget = 5_000;
            research_tools.frontier = Some(self.frontier.cache());
            let regional = (live && !crate::launch::local_only()).then(|| self.exo.regional_request()).flatten();
            self.assistant.prepare_income_market(ctx, &model, live, &mut self.frontier, self.rt.handle());
            self.assistant.update_executive(ctx, research_tools, &self.settings.ai, &self.objectives,
                &model, &self.core.model, live, &mut self.exo.search_evidence, regional);
            let target = if self.page == Page::Objectives {
                crate::assistant::mission::Target::Objectives(self.objectives.memory(&model)
                    .and_then(|memory| self.objective_ui.conversation_objective(memory))
                    .map(|objective| objective.id))
            } else {
                crate::assistant::mission::Target::Ask
            };
            self.assistant.retire_stale_mission(conversation_context(&self.objectives, &model, live, &self.exo.search_evidence), target);
            self.assistant.poll_traders(crate::objectives::assessment::AssessmentEvidence::capture(&model, live),
                self.market.db.as_ref(), self.rt.handle(), ctx);
            self.assistant.poll();
            if let Some(memory) = self.objectives.local_memory(&model)
                && let Some(command) = self.assistant.sync_plan(memory)
                && self.objectives.read_only_notice().is_none()
            {
                self.objectives.submit(command, &self.core.model, &model);
            }
        }
        self.sync.clear_revoked(&mut self.settings.accounts);
        if !crate::launch::local_only() && !self.settings_save_failed && !self.settings_read_only {
            let model=self.core.model.read();
            let scope=self.objectives.ask_scope(&model);
            let acc=&mut self.settings.accounts;
            let previous=acc.upload_consent;
            let grants=acc.active_grants.clone();
            if !acc.sharing_grants.is_empty() || previous.contains(&true){
                acc.bind_sharing(scope,false);
                if previous!=acc.upload_consent || grants!=acc.active_grants {self.sync.apply(acc);}
            }
        }
        self.sync.tick(&self.core);
        self.watch_game();
        // While the game runs, a downloaded update waits for Praetorium to close (the banner says so).
        let playing = self.game_process.running() == Some(true);
        if self.update.tick(ctx, &mut self.settings.updates, playing) {
            self.settings_dirty = Some(Instant::now());
        }
        self.auto_copy_next();
        self.remember_deposits();
        self.follow_flight();
        self.overlay_logic(ctx);
        // egui's Ctrl +/−/0 zoom changes the factor directly; keep the setting in step with it.
        let zoom = ctx.zoom_factor();
        if self.applied_scale > 0.0 && (zoom - self.applied_scale).abs() > 1e-3 {
            self.settings.ui_scale = zoom;
            self.applied_scale = zoom;
            self.settings_dirty = Some(Instant::now());
        }
        if (self.settings.ui_scale - self.applied_scale).abs() > f32::EPSILON {
            ctx.set_zoom_factor(self.settings.ui_scale);
            self.applied_scale = self.settings.ui_scale;
        }
        if !self.settings_save_failed
            && self.settings_dirty.is_some_and(|t| t.elapsed() > Duration::from_millis(600))
        {
            self.save_settings();
        }
        // Keep clocks/countdowns ticking even without journal activity.
        ctx.request_repaint_after(Duration::from_secs(1));
    }

    /// Transparent: a see-through overlay is see-through wherever the island isn't. The main window paints all of its
    /// area anyway.
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0; 4]
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let appearance = self.appearance;
        {
            let _palette = crate::theme::for_draw(ui.ctx().theme(), appearance.accent);
            crate::theme::enhanced_contrast(self.settings.dashboard.contrast);
            self.draw(ui);
        }
        if let Some(store) = &mut self.itineraries {
            let model = self.core.model.read();
            let generation = (model.source_generation(), model.active_generation());
            if let Some(gs) = model.active().filter(|_| self.navigation_scope == Some(generation)) {
                store.checkpoint(generation, gs, &mut self.nav);
            }
        }
        if appearance.theme != self.appearance.theme || appearance.accent != self.appearance.accent {
            crate::theme::apply(ui.ctx(), self.appearance);
            ui.ctx().request_repaint();
        }
        if crate::launch::local_only() {
            ui.ctx().output_mut(|output| output.commands.clear());
        }
        // A frame that took long goes to praetorium.log with its page, so a report of the window freezing can be traced.
        if let Some(took) = self.frame_started.take().map(|t| t.elapsed())
            && took > Duration::from_millis(250)
            && self.slow_frame_logged.is_none_or(|t| t.elapsed() > Duration::from_secs(10))
        {
            self.slow_frame_logged = Some(Instant::now());
            tracing::warn!(page = ?self.page, ms = took.as_millis() as u64, "slow frame");
        }
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, "page", &self.page);
        self.settings_ui.save_section(storage);
        eframe::set_value(storage, "logbook-tab", &self.log.preference());
        eframe::set_value(storage, "closed-nav-groups", &self.closed_nav_groups);
        eframe::set_value(storage, "hide-objective-conversation", &self.objective_ui.conversation_hidden);
        eframe::set_value(storage, "appearance", &self.appearance);
        // The framework checkpoint also captures edits without a debounce timestamp,
        // such as preference changes while the welcome screen is still open.
        if !self.settings_save_failed {
            self.save_settings();
        }
    }

    fn on_exit(&mut self) {
        // Close open batches; whatever the rate limits hold back stays queued on disk.
        self.sync.flush();
        self.frontier.finish_refresh();
        // A normal exit: the next start has nothing to report.
        if self.shot.is_none() {
            crate::notices::clean_exit(&self.data_dir);
        }
    }
}

impl NexusApp {
    /// The overlay: its view from the model (read-locked for this call only; the overlay's window never locks it),
    /// and what it asks of the main window.
    fn overlay_logic(&mut self, ctx: &egui::Context) {
        // Read and let go before the model is locked: the core thread takes the two the other way round.
        let (phase_live, last_live, cockpit) = {
            let status = self.core.status.read();
            (matches!(status.phase, Phase::Live), status.last_live, status.cockpit.clone())
        };
        let requests = {
            let model = self.core.model.read();
            let gs = model.active();
            // The journal is followed live and the game is running (as the page header's "Live" says).
            let live = game_live(phase_live, last_live, gs);
            let now = nexus_journal::Timestamp::now();
            let source = cockpit.view(&model, live, self.game_process.running(), now);
            let fuel_percent = gs.and_then(|g| {
                let (main, _) = pages::dashboard::navigation_fuel(g, &source, live)?;
                let capacity = g.fleet.measurements.fuel_capacity?;
                Some((100.0 * main / capacity).round().clamp(0., 100.) as u8)
            });
            let sweep = gs.and_then(|g| self.nav.planned.as_ref()?.sweep_cue(g));
            let src = crate::overlay::Sources {
                fuel_percent,
                // A finished tour hands over to the in-game route, as on Navigation and for the clipboard.
                route: self.nav.planned.as_ref().filter(|p| !p.complete()),
                objective: self.assistant.executive.overlay_for(&model, live).or(sweep.as_ref()),
                pins: &self.settings.market.pins,
                mining: &self.settings.mining,
                auto_copy: !crate::launch::local_only() && self.settings.auto_copy_next_system,
                high_value: self.settings.high_value_threshold,
                now: now.0,
            };
            self.overlay.logic(ctx, gs, &src, &mut self.settings.overlay, live)
        };
        if requests.prefs_changed {
            self.settings_dirty = Some(Instant::now());
        }
        if let Some(page) = requests.open {
            if page == Page::Combat {
                self.combat.tab = pages::combat::Tab::Encounters;
                self.combat.claim_kind = None;
            }
            self.page = page;
        }
    }

    /// The whole window: the sidebar and the page, the welcome, the banners; and the overlay's window beside it.
    fn draw(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        self.overlay.show(&ctx, &self.settings.overlay);
        // `--overlay <moment>`: the moment compact and expanded, for screenshots.
        if let Some(name) = self.overrides.overlay_demo.clone()
            && let Some(views) = crate::overlay::demo(&name)
        {
            use crate::overlay::draw::{stage, Anchor, Look};
            let look = Look { scale: self.settings.overlay.scale.clamp(1.0, 2.5), see_through: true, vr: false, anchor: Anchor::Centre, locked: true };
            egui::CentralPanel::default().frame(Frame::new()).show(ui, |ui| stage(ui, &name, &views, &look));
            return;
        }
        // Minimised, nothing of this window is seen: only the overlay's frames run.
        if ctx.input(|i| i.viewport().minimized == Some(true)) {
            return;
        }
        let width = ui.available_width();
        let (nav, left, right) = shell_capacity(width, self.appearance.collapsed);
        let narrow = nav == 0.0;
        let colors = self.shell_colors(&ctx);
        self.navigation_shortcut(&ctx);
        self.navigation_anchor = None;
        if !narrow {
            self.drawer_open = false;
            egui::Panel::left("nav").exact_size(nav).resizable(false)
                .show_separator_line(false).frame(Frame::new().fill(colors.side))
                .show(ui, |ui| self.sidebar(ui, nav > 54.0, false));
        }
        self.workspace_toolbar(ui, colors);
        egui::CentralPanel::default()
            .frame(Frame::new().fill(colors.bg).inner_margin(Margin { left, right, top: 0, bottom: 0 }))
            .show(ui, |ui| {
                self.content(ui);
            });
        self.navigation_modals(&ctx);
        let welcome_capture = self.shot.is_some() && self.overrides.tab.as_deref() == Some("welcome");
        if !self.settings.welcomed && (self.shot.is_none() || welcome_capture)
            && matches!(self.core.status.read().phase, Phase::Live)
        {
            let files = self.core.status.read().files;
            let ctx = ui.ctx().clone();
            let model = self.core.model.read();
            let res = pages::welcome::show(&ctx, &mut self.settings, model.active(), files, self.brand_icon.id());
            drop(model);
            match res {
                pages::welcome::WelcomeResult::Open => {}
                pages::welcome::WelcomeResult::Done => {
                    self.settings.welcomed = true;
                    self.settings_dirty = Some(Instant::now());
                }
                pages::welcome::WelcomeResult::GoToAccounts => {
                    self.settings.welcomed = true;
                    self.settings_dirty = Some(Instant::now());
                    self.page = Page::Accounts;
                }
            }
        }
        // The support card, after the welcome sheet on a first start: the sheet waits for the journals, so the card
        // does too, unless they can't be read (then no sheet comes).
        let welcome_ahead = !self.settings.welcomed && self.shot.is_none() && !matches!(self.core.status.read().phase, Phase::Error(_));
        let can_save_support = self.live_run() && !crate::launch::local_only() && !self.settings_read_only;
        if !welcome_ahead && let Some(card) = self.support.as_mut() {
            match card.show(&ctx, can_save_support, self.brand_icon.id()) {
                Some(crate::support::Close::ThisTime) => self.support = None,
                Some(crate::support::Close::Dismiss) => {
                    match self.settings.save_support_reminder(&self.data_dir, true) {
                        Ok(()) => self.support = None,
                        Err(_) => card.save_failed = true,
                    }
                }
                None => {}
            }
        }
        // "What's new" for an update, when the commander opened it.
        if self.update.windows(&ctx, &mut self.settings.updates) {
            self.settings_dirty = Some(Instant::now());
        }
        crate::credits::show(&ctx);
        self.toasts(&ctx);
    }
}

#[cfg(test)]
mod tests {
    use super::jumped;

    /// The next system goes on the clipboard after a jump: not after the journals are read again, nor when another
    /// commander with more jumps is loaded.
    #[test]
    fn a_jump_is_one_more_by_the_same_commander() {
        let mut last = None;
        assert!(!jumped(&mut last, "F1", 120), "the first look only counts");
        assert!(!jumped(&mut last, "F1", 120));
        assert!(jumped(&mut last, "F1", 121), "a jump");
        assert!(!jumped(&mut last, "F2", 900), "another commander with more jumps");
        assert!(!jumped(&mut last, "F1", 121), "back to the first: its count starts again");
        assert!(jumped(&mut last, "F1", 122));
        // Reload journals or another journal folder: the app forgets the count.
        last = None;
        assert!(!jumped(&mut last, "F1", 5000), "another folder's journals, with more jumps");
    }
}



#[cfg(test)]
#[path = "shell_tests.rs"]
mod shell_tests;
