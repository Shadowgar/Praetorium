//! Local attribution inventory. Only public names and public repository documents belong here.
//! Keep incorporated material separate from software studied for possible future work.
use crate::theme::{bold, display, pal, size};
use crate::widgets;
use egui::{Align, Frame, Id, Layout, RichText, TextureId, Ui, Vec2};

pub const HISTORY: &str = include_str!("../../../docs/UPSTREAM-ACKNOWLEDGMENTS.md");
pub const FOUNDATION: &str = "Praetorium builds on Elite Nexus, the original application by CMDR Alka Uruskan and its contributors.";
const COMMUNITY: &str = "EDCD, EDEngineer and EDDiscovery help identify ships, modules and materials. Spansh supplies route and market services. Thank you to the commanders who share observations and test community tools.";

const SOURCES: &[(&str, &str)] = &[
    ("Original application", crate::identity::ATTRIBUTION),
    ("Game and media", "Elite Dangerous is a trademark of Frontier Developments plc. Praetorium uses Elite Dangerous imagery owned by Frontier Developments plc under its noncommercial media rules. See Game media under Licenses for original sources, hashes and usage restrictions. The code license does not cover the images. Praetorium is unofficial and has no Frontier endorsement."),
    ("Inherited code", "Elite Nexus supplied the journal reader, game model, desktop views, integrations, assistant and local MCP interface. Praetorium continues this work independently under GPL v3 or later, without warranty."),
    ("Adapted components", "Thanks to CMDR Alka Uruskan and Elite Nexus contributors for scan alerts, market demand and database improvements, journal history and ship measurements. Thanks to Umut Piynar for Dashboard and Fleet layout fixes."),
    ("Community data", "EDCD/FDevIDs supplies game identifiers. EDCD coriolis-data supplies hull, module and engineering figures. EDEngineer by msarilar and EDDiscovery’s EliteDangerousCore inform recipes, engineers, upgrades and jump calculations. EDDiscovery data was transcribed without linking its code."),
    ("Reference material", "Richard Buckle’s EDRefCard informed binding names and groups. jixxed’s journal schemas document game events. EDCD’s EDDN schemas support test validation. EDSY and Coriolis support build exchange. EDSY’s dataset is not bundled."),
    ("Cockpit presets", "HUD colours by CMDR Uncertain, CMDR Mordu, CMDR Diomedian, CMDR Alex Traut, Arkku and Prima Games. Thanks to Arkku for the HUD colour editor and CMDR Morbad for Odyssey glare settings."),
    ("External services", "Frontier Companion API, Spansh, EDDN, EDSM, Inara and EDAstro have separate access and sharing rules. Spansh also provides station data for optional import. See Accounts & sync for actual availability and consent. EDGalaxyData archived footfall lookup remains unavailable."),
    ("Optional tools", "Google Gemini, OpenAI, Anthropic Claude, local models and compatible endpoints depend on configuration and authorization. Cockpit lighting can use bo3b’s 3Dmigoto, obtained separately. XSOverlay supports optional local overlay delivery."),
    ("Interface and runtime", "Inter by Rasmus Andersson, Phosphor Icons via egui-phosphor and egui’s fallback fonts. Rust, egui, eframe, wgpu and Tokio power the application. SQLite via rusqlite stores local records. zeromq (zmq.rs), reqwest, rustls and aws-lc-rs support networking."),
];

