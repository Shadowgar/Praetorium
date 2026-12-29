use super::*;
use nexus_journal::Timestamp;

impl Order {
    pub(super) fn remote(&self, gs: &GameState) -> bool {
        let Some(j) = &self.journey else { return false };
        j.pin_session == Some(gs.cmdr.last_login.0)
            && !gs.cmdr.last_login.is_zero()
            && j.pin_provider.is_some_and(|id| {
                gs.cmdr.engineers.get(&id).is_some_and(|e| {
                    e.progress == "Unlocked"
                        && e.rank == Some(5)
                        && self
                            .workshops()
                            .iter()
                            .any(|(name, _)| name.eq_ignore_ascii_case(&e.name))
                })
            })
    }

    pub(crate) fn remote_only(&self, gs: &GameState) -> bool {
        let Some(plan) = self.live_plan(gs) else {
            return false;
        };
        self.remote(gs)
            && self.parts.iter().filter(|p| p.full_roll).all(|p| {
                p.effect.as_ref().is_none_or(|effect| {
                    plan.module_in(&p.slot).is_some_and(|m| {
                        m.item == p.item
                            && m.experimental
                                .as_ref()
                                .is_some_and(|e| e.eq_ignore_ascii_case(effect))
                    })
                })
            })
    }

    pub(super) fn sourcing(&self, gs: &GameState, live: &Plan) -> Vec<String> {
        let mut out = vec![];
        let mut amount = 0u64;
        let mut unpriced = 0;
        let mut wait = 0;
        let mut allocated = std::collections::HashSet::new();
        for p in &self.parts {
            if live.module_in(&p.slot).is_some_and(|m| m.item == p.item) {
                continue;
            }
            let name = module_name(&p.item);
            if let Some(t) = gs.fleet.pending_transfer(&p.item) {
                let eta = t.expected.map_or("arrival unknown".into(), |ts| {
                    let left = ts.0.saturating_sub(Timestamp::now().0);
                    wait = wait.max(left);
                    if left > 0 {
                        format!("expected in {} min", (left + 59) / 60)
                    } else {
                        "expected time passed".into()
                    }
                });
                out.push(format!("{name} · transfer pending to market {} · {eta}. Verify Stored Modules there before installation.",t.destination));
                continue;
            }
            let storage = gs
                .fleet
                .stored_modules
                .iter()
                .enumerate()
                .filter(|(i, m)| {
                    !allocated.contains(i) && m.name == p.item && !m.hot && m.engineering.is_none()
                })
                .min_by_key(|(_, m)| (m.in_transit, m.transfer_cost));
            if let Some((idx, m)) = storage.filter(|_| {
                gs.fleet.stored_modules_updated >= gs.cmdr.last_login
                    && gs.fleet.stored_modules_updated > gs.fitting_changed
            }) {
                allocated.insert(idx);
                if m.in_transit {
                    out.push(format!("Wait for {name} and refresh Stored Modules."));
                    continue;
                }
                if gs.location.docked
                    && gs
                        .location
                        .station
                        .as_ref()
                        .is_some_and(|s| Some(s.market_id) == m.market_id)
                    && gs.fleet.stored_modules_updated >= gs.location.last_arrival
                {
                    out.push(format!("Available here · install {name} in {}.", p.slot));
                    continue;
                }
                if let Some((fee, seconds)) = supplies(gs, &p.item) {
                    amount = amount.saturating_add(fee);
                    wait = wait.max(seconds.min(i64::MAX as u64) as i64);
                    out.push(format!(
                        "Request {name} from {} before leaving · {fee} Cr, {} min. Confirm arrival here.",
                        m.system.as_deref().unwrap_or("storage"),
                        seconds.div_ceil(60)
                    ));
                    continue;
                }
                unpriced += 1;
                out.push(format!(
                    "Verify retrieval or transfer of {name} from {}.",
                    m.system.as_deref().unwrap_or("storage")
                ));
                continue;
            }
            if let Some(price) =
                local_price(gs, &p.item).or_else(|| fit::module(&p.item).map(|m| m.cost.ceil() as u64))
            {
                amount = amount.saturating_add(price)
            } else {
                unpriced += 1
            }
            out.push(format!(
                "Check reuse and stock in Fleet, then fit {name} in {}.",
                p.slot
            ))
        }
        if !out.is_empty() {
            out.push(format!("Remaining equipment estimate {amount} Cr plus {} Cr reserve · {unpriced} unpriced · longest known transfer {} min. Confirm costs before departure.",self.reserve,(wait.max(0) as u64).div_ceil(60)));
        }
        out
    }
}

