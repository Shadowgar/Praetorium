//! Persist the approved target and priority. Recompute stops from journal evidence.
use super::*;
use nexus_data::{engineering as eng, materials::material, trader};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Journey {
    priority: Priority,
    source: Vec<String>,
    pub(super) quoted_market: Option<u64>,
    pub(super) storage_time: i64,
    pub(super) stock_time: Option<i64>,
    pub(super) home: Option<String>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum Priority {
    Fastest,
    Cost,
    Travel,
}

fn priority(q: &str) -> Priority {
    if q.contains("minimum cost") || q.contains("cheapest") || q.contains("lowest cost") {
        Priority::Cost
    } else if q.contains("minimum travel") || q.contains("shortest") || q.contains("least travel") {
        Priority::Travel
    } else {
        Priority::Fastest
    }
}

fn exchanges(requirements: &[(String, u32)], game: &GameState) -> trader::ShoppingPlan {
    let m = &game.inventory.materials;
    let stock = m
        .raw
        .iter()
        .chain(&m.manufactured)
        .chain(&m.encoded)
        .map(|(k, v)| (k.clone(), *v))
        .collect::<std::collections::HashMap<_, _>>();
    [false, true]
        .into_iter()
        .map(|cross_category| {
            trader::plan_shopping_with(
                requirements,
                &stock,
                &trader::ShoppingOptions {
                    cross_category,
                    ..Default::default()
                },
            )
        })
        .filter(|p| crate::ai_tools::engineering::valid_batch(&stock, &p.trades, requirements))
        .min_by_key(|p| {
            (
                p.unresolved.iter().map(|g| g.qty).sum::<u32>(),
                p.trades.iter().map(|t| t.give_qty).sum::<u32>(),
            )
        })
        .unwrap_or_else(|| trader::plan_shopping(requirements, &std::collections::HashMap::new()))
}

pub(super) fn current_stock(gs: &GameState) -> Option<i64> {
    let st = gs.location.station.as_ref()?;
    let stock = gs.outfitting.as_ref()?;
    (gs.location.docked
        && st.market_id != 0
        && st.market_id == stock.market_id
        && stock.star_system.eq_ignore_ascii_case(&gs.location.system)
        && stock.timestamp >= gs.location.last_arrival
        && stock.timestamp >= gs.cmdr.last_login
        && (0..3600).contains(
            &nexus_journal::Timestamp::now()
                .0
                .saturating_sub(stock.timestamp.0),
        ))
    .then_some(stock.timestamp.0)
}

fn local_price(gs: &GameState, symbol: &str) -> Option<u64> {
    current_stock(gs)?;
    let item = gs.outfitting.as_ref()?.items.iter().find(|i| {
        i.name
            .trim_start_matches('$')
            .trim_end_matches(';')
            .trim_end_matches("_name")
            .eq_ignore_ascii_case(symbol)
            && i.buy_price > 0
    })?;
    u64::try_from(item.buy_price).ok()
}

fn supplies(gs: &GameState, item: &str) -> Option<(u64, u64)> {
    let fleet = &gs.fleet;
    let market = gs
        .location
        .station
        .as_ref()
        .filter(|s| gs.location.docked && s.market_id != 0)?
        .market_id;
    if fleet.stored_modules_updated <= gs.fitting_changed
        || fleet.stored_modules_updated < gs.location.last_arrival
        || fleet.stored_modules_updated < gs.cmdr.last_login
        || fleet.stored_modules_updated > gs.last_event
    {
        return None;
    }
    fleet
        .stored_modules
        .iter()
        .filter(|m| m.name.eq_ignore_ascii_case(item) && !m.hot && !m.in_transit && m.engineering.is_none())
        .filter_map(|m| {
            if m.market_id == Some(market) {
                Some((0, 0))
            } else if m.quoted_at == market {
                Some((m.transfer_cost?, m.transfer_seconds?))
            } else {
                None
            }
        })
        .min()
}

impl Order {
    pub(crate) fn mining_order(gs: &GameState, q: &str, bp: &str, effect: &str) -> Result<Draft, String> {
        let unavailable = "Refresh the current ship, full Loadout and rebuy before planning.";
        let ship = gs.fleet.current().ok_or(unavailable)?;
        let hull = fit::hull(&ship.ship_type).ok_or(unavailable)?;
        let raw: serde_json::Value = serde_json::from_str(ship.loadout_json.as_deref().ok_or(unavailable)?)
            .map_err(|_| unavailable)?;
        if raw["ShipID"].as_u64() != Some(ship.id)
            || ship.rebuy <= 0
            || gs.awaiting_loadout
            || gs.fleet.measurements.pending_craft.is_some()
            || ship.loadout_ts < gs.cmdr.last_login
            || ship.loadout_ts < gs.fitting_changed
            || ship.loadout_ts > gs.last_event
            || raw["Modules"].as_array().is_none_or(|ms| {
                ms.iter()
                    .any(|m| !m["On"].is_boolean() || m["Priority"].as_u64().is_none_or(|n| n > 4))
            })
        {
            return Err(unavailable.into());
        }
        let base = Plan::from_loadout(&raw)
            .filter(|p| p.hull == hull.symbol)
            .ok_or(unavailable)?;
        let mut plan = base.clone();
        let priority = priority(q);
        let mut cost = 0u64;
        let mut changes = vec![];
        for (name, prefix) in [
            ("mining laser", "hpt_mininglaser"),
            ("refinery", "int_refinery"),
            ("prospector", "int_dronecontrol_prospector"),
            ("collector", "int_dronecontrol_collection"),
        ] {
            let matches = |s: &str| {
                s.starts_with(prefix)
                    || name == "mining laser" && s.starts_with("hpt_miningtoolv2_")
                    || (name == "collector" || name == "prospector")
                        && (s.starts_with("int_multidronecontrol_mining")
                            || s.starts_with("int_multidronecontrol_universal"))
            };
            if plan.fitted.iter().any(|m| matches(&m.item) && m.on) {
                continue;
            }
            if plan.fitted.iter().any(|m| matches(&m.item)) {
                return Err(format!(
                    "Enable your {name} and refresh Loadout before buying another."
                ));
            }
            let mut options = vec![];
            for slot in hull.slots.iter().filter(|s| plan.module_in(&s.name).is_none()) {
                for m in hull.fits(slot).into_iter().filter(|m| {
                    matches(&m.symbol) && m.cost > 0. && !nexus_data::outfitting::is_retired(&m.symbol)
                }) {
                    let local = local_price(gs, &m.symbol);
                    let buy = local.unwrap_or(m.cost.ceil() as u64);
                    let old = supplies(gs, &m.symbol).filter(|&(fee, delay)| {
                        local.is_none()
                            || fee == 0 && delay == 0
                            || match priority {
                                Priority::Fastest => delay == 0 && fee <= buy,
                                _ => fee <= buy,
                            }
                    });
                    let (price, delay) = old.unwrap_or((buy, 0));
                    let key = match priority {
                        Priority::Cost => (price, delay),
                        Priority::Fastest => (
                            if old == Some((0, 0)) {
                                0
                            } else if local.is_some() && old.is_none() {
                                1
                            } else if old.is_some() {
                                2
                            } else {
                                3
                            },
                            delay,
                        ),
                        Priority::Travel => (u64::from(old.is_none() && local.is_none()), price),
                    };
                    options.push((
                        (key, slot.only.is_empty(), slot.size, buy),
                        slot,
                        m,
                        price,
                        delay,
                        old.is_some(),
                    ));
                }
            }
            options.sort_by_key(|o| o.0);
            let Some((_, slot, m, price, delay, owned)) = options.into_iter().find(|(_, s, m, ..)| {
                let mut trial = plan.clone();
                trial.set(&s.name, Some(&m.symbol));
                fit::figures(&trial).is_some_and(|f| f.power_deployed <= f.power_generated && f.speed > 0.)
            }) else {
                return Err(format!(
                    "No powered empty slot for a {name}. Review the installed fit in Fleet before replacing equipment."
                ));
            };
            plan.set(&slot.name, Some(&m.symbol));
            cost = cost.saturating_add(price);
            changes.push(format!(
                "{} · {} · {} Cr · {}",
                slot.name,
                m.display_name(),
                price,
                if owned {
                    format!("retrieve or transfer, {} min", delay.div_ceil(60))
                } else if let Some(local) = local_price(gs, &m.symbol) {
                    format!(
                        "docked quote · {} Cr below catalogue. Check reuse first.",
                        (m.cost as u64).saturating_sub(local)
                    )
                } else {
                    "check donor ships and Fleet stock first".into()
                }
            ));
        }
        let part = plan
            .fitted
            .iter_mut()
            .find(|p| p.slot.eq_ignore_ascii_case("PowerDistributor"))
            .ok_or(unavailable)?;
        let mut goal = Goal::new(bp, 5);
        goal.experimental = Some(effect.into());
        if fit::goal_figures(&part.item, &goal).is_empty() {
            return Err("Distributor recipe unavailable for this module.".into());
        }
        let complete = part
            .blueprint
            .as_ref()
            .is_some_and(|(b, g)| *g == 5 && b.eq_ignore_ascii_case(bp))
            && part
                .experimental
                .as_ref()
                .is_some_and(|e| e.eq_ignore_ascii_case(effect))
            && part
                .engineering
                .as_ref()
                .and_then(|e| e["Quality"].as_f64())
                .is_some_and(|v| (0.9999..=1.).contains(&v));
        if !complete {
            part.goal = Some(goal);
        } else if changes.is_empty() {
            return Err(
                "Mining tools and requested distributor modification already fitted. No changes proposed."
                    .into(),
            );
        }
        let before = fit::figures(&base).ok_or(unavailable)?;
        let fig = fit::figures(&plan).ok_or(unavailable)?;
        if fig.cargo < 1.
            || fig.cargo < gs.inventory.cargo.total() as f64
            || fig.power_deployed > fig.power_generated
            || fig.laden_range <= 0.
        {
            return Err(
                "Review cargo capacity, laden range and deployed power in Fleet before fitting.".into(),
            );
        }
        let reserve = (ship.rebuy as u64).max(fig.rebuy().ceil() as u64);
        let summary = format!(
            "{} · laser mining · {priority:?}\n{}\nWeapon recharge {:.1} to {:.1} MJ/s · laden range {:.1} to {:.1} ly · {:.0} t cargo. {:.1}/{:.1} MW deployed.\nEstimate {cost} Cr plus {reserve} Cr reserve. Verify discounts, transfers and stock in Fleet. Existing distributor modifications may be replaced.",
            ship.display_name(),
            if changes.is_empty() {
                "Keep installed mining equipment".into()
            } else {
                format!("{} equipment changes · see sourcing below", changes.len())
            },
            before.wep.recharge,
            fig.wep.recharge,
            before.laden_range,
            fig.laden_range,
            fig.cargo,
            fig.power_deployed,
            fig.power_generated
        );
        let best = Candidate {
            plan,
            fig,
            cost: cost as f64,
            reserve,
            journal_reserve: false,
        };
        let mut draft = Self::build_draft(hull, Some(ship.id), &base, &best, None, false, &summary);
        draft.title = format!("Optimize {} for laser mining", hull.name);
        let order = draft.fitting.as_mut().ok_or(unavailable)?;
        let home = if q.contains("return to origin") || q.contains("return here") {
            Some(gs.location.system.clone())
        } else {
            q.rsplit_once("return to ")
                .map(|(_, s)| s.trim_end_matches(['.', '?']).trim().to_string())
        };
        if home
            .as_ref()
            .is_some_and(|s| s.is_empty() || s.len() > 68 || s.chars().any(char::is_control))
        {
            return Err("Confirm the return system.".into());
        }
        if let Some(system) = &home {
            draft.steps.push(Step {
                text: format!("Return to {system} after fitting"),
                milestone: true,
                done: false,
            });
        }
        order.journey = Some(Journey {
            priority,
            home,
            source: changes,
            quoted_market: gs
                .location
                .station
                .as_ref()
                .filter(|_| gs.location.docked)
                .map(|s| s.market_id),
            storage_time: gs.fleet.stored_modules_updated.0,
            stock_time: current_stock(gs),
        });
        draft
            .validate()
            .map_err(|_| "Review this fit manually in Fleet.".to_string())?;
        Ok(draft)
    }

    fn with_unlock(&self, gs: &GameState, mut need: Vec<(String, u32)>) -> Vec<(String, u32)> {
        let options = self.pending_workshops(gs);
        if !options.iter().any(|(name, _)| {
            gs.cmdr
                .unlocked_engineers()
                .any(|a| a.name.eq_ignore_ascii_case(name))
        }) && let Some(e) = options.first().and_then(|(name, _)| eng::engineer_by_name(name))
        {
            need.extend(
                e.unlock_cost
                    .iter()
                    .filter(|i| material(&i.symbol).is_some())
                    .map(|i| (i.symbol.clone(), i.count)),
            );
        }
        need
    }

    pub(crate) fn shortages(&self, gs: &GameState) -> Vec<(String, u32)> {
        let Some(live) = self.live_plan(gs) else {
            return Vec::new();
        };
        let mat = &gs.inventory.materials;
        if mat.updated.is_zero() || mat.updated < gs.cmdr.last_login || mat.updated > gs.last_event {
            return Vec::new();
        }
        exchanges(&self.with_unlock(gs, self.remaining(Some(&live))), gs).missing
    }

    pub(crate) fn itinerary(&self, gs: &GameState) -> Option<String> {
        let journey = self.journey.as_ref()?;
        let Some(live) = self.live_plan(gs) else {
            return Some("Board the approved ship and refresh Loadout before continuing.".into());
        };
        if let Some((_, name, grade)) = &gs.fleet.measurements.pending_craft {
            return Some(format!(
                "Craft recorded · {name} G{grade}. Refresh Loadout before continuing."
            ));
        }
        let mut steps = Vec::new();
        if self.since == 0 && !journey.source.is_empty() {
            steps.push(journey.source.join("\n"));
        }
        let purchases = gs
            .fitting_expenses
            .iter()
            .filter(|(ts, id, _)| self.since > 0 && ts.0 > self.since && *id == self.ship);
        let costs = purchases
            .clone()
            .try_fold(0u64, |sum, (_, _, cost)| sum.checked_add((*cost)?));
        let observed = if purchases.count() == 0 {
            String::new()
        } else {
            costs.map_or_else(
                || "Recorded equipment spending incomplete.".into(),
                |c| format!("Ship equipment spending since approval · {c} Cr including other changes."),
            )
        };
        let missing = self
            .parts
            .iter()
            .filter(|p| !live.module_in(&p.slot).is_some_and(|m| m.item == p.item))
            .map(|p| format!("{} in {}", module_name(&p.item), p.slot))
            .collect::<Vec<_>>();
        if !missing.is_empty() {
            steps.push(format!("Retrieve, transfer or source in Fleet, then install {}. Verify stock, pad and access before travel.",missing.join(", ")))
        }
        let requirements = self.remaining(Some(&live));
        if !requirements.is_empty() {
            let part = live.module_in("PowerDistributor");
            let current = part
                .and_then(|p| p.blueprint.as_ref())
                .filter(|(b, _)| b.eq_ignore_ascii_case("PowerDistributor_HighFrequency"));
            let grade = current.map_or(1, |(_, g)| {
                g.saturating_add(u8::from(
                    part.and_then(|p| p.engineering.as_ref())
                        .and_then(|e| e["Quality"].as_f64())
                        .is_some_and(|v| (0.9999..=1.).contains(&v)),
                ))
            });
            let effect = part
                .and_then(|p| p.experimental.as_ref())
                .is_some_and(|e| e.eq_ignore_ascii_case("special_powerdistributor_fast"));
            let grades = if grade <= 5 {
                format!("Charge Enhanced G{grade} through G5")
            } else {
                "Charge Enhanced G5 verified".into()
            };
            let effect = if effect {
                "Super Conduits fitted"
            } else {
                "Super Conduits requires a workshop"
            };
            let target = format!("{grades} · {effect}");
            let options = self.pending_workshops(gs);
            let engineers = options
                .iter()
                .filter_map(|(n, _)| eng::engineer_by_name(n))
                .collect::<Vec<_>>();
            let ready = |e: &eng::Engineer| {
                gs.cmdr
                    .unlocked_engineers()
                    .any(|a| a.name.eq_ignore_ascii_case(&e.name) && a.rank == Some(5))
            };
            let workshop = engineers.iter().copied().find(|e| ready(e));
            if workshop.is_none() {
                if let Some(e) = engineers.first() {
                    let access = gs.cmdr.engineers.get(&e.id);
                    steps.push(format!("Verify {} access at {} in {} · {} · rank {}. {} {} {} {}. Reserve unlock supplies before trading.",e.name,e.base,e.system,access.map_or("unknown",|a|a.progress.as_str()),access.and_then(|a|a.rank).map_or("unknown".into(),|v|v.to_string()),e.discovery,e.meeting,e.unlock,e.reputation));
                } else {
                    steps.push("No matching workshop verified. Check Engineering before travel.".into())
                }
            }
            let need = self.with_unlock(gs, requirements.clone());
            if workshop.is_none()
                && let Some(e) = engineers.first()
                && !gs
                    .cmdr
                    .unlocked_engineers()
                    .any(|a| a.name.eq_ignore_ascii_case(&e.name))
            {
                for i in &e.unlock_cost {
                    if material(&i.symbol).is_none() {
                        steps.push(format!(
                            "Check unlock delivery · {} × {} and available cargo space",
                            i.symbol, i.count
                        ))
                    }
                }
            }
            let mat = &gs.inventory.materials;
            if mat.updated.is_zero() || mat.updated < gs.cmdr.last_login || mat.updated > gs.last_event {
                steps.push("Refresh Materials before planning exchanges.".into());
            } else {
                let batch = exchanges(&need, gs);
                if !batch.missing.is_empty() {
                    steps.push(format!(
                        "Short before trades · {}. Direct gathering preserves stock.",
                        batch
                            .missing
                            .iter()
                            .map(|(s, n)| format!("{} × {n}", material_name(s)))
                            .collect::<Vec<_>>()
                            .join(", ")
                    ));
                }
                for t in batch.trades {
                    steps.push(format!(
                        "{} trader · give {} × {} for {} × {}",
                        t.trader.label(),
                        material_name(&t.give),
                        t.give_qty,
                        material_name(&t.receive),
                        t.receive_qty
                    ));
                }
                for gap in batch.unresolved {
                    let source = material(&gap.symbol).map_or("reward", |m| match m.kind.label() {
                        "Raw" => "surface deposits",
                        "Manufactured" => "salvage",
                        _ => "scans",
                    });
                    steps.push(format!("Gather {} × {} after swaps · {source} or missions. Check Engineering → Where to get it.",material_name(&gap.symbol),gap.qty));
                }
            }
            if let Some(e) = workshop {
                let dist = gs.location.star_pos.map_or("distance unknown".into(), |p| {
                    format!("{:.1} ly direct", e.distance_to(p))
                });
                let grade = live
                    .module_in("PowerDistributor")
                    .and_then(|p| p.blueprint.as_ref())
                    .map_or("unmodified".into(), |(b, g)| {
                        format!(
                            "{} G{g}",
                            eng::blueprint_name(part.map_or("", |p| p.item.as_str()), b)
                        )
                    });
                steps.push(format!("{} · {} in {} · {dist} from here. Distributor {grade} → Charge Enhanced G5. Remote grades only with confirmed pin and access. {effect}. Check permit and landing access.",e.name,e.base,e.system));
                if let Some(alt) = engineers.iter().find(|a| a.id != e.id && ready(a)) {
                    steps.push(format!(
                        "Alternative workshop only · {} in {}",
                        alt.name, alt.system
                    ))
                }
            }
            steps.push(format!(
                "{target}. Allow {} rolls per unfinished grade. Recheck after each craft.",
                fit::ROLLS_PER_GRADE
            ));
        }
        if !self
            .parts
            .iter()
            .all(|p| live.module_in(&p.slot).is_some_and(|m| m.item == p.item))
            || !requirements.is_empty()
            || journey.home.is_none()
        {
            steps.push("Verify final Loadout, effect, credits and rebuy in Objectives.".into());
        }
        if let Some(home) = &journey.home {
            steps.push(format!("Return to {home} using verified final Loadout."))
        }
        let travel = fit::figures(&live).map_or("Check active range".into(), |f| {
            format!(
                "Current full-load range {:.1} ly · tank {:.1} t",
                f.laden_range, f.fuel
            )
        });
        Some(format!(
            "{}\n{observed} {travel}. Verify fuel and jumps in Navigation before departure.",
            steps
                .iter()
                .enumerate()
                .map(|(i, s)| format!("{}. {s}", i + 1))
                .collect::<Vec<_>>()
                .join("\n")
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn integrated_mining_trades_preserve_other_recipes() {
        let mut gs = GameState::default();
        let m = &mut gs.inventory.materials;
        m.manufactured.insert("chemicalstorageunits".into(), 230);
        m.manufactured.insert("chemicalmanipulators".into(), 60);
        m.raw.insert("yttrium".into(), 80);
        m.encoded.insert("dataminedwake".into(), 80);
        let need = vec![
            ("chemicalprocessors".into(), 4),
            ("chemicaldistillery".into(), 2),
            ("chemicalstorageunits".into(), 195),
            ("phosphorus".into(), 2),
            ("disruptedwakeechoes".into(), 2),
        ];
        let p = exchanges(&need, &gs);
        assert!(p.given("chemicalstorageunits") <= 35);
        assert!(
            p.received("chemicalprocessors") >= 4 && p.received("chemicaldistillery") >= 2,
            "{p:?}"
        );
        assert!(
            p.received("phosphorus") >= 2 && p.received("disruptedwakeechoes") >= 2,
            "{p:?}"
        );
        gs.inventory
            .materials
            .manufactured
            .insert("chemicalprocessors".into(), 4);
        assert_eq!(exchanges(&need, &gs).received("chemicalprocessors"), 0);
    }
}

#[derive(Clone)]
pub(crate) struct Stop {
    pub system: String,
    pub name: String,
    pub action: String,
    pub pos: [f64; 3],
    pub approach: Option<f64>,
    pub market: u64,
}

pub(crate) fn trader_stops(db: &nexus_galaxy::GalaxyDb, origin: [f64; 3], pad: char) -> Vec<Stop> {
    use nexus_galaxy::{MaterialTrader, ReadBudget, StationQuery};
    let now = nexus_journal::Timestamp::now().0;
    ReadBudget::new(
        5000,
        Default::default(),
        std::time::Instant::now() + std::time::Duration::from_secs(3),
    )
    .run(|| {
        let mut stops = Vec::new();
        for (name, kind) in [
            ("Raw", MaterialTrader::Raw),
            ("Encoded", MaterialTrader::Encoded),
            ("Manufactured", MaterialTrader::Manufactured),
        ] {
            let query = StationQuery {
                origin,
                min_pad: Some(pad),
                material_trader: Some(kind),
                max_distance_ly: Some(100.),
                include_carriers: false,
                limit: 8,
                ..Default::default()
            };
            for h in db
                .stations_near(&query)
                .unwrap_or_default()
                .into_iter()
                .filter(|h| {
                    let s = &h.station;
                    !s.is_carrier
                        && s.market_id != 0
                        && !s.is_odyssey_settlement
                        && s.pos.is_some()
                        && (0..30 * 86400).contains(&now.saturating_sub(s.updated_unix))
                        && crate::ai_tools::engineering::pad_fits(Some(pad), s.max_pad) == Some(true)
                })
                .take(2)
            {
                let s = h.station;
                stops.push(Stop {
                    system: s.system,
                    name: s.name,
                    pos: s.pos.unwrap(),
                    action: name.into(),
                    market: s.market_id,
                    approach: s.dist_ls,
                });
            }
        }
        stops
    })
}
fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    a.into_iter()
        .zip(b)
        .map(|(x, y)| (x - y).powi(2))
        .sum::<f64>()
        .sqrt()
}

fn rank(origin: [f64; 3], stops: &[Stop], jump: f64, priority: Priority) -> f64 {
    let mut from = origin;
    let mut score = 0.;
    for s in stops {
        let d = distance(from, s.pos);
        score += if priority == Priority::Fastest && jump > 0. {
            (d / jump).ceil() + s.approach.unwrap_or(10000.).max(0.).sqrt() / 100.
        } else {
            d
        };
        from = s.pos;
    }
    score
}

fn permutations(families: &[String], choices: &[Stop]) -> Vec<Vec<Stop>> {
    if families.is_empty() {
        return vec![vec![]];
    }
    let mut routes = vec![];
    for family in families {
        let rest = families
            .iter()
            .filter(|s| *s != family)
            .cloned()
            .collect::<Vec<_>>();
        for candidate in choices.iter().filter(|s| s.action == *family) {
            for mut path in permutations(&rest, choices) {
                path.insert(0, candidate.clone());
                routes.push(path);
            }
        }
    }
    routes
}

impl Order {
    pub(crate) fn destinations(
        &self,
        gs: &GameState,
        traders: &[Stop],
        seller: Option<(&crate::shopping::Outcome, &crate::shopping::Search)>,
    ) -> Option<(String, Vec<Stop>)> {
        let j = self.journey.as_ref()?;
        let origin = gs.location.star_pos?;
        let live = self.live_plan(gs)?;
        let mut range = fit::figures(&live)?.laden_range;
        let cargo = gs.inventory.cargo.total();
        if cargo < 0 || cargo > i64::from(u32::MAX) {
            return None;
        }
        let mut notices = vec![];
        let mut initial = vec![];
        let mut start = origin;
        if let Some((out, q)) = seller {
            let all = (0..q.wanted.len()).collect::<Vec<_>>();
            let now = nexus_journal::Timestamp::now().0;
            let valid = |o: &&crate::shopping::Offer| {
                o.pos.is_some()
                    && o.state.is_none()
                    && !o.carrier
                    && o.updated
                        .is_some_and(|t| (0..7 * 86400).contains(&now.saturating_sub(t)))
            };
            let best = out.one_stop.iter().filter(valid).min_by_key(|o| {
                let (cost, unknown) = o.cost(&all, &q.wanted);
                match j.priority {
                    Priority::Cost => (unknown as u64, cost),
                    Priority::Travel => (0, (distance(origin, o.pos.unwrap()) * 100.) as u64),
                    Priority::Fastest => (
                        0,
                        ((distance(origin, o.pos.unwrap()) / range.max(1.)).ceil() * 100.
                            + o.arrival_ls.unwrap_or(10000.).sqrt()) as u64,
                    ),
                }
            });
            let mut wanted = all;
            let mut catalogue = 0u64;
            let mut total = 0u64;
            let mut unknown = 0;
            for offer in best
                .or(out.first.as_ref())
                .into_iter()
                .chain(out.second.as_ref())
                .filter(valid)
            {
                let items = wanted
                    .iter()
                    .copied()
                    .filter(|i| offer.sells(*i))
                    .collect::<Vec<_>>();
                if items.is_empty() {
                    continue;
                }
                let (price, gaps) = offer.cost(&items, &q.wanted);
                for &i in &items {
                    let w = &q.wanted[i];
                    if let Some(m) = fit::module(&w.symbol) {
                        catalogue = catalogue.saturating_add((m.cost as u64).saturating_mul(w.count.into()));
                    }
                }
                total = total.saturating_add(price);
                unknown += gaps;
                wanted.retain(|i| !items.contains(i));
                start = offer.pos.unwrap();
                initial.push(Stop {
                    system: offer.system.clone(),
                    name: offer.station.clone(),
                    pos: start,
                    action: format!(
                        "Buy {} · {price} Cr priced",
                        items
                            .iter()
                            .map(|i| format!("{} × {}", q.wanted[*i].name, q.wanted[*i].count))
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                    market: offer.market_id,
                    approach: offer.arrival_ls,
                });
            }
            if unknown == 0 && wanted.is_empty() && catalogue > total {
                notices.push(format!(
                    "Quoted saving {} Cr against catalogue. Verify eligibility before purchase.",
                    catalogue - total
                ));
            }
            notices.push(format!("Quoted purchases {total} Cr + {} Cr reserve · {} unpriced or unavailable. Check discounts at purchase.",self.reserve,unknown+wanted.len()));
        }

        // Subsequent legs can use acquired tools, never planned engineering.
        if let Ok((_, _, text)) = self.workshop_profile(gs, cargo as u32) {
            notices.push(text);
        } else {
            notices.push("Check hold, drive and power before travelling to traders.".into());
            return Some((notices.join("\n"), initial));
        }
        let mut fitted = live.clone();
        for part in &self.parts {
            if fitted.module_in(&part.slot).is_none_or(|m| m.item != part.item) {
                fitted.set(&part.slot, Some(&part.item));
            }
        }
        if let Some(f) = fit::figures_with(
            &fitted,
            &fit::Setup {
                cargo: cargo as f64,
                ..Default::default()
            },
        ) {
            range = f.range_carrying;
        }
        let need = self.with_unlock(gs, self.remaining(Some(&live)));
        let mut families = vec![];
        let mat = &gs.inventory.materials;
        if !need.is_empty()
            && !mat.updated.is_zero()
            && mat.updated >= gs.cmdr.last_login
            && mat.updated <= gs.last_event
        {
            for t in exchanges(&need, gs).trades {
                let family = t.trader.label().to_string();
                if !families.contains(&family) {
                    families.push(family)
                }
            }
        }
        families.retain(|name| {
            if traders.iter().any(|t| t.action == *name) {
                return true;
            }
            notices.push(format!(
                "No recent {name} trader with verified pad. Gather directly or refresh local data."
            ));
            false
        });
        let mut paths = permutations(&families, traders);
        if !need.is_empty() && !exchanges(&need, gs).unresolved.is_empty() {
            notices.push("Gather remaining shortages before workshop travel. Open Active mining refit in Engineering for source searches.".into());
        }
        let mut workshops = vec![];
        for (name, _) in self.pending_workshops(gs) {
            if let Some(e) = eng::engineer_by_name(&name)
                && gs
                    .cmdr
                    .unlocked_engineers()
                    .any(|a| a.name.eq_ignore_ascii_case(&name) && a.rank == Some(5))
            {
                workshops.push(Stop {
                    system: e.system.clone(),
                    name: e.base.clone(),
                    pos: e.pos,
                    action: format!(
                        "Finish engineering with {name} after gathering deficits. Verify permit and pad."
                    ),
                    market: e.market_id,
                    approach: None,
                });
            }
        }
        if !workshops.is_empty() {
            paths = paths
                .into_iter()
                .flat_map(|path| {
                    workshops.iter().map(move |w| {
                        let mut p = path.clone();
                        p.push(w.clone());
                        p
                    })
                })
                .collect();
        } else if !need.is_empty() {
            notices.push("Confirm engineer access and rank before planning a workshop leg.".into())
        }
        paths.sort_by(|a, b| rank(start, a, range, j.priority).total_cmp(&rank(start, b, range, j.priority)));
        if let Some(second) = paths.get(1) {
            notices.push(format!(
                "Alternative after fitting · {}",
                second
                    .iter()
                    .map(|s| s.name.as_str())
                    .collect::<Vec<_>>()
                    .join(" → ")
            ));
        }
        for mut s in paths.into_iter().next().unwrap_or_default() {
            if !s.action.starts_with("Finish") {
                s.action.push_str(" trader · verify inferred family")
            }
            if let Some(old) = initial.iter_mut().find(|o| o.market != 0 && o.market == s.market) {
                old.action.push_str(&format!(" + {}", s.action));
            } else {
                initial.push(s);
            }
        }
        if let Some(home) = &j.home {
            notices.push(format!("Return to {home} after final verification."))
        }
        notices.push(format!("{:?} estimate · direct distances. Fastest uses estimated jump count and approach as proxies. Verify fuel, access and stock in game.",j.priority));
        Some((notices.join("\n"), initial))
    }
}

#[test]
fn integrated_mining_transfer_quote_and_route_order() {
    use nexus_journal::Timestamp;
    let mut gs = GameState::default();
    gs.location.docked = true;
    gs.location.station = Some(Default::default());
    gs.location.station.as_mut().unwrap().market_id = 55;
    gs.last_event = Timestamp(10);
    let items=serde_json::from_str(r#"{"MarketID":55,"Items":[{"Name":"$int_refinery_size2_class1_name;","MarketID":66,"TransferCost":231,"TransferTime":345,"StarSystem":"Other"}]}"#).unwrap();
    gs.fleet.on_stored_modules(&items, Timestamp(10));
    assert_eq!(supplies(&gs, "int_refinery_size2_class1"), Some((231, 345)));
    gs.location.station.as_mut().unwrap().market_id = 99;
    assert_eq!(supplies(&gs, "int_refinery_size2_class1"), None);
    gs.location.station.as_mut().unwrap().market_id = 66;
    assert_eq!(supplies(&gs, "int_refinery_size2_class1"), Some((0, 0)));
    gs.fleet.stored_modules[0].in_transit = true;
    assert_eq!(supplies(&gs, "int_refinery_size2_class1"), None);
    let stop = |n: &str, x: f64, ls: f64| Stop {
        system: n.into(),
        name: n.into(),
        action: n.into(),
        pos: [x, 0., 0.],
        approach: Some(ls),
        market: 1,
    };
    let candidates = [
        stop("Raw", 10., 100000.),
        stop("Raw", 11., 10.),
        stop("Encoded", 13., 100.),
    ];
    let routes = permutations(&["Raw".into(), "Encoded".into()], &candidates);
    assert_eq!(routes.len(), 4);
    let best = |p| {
        routes
            .iter()
            .min_by(|a, b| rank([0.; 3], a, 20., p).total_cmp(&rank([0.; 3], b, 20., p)))
            .unwrap()[0]
            .pos[0]
    };
    assert_eq!(best(Priority::Travel), 10.);
    assert_eq!(best(Priority::Fastest), 11.);
}
