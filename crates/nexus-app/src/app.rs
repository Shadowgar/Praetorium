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
    closed_nav_groups: std::collections::HashSet<&'static str>,
    drawer_open: bool,
    drawer_trigger: Option<egui::Id>,
    restore_navigation_focus: bool,
    focus_directory: bool,
    dashboard_question: String,
    board: pages::dashboard::Board,
    narrow_conversation: bool,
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
    toasts: Vec<Toast>,
    /// Every alert of this run, behind the bell in the toolbar.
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
    market_ui: pages::market::MarketUi,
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
    pub fn new(cc: &eframe::CreationContext<'_>, data_dir: PathBuf, start_page: Option<Page>, shot: Option<ScreenshotJob>, ov: Overrides, owns_profile: bool) -> Self {
        crate::theme::install(&cc.egui_ctx);
        let appearance = ov.shot_appearance.or_else(|| cc.storage.and_then(|s| eframe::get_value(s, "appearance"))).unwrap_or_default();
        crate::theme::apply(&cc.egui_ctx, appearance);
        crate::gpu::watch(cc.wgpu_render_state.as_ref());
        let (mut settings, settings_problem) = Settings::load(&data_dir);
        if crate::launch::tracing_cockpit() {
            settings.accounts.eddn_listen = false;
            settings.updates.check = false;
            settings.auto_copy_next_system = false;
            settings.tts_enabled = false;
            settings.welcomed = true;
        }
        let wake = cc.egui_ctx.clone();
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
        if !isolated { nexus_hud::install::set_game_dir(settings.game_dir.as_deref()); }
        let page = start_page.or_else(|| cc.storage.and_then(|s| eframe::get_value(s, "page"))).unwrap_or(Page::Dashboard);
        let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(2).thread_name("nexus-net").enable_all().build().expect("tokio runtime");
        let mut market = crate::market::MarketService::open(&data_dir, &cc.egui_ctx);
        market.set_watches(&settings.price_watches);
        let own_journals = ov.journal_dir.is_none() && settings.journal_dir.is_none();
        let core = start_core(&cc.egui_ctx, ov.journal_dir.as_ref().or(settings.journal_dir.as_ref()), market.history_sink(), &settings);
        objectives.set_journal(core.index.clone());
        market.attach(&core);
        market.set_listen(!isolated && settings.accounts.eddn_listen, rt.handle());
        // Test runs (CLI journal folder, screenshots) never upload, and never touch the game's screenshots: replayed
        // journals must not reach the services or the Pictures folder.
        let follow_game = !crate::launch::isolated() && ov.journal_dir.is_none() && shot.is_none();
        let live_run = !isolated && follow_game;
        let sync = if live_run { crate::sync::SyncService::start(&core, &settings.accounts, &data_dir, rt.handle()) } else { crate::sync::SyncService::disabled() };
        let shots = if live_run { crate::screenshots::ScreenshotService::start(&core, &settings.screenshots, &cc.egui_ctx) } else { crate::screenshots::ScreenshotService::disabled() };
        let mut market_ui = pages::market::MarketUi::new(settings.market.clone());
        if let Some(t) = ov.tab.as_deref().and_then(pages::market::Tab::from_name) {
            market_ui.tab = t;
            // Trade routes search, the Station tab opens this system's markets side by side, and `browse` opens Find
            // commodity's whole list.
            market_ui.autorun = shot.is_some() && matches!(t, pages::market::Tab::Routes | pages::market::Tab::Docked);
            market_ui.browse = shot.is_some() && ov.tab.as_deref().is_some_and(|n| n.eq_ignore_ascii_case("browse"));
        }
        let map = pages::galaxy_map::MapUi::new(ov.tab.as_deref() == Some("galaxy"));
        pages::stats::open_tab(&cc.egui_ctx, ov.tab.as_deref());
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
        let brand_icon = cc.egui_ctx.load_texture(
            "praetorium-emblem",
            egui::ColorImage::from_rgba_unmultiplied([64, 64], &crate::icon::rgba(64)),
            egui::TextureOptions::LINEAR,
        );
        let support = crate::support::at_start(live_run, restarted, settings.support_reminder_dismissed, shot_tab.as_deref());
        let frontier = crate::frontier::Frontier::new(data_dir.clone(), owns_profile && live_run);
        NexusApp {
            brand_icon,
            game_media: crate::game_media::Catalogue::load(&cc.egui_ctx),
            core,
            appearance,
            workspace_search: String::new(),
            workspace_match: 0,
            closed_nav_groups: Default::default(),
            drawer_open: false,
            drawer_trigger: None,
            restore_navigation_focus: false,
            focus_directory: false,
            dashboard_question: String::new(),
            board: Default::default(),
            narrow_conversation: shot_tab.as_deref() == Some("conversation"),
            settings,
            notices,
            settings_read_only,
            data_dir,
            page,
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
            log: Default::default(),
            navigation_scope: None,
            map,
            binds: Default::default(),
            hud: pages::hud::HudUi::new(ov.tab.as_deref()),
            settings_ui: Default::default(),
            nav: pages::navigation::NavUi::new(ov.tab.as_deref()),
            rt,
            spansh: nexus_spansh::Spansh::gen2(isolated, 2),
            accounts: Default::default(),
            sync,
            frontier,
            shots,
            market,
            market_ui,
            colo: Default::default(),
            assistant: match shot_tab.as_deref() {
                Some("r3-pending") => crate::assistant::AssistantService::screenshot_pending(false),
                Some("r3-cancelled") => crate::assistant::AssistantService::screenshot_pending(true),
                _ if demo => crate::assistant::AssistantService::demo(),
                _ => Default::default(),
            },
            ask_ui: pages::ask::AskUi::new(shot.is_some() && ov.tab.as_deref() == Some("tools")),
            objectives,
            objective_ui: Default::default(),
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
            dimmer_check: (!isolated).then(|| crate::jobs::Job::spawn(&cc.egui_ctx, crate::notices::old_dimmer_installed)),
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
            if let Some(p) = self.nav.planned.as_mut() {
                p.advance_for(gs);
            }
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
        if !self.alert_history.push(&a) {
            return;
        }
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
                    self.explo.system = None;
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
        let mut incoming: Vec<Alert> = self.core.alerts.try_iter().collect();
        {
            let model = self.core.model.read();
            self.market.set_watch_scope(Some(&model));
            self.market.drain_price_alerts(&mut incoming);
        }
        for a in incoming {
            let prio = match a.priority {
                Priority::Low => 0,
                Priority::Normal => 1,
                Priority::High => 2,
                Priority::Critical => 3,
            };
            if self.settings.tts_enabled && !self.overrides.mute && prio >= self.settings.tts_min_priority
                && let Some(s) = &a.speech {
                    self.speaker.say(s.clone());
                }
            self.overlay.alert(&a);
            if !crate::launch::local_only()
                && self.settings.overlay.xsoverlay
                && self.shot.is_none()
            {
                self.xsoverlay.send(&a);
            }
            self.notify(a);
        }
    }

    fn sidebar(&mut self, ui: &mut Ui, wide: bool, drawer: bool, expandable: bool) {
        let panel = ui.max_rect();
        ui.painter().vline(panel.right() - 0.5, panel.y_range(), Stroke::new(1.0, pal::separator()));
        let pad = if wide { 14.0 } else { 10.0 };
        let inner = panel.shrink2(Vec2::new(pad, 14.0));
        let mut ui = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(Layout::top_down(Align::Min)));
        let ui = &mut ui;
        // Reserve the footer first. On very short clients the header travels with
        // the list instead of forcing Settings and the commander off the panel.
        let footer_h = if wide { 124.0 } else { 100.0 };
        let body_h = (inner.height() - footer_h - 8.0).max(1.0);
        let mut body = ui.new_child(egui::UiBuilder::new()
            .max_rect(Rect::from_min_size(inner.min, Vec2::new(inner.width(), body_h))));
        body.set_clip_rect(body.clip_rect().intersect(body.max_rect()));
        // Brand, optional rail toggle, conversation, search, gaps and one full row.
        let header_h = 5.0 + 36.0 + 42.0 + if wide { 18.0 + 32.0 }
            else if expandable { 12.0 + 38.0 + 3.0 + 38.0 } else { 3.0 + 38.0 };
        let short = body_h < header_h + 5.0 * ui.spacing().item_spacing.y + 42.0;
        if short {
            egui::ScrollArea::vertical().id_salt(("short-nav", wide, drawer))
                .min_scrolled_height(0.0).show(&mut body, |ui| self.navigation(ui, wide, drawer, expandable, true));
        } else {
            self.navigation(&mut body, wide, drawer, expandable, false);
        }
        self.commander_footer(ui, wide, footer_h);
    }

    fn navigation(&mut self, ui: &mut Ui, wide: bool, drawer: bool, expandable: bool, short: bool) {
        let inner = ui.max_rect();
        let toggle = if drawer { "Close navigation" } else if wide { "Collapse sidebar" } else { "Expand sidebar" };
        let mut toggle_sidebar = false;
        let about = concat!("Praetorium ", env!("CARGO_PKG_VERSION"), "\nBased on Elite Nexus by CMDR Alka Uruskan and contributors.");
        ui.add_space(5.0);
        ui.horizontal(|ui| {
            if !wide { ui.add_space(((inner.width() - 36.0) / 2.0).max(0.0)); }
            let (tile, response) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
            paint_app_tile(ui.painter(), self.brand_icon.id(), tile, 1.0);
            response.on_hover_text(about);
            if wide {
                ui.label(RichText::new(crate::identity::NAME).font(display(19.0))).on_hover_text(about);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    toggle_sidebar = toolbar_button(ui, icon::SIDEBAR_SIMPLE, toggle, false).clicked();
                });
            }
        });
        if !wide && expandable {
            ui.add_space(12.0);
            toggle_sidebar = nav_row(ui, icon::SIDEBAR_SIMPLE, toggle, false, false).clicked();
        }
        if toggle_sidebar {
            if drawer { ui.close(); } else if expandable {
                self.appearance.collapsed = Some(wide);
                ui.ctx().request_repaint();
            }
        }
        ui.add_space(if wide { 18.0 } else { 3.0 });
        let new_conversation = sidebar_row(ui, icon::NOTE_PENCIL, "New conversation", false, wide, true, false);
        if new_conversation.clicked() {
            self.assistant.clear();
            self.open_workspace(Page::Ask);
        }
        if !wide {
            let search = nav_row(ui, icon::MAGNIFYING_GLASS, "Find a workspace", false, false);
            self.drawer_trigger = Some(search.id);
            if search.clicked() {
                self.drawer_open = true;
                self.focus_directory = true;
                ui.ctx().request_repaint();
            }
        }
        let search_id = egui::Id::new("workspace-search");
        if wide && !drawer && !self.workspace_search.is_empty()
            && ui.memory(|m| m.had_focus_last_frame(search_id))
            && !egui::Popup::is_any_open(ui.ctx())
            && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
        {
            self.workspace_search.clear();
            self.workspace_match = 0;
            ui.memory_mut(|m| m.request_focus(search_id));
        }
        // Claim the arrows before TextEdit can use them to move its caret.
        let (up, down, enter) = if wide && !self.workspace_search.trim().is_empty()
            && ui.memory(|memory| memory.has_focus(search_id))
        {
            ui.input_mut(|input| (
                input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp),
                input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown),
                input.consume_key(egui::Modifiers::NONE, egui::Key::Enter),
            ))
        } else {
            (false, false, false)
        };
        let search = wide.then(|| ui.horizontal(|ui| {
            ui.add_space(11.0);
            ui.label(RichText::new(icon::MAGNIFYING_GLASS).size(16.0).color(pal::dim()));
            ui.add_sized([ui.available_width(), 32.0], egui::TextEdit::singleline(&mut self.workspace_search)
                .id(search_id).hint_text("Find a workspace").frame(Frame::new()))
        }).inner);
        // Wait for the modal to own interaction. Requesting focus from the
        // rail during the opening click loses it on the drawer sizing pass.
        if self.focus_directory && let Some(field) = &search {
            if !drawer || ui.memory(|m| m.top_modal_layer() == Some(ui.layer_id())) {
                field.request_focus();
                self.focus_directory = false;
            } else {
                ui.ctx().request_repaint();
            }
        }
        self.update.sidebar_line(ui, &self.settings.updates);
        let query = if wide { self.workspace_search.trim().to_lowercase() } else { String::new() };
        let groups: [(&str, &[(Page, &str)]); 4] = [
            ("Workspace", &[(Page::Dashboard, "Dashboard"), (Page::Objectives, "Objectives"),
                (Page::Navigation, "Navigation"), (Page::Fleet, "Fleet & inventory"), (Page::Logbook, "Activity")]),
            ("Specialists", &[(Page::Exploration, "Exploration"), (Page::Exobiology, "Exobiology"), (Page::Market, "Market")]),
            ("Conversations", &[(Page::Ask, "Current session")]),
            ("All workspaces", &[(Page::GalaxyMap, "Galaxy map"), (Page::Mining, "Mining"), (Page::Colonisation, "Colonisation"),
                (Page::Carrier, "Fleet carrier"), (Page::Engineering, "Engineering"), (Page::Missions, "Missions"),
                (Page::Combat, "Combat"), (Page::Bgs, "BGS & Powerplay"), (Page::Statistics, "Statistics"),
                (Page::Bindings, "Bindings"), (Page::Hud, "HUD & cockpit")]),
        ];
        let matching = |page: Page, label: &str| page.label().to_lowercase().contains(&query) || label.to_lowercase().contains(&query);
        let matches = groups.iter().flat_map(|(_, items)| items.iter().copied())
            .chain([(Page::Settings, "Settings"), (Page::Accounts, "Accounts & sync")]);
        let results: Vec<Page> = if query.is_empty() { Vec::new() } else {
            matches.filter(|(page, label)| matching(*page, label)).map(|(page, _)| page).collect()
        };
        if let Some(search) = &search {
            if search.changed() {
                self.workspace_match = 0;
            }
            if !results.is_empty() && (search.has_focus() || search.lost_focus()) {
                let last = results.len() - 1;
                self.workspace_match = self.workspace_match.min(last);
                if up { self.workspace_match = self.workspace_match.checked_sub(1).unwrap_or(last); }
                if down { self.workspace_match = (self.workspace_match + 1) % results.len(); }
                if enter {
                    self.open_workspace(results[self.workspace_match]);
                }
            }
        }
        let highlighted = results.get(self.workspace_match).copied().filter(|_| search.as_ref().is_some_and(|r| r.has_focus()));
        let reveal = highlighted.filter(|_| up || down || search.as_ref().is_some_and(egui::Response::changed));
        ui.add_space(5.0);
        let mut list = |ui: &mut Ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let mut destination = None;
            let mut jump_to_specialists = false;
            if query.is_empty() && !self.settings.dashboard.favorites.is_empty() {
                if wide { widgets::footnote(ui, "Favorites"); }
                for &page in &self.settings.dashboard.favorites {
                    if favorite_row(ui, page, self.page == page, wide).clicked() {
                        destination = Some(page);
                    }
                }
                ui.separator();
            }
            for (i, (group, items)) in groups.iter().enumerate() {
                if !items.iter().any(|(page, label)| matching(*page, label)) { continue; }
                if i > 0 { ui.add_space(if wide { 13.0 } else { 8.0 }); }
                if wide {
                    let open = !query.is_empty() || !self.closed_nav_groups.contains(group);
                    let text = if open { icon::CARET_DOWN } else { icon::CARET_RIGHT };
                    let response = group_heading(ui, group, text);
                    if response.gained_focus() { response.scroll_to_me(None); }
                    if !open && items.iter().any(|(page, _)| *page == self.page) {
                        ui.painter().circle_filled(response.rect.left_center() + Vec2::new(3.0, 0.0), 3.0, pal::accent());
                    }
                    if query.is_empty() && response.clicked() {
                        if open { self.closed_nav_groups.insert(group); }
                        else { self.closed_nav_groups.remove(group); }
                    }
                    if !open { continue; }
                } else {
                    let glyph = [icon::STACK, icon::COMPASS, icon::CHATS, icon::LIST][i];
                    let current = items.iter().any(|(page, _)| *page == self.page);
                    let trigger = nav_row(ui, glyph, group, current, false);
                    ui.painter().text(trigger.rect.right_center() - Vec2::new(4.0, 0.0),
                        Align2::RIGHT_CENTER, icon::CARET_RIGHT, egui::FontId::proportional(11.0), pal::dim());
                    workspace_popup(ui, &trigger, WorkspaceMenu::Group, |ui| {
                        ui.strong(*group);
                        for &(page, label) in *items {
                            let row = nav_row(ui, page.icon(), label, page == self.page, true);
                            if row.clicked() {
                                destination = Some(page);
                                ui.close();
                            }
                        }
                    });
                }
                if i == 3 && query.is_empty() && wide {
                    if jump_to_specialists { ui.scroll_to_cursor(Some(Align::TOP)); }
                    for pair in items.chunks(2) {
                        ui.columns(2, |columns| {
                            for (ui, &(page, label)) in columns.iter_mut().zip(pair) {
                                if sidebar_row(ui, page.icon(), label, self.page == page, wide, false, true).clicked() {
                                    destination = Some(page);
                                }
                            }
                        });
                    }
                    continue;
                }
                if i == 3 && jump_to_specialists { ui.scroll_to_cursor(Some(Align::TOP)); }
                for &(page, label) in items.iter().filter(|(page, label)| matching(*page, label)) {
                    let glyph = match page {
                        Page::Dashboard => icon::SQUARES_FOUR,
                        Page::Ask => icon::CHAT_CIRCLE,
                        _ => page.icon(),
                    };
                    let row = nav_row(ui, glyph, label, self.page == page || highlighted == Some(page), wide);
                    if row.clicked() { destination = Some(page); }
                    if reveal == Some(page) {
                        row.scroll_to_me(Some(Align::Center));
                    }
                }
                if i == 1 && query.is_empty() && nav_row(ui, icon::DOTS_THREE, "All specialists", false, wide).clicked() {
                    self.closed_nav_groups.remove("All workspaces");
                    jump_to_specialists = true;
                }
                if i == 2 && wide && query.is_empty() {
                    ui.horizontal(|ui| {
                        ui.add_space(34.0);
                        widgets::footnote(ui, "Available while app is open");
                    });
                }
            }
            for (page, label) in [(Page::Settings, "Settings"), (Page::Accounts, "Accounts & sync")] {
                if !query.is_empty() && matching(page, label) {
                    let row = nav_row(ui, page.icon(), label, self.page == page || highlighted == Some(page), wide);
                    if reveal == Some(page) {
                        row.scroll_to_me(Some(Align::Center));
                    }
                    if row.clicked() { destination = Some(page); }
                }
            }
            if !query.is_empty() && results.is_empty() {
                widgets::footnote(ui, "No matching workspaces");
            }
            destination
        };
        let destination = if short {
            list(ui)
        } else {
            egui::ScrollArea::vertical().id_salt(("nav", wide, drawer))
                .min_scrolled_height(0.0).auto_shrink([false, true]).show(ui, list).inner
        };
        if let Some(destination) = destination {
            self.open_workspace(destination);
        }
    }

    fn commander_footer(&mut self, ui: &mut Ui, wide: bool, footer_h: f32) {
        let about = concat!("Praetorium ", env!("CARGO_PKG_VERSION"), "\nBased on Elite Nexus by CMDR Alka Uruskan and contributors.");
        let model = self.core.model.clone();
        let model = model.read();
        let gs = model.active();
        let rest = ui.available_rect_before_wrap();
        let card = Rect::from_min_max(egui::pos2(rest.left(), rest.bottom() - footer_h), rest.max);
        let mut footer = ui.new_child(egui::UiBuilder::new().max_rect(card).layout(Layout::top_down(Align::Min)));
        if nav_row(&mut footer, Page::Settings.icon(), Page::Settings.label(), self.page == Page::Settings, wide).clicked() {
            self.open_workspace(Page::Settings);
        }
        footer.separator();
        let trigger = if wide {
            footer.horizontal(|ui| {
                let name = gs.map_or("Commander account", |gs| gs.cmdr.name.as_str());
                let profile_width = (ui.available_width() - 34.0 - ui.spacing().item_spacing.x).max(0.0);
                let account = ui.scope(|ui| {
                    ui.set_width(profile_width);
                    account_row(ui, name, self.page == Page::Accounts)
                }).inner;
                let detail = gs.map(|gs| {
                    let ship = gs.fleet.current().map(|ship| {
                        let name = if ship.name.trim().is_empty() { &ship.type_name } else { &ship.name };
                        format!("{name} · {:.1} / {:.0} t fuel\n", gs.fleet.fuel_main, ship.fuel_main_capacity)
                    }).unwrap_or_default();
                    format!("CMDR {name}\n{ship}{} · {}", gs.location.system, gs.location.situation())
                }).unwrap_or_default();
                let avatar_at = account.rect.left_center() + Vec2::new(22.0, 0.0);
                if account.on_hover_text(&detail).clicked() { self.open_workspace(Page::Accounts); }
                let avatar = Rect::from_center_size(avatar_at, Vec2::splat(36.0));
                let response = ui.interact(avatar, ui.make_persistent_id("commander-overview"), Sense::click());
                response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Commander overview"));
                ui.painter().circle_filled(avatar_at, 18.0, if response.hovered() { pal::control() } else { pal::card_hi() });
                let initials: String = name.split_whitespace().take(2).filter_map(|name| name.chars().next()).collect();
                ui.painter().text(avatar_at, Align2::CENTER_CENTER, initials, display(12.0), pal::dim());
                if response.on_hover_text(detail).clicked() { self.open_workspace(Page::Dashboard); }
                toolbar_button(ui, icon::DOTS_THREE, "Commander account menu", false)
            }).inner
        } else {
            let response = nav_row(&mut footer, icon::USER_CIRCLE, "Accounts & sync", self.page == Page::Accounts, false);
            if response.clicked() { self.open_workspace(Page::Accounts); }
            response
        };
        if wide && let Some(gs) = gs
            && let Some(ship) = gs.fleet.current().filter(|ship| ship.fuel_main_capacity > 0.0)
        {
            let fuel = gs.fleet.fuel_main;
            let capacity = ship.fuel_main_capacity;
            let fraction = (fuel / capacity) as f32;
            let color = if fraction < 0.25 { pal::bad() } else if fraction < 0.5 { pal::warn() } else { pal::cyan() };
            widgets::bar(&mut footer, fraction, color, 3.0, None)
                .on_hover_text(format!("{fuel:.1} / {capacity:.0} t fuel · {}", gs.location.system));
        }
        workspace_popup(&footer, &trigger, if wide { WorkspaceMenu::Account } else { WorkspaceMenu::Context }, |ui| {
            if let Some(gs) = gs {
                ui.strong(format!("CMDR {}", gs.cmdr.name));
                if let Some(ship) = gs.fleet.current() {
                    let name = if ship.name.trim().is_empty() { ship.type_name.clone() } else { format!("{} · {}", ship.name, ship.type_name) };
                    widgets::footnote(ui, &name);
                    if ship.fuel_main_capacity > 0.0 {
                        widgets::footnote(ui, &format!("{:.1} / {:.0} t fuel", gs.fleet.fuel_main, ship.fuel_main_capacity));
                    }
                }
                widgets::footnote(ui, &format!("{} · {}", gs.location.system, gs.location.situation()));
            }
            widgets::footnote(ui, about);
            if gs.is_some() && nav_row(ui, icon::USER_CIRCLE, "Commander profile", false, true).clicked() {
                pages::dashboard::request_profile(ui.ctx());
                self.open_workspace(Page::Dashboard);
                ui.close();
            }
            for (page, label) in [(Page::Dashboard, "Commander overview"), (Page::Accounts, "Accounts & Sync"), (Page::Settings, "Settings")] {
                if nav_row(ui, page.icon(), label, page == self.page, true).clicked() {
                    self.open_workspace(page);
                    ui.close();
                }
            }
        });
    }

    fn open_workspace(&mut self, page: Page) {
        self.page = page;
        self.drawer_open = false;
        self.workspace_search.clear();
        self.workspace_match = 0;
    }

    /// Large title on the left; live status, credits and the HUD button as toolbar capsules on the right.
    fn page_header(&mut self, ui: &mut Ui, title: &str, subtitle: &str) {
        let status = self.core.status.read().clone();
        let narrow = ui.available_width() < 1110.0;
        // Toolbar items, left to right: credits, live feed, uploads, their pause, status.
        let mut items: Vec<CapItem> = Vec::new();
        {
            let model = self.core.model.read();
            let gs = model.active();
            if let Some(state) = gs {
                let name = format!("CMDR {}", state.cmdr.name);
                let label = if narrow || widgets::line_width(ui, &name, display(size::FOOTNOTE)) > 175. { icon::USER.to_owned() } else { name.clone() };
                items.push(CapItem::new(label, pal::text(), true).tip(format!("{name} · Commander profile")).action(CapAction::Profile));
                let elapsed = if state.session.start.is_zero() { "Session unknown".to_string() }
                    else {
                        let clock = if self.live_run() { nexus_journal::Timestamp::now() } else { state.last_event };
                        format!("Session {}", widgets::duration(state.session.duration_secs(clock)))
                    };
                items.push(CapItem::new(if narrow { icon::TIMER.to_owned() } else { elapsed.clone() }, pal::dim(), false).tip(elapsed).action(CapAction::Finance));
                use crate::objectives::assessment::{AssessmentEvidence, BalanceEvidence};
                let live = self.live_run() && game_live(true, status.last_live, gs);
                if let Some(balance) = BalanceEvidence::capture(AssessmentEvidence::capture(&model, live)) {
                    let value = balance.tracked.map_or(balance.confirmed, |(tracked, _)| tracked);
                    let cr = if narrow { widgets::short_credits(value) } else { widgets::credits(value) };
                    let label = if balance.tracked.is_some() { format!("{cr} est.") } else { cr };
                    let at = balance.confirmed_at.to_local_string("%d %b %Y, %H:%M:%S");
                    let mut tip = format!("{} ({at})", balance.confirmed_text());
                    if let (Some(tracked), Some((_, at))) = (balance.tracked_text(), balance.tracked) {
                        let transaction_at = at.to_local_string("%d %b %Y, %H:%M:%S");
                        tip.push_str(&format!("\n{tracked}\nLast applied transaction · {transaction_at}"));
                    }
                    if let Some(freshness) = balance.freshness_text() {
                        tip.push_str(&format!("\n{freshness}"));
                    }
                    items.push(CapItem::new(label, pal::gold(), true).tip(tip).action(CapAction::Finance));
                } else {
                    items.push(CapItem::new("Balance unavailable".into(), pal::dim(), false).tip("A verified game-confirmed balance is needed.").action(CapAction::Finance));
                }
            }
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
            let (label, col) = match &status.phase {
                Phase::Live if !self.live_run() => ("Replay", pal::dim()),
                Phase::Live => {
                    if game_live(true, status.last_live, gs) { ("Live", pal::good()) } else { ("Offline", pal::gray()) }
                }
                Phase::Loading { .. } | Phase::Starting => ("Loading", pal::warn()),
                Phase::Error(_) => ("Error", pal::bad()),
            };
            let tip = match label {
                "Live" => "The game is running. Following the journal live.",
                "Replay" => "Isolated journal source. Live game status is unavailable.",
                "Loading" => "Reading journal files.",
                "Error" => "Could not read the journal. Check the journal folder.",
                _ => "Waiting for the game.",
            };
            items.push(CapItem::new(label.to_string(), col, true).dot(col).tip(format!("{tip} Game and services")).action(CapAction::Connections));
        }
        let mut action = None;
        ui.add_space(if self.page == Page::Dashboard { 4.0 } else { 12.0 });
        let page_label = self.page.label();
        let breadcrumb = |ui: &mut Ui| {
            ui.label(RichText::new("Workspace").size(14.0).color(pal::faint()));
            ui.label(RichText::new(icon::CARET_RIGHT).size(11.0).color(pal::faint()));
            ui.label(RichText::new(page_label).font(display(14.0)));
        };
        let tight = ui.available_width() < if self.page == Page::Dashboard { 1330.0 } else { 1040.0 };
        if tight && self.page != Page::Dashboard { ui.horizontal(breadcrumb); }
        let mut settings = false;
        ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 39.0), Layout::left_to_right(Align::Center), |ui| {
            if !tight { breadcrumb(ui); }
            ui.with_layout(Layout::right_to_left(Align::Center).with_main_wrap(true), |ui| {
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
                    0 => "Alerts: every banner shown since Praetorium started, newest first, with its time".to_string(),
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
            });
        });
        if settings { self.page = Page::Settings; }
        ui.add_space(5.0);
        let edge = ui.available_rect_before_wrap().left_top();
        ui.painter().hline(
            egui::Rangef::new(edge.x - 48.0, ui.max_rect().right() + 48.0),
            edge.y, Stroke::new(1.0, pal::separator()),
        );
        ui.add_space(5.0);
        if self.page != Page::Dashboard {
            let title_size = if self.page == Page::Objectives { 20.0 } else if self.page == Page::Ask { 40.0 } else { size::LARGE_TITLE };
            ui.label(RichText::new(title).font(display(title_size)).color(pal::text()));
            if !subtitle.is_empty() {
                ui.add(egui::Label::new(RichText::new(subtitle).size(size::CALLOUT).color(pal::dim())).wrap());
            }
            ui.add_space(14.0);
        }
        match action {
            Some(item @ (CapAction::Profile | CapAction::Finance | CapAction::Connections)) => {
                self.open_workspace(Page::Dashboard);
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
        let trigger = ui.add(egui::Button::new(RichText::new("Accent").size(12.0)).frame(false));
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
            Phase::Starting => return,
            Phase::Live => {}
        }
        let model = self.core.model.read();
        let Some(gs) = model.active() else {
            drop(model);
            if self.page == Page::Logbook && !self.core.index.read().is_empty() {
                self.page_header(ui, "Logbook", "No current commander");
                pages::logbook::show_without_commander(ui, &mut self.log, &self.core.index);
                return;
            }
            let hint = "Start Elite Dangerous: Praetorium picks everything up live. If the game runs on another computer, share its journal folder and pick it here.";
            self.settings_or_journal_setup(ui, &status, Some((icon::USER, "No commander found", hint)));
            return;
        };
        let (title, mut subtitle) = page_heading(self.page, gs);
        if self.page == Page::Objectives
            && let Some(memory) = self.objectives.memory(&model)
            && let Some(objective) = self.objective_ui.conversation_objective(memory)
        {
            let scope = if memory.active == Some(objective.id) { "Active objective" } else { "Selected objective" };
            subtitle = format!("{scope} / {}", objective.draft.title);
        }
        drop(model);
        self.page_header(ui, &title, &subtitle);
        let model = self.core.model.clone();
        let model = model.read();
        self.sync_navigation_scope(&model);
        let live = self.live_run() && game_live(true, status.last_live, model.active());
        let Some(gs) = model.active() else { return };
        // Whose unsold exobiology list a Clear on the Exobiology page clears, as the model keys its commanders.
        let cmdr_key = model.active.clone();
        let mut clear_exobio = None;
        let scroll = !matches!(self.page, Page::Dashboard | Page::Objectives | Page::Ask | Page::Exploration | Page::Logbook | Page::GalaxyMap | Page::Fleet | Page::Navigation | Page::Bindings | Page::Market);
        let page = self.page;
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
        let mut body = |ui: &mut Ui| match page {
            Page::Dashboard => {
                let memory = self.objectives.memory(&model);
                let active = memory.and_then(|memory| memory.objectives.iter().find(|objective| Some(objective.id) == memory.active));
                use pages::dashboard::{Access, Context};
                let access = if !self.objectives.is_bound(&model) { Access::Unbound }
                    else if self.objectives.issue().is_some() { Access::Unavailable }
                    else if self.objectives.busy() || memory.is_none() { Access::Loading }
                    else if self.objectives.read_only_notice().is_some() { Access::ReadOnly }
                    else { Access::Editable };
                let mut options = Vec::new();
                let guidance = active.and_then(|o| {
                    if memory?.has_current_mission(o.id) { return None; }
                    let plan = self.objectives.plan_input(&model,live)?.with_searches(&self.exo.search_evidence);
                    options = self.objective_ui.dashboard_options(o.id, plan);
                    self.objective_ui.cached_guidance(o.id, plan)
                });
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
                        if self.dashboard_question.is_empty() {
                            self.dashboard_question = "Which warnings are current?\nWhat did the cockpit report?\nKeep retained data separate.".into();
                        }
                    }
                    pages::dashboard::preview(context, self.overrides.tab.as_deref().map(|v| if v == "dashboard-r12-combat" { "dashboard-r4-warning" } else { v }), &mut self.dashboard_question)
                } else { context };
                let previous = self.settings.dashboard.clone();
                let connections = pages::dashboard::Connections {
                    request: self.nav.route_request(), ai: self.settings.ai.is_ready(),
                    feed: self.market.feed_state().map(|(online, rate)| if online { format!("Receiving · {rate}/min") } else { "Disconnected".to_owned() }),
                    sync: self.sync.any_enabled(), voice: self.settings.tts_enabled,
                    notices: self.notices.len(), save_failed: self.settings_save_failed,
                };
                let destination = pages::dashboard::render(
                    ui,
                    pages::dashboard::DashboardData {
                        gs, hidden_depots: &self.settings.colonisation.hidden, memory, live,
                        media: &self.game_media, planned: self.nav.planned.as_ref(),
                    },
                    &mut self.dashboard_question, context, &mut self.board, &mut self.settings.dashboard,
                    &mut self.assistant, &options, connections,
                );
                if previous != self.settings.dashboard { self.settings_dirty = Some(Instant::now()); }
                if std::mem::take(&mut self.board.reset_rail) { self.appearance.collapsed = None; }
                if let Some(destination) = destination {
                    match destination {
                        pages::dashboard::Action::Create | pages::dashboard::Action::Open(Page::Objectives) => {
                            self.narrow_conversation = false;
                            self.objective_ui.dashboard_entry(matches!(destination, pages::dashboard::Action::Create) && access == Access::Editable);
                            self.page = Page::Objectives;
                        }
                        pages::dashboard::Action::Open(destination) => self.page = destination,
                        pages::dashboard::Action::Ask(question) => {
                            use crate::assistant::mission::Target;
                            let target = active.filter(|_| !self.board.general).map_or(Target::Ask, |objective| Target::Objectives(Some(objective.id)));
                            ask_submission = Some((question, false, target));
                        }
                        pages::dashboard::Action::ToggleThread | pages::dashboard::Action::Voice | pages::dashboard::Action::General(_) => {}
                        pages::dashboard::Action::Review(id) => {
                            if memory.is_some_and(|m| m.objective(id).is_some()) {
                                self.objective_ui.select_for_review(id);
                                self.page = Page::Objectives;
                            }
                        }
                        pages::dashboard::Action::OpenConversation => {
                            self.objective_ui.show_active_conversation();
                            self.narrow_conversation = true;
                            self.page = Page::Objectives;
                        }
                    }
                }
            }
            Page::Objectives => {
                let memory = self.objectives.memory(&model);
                let objective = memory.and_then(|memory| self.objective_ui.conversation_objective(memory));
                let objective_id = objective.map(|objective| objective.id);
                let inspector = widgets::inspector_limit(ui.available_width(), 580.0, 420.0, 600.0);
                let narrow = inspector.is_none();
                if narrow {
                    ui.horizontal_wrapped(|ui| {
                        ui.selectable_value(&mut self.narrow_conversation, false, "Mission");
                        ui.selectable_value(&mut self.narrow_conversation, true, "Conversation");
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
                if if narrow { self.narrow_conversation } else { !self.objective_ui.conversation_hidden } {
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
                Some(pages::exobio::ExoAction::ClearUnsold(upto)) => clear_exobio = Some(upto),
                None => {}
            },
            Page::GalaxyMap => map_action = pages::galaxy_map::show(ui, gs, &mut self.map, &route),
            Page::Mining => {
                // Where to mine plans towards the end of the active route when no destination is typed.
                let route_end = match &self.nav.planned {
                    Some(p) => p.waypoints.last().map(|w| w.system.clone()),
                    None => gs.route_remaining().last().map(|h| h.star_system.clone()),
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
                if let Some((offer, from_commander)) = self.assistant.objective_offer(&model, now)
                    && (from_commander || memory_enabled)
                {
                    let ready = self.objectives.read_only_notice().is_none()
                        && self.objectives.local_snapshot(&model).is_some();
                    if let Some(accept) = pages::objectives::confirm_offer(ui, offer, ready, from_commander) {
                        use crate::objectives::Command;
                        let draft = offer.draft.clone();
                        let command = if from_commander {
                            accept.then_some(Command::CreateActive(draft))
                        } else {
                            Some(Command::DecideProposal { draft, accept })
                        };
                        if command.is_none_or(|command| self.objectives.submit(command, &self.core.model, &model)) {
                            self.assistant.dismiss_objective_offer();
                            if !from_commander {
                                self.objective_ui.proposal_submitted(accept);
                            }
                            if accept || !from_commander {
                                self.page = Page::Objectives;
                            }
                        }
                    }
                    ui.ctx().request_repaint_after(Duration::from_secs(1));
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
                match pages::ask::show(ui, &mut self.assistant, &mut self.ask_ui, &mut self.settings.ai, &self.game_media) {
                    pages::ask::AskAction::Ask { question, allow_expanded } => {
                        ask_submission = Some((question, allow_expanded, crate::assistant::mission::Target::Ask));
                    }
                    pages::ask::AskAction::Presentation(crate::presentation::Action::OpenObjective(id)) => {
                        if self.objectives.memory(&model).is_some_and(|memory| memory.objective(id).is_some()) {
                            self.objective_ui.select_for_review(id);
                            self.objective_ui.conversation_hidden = false;
                            self.narrow_conversation = false;
                            self.page = Page::Objectives;
                        }
                    }
                    pages::ask::AskAction::SettingsChanged => {
                        if self.assistant.sync_scope(&self.settings.ai, &model) {
                            self.ask_ui.input.clear();
                            self.dashboard_question.clear();
                            self.board = Default::default();
                        }
                        settings_changed = true;
                    }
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
                let (changed, goto) = pages::engineering::show(ui, gs, &mut self.eng, &mut self.settings.wishlist, &mut self.settings.engineering, &sources);
                settings_changed |= changed;
                market_goto = goto;
            }
            Page::Fleet => {
                if let Some(pages::fleet::FleetAction::PlotTo(s)) = pages::fleet::show(ui, gs, &mut self.fleet, &self.game_media, &self.spansh, self.rt.handle()) {
                    map_action = Some(pages::galaxy_map::MapAction::PlotTo(s));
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
                if let Some(pages::combat::CombatAction::PlotTo(s)) = pages::combat::show(ui, gs, self.market.db.as_ref(), feed, &mut self.combat) {
                    map_action = Some(pages::galaxy_map::MapAction::PlotTo(s));
                }
            }
            Page::Bgs => settings_changed |= pages::bgs::show(ui, gs, &mut self.settings.bgs),
            Page::Logbook => pages::logbook::show(ui, gs, &mut self.log, &self.core.index),
            Page::Statistics => pages::stats::show(ui, gs),
            Page::Settings | Page::Accounts => {}
            Page::Navigation => {
                settings_changed |=
                    pages::navigation::show(ui, gs, &mut self.nav, &mut self.settings.auto_copy_next_system, &mut self.settings.carrier, &self.spansh, self.market.db.as_ref(), self.rt.handle())
            }
            Page::Bindings | Page::Hud if crate::launch::local_only() => {
                widgets::footnote(ui, "Game files are unavailable in an isolated run.");
            }
            Page::Bindings => settings_changed |= pages::bindings::show(ui, &mut self.binds, &self.data_dir, &mut self.settings.game_dir),
            Page::Hud => {
                let s = &mut self.settings;
                // Running unless surely stopped: a calibration of the cockpit lights finishes only once the game has closed,
                // never on a journal that's merely quiet (`GameState::game_stopped`).
                settings_changed |= pages::hud::show(ui, &mut self.hud, &mut s.hud_themes, &mut s.game_dir, !gs.game_stopped(), (&gs.cmdr.game_version, &gs.cmdr.game_build), self.rt.handle());
            }
            Page::Market => {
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
        if let Some(pages::galaxy_map::MapAction::PlotTo(system)) = map_action {
            self.nav.to = system;
            self.nav.pick(pages::navigation::Planner::Exact);
            self.page = Page::Navigation;
        }
        match carrier_action {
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
        if let Some(route) = follow {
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
        if let (Some(upto), Some(cmdr)) = (clear_exobio, cmdr_key) {
            self.core.model.write().clear_exobio_unsold(&cmdr, upto);
            self.settings.exobio.clear(&cmdr, upto);
            settings_changed = true;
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
        let commander_ready = name.is_some();
        let isolated = crate::launch::local_only();
        let status = pages::accounts::StatusView {
            eddn_reception: self.market.eddn_reception(self.settings.accounts.eddn_listen, isolated),
            eddn_feed: if commander_ready { self.market.feed_summary().map(|(_, line)| line) } else { None },
            uplink: if commander_ready { self.sync.status() } else { Default::default() },
            commander_ready,
            live_upload_source: commander_ready && self.overrides.journal_dir.is_none() && self.shot.is_none(),
            journal_version,
        };
        let frontier_preview = self.shot.is_some() && self.overrides.tab.as_deref() == Some("r5-frontier");
        self.page_header(ui, "Accounts & Sync", "Frontier connection, market reception and sharing preferences");
        let changed = egui::ScrollArea::vertical().id_salt(("page", Page::Accounts as u8)).auto_shrink([false, false]).show(ui, |ui| {
            pages::accounts::show(ui, &mut self.settings.accounts, &mut self.accounts, name.as_deref(), &status, |ui| {
                self.frontier.show_accounts(ui, &self.core.model.read(), self.rt.handle(), frontier_preview);
            })
        }).inner;
        if changed {
            self.settings_dirty = Some(Instant::now());
            self.sync.apply(&self.settings.accounts);
            if commander_ready {
                self.market.set_listen(!isolated && self.settings.accounts.eddn_listen, self.rt.handle());
            }
        }
        if std::mem::take(&mut self.accounts.check_inara) && status.live_upload_source && !isolated {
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
            self.page_header(ui, "Settings", "Appearance and application controls");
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
        egui::ScrollArea::vertical().id_salt(("page", Page::Settings as u8, settings_page)).auto_shrink([false, false]).show(ui, |ui| {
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
                self.ask_ui.input.clear();
                self.dashboard_question.clear(); self.board = Default::default();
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
            self.settings.accounts.upload_consent.fill(false);
            self.settings.accounts.inara_profile_consent = false;
            self.sync.apply(&self.settings.accounts);
            self.market.set_watch_scope(None);
            self.retire_navigation_results();
            self.assistant.replace_source();
            self.frontier.retire_source();
            self.ask_ui.input.clear();
            self.dashboard_question.clear();
            self.board = Default::default();
            self.objective_ui = Default::default();
            self.narrow_conversation = false;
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
        self.nav = Default::default();
        self.log = Default::default();
        self.colo = Default::default();
        self.map = Default::default();
        self.exo.retire_commander_results();
        self.explo.retire_commander_results();
        self.mining_ui.find = Default::default();
        self.fleet.retire_commander_results();
        self.combat.retire_commander_results();
        self.eng.get_blueprint.retire_results();
        self.eng.get_list.retire_results();
        self.missions.get.retire_results();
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
    dot: Option<Color32>,
    tip: String,
    action: Option<CapAction>,
}

impl CapItem {
    fn new(text: String, color: Color32, strong: bool) -> Self {
        CapItem { text, color, strong, dot: None, tip: String::new(), action: None }
    }
    fn dot(mut self, c: Color32) -> Self {
        self.dot = Some(c);
        self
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
    let widths: Vec<f32> = items.iter().zip(&galleys).map(|(it, g)| g.size().x + if it.dot.is_some() { 14.0 } else { 0.0 }).collect();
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
        let mut tx = x;
        if let Some(d) = it.dot {
            p.circle_filled(egui::pos2(x + 4.0, rect.center().y), 4.0, d);
            tx += 14.0;
        }
        p.galley(egui::pos2(tx, rect.center().y - g.size().y / 2.0), g, it.color);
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
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), tip));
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

enum WorkspaceMenu { Group, Account, Context }

fn workspace_popup(ui: &Ui, trigger: &egui::Response, menu: WorkspaceMenu, content: impl FnOnce(&mut Ui)) {
    let id = trigger.id.with("workspace-popup");
    let was_open = egui::Popup::is_id_open(ui.ctx(), id);
    let popup = match menu {
        WorkspaceMenu::Group => egui::Popup::menu(trigger).align(egui::RectAlign::RIGHT_START),
        WorkspaceMenu::Account => egui::Popup::menu(trigger).align(egui::RectAlign::TOP_END),
        WorkspaceMenu::Context => egui::Popup::context_menu(trigger),
    };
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

fn group_heading(ui: &mut Ui, label: &str, glyph: &str) -> egui::Response {
    let (_, rect) = ui.allocate_space(Vec2::new(ui.available_width(), 30.0));
    let response = ui.interact(rect, ui.make_persistent_id(label), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    let painter = ui.painter();
    if response.has_focus() {
        painter.rect_stroke(rect, 8.0, Stroke::new(2.0, pal::focus()), egui::StrokeKind::Inside);
    }
    painter.text(rect.left_center() + Vec2::new(10.0, 0.0), Align2::LEFT_CENTER, label, display(12.0), pal::dim());
    painter.text(rect.right_center() - Vec2::new(11.0, 0.0), Align2::RIGHT_CENTER, glyph, egui::FontId::proportional(12.0), pal::faint());
    response
}

fn account_row(ui: &mut Ui, name: &str, selected: bool) -> egui::Response {
    let (_, rect) = ui.allocate_space(Vec2::new(ui.available_width(), 46.0));
    let response = ui.interact(rect, ui.make_persistent_id("commander-account"), Sense::click());
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, selected, "Accounts & sync"));
    let painter = ui.painter().with_clip_rect(rect);
    if selected || response.hovered() { painter.rect_filled(rect, 8.0, pal::card_hi()); }
    if response.has_focus() {
        painter.rect_stroke(rect, 8.0, Stroke::new(2.0, pal::focus()), egui::StrokeKind::Inside);
    }
    let at = rect.left_center() + Vec2::new(46.0, 0.0);
    let mut job = egui::text::LayoutJob::simple_singleline(name.to_owned(), display(14.0), pal::text());
    job.wrap.max_width = (rect.right() - at.x - 4.0).max(1.0);
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let galley = painter.layout_job(job);
    painter.galley(at - Vec2::new(0.0, 9.0 + galley.size().y / 2.0), galley, pal::text());
    painter.text(at + Vec2::new(0.0, 10.0), Align2::LEFT_CENTER, "Accounts & sync", egui::FontId::proportional(12.0), pal::faint());
    response
}

fn favorite_row(ui: &mut Ui, page: Page, selected: bool, wide: bool) -> egui::Response {
    ui.push_id(("favorite", page as u8), |ui| {
        nav_row(ui, page.icon(), page.label(), selected, wide)
    }).inner
}

fn nav_row(ui: &mut Ui, glyph: &str, label: &str, selected: bool, wide: bool) -> egui::Response {
    sidebar_row(ui, glyph, label, selected, wide, false, false)
}

fn sidebar_row(ui: &mut Ui, glyph: &str, label: &str, selected: bool, wide: bool, prominent: bool, compact: bool) -> egui::Response {
    let compact_label = (compact && wide).then(|| {
        let font = if selected { display(12.5) } else { egui::FontId::proportional(12.5) };
        ui.painter().layout(label.to_owned(), font, pal::text(), (ui.available_width() - 22.0).max(1.0))
    });
    let height = if compact {
        compact_label.as_ref().map_or(25.0, |label| (label.size().y + 4.0).max(25.0))
    } else if wide || prominent { 42.0 } else { 38.0 };
    let (_, rect) = ui.allocate_space(Vec2::new(ui.available_width(), height));
    let response = ui.interact(rect, ui.make_persistent_id((glyph, label)), Sense::click());
    response.widget_info(|| if prominent {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), label)
    } else {
        egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, ui.is_enabled(), selected, label)
    });
    if response.gained_focus() { response.scroll_to_me(None); }
    let painter = ui.painter();
    if selected || prominent || response.hovered() {
        painter.rect_filled(rect, 8.0, pal::card_hi());
    }
    if prominent {
        painter.rect_stroke(rect, 8.0, Stroke::new(1.0, pal::separator()), egui::StrokeKind::Inside);
    }
    if selected {
        let marker = Rect::from_center_size(rect.left_center() + Vec2::new(2.0, 0.0), Vec2::new(3.0, 20.0));
        painter.rect_filled(marker, 2.0, pal::accent());
    }
    if response.has_focus() {
        painter.rect_stroke(rect, 8.0, Stroke::new(2.0, pal::focus()), egui::StrokeKind::Inside);
    }
    let (position, alignment) = if wide {
        (rect.left_center() + Vec2::new(if compact { 4.0 } else { 13.0 }, 0.0), Align2::LEFT_CENTER)
    } else {
        (rect.center(), Align2::CENTER_CENTER)
    };
    painter.text(position, alignment, glyph, egui::FontId::proportional(if compact { 14.0 } else { 17.0 }), if selected { pal::text() } else { pal::dim() });
    if let Some(galley) = compact_label {
        let offset = Vec2::new(20.0, -galley.size().y / 2.0);
        painter.with_clip_rect(rect).galley(rect.left_center() + offset, galley, pal::text());
    } else if wide {
        let font = if selected || prominent { display(14.0) } else { egui::FontId::proportional(14.0) };
        painter.with_clip_rect(rect).text(rect.left_center() + Vec2::new(42.0, 0.0), Align2::LEFT_CENTER, label, font, pal::text());
        if prominent {
            painter.text(rect.right_center() - Vec2::new(12.0, 0.0), Align2::RIGHT_CENTER,
                icon::ARROW_RIGHT, egui::FontId::proportional(14.0), pal::dim());
        }
    }
    response.on_hover_text(label)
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
            self.frontier.tick(&model, source.as_deref(), ctx, self.rt.handle());
            let epoch = self.objectives.scope_epoch();
            if let Some(delay) = self.objectives.tick(source.as_deref(), &self.core.model, &model, Instant::now()) {
                ctx.request_repaint_after(delay);
            }
            self.sync_navigation_scope(&model);
            let live = self.live_run() && game_live(source.is_some(), last_live, model.active());
            self.exo.update_search_evidence(&model, crate::objectives::assessment::AssessmentEvidence::capture(&model, live));
            let evidence = crate::objectives::assessment::AssessmentEvidence::capture(&model, live);
            let station_key = self.objectives.local_snapshot(&model).and_then(|(memory, _)| memory.active)
                .and_then(|_| crate::pages::exobio::evidence::Scope::capture(&model, evidence))
                .zip(model.active()).filter(|(_, g)| g.journal_arrival_in_session && !g.location.hyperspace && g.location.system_address != 0)
                .map(|(scope, g)| (scope, g.location.system_address, g.location.last_arrival));
            self.exo.search_evidence.update_outlets(ctx, station_key, model.active().and_then(|g| g.location.star_pos), self.market.db.as_ref());
            if live && !crate::launch::local_only()
                && let Some(snapshot) = self.objectives.local_snapshot(&model)
                && snapshot.0.active.is_some_and(|id| !snapshot.0.has_current_mission(id))
                && let Some(game) = model.active()
            {
                self.exo.discover_opportunity(ctx, self.rt.handle(), &self.spansh, game, &model, snapshot);
            }
            self.objectives.refresh_recovery(&model, live, &self.exo.search_evidence);
            if epoch != self.objectives.scope_epoch() {
                let conversation_hidden = self.objective_ui.conversation_hidden;
                self.objective_ui = Default::default();
                self.objective_ui.conversation_hidden = conversation_hidden;
                self.assistant.invalidate_native_memory();
                self.assistant.retire_objective_context();
            }
            if let Some(gs) = model.active() {
                self.nav.sync_carrier_selection(gs, self.settings.carrier, nexus_journal::Timestamp::now());
            }
            if self.assistant.sync_scope(&self.settings.ai, &model) {
                self.ask_ui.input.clear();
                self.dashboard_question.clear();
                self.board = Default::default();
            }
            self.assistant.retire_if_game_context_changed(&model, self.nav.route_revision);
            let mut research_tools = agent_tools(&self.core, self.market.db.clone(), self.rt.handle(), &self.spansh);
            research_tools.caller = crate::ai_tools::Caller::LocalAsk;
            research_tools.budget = 5_000;
            research_tools.frontier = Some(self.frontier.cache());
            let regional = (live && !crate::launch::local_only()).then(|| self.exo.regional_request()).flatten();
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
            self.assistant.poll();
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
        let (phase_live, last_live) = {
            let status = self.core.status.read();
            (matches!(status.phase, Phase::Live), status.last_live)
        };
        let requests = {
            let model = self.core.model.read();
            let gs = model.active();
            // The journal is followed live and the game is running (as the page header's "Live" says).
            let live = game_live(phase_live, last_live, gs);
            let src = crate::overlay::Sources {
                // A finished tour hands over to the in-game route, as on Navigation and for the clipboard.
                route: self.nav.planned.as_ref().filter(|p| !p.complete()),
                objective: self.assistant.executive.overlay_for(&model, live),
                pins: &self.settings.market.pins,
                mining: &self.settings.mining,
                auto_copy: !crate::launch::local_only() && self.settings.auto_copy_next_system,
                high_value: self.settings.high_value_threshold,
                now: nexus_journal::Timestamp::now().0,
            };
            self.overlay.logic(ctx, gs, &src, &mut self.settings.overlay, live)
        };
        if requests.prefs_changed {
            self.settings_dirty = Some(Instant::now());
        }
        if let Some(page) = requests.open {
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
        let expandable = shell_capacity(width, Some(false)).0 == 254.0;
        let wide = nav == 254.0;
        if wide {
            self.drawer_open = false;
        }
        if ctx.memory(|m| m.top_modal_layer().is_none())
            && ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::K)) {
            self.drawer_open = !wide;
            self.focus_directory = true;
        }
        if !narrow {
            egui::Panel::left("nav")
                .exact_size(nav)
                .resizable(false)
                .show_separator_line(false)
                .frame(Frame::new().fill(pal::sidebar()))
                .show(ui, |ui| self.sidebar(ui, wide, false, expandable));
        }
        egui::CentralPanel::default()
            .frame(Frame::new().fill(pal::window()).inner_margin(Margin { left, right, top: 0, bottom: 0 }))
            .show(ui, |ui| {
                if narrow {
                    let button = widgets::button(ui, "Navigation");
                    if button.clicked() { self.drawer_open = true; }
                    self.drawer_trigger = Some(button.id);
                }
                self.content(ui);
            });
        if self.drawer_open {
            let id = egui::Id::new("navigation-drawer");
            let size = Vec2::new(254.0_f32.min(width), ctx.content_rect().height());
            let drawer = egui::Modal::new(id)
                .area(egui::Modal::default_area(id).anchor(Align2::LEFT_TOP, Vec2::ZERO))
                .frame(Frame::new().fill(pal::sidebar())).show(&ctx, |ui| {
                    ui.set_min_size(size);
                    ui.set_max_size(size);
                    self.sidebar(ui, true, true, false);
                });
            if drawer.should_close() || !self.drawer_open {
                self.drawer_open = false;
                self.workspace_search.clear();
                self.workspace_match = 0;
                self.focus_directory = false;
                self.restore_navigation_focus = true;
                ctx.request_repaint();
            }
        } else if self.restore_navigation_focus {
            // egui blocks interaction below the previous frame's modal layer.
            let drawer_layer = egui::Id::new("navigation-drawer");
            if ctx.memory(|m| m.top_modal_layer().is_none_or(|layer| layer.id != drawer_layer)) {
                if let Some(trigger) = self.drawer_trigger.take() {
                    ctx.memory_mut(|m| m.request_focus(trigger));
                }
                self.restore_navigation_focus = false;
            } else {
                ctx.request_repaint();
            }
        }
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



/// Make room for navigation gradually in the gutters before changing modes.
/// Keep the body at least as wide on the first expanded frame as on the last rail frame.
fn shell_capacity(width: f32, collapsed: Option<bool>) -> (f32, i8, i8) {
    const BODY: f32 = 1400.0;
    // R6 minimum usable workspace widths after both gutters and navigation.
    const RAIL_BODY: f32 = 692.0;
    const EXPANDED_BODY: f32 = 814.0;
    let expanded_min = if collapsed == Some(false) { EXPANDED_BODY } else { BODY };
    let (nav, limit) = if width - 76.0 - 32.0 < RAIL_BODY {
        (0.0, RAIL_BODY)
    } else if collapsed != Some(true) && width - 254.0 - 32.0 < expanded_min {
        (76.0, expanded_min)
    } else if collapsed == Some(true) {
        (76.0, BODY + 178.0)
    } else {
        (254.0, BODY)
    };
    let transitioning = nav == 0.0 || (nav == 76.0 && collapsed != Some(true));
    let total = (width - nav - limit).floor().clamp(32.0, if transitioning { 210.0 } else { 96.0 }) as u8;
    (nav, (total / 2) as i8, total.div_ceil(2) as i8)
}


#[test]
fn design_02a_r6_navigation_preserves_body_and_preferences() {
    for preference in [None, Some(false), Some(true)] {
        let mut last = 0.0;
        for width in 720..=2048 {
            let (nav, left, right) = shell_capacity(width as f32, preference);
            let body = width as f32 - nav - f32::from(left) - f32::from(right);
            assert!(body >= last, "{preference:?} at {width}");
            if width >= 1100 && let Some(collapsed) = preference {
                assert_eq!(nav, if collapsed { 76.0 } else { 254.0 });
            }
            last = body;
        }
    }
}

#[cfg(test)]
#[path = "shell_tests.rs"]
mod shell_tests;


#[cfg(test)]
#[test]
fn dashboard_favorites_are_independent_navigation_targets() {
    use crate::interaction::Screen;
    let mut screen = Screen::new(254., 170.);
    for &page in Page::GROUPS.iter().flat_map(|(_, group)| group.iter()) {
        let favorite = std::cell::Cell::new(Rect::NOTHING);
        let ordinary = std::cell::Cell::new(Rect::NOTHING);
        let selected = std::cell::Cell::new(None);
        let mut draw = |ui: &mut Ui| {
            let a = favorite_row(ui, page, false, true);
            let b = nav_row(ui, page.icon(), page.label(), false, true);
            assert_ne!(a.id, b.id);
            favorite.set(a.rect);
            ordinary.set(b.rect);
            if a.clicked() { selected.set(Some((page, true))); }
            if b.clicked() { selected.set(Some((page, false))); }
        };
        screen.settle(&mut draw);
        screen.click_at(favorite.get().center(), &mut draw);
        assert_eq!(selected.take(), Some((page, true)));
        screen.click_at(ordinary.get().center(), &mut draw);
        assert_eq!(selected.take(), Some((page, false)));
    }
}
