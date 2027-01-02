//! Compare obligations with a single pool of recorded, unassigned cargo per symbol.
use super::{GameState, MapAction, MiningUi, Tab, Timestamp, Ui, WhereUi, card};
use nexus_journal::companion::commodity_symbol;
use nexus_model::missions::Mission;
use std::collections::BTreeMap;

#[derive(Default)]
struct Demand<'a> {
    orders: Vec<(&'a Mission, i64)>,
    total: i64,
    loose: Option<i64>,
}

fn demands(gs: &GameState, now: Timestamp) -> BTreeMap<String, Demand<'_>> {
    let mut groups = BTreeMap::<String, Demand>::new();
    for m in gs.missions.active.values() {
        if !m.name.split('_').any(|s| s.eq_ignore_ascii_case("mining"))
            || m.redirected
            || m.details_unknown
            || m.accepted > now
            || m.expiry.is_some_and(|at| at <= now)
            || m.cargo_delivered < 0
        {
            continue;
        }
        let Some(raw) = m.commodity_symbol.as_deref() else {
            continue;
        };
        let symbol = commodity_symbol(raw.trim());
        let goal = if m.cargo_total > 0 {
            m.cargo_total
        } else {
            m.count.unwrap_or_default()
        };
        if symbol.is_empty() || goal <= m.cargo_delivered {
            continue;
        }
        let left = goal - m.cargo_delivered;
        let group = groups.entry(symbol).or_default();
        group.total = group.total.saturating_add(left);
        group.orders.push((m, left));
    }
    let hold = &gs.inventory.cargo;
    let confirmed = !hold.updated.is_zero()
        && hold.updated <= now
        && gs.aboard().is_some()
        && hold.updated >= gs.session.start.max(gs.fleet.measurements.since);
    for (symbol, group) in &mut groups {
        group
            .orders
            .sort_by_key(|(m, _)| (m.expiry.is_none(), m.expiry, m.id));
        if confirmed {
            group.loose = Some(
                hold.items
                    .iter()
                    .filter(|item| {
                        item.mission_id.is_none() && commodity_symbol(&item.symbol) == *symbol
                    })
                    .map(|item| item.count.saturating_sub(item.stolen.max(0)).max(0))
                    .fold(0i64, i64::saturating_add),
            );
        }
    }
    groups
}

pub(super) fn panel(
    ui: &mut Ui,
    gs: &GameState,
    st: &mut MiningUi,
    now: Timestamp,
) -> Option<MapAction> {
    let groups = demands(gs, now);
    if groups.is_empty() {
        return None;
    }
    let mut action = None;
    card(ui, "Mining contracts", |ui| {
        ui.small("Open quantities exclude recorded deliveries. Check the mission panel for acquisition rules and wing progress. Cargo is unallocated and purchase eligibility is unverified.");
        for (symbol, group) in groups {
            let name = nexus_data::commodities::display_name(&symbol);
            ui.separator();
            ui.strong(format!("{name} · {} t required", group.total));
            match group.loose {
                Some(n) => {
                    ui.label(format!(
                        "{n} t unassigned and legal by manifest · {} t short if accepted",
                        group.total.saturating_sub(n).max(0)
                    ));
                }
                None => {
                    ui.label("Current cargo unconfirmed");
                }
            }
            for (m, left) in group.orders {
                let due = m.expiry.map_or_else(
                    || "Deadline unknown".into(),
                    |t| t.to_local_string("%d %b %H:%M"),
                );
                let reward = m
                    .reward
                    .filter(|n| *n > 0)
                    .map_or_else(|| "Reward unknown".into(), crate::widgets::credits);
                ui.label(format!("{} · {left} t · {due} · {reward}", m.title));
                ui.label(m.destination_label());
                let destination = m
                    .destination_system
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty());
                ui.push_id(m.id, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        if let Some(system) = destination {
                            if ui.button("Review destination").clicked() {
                                action = Some(MapAction::PlotTo(system.to_owned()));
                            }
                        }
                        if WhereUi::supports_material(&name)
                            && ui.button("Find surface sources").clicked()
                        {
                            st.find.prepare_contract(&name, destination);
                            st.tab = Tab::Where;
                        }
                    })
                });
            }
        }
    });
    action
}

#[test]
fn mining_contracts_pool_once_and_respect_deadlines_and_delivery_progress() {
    use nexus_model::inventory::CargoEntry;
    let mut gs = GameState::default();
    gs.fleet.current_ship_id = Some(2);
    gs.inventory.cargo.updated = Timestamp(40);
    for (count, stolen, mission_id) in [(9, 2, None), (4, 0, Some(1))] {
        gs.inventory.cargo.items.push(CargoEntry {
            symbol: "gold".into(),
            count,
            stolen,
            mission_id,
            ..Default::default()
        });
    }
    for (id, expiry, name) in [
        (1, 80, "Mission_Mining"),
        (2, 70, "Mission_Mining_Boom"),
        (3, 50, "Mission_Mining"),
        (4, 90, "Mission_Delivery"),
    ] {
        gs.missions.active.insert(
            id,
            Mission {
                id,
                name: name.into(),
                expiry: Some(Timestamp(expiry)),
                commodity_symbol: Some(if id == 1 { "$Gold_Name;" } else { "gold" }.into()),
                cargo_total: 10,
                cargo_delivered: 2,
                ..Default::default()
            },
        );
    }
    let groups = demands(&gs, Timestamp(50));
    let g = &groups["gold"];
    assert_eq!(
        (groups.len(), g.total, g.loose, g.orders[0].0.id),
        (1, 16, Some(7), 2)
    );
    gs.session.start = Timestamp(45);
    assert!(demands(&gs, Timestamp(50))["gold"].loose.is_none());
}
