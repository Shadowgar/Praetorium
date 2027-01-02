use crate::game_media::Catalogue;
use crate::presentation::{Action, Block, Content, Evidence, Recommendation, StepState, Table, TextFormat, TimelineStep};
use crate::theme::{display, pal};
use crate::widgets;
use egui::{Align, Color32, FontId, Frame, Label, Pos2, RichText, Sense, Stroke, Ui, Vec2};
use nexus_journal::Timestamp;

pub(crate) fn show(ui: &mut Ui, content: Content<'_>, media: &Catalogue, embedded: bool) -> Option<Action> {
    match content {
        Content::Fallback { text, format } => {
            formatted_text(ui, text, format);
            None
        }
        Content::Blocks(blocks) => show_blocks(ui, blocks, media, embedded),
    }
}

fn show_blocks(ui: &mut Ui, blocks: &[Block], media: &Catalogue, embedded: bool) -> Option<Action> {
    let mut action = None;
    for (index, block) in blocks.iter().enumerate() {
        ui.push_id(index, |ui| {
            if index > 0 {
                ui.add_space(4.0);
            }
            match block {
                Block::Text { text, format } => formatted_text(ui, text, *format),
                Block::Card { title, body } => {
                    let clicked = widgets::card(ui, title, |ui| show_blocks(ui, body, media, embedded));
                    action = action.or(clicked);
                }
                Block::Recommendation(next) => recommendation(ui, next),
                Block::Table(data) => table(ui, data),
                Block::CreditHistory(samples) => balance_chart(ui, samples),
                Block::Image(image) => {
                    if let Some(texture) = media.image(image.subject, &image.journal_key) {
                        let scale = (ui.available_width().min(220.0) / texture.size_vec2().x).min(1.0);
                        ui.add(egui::Image::new((texture.id(), texture.size_vec2() * scale)).alt_text(&image.alt));
                        widgets::footnote(ui, crate::game_media::ATTRIBUTION);
                    }
                }
                Block::Timeline(steps) => timeline(ui, steps),
                Block::Evidence(item) => evidence(ui, item),
                Block::Action(descriptor) => match descriptor {
                    Action::OpenObjective(_) if !embedded && widgets::button(ui, "Open objective").clicked() => {
                        action = Some(*descriptor);
                    }
                    Action::OpenObjective(_) => {}
                },
            }
        });
    }
    action
}

fn formatted_text(ui: &mut Ui, text: &str, format: TextFormat) {
    match format {
        TextFormat::Markdown => super::ask::markdown(ui, text),
        TextFormat::Plain => { ui.add(Label::new(RichText::new(text).size(16.0)).wrap()); }
        TextFormat::Metric => { ui.label(RichText::new(text).font(display(26.0))); }
    }
}

pub(crate) fn recommendation(ui: &mut Ui, next: &Recommendation) {
    widgets::recommendation(ui, &next.title, |ui| {
        if !next.text.is_empty() {
            ui.add(Label::new(next.text.as_str()).wrap());
        }
    });
}

pub(crate) fn evidence(ui: &mut Ui, item: &Evidence) {
    if let Some(at) = item.observed_at {
        ui.add(Label::new(RichText::new(format!("{} · {}", item.source, chart_time(at)))
            .size(12.0).color(pal::dim())).wrap()).on_hover_text(at.to_iso());
    } else {
        widgets::footnote(ui, &item.source);
    }
}

pub(crate) fn timeline(ui: &mut Ui, steps: &[TimelineStep]) {
    for step in steps {
        let (symbol, status, ink) = match step.state {
            StepState::Completed => ("✓", "Verified", pal::good()),
            StepState::Current => ("→", "Current", pal::accent()),
            StepState::Pending => ("·", "Pending", pal::dim()),
            StepState::Blocked => ("!", "Blocked", pal::warn()),
        };
        ui.add_space(4.0);
        widgets::split_min(ui, 0.36, 150.0, 190.0, |ui| {
            let title = ui.label(RichText::new(format!("{symbol} {status} · {}", step.title)).color(ink).strong());
            if !step.evidence.is_empty() {
                title.on_hover_text(step.evidence.join("\n"));
            }
        }, |ui| {
            for line in &step.evidence {
                widgets::footnote(ui, line);
            }
        });
    }
}

