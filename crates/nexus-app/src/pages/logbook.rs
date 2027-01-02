use crate::jobs::Slot;
use crate::theme::{display, pal};
use crate::widgets::{self, card};
use egui::{RichText, Sense, Ui};
use egui_extras::{Column, TableBuilder};
use egui_phosphor::regular as icon;
use nexus_journal::{JournalIndex, Timestamp};
use parking_lot::RwLock;
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum Tab {
    #[default]
    Activity,
    Journal,
    Jumps,
    Docks,
    Ledger,
    Legal,
}

struct EventDetail {
    index: usize,
    read: Slot<Result<(String, Option<String>), String>>,
}

#[derive(Default)]
pub struct LogbookUi {
    pub tab: Tab,
    pub filter: String,
    pub event: Option<u16>,
    pub selected: Option<usize>,
    detail: Option<EventDetail>,
    reveal_latest: bool,
    pub search: String,
    /// Entry indices matching the full-text search.
    search_hits: Slot<Result<(usize, Vec<usize>), String>>,
    searched: String,
    search_scope: Arc<()>,
    source_generation: Option<u64>,
    event_rows: EventRows,
}

impl LogbookUi {
    pub(crate) fn inspect_history(&mut self, ledger: bool) {
        self.tab = if ledger { Tab::Ledger } else { Tab::Activity };
        self.filter.clear();
        self.reveal_latest = true;
    }

    pub(crate) fn inspect_legal(&mut self) {
        self.tab = Tab::Legal;
        self.filter.clear();
        self.reveal_latest = true;
    }

    fn cancel_search(&mut self) {
        self.search_scope = Arc::new(());
        self.search_hits = Slot::default();
        self.event_rows = EventRows::default();
    }

    pub fn preference(&self) -> Tab {
        // All-commanders access stays an explicit choice in each scope.
        if self.tab == Tab::Journal { Tab::Activity } else { self.tab }
    }

    pub fn retire_scope(&mut self) {
        let tab = self.preference();
        *self = Self { tab, ..Default::default() };
    }
}

pub fn show(ui: &mut Ui, gs: &nexus_model::GameState, st: &mut LogbookUi, index: &Arc<RwLock<JournalIndex>>) {
    let reveal = std::mem::take(&mut st.reveal_latest);
    viewport(ui, reveal, |ui| content(ui, gs, st, index, reveal));
}

fn viewport(ui: &mut Ui, reveal: bool, draw: impl FnOnce(&mut Ui)) {
    let bottom = ui.max_rect().bottom();
    // The dispatcher leaves Logbook unscrolled. Only overflow from short clients
    // scrolls the controls. The historical bodies always get a finite viewport.
    let area = egui::ScrollArea::vertical().id_salt("logbook-page");
    let area = if reveal { area.vertical_scroll_offset(0.) } else { area };
    area.show(ui, |ui| {
        let rect = egui::Rect::from_min_max(ui.next_widget_position(), egui::pos2(ui.max_rect().right(), bottom));
        ui.scope_builder(egui::UiBuilder::new().max_rect(rect), draw);
    });
}