pub(super) fn gathering(gs: &GameState, symbol: &str) -> Option<Stop> {
    let label = material_name(symbol);
    if let Some((ts, system, pos, place, reward)) = gs.material_sources.get(symbol) {
        return Some(Stop {
            system: system.clone(),
            pos: *pos,
            market: 0,
            approach: None,
            name: if place.is_empty() {
                system.clone()
            } else {
                place.clone()
            },
            action: format!(
                "Historical {} · {label} on {}. Verify availability first.",
                if *reward { "mission reward" } else { "collection" },
                ts.to_local_string("%Y-%m-%d")
            ),
        });
    }
    if material(symbol)?.kind.label() != "Raw" {
        return None;
    }
    let origin = gs.location.star_pos?;
    gs.exploration
        .systems
        .values()
        .filter_map(|sys| {
            let pos = sys.star_pos?;
            let body = sys
                .bodies
                .values()
                .filter(|b| {
                    b.landable
                        && b.has_scan
                        && b.materials
                            .iter()
                            .any(|(s, p)| s.eq_ignore_ascii_case(symbol) && *p > 0.)
                })
                .min_by_key(|b| b.distance_ls as u64)?;
            Some(Stop {
                system: sys.name.clone(),
                name: body.name.clone(),
                pos,
                market: 0,
                approach: Some(body.distance_ls),
                action: format!("Scanned deposits · {label}. Verify gravity, surface access and SRV."),
            })
        })
        .min_by_key(|s| ((distance(origin, s.pos) * 100.) as u64, s.name.clone()))
}

pub(super) fn method(gs: &GameState, symbol: &str) -> String {
    let Some(m) = material(symbol) else {
        return "Check mission rewards".into();
    };
    match m.kind.label() {
        "Raw" => "Check scanned landable bodies and prospect with an SRV".into(),
        "Manufactured" => {
            let signal = gs
                .exploration
                .current_system()
                .filter(|s| s.address == gs.location.system_address)
                .and_then(|s| {
                    s.signals
                        .iter()
                        .filter(|s| s.uss_type.is_some() && s.ts >= gs.location.last_arrival)
                        .max_by_key(|s| s.ts)
                });
            signal.map_or(
                "Scan for emissions and inspect salvage or mission rewards".into(),
                |s| {
                    format!(
                        "Recorded signal {} at {}. Rescan for salvage. Contents and availability unknown",
                        s.uss_type.as_deref().unwrap_or(&s.name),
                        s.ts.to_local_string("%H:%M")
                    )
                },
            )
        }
        _ if m.category.to_lowercase().contains("wake") => {
            "Check wake scanner and scan high-energy wakes or review mission rewards".into()
        }
        _ => "Scan ships and data points or check mission rewards".into(),
    }
}

#[test]
fn acquisition_chain_history_is_conditional() {
    let mut gs = GameState::default();
    assert!(gathering(&gs, "chemicalprocessors").is_none());
    assert!(method(&gs, "chemicalprocessors").contains("salvage"));
    gs.material_sources.insert(
        "chemicalprocessors".into(),
        (
            Timestamp(100),
            "Historical".into(),
            [1., 2., 3.],
            "Dock".into(),
            true,
        ),
    );
    let lead = gathering(&gs, "chemicalprocessors").unwrap();
    assert_eq!(lead.system, "Historical");
    assert!(lead.action.contains("Historical mission reward"));
    assert!(lead.action.contains("Verify availability"));
    assert!(method(&gs, "disruptedwakeechoes").contains("wake"));
    assert!(method(&gs, "phosphorus").contains("SRV"));
}