const RESEARCH: &[(&str, &str)] = &[
    ("Exploration and exobiology", "StratumFinder, EDEXO, ED Outrider, EDMC BioScan, BioInsights, SrvSurvey, Elite Observatory Core, EDScout, ED-System-Search, OD Explorer, EDDiscovery, EDSM and EDAstro."),
    ("Shipbuilding and engineering", "EDSY, Coriolis, EDEngineer, ED Odyssey Materials Helper, FleetFinder, Ship Anatomy, ED-Board and Elite Materials."),
    ("Trade and carriers", "Trade Dangerous, CATS, Elite Warboard, EDMarketConnector, Raven Colonial, ravencolonial_edmc, Elite Dangerous Carrier Trader (EDCT) and Pilots Trade Network’s BoozeBot and EDStockTraderProject."),
    ("Mining", "EliteMining, EDMC Mining Analytics, Elite Dangerous Surface Mining Tool, ED Merit Miner (EDPM) and E:D Tools / Miner’s Tool."),
    ("Colonisation", "Raven Colonial, EDRavenColonialAgent, ED Colonisation Assistant (EDColonisationAsst), ED Colonise, ED Colonisation Planner & Solver, Radio Raxxla, DaftMav’s construction spreadsheet, gaborauth/ed-colonisation-planner, rlry1111/edcolonisationplanner and pequalsnp/ed-colonization-reporter."),
    ("Combat and missions", "ODMissionStacker, EDMC-Massacres, EDCarnage, EDMD, ED Recon, elite-dangerous-pve-systems, ED-MMA, EDMMC and the Anti-Xeno Initiative."),
    ("Odyssey operations", "Odyssey Site Maps, Odyssey Map Guide (Quizengine/OMG), FleetFinder, E:D Black Box and ED Odyssey Materials Helper."),
    ("Powerplay and factions", "BGS-Tally, EliteBGS, BGS Advisor, EliteFactionTracker, EliteMeritTracker, Powerplay Assistant, EDPowerPlay and the BGS science community."),
    ("Guardian and Thargoid research", "Canonn Research Group, EDMC-Canonn, Canonn-Discord, GR-RuinsComboMap, Silverback Research Institute, Elite Cheat Sheet and the Anti-Xeno Initiative."),
    ("Passengers, rescue and tourism", "Fuel Rats, Hull Seals, Pilots Trade Network, Deep Space Network, Elite Dangerous Cougar Display, Sirius Corporation, Roguey and community passenger guides."),
    ("Training and reference", "New Pilots Initiative (NEWP), Elite Dangerous Field Manual, EDRefCard, NEWP Keybind Viewer, NEWP Carrier Calculator, EDCodeX, Journal Limpet, Frontier’s guides and forums, community instructors and the Elite Dangerous Wiki."),
    ("Assistants, telemetry and devices", "EDDI, EDCoPilot, COVAS:NEXT, EDGPT, EliteIntel, ed-assist, EliteAPI, ed-journal, Elite Dangerous 3rd Party SDK, Voxta’s Elite Dangerous module, HCS VoicePacks, VoiceAttack and Elite VR Cockpit."),
];

// Include the original documents verbatim. Do not maintain edited copies of legal notices.
const DOCUMENTS: &[(&str, &str)] = &[
    ("GNU GPL v3", include_str!("../../../LICENSE")),
    ("Additional terms", include_str!("../../../LICENSE-ADDITIONAL-TERMS.md")),
    ("Naming policy", include_str!("../../../NAME-POLICY.md")),
    ("Licensing and origin", include_str!("../../../docs/LICENSING.md")),
    ("Third-party notices", include_str!("../../../NOTICE.md")),
    ("Third-party licenses", include_str!("../../../docs/THIRD-PARTY-LICENSES.txt")),
    ("Inter font license", include_str!("../../../data/fonts/inter/LICENSE.txt")),
    ("Journal schema license", include_str!("../../../data/journal-schemas/LICENSE")),
    ("EDDN schema license", include_str!("../../../docs/research/eddn-schemas/LICENSE")),
    ("Game media", include_str!("../../../assets/game-media/README.md")),
    ("FDevIDs", include_str!("../../../data/fdevids/SOURCE.txt")),
    ("Coriolis", include_str!("../../../data/coriolis/SOURCE.txt")),
    ("EDEngineer", include_str!("../../../data/engineering/edengineer/SOURCE.txt")),
    ("EDDiscovery", include_str!("../../../data/engineering/eddiscovery-src/SOURCE.txt")),
    ("Engineering conversions", include_str!("../../../data/engineering/nexus/SOURCE.txt")),
    ("Journal schemas", include_str!("../../../data/journal-schemas/SOURCE.txt")),
    ("Inter font source", include_str!("../../../data/fonts/inter/SOURCE.txt")),
    ("Historical acknowledgments", HISTORY),
];

pub fn action_width(ui: &Ui, labels: &[&str]) -> f32 {
    let font = display(size::CALLOUT);
    labels.iter().map(|text| widgets::line_width(ui, text, font.clone()) + 2.0 * ui.spacing().button_padding.x)
        .sum::<f32>() + ui.spacing().item_spacing.x * labels.len() as f32
}

pub fn frame() -> Frame {
    Frame::new().fill(pal::window()).corner_radius(16).inner_margin(22)
        .stroke(egui::Stroke::new(1.0, pal::separator()))
}

pub fn brand(ui: &mut Ui, emblem: TextureId) {
    ui.horizontal(|ui| {
        ui.image((emblem, Vec2::splat(54.0)));
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 3.0;
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(crate::identity::NAME).font(bold(26.0)).color(pal::text()));
                ui.label(RichText::new(env!("CARGO_PKG_VERSION")).font(display(size::FOOTNOTE)).color(pal::accent()));
            });
            ui.label(RichText::new("Your intelligent command platform for Elite Dangerous").color(pal::dim()));
        });
    });
}

pub fn introduction(ui: &mut Ui) {
    ui.add(egui::Label::new("Ask questions, plan objectives and track progress in one place. Praetorium uses your journal to guide your next decision.").wrap());
}

pub fn entry(ui: &mut Ui, title: &str, text: &str) {
    ui.label(RichText::new(title).font(display(size::BODY)).color(pal::text()));
    ui.add(egui::Label::new(RichText::new(text).size(size::CALLOUT).color(pal::dim())).wrap());
}

