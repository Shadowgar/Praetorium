//! Display only. The board queue owns eligibility and condition identity.
use super::*;
use crate::app::shell::foundation::Colors;
use egui::{Color32, FontId, vec2};
fn regular(size: f32) -> FontId {
    FontId::proportional(size)
}

pub(in crate::pages::dashboard) fn banner(ui: &mut Ui, c: Colors, label: &str) -> bool {
    let (_, rect) = ui.allocate_space(vec2(ui.available_width(), 36.));
    ui.painter().rect(
        rect,
        3,
        c.red.gamma_multiply(0.12),
        Stroke::new(1., c.red.gamma_multiply(0.55)),
        egui::StrokeKind::Inside,
    );
    let title = format!("Watch · {label}");
    let at = rect.left_top() + vec2(10., 10.);
    system::line_at(ui, at, rect.width() - 20., &title, bold(12.), c.red);
    system::line_at(
        ui,
        at + vec2(0., 15.),
        rect.width() - 20.,
        if rect.width() < 304. { "Immediate · Review ↗" }
        else { "Immediate attention · Review current warnings ↗" },
        regular(11.),
        c.text,
    );
    hit(ui, rect, "urgent-detail", &title, c)
}

#[cfg(debug_assertions)]
pub(super) fn sample(mut context: Context) -> Context {
    use nexus_journal::companion::flags as f;
    if let Source::Fixture(st) = &mut context.source
        && let Ok(n @ ("5" | "6" | "7" | "9")) =
            std::env::var("PRAETORIUM_WATCH_FIXTURE").as_deref()
    {
        st.flags &= !(f::LOW_FUEL | f::BEING_INTERDICTED | f::OVER_HEATING);
        if n == "6" {
            st.flags |= f::OVER_HEATING;
        }
    }
    context
}

