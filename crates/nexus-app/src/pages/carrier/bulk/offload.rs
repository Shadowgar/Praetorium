//! Compare disposal of the same already refined cargo under two delivery scenarios.
use super::{Carrier, GameState, Ui, credits, number};
use nexus_journal::Timestamp;

#[derive(Clone, Default)]
struct Scenario {
    buyer: String,
    price: i64,
    demand: i64,
    reserve: i64,
    offload: i64,
    direct_cost: i64,
    carrier_cost: i64,
    direct_minutes: i64,
    carrier_minutes: i64,
}

#[derive(Debug, PartialEq)]
struct Comparison {
    quantity: i64,
    direct: i64,
    staged: i64,
    direct_rate: i64,
    staged_rate: i64,
}

fn compare(s: &Scenario, held: i64, free: i64, price: i64, demand: i64) -> Option<Comparison> {
    let quantity = held
        .min(demand)
        .min(s.demand)
        .min(free.checked_sub(s.reserve)?);
    if quantity <= 0
        || price <= 0
        || s.price <= 0
        || s.direct_minutes <= 0
        || s.carrier_minutes <= 0
        || s.buyer.trim().is_empty()
    {
        return None;
    }
    let direct = quantity.checked_mul(price)?.checked_sub(s.direct_cost)?;
    let staged = quantity
        .checked_mul(s.price.checked_sub(s.offload)?)?
        .checked_sub(s.carrier_cost)?;
    Some(Comparison {
        quantity,
        direct,
        staged,
        direct_rate: direct.checked_mul(60)? / s.direct_minutes,
        staged_rate: staged.checked_mul(60)? / s.carrier_minutes,
    })
}

pub(super) fn panel(ui: &mut Ui, gs: &GameState, c: &Carrier, key: egui::Id) {
    ui.push_id(key.with("mine-sale"),|ui|ui.collapsing("Refinery cargo · direct or via carrier",|ui|{
        let now=Timestamp::now();
        let hold=&gs.inventory.cargo;
        let Some(market)=crate::station::local_market(gs).filter(|m|now.secs_since(m.timestamp)<900
            && ![gs.carrier.id,gs.squadron_carrier.id].contains(&Some(m.market_id))) else{
            ui.label("Open a direct buyer’s commodity market in game. Quotes expire here after 15 minutes.");return;
        };
        if gs.awaiting_loadout || gs.aboard().is_none() || hold.updated.is_zero() || hold.transfer_pending()
            || hold.updated<gs.session.start.max(gs.fleet.measurements.since) || hold.updated>now {
            ui.label("Confirm the current ship and cargo manifest first.");return;
        }
        if c.stats_updated<=Timestamp::ZERO || c.stats_updated>now || c.space.total_capacity<=0
            || !(0..=c.space.total_capacity).contains(&c.space.free_space){
            ui.label("Refresh carrier free space in Carrier Management.");return;
        }
        ui.label(format!("{} · market {} · {} t free on {} as of {}",market.station_name,market.timestamp.to_iso(),c.space.free_space,c.callsign,c.stats_updated.to_iso()));
        ui.small("Compare disposal of cargo already mined. Enter a checked onward buyer and complete delivery costs including fuel and travel. Check carrier access, space, stock and prices before transfer. No order or sale inferred.");
        let mut found=false;
        let symbols:std::collections::BTreeSet<_>=hold.items.iter().map(|i|i.symbol.as_str()).collect();
        for symbol in symbols {
            let Some(held)=gs.refined_holding(symbol) else {continue};
            if hold.items.iter().any(|i|i.symbol==symbol && (i.stolen!=0 || i.mission_id.is_some())) {continue;}
            let Some(quote)=crate::station::offer(market,symbol).filter(|q|q.sell_price>0) else {continue};
            let Some(demand)=quote.demand.filter(|n|*n>0) else {continue};
            found=true;
            let id=ui.id().with((gs.session.start,gs.aboard(),market.market_id,symbol));
            let mut s=ui.data(|d|d.get_temp::<Scenario>(id)).unwrap_or_default();
            ui.push_id(id,|ui|{
                ui.strong(format!("{} · {held} t refined · direct {} per tonne · demand {demand} t",nexus_data::commodities::display_name(symbol),credits(quote.sell_price)));
                ui.add(egui::TextEdit::singleline(&mut s.buyer).hint_text("Onward station and system").char_limit(100));
                number(ui,"Onward price · Cr/t",&mut s.price,1_000_000_000);
                number(ui,"Onward demand · t",&mut s.demand,1_000_000);
                number(ui,"Extra space to protect · t",&mut s.reserve,c.space.total_capacity);
                number(ui,"Offload · Cr/t",&mut s.offload,1_000_000_000);
                number(ui,"Direct costs · Cr",&mut s.direct_cost,1_000_000_000_000);
                number(ui,"Carrier costs excluding offload · Cr",&mut s.carrier_cost,1_000_000_000_000);
                number(ui,"Direct sale · min",&mut s.direct_minutes,100000);
                number(ui,"Carrier staging through sale · min",&mut s.carrier_minutes,100000);
                if let Some(x)=compare(&s,held,c.space.free_space,quote.sell_price,demand){
                    ui.label(format!("Matched load {} t · {} t outside comparison",x.quantity,held-x.quantity));
                    ui.label(format!("Direct · {} · {}/h",credits(x.direct),credits(x.direct_rate)));
                    ui.label(format!("Via carrier · {} · {}/h",credits(x.staged),credits(x.staged_rate)));
                    ui.small("Projected proceeds after entered costs only. Excludes earlier mining time and expenses. Zero cost inputs exclude those expenses.");
                }else{ui.label("Check both durations, onward buyer, price, demand and unreserved space.");}
                if ui.button("Clear onward scenario").clicked(){s=Scenario::default();}
            });
            ui.data_mut(|d|d.insert_temp(id,s));
        }
        if !found{ui.label("No matching refinery-only load with confirmed direct demand. Mixed, mission and stolen cargo excluded.");}
    }));
}

#[test]
fn offload_comparison_resizes_both_sales_and_preserves_losses() {
    let mut s = Scenario {
        buyer: "A".into(),
        price: 200,
        demand: 10,
        reserve: 2,
        offload: 50,
        direct_cost: 50,
        carrier_cost: 200,
        direct_minutes: 30,
        carrier_minutes: 60,
    };
    let a = compare(&s, 10, 8, 100, 9).unwrap();
    assert_eq!(
        (a.quantity, a.direct, a.staged, a.direct_rate, a.staged_rate),
        (6, 550, 700, 1100, 700)
    );
    assert_eq!(compare(&s, 10, 8, 100, 1).unwrap().staged, -50);
    s.demand = 2;
    assert_eq!(compare(&s, 10, 8, 100, 9).unwrap().quantity, 2);
    assert!(compare(&s, 10, 2, 100, 9).is_none());
    assert!(compare(&s, 0, 8, 100, 9).is_none());
}
