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

/// Shared lower-bound economics. Compare supported net rates first and keep
/// estimates without a burn record explicitly separate.
pub(crate) fn survey_rank(lead:&Lead,kind:Kind,jump:Option<f64>,fuel:Option<Fuel>,observed:Option<u64>)
    ->(Option<i128>,Option<u64>,Option<u64>,std::cmp::Reverse<Option<u64>>){
    let scenario=survey(lead,kind,jump,observed);
    let base=remaining(lead,kind);
    let net=scenario.as_ref().and_then(|s|s.budget(base,fuel,None)).map(|b|b.hourly[0]);
    let gross=scenario.and_then(|s|s.gross_hourly).map(|v|v[0]);
    (net,gross,base,std::cmp::Reverse(lead.distance))
}

pub(crate) fn survey(
    lead: &Lead,
    kind: Kind,
    jump: Option<f64>,
    observed: Option<u64>,
) -> Option<Scenario> {
    let travel = travel_minutes(f64::from_bits(lead.distance?), jump?)?;
    let activity = field_minutes(kind, lead.species_names().len(), observed);
    scenario_for(travel, activity, remaining(lead, kind))
}

pub(crate) fn field_minutes(kind: Kind, count: usize, observed: Option<u64>) -> [u64; 2] {
    if kind == Kind::Cartography {
        [5, 12]
    } else {
        let extra = count.saturating_sub(1) as u64;
        [
            15 + 4 * extra,
            (35 + 10 * extra).max(observed.unwrap_or_default()),
        ]
    }
}

