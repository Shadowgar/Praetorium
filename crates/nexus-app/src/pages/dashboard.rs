use crate::theme::{display, pal, size};
use crate::widgets::{GAP, badge, bar,  credits, duration, kv, short_credits};
use egui::{Align, Align2, Color32, Frame, Grid, Layout, RichText, Stroke, Ui, Vec2};
use egui_phosphor::regular as icon;
use nexus_data::ranks::RankKind;
use nexus_journal::Timestamp;
use nexus_model::carrier::CarrierKind;
use nexus_model::GameState;

pub enum Action {
    Open(super::Page),
    Ask(String),
    OpenConversation,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Section { Commander, Location, System, Session, Activity }

fn jump(ui: &Ui, section: Section) {
    ui.ctx().data_mut(|data| data.insert_temp(egui::Id::new("dashboard-section"), Some(section)));
    ui.ctx().request_repaint();
}

fn anchor(ui: &mut Ui, section: Section, target: Option<Section>) {
    if target == Some(section) {
        ui.scroll_to_cursor(Some(Align::TOP));
    }
}

pub fn heading(ui: &mut Ui, gs: &GameState, title: &str) {
    let location = &gs.location;
    ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 67.0), Layout::left_to_right(Align::Min), |ui| {
        ui.vertical(|ui| {
            ui.label(RichText::new(title).font(display(40.0)));
            let situation = location.situation();
            let context = if location.system.is_empty() || situation.contains(&location.system) {
                situation
            } else {
                format!("{situation}, {}", location.system)
            };
            ui.label(RichText::new(format!("{}  {context}", icon::MAP_PIN)).size(14.0).color(pal::dim()));
        });
        if ui.available_width() >= 340.0 {
            ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                ui.allocate_ui_with_layout(Vec2::new(338.0, 62.0), Layout::top_down(Align::Min), |ui| {
                    frame(12).show(ui, |ui| {
                        ui.set_min_width(312.0);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(icon::USER_CIRCLE).size(24.0).color(pal::dim()));
                            ui.vertical(|ui| {
                                ui.label(RichText::new(format!("CMDR {}", gs.cmdr.name)).font(display(14.0)));
                                let status = [gs.legal_state.as_deref().unwrap_or_default(), &gs.cmdr.game_mode,
                                    gs.cmdr.rank_name(RankKind::Explore)];
                                meta(ui, status.into_iter().filter(|item| !item.is_empty()).collect::<Vec<_>>().join(" · "));
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if link(ui, "Profile").clicked() { jump(ui, Section::Commander); }
                            });
                        });
                    });
                });
            });
        }
    });
    ui.add_space(18.0);
}

pub fn show(
    ui: &mut Ui,
    gs: &GameState,
    hidden_depots: &[u64],
    objective: Option<&crate::objectives::Objective>,
    memory: Option<&crate::objectives::Memory>,
    live: bool,
    input: &mut String,
    busy: bool,
) -> Option<Action> {
    let target = ui.ctx().data_mut(|data| data.remove_temp::<Option<Section>>(egui::Id::new("dashboard-section")).flatten());
    let mut destination = None;
    let mut open = None;
    crate::widgets::split(ui, 0.588, 410.0, |ui| {
        objective_card(ui, gs, objective, memory, live, &mut destination);
        gap(ui);
        session(ui, gs);
    }, |ui| {
        ship(ui, gs);
        gap(ui);
        location_overview(ui, gs, &mut open);
    });
    destination = destination.or(open.map(Action::Open));
    gap(ui);
    if let Some(action) = composer(ui, objective.map(|item| item.draft.title.as_str()), input, busy) {
        destination = Some(action);
    }
    gap(ui);
    crate::widgets::split(ui, 0.588, 360.0, |ui| {
        anchor(ui, Section::Commander, target);
        commander(ui, gs);
        gap(ui);
        holdings(ui, gs, hidden_depots);
        gap(ui);
        anchor(ui, Section::Activity, target);
        feed(ui, gs);
    }, |ui| {
        anchor(ui, Section::Location, target);
        location(ui, gs);
        gap(ui);
        anchor(ui, Section::System, target);
        system(ui, gs);
        gap(ui);
        anchor(ui, Section::Session, target);
        detail(ui, icon::TIMER, "Session balance observations", |ui| {
            let samples = balance_samples(gs);
            if samples.is_empty() {
                meta(ui, "No balance observations recorded in this session.");
            }
            for &(at, balance) in &samples {
                ui.label(format!("{}  ·  {}", at.to_local_string("%d %b %H:%M:%S"), credits(balance)));
            }
        });
    });
    destination
}

fn gap(ui: &mut Ui) {
    ui.add_space(GAP - ui.spacing().item_spacing.y);
}

fn frame(inset: i8) -> Frame {
    Frame::new().fill(pal::card()).corner_radius(16).inner_margin(inset)
        .stroke(Stroke::new(1.0, pal::separator()))
}

