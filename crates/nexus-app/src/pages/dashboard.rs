use crate::theme::{display, pal, size};
use crate::widgets::{GAP, badge, bar, card_tinted, cards, credits, duration, kv, short_credits};
use egui::{Grid, RichText, Ui};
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

/// `hidden_depots`: construction depots hidden on the Colonisation page.
pub fn show(
    ui: &mut Ui,
    gs: &GameState,
    hidden_depots: &[u64],
    objective: Option<&crate::objectives::Objective>,
    memory: Option<&crate::objectives::Memory>,
    live: bool,
    compose: impl FnOnce(&mut Ui) -> Option<String>,
) -> Option<Action> {
    let mut destination = None;
    crate::widgets::split(ui, 0.58, 445.0, |ui| {
        crate::widgets::card(ui, "Active objective", |ui| {
            if let Some(objective) = objective {
                hero(ui, &objective.draft.title);
                ui.label(objective.draft.criterion.summary());
                if let Some(progress) = objective.current_progress(live.then_some(gs)) {
                    let target = objective.draft.criterion.target();
                    if target > 0 {
                        let fraction = progress.confirmed.min(target) as f32 / target as f32;
                        let amount = format!("{} / {}", nexus_data::names::group_unsigned(progress.confirmed), nexus_data::names::group_unsigned(target));
                        ui.label(amount);
                        bar(ui, fraction, pal::accent(), 7.0, None);
                    }
                    crate::widgets::footnote(ui, progress.source.label());
                    if let Some(at) = progress.observed_at {
                        crate::widgets::footnote(ui, &at.to_local_string("%d %b %Y, %H:%M:%S"));
                    }
                } else {
                    crate::widgets::footnote(ui, "Current progress unavailable.");
                }
                if let Some(mission) = memory.and_then(|memory| memory.mission_view(objective.id)) {
                    ui.strong(mission.status);
                    if let Some(action) = mission.action {
                        crate::widgets::recommendation(ui, "Recommended next", |ui| {
                            ui.label(action);
                        });
                    }
                }
            } else {
                ui.label(if memory.is_some() { "No active objective" } else { "Objective records unavailable" });
            }
            if !live {
                crate::widgets::footnote(ui, "Journal offline · showing available recorded data");
            }
            if crate::widgets::primary_button(ui, "Open Objectives").clicked() {
                destination = Some(Action::Open(super::Page::Objectives));
            }
        });
    }, |ui| ship(ui, gs));
    ui.add_space(GAP);
    crate::widgets::card(ui, "Ask Praetorium", |ui| {
        if let Some(question) = compose(ui) {
            destination = Some(Action::Ask(question));
        }
        if objective.is_some() && crate::widgets::button(ui, "Open objective conversation").clicked() {
            destination = Some(Action::OpenConversation);
        }
    });
    ui.add_space(GAP);
    crate::widgets::split(ui, 0.58, 445.0, |ui| session(ui, gs), |ui| location(ui, gs));
    ui.add_space(GAP);
    cards(ui, 3, 300.0, |c| {
        c.add(|ui| commander(ui, gs));
        c.add(|ui| system(ui, gs));
        c.add(|ui| holdings(ui, gs, hidden_depots));
    });
    ui.add_space(GAP);
    feed(ui, gs);
    destination
}

/// Headline figure of a card.
fn hero(ui: &mut Ui, text: &str) {
    ui.add(egui::Label::new(RichText::new(text).font(display(size::TITLE)).color(pal::text())).wrap());
}

fn sub(ui: &mut Ui, text: impl Into<String>, color: egui::Color32) {
    ui.add(egui::Label::new(RichText::new(text.into()).size(size::CALLOUT).color(color)).wrap());
}

