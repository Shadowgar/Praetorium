//! Presentation only. Rows retain their original order and evidence text.
use super::*;
use facts::Activity::{self, *};

fn heading(mode: Activity) -> &'static str {
    match mode {
        Docked => "Income opportunities",
        Travel => "Arrival checklist",
        Survey => "FSS coverage",
        Sampling => "Genetic collection",
        Trade => "Demand vs cargo",
        Mining => "Cargo composition",
        Combat => "Encounter evidence",
        Redemption => "Held data & receipts",
        Degraded => "Research coverage",
    }
}

fn limit(mode: Activity) -> &'static str {
    match mode {
        Docked => {
            "Compare supported rates in Objectives. Missing costs or time leave net income unverified."
        }
        Travel => "A planned stop does not verify arrival. Check the journal before continuing.",
        Survey => "Mapping gains are estimates. Check body details and coverage in Exploration.",
        Sampling => "Signal counts do not confirm species, sampling or first footfall.",
        Trade => "Recorded demand can change. Price alone does not establish net proceeds.",
        Mining => "Refined quantities can differ from cargo still on board.",
        Combat => "Encounter events do not establish contract progress or current safety.",
        Redemption => "Held estimates, sale receipts and mission attribution are separate records.",
        Degraded => "Verify journal access and services before relying on retained readings.",
    }
}

fn track(ui: &mut Ui, c: Colors, parts: &[(f32, Color32)]) {
    let (_, r) = ui.allocate_space(vec2(ui.available_width(), 5.));
    ui.painter().rect_filled(r, 2, c.divider);
    let mut x = r.left();
    for &(ratio, tone) in parts {
        let end = (x + ratio * r.width()).clamp(x, r.right());
        if end > x {
            ui.painter().rect_filled(
                Rect::from_min_max(pos2(x, r.top()), pos2(end, r.bottom())),
                1,
                tone,
            );
        }
        x = end;
    }
}

// Only draw scales from the matching live/replay view. Pinned rows own their old text.
fn measures(ui: &mut Ui, c: Colors, mode: Activity, gs: &GameState) {
    match mode {
        Survey => {
            if let Some(sys) = gs.exploration.current_system()
                && let Some(n) = sys.fss_body_count.filter(|n| *n > 0)
            {
                track(ui, c, &[(sys.scanned_bodies() as f32 / n as f32, c.green)]);
            }
        }
        Sampling => {
            if let Some(sample) = &gs.exobio.current {
                ui.columns(3, |cols| {
                    for (i, col) in cols.iter_mut().enumerate() {
                        let done = i < sample.stage as usize;
                        let (r, _) = col.allocate_exact_size(
                            vec2(col.available_width(), 19.),
                            egui::Sense::hover(),
                        );
                        col.painter().rect_filled(
                            r,
                            4,
                            if done { c.selected } else { c.secondary },
                        );
                        col.painter().text(
                            r.center(),
                            egui::Align2::CENTER_CENTER,
                            format!("{} {}", i + 1, if done { "✓" } else { "·" }),
                            bold(11.),
                            if done { c.green } else { c.muted },
                        );
                    }
                });
            }
        }
        Mining => {
            if let Some(cap) = gs.fleet.measurements.cargo_capacity.filter(|n| *n > 0)
                && !gs.inventory.cargo.updated.is_zero()
            {
                let cargo = &gs.inventory.cargo;
                caption(ui, format!("Recorded hold · {} / {cap} t", cargo.total()));
                let colors = [c.accent, c.blue, c.green, c.muted];
                let parts: Vec<_> = cargo
                    .items
                    .iter()
                    .enumerate()
                    .map(|(i, v)| (v.count as f32 / cap as f32, colors[i % colors.len()]))
                    .collect();
                track(ui, c, &parts);
            }
        }
        Trade => {
            if let Some(m) = facts::local_market(gs) {
                for item in gs.inventory.cargo.items.iter().take(2) {
                    if ui.available_height() < 85. {
                        break;
                    }
                    if let Some(n) = m
                        .items
                        .iter()
                        .find(|i| i.name.eq_ignore_ascii_case(&item.symbol))
                        .and_then(|i| i.demand)
                        && item.count > 0
                    {
                        caption(
                            ui,
                            format!("{} · {n} t demand / {} t carried", item.name, item.count),
                        );
                        track(ui, c, &[(n as f32 / item.count as f32, c.blue)]);
                    }
                }
            }
        }
        Redemption => {
            if let Some(bio) = gs.objective_sample_estimate() {
                let maps = gs.exploration.unsold_value() as f32;
                let total = bio as f32 + maps;
                if total > 0. && maps >= 0. {
                    caption(ui, "Held estimates · Biology / Cartography");
                    track(
                        ui,
                        c,
                        &[(bio as f32 / total, c.accent), (maps / total, c.blue)],
                    );
                }
            }
        }
        _ => {}
    }
}

