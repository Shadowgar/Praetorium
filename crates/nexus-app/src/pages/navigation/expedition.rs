//! Personal itinerary notes are separate from arrival evidence and mission completion.
use super::{GameState, PlannedRoute, Timestamp, Ui};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Plan {
    pub(super) sweep: super::sweep::Sweep,
    pub(super) stops: BTreeMap<usize, Milestone>,
    pub(super) home: String,
    preparation: String,
    reserve: i64,
    #[serde(skip)]
    pub(super) revision: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Milestone {
    pub(super) optional: bool,
    pub(super) note: String,
    pub(super) due: String,
    pub(super) checked: bool,
}

impl PlannedRoute {
    pub(super) fn expedition_kind(&self) -> bool {
        matches!(
            self.kind,
            "Road to riches" | "Bonus hunt" | "Exobiology" | "Tour"
        )
    }
    pub(crate) fn optional(&self, i: usize) -> bool {
        self.expedition_kind() && self.expedition.stops.get(&i).is_some_and(|m| m.optional)
    }
    fn apply_plan(&mut self, mut plan: Plan) {
        plan.sweep = self.expedition.sweep.clone();
        plan.stops.retain(|_, m| *m != Milestone::default());
        plan.revision = self.expedition.revision.wrapping_add(1);
        self.expedition = plan;
        self.reconcile();
    }
}

fn due(value: &str) -> Option<Timestamp> {
    if value.len() != 16 || !value.is_ascii() {
        return None;
    }
    let t = Timestamp::parse(&format!("{}:00", value.replace(' ', "T")))?;
    (t.to_chrono().format("%Y-%m-%d %H:%M").to_string() == value).then_some(t)
}

pub(super) fn panel(ui: &mut Ui, gs: &GameState, p: &mut PlannedRoute) {
    if !p.expedition_kind() || p.waypoints.is_empty() {
        return;
    }
    ui.push_id(("expedition",p.id),|ui|ui.collapsing("Expedition milestones and return plan",|ui|{
        let key=ui.id().with("draft");
        let mut draft=ui.data(|d|d.get_temp::<Plan>(key)).unwrap_or_else(||p.expedition.clone());
        let mut index=ui.data(|d|d.get_temp::<usize>(key.with("stop"))).unwrap_or_else(||if p.remaining().is_empty(){0}else{p.original_index(0)}).min(p.waypoints.len()-1);
        ui.small("Saved with this itinerary. Replacing or clearing the route retires its notes. Checklist marks never confirm a visit or complete an objective.");
        ui.horizontal_wrapped(|ui|{
            ui.label("Return plan");
            ui.add(egui::TextEdit::singleline(&mut draft.home).hint_text("Home port, fallback and refuelling").char_limit(240));
            ui.label("Keep in reserve");
            ui.add(egui::DragValue::new(&mut draft.reserve).range(0..=1_000_000_000_000_i64).suffix(" Cr"));
        });
        if draft.reserve>0 {
            ui.label(gs.trade_capital().map_or_else(||"Spendable credits unknown".into(),|n|format!("After planned reserve · {}",crate::widgets::credits(n-draft.reserve))));
        }
        ui.horizontal_wrapped(|ui|{
            ui.label("Ship preparation");
            ui.add(egui::TextEdit::singleline(&mut draft.preparation).hint_text("Range, scoop, repairs and supplies").char_limit(240));
        });
        let required=(0..p.waypoints.len()).filter(|i|!p.optional(*i)).count();
        let visited=p.visited.iter().filter(|i|!p.optional(**i)).count();
        ui.strong(format!("{visited} of {required} required visits · {} personal checks saved",p.expedition.stops.values().filter(|m|m.checked).count()));
        let now=Timestamp::now();
        for (i,m) in &p.expedition.stops{
            if m.checked || m.due.is_empty(){continue;}
            let state=if due(&m.due).is_some_and(|t|t<now){"Overdue"}else{"Due"};
            if ui.link(format!("{state} {} UTC · {}. {}",m.due,i+1,p.waypoints[*i].system)).clicked(){index=*i;}
        }
        egui::ComboBox::from_id_salt("milestone").selected_text(format!("{}. {}",index+1,p.waypoints[index].system)).show_ui(ui,|ui|{
            for (i,w) in p.waypoints.iter().enumerate(){
                let state=if p.visited(i){"Visited"}else if p.optional(i){"Optional"}else{"Required"};
                ui.selectable_value(&mut index,i,format!("{}. {} · {state}",i+1,w.system));
            }
        });
        let m=draft.stops.entry(index).or_default();
        ui.horizontal_wrapped(|ui|{
            ui.checkbox(&mut m.optional,"Optional stop");
            ui.checkbox(&mut m.checked,"Personal milestone done");
        });
        ui.small("A passed optional stop drops out of the remaining route. Make it required again to revisit it.");
        ui.add(egui::TextEdit::singleline(&mut m.note).hint_text("Milestone or field notes").char_limit(320).desired_width(ui.available_width()));
        ui.horizontal_wrapped(|ui|{
            ui.label("Due UTC");
            ui.add(egui::TextEdit::singleline(&mut m.due).hint_text("YYYY-MM-DD HH:MM").char_limit(16));
        });
        let invalid=draft.stops.iter().find(|(_,m)|!m.due.is_empty() && due(&m.due).is_none()).map(|(i,_)|*i);
        if let Some(i)=invalid {ui.label(format!("Check the UTC date and time at stop {} or clear it.",i+1));}
        ui.horizontal_wrapped(|ui|{
            if ui.add_enabled(invalid.is_none(),egui::Button::new("Save expedition")).clicked(){
                p.apply_plan(draft.clone());
                draft=p.expedition.clone();
            }
            if ui.button("Undo unsaved edits").clicked(){draft=p.expedition.clone();}
        });
        ui.data_mut(|d|{d.insert_temp(key,draft);d.insert_temp(key.with("stop"),index);});
    }));
}

#[test]
fn expedition_dates_require_calendar_times() {
    assert!(due("2028-02-29 12:05").is_some());
    assert!(due("2027-02-29 12:05").is_none());
    assert!(due("2027-01-10 25:00").is_none());
}
