use super::*;
use crate::market::MarketService;
use std::thread::JoinHandle;

pub struct Startup {
    launched: Instant,
    status: Option<std::fs::File>,
    worker: Option<JoinHandle<MarketService>>,
    finish: Option<Box<dyn FnOnce(&eframe::Frame, MarketService) -> NexusApp>>,
    app: Option<Box<NexusApp>>,
    presented: bool,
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
        let worker = std::thread::spawn(move || {
            let start = Instant::now();
            tracing::info!(
                launch_ms = launched.elapsed().as_millis(),
                "opening galaxy database"
            );
            let market = MarketService::open(&dir, &wake);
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
            launched,
            status,
            worker: Some(worker),
            finish: Some(Box::new(finish)),
            app: None,
            presented: false,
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
            if !self.ready {
                self.ready = true;
                self.mark(1);
                tracing::info!(
                    launch_ms = self.launched.elapsed().as_millis(),
                    "first workspace frame"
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
                    ui.label(format!("Opening the local galaxy database · {} s", self.launched.elapsed().as_secs()));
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
