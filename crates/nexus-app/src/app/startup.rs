use super::*;
use crate::market::MarketService;
use std::thread::JoinHandle;

pub struct Startup {
    stage: std::sync::Arc<parking_lot::Mutex<&'static str>>,
    launched: Instant,
    status: Option<std::fs::File>,
    worker: Option<JoinHandle<MarketService>>,
    finish: Option<Box<dyn FnOnce(&eframe::Frame, MarketService) -> NexusApp>>,
    app: Option<Box<NexusApp>>,
    presented: bool,
    workspace: bool,
    ready: bool,
}

impl Startup {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        data_dir: PathBuf,
        start_page: Option<Page>,
        shot: Option<ScreenshotJob>,
        ov: Overrides,
        owns_profile: bool,
        launched: Instant,
        status: Option<std::fs::File>,
    ) -> Self {
        let ctx = cc.egui_ctx.clone();
        crate::theme::install(&ctx);
        let appearance = ov
            .shot_appearance
            .or_else(|| cc.storage.and_then(|s| eframe::get_value(s, "appearance")))
            .unwrap_or_default();
        crate::theme::apply(&ctx, appearance);
        crate::gpu::watch(cc.wgpu_render_state.as_ref());
        let dir = data_dir.clone();
        let wake = ctx.clone();
        let stage = std::sync::Arc::new(parking_lot::Mutex::new("Starting local services"));
        let report = stage.clone();
        let worker = std::thread::spawn(move || {
            let start = Instant::now();
            tracing::info!(
                launch_ms = launched.elapsed().as_millis(),
                "opening galaxy database"
            );
            let market = MarketService::open_reporting(&dir, &wake, |phase| {
                *report.lock() = phase;
                tracing::info!(
                    phase,
                    elapsed_ms = start.elapsed().as_millis(),
                    "galaxy startup"
                );
                wake.request_repaint();
            });
            tracing::info!(
                open_ms = start.elapsed().as_millis(),
                available = market.db.is_some(),
                "finished galaxy initialization"
            );
            market
        });
        let finish = move |frame: &eframe::Frame, market| {
            NexusApp::finish_startup(
                ctx,
                frame.storage(),
                data_dir,
                start_page,
                shot,
                ov,
                owns_profile,
                market,
            )
        };
        Self {
            stage,
            launched,
            status,
            worker: Some(worker),
            finish: Some(Box::new(finish)),
            app: None,
            presented: false,
            workspace: false,
            ready: false,
        }
    }

    fn mark(&self, phase: u64) {
        if let Some(file) = &self.status
            && let Err(error) = file.set_len(phase)
        {
            tracing::warn!(%error, "instance status unavailable");
        }
    }
}

impl eframe::App for Startup {
    fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        if self.presented && self.worker.as_ref().is_some_and(JoinHandle::is_finished) {
            if let Ok(market) = self.worker.take().unwrap().join() {
                let start = Instant::now();
                self.app = Some(Box::new(self.finish.take().unwrap()(frame, market)));
                tracing::info!(
                    services_ms = start.elapsed().as_millis(),
                    "workspace initialized"
                );
            } else {
                self.mark(3);
                tracing::error!("database startup worker stopped");
            }
        }
        if let Some(app) = &mut self.app {
            app.logic(ctx, frame);
        }
    }

    fn ui(&mut self, ui: &mut Ui, frame: &mut eframe::Frame) {
        if let Some(app) = &mut self.app {
            app.ui(ui, frame);
            let phase = app.core.status.read().phase.clone();
            if !self.workspace {
                self.workspace = true;
                tracing::info!(
                    launch_ms = self.launched.elapsed().as_millis(),
                    "first workspace frame"
                );
            }
            if !self.ready && matches!(phase, Phase::Live | Phase::Error(_)) {
                self.ready = true;
                let live = matches!(phase, Phase::Live);
                self.mark(if live { 1 } else { 4 });
                tracing::info!(
                    launch_ms = self.launched.elapsed().as_millis(),
                    live,
                    "journal initialization finished"
                );
            }
            return;
        }
        if !self.presented {
            self.presented = true;
            tracing::info!(
                launch_ms = self.launched.elapsed().as_millis(),
                "first startup frame"
            );
        }
        egui::CentralPanel::default().show(ui, |ui| {
            ui.add_space(ui.available_height() * 0.36);
            ui.vertical_centered(|ui| {
                ui.heading("Praetorium");
                if self.worker.is_none() {
                    ui.label("Database initialization stopped. Close Praetorium and check the log.");
                } else {
                    ui.spinner();
                    ui.label(format!("{} · {} s", *self.stage.lock(), self.launched.elapsed().as_secs()));
                    ui.label("SQLite checks and station indexing can take time. Leave database files in place.");
                    ui.ctx().request_repaint_after(Duration::from_millis(150));
                }
            });
        });
    }

    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        [0.0; 4]
    }
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        if let Some(app) = &mut self.app {
            app.save(storage);
        }
    }
    fn on_exit(&mut self) {
        self.mark(2);
        if let Some(app) = &mut self.app {
            app.on_exit();
        }
        // Keep the profile lock through SQLite shutdown even on an early close.
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

#[test]
fn startup_paints_progress_before_join_and_keeps_lock() {
    use eframe::App;
    let dir = std::env::temp_dir().join(format!(
        "startup-view-{}-{}",
        std::process::id(),
        nexus_journal::Timestamp::now().0
    ));
    std::fs::create_dir(&dir).unwrap();
    let mut screen = crate::interaction::Screen::new(900., 540.);
    let cc = eframe::CreationContext::_new_kittest(screen.ctx.clone());
    let mut frame = eframe::Frame::_new_kittest();
    let mut boot = Startup::new(
        &cc,
        dir.clone(),
        None,
        None,
        Overrides::default(),
        false,
        Instant::now(),
        crate::single_instance(&dir, false),
    );
    boot.logic(&screen.ctx, &mut frame);
    assert!(!boot.ready && boot.worker.is_some());
    screen.frame(vec![], |ui| boot.ui(ui, &mut frame));
    assert!(screen.find("SQLite checks").is_some());
    assert!(crate::single_instance(&dir, false).is_none());
    let market = boot.worker.take().unwrap().join().unwrap();
    assert!(market.db.is_some());
    assert_eq!(*boot.stage.lock(), "Starting galaxy writer");
    drop(market);
    boot.on_exit();
    assert_eq!(boot.status.as_ref().unwrap().metadata().unwrap().len(), 2);
}