pub(super) fn ordered(mut items: Vec<Notice>) -> Vec<Notice> {
    // Keep source order within a priority, including concurrent cockpit flags.
    items.sort_by_key(|a| match a.severity {
        "Immediate" => 0,
        "Before action" => 1,
        "Opportunity" => 2,
        _ => 3,
    });
    items
}
pub(super) fn visible<'a>(items: &'a [Notice], ack: &[&str]) -> Vec<&'a Notice> {
    items
        .iter()
        .filter(|a| {
            a.severity == "Immediate" || (a.severity != "Information" && !ack.contains(&a.text))
        })
        .collect()
}
pub(super) fn count(items: &[&Notice], total: usize) -> String {
    let urgent = items.iter().filter(|a| a.severity == "Immediate").count();
    let lead = if urgent > 0 {
        format!("{urgent} immediate")
    } else if items.is_empty() {
        "Review observations".into()
    } else {
        format!("{} attention", items.len())
    };
    format!("{lead} · {total} total ↗")
}
pub(super) fn tone(a: &Notice, c: Colors) -> Color32 {
    match a.severity {
        "Immediate" => c.red,
        "Before action" => c.warn,
        "Opportunity" => c.green,
        _ => c.blue,
    }
}
fn symbol(a: &Notice) -> &'static str {
    match a.severity {
        "Opportunity" => icon::TARGET,
        "Information" => icon::INFO,
        _ => icon::WARNING,
    }
}
// Summary, consequence and evidence. Do not infer a forecast from a status flag.
fn copy(a: &Notice) -> (&'static str, &'static str, &'static str) {
    match a.text {
        "Neutron star ahead" => (
            "Neutron destination reported.",
            "Approach conditions and boost readiness are unverified.",
            "Journal · hyperspace StartJump · class N",
        ),
        "Recorded neutron transit" => (
            "Recorded class N destination.",
            "Current flight conditions are unverified.",
            "Retained journal · hyperspace StartJump · class N",
        ),
        "Low fuel" => (
            "Low fuel reported.",
            "Remaining range and access to fuel are unverified.",
            "Status · low fuel",
        ),
        "Overheating" => (
            "High heat reported.",
            "Continued exposure may damage modules.",
            "Status · overheating",
        ),
        "Interdiction" => (
            "Interdiction in progress.",
            "The encounter can interrupt travel. Its outcome is unknown.",
            "Status · being interdicted",
        ),
        "Danger" => (
            "Prioritize immediate ship condition.",
            "The danger flag does not identify the threat or confirm shield strength.",
            "Status · danger",
        ),
        "Journal not live" => (
            "Live session unavailable.",
            "Earlier journal events cannot establish current conditions.",
            "Journal · live coverage unavailable",
        ),
        "Outstanding fine" | "Outstanding bounty" => (
            "Journal liability with no matching full payment.",
            "Check the issuing faction and available services. Missing journal history may affect this balance.",
            "Journal · CommitCrime and recorded payments",
        ),
        "Check legal status" => (
            "The cockpit reports a local legal condition.",
            "Check the current jurisdiction before docking.",
            "Status · LegalState",
        ),
        "Ship telemetry unverified" => (
            "Current ship readings unavailable.",
            "Missing readings cannot confirm safe flight.",
            "Cockpit · current status unavailable",
        ),
        "Settings not saved" => (
            "A settings write failed.",
            "Changes may be lost when the application closes.",
            "Settings · save failure",
        ),
        "Mission blocked" => (
            "The active mission reports a blocker.",
            "Further progress may depend on a missing prerequisite.",
            "Accepted mission · blocked",
        ),
        "Itinerary not restored" => (
            "A saved itinerary could not be restored.",
            "Verify journal coverage and ship identity before retrying. The game route is independent.",
            "Navigation · local itinerary restore",
        ),
        "Itinerary change unsaved" => (
            "Local route progress could not be saved.",
            "Restart may restore older progress. Retry the save before exiting.",
            "Navigation · local itinerary save",
        ),
        "Route request failed" => (
            "The route request did not succeed.",
            "Previous route information may no longer apply.",
            "Navigation · request failure",
        ),
        "Application notices" => (
            "Application messages available.",
            "Some notices may include recovery steps.",
            "Application · notice list",
        ),
        "Cartography held" => (
            "Unsold data and a recorded station service.",
            "Settlement may be available. The sale value is unconfirmed.",
            "Station exploration service · unsold exploration estimate",
        ),
        #[cfg(debug_assertions)]
        "Next: Neutron star" => (
            "Destination class N.",
            "Star class alone cannot establish approach safety.",
            "Simulated navigation alert · Eol Prou KR-W e1-2520",
        ),
        _ => (
            "Observation reported.",
            "Consequences unavailable.",
            "Source unavailable",
        ),
    }
}
fn hit(ui: &mut Ui, r: Rect, id: &str, label: &str, c: Colors) -> bool {
    let res = ui
        .interact(r, ui.id().with(("watch", id)), egui::Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    res.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    if res.hovered() || res.has_focus() {
        ui.painter()
            .rect_stroke(r, 4, Stroke::new(1., c.focus), egui::StrokeKind::Inside);
    }
    if res.clicked() {
        res.request_focus();
        true
    } else {
        res.on_hover_text(label);
        false
    }
}
pub(super) fn strip(
    ui: &mut Ui,
    r: Rect,
    c: Colors,
    items: &[&Notice],
    all: &[Notice],
    ack: &[&str],
) -> Option<Option<&'static str>> {
    let danger = items.first().is_some_and(|a| a.severity == "Immediate");
    let dark = danger && ui.visuals().dark_mode && !c.contrast;
    let p = ui.painter().clone();
    p.rect(
        r,
        6,
        if dark {
            Color32::from_rgb(36, 27, 29)
        } else {
            c.panel
        },
        Stroke::new(
            1.,
            if dark {
                Color32::from_rgb(128, 80, 75)
            } else if danger {
                c.red
            } else {
                c.border
            },
        ),
        egui::StrokeKind::Inside,
    );
    let (left, body) = r.split_left_right_at_x(r.left() + 122.);
    p.vline(
        left.right(),
        left.y_range().shrink(1.),
        Stroke::new(1., c.border),
    );
    let compact = ui.ctx().content_rect().width() <= 1320.;
    let at = left.left_center() + vec2(if r.height()<=52. {8.} else {9.}, if items.is_empty() { -14. } else { -8. });
    p.line(
        vec![
            (0., 0.),
            (3., 0.),
            (5., -5.),
            (8., 5.),
            (10., 0.),
            (14., 0.),
        ]
        .into_iter()
        .map(|(x, y)| at + vec2(x, y))
        .collect(),
        Stroke::new(1.2, c.accent),
    );
    system::line_at(ui, at + vec2(19., 0.), 85., "WATCH", bold(10.), c.text);
    let counts = count(items, all.len());
    if items.is_empty() {
        system::line_at(
            ui,
            at + vec2(0., 16.),
            110.,
            "Review observations",
            regular(10.),
            c.muted,
        );
        system::line_at(
            ui,
            at + vec2(0., 28.),
            110.,
            &format!("{} total ↗", all.len()),
            regular(10.),
            c.muted,
        );
    } else {
        system::line_at(ui, at + vec2(0., 18.), 110., &counts, regular(10.), c.muted);
    }
    let names = items.iter().map(|a| a.text).collect::<Vec<_>>().join(" · ");
    let mut open = hit(ui, left, "queue", &format!("Watch · {counts} {names}"), c).then_some(None);
    if items.is_empty() {
        let quiet = "No unacknowledged priority items. Not a verified all-clear.";
        let mut job = egui::text::LayoutJob::simple(quiet.into(), regular(11.), c.muted, (body.width() - 20.).max(1.));
        job.wrap.max_rows = 2;
        let text = p.layout_job(job);
        p.galley(body.left_center() + vec2(10., -text.size().y / 2.), text, c.muted);
        if hit(ui, body, "quiet", quiet, c) {
            open = Some(None);
        }
    }
    for (i, a) in items.iter().take(2).enumerate() {
        let w = body.width() / items.len().min(2) as f32;
        let cell = Rect::from_min_size(body.min + vec2(w * i as f32, 0.), vec2(w, body.height()))
            .shrink(1.);
        let color = tone(a, c);
        if a.severity == "Immediate" {
            p.rect_filled(cell, 3, c.red.gamma_multiply(0.065));
            p.vline(cell.left() + 1., cell.y_range(), Stroke::new(2., color));
        } else if i > 0 {
            p.vline(cell.left(), cell.y_range(), Stroke::new(1., c.border));
        }
        let start = cell.left_center() + vec2(10., 0.);
        // Allocate the severity on the first line only when the title still fits.
        let priority = a.severity.to_uppercase();
        let priority_fits = !compact && widgets::line_width(ui, a.text, bold(11.))
            + widgets::line_width(ui, &priority, regular(9.)) + 60. <= w;
        system::line_at(ui, start, 20., symbol(a), display(16.), color);
        let priority_width = if !priority_fits { 0. } else {
            p.text(cell.right_top() + vec2(-9., 8.),egui::Align2::RIGHT_TOP,priority,regular(9.),color).width()+8.
        };
        system::line_at(
            ui,
            start + vec2(24., -8.),
            w - 48. - priority_width,
            a.text,
            bold(11.),
            if danger && a.severity == "Immediate" {
                color
            } else {
                c.text
            },
        );
        let summary = format!(
            "{}{}{}",
            if !priority_fits && a.severity == "Immediate" {
                "Immediate · "
            } else { "" },
            if ack.contains(&a.text) {
                "Acknowledged · unresolved · "
            } else {
                ""
            },
            copy(a).0
        );
        system::line_at(
            ui,
            start + vec2(24., 8.),
            w - 48.,
            &summary,
            regular(10.),
            c.muted,
        );
        if hit(
            ui,
            cell,
            a.text,
            &format!("{} · {}\n{}\n{}", a.severity, a.text, summary, a.response),
            c,
        ) {
            open = Some(Some(a.text));
        }
    }
    open
}

