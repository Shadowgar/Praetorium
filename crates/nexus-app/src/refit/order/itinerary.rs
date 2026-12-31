//! Persist the approved target and priority. Recompute stops from journal evidence.
use super::*;
mod roles;
use roles::Role;
mod evidence;
mod route;
use nexus_data::{engineering as eng, materials::material, trader};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Journey {
    priority: Priority,
    #[serde(default)]
    pub(super) pin_session: Option<i64>,
    #[serde(default)]
    pin_provider: Option<u32>,
    #[serde(default)]
    pub(super) home_pos: Option<[u64; 3]>,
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
    let stock = gs.outfitting.as_ref()?;
    (crate::station::matches_visit(gs, stock.market_id, &stock.star_system, &stock.station_name, stock.timestamp)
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

pub(super) fn current_market(gs: &GameState) -> Option<u64> {
    let station = gs.location.station.as_ref()?;
    crate::station::station_time(gs, station)?;
    (station.market_id != 0).then_some(station.market_id)
}

fn stored_quote(gs: &GameState, m: &nexus_model::fleet::StoredModuleInfo) -> Option<(u64, u64)> {
    let station = gs.location.station.as_ref()?;
    let visit = crate::station::station_time(gs, station)?;
    let market = station.market_id;
    let updated = gs.fleet.stored_modules_updated;
    if market == 0 || updated <= gs.fitting_changed || updated < visit
        || updated < gs.cmdr.last_login || updated > gs.last_event
        || m.hot || m.in_transit || m.engineering.is_some()
    {
        return None;
    }
    if m.market_id == Some(market) {
        Some((0, 0))
    } else if m.quoted_at == market {
        Some((m.transfer_cost?, m.transfer_seconds?))
    } else {
        None
    }
}

fn supplies(gs: &GameState, item: &str) -> Option<(u64, u64)> {
    gs.fleet.stored_modules.iter().filter(|m| m.name.eq_ignore_ascii_case(item))
        .filter_map(|m| stored_quote(gs, m)).min()
}

impl Order {
    pub(crate) fn integrated_request(q: &str) -> bool {
        (q.contains("optimize") || q.contains("optimise"))
            && Role::parse(q).is_some()
            && (q.contains("engineer") || q.contains("refit") || q.contains("g5"))
    }
    pub(crate) fn role_order(gs: &GameState, q: &str) -> Result<Draft, String> {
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
        let role = Role::parse(q).ok_or("Specify a ship role.")?;
        if !roles::named_target(q, ship) {
            return Err("Board the requested ship and refresh Loadout before planning.".into());
        }
        if [
            "g1",
            "g2",
            "g3",
            "g4",
            "without ",
            "do not ",
            "don't ",
            "no purchases",
        ]
        .iter()
        .any(|term| q.contains(term))
        {
            return Err("This refit uses full G5 goals and may need purchases. Review the requested restrictions in Fleet.".into());
        }
        let (slot, recipe, experimental) = role.recipe(q, &base)?;
        let bp = &recipe.symbol;
        let effect = experimental.map(|e| e.symbol.clone());
        for &(name, prefix) in role.tools() {
            let matches = |s: &str| {
                s.starts_with(prefix)
                    || name == "mining laser" && s.starts_with("hpt_miningtoolv2_")
                    || (name == "collector" || name == "prospector")
                        && (s.starts_with("int_multidronecontrol_mining")
                            || s.starts_with("int_multidronecontrol_universal"))
            };
            if ship.modules.iter().any(|m| matches(&m.item) && m.health <= 0.)
                && raw["Modules"].as_array().is_some_and(|ms| {
                    ms.iter().any(|m| {
                        m["Item"].as_str().is_some_and(|v| matches(&v.to_lowercase()))
                            && m["Health"].as_f64().is_some_and(|v| v <= 0.)
                    })
                })
            {
                return Err(format!("Repair the installed {name} and refresh Loadout first."));
            }
            if plan.fitted.iter().any(|m| matches(&m.item) && m.on)
                && !(role == Role::Hauling
                    && hull.slots.iter().any(|s| {
                        plan.module_in(&s.name).is_none() && hull.fits(s).iter().any(|m| m.get("cargo") > 0.)
                    }))
            {
                continue;
            }
            if plan.fitted.iter().any(|m| matches(&m.item) && !m.on) {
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
                        (
                            if role == Role::Hauling {
                                u32::MAX - (m.get("cargo") as u32)
                            } else {
                                0
                            },
                            key,
                            slot.only.is_empty(),
                            slot.size,
                            buy,
                        ),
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
            .find(|p| p.slot.eq_ignore_ascii_case(&slot))
            .ok_or(unavailable)?;
        let mut goal = Goal::new(bp, 5);
        goal.experimental = effect.clone();
        if fit::goal_figures(&part.item, &goal).is_empty() {
            return Err("Engineering recipe unavailable for this module.".into());
        }
        let complete = part
            .blueprint
            .as_ref()
            .is_some_and(|(b, g)| *g == 5 && b.eq_ignore_ascii_case(bp))
            && effect.as_ref().is_none_or(|want| {
                part.experimental
                    .as_ref()
                    .is_some_and(|e| e.eq_ignore_ascii_case(want))
            })
            && part
                .engineering
                .as_ref()
                .and_then(|e| e["Quality"].as_f64())
                .is_some_and(|v| (0.9999..=1.).contains(&v));
        if !complete {
            part.goal = Some(goal);
        } else if changes.is_empty() {
            return Err(
                "Role equipment and requested modification already fitted. No changes proposed.".into(),
            );
        }
        let before = fit::figures(&base).ok_or(unavailable)?;
        let fig = fit::figures(&plan).ok_or(unavailable)?;
        if (matches!(role, Role::Mining | Role::Hauling | Role::Multirole) && fig.cargo < 1.)
            || fig.cargo < gs.inventory.cargo.total() as f64
            || fig.power_deployed > fig.power_generated
            || fig.laden_range <= 0.
        {
            return Err(
                "Review cargo capacity, laden range and deployed power in Fleet before fitting.".into(),
            );
        }
        let reserve = (ship.rebuy as u64).max(fig.rebuy().ceil() as u64);
        let constraints = crate::refit::parse(q);
        let ceiling = constraints.as_ref().and_then(|r| r.budget);
        if let Some(r) = constraints.as_ref() {
            if r.plain
                || r.unresolved.iter().any(|u| {
                    u.contains("credit") || u.contains("upper bound") || u.contains("conflicting pad")
                })
                || crate::refit::pad(hull.pad) > r.pad
                || fig.cargo < r.cargo
                || fig.laden_range < r.laden
                || fig.max_range < r.range
                || fig.speed < r.speed
                || fig.boost < r.boost
                || fig.shield.as_ref().map_or(0., |s| s.strength) < r.shield
                || r.seats > fig.passengers
                || ceiling.is_some_and(|limit| limit < (cost.saturating_add(reserve) as f64))
            {
                return Err("No verified fit within the specified equipment, travel or spending limits. Review the constraints before approval.".into());
            }
        }
        if [" minutes", " hours", " minute ", " hour "]
            .iter()
            .any(|s| q.contains(s))
        {
            return Err("Gathering and engineering time is unverified. A timed refit cannot be approved from this evidence.".into());
        }
        let summary = format!(
            "{} · {role:?} · {priority:?}\n{}\nWeapon recharge {:.1} to {:.1} MJ/s · laden range {:.1} to {:.1} ly · {:.0} t cargo. {:.1}/{:.1} MW deployed.\nEstimate {cost} Cr plus {reserve} Cr reserve. Verify discounts, transfers and stock in Fleet. Review existing modifications before replacing them. {} G5. {}",
            ship.display_name(),
            if changes.is_empty() {
                "Keep installed equipment".into()
            } else {
                format!("{} equipment changes · see sourcing below", changes.len())
            },
            before.wep.recharge,
            fig.wep.recharge,
            before.laden_range,
            fig.laden_range,
            fig.cargo,
            fig.power_deployed,
            fig.power_generated,
            recipe.name,
            role.briefing()
        );
        let best = Candidate {
            plan,
            fig,
            cost: cost as f64,
            reserve,
            journal_reserve: false,
        };
        let mut draft = Self::build_draft(hull, Some(ship.id), &base, &best, ceiling, false, &summary);
        draft.title = format!("Optimize {} for {role:?}", hull.name);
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
            pin_provider: recipe
                .engineers_for_grade(5)
                .filter_map(|a| eng::engineer_by_name(&a.engineer))
                .find(|e| {
                    q.contains(&format!(
                        "i have pinned {} with {}",
                        recipe.name.to_lowercase(),
                        e.name.to_lowercase()
                    ))
                })
                .map(|e| e.id),
            pin_session: (q.contains("i have pinned ")
                && q.contains(&recipe.name.to_lowercase())
                && !gs.cmdr.last_login.is_zero())
            .then_some(gs.cmdr.last_login.0),
            home_pos: home
                .as_ref()
                .and_then(|s| {
                    if gs.location.system.eq_ignore_ascii_case(s) {
                        gs.location.star_pos
                    } else {
                        gs.exploration
                            .systems
                            .values()
                            .find(|sys| sys.name.eq_ignore_ascii_case(s))
                            .and_then(|sys| sys.star_pos)
                    }
                })
                .map(|pos| pos.map(f64::to_bits)),
            home,
            source: changes,
            quoted_market: current_market(gs),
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
        if self.since > 0 {
            let verified = self
                .parts
                .iter()
                .filter(|p| p.changed && live.module_in(&p.slot).is_some_and(|m| m.item == p.item))
                .count();
            let total = self.parts.iter().filter(|p| p.changed).count();
            if total > 0 && verified > 0 && verified < total {
                steps.push(format!("Check remaining slots · {verified}/{total} target items installed. Engineering verified separately."))
            }
        }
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
        steps.extend(self.sourcing(gs, &live));
        let requirements = self.remaining(Some(&live));
        if !requirements.is_empty() {
            let goal = self.parts.iter().find(|p| p.full_roll)?;
            let (bp, level) = goal.blueprint.as_ref()?;
            let recipe = eng::blueprint_for(&goal.item, bp)?;
            let part = live.module_in(&goal.slot).filter(|m| m.item == goal.item);
            let current = part
                .and_then(|p| p.blueprint.as_ref())
                .filter(|(b, _)| recipe.is(b));
            let grade = current.map_or(1, |(_, g)| {
                g.saturating_add(u8::from(
                    part.and_then(|p| p.engineering.as_ref())
                        .and_then(|e| e["Quality"].as_f64())
                        .is_some_and(|v| (0.9999..=1.).contains(&v)),
                ))
            });
            let effect = goal.effect.as_deref().map_or_else(
                || "No experimental requested".into(),
                |x| {
                    let name = eng::experimental(x).map_or(x, |e| &e.name);
                    if part
                        .and_then(|m| m.experimental.as_ref())
                        .is_some_and(|e| e.eq_ignore_ascii_case(x))
                    {
                        format!("{name} fitted")
                    } else {
                        format!("{name} requires a workshop")
                    }
                },
            );
            let grades = if grade <= *level {
                format!("{} G{grade} through G{level}", recipe.name)
            } else {
                format!("{} G{level} verified", recipe.name)
            };
            let target = format!("{grades} · {effect}");
            if self.remote(gs) {
                steps.push(format!("Commander-confirmed pin and recorded rank · use Remote Workshop for {grades} where available. {effect}."));
            } else {
                steps.push(
                    "Verify the blueprint pin and engineer access. Remote eligibility unconfirmed.".into(),
                );
            }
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
            if workshop.is_none() && !self.remote(gs) {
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
                    let source = evidence::method(gs, &gap.symbol);
                    steps.push(format!(
                        "Gather {} × {} after swaps · {source}.",
                        material_name(&gap.symbol),
                        gap.qty
                    ));
                    if let Some(stop) = evidence::gathering(gs, &gap.symbol) {
                        steps.push(format!("{} in {} · {}", stop.name, stop.system, stop.action));
                    }
                }
            }
            if let Some(e) = workshop.filter(|_| !self.remote_only(gs)) {
                let dist = gs.location.star_pos.map_or("distance unknown".into(), |p| {
                    format!("{:.1} ly direct", e.distance_to(p))
                });
                let grade = live
                    .module_in(&goal.slot)
                    .and_then(|p| p.blueprint.as_ref())
                    .map_or("unmodified".into(), |(b, g)| {
                        format!(
                            "{} G{g}",
                            eng::blueprint_name(part.map_or("", |p| p.item.as_str()), b)
                        )
                    });
                steps.push(format!("{} · {} in {} · {dist} from here. {} {grade} → {} G{level}. Remote grades only with confirmed pin and access. {effect}. Check permit and landing access.",e.name,e.base,e.system,recipe.module,recipe.name));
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

#[test]
fn integrated_mining_transfer_quote() {
    use nexus_journal::Timestamp;
    let mut gs = GameState::default();
    gs.location.docked = true;
    gs.location.system = "Fixture".into();
    gs.location.system_address = 42;
    let mut port = nexus_model::location::StationInfo::default();
    port.name = "Port".into();
    port.system = "Fixture".into();
    port.system_address = 42;
    gs.location.station = Some(port);
    gs.location.station.as_mut().unwrap().market_id = 55;
    gs.last_event = Timestamp(10);
    let items=serde_json::from_str(r#"{"MarketID":55,"Items":[{"Name":"$int_refinery_size2_class1_name;","MarketID":66,"TransferCost":231,"TransferTime":345,"StarSystem":"Other"}]}"#).unwrap();
    gs.fleet.on_stored_modules(&items, Timestamp(10));
    assert_eq!(supplies(&gs, "int_refinery_size2_class1"), Some((231, 345)));
    let mut second = gs.fleet.stored_modules[0].clone();
    second.transfer_cost = Some(900);
    second.transfer_seconds = Some(1200);
    gs.fleet.stored_modules.push(second);
    assert_eq!(stored_quote(&gs, &gs.fleet.stored_modules[1]), Some((900, 1200)));
    gs.fleet.stored_modules.pop();
    gs.history.docks.push(nexus_model::history::DockRecord {
        ts: Timestamp(11), station: "Port".into(), station_type: "Port".into(),
        market_id: 55, system: "Fixture".into(),
    });
    gs.last_event = Timestamp(11);
    assert_eq!(supplies(&gs, "int_refinery_size2_class1"), None);
    gs.history.docks.clear();
    gs.location.station.as_mut().unwrap().market_id = 99;
    assert_eq!(supplies(&gs, "int_refinery_size2_class1"), None);
    gs.location.station.as_mut().unwrap().market_id = 66;
    assert_eq!(supplies(&gs, "int_refinery_size2_class1"), Some((0, 0)));
    gs.fleet.stored_modules[0].in_transit = true;
    assert_eq!(supplies(&gs, "int_refinery_size2_class1"), None);
}
