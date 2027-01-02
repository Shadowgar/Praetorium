//! Key bindings: active presets, conflicts, missing essentials, searchable action list, and a
//! printable reference card (EDRefCard replacement).

use crate::theme::{display, pal, size};
use crate::widgets::{self, badge, card, empty};
use egui::{RichText, Ui};
use egui_extras::{Column, TableBuilder};
use egui_phosphor::regular as icon;
use nexus_binds::{analyze, find_presets, render_html, Bindings, BindsError, Context, Importance, PresetCategory, PresetDirectory, Report, Slot};
use std::path::PathBuf;

/// Said wherever the page could look like it changed something.
const READ_ONLY: &str = "Praetorium only reads your bindings: it never changes them. Change them in the game (Options › Controls).";

pub struct Loaded {
    pub dir: PresetDirectory,
    pub bindings: Bindings,
    pub report: Report,
    /// The presets the game uses couldn't all be read, so another preset is shown: why, and which.
    pub fallback: Option<Fallback>,
}

pub struct Fallback {
    pub why: String,
    pub shown: String,
}

#[derive(Default)]
pub struct BindsUi {
    pub loaded: Option<Result<Loaded, String>>,
    pub filter: String,
    pub context: Option<Context>,
    pub only_problems: bool,
    show_unbound: bool,
    pub last_export: Option<String>,
    /// A preset the game uses wasn't found, and neither was the game folder (built-in presets).
    needs_game_folder: bool,
    /// The game folder chosen in Settings at the last load.
    game_dir_seen: Option<PathBuf>,
    picker: crate::folders::Picker,
}

impl BindsUi {
    pub fn load(&mut self) {
        self.game_dir_seen = nexus_hud::install::game_dir();
        let mut needs_game_folder = false;
        let result = (|| -> Result<Loaded, String> {
            let dir_path = nexus_binds::default_bindings_dir().ok_or("The game's Options folder wasn't found (on Linux or macOS: set the journal folder in Settings to the one in the game's Wine prefix)")?;
            let dir = find_presets(&dir_path).map_err(|e| e.to_string())?;
            let builtin = builtin_dirs();
            load_presets(dir, &builtin, &mut needs_game_folder)
        })();
        self.needs_game_folder = needs_game_folder;
        self.last_export = None;
        self.loaded = Some(result);
    }
}

fn load_presets(dir: PresetDirectory, builtin: &[PathBuf], needs_game_folder: &mut bool) -> Result<Loaded, String> {
    let builtin_refs: Vec<&std::path::Path> = builtin.iter().map(|p| p.as_path()).collect();
    let (bindings, fallback) = match dir.load_effective(&builtin_refs) {
        Ok(b) => (b, None),
        Err(e) => {
            let why = match &e {
                BindsError::PresetNotFound(name) if builtin.is_empty() => {
                    *needs_game_folder = true;
                    format!("{name} isn't in your Bindings folder. If it's one of the game's built-in presets (such as KeyboardMouseOnly), it's in the game's folder, which Praetorium didn't find.")
                }
                BindsError::PresetNotFound(name) => format!("{name} is neither in your Bindings folder nor among the game's built-in presets."),
                e => format!("Praetorium couldn't read them: {e}."),
            };
            // Another preset rather than nothing; the page says plainly that it isn't what the game uses.
            let Some(shown) = dir.primary() else { return Err(why) };
            let how = if shown.is_active() { "one of the presets the game uses" } else { "the preset in your Bindings folder changed last" };
            (shown.load().map_err(|e| e.to_string())?, Some(Fallback { why, shown: format!("{} ({how})", shown.name) }))
        }
    };
    let report = analyze(&bindings);
    Ok(Loaded { dir, bindings, report, fallback })
}

/// The game's ControlSchemes folders (built-in presets): in the game folder chosen in Settings, else in every one found.
fn builtin_dirs() -> Vec<PathBuf> {
    nexus_hud::install::installs().into_iter().map(|i| i.folder.join("ControlSchemes")).filter(|cs| cs.is_dir()).collect()
}

/// The presets the game uses, by category, as one line of text.
fn active_list(dir: &PresetDirectory) -> String {
    let name = |c| dir.active_name(c).unwrap_or("?");
    if PresetCategory::ALL.iter().all(|&c| name(c) == name(PresetCategory::General)) {
        return format!("{} for all its controls", name(PresetCategory::General));
    }
    PresetCategory::ALL.iter().map(|&c| format!("{} {}", c.label(), name(c))).collect::<Vec<_>>().join(", ")
}

