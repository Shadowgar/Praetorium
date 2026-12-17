//! Presentation only. Rows retain their original order and evidence text.
use super::*;
use crate::objectives::opportunities::Opportunity;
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

pub(in crate::pages::dashboard) fn title(mode: Activity, width: f32) -> &'static str {
    if width < 325. {
        return mode.title();
    }
    match mode {
        Docked => "OPPORTUNITY COMPARISON",
        Survey => "SURVEY PRIORITIES",
        Sampling => "BIOLOGICAL COLLECTION",
        Trade => "CARGO & MARKET DECISION",
        Mining => "MINING OPERATIONS",
        Redemption => "REDEMPTION & SETTLEMENT",
        _ => mode.title(),
    }
}

pub(in crate::pages::dashboard) fn height(mode: Activity, rows: f32) -> f32 {
    match mode {
        Docked => 145. + rows * 76.,
        Sampling => 148. + rows * 39.,
        Survey | Mining | Trade | Redemption => 176. + rows * 45.,
        _ => 112. + rows * 39.,
    }
}

fn track(ui: &mut Ui, c: Colors, parts: &[(f32, Color32)], marker: Option<f32>) {
    let (_, r) = ui.allocate_space(vec2(ui.available_width(), 9.));
    ui.painter().rect_filled(r, 3, c.divider);
    let mut x = r.left();
    for &(fraction, tone) in parts {
        let end = (x + fraction * r.width()).clamp(x, r.right());
        if end > x {
            ui.painter().rect_filled(
                Rect::from_min_max(pos2(x, r.top()), pos2(end, r.bottom())),
                2,
                tone,
            );
        }
        x = end;
    }
    if let Some(m) = marker {
        ui.painter().vline(
            r.left() + m * r.width(),
            r.y_range().expand(2.),
            Stroke::new(2., c.text),
        );
    }
}

fn palette(c: Colors, i: usize) -> Color32 {
    [c.accent, c.blue, c.green, c.muted][i % 4]
}

fn samples(ui: &Ui, c: Colors, r: Rect, stage: usize) {
    for i in 0..3 {
        let center = r.right_center() - vec2(14. + (2 - i) as f32 * 29., 0.);
        let done = i < stage;
        let tone = if done { c.green } else { c.muted };
        ui.painter().circle(
            center,
            10.,
            if done {
                tone.gamma_multiply(0.16)
            } else {
                c.secondary
            },
            Stroke::new(1., tone),
        );
        ui.painter().text(
            center,
            egui::Align2::CENTER_CENTER,
            if done {
                "✓".into()
            } else {
                (i + 1).to_string()
            },
            bold(12.),
            tone,
        );
    }
}

// The index always refers to the unabridged record in the detail window.
fn row(ui: &mut Ui, c: Colors, text: &str, height: f32) -> (Rect, bool) {
    let (r, res) = ui.allocate_exact_size(vec2(ui.available_width(), height), egui::Sense::click());
    res.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, text));
    if res.hovered() {
        ui.painter().rect_filled(r, 4, c.hover);
    }
    if res.has_focus() {
        ui.painter()
            .rect_stroke(r, 4, Stroke::new(1., c.focus), egui::StrokeKind::Inside);
    }
    ui.painter()
        .hline(r.x_range(), r.bottom(), Stroke::new(1., c.rule));
    let clicked = res.clicked();
    res.on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(text);
    (r.shrink2(vec2(5., 0.)), clicked)
}

