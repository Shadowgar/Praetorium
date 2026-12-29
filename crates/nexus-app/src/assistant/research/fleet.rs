//! Stored hulls can change the recommendation, never establish live readiness.
use super::*;
use nexus_data::names::group_unsigned as number;
use nexus_model::fleet::Ship;

#[derive(Clone, Debug, PartialEq)]
pub(in crate::assistant) struct Alternative {
    ship: String,
    access: String,
    roles: String,
    rebuy: i64,
    free: Option<u64>,
    local: bool,
    trade: Option<(TradeOpportunity, [u64; 2])>,
}

impl Alternative {
    pub(in crate::assistant) fn summary(&self) -> String {
        let mut text = format!(
            "{} · {} · {} · {} free after transfer · rebuy {} Cr.",
            self.ship,
            self.access,
            self.roles,
            self.free
                .map_or_else(|| "unknown".into(), |n| format!("{n} t")),
            nexus_data::names::group_digits(self.rebuy)
        );
        if let Some((route, [fast, slow])) = &self.trade {
            text.push_str(&format!(" {} t {} from {} to {} could earn {} Cr margin in {fast}–{slow} min including switch and preparation, before fuel and expenses.",
                route.tonnes, route.commodity, route.pickup, route.delivery, number(route.margin)));
        }
        text.push_str(
            " Verify stored fit, cargo, loaded range and any refit time and cost before switching.",
        );
        text
    }
}

pub(in crate::assistant) fn roles(ship: &Ship) -> String {
    let has = |prefix: &str| {
        ship.modules.iter().any(|m| {
            m.on && m.health.is_finite()
                && m.health > 0.
                && m.item.to_ascii_lowercase().starts_with(prefix)
        })
    };
    let mut roles = Vec::new();
    if has("hpt_mininglaser_") || has("hpt_miningtoolv2_") {
        roles.push(if has("int_refinery_") {
            "laser mining with refinery"
        } else {
            "mining tool, refinery needed"
        });
    }
    if has("hpt_mining_subsurfdispmisle") { roles.push("subsurface displacement"); }
    if has("hpt_mining_abrblstr") { roles.push("surface abrasion"); }
    if has("hpt_mrascanner_") { roles.push("pulse wave analyser"); }
    if has("hpt_mining_seismchrg") {
        roles.push("seismic charges");
    }
    if has("int_detailedsurfacescanner_") {
        roles.push("DSS mapping");
    }
    if has("int_cargorack_") {
        roles.push("cargo racks");
    }
    if has("int_dronecontrol_prospector") {
        roles.push("prospector");
    }
    if has("int_dronecontrol_collection") {
        roles.push("collector");
    }
    if roles.is_empty() {
        "specialist equipment unverified".into()
    } else {
        roles.join(", ")
    }
}

pub(super) fn compare(
    tools: &NexusTools,
    host: &dyn ToolHost,
    intent: &IncomeIntent,
    radius: u32,
) -> Vec<Alternative> {
    // Release the model lock before taking a database read budget or calling a tool.
    let (stored, market, system, cargo, capital) = {
        let model = tools.model.read();
        let Some(g) = model.active() else {
            return vec![];
        };
        let c = &g.inventory.cargo;
        let current = |ts: nexus_journal::Timestamp| {
            !ts.is_zero() && ts >= g.cmdr.last_login && ts <= g.last_event
        };
        let market = g
            .location
            .station
            .as_ref()
            .filter(|_| g.location.docked)
            .map(|s| s.market_id);
        (
            g.fleet
                .ships
                .values()
                .filter(|s| Some(s.id) != g.fleet.current_ship_id)
                .cloned()
                .collect::<Vec<_>>(),
            market,
            g.location.system.clone(),
            current(c.updated).then(|| c.total()).filter(|n| *n >= 0),
            g.trade_capital()
                .filter(|_| current(g.history.credit_observed_at)),
        )
    };
    let mut result = Vec::new();
    for ship in stored {
        if !intent.matches_ship(Some(&ship)) {
            continue;
        }
        let loc = &ship.location;
        let transit = loc.in_transit_at(nexus_journal::Timestamp::now());
        let local = !transit
            && market.is_some_and(|m| m != 0 && Some(m) == loc.market_id)
            && loc
                .system
                .as_ref()
                .is_none_or(|s| s.eq_ignore_ascii_case(&system));
        let known = !ship.loadout_ts.is_zero() && !ship.modules.is_empty();
        let free = cargo
            .filter(|_| known)
            .and_then(|n| u64::try_from(i64::from(ship.cargo_capacity) - n).ok());
        let funds = capital
            .filter(|_| ship.rebuy > 0)
            .and_then(|c| u64::try_from(c - ship.rebuy).ok());
        let access = if transit {
            "in transit, arrival unverified".into()
        } else if !local {
            format!(
                "{} · travel or transfer time and cost unknown",
                loc.system.as_deref().unwrap_or("location unknown")
            )
        } else if free.is_none() {
            "same station, verify loadout and cargo transfer capacity".into()
        } else {
            "same station, allow 2–5 min to switch".into()
        };
        let mut row = Alternative {
            ship: ship.display_name(),
            access,
            local,
            free,
            rebuy: ship.rebuy,
            roles: if known {
                roles(&ship)
            } else {
                "loadout unknown".into()
            },
            trade: None,
        };
        if local && intent.allows(IncomeDomain::Trading) && let Some((space, funds)) = free.zip(funds)
            && space > 0 && funds > 0 && !ship.hot
            && let Ok(data) = host.call("trade_routes", &json!({"scenario_owned_ship":ship.id,
                "capital_cr": funds.min(intent.budget.unwrap_or(funds)), "radius_ly":radius, "max_hop_ly":radius, "limit":3}))
        {
            row.trade = data["routes"].as_array().into_iter().flatten().filter_map(|r| {
                let t = TradeOpportunity::read(r, space as i64, Some(funds as i64))?;
                if !t.load_covered || t.capital > intent.budget.unwrap_or(funds)
                    || !intent.permits_target(&t.delivery_market.as_ref()?.system)
                    || [&r["buy_at"], &r["sell_at"]].iter().any(|stop| {
                        stop["distance_ly"].as_f64().is_none_or(|ly| !(0.0..=f64::from(radius)).contains(&ly))
                        || intent.stay_in.as_ref().is_some_and(|s| !stop["system"].as_str().is_some_and(|name| name.eq_ignore_ascii_case(s)))
                    }) {return None;}
                let ([lo,hi],_,_) = t.cycle_estimate(Some(ship.max_jump_range))?;
                let minutes = [lo+4, hi+11];
                if intent.minutes.is_some_and(|m| minutes[1] > u64::from(m)) {return None;}
                Some((t, minutes))
            }).max_by_key(|(t,m)| score(t.margin,m[1],intent));
        }
        result.push(row);
    }
    result.sort_by_key(|r| {
        std::cmp::Reverse((
            r.local,
            r.trade.as_ref().map(|(t, m)| score(t.margin, m[1], intent)),
            r.free,
        ))
    });
    result
}

fn score(margin: u64, slow: u64, intent: &IncomeIntent) -> u128 {
    if intent.minutes.is_some() {
        margin.into()
    } else {
        u128::from(margin) * 60 / u128::from(slow)
    }
}