fn panel(ui: &mut Ui, c: Colors, title: &str, body: impl FnOnce(&mut Ui)) {
    Frame::new()
        .inner_margin(12)
        .stroke(Stroke::new(1., c.border))
        .corner_radius(6)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(
                RichText::new(title.to_uppercase())
                    .font(bold(11.))
                    .color(c.text),
            );
            ui.add_space(5.);
            body(ui);
        });
}
fn badge(ui: &mut Ui, s: &str, color: Color32) {
    Frame::new()
        .fill(color.gamma_multiply(0.09))
        .stroke(Stroke::new(1., color.gamma_multiply(0.32)))
        .corner_radius(4)
        .inner_margin(4)
        .show(ui, |ui| {
            ui.label(RichText::new(s).size(11.).color(color));
        });
}
fn columns(ui: &mut Ui, ratio: f32, left: impl FnOnce(&mut Ui), right: impl FnOnce(&mut Ui)) {
    let w = ui.available_width();
    if w < 690. {
        left(ui);
        ui.add_space(7.);
        right(ui);
        return;
    }
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 12.;
        ui.vertical(|ui| {
            ui.set_width((w - 12.) * ratio);
            left(ui);
        });
        ui.vertical(|ui| {
            ui.set_width((w - 12.) * (1. - ratio));
            right(ui);
        });
    });
}
fn evidence(a: &Notice, status: &str) -> String {
    // The cockpit sample does not date journal crimes or jump events.
    if matches!(a.text, "Outstanding fine" | "Outstanding bounty" | "Neutron star ahead" | "Recorded neutron transit") {
        return copy(a).2.to_owned();
    }
    let when = if a.severity == "Immediate" || a.text == "Ship telemetry unverified" {
        status
    } else {
        "Timestamp unavailable"
    };
    format!("{} · {when}", copy(a).2)
}
fn inspection(a: &Notice) -> Action {
    match a.page {
        Page::Settings if matches!(a.text, "Journal not live" | "Ship telemetry unverified") => Action::JournalSettings,
        Page::Exploration => Action::Holdings(Page::Exploration),
        Page::Logbook => Action::LegalRecords,
        Page::Objectives => Action::MissionEvidence,
        Page::Combat => Action::CombatClaims(None),
        Page::Navigation => {
            use crate::pages::navigation::Reveal;
            Action::InspectNavigation(match a.text {
                "Low fuel" => Reveal::Fuel,
                "Route request failed" => Reveal::Failure,
                "Itinerary change unsaved" | "Itinerary not restored" => Reveal::Recovery,
                _ => Reveal::Itinerary,
            })
        }
        _ => Action::Open(a.page),
    }
}