fn content(ui: &mut Ui, gs: &nexus_model::GameState, st: &mut LogbookUi, index: &Arc<RwLock<JournalIndex>>, reveal: bool) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(12.0, 10.0);
        if let Some(t) = crate::widgets::tabs(ui, st.tab, &[(Tab::Activity, "Activity"), (Tab::Journal, "All commanders"), (Tab::Jumps, "Travel"), (Tab::Docks, "Docking"), (Tab::Ledger, "Credits ledger"), (Tab::Legal, "Legal")]) {
            st.tab = t;
        }
        if st.tab != Tab::Journal {
            if ui.available_width() < 244.0 { ui.end_row(); }
            widgets::search_field(ui, &mut st.filter, "Filter", ui.available_width().min(240.0));
            if !st.filter.is_empty() && ui.small_button("Clear").clicked() { st.filter.clear(); }
        }
    });
    ui.add_space(crate::widgets::GAP);
    let f = st.filter.to_ascii_lowercase();
    let matches = |s: &str| f.is_empty() || s.to_ascii_lowercase().contains(&f);
    match st.tab {
        Tab::Activity => {
            let rows = HistoryRows::new(gs.feed.len(), f.is_empty(), |i| { let x = &gs.feed[i]; matches(&x.text) || matches(&x.event) });
            table(ui, &["When", "Event", "Details"], rows.len(), reveal, |i, col, ui| {
                let r = &gs.feed[rows.at(i)];
                match col {
                    0 => ui.label(RichText::new(r.ts.to_local_string("%d %b %H:%M:%S")).color(pal::faint())),
                    1 => ui.label(RichText::new(&r.event).color(pal::accent_soft())),
                    _ => ui.label(&r.text),
                };
            });
        }
        Tab::Journal => journal(ui, st, index),
        Tab::Jumps => {
            let h = &gs.history;
            card(ui, "", |ui| {
                let far = h.visits_for_display().filter_map(|v| v.pos.map(|p| (v, nexus_model::location::distance(p, [0.0; 3])))).max_by(|a, b| a.1.total_cmp(&b.1));
                let caption;
                let mut totals = vec![
                    ("jumps", h.jumps.len().to_string(), pal::text()),
                    ("distance", format!("{:.0} ly", h.total_distance_ly), pal::accent()),
                    ("systems visited", h.visited_count().to_string(), pal::text()),
                ];
                if let Some((v, d)) = far {
                    caption = format!("farthest from Sol ({})", v.name);
                    totals.push((&caption, format!("{d:.0} ly"), pal::purple()));
                }
                widgets::facts(ui, &totals);
            });
            ui.add_space(6.0);
            let rows = HistoryRows::new(h.jumps.len(), f.is_empty(), |i| { let j = &h.jumps[i]; matches(&j.system) });
            table(ui, &["When", "System", "Distance", "Fuel used"], rows.len(), reveal, |i, col, ui| {
                let j = &h.jumps[rows.at(i)];
                match col {
                    0 => ui.label(RichText::new(j.ts.to_local_string("%d %b %H:%M")).color(pal::faint())),
                    1 => ui.label(if j.carrier { format!("{} {}", icon::ANCHOR, j.system) } else { j.system.clone() }),
                    2 => ui.label(RichText::new(format!("{:.2} ly", j.dist)).color(pal::dim())),
                    _ => ui.label(RichText::new(format!("{:.2} t", j.fuel_used)).color(pal::dim())),
                };
            });
        }
        Tab::Docks => {
            let rows = HistoryRows::new(gs.history.docks.len(), f.is_empty(), |i| { let d = &gs.history.docks[i]; matches(&d.station) || matches(&d.system) });
            table(ui, &["When", "Station", "Type", "System"], rows.len(), reveal, |i, col, ui| {
                let d = &gs.history.docks[rows.at(i)];
                match col {
                    0 => ui.label(RichText::new(d.ts.to_local_string("%d %b %H:%M")).color(pal::faint())),
                    1 => ui.label(&d.station),
                    2 => ui.label(RichText::new(&d.station_type).color(pal::dim())),
                    _ => ui.label(&d.system),
                };
            });
        }
        Tab::Legal => {
            let mut area = egui::ScrollArea::vertical().id_salt("legal-records");
            if reveal {
                area = area.vertical_scroll_offset(0.);
            }
            area.show(ui, |ui| {
                ui.strong(format!("Recorded legal state · {}", gs.legal_state.as_deref().unwrap_or("Unknown")));
                ui.label("Unsettled fines and bounties from journal records. Confirm current status and amounts in Transactions.");
                let mut shown = false;
                for debt in gs.liabilities.iter().rev() {
                    let label = debt.label();
                    if matches(&label) {
                        ui.separator();
                        ui.add(egui::Label::new(label).wrap());
                        shown = true;
                    }
                }
                if !shown {
                    widgets::footnote(ui, if f.is_empty() {
                        "No outstanding liabilities found in available records."
                    } else {
                        "No liabilities match this filter."
                    });
                }
            });
        }
        Tab::Ledger => {
            let rows = HistoryRows::new(gs.history.ledger.len(), f.is_empty(), |i| { let e = &gs.history.ledger[i]; matches(&e.note) || matches(e.category.label()) });
            table(ui, &["When", "Category", "Amount", "Note"], rows.len(), reveal, |i, col, ui| {
                let e = &gs.history.ledger[rows.at(i)];
                match col {
                    0 => ui.label(RichText::new(e.ts.to_local_string("%d %b %H:%M")).color(pal::faint())),
                    1 => ui.label(RichText::new(e.category.label()).color(pal::accent_soft())),
                    2 => ui.label(RichText::new(format!("{}{}", if e.amount > 0 { "+" } else { "" }, widgets::credits(e.amount))).color(if e.amount >= 0 { pal::good() } else { pal::bad() })),
                    _ => ui.label(&e.note),
                };
            });
        }
    }
}