pub(in crate::pages::dashboard) fn evaluations(
    ui: &mut Ui,
    c: Colors,
    scope: &str,
    records: &[(String, String, String)],
) -> Option<usize> {
    let mut open = None;
    line(
        ui,
        "Evaluated candidates · No ranked opportunities",
        14.,
        c.text,
    );
    caption(ui, scope);
    if ui.available_height() > 144. {
        caption(
            ui,
            "Net credits per hour unverified · Select a candidate to inspect",
        );
    }
    let h = (ui.available_height() / records.len() as f32 - 4.).clamp(41., 144.);
    for (i, (_, title, text)) in records.iter().enumerate() {
        if ui.available_height() < h {
            break;
        }
        let (r, clicked) = row(ui, c, text, h);
        if clicked {
            open = Some(i)
        }
        let (name, state) = title.rsplit_once(" · ").unwrap_or((title, ""));
        let w = r.width() - 12.;
        let x = r.left() + 12.;
        ui.painter()
            .vline(r.left(), r.y_range().shrink(6.), Stroke::new(3., c.blue));
        let tag = (widgets::line_width(ui, state, bold(12.)) + 8.).min(w * 0.6);
        system::line_at(ui, pos2(x, r.top() + 12.), w - tag, name, bold(14.), c.text);
        system::line_at(
            ui,
            pos2(x + w - tag, r.top() + 12.),
            tag,
            state,
            bold(12.),
            c.accent,
        );
        // Preserve the supplied units and measurements. Let long evidence wrap
        // independently so two candidates with equal estimates remain distinguishable.
        let mut y = r.top() + 22.;
        for (j, part) in text.lines().skip(1).enumerate() {
            let lines = ((r.bottom() - y - 2.) / 16.).floor() as usize;
            if lines == 0 {
                break;
            }
            let part = if j == 0 {
                part.replace("Estimated added mapping value ", "Mapping gain est. ")
                    .replace("Distance from system arrival ", "From arrival ")
            } else {
                part.to_owned()
            };
            let mut job = egui::text::LayoutJob::simple(
                part,
                FontId::proportional(12.),
                if j == 0 { c.text } else { c.muted },
                w.max(1.),
            );
            job.wrap.max_rows = lines.min(2);
            let galley = ui.painter().layout_job(job);
            if y + galley.size().y > r.bottom() {
                break;
            }
            let height = galley.size().y;
            ui.painter().galley(pos2(x, y), galley, c.text);
            y += height + 3.;
        }
    }
    open
}

fn comparison(ui: &mut Ui, c: Colors, rows: &[String], offers: &[&Opportunity]) -> Option<usize> {
    let mut open = None;
    if ui.available_height() > 75. {
        caption(ui, "Proposed actions · Net credits per hour unverified");
    }
    let h = (ui.available_height() / offers.len() as f32 - 4.).clamp(40., 84.);
    for (i, (offer, text)) in offers.iter().zip(rows).enumerate() {
        if ui.available_height() + 0.5 < h {
            break;
        }
        let (r, clicked) = row(ui, c, text, h);
        if clicked {
            open = Some(i)
        }
        let tone = if i == 0 { c.accent } else { c.blue };
        ui.painter()
            .vline(r.left(), r.y_range().shrink(5.), Stroke::new(3., tone));
        let x = r.left() + 10.;
        let w = r.width() - 10.;
        let label = offer.short_action();
        let split = (widgets::line_width(ui, label, bold(13.)) + 14.).min(w * 0.46);
        system::line_at(ui, pos2(x, r.top() + 11.), split, label, bold(13.), tone);
        system::line_at(
            ui,
            pos2(x + split, r.top() + 11.),
            w - split,
            &offer.destination,
            bold(13.),
            c.text,
        );
        let outcome = if offer.outcome.is_empty() {
            &offer.action
        } else {
            &offer.outcome
        };
        system::line_at(ui, pos2(x, r.top() + 29.), w, outcome, display(12.), c.text);
        if h >= 58. {
            system::line_at(
                ui,
                pos2(x, r.top() + 47.),
                w,
                &offer.requires,
                display(12.),
                c.muted,
            );
        }
        if h >= 76. {
            system::line_at(
                ui,
                pos2(x, r.top() + 65.),
                w,
                &offer.evidence,
                display(12.),
                c.muted,
            );
        }
    }
    open
}