fn panel(ui: &mut Ui, height: f32, add: impl FnOnce(&mut Ui)) {
    let width = (ui.available_width() - 54.0).max(0.0);
    frame(26).show(ui, |ui| {
        ui.set_min_size(Vec2::new(width, (height - 54.0).max(0.0)));
        ui.spacing_mut().item_spacing.y = 4.0;
        add(ui);
    });
}

fn detail(ui: &mut Ui, glyph: &str, title: &str, add: impl FnOnce(&mut Ui)) {
    panel(ui, 0.0, |ui| {
        header(ui, glyph, title, |_| {});
        ui.add_space(8.0);
        add(ui);
    });
}

fn header(ui: &mut Ui, glyph: &str, title: &str, actions: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(glyph).size(16.0).color(pal::dim()));
        ui.label(RichText::new(title).font(display(14.0)).color(pal::dim()));
        ui.with_layout(Layout::right_to_left(Align::Center), actions);
    });
}

fn link(ui: &mut Ui, text: &str) -> egui::Response {
    ui.add(egui::Button::new(RichText::new(format!("{text}  {}", icon::CARET_RIGHT)).size(13.0).color(pal::dim())).frame(false))
}

fn meta(ui: &mut Ui, text: impl Into<String>) {
    ui.add(egui::Label::new(RichText::new(text.into()).size(12.0).color(pal::faint())).wrap());
}

fn objective_card(
    ui: &mut Ui, gs: &GameState, objective: Option<&crate::objectives::Objective>,
    memory: Option<&crate::objectives::Memory>, live: bool, action: &mut Option<Action>,
) {
    use super::Page;
    panel(ui, 308.0, |ui| {
        header(ui, icon::TARGET, "Active objective", |ui| {
            if link(ui, "All objectives").clicked() { *action = Some(Action::Open(Page::Objectives)); }
        });
        ui.add_space(8.0);
        let mission = objective.and_then(|item| memory.and_then(|memory| memory.mission_view(item.id)));
        crate::widgets::split(ui, 0.62, 150.0, |ui| {
            if let Some(objective) = objective {
                hero(ui, &objective.draft.title);
                sub(ui, objective.draft.criterion.summary(), pal::dim());
                ui.add_space(10.0);
                if let Some(progress) = objective.current_progress(live.then_some(gs)) {
                    let criterion = &objective.draft.criterion;
                    let target = criterion.target();
                    if target > 0 {
                        let amount = format!("{} of {}", criterion.amount(progress.confirmed), criterion.amount(target));
                        ui.label(RichText::new(amount).font(display(32.0)));
                        let fraction = progress.confirmed.min(target) as f32 / target as f32;
                        if target <= 10 && ui.available_width() >= 220.0 {
                            ui.columns(target as usize, |columns| {
                                for (i, ui) in columns.iter_mut().enumerate() {
                                    bar(ui, if (i as u64) < progress.confirmed { 1.0 } else { 0.0 }, pal::accent(), 7.0, None);
                                }
                            });
                        } else {
                            bar(ui, fraction, pal::accent(), 7.0, None);
                        }
                    }
                    let mut source = progress.source.label().to_owned();
                    if let Some(at) = progress.observed_at {
                        source.push_str(&format!(" · {}", at.to_local_string("%d %b %Y, %H:%M:%S")));
                    }
                    meta(ui, source);
                } else {
                    meta(ui, "Current progress unavailable.");
                }
            } else {
                hero(ui, if memory.is_some() { "No active objective" } else { "Objective records unavailable" });
            }
            if !live { meta(ui, "Journal offline · showing available recorded data"); }
        }, |ui| {
            let width = (ui.available_width() - 32.0).min(285.0);
            ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                Frame::new().fill(pal::accent_bg()).corner_radius(12).inner_margin(16).show(ui, |ui| {
                    ui.allocate_ui_with_layout(Vec2::new(width.max(0.0), 105.0), Layout::top_down(Align::Min), |ui| {
                        ui.set_width(width.max(0.0));
                        let next = mission.as_ref().and_then(|mission| mission.action.as_deref());
                        let checklist = objective.and_then(|objective| objective.draft.steps.iter().find(|step| !step.done));
                        let label = if next.is_some() { "Recommended next" } else if checklist.is_some() { "Commander checklist" } else { "Objective workspace" };
                        ui.label(RichText::new(format!("{}  {label}", icon::SPARKLE)).color(pal::accent()).font(display(14.0)));
                        if let Some(next) = next {
                            ui.add(egui::Label::new(RichText::new(next).font(display(16.0))).wrap());
                            meta(ui, "From the accepted mission plan");
                        } else if let Some(step) = checklist {
                            ui.add(egui::Label::new(RichText::new(step.text.as_str()).font(display(16.0))).wrap());
                            meta(ui, "Next unchecked step");
                        } else {
                            meta(ui, "No recorded next action.");
                        }
                        ui.add_space(6.0);
                        if crate::widgets::primary_button(ui, "Open Objectives").clicked() {
                            *action = Some(Action::Open(Page::Objectives));
                        }
                    });
                });
            });
        });
        ui.add_space(6.0);
        if let Some(mission) = &mission {
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                ui.strong(mission.status.as_str());
                for progress in &mission.progress { meta(ui, progress.as_str()); }
            });
        }
        if let Some(tracked) = gs.missions.active.values().max_by_key(|mission| mission.accepted) {
            ui.separator();
            ui.horizontal(|ui| {
                ui.label(RichText::new(icon::PACKAGE).color(pal::dim()));
                ui.vertical(|ui| {
                    ui.strong(&tracked.title);
                    let status = if tracked.redirected {
                        "Journal mission · redirected"
                    } else if tracked.details_unknown {
                        "Journal mission · details unavailable"
                    } else {
                        "Journal mission · active"
                    };
                    meta(ui, status);
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if link(ui, "Mission").clicked() { *action = Some(Action::Open(Page::Missions)); }
                    if let Some(total) = tracked.kill_count {
                        meta(ui, format!("{} / {total} targets", tracked.kills));
                    } else if tracked.cargo_total > 0 {
                        meta(ui, format!("{} / {} delivered", tracked.cargo_delivered, tracked.cargo_total));
                    }
                });
            });
        }
    });
}

