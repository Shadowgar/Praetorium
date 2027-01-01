//! Shared survey and travel views. Inputs are already resolved by the native services.
//! Never parse display text into an action or schedule work from a projection.
use crate::presentation::Evidence;
use crate::theme::{display, pal, size};
use crate::widgets;
use egui::{Color32, RichText, Ui};

mod earnings;
pub(super) use earnings::survey_receipts;

pub(super) fn heading(ui: &mut Ui, title: &str, evidence: Evidence) {
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(title).font(display(size::TITLE3)).color(pal::text()));
        let mut source = evidence.source;
        if let Some(time) = evidence.observed_at.filter(|t| !t.is_zero()) {
            source.push_str(&time.to_local_string(" · %d %b %Y %H:%M"));
        }
        widgets::footnote(ui, &source);
    });
}

/// Measure whole quantities, including the unit, before distributing spare room.
pub(super) fn facts(ui: &mut Ui, items: &[(&str, String, Color32)]) {
    let widths: Vec<_> = items
        .iter()
        .map(|(key, value, _)| widgets::line_width(ui, key, display(size::FOOTNOTE)).max(widgets::line_width(ui, value, display(size::HEADLINE))) + 6.0)
        .collect();
    widgets::measured_rows(ui, &widths, |ui, i| {
        let (key, value, color) = &items[i];
        ui.spacing_mut().item_spacing.y = 2.0;
        ui.label(RichText::new(*key).font(display(size::FOOTNOTE)).color(pal::dim()));
        ui.add(egui::Label::new(RichText::new(value).font(display(size::HEADLINE)).color(*color)).wrap());
    });
}

pub(super) fn panel<R>(ui: &mut Ui, draw: impl FnOnce(&mut Ui) -> R) -> R {
    widgets::card_frame()
        .inner_margin(14)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            draw(ui)
        })
        .inner
}

pub(super) fn filter(ui: &mut Ui, query: &mut String, hint: &str) {
    let width = (ui.available_width() - 66.0).clamp(86.0, 250.0);
    ui.add(egui::TextEdit::singleline(query).desired_width(width).hint_text(hint));
    if !query.is_empty() && ui.button("Clear").clicked() {
        query.clear();
    }
}

/// Wide tables share column stops. In compact space repeat the keys with their
/// values, keeping the same controls and order without a hidden column chooser.
pub(super) struct Columns<'a> {
    fields: &'a [(&'a str, f32)],
    widths: Vec<f32>,
    pub compact: bool,
}

impl<'a> Columns<'a> {
    pub fn new(ui: &Ui, fields: &'a [(&'a str, f32)]) -> Self {
        let mut widths: Vec<_> = fields.iter().map(|(name, min)| min.max(widgets::line_width(ui, name, display(size::FOOTNOTE)) + 16.0)).collect();
        // The last column carries variable-length evidence. Give it the bulk of
        // spare space before wrapping badges, species, or waypoint notes.
        let spare = ui.available_width() - widths.iter().sum::<f32>() - (fields.len() - 1) as f32 * ui.spacing().item_spacing.x;
        if let Some(last) = widths.last_mut() {
            *last += spare.max(0.0) * 0.65;
        }
        Self { fields, widths, compact: spare < 0.0 }
    }

    pub fn header(&self, ui: &mut Ui, mut draw: impl FnMut(&mut Ui, usize, &str)) {
        if !self.compact {
            widgets::measured_rows(ui, &self.widths, |ui, i| draw(ui, i, self.fields[i].0));
            ui.separator();
        }
    }

    pub fn row(&self, ui: &mut Ui, mut draw: impl FnMut(&mut Ui, usize)) {
        widgets::measured_rows(ui, &self.widths, |ui, i| {
            ui.spacing_mut().item_spacing.y = 1.0;
            if self.compact {
                widgets::th(ui, self.fields[i].0);
            }
            draw(ui, i);
        });
    }
}

