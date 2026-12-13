//! First-run welcome: what Praetorium found, and the few choices that matter. A centred sheet, as
//! a Mac app shows on first launch.

use crate::settings::Settings;
use crate::sync::{Approval, UploadService};
use crate::theme::{bold, pal, size};
use crate::widgets::{self, group};
use egui::{Align2, CornerRadius, RichText, Sense, Ui, Vec2};
use egui_phosphor::regular as icon;
use nexus_model::GameState;

pub enum WelcomeResult {
    Open,
    Done,
    GoToAccounts,
}

pub fn show(ctx: &egui::Context, settings: &mut Settings, gs: Option<&GameState>, journal_files: usize) -> WelcomeResult {
    let mut result = WelcomeResult::Open;
    egui::Modal::new(egui::Id::new("welcome")).frame(egui::Frame::new().fill(pal::sidebar()).corner_radius(CornerRadius::same(16)).inner_margin(egui::Margin::same(28))).show(ctx, |ui: &mut Ui| {
        ui.set_width((ctx.content_rect().width() - 72.0).clamp(1.0, 540.0));
        egui::ScrollArea::vertical().id_salt("sheet-body")
            .max_height((ctx.content_rect().height() - 72.0 - 48.0).max(48.0))
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    // The app icon, large.
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(72.0), Sense::hover());
                    ui.painter().rect_filled(rect, CornerRadius::same(18), pal::accent());
                    ui.painter().text(rect.center(), Align2::CENTER_CENTER, icon::DIAMOND, egui::FontId::proportional(42.0), pal::on_accent());
                    ui.add_space(12.0);
                    ui.label(RichText::new("Welcome to Praetorium").font(bold(size::TITLE)).color(pal::text()));
                    ui.add_space(4.0);
                    let line = match gs {
                        Some(gs) => format!(
                            "o7 CMDR {}. Found {} journal files: {} jumps, {} systems, {} ships{}.",
                            gs.cmdr.name,
                            journal_files,
                            gs.history.jumps.len(),
                            gs.history.visited_count(),
                            gs.fleet.ships.len(),
                            if gs.carrier.owned() { format!(" and your carrier {}", gs.carrier.name) } else { String::new() }
                        ),
                        None => "No commander found in the journal folder yet. Start the game and Praetorium picks everything up live.".to_string(),
                    };
                    ui.add(egui::Label::new(RichText::new(line).size(size::CALLOUT).color(pal::dim())).wrap().halign(egui::Align::Center));
                });
                ui.add_space(18.0);
                group(ui, |g| {
                    g.switch(&mut settings.tts_enabled, "Speak important alerts", "High-value bodies, sample spacing, fuel, interdictions…");
                    g.switch(&mut settings.accounts.eddn_listen, "Receive the live market feed", "Fresh prices from every commander, in real time.");
                    let upload_help = if crate::launch::isolated() {
                        "Saved preference. Uploads are disabled in isolated mode."
                    } else if UploadService::Eddn.approval() != Approval::Approved {
                        "Saved preference. EDDN sharing awaits Praetorium owner approval."
                    } else {
                        "Saved preference. Give consent in Accounts & sync before sharing."
                    };
                    g.switch(&mut settings.accounts.eddn_upload, "Save my EDDN sharing preference", upload_help);
                    g.switch(&mut settings.auto_copy_next_system, "Copy the next system after each jump", "Paste it straight into the galaxy map.");
                });
                widgets::footnote(ui, "You can change any of this later in Settings and Accounts & sync.");
                ui.add_space(18.0);
            });
        ui.horizontal_wrapped(|ui| {
            if widgets::button(ui, &format!("{} Accounts & sync", icon::PLUGS_CONNECTED)).clicked() {
                result = WelcomeResult::GoToAccounts;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::primary_button(ui, "Let's fly").clicked() {
                    result = WelcomeResult::Done;
                }
            });
        });
    });
    result
}