pub fn show_without_commander(ui: &mut Ui, st: &mut LogbookUi, index: &Arc<RwLock<JournalIndex>>) {
    if st.tab != Tab::Journal && crate::widgets::button(ui, "All commanders").clicked() {
        st.tab = Tab::Journal;
    }
    if st.tab == Tab::Journal {
        viewport(ui, false, |ui| journal(ui, st, index));
    }
}

/// Event-type filtering is incremental within one journal generation and search.
/// Store ascending index positions so new observations never move an existing selection.
#[derive(Default)]
struct EventRows {
    kind: Option<u16>,
    scanned: usize,
    positions: Vec<usize>,
}

impl EventRows {
    fn filter<'a>(&'a mut self, idx: &JournalIndex, kind: Option<u16>, hits: Option<&'a [usize]>) -> Option<&'a [usize]> {
        let count = hits.map_or(idx.len(), <[usize]>::len);
        if self.kind != kind || count < self.scanned {
            *self = Self { kind, ..Default::default() };
        }
        let Some(kind) = kind else { return hits };
        for row in self.scanned..count {
            let i = hits.map_or(row, |h| h[row]);
            if idx.entries.get(i).is_some_and(|e| e.name == kind) {
                self.positions.push(i);
            }
        }
        self.scanned = count;
        Some(&self.positions)
    }
}

