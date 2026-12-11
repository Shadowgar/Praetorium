use crate::game_media::{Catalogue, Subject};
use crate::objectives::assessment::BalanceEvidence;
use crate::objectives::mission::RewardRow;
use crate::objectives::opportunities::Opportunity;
use crate::objectives::Id;
use crate::theme::{display, pal};
use crate::widgets;
use egui::{Align, Color32, FontId, Frame, Label, Pos2, RichText, Sense, Stroke, Ui, Vec2};
use nexus_journal::Timestamp;

pub(crate) enum Rich {
    Balance { evidence: BalanceEvidence, samples: Vec<(Timestamp, i64)> },
    Ship { key: String, title: String, detail: String },
    Station { name: String, system: String, at: Timestamp },
    Biology { name: String, at: Timestamp },
    Mission { id: Id, status: String, action: Option<String>, rewards: Vec<RewardRow> },
    Comparison(Vec<Opportunity>),
}

pub(crate) fn show(ui: &mut Ui, content: &[Rich], media: &Catalogue, embedded: bool) -> Option<Id> {
    let mut open = None;
    for (index, item) in content.iter().enumerate() {
        ui.push_id(index, |ui| {
            ui.add_space(8.0);
            match item {
                Rich::Balance { evidence, samples } => {
                    widgets::card(ui, "Credit balance", |ui| {
                        ui.label(RichText::new(widgets::credits(evidence.confirmed)).font(display(26.0)));
                        recorded(ui, "Game-confirmed balance", evidence.confirmed_at);
                        if let Some(estimate) = evidence.tracked_text() {
                            ui.label(estimate);
                        }
                        if let Some(freshness) = evidence.freshness_text() {
                            widgets::footnote(ui, freshness);
                        }
                        if samples.len() >= 2 {
                            balance_chart(ui, samples);
                        }
                    });
                }
                Rich::Ship { key, title, detail } => {
                    widgets::card(ui, title, |ui| {
                        ui.label(detail);
                        if let Some(texture) = media.image(Subject::Ship, key) {
                            let scale = (ui.available_width().min(220.0) / texture.size_vec2().x).min(1.0);
                            ui.add(egui::Image::new((texture.id(), texture.size_vec2() * scale)).alt_text(title));
                            widgets::footnote(ui, crate::game_media::ATTRIBUTION);
                        }
                    });
                }
                Rich::Station { name, system, at } => {
                    widgets::card(ui, name, |ui| {
                        ui.label(system);
                        recorded(ui, "Journal location", *at);
                    });
                }
                Rich::Biology { name, at } => {
                    widgets::card(ui, name, |ui| recorded(ui, "Journal-confirmed analysis", *at));
                }
                Rich::Mission { id, status, action, rewards } => {
                    widgets::card(ui, status, |ui| {
                        if let Some(action) = action {
                            widgets::recommendation(ui, "Recommended next", |ui| { ui.label(action); });
                        }
                        if !rewards.is_empty() {
                            widgets::section(ui, "Rewards and evidence");
                            reward_table(ui, rewards);
                        }
                        if !embedded && widgets::button(ui, "Open objective").clicked() {
                            open = Some(*id);
                        }
                    });
                }
                Rich::Comparison(options) => comparison(ui, options.iter()),
            }
        });
    }
    open
}

fn recorded(ui: &mut Ui, source: &str, at: Timestamp) {
    ui.label(RichText::new(format!("{source} · {}", at.to_local_string("%d %b %Y, %H:%M:%S")))
        .size(12.0).color(pal::dim())).on_hover_text(at.to_iso());
}

pub(crate) fn reward_table(ui: &mut Ui, rows: &[RewardRow]) {
    table(ui, ["State", "Credits", "Basis"], rows.iter().map(|row| [
        row.label, row.value.as_str(), row.basis.as_str(),
    ]));
}

pub(crate) fn comparison<'a>(ui: &mut Ui, options: impl Iterator<Item = &'a Opportunity>) {
    let rows: Vec<_> = options.collect();
    table(ui, ["Destination", "Next action", "Outcome"], rows.iter().map(|row| [
        row.destination.as_str(), row.action.as_str(),
        if row.outcome.is_empty() { "Outcome unknown" } else { row.outcome.as_str() },
    ]));
}

fn table<'a>(ui: &mut Ui, headings: [&'a str; 3], rows: impl Iterator<Item = [&'a str; 3]>) {
    let width = ui.available_width();
    for (index, row) in std::iter::once(headings).chain(rows).enumerate() {
        let fill = if index == 0 { pal::field() } else { Color32::TRANSPARENT };
        Frame::new().fill(fill).corner_radius(6).inner_margin(8).show(ui, |ui| {
            let width = (width - 16.0 - ui.spacing().item_spacing.x * 2.0).max(0.0);
            ui.horizontal_top(|ui| {
                for (column, text) in row.into_iter().enumerate() {
                    let fraction = [0.27, 0.29, 0.44][column];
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
    ui.add_space(8.0);
    ui.strong("Recorded session balance");
    let min = samples.iter().map(|(_, value)| *value).min().unwrap_or_default();
    let max = samples.iter().map(|(_, value)| *value).max().unwrap_or_default();
    let Some(((first, _), (last, _))) = samples.first().zip(samples.last()) else { return };
    let (first, last) = (first.0, last.0);
    let (area, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 86.0), Sense::hover());
    if ui.is_rect_visible(area) {
        let plot = area.shrink2(Vec2::new(6.0, 12.0));
        let painter = ui.painter();
        for y in [plot.top(), plot.center().y, plot.bottom()] {
            painter.hline(plot.x_range(), y, Stroke::new(1.0, pal::separator()));
        }
        let points: Vec<_> = samples.iter().map(|(at, value)| {
            let x = (at.0 as f64 - first as f64) / (last as f64 - first as f64).max(1.0);
            let y = (*value as f64 - min as f64) / (max as f64 - min as f64).max(1.0);
            Pos2::new(egui::lerp(plot.x_range(), x as f32), egui::lerp(plot.bottom()..=plot.top(), y as f32))
        }).collect();
        painter.add(egui::Shape::line(points.clone(), Stroke::new(2.0, pal::accent())));
        for point in points {
            painter.circle_filled(point, 3.0, pal::accent());
        }
    }
    widgets::footnote(ui, &format!("{} to {} · {} journal samples", widgets::credits(min), widgets::credits(max), samples.len()));
    ui.collapsing("Balance samples", |ui| {
        for (at, value) in samples {
            ui.label(RichText::new(format!("{} · {}", at.to_local_string("%H:%M:%S"), widgets::credits(*value)))
                .font(FontId::monospace(13.0)));
        }
    });
}
