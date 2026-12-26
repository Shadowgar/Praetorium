//! One survey scenario for native choices and approved research tools.
//! Receipts remain in mission::outcome. Never count inventory or a potential bonus as income.
use crate::pages::exobio::evidence::{Kind, Lead};

pub(crate) fn travel_minutes(distance: f64, jump: f64) -> Option<[u64; 2]> {
    if !distance.is_finite()
        || !(0.0..=160.0).contains(&distance)
        || !jump.is_finite()
        || jump <= 0.0
    {
        return None;
    }
    // Straight-line jump count is a best-case proxy. Use a shorter effective jump for the slower scenario.
    let fast = (distance / jump).ceil() as u64;
    let slow = (distance / (jump * 0.65)).ceil().min(200.0) as u64;
    if fast > slow {
        return None;
    }
    Some([fast * 4, slow * 6])
}

pub(crate) struct Scenario {
    pub travel: [u64; 2],
    pub activity: [u64; 2],
    pub total: [u64; 2],
    pub gross_hourly: Option<[u64; 2]>,
}

pub(crate) fn remaining(lead: &Lead, kind: Kind) -> Option<u64> {
    match kind {
        Kind::Recorded => lead.remaining.or_else(|| {
            (lead.complete_species_list() && !lead.partly_collected).then_some(lead.base)
        }),
        Kind::Predicted | Kind::Cartography => Some(lead.base),
    }
}

pub(crate) fn survey(
    lead: &Lead,
    kind: Kind,
    jump: Option<f64>,
    observed: Option<u64>,
) -> Option<Scenario> {
    let travel = travel_minutes(f64::from_bits(lead.distance?), jump?)?;
    let activity = if kind == Kind::Cartography {
        [5, 12]
    } else {
        let extra = lead.species_names().len().saturating_sub(1) as u64;
        [
            15 + 4 * extra,
            (35 + 10 * extra).max(observed.unwrap_or_default()),
        ]
    };
    let total = [
        travel[0] + activity[0] + 5,
        activity[1].checked_add(travel[1] + 15)?,
    ];
    let gross_hourly = remaining(lead, kind).and_then(|base| {
        let rate = |minutes| u64::try_from(u128::from(base) * 60 / u128::from(minutes)).ok();
        Some([rate(total[1])?, rate(total[0])?])
    });
    Some(Scenario {
        travel,
        activity,
        total,
        gross_hourly,
    })
}

impl Scenario {
    pub fn assumptions(&self) -> String {
        let [near, far] = self.travel;
        let [fast, slow] = self.activity;
        format!(
            "Round-trip travel {near}-{far} min, activity {fast}-{slow} min and redemption 5-15 min. Check route, equipment and outlet."
        )
    }
}

/// Retrieval freshness belongs to the search scope. A recently requested lead
/// may still describe a historical observation, or have no observation time.
pub(crate) fn source(lead: &Lead, provenance: &str) -> String {
    let at = lead.observed_at.map_or(0, |t| t.0);
    let age = crate::inbound::age(at, 86400);
    let stamp = lead
        .observed_at
        .map_or_else(|| "unknown".into(), |t| t.to_iso());
    format!("{provenance}. Observation {stamp} ({age}).")
}

/// Paid replacement cost, not a prediction of a particular station's price.
/// Both measurements belong to the selected hull in this login.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Fuel {
    per_jump: [u64; 2],
    count: usize,
}

impl Fuel {
    pub(crate) fn capture(game: &nexus_model::GameState) -> Option<Self> {
        let ship = game.fleet.current()?;
        let measurements = &game.fleet.measurements;
        let (at, cost, tonnes) = measurements.refuel?;
        let start = game.cmdr.last_login.max(measurements.since);
        if start.is_zero()
            || at < start
            || at > game.last_event
            || ship.loadout_ts < start
            || !game.journal_login_in_session
            || !tonnes.is_finite()
            || tonnes <= 0.0
            || cost <= 0
        {
            return None;
        }
        let price = cost as f64 / tonnes;
        let mut bounds = [u64::MAX, 0];
        let mut count = 0;
        for flight in game
            .history
            .jumps
            .iter()
            .rev()
            .take(64)
            .filter(|j| {
                j.ship == Some(ship.id)
                    && !j.carrier
                    && j.ts >= start
                    && j.ts <= game.last_event
                    && j.dist > 0.0
                    && j.fuel_used.is_finite()
                    && j.fuel_used > 0.0
            })
            .take(12)
        {
            let credits = flight.fuel_used * price;
            if !credits.is_finite() || credits >= u64::MAX as f64 {
                return None;
            }
            bounds[0] = bounds[0].min(credits.floor() as u64);
            bounds[1] = bounds[1].max(credits.ceil() as u64);
            count += 1;
        }
        (count > 0).then_some(Self {
            per_jump: bounds,
            count,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Budget {
    pub fuel: [u64; 2],
    pub net: [i128; 2],
    pub hourly: [i128; 2],
    observations: usize,
}

pub(crate) fn after_fuel(
    base: u64,
    [fast, slow]: [u64; 2],
    [low, high]: [u64; 2],
) -> Option<[i128; 2]> {
    if fast == 0 || fast > slow || low > high {
        return None;
    }
    let rate =
        |cost: u64, minutes: u64| (i128::from(base) - i128::from(cost)) * 60 / i128::from(minutes);
    Some([
        rate(high, fast).min(rate(high, slow)),
        rate(low, fast).max(rate(low, slow)),
    ])
}

impl Scenario {
    pub(crate) fn budget(
        &self,
        gross: Option<u64>,
        fuel: Option<Fuel>,
        prior: Option<[u64; 2]>,
    ) -> Option<Budget> {
        let gross = gross?;
        // Four or six travel minutes per outbound hop include the return leg.
        let (cost, observations) = if let Some(f) = fuel.filter(|_| self.travel[0] > 0) {
            (
                [
                    f.per_jump[0].checked_mul(self.travel[0] / 2)?,
                    f.per_jump[1].checked_mul(self.travel[1] / 3)?,
                ],
                f.count,
            )
        } else {
            (prior?, 0)
        };
        Some(Budget {
            fuel: cost,
            net: [
                i128::from(gross) - i128::from(cost[1]),
                i128::from(gross) - i128::from(cost[0]),
            ],
            hourly: after_fuel(gross, self.total, cost)?,
            observations,
        })
    }
}

pub(crate) fn cost_line(budget: Option<Budget>) -> String {
    let Some(Budget {
        fuel: [a, b],
        net: [c, d],
        hourly: [e, f],
        observations,
    }) = budget
    else {
        return "Fuel, net and net rate unknown. Need same-ship jump burn and paid refuel or comparable trip evidence.".into();
    };
    let basis = if observations == 0 {
        "prior collections from this origin with the same species count".into()
    } else {
        format!("{observations} same-ship jumps at last paid price, no scooping")
    };
    format!(
        "Estimated fuel {a}-{b} Cr ({basis}), net after fuel {c} to {d} Cr, {e} to {f} Cr/h. Other costs unknown."
    )
}
