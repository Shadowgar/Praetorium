//! Body work is independent of route arrivals, optional waypoints and Vista sales.
use super::{GameState, PlannedRoute, Timestamp, Ui};
use serde::{Deserialize, Serialize};

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(super) struct Sweep {
    pub(super) targets: Vec<Target>,
    selected: Option<usize>,
    skipped: std::collections::BTreeSet<usize>,
    started: Option<Timestamp>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(super) struct Target {
    name: String,
    address: Option<u64>,
    body: Option<u32>,
    species: String,
    symbol: String,
}

impl Sweep {
    fn analysed(&self, gs: &GameState, t: &Target) -> bool {
        let (Some(system), Some(body), Some(start)) = (t.address, t.body, self.started) else {
            return false;
        };
        !t.symbol.is_empty()
            && gs.exobio.latest_analysis.iter().any(|((a, b, s, _), at)| {
                *a == system && *b == body && t.symbol.eq_ignore_ascii_case(s) && *at > start
            })
    }

    fn active(&self, gs: &GameState) -> Option<usize> {
        self.selected
            .into_iter()
            .chain(0..self.targets.len())
            .find(|i| {
                !self.skipped.contains(i)
                    && self.targets.get(*i).is_some_and(|t| !self.analysed(gs, t))
            })
    }

    fn choose(&mut self, i: usize, skip: bool) {
        if skip {
            self.skipped.insert(i);
            if self.selected == Some(i) {
                self.selected = None;
            }
        } else {
            self.skipped.remove(&i);
            self.selected = Some(i);
        }
    }
}

impl PlannedRoute {
    pub(crate) fn attach_recorded(&mut self, start: Timestamp, route: &nexus_spansh::ScanRoute) {
        let mut sweep = Sweep {
            started: Some(start),
            ..Default::default()
        };
        for system in &route.systems {
            for body in &system.bodies {
                let address = system.id64.filter(|a| *a > 0);
                let id = body
                    .id64
                    .filter(|id| Some(id & ((1u64 << 55) - 1)) == address)
                    .map(|id| (id >> 55) as u32);
                for entry in body.species() {
                    let species = entry.species.trim();
                    if species.is_empty() {
                        continue;
                    }
                    let symbol = nexus_data::exobio::species(species).map_or("", |s| s.codex);
                    sweep.targets.push(Target {
                        name: body.name.clone(),
                        address,
                        body: id,
                        species: species.into(),
                        symbol: symbol.into(),
                    });
                }
            }
        }
        self.expedition.sweep = sweep;
    }

    pub(crate) fn attach_sweep(
        &mut self,
        start: Timestamp,
        species: &str,
        list: &[&crate::untouched::Candidate],
    ) {
        let symbol = nexus_data::exobio::species(species).map_or("", |s| s.codex);
        let mut sweep = Sweep {
            started: Some(start),
            ..Default::default()
        };
        for (i, w) in self.waypoints.iter().enumerate() {
            for c in list
                .iter()
                .filter(|c| c.system.eq_ignore_ascii_case(&w.system))
            {
                let address = c
                    .address
                    .filter(|a| *a != 0 && self.addresses.get(i) == Some(&Some(*a)));
                sweep.targets.push(Target {
                    name: c.body.clone(),
                    address,
                    body: c.body_id,
                    species: species.into(),
                    symbol: symbol.into(),
                });
            }
        }
        self.expedition.sweep = sweep;
    }

    pub(crate) fn sweep_cue(&self, gs: &GameState) -> Option<(String, String)> {
        let s = &self.expedition.sweep;
        let t = s.targets.get(s.active(gs)?)?;
        Some((format!("Look for {}", t.species), t.name.clone()))
    }
}

pub(super) fn panel(ui: &mut Ui, gs: &GameState, p: &mut PlannedRoute) {
    let sweep = &mut p.expedition.sweep;
    if sweep.targets.is_empty() {
        return;
    }
    let active = sweep.active(gs);
    let title = active.map_or_else(
        || "Body sweep · review skipped and analysed targets".into(),
        |i| {
            format!(
                "Body sweep · {} · {}",
                sweep.targets[i].name, sweep.targets[i].species
            )
        },
    );
    let mut change = None;
    ui.collapsing(title,|ui|{
        ui.small("Pick a body for overlay guidance. Skipping leaves the flight plan unchanged. Only a matching journal analysis after planning confirms a target.");
        for (i,t) in sweep.targets.iter().enumerate(){
            ui.push_id(i,|ui|ui.horizontal_wrapped(|ui|{
                ui.label(format!("{} · {}", t.name, t.species));
                if sweep.analysed(gs,t){ui.label("Analysed");return;}
                if t.address.is_none() || t.body.is_none() || t.symbol.is_empty(){ui.label("Identity unverified");}
                if !crate::launch::local_only() && ui.button("Copy body").clicked(){ui.ctx().copy_text(t.name.clone());}
                if sweep.skipped.contains(&i){
                    if ui.button("Resume").clicked(){change=Some((i,false));}
                }else{
                    if ui.selectable_label(active==Some(i),"Guide here").clicked(){change=Some((i,false));}
                    if ui.button("Skip").clicked(){change=Some((i,true));}
                }
            }));
        }
    });
    if let Some((i, skip)) = change {
        sweep.choose(i, skip);
        p.expedition.revision = p.expedition.revision.wrapping_add(1);
    }
}

#[test]
fn recorded_sweep_separates_species_and_rejects_mismatched_id() {
    let route: nexus_spansh::ScanRoute = serde_json::from_value(serde_json::json!([
        {"name":"Test", "id64":42, "bodies":[
            {"name":"Test 1","id64":(42u64 + (1u64<<55)), "landmarks":[
                {"subtype":"Stratum Tectonicas"},{"subtype":"Stratum Tectonicas"},{"subtype":"Bacterium Aurasus"}]},
            {"name":"Test 2","id64":43, "landmarks":[{"subtype":"Stratum Tectonicas"}]}
        ]}
    ])).unwrap();
    let mut p = PlannedRoute::new("Exobiology", String::new(), String::new(), vec![]);
    p.attach_recorded(Timestamp(9), &route);
    let s = &p.expedition.sweep;
    assert_eq!(s.targets.len(), 3);
    assert_eq!(s.targets[2].body, None);
    let mut gs = GameState::default();
    let symbol = s.targets[0].symbol.clone();
    assert!(!symbol.is_empty());
    gs.exobio
        .latest_analysis
        .insert((42, 1, symbol, None), Timestamp(10));
    assert_eq!(s.active(&gs), Some(1));
}

#[test]
fn sweep_restart_skip_resume_and_body_evidence() {
    let mut gs = GameState::default();
    let mut s = Sweep {
        started: Some(Timestamp(10)),
        ..Default::default()
    };
    for id in 1..=2 {
        s.targets.push(Target {
            name: format!("Sol {id}"),
            address: Some(42),
            body: Some(id),
            species: "Test".into(),
            symbol: "Symbol".into(),
        });
    }
    s.choose(0, true);
    let mut s: Sweep = serde_json::from_slice(&serde_json::to_vec(&s).unwrap()).unwrap();
    assert_eq!(s.active(&gs), Some(1));
    s.choose(0, false);
    gs.exobio
        .latest_analysis
        .insert((42, 1, "Symbol".into(), None), Timestamp(9));
    gs.exobio
        .latest_analysis
        .insert((43, 1, "Symbol".into(), None), Timestamp(12));
    gs.exobio
        .latest_analysis
        .insert((42, 1, "Other".into(), None), Timestamp(12));
    assert_eq!(s.active(&gs), Some(0));
    gs.exobio
        .latest_analysis
        .insert((42, 1, "Symbol".into(), None), Timestamp(12));
    assert_eq!(s.active(&gs), Some(1));
    gs.exobio
        .latest_analysis
        .insert((42, 2, "Symbol".into(), None), Timestamp(13));
    assert_eq!(s.active(&gs), None);
}