fn cargo(ui: &mut Ui, c: Colors, mode: Activity, gs: &GameState) {
    let cargo = &gs.inventory.cargo;
    if mode == Mining {
        if let Some(cap) = gs.fleet.measurements.cargo_capacity.filter(|n| *n > 0)
            && !cargo.updated.is_zero()
        {
            line(
                ui,
                format!("Recorded hold   {} / {cap} t", cargo.total()),
                14.,
                c.text,
            );
            let parts: Vec<_> = cargo
                .items
                .iter()
                .enumerate()
                .map(|(i, v)| (v.count as f32 / cap as f32, palette(c, i)))
                .collect();
            track(ui, c, &parts, None);
            if ui.available_height() > 115. && !cargo.items.is_empty() {
                let (_, legend) = ui.allocate_space(vec2(ui.available_width(), 18.));
                let mut x = legend.left();
                for (i, item) in cargo.items.iter().enumerate() {
                    let label = format!("{} {} t", item.name, item.count);
                    if legend.right() - x < 52. {
                        break;
                    }
                    ui.painter().rect_filled(
                        Rect::from_center_size(pos2(x + 5., legend.center().y), vec2(8., 8.)),
                        2,
                        palette(c, i),
                    );
                    system::line_at(
                        ui,
                        pos2(x + 14., legend.center().y),
                        legend.right() - x - 14.,
                        &label,
                        display(12.),
                        c.muted,
                    );
                    x += widgets::line_width(ui, &label, display(12.)) + 28.;
                }
            }
        }
        return;
    }
    if let Some(m) = facts::local_market(gs) {
        let mut labelled = false;
        for item in &cargo.items {
            if ui.available_height() < 110. {
                break;
            }
            if let Some(n) = m
                .items
                .iter()
                .find(|i| i.name.eq_ignore_ascii_case(&item.symbol))
                .and_then(|i| i.demand)
                && item.count > 0
            {
                if !labelled && ui.available_height() >= 145. {
                    caption(
                        ui,
                        "Local buyer · Bar shows recorded demand · Marker shows cargo",
                    );
                    labelled = true;
                }
                let scale = (n as f32).max(item.count as f32);
                let tone = if (n as f32) < item.count as f32 {
                    c.warn
                } else {
                    c.green
                };
                line(
                    ui,
                    format!(
                        "{}   ·   {n} t demand   /   {} t cargo",
                        item.name, item.count
                    ),
                    13.,
                    c.text,
                );
                track(
                    ui,
                    c,
                    &[(n as f32 / scale, tone)],
                    Some(item.count as f32 / scale),
                );
            }
        }
    }
}

fn measures(ui: &mut Ui, c: Colors, mode: Activity, gs: &GameState) {
    match mode {
        Survey => {
            if let Some(sys) = gs.exploration.current_system()
                && let Some(n) = sys.fss_body_count.filter(|n| *n > 0)
            {
                track(
                    ui,
                    c,
                    &[(sys.scanned_bodies() as f32 / n as f32, c.green)],
                    None,
                );
            }
        }
        Trade | Mining => cargo(ui, c, mode, gs),
        Redemption => {
            if let Some(bio) = gs.objective_sample_estimate() {
                let maps = gs.exploration.unsold_value() as f32;
                let total = bio as f32 + maps;
                if total > 0. && maps >= 0. {
                    track(
                        ui,
                        c,
                        &[(maps / total, c.blue), (bio as f32 / total, c.accent)],
                        None,
                    );
                }
            }
        }
        _ => {}
    }
}

fn planet(ui: &Ui, c: Colors, r: Rect) {
    let center = r.left_center() + vec2(13., 0.);
    ui.painter().circle_filled(center, 12., c.rule);
    for i in 0..10 {
        let f = i as f32 / 10.;
        ui.painter().circle_filled(
            center - vec2(4., 4.) * f,
            11. - 7. * f,
            c.muted.gamma_multiply(0.23),
        );
    }
    ui.painter()
        .circle_stroke(center, 12., Stroke::new(1., c.muted));
}