/// Returns true when the game folder was chosen here (settings to save).
pub fn show(ui: &mut Ui, st: &mut BindsUi, data_dir: &std::path::Path, game_dir: &mut Option<PathBuf>) -> bool {
    let body = (ui.available_height() - 112.0).clamp(156.0, 640.0);
    egui::ScrollArea::vertical().id_salt("bindings-page").show(ui, |ui| {
        contents(ui, st, data_dir, game_dir, body)
    }).inner
}

fn contents(ui: &mut Ui, st: &mut BindsUi, data_dir: &std::path::Path, game_dir: &mut Option<PathBuf>, body: f32) -> bool {
    let mut changed = false;
    // The game folder (built-in presets) was chosen here or in Settings.
    if st.loaded.is_none() || st.game_dir_seen != nexus_hud::install::game_dir() {
        st.load();
    }
    ui.horizontal_wrapped(|ui| {
        badge(ui, "Read only", pal::cyan());
        if widgets::button(ui, &format!("{} Reload", icon::ARROW_CLOCKWISE)).clicked() {
            st.load();
        }
        if let Some(Ok(l)) = &st.loaded
            && widgets::button(ui, &format!("{} Printable reference card", icon::PRINTER)).on_hover_text("Writes an HTML card and opens it in your browser").clicked() {
                let html = render_html(&l.bindings, &l.report);
                let path = data_dir.join("bindings-refcard.html");
                match std::fs::write(&path, html) {
                    Ok(()) => {
                        // file:///C:/... on Windows, file:///home/... on Linux (whose paths already start with /).
                        let url = format!("file:///{}", path.display().to_string().replace('\\', "/").trim_start_matches('/'));
                        ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                        st.last_export = Some(path.display().to_string());
                    }
                    Err(e) => st.last_export = Some(format!("Could not write card: {e}")),
                }
            }
    });
    if let Some(path) = &st.last_export { widgets::footnote(ui, path); }
    ui.add_space(6.0);
    let loaded = match &st.loaded {
        Some(Ok(l)) => l,
        Some(Err(e)) => {
            empty(ui, icon::GAME_CONTROLLER, "Couldn't read your bindings", e);
            if st.needs_game_folder {
                let mut dir = game_dir.clone();
                if crate::folders::choose_game_folder(ui, &mut st.picker, &mut dir) {
                    *game_dir = dir;
                    changed = true;
                }
            }
            return changed;
        }
        None => return changed,
    };
    let r = &loaded.report;
    if loaded.dir.start_preset.is_none() {
        let name = loaded.dir.primary().map_or("Unknown", |p| p.name.as_str());
        widgets::card_tinted(ui, icon::WARNING, "Active preset unknown", pal::warn(), |ui| {
            ui.label(format!("No start preset was available. Showing {name} from the Bindings folder. The report and reference card describe this file."));
        });
    }
    if let Some(f) = &loaded.fallback {
        let mut dir = game_dir.clone();
        let picked = widgets::card_tinted(ui, icon::WARNING, "These aren't the bindings your game uses", pal::warn(), |ui| {
            let start = loaded.dir.start_preset_path.as_ref().and_then(|p| p.file_name()).map_or("its start file".into(), |n| n.to_string_lossy());
            let text = format!("The game uses {} (from {start}). {}", active_list(&loaded.dir), f.why);
            ui.add(egui::Label::new(RichText::new(text).color(pal::text())).wrap());
            let shown = format!("Shown instead: {}. The conflicts and missing essentials below are that preset's. {READ_ONLY}", f.shown);
            ui.add(egui::Label::new(RichText::new(shown).size(size::FOOTNOTE).color(pal::dim())).wrap());
            st.needs_game_folder && crate::folders::choose_game_folder(ui, &mut st.picker, &mut dir)
        });
        if picked {
            *game_dir = dir;
            changed = true;
        }
        ui.add_space(8.0);
    }

    crate::widgets::cards(ui, 3, 324.0, |c| {
        c.add(|ui| {
            card(ui, "Game presets", |ui| {
            for cat in [PresetCategory::General, PresetCategory::Ship, PresetCategory::Srv, PresetCategory::OnFoot] {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(cat.label()).color(pal::dim()));
                    ui.label(RichText::new(loaded.dir.active_name(cat).unwrap_or("?")).color(pal::text()));
                });
            }
            ui.label(RichText::new(format!("{} actions bound · {} bindings", r.totals.bound_actions, r.totals.bindings)).small().color(pal::dim()));
            ui.add(egui::Label::new(RichText::new(READ_ONLY).size(size::FOOTNOTE).color(pal::dim())).wrap()).on_hover_text(loaded.dir.dir.display().to_string());
        });
        });
        c.add(|ui| {
            card(ui, "Health", |ui| {
            let essentials = r.missing_essentials().count();
            widgets::facts(ui, &[
                ("Conflicts", r.conflicts.len().to_string(), if r.conflicts.is_empty() { pal::good() } else { pal::bad() }),
                ("Missing essentials", essentials.to_string(), if essentials == 0 { pal::good() } else { pal::warn() }),
                ("Recommended", (r.missing.len() - essentials).to_string(), pal::dim()),
            ]);
        });
        });
        c.add(|ui| {
            card(ui, "Devices", |ui| {
            ui.horizontal_wrapped(|ui| {
                for d in &r.devices {
                    let col = if d.conflicts > 0 { pal::warn() } else { pal::cyan() };
                    ui.add(egui::Label::new(RichText::new(format!("{} · {} buttons · {} axes", d.name, d.buttons, d.axes)).color(col)).wrap());
                }
            });
        });
        });
    });
    ui.add_space(8.0);
    if !r.conflicts.is_empty() || r.missing.iter().any(|m| m.importance == Importance::Essential) {
        crate::widgets::cards(ui, 2, 360.0, |c| {
            c.add(|ui| {
                card(ui, "Conflicts", |ui| {
                if r.conflicts.is_empty() {
                    ui.label(RichText::new("None — nice.").color(pal::good()));
                }
                for cf in &r.conflicts {
                    ui.horizontal_wrapped(|ui| {
                        ui.add(egui::Label::new(RichText::new(cf.input.display()).color(pal::bad())).wrap());
                        ui.label(RichText::new(cf.actions.iter().map(|a| format!("{} ({})", a.name, a.context.label())).collect::<Vec<_>>().join("  ·  ")).color(pal::text()));
                    });
                }
            });
            });
            c.add(|ui| {
                card(ui, "Missing essentials", |ui| {
                let mut any = false;
                for m in r.missing_essentials() {
                    any = true;
                    ui.horizontal_wrapped(|ui| {
                        badge(ui, m.context.label(), pal::warn());
                        ui.label(RichText::new(m.label).color(pal::text()));
                    });
                }
                if !any {
                    ui.label(RichText::new("All essentials bound.").color(pal::good()));
                }
            });
            });
        });
        ui.add_space(8.0);
    }

    if r.missing.iter().any(|m| m.importance != Importance::Essential) {
        widgets::evidence_details(ui, "Recommended bindings", |ui| {
            for m in r.missing.iter().filter(|m| m.importance != Importance::Essential) {
                ui.label(format!("{} · {}", m.context.label(), m.label));
            }
        });
    }
    let fallback = loaded.fallback.is_some() || loaded.dir.start_preset.is_none();
    widgets::section(ui, match (fallback, st.show_unbound) {
        (true, true) => "Fallback preset · unbound actions",
        (true, false) => "Fallback preset · bound actions",
        (false, true) => "Unbound actions",
        (false, false) => "Bound actions",
    });
    widgets::footnote(ui, &loaded.dir.dir.display().to_string());
    ui.horizontal_wrapped(|ui| {
        crate::widgets::search_field(ui, &mut st.filter, "Search actions or keys", ui.available_width().min(280.0));
        egui::ComboBox::from_id_salt("bindctx")
            .selected_text(st.context.map(|c| c.label()).unwrap_or("All contexts"))
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut st.context, None, "All contexts");
                for c in [Context::Ship, Context::Srv, Context::OnFoot, Context::Interface, Context::GalaxyMap, Context::Scanners, Context::Fighter, Context::Multicrew, Context::Camera, Context::HoloMe, Context::General, Context::Colonisation, Context::Store] {
                    ui.selectable_value(&mut st.context, Some(c), c.label());
                }
            });
        if crate::widgets::toggle(ui, &mut st.only_problems, "Only conflicts").changed() && st.only_problems {
            st.show_unbound = false;
        }
        if crate::widgets::toggle(ui, &mut st.show_unbound, "Unbound only").changed() && st.show_unbound {
            st.only_problems = false;
        }
        if (!st.filter.is_empty() || st.context.is_some() || st.only_problems || st.show_unbound)
            && ui.button("Reset filters").clicked()
        {
            st.filter.clear();
            st.context = None;
            st.only_problems = false;
            st.show_unbound = false;
        }
    });
    let f = st.filter.trim().to_lowercase();
    if st.show_unbound {
        widgets::footnote(ui, "Explicitly unbound in this preset. Commands absent from the file are not counted.");
    }
    let rows: Vec<_> = loaded
        .bindings
        .actions
        .iter()
        .filter(|a| a.is_bound() != st.show_unbound)
        .map(|a| (a, a.info()))
        .filter(|(_, i)| !i.legacy)
        .filter(|(_, i)| st.context.is_none_or(|c| i.context == c))
        .filter(|(a, _)| !st.only_problems || a.inputs().any(|(slot, _)| r.is_conflicted(&a.action, slot)))
        .filter(|(a, i)| {
            f.is_empty()
                || i.name.to_lowercase().contains(&f)
                || a.action.to_lowercase().contains(&f)
                || a.inputs().any(|(_, inp)| {
                    inp.display().to_lowercase().contains(&f)
                        || inp.device.to_lowercase().contains(&f)
                        || inp.key.to_lowercase().contains(&f)
                        || nexus_binds::device_name(&inp.device).to_lowercase().contains(&f)
                        || inp.modifiers.iter().any(|(device, key)| {
                            device.to_lowercase().contains(&f) || key.to_lowercase().contains(&f)
                        })
                })
        })
        .collect();
    if rows.is_empty() {
        widgets::footnote(ui, if st.show_unbound { "No unbound actions match these filters." }
            else { "No bound actions match these filters." });
        return changed;
    }
    let unit = if rows.len() == 1 { "action" } else { "actions" };
    ui.label(RichText::new(format!("{} {unit} · Scroll sideways for more columns", rows.len())).small().color(pal::dim()));
    let width = ui.available_width();
    egui::ScrollArea::horizontal().id_salt("binding-columns").show(ui, |ui| {
        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
        let mut table = TableBuilder::new(ui).striped(true).resizable(false)
            .max_scroll_height(body).min_scrolled_height(120.0)
            .cell_layout(egui::Layout::left_to_right(egui::Align::Center));
        for min in [110.0_f32, 154.0, 220.0, 172.0, 172.0, 180.0] {
            table = table.column(Column::auto().at_least(min.max((width - 72.0) / 6.0)));
        }
        table.header(30.0, |mut h| {
            for t in ["Context", "Category", "Action", "Primary", "Secondary", "Axis"] {
                h.col(|ui| {
                    crate::widgets::th(ui, t);
                });
            }
        })
        .body(|body| {
            body.rows(32.0, rows.len(), |mut row| {
                let (a, info) = &rows[row.index()];
                row.col(|ui| {
                    ui.label(RichText::new(info.context.label()).color(pal::dim()));
                });
                row.col(|ui| {
                    ui.label(RichText::new(info.category.label()).color(pal::dim()));
                });
                row.col(|ui| {
                    ui.label(RichText::new(info.name.as_ref()).color(pal::text())).on_hover_text(&a.action);
                });
                for slot in [Slot::Primary, Slot::Secondary] {
                    row.col(|ui| {
                        if !a.is_bound() && slot == Slot::Primary {
                            ui.label(RichText::new("Unbound").color(pal::dim()));
                        } else if let Some(inp) = a.input(slot) {
                            let bad = r.is_conflicted(&a.action, slot);
                            ui.label(RichText::new(qualified(inp.display(), bad)).font(display(13.0)).color(if bad { pal::bad() } else { pal::accent_soft() }));
                        }
                    });
                }
                row.col(|ui| {
                    if let Some(ax) = &a.axis {
                        let bad = r.is_conflicted(&a.action, Slot::Axis);
                        ui.label(RichText::new(qualified(format!("{}{}", ax.input.display(), if ax.inverted { " (inverted)" } else { "" }), bad)).color(if bad { pal::bad() } else { pal::cyan() }));
                    }
                });
            });
        });
        // Keep the last axis qualifier clear of the page scrollbar at maximum pan.
        ui.set_min_width(ui.min_rect().width() + 24.0);
        ui.add_space(12.0);
    });
    changed
}