pub(super) fn selectable(ui: &mut Ui, key: impl std::hash::Hash + std::fmt::Debug, name: &str, selected: bool, draw: impl FnOnce(&mut Ui)) -> bool {
    let id = ui.make_persistent_id(key);
    let frame = egui::Frame::new().inner_margin(egui::Margin::symmetric(0, 3)).fill(if selected { pal::accent_bg() } else { Color32::TRANSPARENT });
    let rect = frame
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            draw(ui);
        })
        .response
        .rect;
    let response = ui.interact(rect, id, egui::Sense::click());
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Button, ui.is_enabled(), selected, name));
    if response.has_focus() || response.hovered() {
        ui.painter().rect_stroke(rect, 4.0, egui::Stroke::new(1.0, pal::accent()), egui::StrokeKind::Inside);
    }
    if response.gained_focus() {
        response.scroll_to_me(None);
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

pub(super) fn inspector(width: f32, main: f32) -> Option<f32> {
    widgets::inspector_limit(width, main, 288.0, 360.0)
}

pub(super) fn leg(ui: &mut Ui, from: &str, to: &str, distance: Option<f64>) {
    let from = if from.trim().is_empty() { "Unknown" } else { from };
    let distance = distance.map_or_else(|| "Distance unknown".to_owned(), |v| format!("{v:.1} ly"));
    facts(ui, &[("Current system", from.into(), pal::text()), ("Next waypoint", to.into(), pal::accent()), ("Leg", distance, pal::text())]);
}

/// Keep large variable-height itineraries cheap to redraw. Only skip distant
/// rows. Retain the last measured height above the viewport and overscan for Tab.
pub(super) fn rows(ui: &mut Ui, salt: &'static str, count: usize, estimate: f32, mut draw: impl FnMut(&mut Ui, usize)) {
    if count <= 48 {
        for i in 0..count {
            draw(ui, i);
        }
        return;
    }
    let id = ui.make_persistent_id(salt);
    let mut heights = ui.data_mut(|d| d.remove_temp::<Vec<f32>>(id)).unwrap_or_default();
    heights.resize(count, estimate);
    let clip = ui.clip_rect().expand(estimate * 2.0);
    for (i, height) in heights.iter_mut().enumerate() {
        let start = ui.cursor().top();
        if start + *height < clip.top() || start > clip.bottom() {
            ui.add_space(*height);
        } else {
            draw(ui, i);
            *height = (ui.cursor().top() - start).max(1.0);
        }
    }
    ui.data_mut(|d| d.insert_temp(id, heights));
}

/// Preserve the virtual table and its keyboard/pointer actions inside a local
/// scroll area when its minimum set of columns no longer fits.
pub(super) fn table_view(ui: &mut Ui, id: &'static str, width: f32, body: impl FnOnce(&mut Ui)) {
    if ui.available_width() < width {
        egui::ScrollArea::horizontal().id_salt(id).auto_shrink([false, false]).show(ui, |ui| {
            ui.set_width(width);
            body(ui);
        });
    } else {
        body(ui);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fieldwork_bounds_long_lists() {
        let ctx = egui::Context::default();
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(720.0, 600.0))), ..Default::default() };
        let mut seen = 0;
        let mut output = ctx.run_ui(input, |ui| {
            rows(ui, "long", 4096, 40.0, |ui, _| {
                ui.add_space(40.0);
                seen += 1;
            });
        });
        output.textures_delta.clear();
        assert!((15..=20).contains(&seen), "rendered {seen} rows");
    }

    #[test]
    fn fieldwork_capacity_and_keyboard() {
        for delta in [-1.0, 0.0, 1.0] {
            assert_eq!(inspector(640.0 + widgets::GAP + 288.0 + delta, 640.0).is_some(), delta >= 0.0);
        }
        let ctx = egui::Context::default();
        crate::theme::install(&ctx);
        let mut pressed = false;
        for frame in 0..3 {
            let mut input = egui::RawInput::default();
            if frame == 2 {
                input.events.push(egui::Event::Key { key: egui::Key::Enter, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() });
            }
            let mut output = ctx.run_ui(input, |ui| {
                ui.set_width(304.0);
                let start = ui.cursor().left();
                leg(ui, "Colonia", "Dryau Aowsy AA-A h1234567890123456789012345", None);
                let id = ui.make_persistent_id(("body", 4));
                pressed |= selectable(ui, ("body", 4), "Survey", false, |ui| {
                    facts(ui, &[("Estimate", "123,456,789,012,345 Cr".into(), pal::gold()), ("Observation", "Unknown".into(), pal::dim())]);
                });
                if frame == 1 {
                    ui.memory_mut(|m| m.request_focus(id));
                }
                assert!(ui.min_rect().right() <= start + 305.0);
            });
            output.textures_delta.clear();
        }
        assert!(pressed);
    }
}