pub(in crate::pages::dashboard) fn activity(
    ui: &mut Ui,
    c: Colors,
    mode: Activity,
    rows: &[String],
    gs: Option<&GameState>,
    scope: &str,
    offers: &[&Opportunity],
) -> Option<usize> {
    let mut open = None;
    ui.spacing_mut().item_spacing.y = 3.;
    if ui.available_height() >= 65. {
        line(ui, heading(mode), 15., c.text);
    }
    if ui.available_height() >= 18. {
        caption(ui, scope);
    }
    if let Some(gs) = gs
        && ui.available_height() >= 70.
    {
        if mode == Docked && !offers.is_empty() {
            return comparison(ui, c, rows, offers);
        }
        measures(ui, c, mode, gs);
    }
    let width = ui.available_width();
    let roomy = width >= 275.;
    let average = ui.available_height() / rows.len().max(1) as f32;
    for (i, text) in rows.iter().enumerate() {
        if ui.available_height() < 23. {
            break;
        }
        let (mut name, mut value) = text.split_once(" · ").unwrap_or((text, ""));
        let mut detail = String::new();
        let mut tone = c.blue;
        let mut mark = None;
        let mut stage = None;
        let mut body = false;
        if let Some(gs) = gs {
            match mode {
                Survey if i >= 3 => {
                    if let Some(sys) = gs.exploration.current_system()
                        && let Some(b) = sys
                            .bodies
                            .values()
                            .find(|b| b.short_name(&sys.name) == name)
                    {
                        body = true;
                        detail = b
                            .planet_class
                            .as_deref()
                            .or(b.star_type.as_deref())
                            .unwrap_or("Class unknown")
                            .to_owned();
                        if b.landable {
                            detail.push_str(" · Landable")
                        }
                        if let Some(a) = b.atmosphere.as_ref().filter(|a| !a.is_empty()) {
                            detail.push_str(" · ");
                            detail.push_str(a);
                        }
                        if b.bio_signals > 0 {
                            detail.push_str(&format!(" · {} bio signals", b.bio_signals));
                        }
                        tone = c.accent;
                    }
                }
                Sampling if i == 0 => {
                    if let Some(s) = &gs.exobio.current {
                        stage = Some(s.stage as usize);
                        detail = value.to_owned();
                        value = "";
                    }
                }
                Sampling if i >= rows.len().saturating_sub(gs.exobio.unsold.len()) => {
                    detail = format!("Held record · {value}");
                    stage = Some(3);
                    value = "";
                }
                Mining if name == "Hold" => {
                    let items = &gs.inventory.cargo.items;
                    if let Some(n) = i.checked_sub(rows.len().saturating_sub(items.len()))
                        && let Some(item) = items.get(n)
                    {
                        name = &item.name;
                        value = value.rsplit_once(" · ").map_or(value, |(_, v)| v);
                        detail = "Recorded cargo".into();
                        mark = Some(palette(c, n));
                    }
                }
                Redemption if i < 2 => {
                    tone = if i == 0 { c.blue } else { c.accent };
                    mark = Some(tone);
                }
                Redemption if !value.is_empty() => {
                    tone = c.green;
                    detail = "Recorded receipt".into();
                }
                Degraded => tone = c.warn,
                _ => {}
            }
        }
        let tall = roomy && ui.available_height() >= 44. && !detail.is_empty();
        let wrap = !tall
            && !value.is_empty()
            && widgets::line_width(ui, text, bold(13.)) + 25. > width
            && ui.available_height() >= 44.;
        let h = if tall || wrap {
            44.
        } else {
            (average - 3.).clamp(23., 36.).min(ui.available_height())
        };
        let info = if detail.is_empty() {
            text.clone()
        } else {
            format!("{text} · {detail}")
        };
        let (r, clicked) = row(ui, c, &info, h);
        if clicked {
            open = Some(i);
        }
        let mut x = r.left();
        let mut right = r.right();
        if body && tall {
            planet(ui, c, r);
            x += 34.;
        }
        if let Some(color) = mark {
            ui.painter().rect_filled(
                Rect::from_center_size(r.left_center() + vec2(5., 0.), vec2(9., 9.)),
                2,
                color,
            );
            x += 17.;
        }
        if let Some(n) = stage {
            if tall {
                samples(ui, c, r, n);
                right -= 90.;
            } else {
                value = &detail;
            }
        }
        let w = (right - x).max(1.);
        let top = if tall || wrap {
            r.top() + 12.
        } else {
            r.center().y
        };
        let v = if wrap || value.is_empty() {
            0.
        } else {
            (widgets::line_width(ui, value, bold(12.)) + 5.).min(w * 0.61)
        };
        system::line_at(ui, pos2(x, top), w - v, name, bold(13.), c.text);
        if !value.is_empty() {
            system::line_at(
                ui,
                if wrap {
                    pos2(x, r.top() + 30.)
                } else {
                    pos2(right - v, top)
                },
                if wrap { w } else { v },
                value,
                bold(12.),
                tone,
            );
        }
        if tall {
            system::line_at(
                ui,
                pos2(x, r.top() + 30.),
                w,
                &detail,
                display(12.),
                c.muted,
            );
        }
    }
    if mode == Redemption
        && let Some(gs) = gs
        && ui.available_height() > 45.
        && roomy
    {
        let receipts = if gs.exploration.sales.is_empty() && gs.exobio.sales.is_empty() {
            ("No data receipts", c.muted)
        } else {
            ("Sale receipts", c.green)
        };
        ui.columns(3, |cols| {
            for (col, (label, tone)) in cols.iter_mut().zip([
                ("Held estimates", c.accent),
                receipts,
                ("Attribution unknown", c.muted),
            ]) {
                let (_, r) = col.allocate_space(vec2(col.available_width(), 27.));
                col.painter()
                    .hline(r.x_range(), r.top() + 2., Stroke::new(3., tone));
                system::line_at(
                    col,
                    r.left_center() + vec2(0., 4.),
                    r.width(),
                    label,
                    display(11.),
                    tone,
                );
            }
        });
    }
    if ui.available_height() > 41. && matches!(mode, Survey | Sampling | Mining | Docked) {
        wrapped(ui, limit(mode), 12., 2, c.muted);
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
