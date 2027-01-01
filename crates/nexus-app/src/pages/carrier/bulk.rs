//! What-if worksheet only. Carrier orders do not report fills.
use super::{Carrier, CarrierKind, GameState, Ui};
mod offload;
use crate::widgets::credits;

#[derive(Clone, Default)]
struct Inputs {
    commodity: String,
    source: i64,
    destination: i64,
    loading: i64,
    unloading: i64,
    load: i64,
    sell: i64,
    hold: i64,
    other_reservations: i64,
    fuel: i64,
    fuel_price: i64,
    reserve: i64,
    other_costs: i64,
}

#[derive(Debug, PartialEq)]
struct Estimate {
    buy: i64,
    ask: i64,
    funding: i64,
    stock: i64,
    margin: i64,
    costs: i64,
    net: i64,
    cash_change: i64,
    trips: Option<(i64, i64)>,
}

fn estimate(p: &Inputs) -> Result<Estimate, &'static str> {
    if p.load <= 0 || p.source <= 0 || p.destination <= 0 {
        return Err("Enter source and destination prices and tonnes to load.");
    }
    if p.sell > p.load {
        return Err("Sale exceeds the planned load.");
    }
    if p.destination <= p.unloading {
        return Err("Unloading incentive leaves no positive sale order price.");
    }
    if p.fuel > 0 && p.fuel_price == 0 {
        return Err("Enter a tritium cost per tonne for this burn.");
    }
    // Controls cap unit prices at 1 billion, quantities at 1 million and total extras at 1 trillion.
    let buy = p.source + p.loading;
    let ask = p.destination - p.unloading;
    let margin = ask - buy;
    let costs = p.other_costs + p.fuel * p.fuel_price;
    let funding = p.load * buy;
    let stock = (p.load - p.sell) * buy;
    let net = margin * p.sell - costs;
    let trips = (p.hold > 0).then(|| {
        (
            (p.load + p.hold - 1) / p.hold,
            (p.sell + p.hold - 1) / p.hold,
        )
    });
    Ok(Estimate {
        buy,
        ask,
        funding,
        stock,
        margin,
        costs,
        net,
        cash_change: net - stock,
        trips,
    })
}

pub(super) fn available(c: &Carrier) -> Option<i64> {
    let f = &c.finance;
    (!c.allocation_updated.is_zero()
        && c.balance_updated == c.allocation_updated
        && f.available_balance >= 0
        && f.reserve_balance >= 0
        && f.available_balance.checked_add(f.reserve_balance) == Some(f.carrier_balance))
    .then_some(f.available_balance)
}

pub(super) fn number(ui: &mut Ui, label: &str, value: &mut i64, max: i64) {
    ui.horizontal_wrapped(|ui| {
        ui.label(label);
        ui.add(egui::DragValue::new(value).range(0..=max).speed(1));
    });
}

