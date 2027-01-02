//! Rank complete candidates. A visit to an engineer depends on all acquisitions
//! and ingredient stops. The optional home leg is always last.
use super::*;
use crate::shopping::{Outcome, Search};

#[derive(Clone, Default)]
struct Purchases {
    stops: Vec<Stop>,
    price: u64,
    gaps: usize,
    discount: u64,
}

fn sellers(seller: Option<(&Outcome, &Search)>) -> Vec<Purchases> {
    let Some((out, q)) = seller else {
        return vec![Purchases::default()];
    };
    let now = nexus_journal::Timestamp::now().0;
    let mut results = vec![];
    let mut bundles = out.one_stop.iter().map(|o| vec![o]).collect::<Vec<_>>();
    if out.first.is_some() {
        bundles.push(
            out.first
                .iter()
                .chain(&out.second)
                .chain(out.elsewhere.iter().filter_map(|(_, o)| o.as_ref()))
                .collect(),
        );
    }
    for bundle in bundles {
        let mut p = Purchases::default();
        let mut wanted = (0..q.wanted.len()).collect::<Vec<_>>();
        for o in bundle {
            let Some(pos) = o.pos else { continue };
            if o.market_id == 0
                || o.state.is_some()
                || o.carrier
                || !o
                    .updated
                    .is_some_and(|t| (0..7 * 86400).contains(&now.saturating_sub(t)))
            {
                continue;
            }
            let items = wanted.iter().copied().filter(|i| o.sells(*i)).collect::<Vec<_>>();
            if items.is_empty() {
                continue;
            }
            wanted.retain(|i| !items.contains(i));
            let (price, gaps) = o.cost(&items, &q.wanted);
            p.price = p.price.saturating_add(price);
            p.gaps += gaps;
            if gaps == 0 {
                let base = items
                    .iter()
                    .filter_map(|i| {
                        let w = &q.wanted[*i];
                        Some((fit::module(&w.symbol)?.cost as u64).saturating_mul(w.count.into()))
                    })
                    .fold(0u64, u64::saturating_add);
                p.discount = p.discount.saturating_add(base.saturating_sub(price));
            }
            p.stops.push(Stop {
                market: o.market_id,
                pos,
                system: o.system.clone(),
                name: o.station.clone(),
                approach: o.arrival_ls,
                action: format!(
                    "Buy {} · {price} Cr priced",
                    items
                        .iter()
                        .map(|i| format!("{} × {}", q.wanted[*i].name, q.wanted[*i].count))
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            });
        }
        p.gaps += wanted.len();
        results.push(p)
    }
    if results.is_empty() {
        results.push(Purchases {
            gaps: q.wanted.len(),
            ..Default::default()
        });
    }
    results
}

#[derive(Clone)]
struct Path {
    stops: Vec<Stop>,
    cost: u64,
    gaps: usize,
    discount: u64,
    ly: f64,
    minutes: u64,
    fuel_stops: u64,
}
struct Travel {
    origin: [f64; 3],
    before: f64,
    fitted: f64,
    final_range: f64,
    tank_jumps: u64,
    delay: u64,
    priority: Priority,
}

impl Travel {
    fn score(&self, p: &mut Path) {
        let mut from = self.origin;
        let mut buys = p.stops.iter().filter(|s| s.action.starts_with("Buy ")).count();
        let mut jumps = 0u64;
        let mut minutes = self.delay;
        let mut ly = 0.;
        let mut finished = false;
        for s in &p.stops {
            let d = distance(from, s.pos);
            let range = if finished {
                self.final_range
            } else if buys == 0 {
                self.fitted
            } else {
                self.before
            };
            let n = (d / range.max(0.01)).ceil() as u64;
            jumps = jumps.saturating_add(n);
            minutes = minutes
                .saturating_add(n)
                .saturating_add(3)
                .saturating_add((s.approach.unwrap_or(10000.).max(0.).sqrt() / 60.).ceil() as u64);
            ly += d;
            from = s.pos;
            if s.action.starts_with("Buy ") {
                buys = buys.saturating_sub(1)
            }
            if s.action.starts_with("Finish ") {
                finished = true
            }
        }
        p.ly = ly;
        p.fuel_stops = jumps.saturating_sub(1) / self.tank_jumps.max(1);
        p.minutes = minutes.saturating_add(p.fuel_stops.saturating_mul(2));
    }
    fn key(&self, p: &Path) -> (usize, u64, u64, u64) {
        let d = (p.ly * 100.) as u64;
        let (a, b, c) = match self.priority {
            Priority::Cost => (p.cost, d, p.minutes),
            Priority::Travel => (d, p.minutes, p.cost),
            Priority::Fastest => (p.minutes, d, p.cost),
        };
        (p.gaps, a, b, c)
    }

    fn search(
        &self,
        shops: Vec<Purchases>,
        groups: Vec<Vec<Stop>>,
        workshops: Vec<Stop>,
        home: Option<Stop>,
    ) -> Vec<Path> {
        let mut winners = vec![];
        for shop in shops {
            for workshop in workshops
                .iter()
                .map(Some)
                .chain(workshops.is_empty().then_some(None))
            {
                let mut ends = vec![];
                if let Some(w) = workshop {
                    ends.push(w.clone())
                }
                if let Some(s) = &home {
                    ends.push(s.clone())
                }
                let fixed = ends.len();
                let mut paths = vec![Path {
                    stops: ends,
                    cost: shop.price,
                    gaps: shop.gaps,
                    discount: shop.discount,
                    minutes: 0,
                    ly: 0.,
                    fuel_stops: 0,
                }];
                self.score(&mut paths[0]);
                for options in shop
                    .stops
                    .iter()
                    .map(std::slice::from_ref)
                    .chain(groups.iter().map(Vec::as_slice))
                {
                    let mut next = vec![];
                    for p in &paths {
                        let end = p.stops.len() - fixed;
                        for s in options {
                            let same = p.stops[..end]
                                .iter()
                                .position(|o| o.market != 0 && o.market == s.market);
                            for i in 0..=end {
                                if same.is_some_and(|idx| idx != i) {
                                    continue;
                                }
                                let mut candidate = p.clone();
                                if same.is_some() {
                                    candidate.stops[i].action.push_str(&format!(" + {}", s.action))
                                } else {
                                    candidate.stops.insert(i, s.clone())
                                }
                                self.score(&mut candidate);
                                next.push(candidate);
                            }
                        }
                    }
                    next.sort_by_key(|p| self.key(p));
                    next.truncate(32);
                    paths = next;
                }
                winners.extend(paths.into_iter().take(2));
            }
        }
        winners.sort_by_key(|p| self.key(p));
        winners
    }
}

impl Order {
    pub(crate) fn destinations(
        &self,
        gs: &GameState,
        traders: &[Stop],
        seller: Option<(&Outcome, &Search)>,
    ) -> Option<(String, Vec<Stop>)> {
        let j = self.journey.as_ref()?;
        let origin = gs.location.star_pos?;
        let live = self.live_plan(gs)?;
        let mut notices = vec![];
        if gs.location.hyperspace || !gs.journal_arrival_in_session {
            return None;
        }
        let cargo = u32::try_from(gs.inventory.cargo.total()).ok()?;
        let setup = fit::Setup {
            cargo: cargo.into(),
            ..Default::default()
        };
        let before = fit::figures_with(&live, &setup)?;
        let mut fitted = live.clone();
        let mut wait = 0;
        let mut missing = false;
        for part in &self.parts {
            if live.module_in(&part.slot).is_none_or(|m| m.item != part.item) {
                missing = true;
                fitted.set(&part.slot, Some(&part.item));
                if let Some(t) = gs.fleet.pending_transfer(&part.item) {
                    if let Some(ts) = t.expected {
                        wait = wait.max(ts.0.saturating_sub(nexus_journal::Timestamp::now().0).max(0) as u64);
                    }
                    notices.push(format!(
                        "Verify transfer arrival at market {} before departure.",
                        t.destination
                    ))
                } else if let Some((_, seconds)) = supplies(gs, &part.item) {
                    wait = wait.max(seconds);
                }
            }
        }
        if missing && seller.is_none() {
            notices.push("Check storage first. Use Find stations to include remaining purchases.".into())
        }
        let acquired = fit::figures_with(&fitted, &setup)?;
        for part in self.parts.iter().filter(|p| p.full_roll) {
            let (bp, g) = part.blueprint.as_ref()?;
            let mut goal = Goal::new(bp, *g);
            goal.experimental = part.effect.clone();
            fitted.fitted.iter_mut().find(|m| m.slot == part.slot)?.goal = Some(goal);
        }
        let final_fit = fit::figures_with(&fitted, &setup)?;
        if [&before, &acquired, &final_fit].iter().any(|f| {
            !f.jump_available
                || f.range_carrying <= 0.
                || f.cargo < setup.cargo
                || f.power_retracted > f.power_generated
                || !f.unknown.is_empty()
        }) {
            return Some((
                "Check cargo, equipment, power and jump range before routing.".into(),
                vec![],
            ));
        }
        let travel = Travel {
            origin,
            before: before.range_carrying,
            fitted: acquired.range_carrying,
            final_range: final_fit.range_carrying,
            tank_jumps: [&before, &acquired, &final_fit]
                .iter()
                .map(|f| (f.fuel / f.max_fuel_per_jump.max(0.01)) as u64)
                .min()
                .unwrap_or(1),
            priority: j.priority,
            delay: wait.div_ceil(60),
        };
        let mut groups = vec![];
        let mut workshops = vec![];
        let need = self.with_unlock(gs, self.remaining(Some(&live)));
        if !need.is_empty() {
            let mat = &gs.inventory.materials;
            if mat.updated.is_zero() || mat.updated < gs.cmdr.last_login || mat.updated > gs.last_event {
                return Some((
                    "Refresh Materials before sequencing trader and workshop visits.".into(),
                    vec![],
                ));
            }
            let batch = exchanges(&need, gs);
            let mut families = std::collections::BTreeMap::<String, Vec<String>>::new();
            for t in batch.trades {
                families
                    .entry(t.trader.label().into())
                    .or_default()
                    .push(t.receive);
            }
            let mut gather = batch.unresolved.into_iter().map(|g| g.symbol).collect::<Vec<_>>();
            for (family, receive) in families {
                let mut options = traders
                    .iter()
                    .filter(|t| t.action == family)
                    .take(2)
                    .cloned()
                    .collect::<Vec<_>>();
                if options.is_empty() {
                    notices.push(format!(
                        "No recent {family} trader. Check direct gathering before departure."
                    ));
                    gather.extend(receive);
                } else {
                    for stop in &mut options {
                        stop.action
                            .push_str(" trader · verify inferred family before exchange");
                    }
                    groups.push(options)
                }
            }
            gather.sort();
            gather.dedup();
            for item in gather {
                if let Some(stop) = evidence::gathering(gs, &item) {
                    groups.push(vec![stop])
                } else {
                    notices.push(format!(
                        "Find {} before workshop travel · {}",
                        material_name(&item),
                        evidence::method(gs, &item)
                    ))
                }
            }
            for (name, _) in self.pending_workshops(gs) {
                if let Some(e) = eng::engineer_by_name(&name)
                    && gs
                        .cmdr
                        .unlocked_engineers()
                        .any(|a| a.name.eq_ignore_ascii_case(&name) && a.rank == Some(5))
                {
                    workshops.push(Stop{system:e.system.clone(),name:e.base.clone(),pos:e.pos,market:e.market_id,approach:None,
                        action:format!("Finish engineering with {name} after fitting and gathering. Check permit and pad.")});
                }
            }
            if self.remote_only(gs) {
                notices.push("Use an eligible remote workshop after acquiring materials and equipment. Refresh Loadout before returning.".into())
            } else if workshops.is_empty() {
                notices
                    .push("Unlock and rank up a compatible engineer before routing the workshop leg.".into())
            }
        }
        let home = j.home.as_ref().and_then(|name| {
            let pos = j.home_pos.map(|p| p.map(f64::from_bits)).or_else(|| {
                gs.exploration
                    .systems
                    .values()
                    .find(|s| s.name.eq_ignore_ascii_case(name))?
                    .star_pos
            })?;
            Some(Stop {
                system: name.clone(),
                name: name.clone(),
                pos,
                market: 0,
                approach: Some(0.),
                action: "Return after final Loadout verification".into(),
            })
        });
        if j.home.is_some() && home.is_none() {
            notices.push("Return coordinates unknown. Verify the final leg separately.".into())
        }
        let mut shops = sellers(seller);
        let budget = self.ceiling.unwrap_or(u64::MAX).min(
            gs.trade_capital()
                .and_then(|v| u64::try_from(v).ok())
                .unwrap_or(u64::MAX),
        );
        shops.retain(|p| p.price.saturating_add(self.reserve) <= budget);
        if shops.is_empty() {
            return Some(("Quoted purchases exceed available credits or the approved ceiling including rebuy. Review a replacement before spending.".into(),Vec::new()));
        }
        let candidates = travel.search(shops, groups, workshops, home);
        let best = candidates.first()?;
        notices.insert(0,format!("{:?} · {:.1} ly direct · about {} min travel and transfer, {} estimated refuels. Quoted purchases {} Cr + {} Cr reserve · {} unpriced · {} Cr below catalogue.",j.priority,best.ly,best.minutes,best.fuel_stops,best.cost,self.reserve,best.gaps,best.discount));
        notices.push(format!("{} t cargo · {:.1} ly now, {:.1} ly fitted, {:.1} ly after engineering. Assumes full tank, 1 min per jump, 3 min per stop plus approach and 2 min per refuel. Excludes gathering, unlocks and crafting. Verify jumps and fuel in Navigation.",cargo,travel.before,travel.fitted,travel.final_range));
        if let Some(other) = candidates.get(1) {
            notices.push(format!(
                "Alternative · {} · {:.1} ly · {} min · {} Cr priced",
                other
                    .stops
                    .iter()
                    .map(|s| s.name.as_str())
                    .collect::<Vec<_>>()
                    .join(" → "),
                other.ly,
                other.minutes,
                other.cost
            ))
        }
        Some((notices.join("\n"), best.stops.clone()))
    }
}

#[test]
fn acquisition_chain_ranks_complete_trips() {
    let stop = |n: &str, x: f64| Stop {
        system: n.into(),
        name: n.into(),
        pos: [x, 0., 0.],
        market: 0,
        approach: Some(0.),
        action: n.into(),
    };
    let mut travel = Travel {
        origin: [0.; 3],
        before: 5.,
        fitted: 10.,
        final_range: 20.,
        tank_jumps: 2,
        delay: 10,
        priority: Priority::Travel,
    };
    let stores = vec![
        Purchases {
            price: 1,
            stops: vec![stop("Buy near", -2.)],
            ..Default::default()
        },
        Purchases {
            price: 9,
            stops: vec![stop("Buy along route", 5.)],
            ..Default::default()
        },
    ];
    let search = |travel: &Travel| {
        travel.search(
            stores.clone(),
            vec![vec![stop("Trader", 9.)]],
            vec![stop("Finish modification", 20.)],
            Some(stop("Home", 0.)),
        )
    };
    let paths = search(&travel);
    let winner = &paths[0];
    assert_eq!(winner.cost, 9);
    assert_eq!(winner.stops[2].name, "Finish modification");
    assert_eq!(winner.stops[3].name, "Home");
    assert_eq!(winner.ly, 40.);
    assert_eq!(winner.minutes, 10 + 12 + 5 + 4);
    travel.priority = Priority::Cost;
    assert_eq!(search(&travel)[0].cost, 1);
    travel.priority = Priority::Fastest;
    let mut slow = stop("Raw near", 10.);
    slow.approach = Some(100000.);
    let routes = travel.search(
        vec![Purchases::default()],
        vec![vec![slow, stop("Raw fast", 11.)], vec![stop("Encoded", 13.)]],
        vec![],
        None,
    );
    assert_eq!(routes[0].stops[0].name, "Raw fast");
}