fn qualified(mut value: String, conflict: bool) -> String {
    if conflict { value.push_str(" · conflict"); }
    value
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::interaction::Screen;

    #[test]
    fn design06_bindings_source_filters_card_and_scroll() {
        let root = std::env::temp_dir().join(format!("binding-card-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        std::fs::create_dir(&root).unwrap();
        assert!(find_presets(&root).and_then(|dir| dir.load_effective(&[])).is_err());
        let start = root.join("StartPreset.4.start");
        std::fs::write(&start, "Custom").unwrap();
        let mut xml = String::from(r#"<Root PresetName="Custom"><YawAxisRaw><Binding Device="SaitekX52Pro" Key="Joy_RZAxis"/><Inverted Value="1"/></YawAxisRaw>
            <RollAxisRaw><Binding Device="{NoDevice}" Key=""/></RollAxisRaw>
            <YawLeftButton><Primary Device="Keyboard" Key="Key_A"/></YawLeftButton>
            <YawRightButton><Primary Device="Keyboard" Key="Key_A"/></YawRightButton>"#);
        for i in 0..1000 {
            xml.push_str(&format!(r#"<Test{i}><Primary Device="Keyboard" Key="Key_{i}"/></Test{i}>"#));
        }
        xml.push_str("</Root>");
        std::fs::write(root.join("Custom.4.0.binds"), xml).unwrap();
        let active = load_presets(find_presets(&root).unwrap(), &[], &mut false).unwrap();
        assert!(active.fallback.is_none() && !active.report.conflicts.is_empty());
        assert!(active.report.missing_essentials().next().is_some());
        assert!(active.bindings.action("YawAxisRaw").unwrap().axis.as_ref().unwrap().inverted);
        std::fs::write(start, "Unavailable").unwrap();
        let mut missing = false;
        let fallback = load_presets(find_presets(&root).unwrap(), &[], &mut missing).unwrap();
        assert!(missing && fallback.fallback.as_ref().unwrap().shown.contains("Custom"));
        let mut preview = BindsUi { loaded: Some(Ok(fallback)), ..Default::default() };
        let mut narrow = Screen::new(420.0, 520.0);
        narrow.settle(|ui| { show(ui, &mut preview, &root, &mut None); });
        narrow.rect("Shown instead");
        let final_name = active.bindings.actions.last().unwrap().info().name.to_string();
        let mut st = BindsUi { loaded: Some(Ok(active)), ..Default::default() };
        let mut screen = Screen::new(790.0, 440.0);
        let mut draw = |ui: &mut Ui| { show(ui, &mut st, &root, &mut None); };
        screen.settle(&mut draw);
        screen.click("Printable reference card", &mut draw);
        assert!(std::fs::read_to_string(root.join("bindings-refcard.html")).unwrap().contains("Custom"));
        for _ in 0..8 { screen.scroll(30.0, 240.0, -1500.0, &mut draw); }
        for _ in 0..12 { screen.scroll(300.0, 320.0, -5000.0, &mut draw); }
        screen.rect(&final_name);
        screen.click("Only conflicts", &mut draw);
        assert!(st.only_problems);
        screen.rect("2 actions ·");
        let mut draw = |ui: &mut Ui| { show(ui, &mut st, &root, &mut None); };
        screen.click("Unbound only", &mut draw);
        screen.rect("Roll Axis");
        screen.rect("1 action ·");
        screen.click("Reset filters", &mut draw);
        assert!(!st.only_problems && !st.show_unbound);
        st.filter = "no-such-key".into();
        st.context = Some(Context::Ship);
        let mut draw = |ui: &mut Ui| { show(ui, &mut st, &root, &mut None); };
        screen.settle(&mut draw);
        screen.rect("No bound actions");
        for query in ["  YawAxisRaw ", "Joy_RZAxis", "SaitekX52Pro"] {
            st.filter = query.into();
            screen.settle(|ui| { show(ui, &mut st, &root, &mut None); });
            screen.rect("1 action ·");
        }
        st.filter = "yaw axis".into();
        let mut draw = |ui: &mut Ui| { show(ui, &mut st, &root, &mut None); };
        screen.settle(&mut draw);
        for _ in 0..3 { screen.scroll(300.0, 320.0, -900.0, &mut draw); }
        let axis = screen.rect("Yaw Axis").center();
        screen.frame(vec![
            egui::Event::PointerMoved(axis),
            egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: egui::vec2(-1200.0, 0.0), phase: egui::TouchPhase::Move, modifiers: Default::default() },
        ], &mut draw);
        screen.settle(&mut draw);
        assert!(screen.find("(inverted)").is_some(), "{:?}", screen.text.iter().find(|t| t.0.contains("(inverted)")));
    }
}