fn composer(ui: &mut Ui, objective: Option<&str>, input: &mut String, busy: bool) -> Option<Action> {
    let mut action = None;
    panel(ui, 158.0, |ui| {
        let intro = |ui: &mut Ui| {
            ui.horizontal(|ui| {
                Frame::new().corner_radius(10).fill(pal::accent_bg()).inner_margin(10).show(ui, |ui| {
                    ui.label(RichText::new(icon::SPARKLE).size(18.0).color(pal::accent()));
                });
                ui.vertical(|ui| {
                    ui.label(RichText::new("Ask Praetorium").font(display(21.0)));
                    meta(ui, format!("Context · {}", objective.unwrap_or("Current commander and journal")));
                });
            });
            ui.add_space(17.0);
            if objective.is_some() && link(ui, "Open objective conversation").clicked() {
                action = Some(Action::OpenConversation);
            }
        };
        let mut question = None;
        crate::widgets::split(ui, 0.22, 260.0, intro, |ui| {
            let hint = if objective.is_some() { "Ask about your current objective…" } else { "Ask about your ship, cargo or location…" };
            Frame::new().fill(pal::field()).corner_radius(12).inner_margin(10)
                .stroke(Stroke::new(1.0, pal::separator())).show(ui, |ui| {
                ui.horizontal(|ui| {
                    let field = ui.add_sized([(ui.available_width() - 42.0).max(8.0), 30.0],
                        egui::TextEdit::singleline(input).id_salt("dashboard-composer")
                            .char_limit(nexus_ai::agent::MAX_QUESTION_BYTES).hint_text(hint).frame(Frame::new()));
                    let enter = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    let can_send = !busy && !input.trim().is_empty();
                    let button = ui.add_enabled(can_send, egui::Button::new(RichText::new(icon::ARROW_UP).color(pal::on_accent()))
                        .fill(pal::accent()).corner_radius(16).min_size(Vec2::splat(32.0))).on_hover_text("Send question");
                    if can_send && (enter || button.clicked()) {
                        question = Some(std::mem::take(input));
                    }
                });
            });
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                if busy {
                    meta(ui, "An Ask request is in progress. Open Ask to view its status.");
                } else {
                    let followups = if objective.is_some() {
                        ["How far along is my objective?", "What should I do next?", "Explain session earnings"]
                    } else {
                        ["What ship am I flying?", "Where am I?", "Explain session earnings"]
                    };
                    for prompt in followups {
                        if ui.add(egui::Button::new(RichText::new(prompt).size(13.0))
                            .fill(pal::card()).stroke(Stroke::new(1.0, pal::separator()))
                            .corner_radius(9).min_size(Vec2::new(0.0, 32.0))).clicked() {
                            question = Some(prompt.to_owned());
                        }
                    }
                }
            });
        });
        if let Some(question) = question { action = Some(Action::Ask(question)); }
    });
    action
}

/// Headline figure of a card.
fn hero(ui: &mut Ui, text: &str) {
    ui.add(egui::Label::new(RichText::new(text).font(display(30.0)).color(pal::text())).wrap());
}

fn sub(ui: &mut Ui, text: impl Into<String>, color: egui::Color32) {
    ui.add(egui::Label::new(RichText::new(text.into()).size(size::CALLOUT).color(color)).wrap());
}

