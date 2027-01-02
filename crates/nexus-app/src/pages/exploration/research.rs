//! Local, commander-scoped Codex study. No route mutation or remote catalog.
use super::{GameState, Ui, footnote};
use nexus_model::exploration::CodexRecord as Record;
use std::collections::{BTreeMap, BTreeSet};

type Key = (u64, u64, Option<u32>, nexus_journal::Timestamp);

#[derive(Default)]
pub(super) struct Research {
    owner: String,
    region: String,
    category: String,
    query: String,
    goals: BTreeMap<(String, String), u32>,
    selected: Option<Key>,
    notes: BTreeMap<Key, String>,
}

fn key(c: &Record) -> Key { (c.entry_id, c.system_address, c.body_id, c.ts) }

pub(super) fn body(gs: &GameState, c: &Record) -> Option<u32> {
    let s = gs.exploration.systems.get(&c.system_address)?;
    let id = c.body_id?;
    (s.address != 0 && s.address == c.system_address && !c.system.is_empty()
        && s.name.eq_ignore_ascii_case(&c.system) && s.bodies.contains_key(&id)).then_some(id)
}

fn bearing(gs: &GameState, c: &Record) -> Option<String> {
    let to = c.coordinates?;
    let id = body(gs, c)?;
    let loc = &gs.location;
    let st = gs.status.as_ref()?;
    if !crate::station::departure(gs)?.eq_ignore_ascii_case(&c.system)
        || loc.system_address != c.system_address || loc.body_id != Some(id)
        || st.timestamp.is_zero() || st.timestamp < loc.last_arrival || st.timestamp < gs.session.start
        || !st.body_name.as_deref()?.eq_ignore_ascii_case(&gs.exploration.systems[&c.system_address].bodies[&id].name)
    { return None; }
    let from = st.lat_lon().filter(|(a, b)| a.abs() <= 90.0 && b.abs() <= 180.0)?;
    let r = st.planet_radius.filter(|r| r.is_finite() && *r > 0.0)?;
    let d = nexus_model::location::surface_distance(from, to, r);
    if !d.is_finite() { return None; }
    if d < 1.0 { return Some("At recorded coordinates".into()); }
    let b = nexus_model::location::surface_bearing(from, to).round().rem_euclid(360.0);
    Some(format!("{d:.0} m · bearing {b:03.0}° from last reported position"))
}

fn choices(ui: &mut Ui, name: &str, value: &mut String, labels: BTreeMap<&str, &str>) {
    egui::ComboBox::from_id_salt(name).selected_text(labels.get(value.as_str()).copied().unwrap_or(name))
        .show_ui(ui, |ui| {
            ui.selectable_value(value, String::new(), name);
            for (id, label) in labels {
                if !id.is_empty() { ui.selectable_value(value, id.into(), label); }
            }
        });
}

impl Research {
    pub(super) fn bind(&mut self, fid: &str) {
        if self.owner != fid { *self = Self { owner: fid.into(), ..Default::default() }; }
    }

    pub(super) fn select(&mut self, c: &Record) { self.selected = Some(key(c)); }

    fn matches(&self, c: &Record) -> bool {
        (self.region.is_empty() || self.region == c.region_symbol)
            && (self.category.is_empty() || self.category == c.category_symbol)
    }

    fn progress(&self, all: &[Record]) -> usize {
        all.iter().filter(|c| self.matches(c) && c.entry_id != 0)
            .map(|c| c.entry_id).collect::<BTreeSet<_>>().len()
    }

    pub(super) fn controls<'a>(&mut self, ui: &mut Ui, gs: &'a GameState) -> Vec<&'a Record> {
        let all = &gs.exploration.codex;
        ui.horizontal_wrapped(|ui| {
            choices(ui, "All regions", &mut self.region, all.iter().map(|c| (c.region_symbol.as_str(), c.region.as_str())).collect());
            choices(ui, "All categories", &mut self.category, all.iter().map(|c| (c.category_symbol.as_str(), c.category.as_str())).collect());
            ui.add(egui::TextEdit::singleline(&mut self.query).hint_text("Entry or system").desired_width(150.0));
        });
        let count = self.progress(all);
        ui.horizontal_wrapped(|ui| {
            ui.label(format!("{count} distinct journal IDs in scope"));
            if !self.owner.is_empty() {
                let goal = self.goals.entry((self.region.clone(), self.category.clone())).or_default();
                ui.label("Session goal");
                ui.add(egui::DragValue::new(goal).range(0..=100000));
                if *goal > 0 {
                    ui.label(format!("{} still needed", (*goal as usize).saturating_sub(count)));
                }
            }
        });
        let q = self.query.trim().to_lowercase();
        let list: Vec<_> = all.iter().filter(|c| self.matches(c) && (q.is_empty() || c.name.to_lowercase().contains(&q)
            || c.system.to_lowercase().contains(&q))).collect();
        if let Some(k) = self.selected {
            if let Some(c) = list.iter().find(|c| key(c) == k) {
                ui.horizontal_wrapped(|ui| {
                    ui.strong(format!("{} · {}", c.name, c.system));
                    if let Some((a, b)) = c.coordinates {
                        ui.label(format!("Lat {a:.5}° · lon {b:.5}°"));
                        if let Some(distance) = bearing(gs, c) { ui.label(distance); }
                    } else { ui.label("Coordinates unavailable"); }
                    if ui.button("Close").clicked() { self.selected = None; }
                });
                if !self.owner.is_empty() && c.entry_id != 0 && c.system_address != 0 {
                    ui.add(egui::TextEdit::singleline(self.notes.entry(k).or_default()).id_salt(k).char_limit(512).hint_text("Private session note"));
                    footnote(ui, "Notes and goals clear on commander change or exit. Search only narrows the table.");
                }
            } else { self.selected = None; }
        }
        list
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nexus_journal::{Timestamp, events::CodexEntry};

    #[test]
    fn research_counts_ids_and_links_only_matching_scans() {
        let mut gs = GameState::default();
        let mut study = Research::default();
        study.bind("A");
        for (id, region) in [(1, "R"), (1, "R"), (2, "S"), (0, "R")] {
            let c = CodexEntry { entry_id: id, region: region.into(), category: "Science".into(), system_address: 4,
                system: "Alpha".into(), body_id: Some(7), latitude: Some(98.0), longitude: Some(0.0), ..Default::default() };
            gs.exploration.on_codex(&c, Timestamp(1));
        }
        assert_eq!(study.progress(&gs.exploration.codex), 2);
        study.region = "R".into();
        assert_eq!(study.progress(&gs.exploration.codex), 1);
        let c = gs.exploration.codex[0].clone();
        assert_eq!(c.coordinates, None);
        assert_eq!(body(&gs, &c), None);
        gs.exploration.system_mut(4, "Alpha", Timestamp(1)).body_mut(7, "Alpha 7");
        assert_eq!(body(&gs, &c), Some(7));
        study.select(&c);
        study.notes.insert(key(&c), "local".into());
        study.bind("B");
        assert!(study.notes.is_empty() && study.region.is_empty() && study.selected.is_none());
    }
}
