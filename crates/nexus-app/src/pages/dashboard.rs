use crate::game_media::{Catalogue, Subject};
use crate::theme::{display, pal, size};
use crate::widgets::{self, GAP, badge, bar, credits, duration, kv, short_credits};
use egui::{Align, Color32, Frame, Grid, Layout, RichText, Stroke, Ui, Vec2};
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
enum Section { Commander, Location, System, Session }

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
            let context = if location.system.is_empty() || situation == location.system {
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
    ui.add_space(13.0);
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
    media: &Catalogue,
) -> Option<Action> {
    let target = ui.ctx().data_mut(|data| data.remove_temp::<Option<Section>>(egui::Id::new("dashboard-section")).flatten());
    let mut destination = None;
    let mut open = None;
    // ScrollArea's content height may be infinite. Use the visible client below the fixed chrome.
    let height = ui.clip_rect().height();
    let mission = objective.and_then(|item| memory.and_then(|memory| memory.mission_view(item.id)));
    // Budget the two full card rows, composer and start of the lower cards.
    // A contract follows the composer, so it does not affect this decision.
    let compact = height < 800.0 || ui.available_width() < 1350.0;
    widgets::split_min(ui, 0.56, 475.0, 410.0, |ui| {
        objective_card(ui, gs, objective, memory.is_some(), mission.as_ref(), live, &mut destination);
        if !compact {
            gap(ui);
            session(ui, gs);
        }
    }, |ui| {
        ship(ui, gs, media);
        if !compact {
            gap(ui);
            location(ui, gs, media, target, &mut open);
        }
    });
    gap(ui);
    if let Some(action) = composer(ui, objective.map(|item| item.draft.title.as_str()), input, busy) {
        destination = Some(action);
    }
    gap(ui);
    if compact {
        overview(ui, gs);
        gap(ui);
    }
    contract(ui, gs, &mut destination);
    if let Some(mission) = &mission {
        detail(ui, icon::TARGET, "Mission evidence", |ui| {
            ui.strong(mission.status.as_str());
            super::response::timeline(ui, &mission.timeline);
        });
        gap(ui);
    }
    if compact {
        widgets::split_min(ui, 0.54, 475.0, 410.0, |ui| session(ui, gs),
            |ui| location(ui, gs, media, target, &mut open));
        gap(ui);
    }
    destination = destination.or(open.map(Action::Open));
    crate::widgets::split(ui, 0.47, 340.0, |ui| {
        anchor(ui, Section::Commander, target);
        commander(ui, gs);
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
    }, |ui| {
        crate::widgets::split(ui, 0.43, 265.0, |ui| {
            holdings(ui, gs, hidden_depots);
        }, |ui| {
            feed(ui, gs);
        });
    });
    destination
}

/// One glanceable row ahead of the unabridged cards. The toolbar already shows the balance.
fn overview(ui: &mut Ui, gs: &GameState) {
    let session = &gs.session;
    let delta = gs.cmdr.credits - session.start_credits;
    let now = if session.active() { Timestamp::now() } else { session.end.unwrap_or(gs.last_event) };
    let elapsed = duration(session.duration_secs(now));
    let system = &gs.location.system;
    let location = if system.is_empty() {
        gs.location.situation()
    } else if let Some(scan) = gs.exploration.current_system() {
        format!("{system} · {} scanned", scan.scanned_bodies())
    } else {
        system.clone()
    };
    let items = [
        (icon::WALLET, "Finances & session", format!("{} change · {elapsed}", short_credits(delta))),
        (icon::MAP_PIN, "Current location", location),
        (icon::USER_CIRCLE, "Commander", format!("Engineers unlocked  {}", gs.cmdr.unlocked_engineers().count())),
        (icon::VAULT, "Holdings", format!("Ships owned  {} · {}", gs.fleet.ships.len(), short_credits(gs.fleet.total_value()))),
        (icon::PULSE, "Recent activity", gs.feed.back().map_or_else(|| "Nothing yet".into(),
            |event| format!("{} · {}", event.ts.to_local_string("%H:%M"), event.event))),
    ];
    panel(ui, |ui| {
        let widths = items.each_ref().map(|(_, label, value)| {
            let heading = widgets::line_width(ui, label, display(14.0)) + 34.0;
            heading.max(widgets::line_width(ui, value, egui::TextStyle::Body.resolve(ui.style())).min(260.0))
        });
        widgets::measured_rows(ui, &widths, |ui, i| {
            let (glyph, title, value) = &items[i];
            ui.label(RichText::new(format!("{glyph}  {title}")).font(display(14.0)).color(pal::dim()));
            let reading = ui.add(egui::Label::new(value.as_str()).wrap());
            if i == 0 { reading.on_hover_text(credits(delta)); }
        });
    });
}

