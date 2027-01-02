use super::{Depot, GameState, Involvement, Timestamp, Ui, deliverable, depot_title};
use std::collections::BTreeMap;

#[derive(Default)]
pub(super) struct Plan {
    owner: (String, String, Timestamp),
    priority: Vec<u64>,
    assigned: BTreeMap<u64, BTreeMap<String, i64>>,
    payload: i64,
    carrier: i64,
    carrier_scope: (Option<u64>, usize, Timestamp),
    confirmed: BTreeMap<String, i64>,
    staged: BTreeMap<(u64, String), i64>,
}

pub(super) fn manifest(gs: &GameState, now: Timestamp) -> bool {
    let cargo = &gs.inventory.cargo;
    let start = gs
        .cmdr
        .last_login
        .max(gs.session.start)
        .max(gs.fleet.measurements.since);
    let end = gs.last_event.min(now);
    let current = |t: Timestamp| t > Timestamp::ZERO && t >= start && t <= end;
    gs.fleet
        .current()
        .is_some_and(|s| !gs.awaiting_loadout && current(s.loadout_ts) && current(cargo.updated))
}

impl Plan {
    pub(super) fn available(&self, id: u64, symbol: &str, held: i64) -> i64 {
        if let Some(lines) = self.assigned.get(&id) {
            return lines.get(symbol).copied().unwrap_or(0).min(held);
        }
        let used = self
            .assigned
            .values()
            .filter_map(|lines| lines.get(symbol))
            .sum::<i64>();
        (held - used).max(0)
    }

    pub(super) fn staged(&self, id: u64, symbol: &str) -> i64 {
        self.staged
            .get(&(id, symbol.into()))
            .copied()
            .unwrap_or_default()
    }

    fn stage(&mut self, selected: &[&Depot], shopping: &mut BTreeMap<String, i64>) {
        self.staged.clear();
        let mut stock = self.confirmed.clone();
        for depot in selected {
            for r in &depot.resources {
                let Some(left) = stock.get_mut(&r.symbol) else {
                    continue;
                };
                let ship = self.assigned[&depot.market_id]
                    .get(&r.symbol)
                    .copied()
                    .unwrap_or_default();
                let needed = (r.remaining() - ship).max(0);
                let Some(buy) = shopping.get_mut(&r.symbol) else {
                    continue;
                };
                let qty = needed.min(*left).min(*buy).max(0);
                *left -= qty;
                *buy -= qty;
                self.staged.insert((depot.market_id, r.symbol.clone()), qty);
            }
        }
    }

    fn allocate(&mut self, depots: &[&Depot], held: impl Fn(&str) -> i64) -> BTreeMap<String, i64> {
        self.assigned.clear();
        let mut stock = BTreeMap::new();
        let mut shopping = BTreeMap::new();
        for d in depots {
            let lines = self.assigned.entry(d.market_id).or_default();
            for r in &d.resources {
                let need = r.remaining();
                if need == 0 {
                    continue;
                }
                let left = stock.entry(&r.symbol).or_insert_with(|| held(&r.symbol));
                let take = need.min(*left);
                *left -= take;
                *lines.entry(r.symbol.clone()).or_default() += take;
                *shopping.entry(r.symbol.clone()).or_default() += need - take;
            }
        }
        shopping
    }

