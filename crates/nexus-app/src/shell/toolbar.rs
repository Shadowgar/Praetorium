//! Shared workspace header. Only read existing service snapshots, never probe providers.
use super::*;
use crate::objectives::assessment::{AssessmentEvidence, BalanceEvidence};
use nexus_journal::Timestamp;

impl NexusApp {
    pub(in crate::app) fn service_records(
        &self,
        model: &Model,
        live: bool,
        status: &crate::core::CoreStatus,
        c: Colors,
    ) -> pages::dashboard::Connections {
        let sync = self.sync.any_enabled();
        let st = self.sync.status();
        let totals = if sync {
            let all = [&st.eddn, &st.edsm, &st.inara, &st.edastro];
            let sent: u64 = all.iter().map(|s| s.sent).sum();
            let queued: usize = all.iter().map(|s| s.queued).sum();
            let trouble = all.iter().any(|x| {
                x.paused.is_some() || (x.last_error.is_some() && x.last_success.is_none())
            });
            format!(
                "{sent} sent · {queued} queued{}",
                if trouble {
                    " · Check Accounts & sync"
                } else {
                    ""
                }
            )
        } else {
            "No enabled uploads reported".into()
        };
        pages::dashboard::Connections {
            station: None,
            catalog: self.market.db.clone(),
            buyers: self.buyers.quotes(model),
            colors: Some(c),
            balance: BalanceEvidence::capture(AssessmentEvidence::capture(model, live)),
            process: if crate::launch::isolated() {
                None
            } else {
                self.game_process.running()
            },
            route: status
                .snapshots
                .get(&nexus_journal::CompanionKind::NavRoute)
                .copied(),
            frontier: self.frontier.status(),
            verified: model.verified_fid().is_some(),
            uploads: crate::sync::UploadService::ALL.map(|s| {
                if !crate::launch::local_only()
                    && (!matches!(status.phase, Phase::Live)
                        || model.active().is_none_or(|g| g.cmdr.name.is_empty()))
                {
                    return "Waiting for a commander";
                }
                pages::accounts::upload_label(s.state(
                    &self.settings.accounts,
                    self.live_run(),
                    crate::launch::local_only(),
                    s.transport(&st),
                ))
                .0
            }),
            totals,
            request: self.nav.route_request(),
            failed_request: self.nav.failed_request(),
            itinerary_issue: self.nav.itinerary_issue(),
            ai: self.settings.ai.is_ready(),
            feed: self.market.feed_state().map(|(online, rate)| {
                if online {
                    format!("Receiving · {rate}/min")
                } else {
                    "Disconnected".into()
                }
            }),
            sync,
            voice: self.settings.tts_enabled,
            notices: self.notices.len(),
            save_failed: self.settings_save_failed,
        }
    }