pub(in crate::pages::dashboard) fn activity(
    ui: &mut Ui,
    c: Colors,
    mode: Activity,
    rows: &[String],
    gs: Option<&GameState>,
    scope: &str,
) -> Option<usize> {
    let mut open = None;
    ui.spacing_mut().item_spacing.y = 4.;
    if ui.available_height() >= 41. {
        line(ui, heading(mode), 14., c.text);
    }
    if ui.available_height() >= 18. {
        caption(ui, scope);
    }
    if let Some(gs) = gs
        && ui.available_height() >= 80.
    {
        measures(ui, c, mode, gs);
    }
    for (i, text) in rows.iter().enumerate() {
        if ui.available_height() < 23. {
            break;
        }
        let (name, value) = text.split_once(" · ").unwrap_or((text, ""));
        let two = !value.is_empty()
            && ui.available_height() >= 65.
            && ui.available_width() < widgets::line_width(ui, text, bold(12.)) + 48.;
        let height = if two { 40. } else { 24. };
        let (rect, res) =
            ui.allocate_exact_size(vec2(ui.available_width(), height), egui::Sense::click());
        res.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, text));
        if res.clicked() {
            open = Some(i);
        }
        let tone = if mode == Degraded {
            c.warn
        } else if i == 0 {
            c.accent
        } else {
            c.blue
        };
        ui.painter().rect(
            rect,
            4,
            if res.hovered() { c.hover } else { c.secondary },
            Stroke::new(1., if res.has_focus() { c.focus } else { c.divider }),
            egui::StrokeKind::Inside,
        );
        let marker = if mode == Travel {
            format!("{}", i + 1)
        } else {
            String::from("●")
        };
        ui.painter().text(
            rect.left_center() + vec2(12., 0.),
            egui::Align2::CENTER_CENTER,
            marker,
            bold(10.),
            tone,
        );
        let x = rect.left() + 23.;
        let w = (rect.width() - 30.).max(1.);
        let split = if two || value.is_empty() {
            w
        } else {
            (widgets::line_width(ui, name, bold(12.)) + 8.).min(w * 0.6)
        };
        system::line_at(
            ui,
            pos2(x, rect.top() + 12.),
            split,
            name,
            bold(12.),
            c.text,
        );
        if !value.is_empty() {
            let dx = if two { 0. } else { split };
            system::line_at(
                ui,
                pos2(x + dx, rect.top() + if two { 28. } else { 12. }),
                w - dx,
                value,
                FontId::proportional(11.),
                c.muted,
            );
        }
        res.on_hover_text(text);
    }
    open
}

pub(in crate::pages::dashboard) fn inspect(
    ui: &mut Ui,
    c: Colors,
    mode: Activity,
    rows: &[String],
    index: &mut usize,
) {
    let l = LayoutSpec(c);
    *index = (*index).min(rows.len().saturating_sub(1));
    l.grid(ui, 2, |ui, i| {
        if i == 0 {
            l.group(ui, heading(mode), |ui| {
                for (n, row) in rows.iter().enumerate() {
                    ui.push_id(n, |ui| {
                        if ui
                            .add(
                                egui::Button::new(RichText::new(row).size(13.))
                                    .wrap()
                                    .selected(n == *index),
                            )
                            .clicked()
                        {
                            *index = n;
                        }
                    });
                }
            });
        } else {
            l.group(ui, "Selected evidence", |ui| {
                if let Some(row) = rows.get(*index) {
                    ui.strong(row);
                }
                ui.add_space(6.);
                system::note(ui, c, limit(mode));
            });
        }
    });
}