fn attention(
    ui: &mut Ui,
    c: Colors,
    b: &mut Board,
    items: &[Notice],
    status: &str,
    dest: &mut Option<Action>,
) {
    let tall = ui.ctx().content_rect().height() >= 660.;
    let key = std::cell::Cell::new(b.watch_key);
    let reveal = std::cell::Cell::new(false);
    let mut ack = None;
    columns(
        ui,
        0.354,
        |ui| {
            panel(ui, c, "Current attention queue", |ui| {
                if items.is_empty() {
                    ui.label("No observations reported. Coverage may be incomplete.");
                }
                for a in items {
                    let selected = key.get() == Some(a.text);
                    let card = Frame::new()
                        .fill(if selected {
                            c.selected
                        } else {
                            Color32::TRANSPARENT
                        })
                        .stroke(Stroke::new(1., if selected { c.accent } else { c.border }))
                        .inner_margin(8)
                        .corner_radius(5)
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            if tall {
                                ui.spacing_mut().item_spacing.y = 6.;
                            }
                            badge(ui, a.severity, tone(a, c));
                            ui.label(RichText::new(a.text).font(bold(13.)).color(if selected {
                                c.accent
                            } else {
                                c.text
                            }));
                            ui.label(RichText::new(copy(a).0).size(11.).color(c.muted));
                            if b.acknowledged.contains(&a.text) {
                                ui.small("Acknowledged · unresolved");
                            }
                        });
                    if hit(
                        ui,
                        card.response.rect,
                        a.text,
                        &format!("Select {} · {}", a.text, a.severity),
                        c,
                    ) {
                        key.set(Some(a.text));
                        reveal.set(true);
                    }
                }
            })
        },
        |ui| {
            if reveal.get() {
                ui.scroll_to_cursor(Some(Align::TOP));
            }
            panel(ui, c, "Selected observation", |ui| {
                let Some(a) = items.iter().find(|a| Some(a.text) == key.get()) else {
                    ui.label(if b.watch_key.is_some(){"Observation no longer reported. Resolution unverified. Select another observation."}else{"No selected observation."});
                    return;
                };
                if tall {
                    ui.spacing_mut().item_spacing.y = 7.;
                    ui.spacing_mut().button_padding = vec2(10., 8.);
                }
                let seen = b.acknowledged.contains(&a.text);
                ui.horizontal_wrapped(|ui| {
                    badge(ui, a.severity, tone(a, c));
                    badge(
                        ui,
                        if seen {
                            "Acknowledged · unresolved"
                        } else {
                            "Open"
                        },
                        c.blue,
                    );
                });
                let (summary, why, _) = copy(a);
                ui.label(RichText::new(a.text).font(bold(20.)));
                ui.label(summary);
                for (title, text) in [
                    ("Why it matters", why),
                    ("Recommended response", a.response),
                ] {
                    ui.add_space(6.);
                    ui.label(RichText::new(title).font(bold(13.)));
                    ui.label(text);
                }
                ui.separator();
                ui.label(
                    RichText::new("SUPPORTING EVIDENCE")
                        .font(bold(10.))
                        .color(c.muted),
                );
                ui.label(evidence(a, status));
                ui.add_space(6.);
                ui.horizontal_wrapped(|ui| {
                    let button = egui::Button::new(
                        RichText::new(format!("Inspect {} ↗", a.page.label()))
                            .font(bold(12.))
                            .color(c.bg),
                    )
                    .fill(c.accent);
                    if ui.add(button).clicked() {
                        *dest = Some(inspection(a));
                    }
                    if !seen && ui.button("Acknowledge").clicked() {
                        ack = Some(a.text);
                    }
                });
                ui.small("Acknowledgement does not resolve the condition. Immediate warnings remain visible while reported.");
            })
        },
    );
    b.watch_key = key.get();
    if let Some(name) = ack {
        b.acknowledged.push(name);
    }
}