fn commander(ui: &mut Ui, gs: &GameState) {
    let c = &gs.cmdr;
    detail(ui, icon::USER_CIRCLE, "Commander", |ui| {
        hero(ui, &format!("CMDR {}", c.name));
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(credits(c.credits)).font(display(size::HEADLINE)).color(pal::gold()));
            if let Some(l) = &gs.legal_state {
                badge(ui, l, if l == "Clean" { pal::good() } else { pal::bad() });
            }
            if !c.game_mode.is_empty() {
                badge(ui, &c.game_mode, pal::cyan());
            }
        });
        ui.add_space(8.0);
        Grid::new("ranks").max_col_width(ui.available_width()).num_columns(3).spacing([12.0, 7.0]).show(ui, |ui| {
            for k in [RankKind::Combat, RankKind::Trade, RankKind::Explore, RankKind::Soldier, RankKind::Exobiologist, RankKind::Empire, RankKind::Federation] {
                ui.label(RichText::new(k.label()).color(pal::dim()));
                ui.label(RichText::new(c.rank_name(k)).color(pal::text()));
                ui.scope(|ui| {
                    ui.set_width(72.0);
                    ui.add_space(6.0);
                    match c.rank_progress(k) {
                        Some(p) => bar(ui, p as f32 / 100.0, pal::accent(), 5.0, None).on_hover_text(format!("{p}% to the next rank")),
                        // Promoted this session: the game reports progress again at the next login.
                        None => bar(ui, 0.0, pal::faint(), 5.0, None).on_hover_text("Promoted since the game last reported your progress: it does again when you next log in."),
                    };
                });
                ui.end_row();
            }
        });
        ui.add_space(6.0);
        let unlocked = c.unlocked_engineers().count();
        sub(ui, format!("{} {} engineers unlocked", icon::WRENCH, unlocked), pal::dim());
        if let Some(sq) = &c.squadron {
            sub(ui, format!("{} Squadron: {}", icon::USERS_THREE, sq.name), pal::dim());
        } else if !c.squadron_applications.is_empty() {
            sub(ui, format!("{} Applied to {}", icon::USERS_THREE, c.squadron_applications.join(", ")), pal::dim());
        }
        if let Some(pp) = &c.powerplay {
            sub(ui, format!("{} {} · rank {} · {} merits", icon::CROWN, pp.power, pp.rank, pp.merits), pal::purple());
        }
    });
}

fn ship(ui: &mut Ui, gs: &GameState) {
    panel(ui, 391.0, |ui| {
        header(ui, icon::ROCKET_LAUNCH, "Active ship", |_| {});
        ui.add_space(7.0);
        let Some(s) = gs.fleet.current() else {
            sub(ui, "No ship information yet", pal::dim());
            return;
        };
        let name = if s.name.trim().is_empty() { s.type_name.clone() } else { s.name.clone() };
        let identity = |ui: &mut Ui| {
            hero(ui, &name);
            sub(ui, format!("{} · {}", s.type_name, s.ident), pal::dim());
        };
        let specs = |ui: &mut Ui| {
            let width = ui.available_width().min(218.0);
            ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                ui.allocate_ui_with_layout(Vec2::new(width, 48.0), Layout::left_to_right(Align::Min), |ui| {
                    ui.columns(2, |columns| {
                        for (ui, (title, value)) in columns.iter_mut().zip([
                            ("Max jump range", format!("{:.1} ly", s.max_jump_range)),
                            ("Rebuy", short_credits(s.rebuy)),
                        ]) {
                            ui.with_layout(Layout::top_down(Align::Max), |ui| figure(ui, title, value, pal::text()));
                        }
                    });
                });
            });
        };
        crate::widgets::split(ui, 0.56, 154.0, identity, specs);
        ui.add_space(12.0);
        let (stage, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 147.0), egui::Sense::hover());
        ui.painter().rect_filled(stage, 9.0, pal::field().gamma_multiply(0.55));
        for x in (8..stage.width() as usize).step_by(8) {
            let start = stage.left_center() + Vec2::new(x as f32, 0.0);
            ui.painter().line_segment([start, start + Vec2::new(3.0, 0.0)], Stroke::new(1.0, pal::separator()));
        }
        let width = stage.width().min(360.0);
        let art = egui::Rect::from_center_size(stage.center(), Vec2::new(width, width * (124.0 / 360.0)));
        let asset = egui::include_image!("../../data/dashboard/ship.svg");
        egui::Image::new(asset).paint_at(ui, art);
        for (label, pos, align) in [
            ("Illustrative schematic", stage.left_top() + Vec2::new(14.0, 14.0), Align2::LEFT_TOP),
            ("Generic hull", stage.right_bottom() - Vec2::new(14.0, 12.0), Align2::RIGHT_BOTTOM),
        ] {
            ui.painter().text(pos, align, label, egui::FontId::proportional(11.0), pal::dim());
        }
        ui.add_space(7.0);
        ui.horizontal(|ui| {
            ui.strong("Flight readiness");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                meta(ui, format!("{} engineered modules · {} ship value", s.engineered_modules(), short_credits(s.total_value())));
            });
        });
        let evidence = &gs.fleet.measurements;
        let unknown = || ("Not known yet".to_owned(), None);
        let fuel = match (evidence.fuel_capacity, evidence.fuel, evidence.fuel_current) {
            (Some(0.0), _, _) => ("0 t capacity".to_owned(), None),
            (Some(cap), Some(level), true) => {
                let fraction = (level / cap) as f32;
                let color = if fraction < 0.25 { pal::bad() } else if fraction < 0.5 { pal::warn() } else { pal::accent() };
                (format!("{level:.1} / {cap:.0} t"), Some((fraction, color)))
            }
            (Some(cap), Some(level), false) => (format!("Last known {level:.1} / {cap:.0} t"), None),
            (Some(cap), None, _) => (format!("{cap:.0} t capacity"), None),
            (None, _, _) => unknown(),
        };
        let hull = evidence.hull_health.map_or_else(unknown, |health| {
            let color = if health < 0.5 { pal::bad() } else { pal::accent() };
            (format!("{:.0}%", health * 100.0), Some((health as f32, color)))
        });
        let hold = &gs.inventory.cargo;
        let cargo = match evidence.cargo_capacity {
            Some(0) => ("No cargo racks".to_owned(), None),
            Some(cap) if !hold.updated.is_zero() && hold.updated >= evidence.since => {
                let used = hold.total();
                (format!("{used} / {cap} t"), Some((used as f32 / cap as f32, pal::accent())))
            }
            Some(cap) => (format!("{cap} t capacity"), None),
            None => unknown(),
        };
        let readiness = [("Fuel", fuel), ("Hull", hull), ("Cargo", cargo)];
        let render_meter = |ui: &mut Ui, (label, (text, meter)): (&str, (String, Option<(f32, egui::Color32)>))| {
            ui.horizontal_wrapped(|ui| {
                meta(ui, label);
                ui.label(RichText::new(text).font(display(13.0)));
            });
            if let Some((fraction, color)) = meter {
                bar(ui, fraction, color, 6.0, None);
            }
        };
        if ui.available_width() >= 320.0 {
            ui.columns(3, |columns| {
                for (ui, item) in columns.iter_mut().zip(readiness) {
                    render_meter(ui, item);
                }
            });
        } else {
            for item in readiness { render_meter(ui, item); }
        }
    });
}