    pub(in crate::app) fn workspace_toolbar(&mut self, ui: &mut Ui, c: Colors) {
        let status = self.core.status.read().clone();
        let model = self.core.model.clone();
        let model = model.read();
        let gs = model
            .active()
            .filter(|_| matches!(status.phase, Phase::Live));
        let live = gs.is_some() && self.live_run() && game_live(true, status.last_live, gs);
        let (state, dot, tip) = match &status.phase {
            Phase::Starting | Phase::Loading { .. } => ("Loading", c.warn, "Reading journal files"),
            Phase::Error(_) => ("Error", c.red, "Check the journal folder"),
            Phase::Live if gs.is_none() => ("No commander", c.warn, "Waiting for a commander"),
            Phase::Live if !self.live_run() => ("Replay", c.warn, "Live game status unavailable"),
            Phase::Live if live => match status.cockpit.view(&model, live, self.game_process.running(), Timestamp::now()) {
                crate::core::cockpit::Source::Reading { retained: None, .. } =>
                    ("Live", c.green, "Following the game journal and current cockpit status"),
                crate::core::cockpit::Source::Unavailable(reason)
                | crate::core::cockpit::Source::Reading { retained: Some(reason), .. } =>
                    ("Journal", c.warn, reason),
                _ => ("Journal", c.warn, "Journal live. Current ship telemetry unavailable"),
            },
            Phase::Live => ("Offline", c.dim, "Waiting for the game"),
        };
        let session = gs.filter(|g| !g.session.start.is_zero()).map_or_else(
            || "Session unknown".to_owned(),
            |g| {
                let clock = if self.live_run() {
                    Timestamp::now()
                } else {
                    g.last_event
                };
                format!(
                    "Session · {}",
                    widgets::duration(g.session.duration_secs(clock))
                )
            },
        );
        let balance =
            gs.and_then(|_| BalanceEvidence::capture(AssessmentEvidence::capture(&model, live)));
        let (caption, amount, mut hover) = if let Some(b) = balance {
            let mut hover = format!(
                "{} · {}",
                b.confirmed_text(),
                b.confirmed_at.to_local_string("%d %b %Y, %H:%M:%S")
            );
            if let (Some(text), Some((_, at))) = (b.tracked_text(), b.tracked) {
                hover.push_str(&format!(
                    "\n{text}\nLast applied transaction · {}",
                    at.to_local_string("%d %b %Y, %H:%M:%S")
                ));
            }
            if let Some(note) = b.freshness_text() {
                hover.push_str(&format!("\n{note}"));
            }
            (
                if b.tracked.is_some() {
                    "BALANCE · ESTIMATE"
                } else if b.fresh {
                    "BALANCE"
                } else {
                    "BALANCE · RETAINED"
                },
                widgets::credits(b.tracked.map_or(b.confirmed, |v| v.0)),
                hover,
            )
        } else {
            (
                "BALANCE",
                "Unavailable".to_owned(),
                "No verified balance".to_owned(),
            )
        };
        hover.push_str(&format!("\n{session}"));
        let name = gs.filter(|g| !g.cmdr.name.is_empty()).map_or_else(
            || "Unavailable".to_owned(),
            |g| format!("CMDR {}", g.cmdr.name),
        );
        let identity = if !live && gs.is_some() {
            "LAST RECORDED COMMANDER"
        } else {
            "COMMANDER"
        };
        let secondary = if crate::launch::tracing_cockpit() {
            "Local diagnostics"
        } else if crate::launch::isolated() {
            "Isolated test mode"
        } else if crate::launch::local_only() {
            "Local only"
        } else {
            "Service details"
        };
        let mut tip = tip.to_owned();
        if let Some(gs) = gs {
            tip.push('\n');
            tip.push_str(&self.market.inbound.describe(ui.ctx(), self.market.db.as_ref(), gs));
            if let Some(check) = self.frontier.cache().read().system_check(&model) {
                tip.push('\n');
                tip.push_str(&check);
            }
        }
        let unavailable = gs.is_none();
        let scope = (model.source_generation(), model.active_generation());
        drop(model);
        let bg = if ui.visuals().dark_mode {
            Color32::from_rgb(17, 22, 28)
        } else {
            c.panel
        };
        let mut action = None;
        egui::Panel::top("dashboard-toolbar")
            .exact_size(48.)
            .resizable(false)
            .show_separator_line(false)
            .frame(Frame::new().fill(bg))
            .show(ui, |ui| {
                let bar = ui.max_rect();
                let w = ui.ctx().content_rect().width();
                let compact = w <= 1320.;
                let tiny = w <= 700.;
                let gap = if compact { 5. } else { 6. };
                let pad = if tiny {
                    4.
                } else if compact {
                    6.
                } else {
                    8.
                };
                let y = bar.center().y;
                ui.painter()
                    .hline(bar.x_range(), bar.bottom() - 0.5, Stroke::new(1., c.border));
                let entry = ENTRIES.iter().find(|e| matches!(e.target, Workspace(page) if page == self.page));
                let title = entry.map_or(self.page.label(), |e| e.name);
                let reserved = if w > 1100. {
                    (widgets::line_width(ui, title, display(12.)) + 82.).max(150.)
                } else { 34. };
                if w > 1100. {
                    icons::paint(ui, entry.map_or("home", |e| e.icon), pos2(bar.left() + 20.5, y), 17., c.accent);
                    tracked(
                        ui,
                        pos2(bar.left() + 38., y),
                        title,
                        display(12.),
                        0.,
                        c.text,
                    );
                }
                let left = bar.left() + if tiny {
                    let width = if bar.width() < 480. { 36. } else { 92. };
                    let rect = Rect::from_min_size(pos2(bar.left() + 4., y - 17.), vec2(width, 34.));
                    let response = hit(ui, rect, "navigation-drawer", "Navigation", None, true);
                    self.navigation_anchor = Some(response.id);
                    if !self.directory_open && !self.restore_navigation_focus { self.drawer_trigger = Some(response.id); }
                    if response.clicked() { self.drawer_open = true; }
                    if response.hovered() { ui.painter().rect_filled(rect, 4., c.tool_hover); }
                    let label = if width < 50. { icon::LIST } else { "Navigation" };
                    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, label, display(12.), c.text);
                    focus(ui, &response, c);
                    width + 8.
                } else { 12. };
                let right = bar.right() - if tiny { 4. } else { 12. };
                let clock = if compact {
                    0.
                } else {
                    widgets::line_width(ui, &session, FontId::proportional(11.)) + 36.
                };
                let caption_font = FontId::proportional(if tiny { 8. } else { 9. });
                let detail = if tiny {
                    String::new()
                } else {
                    format!(" · {secondary}")
                };
                let groups = [
                    (
                        "GAME & SERVICES",
                        state,
                        "net",
                        display(if tiny { 10. } else { 11. }),
                        format!("{tip} · {secondary}"),
                        CapAction::Connections,
                    ),
                    (
                        caption,
                        amount.as_str(),
                        "wallet",
                        FontId::monospace(if tiny {
                            10.
                        } else if w <= 1100. {
                            11.
                        } else {
                            13.
                        }),
                        hover,
                        CapAction::Finance,
                    ),
                    (
                        identity,
                        name.as_str(),
                        "user",
                        FontId::proportional(if tiny { 11. } else { 13. }),
                        format!("{name} · Commander profile"),
                        CapAction::Profile,
                    ),
                ];
                let mut widths = [0.; 3];
                for (i, (label, value, _, font, _, _)) in groups.iter().enumerate() {
                    let text = widgets::line_width(ui, value, font.clone())
                        + if i == 0 {
                            widgets::line_width(ui, &detail, FontId::proportional(10.))
                        } else {
                            0.
                        };
                    widths[i] = (text.max(
                        widgets::line_width(ui, label, caption_font.clone())
                            + label.len() as f32 * 0.35,
                    ) + 2. * pad
                        + if tiny {
                            13.
                        } else if i == 0 {
                            34.
                        } else {
                            42.
                        })
                    .clamp(
                        if tiny { 85. } else { 140. },
                        if i == 0 { 300. } else { 244. },
                    );
                }

                let sum = widths.iter().sum::<f32>();
                let scale =
                    ((right - left - reserved - clock - 4. * gap - 2.) / sum).clamp(0.1, 1.);
                let gap = if w <= 1100. {
                    ((right - left - reserved - sum * scale - 2.) / 4.).max(gap)
                } else {
                    gap
                };
                let mut x = right - sum * scale - 4. * gap - 2. - clock;
                let more = Rect::from_center_size(pos2(x - 18., y), vec2(30., 34.));
                self.utility_menu(ui, more, c);
                if !compact {
                    let r = Rect::from_min_size(pos2(x, y - 18.), vec2(clock - 4., 36.));
                    let response = hit(ui, r, "session", &session, None, true);
                    icons::paint(ui, "clock", pos2(x + 7., y), 14., c.muted);
                    tracked(
                        ui,
                        pos2(x + 20., y),
                        &session,
                        FontId::proportional(11.),
                        0.,
                        c.muted,
                    );
                    focus(ui, &response, c);
                    if response.clicked() {
                        action = Some((CapAction::Finance, response.id));
                    }
                    x += clock;
                    ui.painter()
                        .vline(x - gap, y - 7.5..=y + 7.5, Stroke::new(1., c.rule));
                }
                for (i, (label, value, image, font, tip, dest)) in groups.into_iter().enumerate() {
                    let width = widths[i] * scale;
                    let r = Rect::from_center_size(
                        pos2(x + width / 2., y),
                        vec2(width, if compact { 37. } else { 41. }),
                    );
                    let response = hit(
                        ui,
                        r,
                        ("toolbar", i),
                        &format!("{label} · {value} · {tip}"),
                        None,
                        true,
                    )
                    .on_hover_text(&tip);
                    if response.hovered() {
                        ui.painter().rect_filled(r, 4., c.tool_hover);
                    }
                    focus(ui, &response, c);
                    if response.clicked() {
                        action = Some((dest, response.id));
                    }
                    let mut tx = x + pad;
                    if i == 0 {
                        let center = pos2(tx + 4., y);
                        ui.painter()
                            .circle_filled(center, 7., dot.gamma_multiply(0.12));
                        ui.painter().circle_filled(center, 3.5, dot);
                        tx += 14.;
                    } else if !tiny {
                        icons::paint(ui, image, pos2(tx + 8.5, y), 17., c.muted);
                        tx += 24.;
                    }
                    let limit = r.right() - pad - if tiny { 0. } else { 17. };
                    let mut text_ui = ui.new_child(egui::UiBuilder::new().max_rect(r));
                    text_ui.shrink_clip_rect(Rect::from_min_max(
                        pos2(tx - 1., r.top()),
                        pos2(limit, r.bottom()),
                    ));
                    let available = (limit - tx).max(1.);
                    toolbar_line(&text_ui, pos2(tx, y - 7.), available, label, caption_font.clone(), 0.35, c.muted);
                    toolbar_line(&text_ui, pos2(tx, y + 6.), available, value, font.clone(), 0., c.text);
                    if i == 0 && !detail.is_empty() {
                        let used = widgets::line_width(ui, value, font);
                        let sub = FontId::proportional(10.);
                        if used + widgets::line_width(ui, &detail, sub.clone()) <= available {
                            tracked(&text_ui, pos2(tx + used, y + 6.), &detail, sub, 0., c.muted);
                        }
                    }
                    if !tiny {
                        icons::paint(ui, "down", pos2(r.right() - pad - 5.5, y), 11., c.muted);
                    }
                    x = r.right() + gap;
                    if i < 2 {
                        if w > 1100. {
                            ui.painter()
                                .vline(x, y - 12.0..=y + 12., Stroke::new(1., c.rule));
                        }
                        x += 1. + gap;
                    }
                }
            });
        if let Some((action, opener)) = action {
            ui.data_mut(|d| {
                d.insert_temp(Id::new("dashboard-details").with("opener"), Some(opener))
            });
            pages::dashboard::toolbar(
                ui.ctx(),
                matches!(action, CapAction::Finance),
                matches!(action, CapAction::Connections),
            );
        }
        if (unavailable || self.page != Page::Dashboard) && pages::dashboard::toolbar_open(ui) {
            let model = self.core.model.read();
            if scope != (model.source_generation(), model.active_generation())
                || self.navigation_scope.is_some_and(|bound| bound != scope)
            {
                pages::dashboard::retire_inspector(ui.ctx());
                ui.ctx().request_repaint();
                return;
            }
            let records = self.service_records(&model, live, &status, c);
            let memory = self.objectives.memory(&model).filter(|_| !unavailable);
            let source = status.cockpit.view(&model, live, self.game_process.running(), Timestamp::now());
            let target = pages::dashboard::toolbar_record(ui, &records, state,
                model.active().filter(|_| !unavailable), &self.settings.colonisation.hidden, memory, live, &source);
            drop(model);
            match target {
                Some(pages::dashboard::Action::JournalSettings) => {
                    self.settings_ui.show_journal(ui.ctx());
                    self.open_workspace(Page::Settings);
                }
                Some(pages::dashboard::Action::InspectNavigation(target)) => {
                    self.nav.reveal = Some(target);
                    self.open_workspace(Page::Navigation);
                }
                Some(pages::dashboard::Action::Open(Page::Objectives)) => {
                    self.objective_ui.dashboard_entry(false);
                    self.open_workspace(Page::Objectives);
                }
                Some(pages::dashboard::Action::Open(page)) => self.open_workspace(page),
                Some(pages::dashboard::Action::Holdings(page)) => self.inspect_holdings(page),
                Some(pages::dashboard::Action::CombatClaims(bond)) => self.inspect_claims(bond),
                Some(pages::dashboard::Action::Resource(symbol)) => {
                    self.mining_ui.inspect_resource(symbol);
                    self.open_workspace(Page::Mining);
                }
                Some(pages::dashboard::Action::MarketGood(market, name)) => {
                    self.market_ui.inspect_good(market, name);
                    self.open_workspace(Page::Market);
                }
                _ => {}
            }
        }
    }

    fn utility_menu(&mut self, ui: &mut Ui, r: Rect, c: Colors) {
        let n = self.alert_history.unseen();
        let response = hit(
            ui,
            r,
            "toolbar-options",
            &format!("Toolbar options · {n} new alerts"),
            None,
            true,
        )
        .on_hover_text("Alerts, sharing, AI usage, overlay and appearance");
        if response.hovered() {
            ui.painter().rect_filled(r, 4., c.tool_hover);
        }
        toolbar_indicator(ui, r, c, n);
        focus(ui, &response, c);
        // Keep the parent independent of the accent chooser's memory-backed popup.
        let key = response.id.with("tools");
        let mut open = ui.data(|d| d.get_temp::<bool>(key)).unwrap_or(false) ^ response.clicked();
        egui::Popup::from_response(&response)
            .open_bool(&mut open)
            .frame(widgets::popover_frame(ui.style()))
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| {
                ui.set_width((ui.ctx().content_rect().width() - 48.).min(480.));
                let mut items = Vec::new();
                self.sharing_controls(false, &mut items);
                let (action, settings) = ui
                    .allocate_ui_with_layout(
                        vec2(ui.available_width(), 40.),
                        Layout::left_to_right(Align::Center).with_main_wrap(true),
                        |ui| self.toolbar_tools(ui, &items),
                    )
                    .inner;
                if settings {
                    self.settings_ui.show_appearance(ui.ctx());
                    self.open_workspace(Page::Settings);
                }
                self.toolbar_action(ui, action);
                if settings || action.is_some() {
                    ui.close();
                }
            });
        if !open && self.alert_history.is_open() {
            self.alert_history.toggle();
        }
        ui.data_mut(|d| d.insert_temp(key, open));
    }
}

