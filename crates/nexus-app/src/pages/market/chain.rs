//! Station-connected runs over the current local route result. A sale releases its load
//! and proceeds before the next buy. Repeated quotes are not additional liquidity.
use super::{GameState, TradeRoute, Ui, pad_rank};
use crate::pages::navigation::{PlannedRoute, Waypoint};
use crate::widgets::credits;
use nexus_galaxy::{CarrierAccess, TradeQuery, TradeStation};
use nexus_journal::Timestamp;
use std::collections::BTreeMap;

#[derive(Clone)]
pub(super) struct Options {
    hops: usize,
    closed: bool,
    reserve: i64,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            hops: 2,
            closed: false,
            reserve: 0,
        }
    }
}

#[derive(Clone, Copy)]
struct Step<'a> {
    route: &'a TradeRoute,
    units: i64,
    cash: i64,
}

fn usable(s: &TradeStation, pad: char, now: i64, age: f64) -> bool {
    s.market_id != 0
        && !s.system.trim().is_empty()
        && s.pos.iter().all(|n| n.is_finite())
        && pad_rank(s.max_pad) >= pad_rank(Some(pad))
        && (!s.is_carrier
            || CarrierAccess::classify(s.carrier_access.as_deref()) == CarrierAccess::Open)
        && s.market_updated_unix > 0
        && s.market_updated_unix <= now
        && ((now - s.market_updated_unix) as f64) < age * 3600.
}

struct Search<'a> {
    options: &'a Options,
    edges: BTreeMap<u64, Vec<&'a TradeRoute>>,
    capacity: i64,
    best: Vec<Step<'a>>,
    remaining: usize,
}

impl<'a> Search<'a> {
    fn extend(&mut self, route: &'a TradeRoute, cash: i64, path: &mut Vec<Step<'a>>) {
        if self.remaining == 0 {
            return;
        }
        self.remaining -= 1;
        if path.iter().any(|s| {
            s.route.commodity == route.commodity
                && (s.route.from.market_id == route.from.market_id
                    || s.route.to.market_id == route.to.market_id)
        }) {
            return;
        }
        let units = self
            .capacity
            .min(route.supply)
            .min(route.demand)
            .min((cash - self.options.reserve) / route.buy_price);
        if units <= 0 {
            return;
        }
        let Some(after) = units
            .checked_mul(route.sell_price - route.buy_price)
            .and_then(|v| cash.checked_add(v))
        else {
            return;
        };
        path.push(Step {
            route,
            units,
            cash: after,
        });
        let returned = path[0].route.from.market_id == route.to.market_id;
        if path.len() == self.options.hops {
            if returned == self.options.closed
                && self.best.last().is_none_or(|step| after > step.cash)
            {
                self.best.clone_from(path);
            }
        } else if !returned {
            let id = route.to.market_id;
            if let Some(next) = self.edges.get(&id) {
                let count = next.len();
                for i in 0..count {
                    if self.remaining == 0 {
                        break;
                    }
                    let edge = self.edges[&id][i];
                    if edge.from.system.eq_ignore_ascii_case(&route.to.system)
                        && edge.from.pos == route.to.pos
                    {
                        self.extend(edge, after, path);
                    }
                }
            }
        }
        path.pop();
    }
}

fn choose<'a>(
    options: &'a Options,
    list: &'a [TradeRoute],
    cash: i64,
    capacity: i64,
    pad: char,
    q: &TradeQuery,
    now: i64,
) -> (Vec<Step<'a>>, bool) {
    let mut search = Search {
        options,
        edges: BTreeMap::new(),
        capacity,
        best: Vec::new(),
        remaining: 30000,
    };
    let mut starts = Vec::new();
    let age = q.max_age_hours.unwrap_or(0.);
    for r in list {
        if r.from.market_id == r.to.market_id
            || r.buy_price <= 0
            || r.sell_price <= r.buy_price
            || !(0.0..=q.max_hop_ly).contains(&r.hop_ly)
            || !usable(&r.from, pad, now, age)
            || !usable(&r.to, pad, now, age)
        {
            continue;
        }
        search.edges.entry(r.from.market_id).or_default().push(r);
        if q.from_market.is_none_or(|id| id == r.from.market_id) {
            starts.push(r);
        }
    }
    let mut path = Vec::new();
    for r in starts {
        if search.remaining == 0 {
            break;
        }
        search.extend(r, cash, &mut path);
    }
    (search.best, search.remaining == 0)
}

