//! First-run setup. Preferences never grant sharing consent.

use crate::credits;
use crate::settings::Settings;
use crate::sync::{Approval, UploadService};
use crate::theme::{bold, pal, size};
use crate::widgets::{self, group};
use egui::{Align, Layout, RichText, Ui};
use egui_phosphor::regular as icon;
use nexus_model::GameState;

pub enum WelcomeResult {
    Open,
    Done,
    GoToAccounts,
}

pub fn show(ctx: &egui::Context, settings: &mut Settings, gs: Option<&GameState>, journal_files: usize, emblem: egui::TextureId) -> WelcomeResult {
    let mut result = WelcomeResult::Open;
    egui::Modal::new(egui::Id::new("welcome")).frame(credits::frame()).show(ctx, |ui: &mut Ui| {
        ui.set_width((ctx.content_rect().width() - 68.0).clamp(1.0, 610.0));
        let accounts = format!("{} Accounts & sync", icon::PLUGS_CONNECTED);
        let compact = ui.available_width() < credits::action_width(ui, &[&accounts, "Credits & licenses", "Let's fly"]);
        let footer = if compact { 106.0 } else { 64.0 };
        egui::ScrollArea::vertical().id_salt("sheet-body")
            .max_height((ctx.content_rect().height() - 68.0 - footer).clamp(48.0, 620.0))
            .show(ui, |ui| {
                credits::brand(ui, emblem);
                ui.add_space(4.0);
                credits::introduction(ui);
                ui.add_space(6.0);
                ui.label(RichText::new("Welcome, Commander").font(bold(size::TITLE3)).color(pal::text()));
                let line = match gs {
                    Some(gs) => {
                        let count = |n: usize, unit: &str| format!("{n} {unit}{}", if n == 1 { "" } else { "s" });
                        let carrier = if gs.carrier.owned() { format!(" and your carrier {}", gs.carrier.name) } else { String::new() };
                        format!("o7 CMDR {}. Found {} with {}, {} and {}{carrier}.",
                            gs.cmdr.name, count(journal_files, "journal file"), count(gs.history.jumps.len(), "jump"),
                            count(gs.history.visited_count(), "system"), count(gs.fleet.ships.len(), "ship"))
                    }
                    None if journal_files > 0 => "Journals found. Waiting for the game to identify the active commander.".into(),
                    None => "No commander found in the journal folder yet. Start the game and Praetorium picks everything up live.".to_string(),
                };
                ui.add(egui::Label::new(RichText::new(line).size(size::CALLOUT).color(pal::dim())).wrap());
                ui.add_space(6.0);
                group(ui, |g| {
                    g.switch(&mut settings.tts_enabled, "Speak important alerts", "High-value bodies, sample spacing, fuel, interdictions…");
                    let feed_help = if crate::launch::isolated() {
                        "Saved preference. Live market reception is disabled in local-only mode."
                    } else {
                        "Receive current prices shared by other commanders through EDDN."
                    };
                    g.switch(&mut settings.accounts.eddn_listen, "Receive the live market feed", feed_help);
                    let upload_help = if crate::launch::isolated() {
                        "Saved preference. Uploads are disabled in local-only mode."
                    } else if UploadService::Eddn.approval() != Approval::Approved {
                        "Saved preference. EDDN sharing awaits Praetorium owner approval."
                    } else {
                        "Saved preference. Give consent in Accounts & sync before sharing."
                    };
                    g.switch(&mut settings.accounts.eddn_upload, "Save my EDDN sharing preference", upload_help);
                    g.switch(&mut settings.auto_copy_next_system, "Copy the next system after each jump", "Paste it straight into the galaxy map.");
                });
                widgets::footnote(ui, "You can change any of this later in Settings and Accounts & sync.");
                ui.add_space(5.0);
                credits::entry(ui, "Original application", credits::FOUNDATION);
                credits::community(ui);
                ui.add_space(4.0);
            });
        ui.separator();
        if compact { credits::access(ui); }
        ui.horizontal(|ui| {
            if !compact { credits::access(ui); }
            if widgets::button(ui, &accounts).clicked() { result = WelcomeResult::GoToAccounts; }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if widgets::primary_button(ui, "Let's fly").clicked() { result = WelcomeResult::Done; }
            });
        });
    });
    result
}