fn row<const N: usize>(ui: &mut Ui, c: Colors, weights: [f32; N], cells: [&str; N], heading: bool) {
    let w = ui.available_width() - 10. * (N - 1) as f32;
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 10.;
        for (weight, value) in weights.into_iter().zip(cells) {
            ui.vertical(|ui| {
                ui.set_width(w * weight);
                ui.label(
                    RichText::new(value)
                        .font(if heading { bold(11.) } else { regular(13.) })
                        .color(if heading { c.muted } else { c.text }),
                );
            });
        }
    });
    ui.separator();
}
fn register(ui: &mut Ui, c: Colors, b: &Board, items: &[Notice], status: &str) {
    panel(ui, c, "Evidence register", |ui| {
        let weights = [0.25, 0.15, 0.42, 0.18];
        let stacked = ui.available_width() < 580.;
        if !stacked {
            row(ui, c, weights, ["Observation", "Priority", "Evidence", "State"], true);
        }
        for a in items {
            let state = if b.acknowledged.contains(&a.text) {
                "Acknowledged / unresolved"
            } else {
                "Open"
            };
            if stacked {
                ui.strong(a.text);
                ui.colored_label(tone(a, c), format!("{} · {state}", a.severity));
                ui.add(egui::Label::new(evidence(a, status)).wrap());
                ui.separator();
            } else {
                row(ui, c, weights, [a.text, a.severity, &evidence(a, status), state], false);
            }
        }
        if items.is_empty() {
            ui.label("No current observations reported.");
        }
    });
    ui.add_space(7.);
    columns(
        ui,
        0.5,
        |ui| {
            panel(ui, c, "Lifecycle", |ui| {
                ui.label(format!("Cockpit · {status}. Only current queue entries are listed. Historical records and resolution times are unavailable here. Loss of coverage does not confirm resolution."));
            })
        },
        |ui| {
            panel(ui, c, "Acknowledgements", |ui| {
                ui.label("Acknowledgements apply to the reported condition while it remains in this queue. They do not clear evidence or mark alert history as read.");
            })
        },
    );
}
fn policy(ui: &mut Ui, c: Colors) {
    panel(ui, c, "Priority policy", |ui| {
        let widths = [0.23, 0.42, 0.35];
        row(
            ui,
            c,
            widths,
            ["Priority", "When to use", "Presentation"],
            true,
        );
        for fields in [
            [
                "Immediate",
                "Explicit current danger or irreversible urgent condition",
                "Persistent attention entry even after acknowledgement",
            ],
            [
                "Before action",
                "Material risk or missing prerequisite before a decision",
                "Visible while relevant and unacknowledged",
            ],
            [
                "Opportunity",
                "Relevant potential gain or settlement",
                "Show when actionable without interrupting",
            ],
            [
                "Information",
                "Context or limitation without immediate action",
                "Detail queue only",
            ],
        ] {
            row(ui, c, widths, fields, false);
        }
    });
    ui.add_space(7.);
    columns(
        ui,
        0.5,
        |ui| {
            panel(ui, c, "Deduplication & relevance", |ui| {
                ui.label("Each reported condition keeps its identity as priorities change. Acknowledgement records awareness. Resolution requires supporting evidence.");
            })
        },
        |ui| {
            panel(ui, c, "Visibility & layout", |ui| {
                ui.label("Watch shows the first two priority items above the instruments. Open the queue for all observations, including acknowledged items.");
            })
        },
    );
    panel(ui, c, "Native boundary", |ui| {
        ui.label("Coverage is limited to available Watch sources. Missing telemetry is never an all-clear. Watch does not reproduce alert history.");
    });
}
#[allow(clippy::too_many_arguments)]
pub(super) fn detail(
    ui: &mut Ui,
    c: Colors,
    gs: &GameState,
    source: &Source,
    b: &mut Board,
    items: &[Notice],
    status: &str,
    dest: &mut Option<Action>,
    next: &mut Section,
    close: &mut bool,
    opened: bool,
) {
    if b.watch_key.is_none() {
        b.watch_key = visible(items, &b.acknowledged)
            .first()
            .copied()
            .or(items.first())
            .map(|a| a.text);
    }
    let heading = |ui: &mut Ui| {
        ui.label(RichText::new("Operational watch").font(bold(20.)));
        ui.small(if crate::launch::isolated() {
            "Dashboard · isolated observations"
        } else {
            "Dashboard · reported observations"
        });
    };
    let mut controls = |ui: &mut Ui| {
        let dismiss = ui.button("Close");
        if opened { dismiss.request_focus(); }
        *close = dismiss.clicked();
        if ui.button(if b.expanded { "Restore" } else { "Expand" }).clicked() {
            b.expanded = !b.expanded;
        }
        if let Some(old) = b.previous && ui.button("Back to details").clicked() {
            *next = old;
        }
    };
    if ui.available_width() < 510. {
        heading(ui);
        ui.horizontal_wrapped(|ui| controls(ui));
    } else {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.set_width(ui.available_width() - 295.);
                heading(ui);
            });
            ui.with_layout(Layout::right_to_left(Align::Center), controls);
        });
    }
    ui.separator();
    let tall = ui.ctx().content_rect().height() >= 660.;
    if tall {
        ui.add_space(12.);
    }
    let previous_tab = b.watch_tab;
    if ui.small_button("Explain relevant terminology").clicked() {
        b.watch_tab = 2;
    }
    records::tabs(
        ui,
        c,
        &["Attention queue", "Evidence & lifecycle", "Priority policy"],
        &mut b.watch_tab,
    );
    ui.add_space(8.);
    let mut area = egui::ScrollArea::vertical().id_salt(("watch-body", b.watch_tab));
    if opened || previous_tab != b.watch_tab {
        area = area.vertical_scroll_offset(0.);
    }
    let height = (ui.available_height() - if tall { 52. } else { 6. }).max(1.);
    area
        .auto_shrink([false, true])
        .min_scrolled_height(0.)
        .max_height(height)
        .show(ui, |ui| {
            page_detail(ui, height);
            match b.watch_tab {
                1 => register(ui, c, b, items, status),
                2 => policy(ui, c),
                _ => {
                    attention(ui, c, b, items, status, dest);
                    if let Source::Reading { data, retained, .. } = source && let Some(state) = &data.legal_state {
                        let scope = retained.unwrap_or("Reported");
                        ui.label(format!("{scope} · legal state · {state} · {}", data.timestamp));
                    }
                    if !gs.liabilities.is_empty() {
                        ui.strong("Unsettled in available journal records");
                        for debt in gs.liabilities.iter().rev() {
                            ui.label(egui::RichText::new(debt.label()).color(c.text));
                        }
                        ui.label("Check Transactions for the issuer. For fines, check the local authority contact. For bounties, verify eligibility and consequences before using Interstellar Factors or handing yourself in.");
                        ui.separator();
                    }
                },
            }
        });
    if tall {
        ui.add_space(7.);
        ui.separator();
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Reported conditions only · Missing evidence cannot confirm safety.")
                    .size(11.)
                    .color(c.muted),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.small_button("Close").clicked() {
                    *close = true;
                }
            });
        });
    }
}
#[cfg(debug_assertions)]
pub(super) fn preview(
    gs: &GameState,
    original: Vec<Notice>,
    b: &mut Board,
    section: &mut Option<Section>,
) -> Vec<Notice> {
    if !crate::launch::isolated()
        || gs.cmdr.name != "Mara Voss (Fixture)"
        || gs.cmdr.fid != "F2002A"
    {
        return original;
    }
    let Some(n) = std::env::var("PRAETORIUM_WATCH_FIXTURE")
        .ok()
        .and_then(|v| v.parse::<u8>().ok())
        .filter(|n| (1..=9).contains(n))
    else {
        return original;
    };
    if !b.watch_preview {
        b.watch_preview = true;
        if n == 7 {
            b.acknowledged.push("Danger");
        }
        if n == 9 {
            *section = Some(Section::Ship);
        }
        if let Some(tab) = std::env::var("PRAETORIUM_WATCH_TAB")
            .ok()
            .and_then(|v| v.parse::<usize>().ok())
            .filter(|v| *v < 3)
        {
            *section = Some(Section::Watch);
            b.watch_tab = tab;
        }
    }
    let danger = Notice {
        severity: "Immediate",
        text: "Danger",
        response: "Check the encounter in the game. Plans may need to wait.",
        page: Page::Combat,
    };
    let star = Notice {
        severity: "Information",
        text: "Next: Neutron star",
        response: "Check the destination in Navigation and use the in-game instruments.",
        page: Page::Navigation,
    };
    match n {
        1 => vec![],
        2 => vec![star],
        3 => vec![Notice {
            severity: "Opportunity",
            text: "Cartography held",
            response: "Review the recorded service and unsold estimates. Confirm eligibility at the station.",
            page: Page::Exploration,
        }],
        4 => vec![Notice {
            severity: "Before action",
            text: "Route request failed",
            response: "Inspect the last request in Navigation.",
            page: Page::Navigation,
        }],
        5 => vec![danger, star],
        6 => vec![
            danger,
            Notice {
                severity: "Immediate",
                text: "Overheating",
                response: "Check heat and flight systems in the game.",
                page: Page::Fleet,
            },
            star,
        ],
        8 => original,
        _ => vec![danger],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn watch_inspection_distinguishes_source_from_save_and_service_notices() {
        let notice = |text, page| Notice { text, page, severity: "Before action", response: "" };
        for text in ["Journal not live", "Ship telemetry unverified"] {
            assert!(matches!(inspection(&notice(text, Page::Settings)), Action::JournalSettings));
        }
        assert!(matches!(inspection(&notice("Settings not saved", Page::Settings)), Action::Open(Page::Settings)));
        assert!(matches!(inspection(&notice("Cartography held", Page::Exploration)), Action::Holdings(Page::Exploration)));
        assert!(matches!(inspection(&notice("Mission blocked", Page::Objectives)), Action::MissionEvidence));
        for text in ["Danger", "Interdiction"] {
            assert!(matches!(inspection(&notice(text, Page::Combat)), Action::CombatClaims(None)));
        }
    }

    #[test]
    fn watch_compact_register_preserves_source_and_acknowledgement() {
        let mut screen = crate::interaction::Screen::new(390., 580.);
        let items = [Notice { text: "Outstanding bounty", severity: "Immediate",
            response: "Check Transactions", page: Page::Logbook }];
        let mut board = Board::default();
        board.acknowledged.push(items[0].text);
        screen.settle(|ui| {
            let c = Colors::new(ui.ctx().theme(), Default::default(), false);
            register(ui, c, &board, &items, "unrelated cockpit time");
        });
        screen.whole("Outstanding bounty");
        screen.whole("Immediate · Acknowledged / unresolved");
        screen.rect("CommitCrime");
        assert!(!evidence(&items[0], "unrelated cockpit time").contains("cockpit time"));
    }

    #[test]
    fn quiet_and_immediate_watch_keep_queue_access_at_reference_breakpoints(){
        use crate::interaction::Screen;
        for width in [1120.,1280.,1320.,1321.,1536.,1920.] {
            let mut screen=Screen::new(width,900.);
            for h in [52.,58.] {
                for urgent in [false,true] {
                    let all=if urgent {vec![Notice{severity:"Immediate",text:"Low fuel",response:"Verify fuel",page:Page::Navigation}]} else {vec![]};
                    let visible=visible(&all,&[]);
                    let band=Rect::from_min_size(egui::pos2(10.,25.),vec2(width-220.,h));
                    let mut action=None;
                    let mut draw=|ui:&mut Ui|{
                        let c=Colors::new(ui.ctx().theme(),Default::default(),false);
                        if let Some(clicked)=strip(ui,band,c,&visible,&all,&[]) {action=Some(clicked);}
                    };
                    screen.settle(&mut draw);
                    assert!(band.contains_rect(screen.rect("WATCH")));
                    assert_eq!(screen.find("IMMEDIATE").is_some(),urgent && width>1320.);
                    let target=if urgent {"Low fuel"} else {"Review observations"};
                    assert!(band.contains_rect(screen.rect(target)));
                    screen.click(target,&mut draw);
                    assert_eq!(action,Some(urgent.then_some("Low fuel")));
                }
            }
        }
    }

    #[test]
    fn watch_visibility_tracks_identity_without_changing_queue_membership() {
        let notice = |severity, text| Notice {
            severity,
            text,
            response: "",
            page: Page::Settings,
        };
        let all = ordered(vec![
            notice("Information", "Application notices"),
            notice("Opportunity", "Cartography held"),
            notice("Before action", "Mission blocked"),
            notice("Immediate", "Danger"),
            notice("Immediate", "Low fuel"),
            notice("Immediate", "Overheating"),
        ]);
        assert_eq!(
            all.iter().map(|a| a.text).collect::<Vec<_>>(),
            [
                "Danger",
                "Low fuel",
                "Overheating",
                "Mission blocked",
                "Cartography held",
                "Application notices"
            ]
        );
        let pending = visible(&all, &["Danger", "Mission blocked", "Cartography held"]);
        assert_eq!(pending.len(), 3);
        assert_eq!(count(&pending, all.len()), "3 immediate · 6 total ↗");
        assert!(visible(&all[3..], &["Mission blocked", "Cartography held"]).is_empty());
        assert_eq!(
            visible(&all[3..], &["Mission blocked"])[0].text,
            "Cartography held"
        );
    }
}