fn scenario_for(travel: [u64; 2], activity: [u64; 2], base: Option<u64>) -> Option<Scenario> {
    let total = [
        travel[0] + activity[0] + 5,
        activity[1].checked_add(travel[1] + 15)?,
    ];
    let gross_hourly = base.and_then(|base| {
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
    // Two one-way legs. Charging the survey round trip here would double-count the return.
    pub(crate) fn trade(self, margin:u64, minutes:[u64;2], legs:[f64;2], range:f64)->Option<Budget>{
        if !(1.0..=1000.0).contains(&range) || legs.iter().any(|d|!(0.0..=1000.0).contains(d)){return None;}
        let jumps=|r:f64| legs.map(|d|(d/r).ceil() as u64).into_iter().sum::<u64>();
        let cost=[self.per_jump[0].checked_mul(jumps(range))?,self.per_jump[1].checked_mul(jumps(range*0.65))?];
        Some(Budget{fuel:cost,net:[i128::from(margin)-i128::from(cost[1]),i128::from(margin)-i128::from(cost[0])],
            hourly:after_fuel(margin,minutes,cost)?,observations:Some(self.count)})
    }
    pub(crate) fn capture(game: &nexus_model::GameState) -> Option<Self> {
        let ship = game.fleet.current()?;
        let measurements = &game.fleet.measurements;
        let (at, cost, tonnes) = measurements.refuel?;
        let start = game.cmdr.last_login.max(measurements.since);
        if game.awaiting_loadout || ship.loadout_ts>game.last_event || start.is_zero()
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
        if count == 0 {
            let drive = ship.modules.iter().find(|m| m.slot.eq_ignore_ascii_case("FrameShiftDrive")
                && m.on && m.health > 0.)?;
            // A modified drive needs its reported limit. Never silently restore
            // the stock value when engineering evidence is incomplete.
            let tonnes = match &drive.engineering {
                Some(engineering) => engineering.modifiers.iter().find(|m|
                    matches!(m.label.to_ascii_lowercase().as_str(), "maxfuelperjump" | "fsdmaxfuelperjump"))?.value?,
                None => nexus_data::fitting::module(&drive.item)?.base("maxfuel")?,
            };
            let cap = (tonnes * price).ceil();
            if !cap.is_finite() || cap < 1. || cap >= u64::MAX as f64 { return None; }
            bounds = [cap as u64; 2];
        }
        Some(Self {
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
    // None means prior collection costs. Zero jumps uses the fitted drive limit.
    pub(crate) observations: Option<usize>,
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
                Some(f.count),
            )
        } else {
            (prior?, None)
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
    let basis = match observations {
        None => "prior collections from this origin with the same species count".into(),
        Some(0) => "fitted drive fuel limit per jump at last paid price, no observed burn".into(),
        Some(n) => format!("{n} same-ship jumps at last paid price, no scooping"),
    };
    format!(
        "Estimated fuel {a}-{b} Cr ({basis}), net after fuel {c} to {d} Cr, {e} to {f} Cr/h. Other costs unknown."
    )
}

/// Incremental multi-body scenario. Replace the previous return leg on
/// extension and count the outlet allowance once for the whole circuit.
pub(crate) struct Circuit {
    origin: [f64; 3],
    pub here: [f64; 3],
    outbound: [u64; 2],
    pub base: u64,
    pub scenario: Scenario,
}

impl Circuit {
    pub fn new(origin: [f64; 3]) -> Self {
        Self {
            origin, here: origin, outbound: [0; 2], base: 0,
            scenario: Scenario { travel: [0; 2], activity: [0; 2], total: [0; 2], gross_hourly: None },
        }
    }

    pub fn extend(&self, point: [f64; 3], range: f64, activity: [u64; 2], base: u64, limit: Option<u64>) -> Option<Self> {
        let leg = |[x,y,z]: [f64; 3]| {
            travel_minutes((x-point[0]).hypot(y-point[1]).hypot(z-point[2]), range)
        };
        let outward = leg(self.here)?;
        let back = leg(self.origin)?;
        let mut outbound = self.outbound;
        let mut scenario = Scenario { travel: [0; 2], activity: self.scenario.activity, total: [0; 2], gross_hourly: None };
        for i in 0..2 {
            outbound[i] = outbound[i].checked_add(outward[i] / 2)?;
            scenario.travel[i] = outbound[i].checked_add(back[i] / 2)?;
            scenario.activity[i] = scenario.activity[i].checked_add(activity[i])?;
            scenario.total[i] = scenario.travel[i].checked_add(scenario.activity[i])?.checked_add([5,15][i])?;
        }
        if limit.is_some_and(|m| scenario.total[1] > m) { return None; }
        Some(Self { origin: self.origin, here: point, outbound, base: self.base.checked_add(base)?, scenario })
    }

    pub fn rate(&self, fuel: Option<Fuel>) -> i128 {
        self.scenario.budget(Some(self.base), fuel, None)
            .map_or_else(|| i128::from(self.base) * 60 / i128::from(self.scenario.total[1].max(1)), |b| b.hourly[0])
    }
}

#[test]
fn circuit_includes_return_and_only_one_redemption() {
    let start = Circuit::new([0.; 3]);
    let stop = start.extend([10.,0.,0.], 20., [15,35], 1000, Some(56)).unwrap();
    assert_eq!(stop.scenario.total, [24,56]);
    let next = stop.extend([10.,0.,0.], 20., [15,35], 2000, Some(91)).unwrap();
    assert_eq!(next.scenario.total, [39,91]);
    assert_eq!(next.rate(None), 3000 * 60 / 91);
    assert!(stop.extend([30.,0.,0.], 20., [15,35], 2000, Some(91)).is_none());
}

#[test]
fn trade_fuel_counts_separate_legs_and_preserves_possible_loss(){
    let f=Fuel{per_jump:[10,20],count:3};
    let b=f.trade(60,[30,60],[1.,20.],10.).unwrap();
    assert_eq!(b.fuel,[30,100]);
    assert_eq!(b.hourly,[-80,60]);
    assert!(f.trade(60,[0,60],[1.,20.],10.).is_none());
    assert!(f.trade(60,[30,60],[f64::NAN,20.],10.).is_none());
}