fn gap(ui: &mut Ui) {
    ui.add_space(GAP - 2.0 - ui.spacing().item_spacing.y);
}

fn frame(inset: i8) -> Frame {
    Frame::new().fill(pal::card()).corner_radius(16).inner_margin(inset)
        .stroke(Stroke::new(1.0, pal::separator()))
}

fn panel(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    let width = (ui.available_width() - 34.0).max(0.0);
    let inset = if ui.clip_rect().height() < 560.0 { 8 } else { 16 };
    frame(16).inner_margin(egui::Margin::symmetric(16, inset)).show(ui, |ui| {
        ui.set_min_width(width);
        ui.spacing_mut().item_spacing.y = 2.0;
        add(ui);
    });
}

fn detail(ui: &mut Ui, glyph: &str, title: &str, add: impl FnOnce(&mut Ui)) {
    panel(ui, |ui| {
        header(ui, glyph, title, |_| {});
        ui.add_space(4.0);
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
    has_memory: bool, mission: Option<&crate::objectives::mission::MissionView>, live: bool, action: &mut Option<Action>,
) {
    use super::Page;
    panel(ui, |ui| {
        header(ui, icon::TARGET, "Active objective", |ui| {
            if link(ui, "All objectives").clicked() { *action = Some(Action::Open(Page::Objectives)); }
        });
        ui.add_space(3.0);
        widgets::split_min(ui, 0.59, 250.0, 220.0, |ui| {
            if let Some(objective) = objective {
                hero(ui, &objective.draft.title);
                sub(ui, objective.draft.criterion.summary(), pal::dim());
                ui.add_space(4.0);
                if let Some(progress) = objective.current_progress(live.then_some(gs)) {
                    let criterion = &objective.draft.criterion;
                    let target = criterion.target();
                    if target > 0 {
                        let confirmed = criterion.amount(progress.confirmed);
                        let goal = criterion.amount(target);
                        let amount = format!("{confirmed} of {goal}");
                        if widgets::line_width(ui, &amount, display(28.0)) <= ui.available_width() {
                            ui.label(RichText::new(amount).font(display(28.0)));
                        } else {
                            ui.label(RichText::new(confirmed).font(display(28.0)));
                            ui.label(RichText::new(format!("of {goal}")).font(display(28.0)));
                        }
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
                hero(ui, if has_memory { "No active objective" } else { "Objective records unavailable" });
            }
            if !live { meta(ui, "Journal offline · showing available recorded data"); }
        }, |ui| {
            let width = (ui.available_width() - 24.0).max(0.0);
            ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                Frame::new().fill(pal::accent_bg()).corner_radius(12).inner_margin(12).show(ui, |ui| {
                    ui.allocate_ui_with_layout(Vec2::new(width, 82.0), Layout::top_down(Align::Min), |ui| {
                        ui.set_width(width);
                        let next = mission.and_then(|mission| mission.action.as_deref());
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
                        ui.add_space(3.0);
                        if crate::widgets::primary_button(ui, "Open Objectives").clicked() {
                            *action = Some(Action::Open(Page::Objectives));
                        }
                    });
                });
            });
        });
        if let Some(mission) = mission {
            ui.separator();
            ui.strong(mission.status.as_str());
        }
    });
}

fn contract(ui: &mut Ui, gs: &GameState, action: &mut Option<Action>) {
    use super::Page;
    if let Some(tracked) = gs.missions.active.values().max_by_key(|mission| mission.accepted) {
        panel(ui, |ui| {
            let count = if let Some(total) = tracked.kill_count {
                format!("{} / {total} targets", tracked.kills)
            } else if tracked.cargo_total > 0 {
                format!("{} / {} delivered", tracked.cargo_delivered, tracked.cargo_total)
            } else { String::new() };
            let reserve = widgets::line_width(ui, &count, egui::FontId::proportional(12.0)).max(90.0);
            widgets::split_min(ui, 1.0, 165.0, reserve, |ui| {
                    ui.strong(format!("{}  {}", icon::PACKAGE, tracked.title));
                    let status = if tracked.redirected {
                        "Journal mission · redirected"
                    } else if tracked.details_unknown {
                        "Journal mission · details unavailable"
                    } else {
                        "Journal mission · active"
                    };
                    meta(ui, status);
            }, |ui| {
                ui.with_layout(Layout::top_down(Align::Max), |ui| {
                    if !count.is_empty() { meta(ui, count); }
                    if link(ui, "Mission").clicked() { *action = Some(Action::Open(Page::Missions)); }
                });
            });
        });
        gap(ui);
    }
}

fn composer(ui: &mut Ui, objective: Option<&str>, input: &mut String, busy: bool) -> Option<Action> {
    let mut action = None;
    panel(ui, |ui| {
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
            ui.add_space(3.0);
            if objective.is_some() && link(ui, "Open objective conversation").clicked() {
                action = Some(Action::OpenConversation);
            }
        };
        let mut question = None;
        widgets::split_min(ui, 0.30, 260.0, 310.0, intro, |ui| {
            let hint = if objective.is_some() { "Ask about your current objective…" } else { "Ask about your ship, cargo or location…" };
            Frame::new().fill(pal::field()).corner_radius(12).inner_margin(6)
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
            ui.add_space(4.0);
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
                            .corner_radius(9).min_size(Vec2::new(0.0, 28.0))).clicked() {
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
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(format!("CMDR {}", c.name)).font(display(18.0)));
            ui.label(RichText::new(credits(c.credits)).font(display(14.0)).color(pal::gold()));
            if let Some(l) = &gs.legal_state {
                badge(ui, l, if l == "Clean" { pal::good() } else { pal::bad() });
            }
            if !c.game_mode.is_empty() {
                badge(ui, &c.game_mode, pal::cyan());
            }
        });
        let ranks = [RankKind::Combat, RankKind::Trade, RankKind::Explore, RankKind::Soldier,
            RankKind::Exobiologist, RankKind::Empire, RankKind::Federation];
        let rank_rows = |ui: &mut Ui, ranks: &[RankKind], id: &str| {
            Grid::new(id).max_col_width(ui.available_width()).num_columns(3).min_row_height(17.0).spacing([8.0, 2.0]).show(ui, |ui| {
                for &kind in ranks {
                    ui.label(RichText::new(kind.label()).size(13.0).color(pal::dim()));
                    ui.label(RichText::new(c.rank_name(kind)).size(13.0).color(pal::text()));
                    ui.scope(|ui| {
                        ui.set_width(56.0);
                        ui.add_space(3.0);
                        match c.rank_progress(kind) {
                            Some(p) => bar(ui, p as f32 / 100.0, pal::accent(), 5.0, None).on_hover_text(format!("{p}% to the next rank")),
                            None => bar(ui, 0.0, pal::faint(), 5.0, None).on_hover_text("Promoted since the game last reported your progress: it does again when you next log in."),
                        };
                    });
                    ui.end_row();
                }
            });
        };
        ui.add_space(3.0);
        if ui.available_width() >= 548.0 {
            ui.columns(2, |columns| {
                rank_rows(&mut columns[0], &ranks[..4], "ranks-first");
                rank_rows(&mut columns[1], &ranks[4..], "ranks-second");
            });
        } else {
            rank_rows(ui, &ranks, "ranks-all");
        }
        ui.add_space(3.0);
        ui.horizontal_wrapped(|ui| {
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
    });
}

fn ship(ui: &mut Ui, gs: &GameState, media: &Catalogue) {
    panel(ui, |ui| {
        header(ui, icon::ROCKET_LAUNCH, "Active ship", |_| {});
        let Some(s) = gs.fleet.current() else {
            sub(ui, "No ship information yet", pal::dim());
            return;
        };
        let name = if s.name.trim().is_empty() { &s.type_name } else { &s.name };
        let identity = |ui: &mut Ui| {
            hero(ui, name);
            sub(ui, format!("{} · {}", s.type_name, s.ident), pal::dim());
            figures(ui, &[
                ("Max jump range", format!("{:.1} ly", s.max_jump_range), pal::text()),
                ("Rebuy", short_credits(s.rebuy), pal::text()),
            ]);
        };
        if let Some(texture) = media.image(Subject::Ship, &s.ship_type) {
            let required = widgets::line_width(ui, name, display(30.0));
            let image = (ui.available_width() - required - GAP).clamp(118.0, 208.0);
            widgets::split_min(ui, 1.0, 240.0, image, identity, |ui| {
                media_tile(ui, texture, 104.0, &s.type_name);
            });
        } else {
            identity(ui);
        }
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            ui.strong("Flight readiness");
            meta(ui, format!("{} engineered modules · {} ship value", s.engineered_modules(), short_credits(s.total_value())));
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
        let widths = readiness.each_ref().map(|(label, (text, _))| {
            widgets::line_width(ui, label, egui::FontId::proportional(12.0))
                + ui.spacing().item_spacing.x + widgets::line_width(ui, text, display(13.0))
        });
        widgets::measured_rows(ui, &widths, |ui, i| {
            let (label, (text, meter)) = &readiness[i];
            ui.horizontal_wrapped(|ui| {
                meta(ui, *label);
                ui.label(RichText::new(text).font(display(13.0)));
            });
            if let Some((fraction, color)) = *meter {
                bar(ui, fraction, color, 6.0, None);
            }
        });
    });
}

fn media_tile(ui: &mut Ui, texture: &egui::TextureHandle, height: f32, subject: &str) {
    let image = egui::Image::new((texture.id(), texture.size_vec2()))
        .max_size(Vec2::new(ui.available_width(), height)).corner_radius(8.0).alt_text(subject);
    ui.with_layout(Layout::top_down(Align::Max), |ui| {
        ui.add(image);
        meta(ui, crate::game_media::ATTRIBUTION);
    });
}

fn location(
    ui: &mut Ui, gs: &GameState, media: &Catalogue, section: Option<Section>, open: &mut Option<super::Page>,
) {
    let l = &gs.location;
    let system = gs.exploration.current_system();
    panel(ui, |ui| {
        let inline_links = ui.available_width() >= 492.0;
        let nav_links = |ui: &mut Ui| {
            if link(ui, "System details").clicked() { jump(ui, Section::System); }
            if link(ui, "Location details").clicked() { jump(ui, Section::Location); }
        };
        header(ui, icon::MAP_PIN, "Current location", |ui| {
            if link(ui, "Open navigation").clicked() { *open = Some(super::Page::Navigation); }
            if inline_links { nav_links(ui); }
        });
        crate::widgets::split(ui, 0.53, 145.0, |ui| {
            hero(ui, if l.system.is_empty() { "Unknown" } else { &l.system });
            if let Some(station) = l.station.as_ref().filter(|_| l.docked) {
                ui.strong(&station.name);
                meta(ui, format!("Docked · {}", station.station_type));
                if let Some(texture) = media.image(Subject::StationClass, &station.station_type) {
                    media_tile(ui, texture, 62.0, "Representative station class");
                    meta(ui, "Representative station class");
                }
                if let Some(p) = &station.pads {
                    meta(ui, format!("Pads L{} M{} S{}", p.large, p.medium, p.small));
                }
                let services = [("shipyard", "Shipyard"), ("outfitting", "Outfitting"), ("commodities", "Market"),
                    ("engineer", "Engineer"), ("vistagenomics", "Vista Genomics"), ("exploration", "Cartographics")];
                let available = services.into_iter().filter_map(|(key, name)| station.has_service(key).then_some(name))
                    .collect::<Vec<_>>().join(" · ");
                if !available.is_empty() { sub(ui, available, pal::dim()); }
            } else {
                sub(ui, l.situation(), pal::accent_soft());
            }
            if let Some(b) = &l.body
                && !b.is_empty()
                && l.station.as_ref().is_none_or(|s| !l.docked || (s.name != *b && s.journal_name != *b))
            {
                sub(ui, format!("{} {}", icon::PLANET, b), pal::dim());
            }
        }, |ui| {
            anchor(ui, Section::System, section);
            if let Some(target) = &l.fsd_target {
                ui.strong("Navigation target");
                ui.label(RichText::new(&target.name).font(display(18.0)));
                meta(ui, format!("{}{}", target.star_class,
                    target.remaining_jumps.map(|jumps| format!(" · {jumps} jumps left")).unwrap_or_default()));
            } else if let Some(body) = system.and_then(|survey| {
                survey.bodies.values().filter(|body| body.has_scan && body.planet_class.is_some())
                    .max_by_key(|body| (l.body.as_deref() == Some(body.name.as_str()), body.mapped, body.value.mapped, &body.name))
            }) {
                let class = body.planet_class.as_deref().unwrap_or_default();
                ui.label(RichText::new(&body.name).font(display(18.0)));
                meta(ui, if body.mapped { format!("Mapped · {class}") } else { class.to_owned() });
                if let Some(texture) = media.image(Subject::BodyClass, class) {
                    media_tile(ui, texture, 62.0, "Representative body class");
                    meta(ui, "Representative body class");
                }
            } else {
                meta(ui, "No planetary scan recorded in this system.");
            }
        });
        system_readings(ui, system);
        let route = gs.route_remaining();
        if let Some(dest) = route.last() {
            let jumps = if route.len() == 1 { "1 jump".to_string() } else { format!("{} jumps", route.len()) };
            sub(ui, format!("{} Route: {jumps} to {}", icon::PATH, dest.star_system), pal::dim());
        }
        ui.separator();
        anchor(ui, Section::Location, section);
        let i = &l.info;
        let mut facts = Vec::new();
        if i.population > 0 {
            facts.push(("Population", nexus_data::names::compact_credits(i.population as i64)));
            facts.push(("Allegiance", i.allegiance.clone()));
            facts.push(("Government", i.government.clone()));
            let economy = if i.second_economy.is_empty() || i.second_economy == "None" {
                i.economy.clone()
            } else {
                format!("{} / {}", i.economy, i.second_economy)
            };
            facts.push(("Economy", economy));
            facts.push(("Security", i.security.clone()));
            if let Some(f) = &i.controlling_faction { facts.push(("Controlled by", f.clone())); }
        } else if !l.system.is_empty() {
            facts.push(("Population", "Unpopulated".to_owned()));
        }
        if let Some(p) = &i.controlling_power {
            facts.push(("Power", format!("{} ({})", p, i.powerplay_state.as_deref().unwrap_or_default())));
        }
        if let Some(pos) = l.star_pos {
            facts.push(("From Sol", format!("{:.1} ly", nexus_model::location::distance(pos, [0.0, 0.0, 0.0]))));
        }
        let render_facts = |ui: &mut Ui, id: &str, rows: &[(&str, String)]| {
            Grid::new(id).num_columns(2).max_col_width((ui.available_width() - 75.0).max(82.0))
                .min_row_height(18.0).spacing([8.0, 1.0]).show(ui, |ui| {
                    for (label, value) in rows {
                        kv(ui, label, egui::RichText::new(value).size(13.0));
                    }
                });
        };
        if facts.len() > 1 && ui.available_width() >= 425.0 {
            let (left, right) = facts.split_at(facts.len().div_ceil(2));
            ui.columns(2, |columns| {
                render_facts(&mut columns[0], "location-facts-left", left);
                render_facts(&mut columns[1], "location-facts-right", right);
            });
        } else {
            render_facts(ui, "location-facts", &facts);
        }
        if !inline_links { ui.horizontal(nav_links); }
    });
}

fn figures(ui: &mut Ui, items: &[(&str, String, Color32)]) {
    let widths: Vec<_> = items.iter().map(|(title, value, _)| {
        widgets::line_width(ui, value, display(19.0))
            .max(widgets::line_width(ui, title, egui::FontId::proportional(12.0)))
    }).collect();
    widgets::measured_rows(ui, &widths, |ui, i| {
        let (title, value, color) = &items[i];
        figure(ui, title, value.clone(), *color);
    });
}

fn figure(ui: &mut Ui, title: &str, value: String, color: Color32) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 1.0;
        ui.label(RichText::new(value).font(display(19.0)).color(color));
        meta(ui, title);
    });
}