fn commander(ui: &mut Ui, gs: &GameState) {
    let c = &gs.cmdr;
    card_tinted(ui, icon::USER_CIRCLE, "Commander", pal::accent(), |ui| {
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
    card_tinted(ui, icon::ROCKET_LAUNCH, "Active ship", pal::blue(), |ui| {
        let Some(s) = gs.fleet.current() else {
            sub(ui, "No ship information yet", pal::dim());
            return;
        };
        let name = if s.name.trim().is_empty() { s.type_name.clone() } else { s.name.clone() };
        hero(ui, &name);
        sub(ui, format!("{} · {}", s.type_name, s.ident), pal::dim());
        ui.add_space(8.0);
        let evidence = &gs.fleet.measurements;
        let unknown = || ("Not known yet".to_owned(), None);
        let fuel = match (evidence.fuel_capacity, evidence.fuel, evidence.fuel_current) {
            (Some(0.0), _, _) => ("0 t capacity".to_owned(), None),
            (Some(cap), Some(level), true) => {
                let fraction = (level / cap) as f32;
                let color = if fraction < 0.25 { pal::bad() } else if fraction < 0.5 { pal::warn() } else { pal::cyan() };
                (format!("{level:.1} / {cap:.0} t"), Some((fraction, color)))
            }
            (Some(cap), Some(level), false) => (format!("Last known {level:.1} / {cap:.0} t"), None),
            (Some(cap), None, _) => (format!("{cap:.0} t capacity"), None),
            (None, _, _) => unknown(),
        };
        let hull = evidence.hull_health.map_or_else(unknown, |health| {
            let color = if health < 0.5 { pal::bad() } else { pal::good() };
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
            crate::widgets::footnote(ui, label);
            ui.label(RichText::new(text).size(size::FOOTNOTE));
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
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 22.0;
            crate::widgets::stat(ui, "max jump", format!("{:.1} ly", s.max_jump_range), pal::accent());
            crate::widgets::stat(ui, "rebuy", short_credits(s.rebuy), pal::text());
            crate::widgets::stat(ui, "value", short_credits(s.total_value()), pal::text());
        });
        sub(ui, format!("{} engineered modules", s.engineered_modules()), pal::dim());
    });
}

fn location(ui: &mut Ui, gs: &GameState) {
    let l = &gs.location;
    card_tinted(ui, icon::MAP_PIN, "Current location", pal::teal(), |ui| {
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
    card_tinted(ui, icon::TIMER, "Finances & session", pal::purple(), |ui| {
        crate::widgets::footnote(ui, "Credit balance");
        hero(ui, &credits(gs.cmdr.credits));
        ui.add_space(8.0);
        let now = Timestamp::now();
        let dur = if s.active() { s.duration_secs(now) } else { s.duration_secs(s.end.unwrap_or(gs.last_event)) };
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 22.0;
            crate::widgets::stat(ui, "time", duration(dur), pal::text());
            crate::widgets::stat(ui, "jumps", s.jumps.to_string(), pal::text());
            crate::widgets::stat(ui, "light years", format!("{:.0}", s.distance_ly), pal::text());
        });
        ui.add_space(8.0);
        Grid::new("sessgrid").max_col_width(ui.available_width()).num_columns(2).spacing([14.0, 6.0]).show(ui, |ui| {
            kv(ui, "Bodies scanned / mapped", format!("{} / {}", s.bodies_scanned, s.bodies_mapped));
            kv(ui, "Organics analysed", s.organics_analysed.to_string());
            kv(ui, "Missions completed", s.missions_completed.to_string());
            kv(ui, "Income", RichText::new(short_credits(s.income)).color(pal::good()));
            kv(ui, "Spent", RichText::new(short_credits(-s.expenses)).color(pal::bad()));
            let delta = gs.cmdr.credits - s.start_credits;
            kv(ui, "Balance change", RichText::new(short_credits(delta)).color(if delta >= 0 { pal::good() } else { pal::bad() }));
        });
        ui.add_space(8.0);
        session_balance(ui, gs);
        crate::widgets::footnote(ui, &format!("Held estimates · Cartographics {} · Exobiology {}",
            short_credits(gs.exploration.unsold_value()), short_credits(gs.exobio.unsold_value())));
    });
}

fn system(ui: &mut Ui, gs: &GameState) {
    card_tinted(ui, icon::PLANET, "Current system", pal::mint(), |ui| {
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
    card_tinted(ui, icon::VAULT, "Holdings", pal::gold(), |ui| {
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
    card_tinted(ui, icon::PULSE, "Activity", pal::pink(), |ui| {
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


fn session_balance(ui: &mut Ui, gs: &GameState) {
    use egui_plot::{Line, Plot, Points};
    let start = gs.session.start;
    let end = gs.session.end.unwrap_or(gs.last_event);
    let samples: Vec<_> = gs.history.credit_samples.iter()
        .filter(|(at, _)| !start.is_zero() && (start..=end).contains(at))
        .map(|(at, balance)| [((at.0 - start.0) as f64) / 60.0, *balance as f64])
        .collect();
    ui.strong("Recorded session balance");
    if samples.is_empty() {
        crate::widgets::footnote(ui, "No balance observations recorded in this session.");
        return;
    }
    let first = samples[0][1] as i64;
    let last = samples.last().map_or(first, |point| point[1] as i64);
    crate::widgets::footnote(ui, &format!("First {} · Latest {}", credits(first), credits(last)));
    Plot::new("dashboard-session-balance")
        .height(118.0)
        .show_background(false)
        .allow_drag(false)
        .allow_scroll(false)
        .allow_zoom(false)
        .x_axis_formatter(|mark, _| format!("{:.0} min", mark.value))
        .y_axis_formatter(|mark, _| short_credits(mark.value as i64))
        .label_formatter(|hover| {
            let (minutes, value) = crate::widgets::hover_xy(hover);
            Some(format!("{minutes:.1} min · {}", credits(value as i64)))
        })
        .show(ui, |plot| {
            if samples.len() > 1 {
                plot.line(Line::new("Session balance", samples.clone()).color(pal::accent()).width(2.0));
            }
            plot.points(Points::new("Recorded balances", samples).color(pal::accent()).radius(3.5));
        });
}