fn journal(ui: &mut Ui, st: &mut LogbookUi, index: &Arc<RwLock<JournalIndex>>) {
    // Scope the controls, search results and detail to the same index snapshot.
    let idx = index.read();
    let generation = idx.source_generation;
    if st.source_generation != Some(generation) {
        st.source_generation = Some(generation);
        st.selected = None;
        st.detail = None;
        st.event = None;
        st.search.clear();
        st.searched.clear();
        st.cancel_search();
    }
    st.search_hits.tick_result();
    let width = ui.available_width();
    ui.horizontal_wrapped(|ui| {
        let current = st.event.map(|id| idx.name(id).to_string()).unwrap_or_else(|| "All events".into());
        egui::ComboBox::from_id_salt("evfilter").width(240.0_f32.min(width)).truncate().selected_text(&current).show_ui(ui, |ui| {
            if ui.selectable_label(st.event.is_none(), format!("All events ({})", idx.len())).clicked() {
                st.event = None;
                st.selected = None;
            }
            for (id, name, n) in idx.name_counts() {
                if ui.selectable_label(st.event == Some(id), format!("{name} ({n})")).clicked() {
                    st.event = Some(id);
                    st.selected = None;
                }
            }
        });
        if ui.available_width() < 480.0 { ui.end_row(); }
        let resp = crate::widgets::search_field(ui, &mut st.search, "Search every event: a system, station, CMDR…", (width - 100.0).clamp(130.0, 380.0));
        let needle = st.search.trim().to_ascii_lowercase();
        if needle != st.searched {
            st.selected = None;
            st.cancel_search();
            st.searched.clear();
        }
        let go = crate::widgets::primary_button(ui, "Search").clicked() || (resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
        if go && !needle.is_empty() && !st.search_hits.busy() {
            st.selected = None;
            st.searched.clone_from(&needle);
            st.event_rows = EventRows::default();
            st.search_hits.last = None;
            let index = index.clone();
            st.search_scope = Arc::new(());
            let scope = Arc::downgrade(&st.search_scope);
            st.search_hits.run(ui.ctx(), move || full_text_search(&index, &needle, generation, || scope.strong_count() == 0));
        }
        if !st.search.is_empty() && ui.small_button("Clear").clicked() {
            st.search.clear();
            st.searched.clear();
            st.selected = None;
            st.cancel_search();
        }
        if st.search_hits.busy() {
            ui.spinner();
        }
    });
    if let Some(Err(e)) = &st.search_hits.last {
        ui.label(format!("{e} Select Search to retry."));
    }
    // Rows: newest first, optionally filtered by event type and/or search hits.
    let hits = match &st.search_hits.last {
        Some(Ok((_, hits))) => Some(hits.as_slice()),
        _ if !st.search.trim().is_empty() => Some(&[][..]),
        _ => None,
    };
    let indices = st.event_rows.filter(&idx, st.event, hits);
    let count = indices.map_or(idx.len(), <[usize]>::len);
    let entry = |row: usize| {
        let i = count - 1 - row;
        indices.map_or(i, |positions| positions[i])
    };
    let kind = st.event.map(|id| idx.name(id)).unwrap_or("All events");
    let status = if st.search_hits.busy() { "Searching…" }
        else if matches!(&st.search_hits.last, Some(Err(_))) { "Search incomplete" }
        else if matches!(&st.search_hits.last, Some(Ok((count, _))) if *count < idx.len()) {
            "New events available · select Search to refresh"
        }
        else if !st.search.trim().is_empty() && st.search_hits.last.is_none() { "Select Search to scan journal files" }
        else if count == 0 && idx.is_empty() { "No events indexed" }
        else if count == 0 { "No matching events" } else { "Newest first" };
    let selected_row = st.selected.and_then(|i| {
        let position = match indices {
            Some(list) => list.binary_search(&i).ok()?,
            None => i,
        };
        (position < count).then(|| count - 1 - position)
    });
    let mut reveal = None;
    ui.horizontal_wrapped(|ui| {
        widgets::footnote(ui, &format!("{kind} · {count} events · {status}"));
        if count == 0 { return; }
        let newer = selected_row.and_then(|row| row.checked_sub(1));
        let older = selected_row.map_or(0, |row| row + 1);
        for (label, key, target) in [
            ("Newer", egui::Key::ArrowUp, newer),
            (if selected_row.is_none() { "Select newest" } else { "Older" }, egui::Key::ArrowDown, (older < count).then_some(older)),
        ] {
            let response = ui.add_enabled(target.is_some(), egui::Button::new(label).small())
                .on_hover_text(if key == egui::Key::ArrowUp { "Alt+Up" } else { "Alt+Down" });
            if let Some(row) = target && (response.clicked() || ui.input_mut(|i| i.consume_key(egui::Modifiers::ALT, key))) {
                st.selected = Some(entry(row));
                reveal = Some(row);
            }
        }
    });
    let inspector = widgets::inspector_limit(width, 640.0, 310.0, 460.0);
    let height = ui.available_height();
    let list = |ui: &mut Ui, selected: &mut Option<usize>| {
        let h = if inspector.is_some() { height } else { height * 0.53 };
        ui.set_max_height(h.max(152.0));
        history_table(ui, &["When", "Event", "File"], count, true, reveal, |mut row| {
            let i = entry(row.index());
            let e = idx.entries[i];
            row.set_selected(*selected == Some(i));
            row.col(|ui| {
                ui.label(RichText::new(Timestamp(e.ts).to_local_string("%Y-%m-%d %H:%M:%S")).color(pal::dim()));
            });
            row.col(|ui| {
                ui.label(RichText::new(idx.name(e.name)).color(pal::accent_soft()));
            });
            row.col(|ui| {
                let f = idx.files.get(e.file as usize).and_then(|p| p.file_name()).map(|n| n.to_string_lossy()).unwrap_or_default();
                ui.label(RichText::new(f).small().color(pal::dim()));
            });
            if row.response().clicked() { *selected = Some(i); }
        });
    };
    let details = |ui: &mut Ui, selected: Option<usize>, detail: &mut Option<EventDetail>| {
        if detail.as_ref().is_some_and(|entry| Some(entry.index) != selected || entry.index >= idx.len()) {
            *detail = None;
        }
        egui::ScrollArea::vertical().id_salt(("jsondetail", generation, selected))
            .max_height((if inspector.is_some() { height } else { height * 0.43 }).max(132.0))
            .show(ui, |ui| {
            if let Some(i) = selected.filter(|&i| idx.entries.get(i).is_some()) {
                // Replacing the slot disconnects late results from the previous selection.
                let pending = detail.get_or_insert_with(|| {
                    let mut reader = idx.line_reader();
                    let entry = idx.entries[i];
                    let mut read = Slot::default();
                    read.run(ui.ctx(), move || {
                        let raw = reader.read_line(&entry)
                            .ok_or_else(|| "Journal line unavailable or changed.".to_owned())?;
                        let pretty = serde_json::from_str::<serde_json::Value>(&raw).ok()
                            .and_then(|value| serde_json::to_string_pretty(&value).ok());
                        Ok((raw, pretty))
                    });
                    EventDetail { index: i, read }
                });
                pending.read.tick_result();
                let e = &idx.entries[i];
                card(ui, "", |ui| {
                    ui.add(egui::Label::new(RichText::new(idx.name(e.name)).font(display(17.0))).wrap());
                    let owner = idx.owner(e).unwrap_or("Unknown commander");
                    widgets::footnote(ui, &format!("{owner} · byte {}", e.offset));
                    let result = detail.as_ref().and_then(|entry| entry.read.last.as_ref());
                    if let Some(Ok((raw, pretty))) = result {
                        let action = if pretty.is_some() { "Copy JSON" } else { "Copy raw line" };
                        if ui.small_button(format!("{} {action}", icon::COPY)).clicked() {
                            ui.ctx().copy_text(raw.clone());
                        }
                        let text = pretty.as_ref().unwrap_or(raw);
                        ui.add(egui::Label::new(RichText::new(text).monospace().size(12.0).color(pal::text())).wrap());
                    } else if let Some(Err(message)) = result {
                        ui.colored_label(pal::warn(), message.as_str());
                        if ui.button("Retry reading event").clicked() { *detail = None; }
                    } else {
                        ui.spinner();
                        ui.label("Reading journal event…");
                    }
                });
            } else {
                card(ui, "Event details", |ui| {
                    ui.label(RichText::new("Select an event to see its full JSON.").color(pal::dim()));
                    ui.label(RichText::new(format!("{} events indexed from {} journal files.", idx.len(), idx.files.len())).font(display(13.0)).color(pal::faint()));
                });
            }
        });
    };
    if let Some(w) = inspector {
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| { ui.set_width(width - w - widgets::GAP); list(ui, &mut st.selected); });
            ui.vertical(|ui| { ui.set_width(w); details(ui, st.selected, &mut st.detail); });
        });
    } else {
        ui.vertical(|ui| list(ui, &mut st.selected));
        details(ui, st.selected, &mut st.detail);
    }
}