pub(super) fn panel(ui: &mut Ui, gs: &GameState, kind: CarrierKind, c: &Carrier) {
    let key = ui.id().with((
        "bulk-trade",
        &gs.cmdr.fid,
        &gs.cmdr.name,
        kind.label(),
        c.id,
        &c.callsign,
    ));
    offload::panel(ui, gs, c, key);
    let mut plan = ui.data(|d| d.get_temp::<Inputs>(key)).unwrap_or_default();
    ui.push_id(key, |ui| ui.collapsing("Bulk trade · owner and hauler", |ui| {
        ui.small("Local scenario only. Enter external prices and expected quantities after checking supply, demand and access. Zero incentives or costs exclude those items.");
        ui.horizontal_wrapped(|ui| {
            ui.label("Commodity");
            ui.add(egui::TextEdit::singleline(&mut plan.commodity).char_limit(80).desired_width(160.));
            if ui.button("Clear scenario").clicked() { plan = Inputs::default(); }
        });
        if !plan.commodity.trim().is_empty() {
            for o in c.trade_orders.values().filter(|o| o.commodity.eq_ignore_ascii_case(plan.commodity.trim())) {
                let price = o.price.map_or_else(|| "Price unknown".into(), credits);
                ui.label(format!("Recorded order · {} · {price} · {}", o.commodity, o.updated.to_local_string("%d %b %H:%M")));
                ui.small("Order quantities do not confirm remaining demand, stock or fills.");
            }
        }
        const PRICE: i64 = 1_000_000_000;
        const TONNES: i64 = 1_000_000;
        ui.separator();
        ui.strong("Prices and incentives · Cr/t");
        number(ui, "Source purchase", &mut plan.source, PRICE);
        number(ui, "Destination sale", &mut plan.destination, PRICE);
        number(ui, "Loading incentive", &mut plan.loading, PRICE);
        number(ui, "Unloading incentive", &mut plan.unloading, PRICE);
        ui.strong("Cargo · tonnes");
        number(ui, "Load", &mut plan.load, TONNES);
        number(ui, "Expected sale", &mut plan.sell, TONNES);
        number(ui, "Hauler payload per trip", &mut plan.hold, TONNES);
        number(ui, "Additional space to protect", &mut plan.other_reservations, TONNES);
        ui.strong("Operating costs");
        number(ui, "Tritium burn · t", &mut plan.fuel, TONNES);
        number(ui, "Tritium cost · Cr/t", &mut plan.fuel_price, PRICE);
        number(ui, "Keep in tank · t", &mut plan.reserve, TONNES);
        number(ui, "Other owner costs · Cr", &mut plan.other_costs, 1_000_000_000_000);
        let result = match estimate(&plan) {
            Ok(result) => result,
            Err(reason) => { ui.label(reason); return; }
        };
        ui.separator();
        ui.strong("Hauler · gross before personal costs");
        ui.label(format!("Loading · carrier buys at {}/t · {} total incentive", credits(result.buy), credits(plan.loading*plan.load)));
        ui.label(format!("Unloading · carrier sells at {}/t · {} total incentive", credits(result.ask), credits(plan.unloading*plan.sell)));
        if let Some((load, sell)) = result.trips {
            ui.label(format!("{load} loading trips · {sell} unloading trips with this payload"));
        } else { ui.small("Set a payload to estimate trips."); }
        ui.strong("Owner projection");
        ui.label(format!("Order funding {} · matched spread {}/t · costs {}", credits(result.funding), credits(result.margin), credits(result.costs)));
        ui.label(format!("Net on {} t after costs · {}", plan.sell, credits(result.net)));
        if plan.sell > 0 { ui.label(format!("After costs · {:.2} Cr per sold tonne", result.net as f64 / plan.sell as f64)); }
        ui.label(format!("Unsold {} t at cost · {} · cash change {}", plan.load-plan.sell, credits(result.stock), credits(result.cash_change)));
        ui.strong("Against journal snapshots");
        if let Some(bank) = available(c) {
            ui.label(format!("{} · available less order funding and costs · {}",
                c.allocation_updated.to_local_string("%d %b %H:%M"), credits(bank-result.funding-result.costs)));
        } else { ui.label("Available funding unconfirmed · refresh Carrier Management."); }
        if !c.stats_updated.is_zero() && c.space.total_capacity > 0 && (0..=c.space.total_capacity).contains(&c.space.free_space) {
            ui.label(format!("{} · space after load and additional reservations · {} t",
                c.stats_updated.to_local_string("%d %b %H:%M"), c.space.free_space-plan.load-plan.other_reservations));
        } else { ui.label("Carrier free space unknown"); }
        if !c.fuel_updated.is_zero() && c.fuel >= 0 {
            ui.label(format!("{} · fuel above requested reserve after burn · {} t",
                c.fuel_updated.to_local_string("%d %b %H:%M"), c.fuel-plan.fuel-plan.reserve));
        } else { ui.label("Tank reading unknown"); }
        ui.small("Negative balances are shortfalls. Check current orders, stock, reserved space and fuel before committing.");
    }));
    ui.data_mut(|d| d.insert_temp(key, plan));
}

#[test]
fn carrier_trade_separates_incentives_stock_and_cash() {
    let mut p = Inputs {
        source: 100,
        destination: 190,
        loading: 10,
        unloading: 20,
        load: 25,
        sell: 17,
        fuel: 2,
        fuel_price: 20,
        other_costs: 10,
        hold: 8,
        ..Default::default()
    };
    let e = estimate(&p).unwrap();
    assert_eq!(
        (e.buy, e.ask, e.margin, e.funding, e.stock),
        (110, 170, 60, 2750, 880)
    );
    assert_eq!((e.net, e.cash_change, e.trips), (970, 90, Some((4, 3))));
    p.sell = 0;
    assert_eq!(estimate(&p).unwrap().cash_change, -2800);
    p.sell = 26;
    assert!(estimate(&p).is_err());
}

#[test]
fn carrier_planner_withholds_stale_or_inconsistent_funding() {
    use nexus_journal::Timestamp;
    let mut c = Carrier::default();
    assert!(available(&c).is_none());
    c.balance_updated = Timestamp(2);
    c.allocation_updated = Timestamp(1);
    c.finance.carrier_balance = 500;
    c.finance.available_balance = 400;
    assert!(available(&c).is_none());
    c.allocation_updated = Timestamp(2);
    assert!(available(&c).is_none());
    c.finance.reserve_balance = 100;
    assert_eq!(available(&c), Some(400));
}