    pub(super) fn panel(
        &mut self,
        ui: &mut Ui,
        gs: &GameState,
        yours: &[(&Depot, Involvement)],
        now: Timestamp,
    ) {
        let owner = (gs.cmdr.fid.clone(), gs.cmdr.name.clone(), gs.session.start);
        if self.owner != owner {
            *self = Self {
                owner,
                ..Default::default()
            };
        }
        let eligible: Vec<_> = yours
            .iter()
            .map(|(d, _)| *d)
            .filter(|d| {
                d.market_id != 0
                    && d.updated > Timestamp::ZERO
                    && d.updated <= now
                    && !d.finished()
                    && !d.is_stale(now)
                    && d.remaining_tons() > 0
            })
            .collect();
        self.priority
            .retain(|id| eligible.iter().any(|d| d.market_id == *id));
        if eligible.is_empty() {
            self.assigned.clear();
            self.confirmed.clear();
            self.staged.clear();
            return;
        }
        let ready = manifest(gs, now);
        let carrier_id = gs
            .carrier
            .id
            .filter(|id| *id != 0 && gs.carrier.active(now));
        let scope = (
            carrier_id,
            gs.financial.carrier_movements.len(),
            gs.carrier.stats_updated,
        );
        if self.carrier_scope != scope || gs.inventory.cargo.transfer_pending() {
            self.confirmed.clear();
            self.carrier_scope = scope;
        }
        let mut net = BTreeMap::<String, i64>::new();
        for row in &gs.financial.carrier_movements {
            if Some(row.market_id) == carrier_id && row.at >= gs.session.start && row.at <= now {
                let n = net.entry(row.symbol.clone()).or_default();
                *n = n.saturating_add(row.tonnes);
            }
        }
        ui.collapsing("Stage construction loads",|ui|{
            ui.small("Select current projects in delivery order. Clean cargo goes to the first matching depot. Supplier searches respect these reservations until you clear them or leave this session.");
            for d in &eligible {
                let mut selected=self.priority.contains(&d.market_id);
                if ui.checkbox(&mut selected,format!("{} · #{}",depot_title(d),d.market_id)).changed(){
                    if selected {self.priority.push(d.market_id);}else{self.priority.retain(|id|*id!=d.market_id);}
                }
            }
            if ui.button("Clear reservations").clicked(){self.priority.clear(); self.confirmed.clear();}
            if !gs.inventory.cargo.transfer_pending() && !self.priority.is_empty() {
                for (symbol,n) in &net {
                    if *n<=0 || !eligible.iter().any(|d| self.priority.contains(&d.market_id) && d.resources.iter().any(|r| r.symbol==*symbol && r.remaining()>0)) {continue;}
                    ui.horizontal_wrapped(|ui|{
                        ui.label(format!("Personal carrier #{} · {} · {n} t net moved this session", carrier_id.unwrap(),nexus_data::commodities::display_name(symbol)));
                        ui.label("Verified available for construction");
                        ui.add(egui::DragValue::new(self.confirmed.entry(symbol.clone()).or_default()).range(0..=*n).suffix(" t"));
                    });
                    ui.small("Check carrier stock before reserving. Net transfers do not prove availability. New transfers or carrier stats clear this entry.");
                }
            }
            ui.small("Optional planning payloads in tonnes. Zero skips that estimate. Carrier trips model separate staging before ship delivery.");
            for (label,value,max) in [("Ship",&mut self.payload,5000),("Carrier",&mut self.carrier,100000)]{
                ui.horizontal(|ui|{ui.label(label);ui.add(egui::DragValue::new(value).range(0..=max).suffix(" t"));});
            }
        });
        let selected: Vec<_> = self
            .priority
            .iter()
            .filter_map(|id| eligible.iter().copied().find(|d| d.market_id == *id))
            .collect();
        let mut shopping = self.allocate(&selected, |s| {
            if ready {
                deliverable(&gs.inventory.cargo, s)
            } else {
                0
            }
        });
        if selected.is_empty() {
            self.confirmed.clear();
        }
        self.stage(&selected, &mut shopping);
        if selected.is_empty() {
            return;
        }
        if !ready {
            ui.label("Manifest unconfirmed. No ship cargo deducted.");
        }
        ui.strong(format!(
            "Staging · {} projects · {} t to source",
            selected.len(),
            shopping.values().sum::<i64>()
        ));
        ui.horizontal_wrapped(|ui| {
            for (symbol, n) in shopping {
                if n > 0 {
                    ui.label(format!(
                        "{} {n} t",
                        nexus_data::commodities::display_name(&symbol)
                    ));
                }
            }
        });
        for (index, d) in selected.iter().enumerate() {
            let lines = &self.assigned[&d.market_id];
            let held = lines.values().sum::<i64>();
            let staged = d
                .resources
                .iter()
                .map(|r| self.staged(d.market_id, &r.symbol))
                .sum::<i64>();
            let remaining = d.remaining_tons() - held - staged;
            ui.horizontal_wrapped(|ui| {
                ui.label(format!(
                    "{}. {} #{} · {} t contributed · {held} t ship · {staged} t carrier · {remaining} t to source",
                    index + 1,
                    depot_title(d),
                    d.market_id,
                    d.delivered_tons()
                ));
                for (label, load) in [("ship", self.payload), ("carrier", self.carrier)] {
                    if load > 0 {
                        ui.label(format!(
                            "{} {label} trips to source",
                            (remaining + load - 1) / load
                        ));
                    }
                }
            });
            ui.collapsing(format!("Delivery lines · #{}", d.market_id), |ui| {
                for r in &d.resources {
                    if r.remaining() == 0 {
                        continue;
                    }
                    let have = lines.get(&r.symbol).copied().unwrap_or_default();
                    let staged = self.staged(d.market_id,&r.symbol);
                    ui.label(format!(
                        "{} · {} t reported delivered · {have} t ship · {staged} t carrier · {} t to source",
                        r.name,
                        r.provided,
                        r.remaining() - have - staged
                    ));
                }
            });
        }
    }
}

#[test]
fn staging_reassigns_only_remaining_cargo_across_depots() {
    use nexus_model::colonisation::DepotResource;
    let make = |market_id| Depot {
        market_id,
        resources: vec![DepotResource {
            symbol: "steel".into(),
            required: 10,
            provided: 4,
            ..Default::default()
        }],
        my_contributions: [("Steel".into(), 3)].into(),
        ..Default::default()
    };
    let mut a = make(1);
    let b = make(2);
    let mut p = Plan::default();
    assert_eq!(p.allocate(&[&a, &b], |_| 8)["steel"], 4);
    assert_eq!(p.available(1, "steel", 8), 6);
    assert_eq!(p.available(2, "steel", 8), 2);
    assert_eq!(p.available(3, "steel", 8), 0);
    a.resources[0].provided = 9;
    assert_eq!(p.allocate(&[&a, &b], |_| 3)["steel"], 4);
    assert_eq!(p.available(1, "steel", 3), 1);
    assert_eq!(p.available(2, "steel", 3), 2);
    assert_eq!(p.allocate(&[&b, &a], |_| 3)["steel"], 4);
    assert_eq!(p.available(2, "steel", 3), 3);
    let mut shopping = p.allocate(&[&b, &a], |_| 3);
    p.confirmed.insert("steel".into(), 4);
    p.stage(&[&b, &a], &mut shopping);
    assert_eq!(
        (
            p.staged(2, "steel"),
            p.staged(1, "steel"),
            shopping["steel"]
        ),
        (3, 1, 0)
    );
    p.allocate(&[], |_| 3);
    assert_eq!(p.available(3, "steel", 3), 3);
}