/// Scans every journal file for `needle` (lower-case) and returns matching entry indices.
fn full_text_search(
    index: &Arc<RwLock<JournalIndex>>,
    needle: &str,
    generation: u64,
    cancelled: impl Fn() -> bool,
) -> Result<(usize, Vec<usize>), String> {
    let (mut reader, entries) = {
        let idx = index.read();
        if cancelled() || idx.source_generation != generation {
            return Err("Journal search superseded.".into());
        }
        (idx.line_reader(), idx.entries.clone())
    };
    let mut hits = Vec::new();
    for (i, entry) in entries.iter().enumerate() {
        if cancelled() || (i % 512 == 0 && index.read().source_generation != generation) {
            return Err("Journal search superseded.".into());
        }
        let line = reader.read_line(entry).ok_or("Journal file changed or could not be read.")?;
        if line.to_ascii_lowercase().contains(needle) {
            hits.push(i);
        }
    }
    Ok((entries.len(), hits))
}

// Direct reverse indexing on the common unfiltered path. Only filters
// materialize indices. Neither path lays out offscreen history.
struct HistoryRows {
    count: usize,
    filtered: Option<Vec<usize>>,
}

impl HistoryRows {
    fn new(count: usize, all: bool, mut matches: impl FnMut(usize) -> bool) -> Self {
        let filtered = (!all).then(|| (0..count).rev().filter(|&i| matches(i)).collect());
        Self { count, filtered }
    }

    fn len(&self) -> usize {
        self.filtered.as_ref().map_or(self.count, Vec::len)
    }

    fn at(&self, row: usize) -> usize {
        self.filtered.as_ref().map_or_else(|| self.count - 1 - row, |v| v[row])
    }
}

fn table(ui: &mut Ui, headers: &[&str], rows: usize, reveal: bool, mut cell: impl FnMut(usize, usize, &mut Ui)) {
    if rows == 0 {
        widgets::footnote(ui, "No entries to show for this commander and filter.");
    }
    history_table(ui, headers, rows, false, (reveal && rows > 0).then_some(0), |mut row| {
        let i = row.index();
        for c in 0..headers.len() {
            row.col(|ui| cell(i, c, ui));
        }
    });
}