fn location_overview(ui: &mut Ui, gs: &GameState, open: &mut Option<super::Page>) {
    let l = &gs.location;
    let system = gs.exploration.current_system();
    panel(ui, 263.0, |ui| {
        header(ui, icon::MAP_PIN, "Current location", |ui| {
            if link(ui, "System details").clicked() { jump(ui, Section::System); }
        });
        ui.add_space(7.0);
        crate::widgets::split(ui, 0.48, 130.0, |ui| {
            hero(ui, if l.system.is_empty() { "Unknown" } else { &l.system });
            if let Some(station) = l.station.as_ref().filter(|_| l.docked) {
                ui.strong(&station.name);
                meta(ui, format!("Docked · {}", station.station_type));
                let services = [("shipyard", "Shipyard"), ("outfitting", "Outfitting"), ("commodities", "Market"),
                    ("engineer", "Engineer"), ("vistagenomics", "Vista Genomics"), ("exploration", "Cartographics")];
                let available = services.into_iter().filter_map(|(key, name)| station.has_service(key).then_some(name))
                    .collect::<Vec<_>>().join(" · ");
                if !available.is_empty() { meta(ui, available); }
            } else {
                sub(ui, l.situation(), pal::dim());
            }
            if !l.info.economy.is_empty() {
                meta(ui, [l.info.economy.as_str(), l.info.security.as_str()].into_iter()
                    .filter(|text| !text.is_empty()).collect::<Vec<_>>().join(" · "));
            }
        }, |ui| {
            if let Some(target) = &l.fsd_target {
                ui.strong("Navigation target");
                hero(ui, &target.name);
                meta(ui, format!("{}{}", target.star_class,
                    target.remaining_jumps.map(|jumps| format!(" · {jumps} jumps left")).unwrap_or_default()));
            } else if let Some(body) = system.and_then(|survey| {
                let body = survey.bodies.values().filter(|body| body.has_scan && body.planet_class.is_some())
                    .max_by_key(|body| (l.body.as_deref() == Some(body.name.as_str()), body.mapped, body.value.mapped, &body.name))?;
                Some(body)
            }) {
                ui.strong("Recorded survey body");
                ui.horizontal(|ui| {
                    ui.add(egui::Image::new(egui::include_image!("../../data/dashboard/destination.svg"))
                        .fit_to_exact_size(Vec2::splat(62.0)));
                    ui.vertical(|ui| {
                        ui.label(RichText::new(&body.name).font(display(19.0)));
                        let class = body.planet_class.as_deref().unwrap_or_default();
                        meta(ui, if body.mapped { format!("Mapped · {class}") } else { class.to_owned() });
                    });
                });
                meta(ui, "Illustrative body view");
            } else {
                ui.strong("Survey context");
                meta(ui, "No planetary scan recorded in this system.");
            }
        });
        ui.add_space(6.0);
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            if let Some(survey) = system {
                let scanned = survey.scanned_bodies();
                let text = match survey.fss_body_count {
                    Some(total) if total > 0 => format!("{scanned} of {total} bodies scanned"),
                    _ => format!("{scanned} bodies scanned · total unknown"),
                };
                ui.label(RichText::new(format!("{}  {text}", icon::CIRCLE_HALF)).color(pal::dim()));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if link(ui, "Open navigation").clicked() { *open = Some(super::Page::Navigation); }
                if link(ui, "Location details").clicked() { jump(ui, Section::Location); }
            });
        });
    });
}