pub fn community(ui: &mut Ui) {
    entry(ui, "Community data and services", COMMUNITY);
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Hash)]
enum Section {
    #[default]
    Sources,
    People,
    Research,
    Licenses,
    Document(usize),
}

fn reader() -> Id { Id::new("praetorium-credits") }

pub fn open(ctx: &egui::Context) {
    ctx.data_mut(|d| d.insert_temp(reader(), Section::Sources));
}

pub fn access(ui: &mut Ui) {
    if widgets::button(ui, "Credits & licenses").clicked() {
        open(ui.ctx());
    }
}

fn articles(ui: &mut Ui, entries: &[(&str, &str)]) {
    for &(title, text) in entries {
        ui.add_space(5.0);
        entry(ui, title, text);
    }
}

// Readable paragraphs from the historical list. Preserve the unedited source
// (including every link) in Documents alongside the license texts.
fn history(ui: &mut Ui) {
    static PARAGRAPHS: std::sync::LazyLock<Vec<(bool, String)>> = std::sync::LazyLock::new(|| {
        let mut paragraphs = Vec::new();
        for line in HISTORY.lines().skip_while(|line| *line != "## Thanks").skip(1) {
            if line.trim().is_empty() { continue; }
            let mut text = line.trim().trim_start_matches("* ").replace("**", "").replace('`', "");
            while let Some((before, rest)) = text.split_once("](")
                && let Some((prefix, label)) = before.rsplit_once('[')
                && let Some((_, after)) = rest.split_once(')')
            {
                text = format!("{prefix}{label}{after}");
            }
            if line.starts_with("**") || line.starts_with("* ") || paragraphs.is_empty() {
                paragraphs.push((line.starts_with("**"), text));
            } else if let Some((_, previous)) = paragraphs.last_mut() {
                previous.push(' ');
                previous.push_str(&text);
            }
        }
        paragraphs
    });
    for (heading, text) in PARAGRAPHS.iter() {
        if *heading {
            ui.add_space(6.0);
            ui.label(RichText::new(text).font(display(size::BODY)).color(pal::accent()));
        } else {
            ui.add(egui::Label::new(text.as_str()).wrap());
        }
    }
}

fn original(ui: &mut Ui, text: &str) {
    // Keep the exact source selectable and allow long links to wrap.
    ui.add(egui::Label::new(RichText::new(text).size(size::FOOTNOTE)).wrap().selectable(true));
}