fn history_table(ui: &mut Ui, headers: &[&str], rows: usize, selectable: bool, reveal: Option<usize>, draw: impl FnMut(egui_extras::TableRow<'_, '_>)) {
    let width = ui.available_width();
    let height = (ui.available_height() - 54.0).max(90.0);
    egui::ScrollArea::horizontal().id_salt(headers).show(ui, |ui| {
        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
        // Route clicks on glyphs to the row as well as clicks between labels.
        if selectable { ui.style_mut().interaction.selectable_labels = false; }
        let mut b = TableBuilder::new(ui).id_salt(headers).striped(true).resizable(false)
            .max_scroll_height(height).min_scrolled_height(80.0)
            .sense(if selectable { Sense::click() } else { Sense::hover() })
            .cell_layout(egui::Layout::left_to_right(egui::Align::Center));
        if let Some(row) = reveal { b = b.scroll_to_row(row, None); }
        for header in headers {
            let min: f32 = match *header {
                "When" if selectable => 164.0,
                "When" => 135.0,
                "Amount" => 176.0,
                "Distance" | "Fuel used" => 104.0,
                "Details" | "Note" | "File" => 210.0,
                _ => 148.0,
            };
            b = b.column(Column::auto().at_least(min.max((width - 64.0) / headers.len() as f32)));
        }
        b.header(36.0, |mut h| {
            for t in headers {
                h.col(|ui| { widgets::th(ui, t); });
            }
        }).body(|body| body.rows(40.0, rows, draw));
        // The table rounds its extent to pixels, but the final glyph bounds can
        // end between pixels. Leave one physical pixel of horizontal travel.
        ui.expand_to_include_x(ui.min_rect().right() + 1.0 / ui.pixels_per_point());
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interaction::Screen;
    use nexus_model::{GameState, FeedItem, history::{JumpRecord, DockRecord, LedgerEntry, LedgerCategory}};
    use nexus_journal::index::IndexedObservation;
    use nexus_journal::{LineSource, Timestamp};

    #[test]
    fn watch_opens_scoped_legal_records_without_the_previous_filter() {
        let mut log = LogbookUi { tab: Tab::Journal, filter: "old".into(), ..Default::default() };
        log.inspect_legal();
        assert_eq!(log.tab, Tab::Legal);
        assert!(log.filter.is_empty() && log.reveal_latest);
        log.retire_scope();
        assert!(!log.reveal_latest);
        log.inspect_history(true);
        assert!(log.reveal_latest);
        assert_eq!(log.tab, Tab::Ledger);
        log.inspect_history(false);
        assert_eq!(log.tab, Tab::Activity);
    }

    #[test]
    fn design_02b_05_active_history() {
        for (w, h) in [(1660.0, 500.0), (1600.0, 540.0)] {
            active_history(w, h, false);
            active_history(w, h, true);
        }
    }

    fn active_history(w: f32, h: f32, extended: bool) {
        let mut gs = GameState::default();
        let ts = Timestamp(1);
        if extended {
            for i in 0..40 {
                gs.feed.push_back(FeedItem { ts, event: "Scan".into(), text: format!("Older entry {i}") });
            }
        }
        gs.feed.push_back(FeedItem { ts, event: "Docked".into(), text: "Earlier".into() });
        gs.feed.push_back(FeedItem { ts, event: "LongEvent".repeat(5), text: "Description ".repeat(9) });
        gs.history.jumps.push(JumpRecord { ts, ship: None, system: "Lave".into(), address: 1, pos: None, dist: 34.75, fuel_used: 4.13, carrier: false });
        gs.history.docks.push(DockRecord { ts, station: "Galileo".into(), station_type: "Orbis".into(), system: "Sol".into(), market_id: 1 });
        for amount in [-9876543210, 12345678901] {
            gs.history.ledger.push(LedgerEntry { ts, ship: None, purpose: Default::default(), category: LedgerCategory::Trade, amount, note: "Recorded".into() });
        }
        let mut screen = Screen::new(w, h);
        let mut state = LogbookUi::default();
        let index = Default::default();
        let mut draw = |ui: &mut Ui| show(ui, &gs, &mut state, &index);
        screen.settle(&mut draw);
        screen.whole(&"LongEvent".repeat(5));
        if extended {
            screen.scroll(1220.0, 180.0, -5000.0, &mut draw);
            screen.whole("Older entry 0");
            screen.whole("Filter");
            screen.scroll(1220.0, 180.0, 5000.0, &mut draw);
            screen.whole(&"LongEvent".repeat(5));
        }
        // Auto-sized columns follow visible rows. Check the rightmost extent
        // both on first access and after returning from another table.
        let reveal = |screen: &mut Screen, mut draw: &mut dyn FnMut(&mut Ui)| {
            screen.frame(vec![egui::Event::PointerMoved(egui::pos2(1220.0, 140.0)), egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point, delta: egui::vec2(-2200.0, 0.0),
                phase: egui::TouchPhase::Move, modifiers: Default::default(),
            }], &mut draw);
            screen.settle(&mut draw);
            screen.whole(&"Description ".repeat(9));
        };
        reveal(&mut screen, &mut draw);
        screen.click("Filter", &mut draw);
        screen.frame(vec![egui::Event::Text("DOCK".into())], &mut draw);
        screen.settle(&mut draw);
        screen.whole("Earlier");
        assert!(screen.find("LongEvent").is_none());
        screen.key(egui::Key::Backspace, &mut draw);
        screen.whole("DOC");
        screen.click("Clear", &mut draw);
        screen.click("Travel", &mut draw);
        screen.whole("34.75 ly");
        screen.whole("4.13 t");
        screen.click("Docking", &mut draw);
        screen.whole("Galileo");
        screen.whole("Orbis");
        screen.click("Credits ledger", &mut draw);
        screen.whole("+12,345,678,901 Cr");
        screen.whole("-9,876,543,210 Cr");
        screen.click("Activity", &mut draw);
        screen.whole(&"LongEvent".repeat(5));
        reveal(&mut screen, &mut draw);
        screen.click("All commanders", &mut draw);
        screen.rect("No events indexed");
    }

    #[test]
    fn design_02b_05_bounded_history() {
        let mut screen = Screen::new(490.0, 350.0);
        let mut visited = Vec::new();
        let mut draw = |ui: &mut Ui| {
            visited.clear();
            ui.label("Controls");
            history_table(ui, &["When", "Event", "File"], 100_000, true, None, |mut row| {
                visited.push(row.index());
                let value = format!("Entry {}", row.index());
                row.col(|ui| { ui.label(value); });
                row.col(|ui| { ui.label("Docked"); });
                row.col(|ui| { ui.label("History"); });
            });
            assert!(visited.len() <= 10, "rendered {} rows", visited.len());
        };
        screen.settle(&mut draw);
        screen.whole("Entry 0");
        screen.scroll(140.0, 180.0, -8_000_000.0, &mut draw);
        screen.whole("Entry 99999");
        screen.scroll(140.0, 180.0, 8_000_000.0, &mut draw);
        screen.whole("Entry 0");
        screen.whole("Controls");
    }

    #[test]
    fn journal_filter_appends_only_new_matching_positions() {
        let mut idx = JournalIndex::default();
        let file = idx.add_file("fixture.log".into());
        let append = |idx: &mut JournalIndex, name: &'static str| {
            let offset = idx.len() as u64;
            idx.push_observation(IndexedObservation {
                timestamp: Timestamp(2), source: LineSource { file, offset }, scope: 1,
                fid: None, name, line: "fixture",
            });
        };
        append(&mut idx, "Docked");
        let mut rows = EventRows::default();
        let kind = idx.id_of("Docked");
        assert_eq!(rows.filter(&idx, kind, None).unwrap(), &[0]);
        append(&mut idx, "Undocked");
        append(&mut idx, "Docked");
        assert_eq!(rows.filter(&idx, kind, None).unwrap(), &[0, 2]);
        assert_eq!(rows.filter(&idx, kind, None).unwrap(), &[0, 2]);
        assert_eq!(rows.filter(&idx, idx.id_of("Undocked"), None).unwrap(), &[1]);
        assert_eq!(rows.filter(&idx, kind, Some(&[1, 2])).unwrap(), &[2]);
    }

    #[test]
    fn aggregate_search_keeps_known_and_unknown_owners_at_their_raw_offsets() {
        let path = std::env::temp_dir().join(format!("nexus-logbook-fixture-long-filename-20261212-{}.log", std::process::id()));
        let mut journal = vec![0xff, b'\n'];
        let mut index = JournalIndex::default();
        let file = index.add_file(path.clone());
        for (line, fid) in [("marker first", Some("F1")), ("marker second", Some("F2")), (r#"{"event":"Music","value":"marker unknown"}"#, None)] {
            let offset = journal.len() as u64;
            index.push_observation(IndexedObservation {
                timestamp: Timestamp(1), source: LineSource { file, offset }, scope: 1,
                fid, name: "Music", line,
            });
            journal.extend_from_slice(line.as_bytes());
            journal.push(b'\n');
        }
        std::fs::write(&path, &journal).unwrap();
        let index = Arc::new(RwLock::new(index));
        let generation = index.read().source_generation;
        assert!(full_text_search(&index, "marker", generation.wrapping_add(1), || false).is_err());
        assert!(full_text_search(&index, "marker", generation, || true).is_err());
        let (scanned, hits) = full_text_search(&index, "marker", generation, || false).unwrap();
        assert_eq!(scanned, 3);
        assert_eq!(hits, [0, 1, 2]);
        let gs = GameState::default();
        let mut screen = Screen::new(1580.0, 580.0);
        let wait_for_detail = |screen: &mut Screen, draw: &mut dyn FnMut(&mut Ui)| {
            for _ in 0..100 {
                if screen.find("Reading journal event").is_none() { return; }
                std::thread::yield_now();
                screen.frame(vec![], &mut *draw);
            }
            panic!("journal event did not finish loading");
        };
        let mut st = LogbookUi::default();
        let mut draw = |ui: &mut Ui| show_without_commander(ui, &mut st, &index);
        screen.settle(&mut draw);
        screen.click("All commanders", &mut draw);
        screen.click("All events", &mut draw);
        screen.click("Music (3)", &mut draw);
        screen.click("Search every event", &mut draw);
        screen.frame(vec![egui::Event::Text("MARKER".into())], &mut draw);
        screen.key(egui::Key::Enter, &mut draw);
        for _ in 0..100 {
            if screen.find("3 events · Newest").is_some() { break; }
            std::thread::yield_now();
            screen.frame(vec![], &mut draw);
        }
        screen.settle(&mut draw);
        screen.rect("3 events · Newest");
        screen.click("Select newest", &mut draw);
        screen.rect("Unknown commander · byte 29");
        for pressed in [true, false] {
            screen.frame(vec![egui::Event::Key { key: egui::Key::ArrowDown, physical_key: None,
                pressed, repeat: false, modifiers: egui::Modifiers::ALT }], &mut draw);
        }
        screen.settle(&mut draw);
        screen.rect("F2 · byte 15");
        screen.click("Newer", &mut draw);
        screen.rect("Unknown commander · byte 29");
        let extra = index.read().entries[0];
        index.write().entries.push(extra);
        screen.settle(&mut draw);
        screen.whole("New events available");
        index.write().entries.pop();
        screen.settle(&mut draw);
        screen.whole("nexus-logbook-fixture-long-filename");
        let first = screen.text.iter().find(|t| t.0.contains("nexus-logbook-fixture")).unwrap().1;
        screen.click_at(first.center(), &mut draw);
        screen.rect("Unknown commander · byte 29");
        wait_for_detail(&mut screen, &mut draw);
        screen.click("Copy JSON", &mut draw);
        let json: serde_json::Value = serde_json::from_str(screen.copied.last().unwrap()).unwrap();
        assert_eq!(json["value"], "marker unknown");
        assert_eq!(screen.copied.last().unwrap(), r#"{"event":"Music","value":"marker unknown"}"#);
        let second = screen.text.iter().filter(|t| t.0.contains("nexus-logbook-fixture")).nth(1).unwrap().1;
        screen.click_at(second.center(), &mut draw);
        screen.rect("F2 · byte 15");
        let mut draw = |ui: &mut Ui| show(ui, &gs, &mut st, &index);
        for (w, h) in [(1660.0, 500.0), (1600.0, 540.0)] {
            screen.size = egui::vec2(w, h);
            screen.settle(&mut draw);
            screen.rect("F2 · byte 15");
            let row = |n| screen.text.iter().filter(|t| t.0.contains("nexus-logbook-fixture")).nth(n).unwrap().1.center();
            let (first, second) = (row(0), row(1));
            screen.click_at(first, &mut draw);
            screen.rect("Unknown commander · byte 29");
            screen.click_at(second, &mut draw);
            screen.click("Activity", &mut draw);
            screen.click("All commanders", &mut draw);
            screen.rect("F2 · byte 15");
        }
        let mut draw = |ui: &mut Ui| show_without_commander(ui, &mut st, &index);
        screen.size = egui::vec2(490.0, 545.0);
        screen.settle(&mut draw);
        wait_for_detail(&mut screen, &mut draw);
        screen.rect("Copy raw line");
        std::fs::write(&path, []).unwrap();
        st.detail = None;
        let mut draw = |ui: &mut Ui| show_without_commander(ui, &mut st, &index);
        screen.settle(&mut draw);
        wait_for_detail(&mut screen, &mut draw);
        screen.rect("Retry reading event");
        assert!(screen.find("Copy raw line").is_none() && screen.find("Copy JSON").is_none());
        std::fs::write(&path, &journal).unwrap();
        screen.click("Retry reading event", &mut draw);
        screen.settle(&mut draw);
        wait_for_detail(&mut screen, &mut draw);
        screen.click("Copy raw line", &mut draw);
        assert_eq!(screen.copied.last().unwrap(), "marker second");
        index.write().source_generation += 1;
        screen.settle(&mut draw);
        assert!(st.selected.is_none() && st.detail.is_none() && st.event.is_none());
        assert!(st.search.is_empty() && st.search_hits.last.is_none());
        std::fs::remove_file(path).unwrap();
    }
}