fn session(ui: &mut Ui, gs: &GameState) {
    let s = &gs.session;
    panel(ui, |ui| {
        header(ui, icon::WALLET, "Finances & session", |ui| {
            if link(ui, "Session details").clicked() { jump(ui, Section::Session); }
        });
        ui.add_space(3.0);
        let delta = gs.cmdr.credits - s.start_credits;
        let balance = credits(gs.cmdr.credits);
        let required = widgets::line_width(ui, &balance, display(29.0));
        let change = short_credits(delta);
        let change_width = widgets::line_width(ui, &change, display(19.0)).max(108.0);
        widgets::split_min(ui, 0.58, required.max(240.0), 240.0, |ui| {
            widgets::split_min(ui, 1.0, required, change_width, |ui| {
                meta(ui, "Credit balance");
                ui.label(RichText::new(balance).font(display(29.0)));
            }, |ui| {
                figure(ui, "Balance change", change, if delta >= 0 { pal::good() } else { pal::bad() });
            });
            ui.add_space(3.0);
            session_balance(ui, gs);
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                money(ui, "Income", s.income, pal::good());
                money(ui, "Spent", -s.expenses, pal::bad());
            });
        }, |ui| {
            meta(ui, "Flight activity");
            let now = if s.active() { Timestamp::now() } else { s.end.unwrap_or(gs.last_event) };
            figures(ui, &[
                ("Elapsed", duration(s.duration_secs(now)), pal::text()),
                ("Jumps", s.jumps.to_string(), pal::text()),
                ("Distance", format!("{:.0} ly", s.distance_ly), pal::text()),
            ]);
            ui.separator();
            metric(ui, "Bodies scanned / mapped", format!("{} / {}", s.bodies_scanned, s.bodies_mapped));
            metric(ui, "Organics analysed", s.organics_analysed.to_string());
            metric(ui, "Missions completed", s.missions_completed.to_string());
            ui.add_space(4.0);
            let width = (ui.available_width() - 12.0).max(0.0);
            Frame::new().fill(pal::field()).corner_radius(10).inner_margin(6).show(ui, |ui| {
                ui.set_min_width(width);
                meta(ui, "Unredeemed data · estimates");
                metric(ui, "Cartographics", short_credits(gs.exploration.unsold_value()));
                metric(ui, "Exobiology", short_credits(gs.exobio.unsold_value()));
            });
        });
    });
}