fn figure(ui: &mut Ui, title: &str, value: String, color: Color32) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        ui.label(RichText::new(value).font(display(21.0)).color(color));
        meta(ui, title);
    });
}

fn location(ui: &mut Ui, gs: &GameState) {
    let l = &gs.location;
    detail(ui, icon::MAP_PIN, "Location and station services", |ui| {
        hero(ui, if l.system.is_empty() { "Unknown" } else { &l.system });
        sub(ui, l.situation(), pal::accent_soft());
        if let Some(b) = &l.body
            && !b.is_empty()
            && l.station.as_ref().is_none_or(|s| !l.docked || (s.name != *b && s.journal_name != *b))
        {
            sub(ui, format!("{} {}", icon::PLANET, b), pal::dim());
        }
        ui.add_space(8.0);
        let i = &l.info;
        Grid::new("locgrid").max_col_width(ui.available_width()).num_columns(2).spacing([14.0, 6.0]).show(ui, |ui| {
            if i.population > 0 {
                kv(ui, "Population", nexus_data::names::compact_credits(i.population as i64));
                kv(ui, "Allegiance", i.allegiance.clone());
                kv(ui, "Government", i.government.clone());
                kv(ui, "Economy", if i.second_economy.is_empty() || i.second_economy == "None" { i.economy.clone() } else { format!("{} / {}", i.economy, i.second_economy) });
                kv(ui, "Security", i.security.clone());
                if let Some(f) = &i.controlling_faction {
                    kv(ui, "Controlled by", f.clone());
                }
            } else if !l.system.is_empty() {
                kv(ui, "Population", "Unpopulated");
            }
            if let Some(p) = &i.controlling_power {
                kv(ui, "Power", format!("{} ({})", p, i.powerplay_state.clone().unwrap_or_default()));
            }
            if let Some(pos) = l.star_pos {
                kv(ui, "From Sol", format!("{:.1} ly", nexus_model::location::distance(pos, [0.0, 0.0, 0.0])));
            }
        });
        if let Some(st) = l.station.as_ref().filter(|_| l.docked) {
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                badge(ui, &st.station_type, pal::cyan());
                if let Some(p) = &st.pads {
                    badge(ui, &format!("Pads L{} M{} S{}", p.large, p.medium, p.small), pal::gray());
                }
                for (svc, label) in [("shipyard", "Shipyard"), ("outfitting", "Outfitting"), ("commodities", "Market"), ("engineer", "Engineer"), ("vistagenomics", "Vista Genomics"), ("exploration", "Cartographics")] {
                    if st.has_service(svc) {
                        badge(ui, label, pal::good());
                    }
                }
            });
        }
        if let Some(t) = &l.fsd_target {
            ui.add_space(6.0);
            sub(ui, format!("{} Target: {} ({}){}", icon::CROSSHAIR, t.name, t.star_class, t.remaining_jumps.map(|j| format!(" · {j} jumps left")).unwrap_or_default()), pal::cyan());
        }
        let route = gs.route_remaining();
        if let Some(dest) = route.last() {
            let jumps = if route.len() == 1 { "1 jump".to_string() } else { format!("{} jumps", route.len()) };
            sub(ui, format!("{} Route: {jumps} to {}", icon::PATH, dest.star_system), pal::dim());
        }
    });
}

fn session(ui: &mut Ui, gs: &GameState) {
    let s = &gs.session;
    panel(ui, 346.0, |ui| {
        header(ui, icon::WALLET, "Finances & session", |ui| {
            if link(ui, "Session details").clicked() { jump(ui, Section::Session); }
        });
        ui.add_space(10.0);
        let delta = gs.cmdr.credits - s.start_credits;
        crate::widgets::split(ui, 0.62, 180.0, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    meta(ui, "Credit balance");
                    ui.label(RichText::new(credits(gs.cmdr.credits)).font(display(36.0)));
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    figure(ui, "Balance change", short_credits(delta), if delta >= 0 { pal::good() } else { pal::bad() });
                });
            });
            ui.add_space(10.0);
            session_balance(ui, gs);
            ui.separator();
            ui.horizontal(|ui| {
                money(ui, "Income", s.income, pal::good());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    money(ui, "Spent", -s.expenses, pal::bad());
                });
            });
        }, |ui| {
            meta(ui, "Flight activity");
            let now = if s.active() { Timestamp::now() } else { s.end.unwrap_or(gs.last_event) };
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 20.0;
                figure(ui, "Elapsed", duration(s.duration_secs(now)), pal::text());
                figure(ui, "Jumps", s.jumps.to_string(), pal::text());
                figure(ui, "Distance", format!("{:.0} ly", s.distance_ly), pal::text());
            });
            ui.separator();
            metric(ui, "Bodies scanned / mapped", format!("{} / {}", s.bodies_scanned, s.bodies_mapped));
            metric(ui, "Organics analysed", s.organics_analysed.to_string());
            metric(ui, "Missions completed", s.missions_completed.to_string());
            ui.add_space(4.0);
            let width = (ui.available_width() - 20.0).max(0.0);
            Frame::new().fill(pal::field()).corner_radius(10).inner_margin(10).show(ui, |ui| {
                ui.set_min_width(width);
                meta(ui, "Unredeemed data · estimates");
                metric(ui, "Cartographics", short_credits(gs.exploration.unsold_value()));
                metric(ui, "Exobiology", short_credits(gs.exobio.unsold_value()));
            });
        });
    });
}