pub fn show(ctx: &egui::Context) {
    let Some(mut section) = ctx.data_mut(|d| d.get_temp::<Section>(reader())) else { return };
    let mut done = false;
    let modal = egui::Modal::new(reader()).frame(frame()).show(ctx, |ui| {
        ui.set_width((ctx.content_rect().width() - 68.0).clamp(1.0, 660.0));
        let top = ui.cursor().top();
        ui.label(RichText::new("Praetorium credits & licenses").font(bold(size::TITLE3)));
        ui.horizontal_wrapped(|ui| {
            for (page, label) in [(Section::Sources, "Sources"), (Section::People, "People"),
                (Section::Research, "Research"), (Section::Licenses, "Licenses")] {
                if ui.selectable_label(section == page, label).clicked() { section = page; }
            }
        });
        ui.separator();
        let height = ctx.content_rect().height() - 68.0 - (ui.cursor().top() - top) - 64.0;
        egui::ScrollArea::vertical().id_salt(("credit-page", section))
            .max_height(height.clamp(48.0, 540.0)).min_scrolled_height(0.0)
            .auto_shrink([false, false]).show(ui, |ui| {
                match section {
                    Section::Sources => articles(ui, SOURCES),
                    Section::People => {
                        entry(ui, "Elite Nexus contributors and supporters", "Thank you to the commanders who contributed code, ideas, support and community knowledge. The original text and links are also available under Licenses.");
                        history(ui);
                    }
                    Section::Research => {
                        entry(ui, "Research and possible future integrations", "We studied the projects below. These comparisons confer no integration approval, permission to reuse material, partnership or endorsement. Current contributions are listed separately under Sources.");
                        articles(ui, RESEARCH);
                    }
                    Section::Licenses => {
                        entry(ui, "Licenses and provenance", "Read the original documents offline. Each source retains its own terms.");
                        for (i, &(title, _)) in DOCUMENTS.iter().enumerate() {
                            if widgets::button(ui, title).clicked() { section = Section::Document(i); }
                        }
                    }
                    Section::Document(i) => {
                        let (title, text) = DOCUMENTS[i];
                        ui.heading(title);
                        original(ui, text);
                    }
                }
            });
        ui.separator();
        ui.horizontal(|ui| {
            if matches!(section, Section::Document(_)) && widgets::button(ui, "Back to licenses").clicked() {
                section = Section::Licenses;
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                done = widgets::button(ui, "Done").clicked();
            });
        });
    });
    if done || modal.should_close() {
        ctx.data_mut(|d| d.remove::<Section>(reader()));
    } else {
        ctx.data_mut(|d| d.insert_temp(reader(), section));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interaction::Screen;
    use crate::pages::welcome::{self, WelcomeResult};
    use crate::support::{self, Close};

    #[test]
    fn inventory_keeps_original_notices_and_separates_research() {
        for name in ["leodesca01", "sjgarth", "Quwartos Grimmbart", "yqol", "Jo Bangles", "CMDR Morbad", "Arkku"] {
            assert!(HISTORY.contains(name));
        }
        assert!(
            SOURCES
                .iter()
                .any(|(_, body)| body.contains("imagery owned by Frontier Developments plc"))
        );
        assert!(
            DOCUMENTS
                .iter()
                .any(|(title, body)| *title == "Game media" && body.contains("krait_light.png"))
        );
        assert!(DOCUMENTS.iter().any(|(_, body)| *body == HISTORY));
        assert!(DOCUMENTS.iter().any(|(_, body)| body.contains("Copyright (c) 2016 Max")));
        assert!(SOURCES.iter().any(|(_, body)| body.contains("CMDR Alka Uruskan")));
        for candidate in ["Trade Dangerous", "StratumFinder", "COVAS:NEXT", "EDRavenColonialAgent"] {
            assert!(RESEARCH.iter().any(|(_, body)| body.contains(candidate)));
            assert!(!SOURCES.iter().any(|(_, body)| body.contains(candidate)));
        }
    }

    #[test]
    fn welcome_settings_and_completion() {
        for accounts in [false, true] {
            let mut screen = Screen::new(720.0, 780.0);
            let mut settings = crate::settings::Settings::default();
            let before = (settings.tts_enabled, settings.accounts.eddn_listen, settings.accounts.eddn_upload, settings.auto_copy_next_system);
            let mut response = WelcomeResult::Open;
            let mut draw = |ui: &mut Ui| {
                if matches!(response, WelcomeResult::Open) {
                    response = welcome::show(ui.ctx(), &mut settings, None, 0, TextureId::default());
                }
                show(ui.ctx());
            };
            screen.settle(&mut draw);
            screen.rect("No commander found");
            for name in ["Speak important alerts", "Receive the live market feed", "Save my EDDN sharing preference", "Copy the next system"] {
                let row = screen.rect(name);
                screen.click_at(egui::pos2(720.0 - row.left() - 19.0, row.center().y + 8.0), &mut draw);
            }
            screen.size = egui::vec2(440.0, 375.0);
            screen.settle(&mut draw);
            screen.click("Credits & licenses", &mut draw);
            screen.rect("Praetorium credits");
            screen.click("Done", &mut draw);
            screen.scroll(135.0, 156.0, -2000.0, &mut draw);
            screen.rect("Community data and services");
            let action = if accounts { format!("{} Accounts & sync", egui_phosphor::regular::PLUGS_CONNECTED) } else { "Let's fly".into() };
            screen.click(&action, &mut draw);
            assert!(matches!((accounts, response), (true, WelcomeResult::GoToAccounts) | (false, WelcomeResult::Done)));
            assert_eq!((settings.tts_enabled, settings.accounts.eddn_listen, settings.accounts.eddn_upload, settings.auto_copy_next_system),
                (!before.0, !before.1, !before.2, !before.3));
        }
    }

    #[test]
    fn support_links_and_dismissal() {
        for can_save in [true, false] {
            let mut screen = Screen::new(720.0, 800.0);
            let mut card = support::at_start(false, false, false, Some("support-close")).unwrap();
            let mut closed = None;
            let mut draw = |ui: &mut Ui| {
                if closed.is_none() { closed = card.show(ui.ctx(), can_save, TextureId::default()); }
                show(ui.ctx());
            };
            screen.settle(&mut draw);
            screen.click("Sponsor on GitHub", &mut draw);
            screen.click("Buy me a coffee", &mut draw);
            assert_eq!(screen.opened, ["https://github.com/sponsors/uruskan", "https://buymeacoffee.com/uruskan"]);
            screen.size = egui::vec2(460.0, 390.0);
            screen.settle(&mut draw);
            screen.click("Credits & licenses", &mut draw);
            screen.rect("Praetorium credits");
            screen.key(egui::Key::Escape, &mut draw);
            screen.scroll(160.0, 180.0, -2200.0, &mut draw);
            screen.click("I supported", &mut draw);
            screen.click("Close", &mut draw);
            assert!(matches!((can_save, closed), (true, Some(Close::Dismiss)) | (false, Some(Close::ThisTime))));
        }
    }
}