fn metric(ui: &mut Ui, label: &str, value: String) {
    let reserve = widgets::line_width(ui, &value, display(13.0));
    widgets::split_min(ui, 1.0, 108.0, reserve, |ui| {
        ui.label(RichText::new(label).size(13.0).color(pal::dim()));
    }, |ui| {
        ui.label(RichText::new(value).font(display(13.0)));
    });
}

fn money(ui: &mut Ui, label: &str, value: i64, tint: Color32) {
    ui.label(RichText::new(format!("{label}  {}", short_credits(value))).size(13.0).color(tint))
        .on_hover_text(credits(value));
}

fn system_readings(ui: &mut Ui, system: Option<&nexus_model::exploration::SystemScan>) {
    let Some(sys) = system else {
        sub(ui, "No scan data for this system yet.", pal::dim());
        return;
    };
    let scanned = sys.scanned_bodies();
    let total = sys.fss_body_count.unwrap_or(0) as usize;
    let scan = if total > 0 { format!("{scanned}/{total}") } else { scanned.to_string() };
    figures(ui, &[
        ("Bodies scanned", scan, pal::text()),
        ("Value now", short_credits(sys.value()), pal::gold()),
        ("If mapped", short_credits(sys.potential_value()), pal::accent()),
    ]);
    if total > 0 {
        bar(ui, scanned as f32 / total as f32, pal::mint(), 6.0, None);
    }
    let bio = sys.bio_signal_total();
    if bio > 0 {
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
}

fn holdings(ui: &mut Ui, gs: &GameState, hidden_depots: &[u64]) {
    detail(ui, icon::VAULT, "Holdings", |ui| {
        Grid::new("holdgrid").max_col_width((ui.available_width() - 96.0).max(86.0)).num_columns(2).min_row_height(18.0).spacing([8.0, 2.0]).show(ui, |ui| {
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
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(f.ts.to_local_string("%d %b %H:%M")).size(size::FOOTNOTE).color(pal::dim()));
                ui.label(RichText::new(&f.event).size(size::CALLOUT).color(pal::accent_soft()));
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
        return;
    };
    let last = samples.last().map_or(first, |point| point.1);
    let points: Vec<_> = samples.iter().map(|(at, balance)| {
        [((at.0 - gs.session.start.0) as f64) / 60.0, (balance - first) as f64]
    }).collect();
    Plot::new("dashboard-session-balance")
        .height(72.0)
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