pub(crate) fn table(ui: &mut Ui, data: &Table) {
    let width = ui.available_width();
    // Keep all headings visible. Switch to keyed records if a value cannot
    // fit the narrow columns, including the shared mission conversation.
    let inner = width - 16.0 - ui.spacing().item_spacing.x * 2.0;
    let fractions = [0.27, 0.29, 0.44];
    let stacked = inner < 480.0 || data.rows.iter().any(|row| {
        row.iter().zip(fractions).any(|(cell, fraction)| {
            cell.chars().any(|c| c.is_ascii_digit())
                && widgets::line_width(ui, cell, egui::TextStyle::Body.resolve(ui.style())) > inner * fraction
        })
    });
    let rows = data.rows.iter().map(|row| row.each_ref().map(String::as_str));
    for (index, row) in std::iter::once(data.headings).chain(rows).enumerate() {
        // Stacked records already repeat the heading beside every value.
        if stacked && index == 0 && !data.rows.is_empty() { continue; }
        let fill = if index == 0 { pal::field() } else { Color32::TRANSPARENT };
        Frame::new().fill(fill).corner_radius(6).inner_margin(8).show(ui, |ui| {
            let width = (width - 16.0 - ui.spacing().item_spacing.x * 2.0).max(0.0);
            if stacked && index > 0 {
                for (heading, text) in data.headings.iter().zip(row) {
                    widgets::footnote(ui, heading);
                    ui.add(Label::new(text).wrap());
                }
                return;
            }
            ui.horizontal_top(|ui| {
                for (column, text) in row.into_iter().enumerate() {
                    let fraction = fractions[column];
                    ui.allocate_ui_with_layout(Vec2::new(width * fraction, 23.0), egui::Layout::top_down(Align::Min), |ui| {
                        ui.set_width(width * fraction);
                        let text = RichText::new(text);
                        let text = if index == 0 { text.size(12.0).color(pal::dim()) }
                            else if column == 0 { text.strong() } else { text };
                        ui.add(Label::new(text).wrap());
                    });
                }
            });
        });
        if index > 0 {
            ui.separator();
        }
    }
}

fn balance_chart(ui: &mut Ui, samples: &[(Timestamp, i64)]) {
    let Some(((first, _), (last, _))) = samples.first().zip(samples.last()) else { return };
    ui.strong("Recorded session balance");
    let min = samples.iter().map(|(_, value)| *value).min().unwrap_or_default();
    let max = samples.iter().map(|(_, value)| *value).max().unwrap_or_default();
    widgets::footnote(ui, &format!("High · {}", widgets::credits(max)));
    let (plot, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 72.0), Sense::hover());
    let plot = plot.shrink2(Vec2::new(4.0, 0.0));
    if ui.is_rect_visible(plot) {
        let painter = ui.painter();
        for y in [plot.top(), plot.center().y, plot.bottom()] {
            painter.hline(plot.x_range(), y, Stroke::new(1.0, pal::separator()));
        }
        let duration = (last.0 as f64 - first.0 as f64).max(1.0);
        let range = max as f64 - min as f64;
        let points: Vec<_> = samples.iter().map(|(at, value)| {
            let x = (at.0 as f64 - first.0 as f64) / duration;
            let y = if range == 0.0 { 0.5 } else { (*value as f64 - min as f64) / range };
            Pos2::new(egui::lerp(plot.x_range(), x as f32), egui::lerp(plot.bottom()..=plot.top(), y as f32))
        }).collect();
        for &point in &points {
            painter.circle_filled(point, 3.0, pal::accent());
        }
        if points.len() > 1 {
            painter.add(egui::Shape::line(points, Stroke::new(2.0, pal::accent())));
        }
    }
    widgets::footnote(ui, &format!("Low · {}", widgets::credits(min)));
    let time_label = |ui: &mut Ui, label: &str, at: Timestamp| {
        ui.add(Label::new(RichText::new(format!("{label} · {}", chart_time(at)))
            .size(12.0).color(pal::dim())).wrap()).on_hover_text(at.to_iso());
    };
    ui.columns(2, |columns| {
        time_label(&mut columns[0], "First", *first);
        columns[1].with_layout(egui::Layout::right_to_left(Align::Min), |ui| time_label(ui, "Last", *last));
    });
    widgets::footnote(ui, &format!("{} journal samples · local time", samples.len()));
    ui.collapsing("Balance samples", |ui| {
        for (at, value) in samples {
            ui.add(Label::new(RichText::new(format!("{} · {}", chart_time(*at), widgets::credits(*value)))
                .font(FontId::monospace(13.0))).wrap()).on_hover_text(at.to_iso());
        }
    });
}

fn chart_time(at: Timestamp) -> String {
    at.to_local_string("%d %b %Y, %H:%M:%S")
}


#[test]
fn design_02a_r6_long_answer_and_evidence_stay_inside_pane() {
    let ctx = egui::Context::default();
    crate::theme::install(&ctx);
    let data = Table {
        headings: ["Source", "Balance", "Status"],
        rows: vec![["Journal".repeat(16), "123,456,789,012 Cr".into(), "Unknown · last known".into()]],
    };
    for width in [320.0, 420.0, 600.0, 920.0] {
        ctx.run_ui(egui::RawInput::default(), |ui| {
            ui.set_width(width);
            super::ask::markdown(ui, &"Confirmed journal activity with provisional rewards. ".repeat(50));
            table(ui, &data);
            timeline(ui, &[TimelineStep {
                title: "Collect biological samples", state: StepState::Blocked,
                evidence: vec!["Journal-confirmed analyses · Bacterium, Stratum".into()],
            }]);
            assert!(ui.min_rect().width() <= width + 1.0);
        }).textures_delta.clear();
    }
}