fn metric(ui: &mut Ui, label: &str, value: String) {
    ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 19.0), Layout::left_to_right(Align::Center), |ui| {
        ui.label(RichText::new(label).size(13.0).color(pal::dim()));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(RichText::new(value).font(display(13.0)));
        });
    });
}

fn money(ui: &mut Ui, label: &str, value: i64, tint: Color32) {
    ui.label(RichText::new(format!("{label}  {}", short_credits(value))).size(13.0).color(tint))
        .on_hover_text(credits(value));
}

fn system(ui: &mut Ui, gs: &GameState) {
    detail(ui, icon::PLANET, "System survey", |ui| {
        let Some(sys) = gs.exploration.current_system() else {
            sub(ui, "No scan data for this system yet.", pal::dim());
            return;
        };
        let scanned = sys.scanned_bodies();
        let total = sys.fss_body_count.unwrap_or(0) as usize;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 22.0;
            crate::widgets::stat(ui, "bodies scanned", if total > 0 { format!("{scanned}/{total}") } else { scanned.to_string() }, pal::text());
            crate::widgets::stat(ui, "value now", short_credits(sys.value()), pal::gold());
            crate::widgets::stat(ui, "if mapped", short_credits(sys.potential_value()), pal::accent());
        });
        if total > 0 {
            ui.add_space(4.0);
            bar(ui, scanned as f32 / total as f32, pal::mint(), 6.0, None);
        }
        let bio = sys.bio_signal_total();
        if bio > 0 {
            ui.add_space(4.0);
            sub(ui, format!("{} {} biological signals", icon::PLANT, bio), pal::good());
        }
        let mut notable: Vec<_> = sys.bodies.values().filter(|b| b.has_scan).collect();
        notable.sort_by_key(|b| std::cmp::Reverse(b.value.mapped));
        for b in notable.iter().take(4) {
            let tags = nexus_model::exploration::interesting(b, sys);
            if tags.is_empty() && b.value.mapped < 300_000 {
                continue;
            }
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(b.short_name(&sys.name)).color(pal::text()));
                ui.label(RichText::new(short_credits(b.value.mapped)).color(pal::gold()));
                for t in tags.iter().take(2) {
                    badge(ui, t.label(), pal::accent());
                }
            });
        }
        ui.add_space(6.0);
        sub(ui, format!("Unsold cartographic data: {}", short_credits(gs.exploration.unsold_value())), pal::dim());
        sub(ui, format!("Unsold exobiology: {}", short_credits(gs.exobio.unsold_value())), pal::dim());
    });
}

fn holdings(ui: &mut Ui, gs: &GameState, hidden_depots: &[u64]) {
    detail(ui, icon::VAULT, "Holdings", |ui| {
        Grid::new("holdgrid").max_col_width(ui.available_width()).num_columns(2).spacing([14.0, 6.0]).show(ui, |ui| {
            kv(ui, "Ships owned", format!("{} ({})", gs.fleet.ships.len(), short_credits(gs.fleet.total_value())));
            let m = &gs.inventory.materials;
            kv(
                ui,
                "Materials",
                format!(
                    "{} raw · {} mfd · {} enc",
                    m.total(nexus_model::inventory::MaterialCategory::Raw),
                    m.total(nexus_model::inventory::MaterialCategory::Manufactured),
                    m.total(nexus_model::inventory::MaterialCategory::Encoded)
                ),
            );
            kv(ui, "Ship locker", format!("{} items", gs.inventory.ship_locker.total()));
            kv(ui, "Active missions", gs.missions.active.len().to_string());
        });
        // The commander's own carrier and their squadron's; a scrapped one isn't a holding any more.
        let now = Timestamp::now();
        for (kind, c) in gs.carriers(now) {
            ui.add_space(10.0);
            let glyph = if kind == CarrierKind::Squadron { icon::USERS_THREE } else { icon::ANCHOR };
            ui.label(RichText::new(format!("{glyph} {}", crate::pages::carrier::carrier_name(kind, c))).font(display(size::HEADLINE)).color(pal::text()));
            let what = if kind == CarrierKind::Squadron { "Squadron carrier · " } else { "" };
            sub(ui, format!("{what}{} · Last confirmed: {} · {} t tritium · {}", c.callsign, c.system.as_deref().unwrap_or("unknown"), c.fuel, short_credits(c.finance.carrier_balance)), pal::dim());
            if let Some(line) = crate::pages::carrier::decommission_line(c) {
                sub(ui, line, pal::bad());
            }
            if let Some((line, colr)) = crate::pages::carrier::jump_timer_line(c, now) {
                sub(ui, line, colr);
                ui.ctx().request_repaint_after(std::time::Duration::from_secs(1));
            }
        }
        for d in gs.colonisation.active_depots(nexus_journal::Timestamp::now()).filter(|d| !hidden_depots.contains(&d.market_id)).take(2) {
            ui.add_space(6.0);
            sub(ui, format!("{} {} · {:.0}%", icon::BUILDINGS, d.station.clone().unwrap_or_else(|| d.system.clone()), d.progress * 100.0), pal::text());
            bar(ui, d.progress as f32, pal::good(), 6.0, None);
        }
    });
}