// Measure letter spacing and elide in one native layout pass, even on a long
// commander name. The full label stays on the focusable toolbar control.
fn toolbar_line(ui: &Ui, at: egui::Pos2, width: f32, text: &str, font: FontId, spacing: f32, color: Color32) {
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), font, color);
    job.sections[0].format.extra_letter_spacing = spacing;
    job.wrap.max_width = width;
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let line = ui.painter().layout_job(job);
    ui.painter().galley(at - vec2(0., line.size().y / 2.), line, color);
}

// Keep the count inside the menu hit area and clear of the three dots.
fn toolbar_indicator(ui: &Ui, r: Rect, c: Colors, unseen: usize) {
    let p = ui.painter();
    let dots_y = if unseen == 0 { r.center().y } else { r.bottom() - 8. };
    for dx in [-5., 0., 5.] {
        p.circle_filled(pos2(r.center().x + dx, dots_y), 1.4, c.muted);
    }
    if unseen > 0 {
        let label = if unseen > 99 { "99+".to_owned() } else { unseen.to_string() };
        let text = p.layout_no_wrap(label, bold(10.), pal::on_accent());
        let size = vec2((text.size().x + 6.).clamp(16., r.width()), 16.);
        let pill = Rect::from_center_size(pos2(r.center().x, r.top() + 9.), size);
        p.rect_filled(pill, 8, pal::accent());
        p.galley(pill.center() - text.size() / 2., text, pal::on_accent());
    }
}

#[test]
fn unread_count_clears_menu_dots() {
    for (count, label) in [(1, "1"), (98, "98"), (1000, "99+")] {
        let mut screen = crate::interaction::Screen::new(340., 90.);
        let rect = Rect::from_min_size(pos2(12., 4.), vec2(30., 34.));
        screen.settle(|ui| {
            let c = Colors::new(ui.ctx().theme(), Default::default(), false);
            toolbar_indicator(ui, rect, c, count);
        });
        let bounds = screen.rect(label);
        assert!(rect.contains_rect(bounds));
        assert!(bounds.bottom() < rect.bottom() - 11.);
    }
}