fn itinerary(steps: &[Step<'_>], gain: i64) -> PlannedRoute {
    let mut points: Vec<Waypoint> = Vec::new();
    for step in steps {
        let r = step.route;
        for (station, verb) in [(&r.from, "Buy"), (&r.to, "Sell")] {
            let note = format!(
                "{} · {verb} {} t {}",
                station.station, step.units, r.commodity_name
            );
            if let Some(prev) = points
                .last_mut()
                .filter(|p| p.system.eq_ignore_ascii_case(&station.system))
            {
                prev.note.push_str(&format!(" · {note}"));
            } else {
                points.push(Waypoint {
                    system: station.system.clone(),
                    pos: Some(station.pos),
                    star_class: None,
                    jumps: 0,
                    neutron: false,
                    refuel: false,
                    scoopable: None,
                    value: None,
                    note,
                });
            }
        }
    }
    PlannedRoute::new(
        "Linked trade",
        format!("{} trades · {} before costs", steps.len(), credits(gain)),
        String::new(),
        points,
    )
}

pub(super) fn panel(
    ui: &mut Ui,
    options: &mut Options,
    gs: &GameState,
    rows: &[TradeRoute],
    q: &TradeQuery,
) -> Option<PlannedRoute> {
    if rows.is_empty() {
        return None;
    }
    let mut follow = None;
    ui.collapsing("Linked trades · open or loop", |ui| {
        ui.small("Compare connected stations in these results. Each sale must complete before the next purchase. Earnings exclude travel and operating costs.");
        if q.from_market.is_some() {
            ui.label("Select Around you and find routes to include onward sellers.");
            return;
        }
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut options.closed,false,"Open");
            ui.selectable_value(&mut options.closed,true,"Return to first market");
            ui.add(egui::Slider::new(&mut options.hops, 2..=4).text("Trades"));
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("Protect from purchases");
            ui.add(egui::DragValue::new(&mut options.reserve).range(0..=1_000_000_000_000i64).suffix(" Cr"));
        });
        let hold = &gs.inventory.cargo;
        let ship = &gs.fleet.measurements;
        let (Some(cash),Some(pad),Some(cap)) = (gs.trade_capital(),crate::finder::ship_pad(gs),ship.cargo_capacity) else {
            ui.label("Confirm the current ship, capacity and credit balance first."); return;
        };
        if gs.awaiting_loadout || gs.aboard().is_none() || hold.updated.is_zero() || hold.updated < gs.session.start.max(ship.since) {
            ui.label("Waiting for the current ship loadout and cargo manifest."); return;
        }
        let space = (i64::from(cap)-hold.total()).min(q.cargo_capacity);
        if space<=0 || cash<=options.reserve { ui.label("No free cargo space or spendable funds above reserve."); return; }
        ui.label(format!("{space} t available · {} above reserve",credits(cash-options.reserve)));
        let (steps,limited) = choose(options,rows,cash,space,pad,q,Timestamp::now().0);
        if limited { ui.small("Comparison limit reached. Only the combinations checked are ranked."); }
        let Some(last) = steps.last() else {
            ui.label("No matching chain found. Check connected markets, quote ages, pad fit, access, funds and hop distance."); return;
        };
        let gain = last.cash-cash;
        ui.strong(format!("Projected gain before costs · {}", credits(gain)));
        for (i,step) in steps.iter().enumerate() {
            let r = step.route;
            ui.label(format!("{}. {} t {} · {:.1} ly",i+1,step.units,r.commodity_name,r.hop_ly));
            ui.label(format!("{} ({}) → {} ({})",r.from.station,r.from.system,r.to.station,r.to.system));
            ui.label(format!("Spend {} · receive {} · balance {}",credits(step.units*r.buy_price),credits(step.units*r.sell_price),credits(step.cash)));
        }
        ui.small("Market timestamps are snapshots. Verify stock, demand, loaded range and fuel at each stop. Navigation does not confirm trades.");
        if ui.button("Follow linked run").clicked() { follow = Some(itinerary(&steps,gain)); }
    });
    follow
}

#[test]
fn connected_trades_reinvest_without_spending_reserve_or_reusing_a_quote() {
    let station = |id| TradeStation {
        market_id: id,
        station: format!("Port {id}"),
        system: format!("System {id}"),
        system_id64: Some(id),
        pos: [id as f64, 0., 0.],
        distance_from_origin_ly: 0.,
        station_type: None,
        dist_ls: None,
        max_pad: Some('L'),
        is_carrier: false,
        carrier_access: None,
        is_planetary: false,
        market_updated_unix: 100,
    };
    let edge = |a, b| TradeRoute {
        from: station(a),
        to: station(b),
        commodity: "gold".into(),
        commodity_name: "Gold".into(),
        buy_price: 100,
        sell_price: 200,
        profit_per_ton: 100,
        supply: 10,
        demand: 10,
        units: 1,
        total_profit: 100,
        hop_ly: 1.,
    };
    let mut list = vec![edge(1, 2), edge(2, 3), edge(2, 1)];
    let q = TradeQuery {
        from_market: Some(1),
        max_hop_ly: 10.,
        max_age_hours: Some(1.),
        ..Default::default()
    };
    let mut options = Options {
        reserve: 50,
        ..Default::default()
    };
    let (steps, _) = choose(&options, &list, 250, 3, 'L', &q, 101);
    assert_eq!(
        steps.iter().map(|s| (s.units, s.cash)).collect::<Vec<_>>(),
        [(2, 450), (3, 750)]
    );
    assert_eq!(itinerary(&steps, 500).waypoints.len(), 3);
    options.closed = true;
    assert_eq!(
        choose(&options, &list, 250, 3, 'L', &q, 101).0[1]
            .route
            .to
            .market_id,
        1
    );
    list[2].to.max_pad = Some('S');
    assert!(choose(&options, &list, 250, 3, 'L', &q, 101).0.is_empty());
    assert!(choose(&options, &list, 250, 3, 'L', &q, 4000).0.is_empty());
}