fn feed(ui: &mut Ui, gs: &GameState) {
    detail(ui, icon::PULSE, "Recent activity", |ui| {
        if gs.feed.is_empty() {
            sub(ui, "Nothing yet. Events appear here as you play.", pal::dim());
            return;
        }
        ui.add_space(4.0);
        for (i, f) in gs.feed.iter().rev().take(40).enumerate() {
            if i > 0 {
                let r = ui.available_rect_before_wrap();
                ui.painter().hline(r.x_range(), r.top() - 3.0, egui::Stroke::new(1.0, pal::separator()));
            }
            ui.horizontal(|ui| {
                ui.set_min_height(24.0);
                ui.add_sized([104.0, 20.0], egui::Label::new(RichText::new(f.ts.to_local_string("%d %b %H:%M")).size(size::FOOTNOTE).color(pal::dim())));
                ui.add_sized([150.0, 20.0], egui::Label::new(RichText::new(&f.event).size(size::CALLOUT).color(pal::accent_soft())).truncate());
                ui.add(egui::Label::new(RichText::new(&f.text).color(pal::text())).wrap());
            });
        }
    });
}


fn balance_samples(gs: &GameState) -> Vec<(Timestamp, i64)> {
    let start = gs.session.start;
    let end = gs.session.end.unwrap_or(gs.last_event);
    gs.history.credit_samples.iter().copied()
        .filter(|(at, _)| !start.is_zero() && (start..=end).contains(at))
        .collect()
}

fn session_balance(ui: &mut Ui, gs: &GameState) {
    use egui_plot::{AxisHints, Line, Plot, Points, log_grid_spacer};
    ui.label(RichText::new("Recorded session balance change").font(display(12.0)).color(pal::dim()));
    let samples = balance_samples(gs);
    let Some(&(_, first)) = samples.first() else {
        meta(ui, "No balance observations recorded in this session.");
        ui.add_space(122.0);
        return;
    };
    let last = samples.last().map_or(first, |point| point.1);
    let points: Vec<_> = samples.iter().map(|(at, balance)| {
        [((at.0 - gs.session.start.0) as f64) / 60.0, (balance - first) as f64]
    }).collect();
    Plot::new("dashboard-session-balance")
        .height(117.0)
        .include_y(0.0)
        .show_background(false)
        .show_grid([false, true])
        .allow_drag(false)
        .allow_scroll(false)
        .allow_zoom(false)
        .x_grid_spacer(log_grid_spacer(2))
        .y_grid_spacer(log_grid_spacer(2))
        .custom_x_axes(vec![AxisHints::new_x().label_spacing(42.0..=65.0)
            .tick_label_font(egui::FontId::proportional(11.0)).tick_label_color(pal::faint())
            .formatter(|mark, _| format!("{:.0} min", mark.value))])
        .custom_y_axes(vec![AxisHints::new_y().label_spacing(17.0..=24.0)
            .tick_label_font(egui::FontId::proportional(11.0)).tick_label_color(pal::faint())
            .formatter(|mark, _| short_credits(mark.value as i64))])
        .label_formatter(move |hover| {
            let (minutes, value) = crate::widgets::hover_xy(hover);
            Some(format!("{minutes:.1} min · {}", credits(first + value as i64)))
        })
        .show(ui, |plot| {
            if points.len() > 1 {
                plot.line(Line::new("Session balance", points.clone()).color(pal::accent()).width(2.0).fill(0.0).fill_alpha(0.14));
            }
            plot.points(Points::new("Recorded balances", points).color(pal::accent()).radius(3.5));
        });
    meta(ui, format!("First {} · Latest {}", credits(first), credits(last)));
}
