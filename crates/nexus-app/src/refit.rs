//! Shared read-only fitting search for Ask and the fleet tool.
use crate::objectives::{Draft, Step};
use nexus_data::fitting::{self as fit, Figures, Goal, Hull, Plan};
use nexus_model::Model;
#[derive(Clone, Copy, PartialEq)]
enum Role {
    Range,
    Cargo,
    Passenger,
    Boost,
    Speed,
}
struct Request {
    role: Role,
    current: bool,
    pad: u8,
    budget: Option<f64>,
    minimum: f64,
    cargo: f64,
    seats: f64,
    range: f64,
    laden: f64,
    speed: f64,
    shield: f64,
    boost: f64,
    engineer: bool,
    plain: bool,
    lander: bool,
    hull: Option<&'static Hull>,
    unresolved: Vec<String>,
}
fn parse(text: &str) -> Option<Request> {
    let q = text.to_ascii_lowercase().replace('’', "'");
    if ![
        "build ",
        "optimize ",
        "optimise ",
        "refit ",
        "fit my ",
        "outfit ",
    ]
    .iter()
    .any(|p| q.contains(p))
        || ["don't ", "do not ", "never ", "cancel "]
            .iter()
            .any(|p| q.contains(p))
    {
        return None;
    }
    let current = q.contains("current ship") || q.contains("my ship");
    let mut line = format!(
        " {} ",
        q.replace(['?', '!', ':', ';'], " ")
            .trim_end_matches('.')
            .replace(", ", " ")
    );
    let mut problems = Vec::new();
    let mut hulls = fit::hulls().iter().collect::<Vec<_>>();
    hulls.sort_by_key(|h| std::cmp::Reverse(h.name.len()));
    let mut hull = None;
    for h in hulls {
        let name = format!(" {} ", h.name.to_lowercase());
        if line.contains(&name) {
            if hull.is_some() || current {
                problems.push("choose one target hull".into());
            }
            hull = Some(h);
            line = line.replace(&name, " ");
        }
    }
    line = line.replace("boost speed", "boost");
    let role = if line.contains("boost") {
        Role::Boost
    } else if line.contains("passenger") {
        Role::Passenger
    } else if ["cargo", "haul", "trad", "tonne", " tons"]
        .iter()
        .any(|p| line.contains(p))
    {
        Role::Cargo
    } else if line.contains("speed") || line.contains("racing") {
        Role::Speed
    } else if current || hull.is_some() || line.contains("range") || line.contains("explor") {
        Role::Range
    } else {
        return None;
    };
    let mut ranked = Vec::new();
    for (name, goal) in [
        ("range", Role::Range),
        ("jump range", Role::Range),
        ("boost", Role::Boost),
        ("speed", Role::Speed),
        ("cargo", Role::Cargo),
        ("passengers", Role::Passenger),
    ] {
        if ["max", "maximum", "highest"]
            .iter()
            .any(|prefix| line.contains(&format!(" {prefix} {name} ")))
            && !ranked.contains(&goal)
        {
            ranked.push(goal);
        }
    }
    if ranked.len() > 1 {
        problems.push("choose one ranking priority".into());
    }
    let role = ranked.first().copied().unwrap_or(role);
    let mut r = Request {
        role,
        current,
        pad: 3,
        budget: None,
        minimum: 0.,
        cargo: 0.,
        seats: 0.,
        range: 0.,
        laden: 0.,
        speed: 0.,
        shield: 0.,
        boost: 0.,
        engineer: false,
        plain: false,
        lander: false,
        hull,
        unresolved: problems,
    };
    let mut pads = Vec::new();
    for (word, size) in [
        ("small pad", 1),
        ("medium pad", 2),
        ("outpost", 2),
        ("large pad", 3),
    ] {
        if line.contains(word) {
            if !pads.contains(&size) {
                pads.push(size);
            }
            line = line.replace(word, " ");
            r.pad = size;
        }
    }
    if pads.len() > 1 {
        r.unresolved.push("conflicting pad sizes".into());
    }
    for word in [
        "no engineering",
        "without engineering",
        "unengineered",
        "non-engineered",
    ] {
        if line.contains(word) {
            r.plain = true;
            line = line.replace(word, " ");
        }
    }
    let tokens: Vec<_> = line.split_whitespace().collect();
    let mut i = 0;
    while i < tokens.len() {
        let w = tokens[i];
        let prev = i.checked_sub(1).map_or("", |k| tokens[k]);
        let next = tokens.get(i + 1).copied().unwrap_or("");
        i += 1;
        if w.as_bytes().first().is_some_and(u8::is_ascii_digit) {
            let end = w
                .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == ','))
                .unwrap_or(w.len());
            let (raw, unit) = w.split_at(end);
            let n = raw.replace(',', "").parse::<f64>().unwrap_or(0.);
            if !n.is_finite() || n <= 0. || n > 1e14 || raw.split(',').skip(1).any(|g| g.len() != 3)
            {
                r.unresolved.push(w.into());
                continue;
            }
            let unit = if unit.is_empty() {
                i += 1;
                next
            } else {
                unit
            };
            let capped = matches!(prev, "under" | "below" | "maximum" | "max" | "within");
            match unit {
                "m" | "million" | "cr" | "credits" | "mcr" | "billion" | "b" | "k" => {
                    if r.budget.is_some()
                        || matches!(
                            prev,
                            "over" | "above" | "least" | "rebuy" | "min" | "minimum"
                        )
                    {
                        r.unresolved.push("credit limit".into());
                    }
                    r.budget = Some(
                        n * match unit {
                            "m" | "million" | "mcr" => 1e6,
                            "b" | "billion" => 1e9,
                            "k" => 1000.,
                            _ => 1.,
                        },
                    );
                    if matches!(tokens.get(i), Some(&"cr" | &"credits")) {
                        i += 1;
                    }
                }
                _ if capped => r.unresolved.push(format!("upper bound {n} {unit}")),
                "t" | "tons" | "tonnes" | "ton" | "tonne" => r.cargo = r.cargo.max(n),
                "passengers" | "passenger" | "seats" if n.fract() == 0. => r.seats = r.seats.max(n),
                "ly" if prev == "laden" || tokens.get(i) == Some(&"laden") => {
                    r.laden = r.laden.max(n)
                }
                "ly" => r.range = r.range.max(n),
                "mj" => r.shield = r.shield.max(n),
                "m/s" if prev == "boost" || tokens.get(i) == Some(&"boost") => {
                    r.boost = r.boost.max(n)
                }
                "m/s" => r.speed = r.speed.max(n),
                _ => r.unresolved.push(format!("{n} {unit}")),
            }
            continue;
        }
        match w {
            "nomad" => r.lander = true,
            "engineered" | "g5" => r.engineer = true,
            "build" | "me" | "a" | "an" | "the" | "to" | "my" | "for" | "and" | "with" | "on"
            | "it" | "this" | "take" | "give" | "please" | "fit" | "outfit" | "optimize"
            | "optimise" | "refit" | "current" | "ship" | "under" | "within" | "below"
            | "budget" | "of" | "at" | "least" | "minimum" | "min" | "max" | "maximum"
            | "highest" | "jump" | "range" | "laden" | "exploration" | "explorer" | "passenger"
            | "passengers" | "cargo" | "hauling" | "trading" | "trader" | "hauler" | "haul"
            | "speed" | "boost" | "shield" | "shields" | "strength" | "racing" => (),
            "equipment" | "lander" if prev == "nomad" => (),
            _ => r.unresolved.push(w.into()),
        }
    }
    if (line.contains("shield") || line.contains("strength")) && r.shield == 0. {
        r.unresolved
            .push("specify minimum shield strength in MJ".into());
    }
    if line.contains("boost") && r.role != Role::Boost && r.boost == 0. {
        r.unresolved.push("specify minimum boost in m/s".into());
    }
    if r.plain && r.engineer {
        r.unresolved.push("conflicting engineering requests".into());
    }
    if r.engineer && r.role != Role::Range {
        r.unresolved.push("engineering beyond FSD range".into());
    }
    if r.cargo > 0. && r.seats > 0. {
        r.unresolved
            .push("mixed freight and seating allocation".into());
    }
    if (line.contains("passenger") && r.role != Role::Passenger && r.seats == 0.)
        || (line.contains("cargo") && r.role != Role::Cargo && r.cargo == 0.)
        || (line.contains("speed") && r.role != Role::Speed && r.speed == 0.)
        || (line.contains("range") && r.role != Role::Range && r.range == 0. && r.laden == 0.)
    {
        r.unresolved
            .push("specify minimums for secondary roles".into());
    }
    if [" under ", " below ", " budget ", " within "]
        .iter()
        .any(|w| line.contains(w))
        && r.budget.is_none()
    {
        r.unresolved.push("missing credit ceiling".into());
    }
    if line.contains(" laden ") && r.laden == 0. {
        r.unresolved.push("specify a laden range in ly".into());
    }
    r.minimum = match r.role {
        Role::Passenger => r.seats.max(1.),
        Role::Cargo => r.cargo.max(1.),
        Role::Boost => r.boost.max(1.),
        Role::Speed => r.speed,
        Role::Range => r.range,
    };
    Some(r)
}
// Frontier Operations update, 2026-07-01. Restrict to the fitting catalog's
// vessel bays, excluding vehicle and SRV bays. Hull::fits checks host and slot.
fn nomad_bay(item: &str) -> bool {
    fit::module(item)
        .is_some_and(|m| matches!(m.grp.as_str(), "fh" | "fhmkii") && (5..=7).contains(&m.class))
}
fn module_name(item: &str) -> String {
    fit::module(item)
        .map(|m| m.display_name())
        .unwrap_or_else(|| "Unknown module".into())
}
fn component(slot: &str, item: &str) -> String {
    let label = slot_name(slot);
    let name = module_name(item);
    if name.to_lowercase().contains(&label.to_lowercase()) {
        name
    } else {
        format!("{label} · {name}")
    }
}
fn material_name(symbol: &str) -> String {
    nexus_data::materials::material(symbol)
        .map_or_else(|| symbol.to_string(), |m| m.name.to_string())
}
use nexus_data::outfitting::slot_display as slot_name;
mod order;
pub(crate) use order::itinerary::{Stop,trader_stops};
pub(crate) use order::{Order, PREFIX};
fn score(f: &Figures, r: Role) -> f64 {
    match r {
        Role::Range => f.max_range,
        Role::Cargo => f.cargo,
        Role::Passenger => f.passengers,
        Role::Boost => {
            if f.boost_available {
                f.boost
            } else {
                0.
            }
        }
        Role::Speed => f.speed,
    }
}
fn pad(c: char) -> u8 {
    match c {
        'S' => 1,
        'M' => 2,
        'L' => 3,
        _ => 4,
    }
}
struct Candidate {
    plan: Plan,
    fig: Figures,
    cost: f64,
    reserve: u64,
    journal_reserve: bool,
}
#[cfg(test)]
fn search(h: &Hull, base: &Plan, owned: bool, r: &Request) -> Vec<Candidate> {
    search_with_rebuy(h, base, owned, None, r)
}

fn search_with_rebuy(
    h: &Hull,
    base: &Plan,
    owned: bool,
    recorded: Option<i64>,
    r: &Request,
) -> Vec<Candidate> {
    search_with_storage(h,base,owned,recorded,r,&[])
}

fn search_with_storage(h:&Hull, base:&Plan, owned:bool, recorded:Option<i64>, r:&Request,
    storage:&[&nexus_model::fleet::StoredModuleInfo]) -> Vec<Candidate> {
    if !r.unresolved.is_empty() || pad(h.pad) > r.pad {
        return vec![];
    }
    let mut seed = base.clone();
    // Keep existing equipment. Fit only vacant optional slots and replace the selected core.
    let mut slots = h.slots.iter().collect::<Vec<_>>();
    slots.sort_by_key(|s| s.size);
    if r.lander && !seed.fitted.iter().any(|f| nomad_bay(&f.item)) {
        let bay = slots.iter().find_map(|s| {
            if seed.module_in(&s.name).is_some() {
                return None;
            }
            h.fits(s)
                .into_iter()
                .filter(|m| nomad_bay(&m.symbol))
                .min_by_key(|m| (m.grp != "fhmkii", m.class))
                .map(|m| (s, m))
        });
        if let Some((s, m)) = bay {
            seed.set(&s.name, Some(&m.symbol));
        } else {
            return vec![];
        }
    }
    // A minimum is not a request to fill every slot. Compare the original
    // capacity and each feasible expansion before applying budget and mass limits.
    let mut layouts = vec![seed.clone()];
    if matches!(r.role, Role::Cargo | Role::Passenger) || r.cargo > 0. || r.seats > 0. {
        for slot in slots.iter().rev().filter(|s| s.name.starts_with("Slot")) {
            if seed.module_in(&slot.name).is_some() {
                continue;
            }
            let metric = if r.role == Role::Cargo || r.cargo > 0. {
                "cargo"
            } else {
                "passengers"
            };
            if let Some(m) = h
                .fits(slot)
                .into_iter()
                .filter(|m| m.get(metric) > 0.)
                .max_by(|a, b| {
                    a.get(metric)
                        .total_cmp(&b.get(metric))
                        .then(b.cost.total_cmp(&a.cost))
                })
            {
                seed.set(&slot.name, Some(&m.symbol));
                layouts.push(seed.clone());
            }
        }
    }
    let mut plans = layouts.clone();
    let core = if matches!(r.role, Role::Speed | Role::Boost) {
        "MainEngines"
    } else {
        "FrameShiftDrive"
    };
    if let Some(slot) = h.slot(core) {
        for layout in layouts {
            for m in h.fits(slot) {
                let mut plan = layout.clone();
                if plan
                    .module_in(&slot.name)
                    .is_none_or(|old| old.item != m.symbol)
                {
                    plan.set(&slot.name, Some(&m.symbol));
                }
                if r.engineer
                    && nexus_data::engineering::blueprint_for(&m.symbol, "FSD_LongRange").is_some()
                {
                    if let Some(f) = plan.fitted.iter_mut().find(|f| f.slot == slot.name) {
                        let mut goal = Goal::new("FSD_LongRange", 5);
                        goal.experimental = f.experimental.clone();
                        f.goal = Some(goal);
                    }
                }
                if plan != layout {
                    plans.push(plan);
                }
            }
        }
    }
    // Branch from each core fit. Retain the unmodified alternative, including
    // any installed engineering. Only replace a distributor for a boost request.
    if r.boost > 0. || matches!(r.role, Role::Boost) {
        if let Some(slot) = h.slot("PowerDistributor") {
            let options = h.fits(slot);
            for i in 0..plans.len() {
                for part in options.iter().filter(|p| {
                    p.class == slot.size && matches!(p.rating, 'A' | 'D') && !p.pre_engineered
                }) {
                    let mut candidate = plans[i].clone();
                    if candidate
                        .module_in(&slot.name)
                        .is_none_or(|m| m.item != part.symbol)
                    {
                        candidate.set(&slot.name, Some(&part.symbol));
                        plans.push(candidate);
                    }
                }
            }
        }
    }
    if r.shield > 0. {
        for i in 0..plans.len() {
            let plan = &plans[i];
            let shield = plan.fitted.iter().find(|p| {
                fit::module(&p.item).is_some_and(|m| matches!(m.grp.as_str(), "sg" | "bsg" | "psg"))
            });
            let slot = if let Some(p) = shield {
                h.slot(&p.slot)
            } else {
                slots.iter().rev().copied().find(|s| {
                    s.name.starts_with("Slot")
                        && plan.module_in(&s.name).is_none()
                        && h.fits(s).iter().any(|m| m.grp == "sg")
                })
            };
            let Some(slot) = slot else { continue };
            for part in h.fits(slot).into_iter().filter(|p| {
                p.grp == "sg"
                    && p.class == slot.size
                    && matches!(p.rating, 'A' | 'D')
                    && !p.pre_engineered
            }) {
                let mut candidate = plans[i].clone();
                if candidate
                    .module_in(&slot.name)
                    .is_none_or(|m| m.item != part.symbol)
                {
                    candidate.set(&slot.name, Some(&part.symbol));
                    plans.push(candidate);
                }
            }
        }
    }
    if r.engineer {
        for i in 0..plans.len() {
            let Some(drive) = plans[i]
                .module_in("FrameShiftDrive")
                .filter(|m| m.goal.is_some())
            else {
                continue;
            };
            let effects = nexus_data::engineering::experimentals_for(&drive.item);
            for effect in effects {
                if !matches!(effect.name.as_str(), "Mass Manager" | "Deep Charge") {
                    continue;
                }
                let mut variant = plans[i].clone();
                if let Some(goal) = variant
                    .fitted
                    .iter_mut()
                    .find(|m| m.slot == "FrameShiftDrive")
                    .and_then(|m| m.goal.as_mut())
                {
                    if goal.experimental.as_ref() != Some(&effect.symbol) {
                        goal.experimental = Some(effect.symbol.clone());
                        plans.push(variant);
                    }
                }
            }
        }
    }
    let mut out = Vec::new();
    for plan in plans {
        let Some(f) = fit::figures(&plan) else {
            continue;
        };
        if !f.jump_available
            || f.speed <= 0.
            || f.power_deployed > f.power_generated
            || f.power_retracted > f.power_generated
            || f.thruster_limit
                .is_none_or(|limit| limit < f.full_payload_mass)
            || f.cargo < r.cargo
            || f.passengers < r.seats
            || f.laden_range < r.laden
            || f.max_range < r.range
            || score(&f, Role::Boost) < r.boost
            || f.shield.as_ref().map_or(0., |s| s.strength) < r.shield
            || f.speed < r.speed
            || r.plain
                && (plan.bulkheads_engineering.is_some()
                    || plan.fitted.iter().any(|m| {
                        m.engineering.is_some()
                            || fit::module(&m.item).is_some_and(|m| m.pre_engineered)
                    }))
            || r.engineer
                && plan
                    .module_in("FrameShiftDrive")
                    .is_none_or(|d| d.goal.is_none())
            || score(&f, r.role) < r.minimum
            || plan.fitted.iter().any(|m| fit::module(&m.item).is_none())
        {
            continue;
        }
        let cost = if owned {
            let mut stock=storage.to_vec();
            plan.fitted
                .iter()
                .filter(|m| base.module_in(&m.slot).is_none_or(|old| old.item != m.item))
                .filter(|m| take_stored(&mut stock,&m.item).is_none())
                .filter_map(|m| fit::module(&m.item))
                .map(|m| m.cost)
                .sum()
        } else {
            f.total_cost()
        };
        // Discounts and insurance terms are not recoverable from catalogue prices.
        // Only a completely unchanged owned loadout has a matching observed quote.
        let observed = recorded.filter(|n| *n > 0 && owned && &plan == base);
        let reserve = observed.map_or_else(|| f.rebuy().ceil() as u64, |n| n as u64);
        if !cost.is_finite() || r.budget.is_some_and(|b| cost.ceil() + reserve as f64 > b) {
            continue;
        }
        out.push(Candidate {
            plan,
            fig: f,
            cost: cost.abs(),
            reserve,
            journal_reserve: observed.is_some(),
        });
    }
    out.sort_by(|a, b| {
        score(&b.fig, r.role)
            .total_cmp(&score(&a.fig, r.role))
            .then(b.fig.laden_range.total_cmp(&a.fig.laden_range))
            .then(a.cost.total_cmp(&b.cost))
    });
    out
}
fn covered(c: &Candidate, credits: Option<i64>) -> bool {
    credits.and_then(|v| u64::try_from(v).ok()).is_some_and(|available|
        (c.cost.ceil() as u64).checked_add(c.reserve).is_some_and(|total| total <= available))
}

/// Only complete, reproducible journal fits can become tracked orders.
pub(crate) fn distributor_order(
    game: &nexus_model::GameState,
    blueprint: &str,
    effect: &str,
) -> Option<Draft> {
    let ship = game.fleet.current()?;
    let h = fit::hull(&ship.ship_type)?;
    let raw: serde_json::Value = serde_json::from_str(ship.loadout_json.as_deref()?).ok()?;
    if raw["ShipID"].as_u64() != Some(ship.id)
        || ship.rebuy <= 0
        || game.awaiting_loadout
        || raw["Modules"]
            .as_array()?
            .iter()
            .any(|m| !m["On"].is_boolean() || m["Priority"].as_u64().is_none_or(|n| n > 4))
    {
        return None;
    }
    let base = Plan::from_loadout(&raw)?;
    if base.hull != h.symbol || base.fitted.iter().any(|m| m.goal.is_some()) {
        return None;
    }
    let mut plan = base.clone();
    let part = plan
        .fitted
        .iter_mut()
        .find(|p| p.slot.eq_ignore_ascii_case("PowerDistributor"))?;
    let mut goal = Goal::new(blueprint, 5);
    goal.experimental = Some(effect.into());
    if fit::goal_figures(&part.item, &goal).is_empty() {
        return None;
    }
    part.goal = Some(goal);
    let fig = fit::figures(&plan)?;
    let best = Candidate {
        plan,
        fig,
        cost: 0.,
        reserve: ship.rebuy as u64,
        journal_reserve: true,
    };
    let mut d = Order::build_draft(
        h,
        Some(ship.id),
        &base,
        &best,
        None,
        false,
        "Keep installed equipment. Verify workshop access, gather remaining materials, then apply only missing distributor grades and Super Conduits.",
    );
    let order = d.fitting.as_ref()?;
    if !order.still_applicable(game) || order.remaining(Some(&base)).is_empty() {
        return None;
    }
    d.title = "Engineer the fitted power distributor".into();
    d.validate().ok()?;
    Some(d)
}

fn take_stored<'a>(
    stock: &mut Vec<&'a nexus_model::fleet::StoredModuleInfo>,
    item: &str,
) -> Option<&'a nexus_model::fleet::StoredModuleInfo> {
    let i = stock.iter().position(|m| {
        m.name.eq_ignore_ascii_case(item) && !m.hot && !m.in_transit && m.engineering.is_none()
    })?;
    Some(stock.remove(i))
}

pub fn answer(text: &str, model: &Model) -> Option<(String, Option<Draft>)> {
    let r = parse(text)?;
    let gs = model.verified_fid().and_then(|_| model.active())?;
    if !r.unresolved.is_empty() {
        return Some((
            format!(
                "Please clarify these unsupported or conflicting requirements before I suggest a fit — {}. Retained request “{}”. No constraints were relaxed.",
                r.unresolved.join(", "),
                text
            ),
            None,
        ));
    }
    let current = gs.fleet.current();
    let h = if r.current {
        current.and_then(|s| fit::hull(&s.ship_type))
    } else {
        r.hull
    };
    let Some(h) = h else {
        return Some((
            "Specify a hull from Fleet or request your current ship. I cannot verify this hull."
                .into(),
            None,
        ));
    };
    let owned = if r.current {
        current
    } else {
        let mut matches = gs.fleet.ships.values().filter(|s| s.ship_type == h.symbol);
        let first = matches.next();
        if matches.next().is_some() {
            return Some(("Multiple owned ships match. Select the intended ship and ask to refit your current ship.".into(),None));
        }
        first
    };
    let loadout = owned
        .and_then(|s| s.loadout_json.as_ref())
        .and_then(|v| serde_json::from_str(v).ok())
        .and_then(|v| Plan::from_loadout(&v))
        .filter(|p| p.hull == h.symbol);
    if r.current
        && (gs.awaiting_loadout
            || loadout.is_none()
            || current.is_none_or(|s| s.loadout_ts < gs.cmdr.last_login))
    {
        return Some(("Current loadout unverified. Open Outfitting in game to refresh equipment before refitting.".into(),None));
    }
    let missing_owned = owned.is_some() && loadout.is_none();
    let base = loadout.clone().unwrap_or_else(|| Plan::stock(h));
    let mut rows = vec![format!(
        "{} · {} pad · bundled fitting data {} · {}. {}",
        h.name,
        h.pad,
        env!("CARGO_PKG_VERSION"),
        if loadout.is_some() {
            "owned loadout"
        } else {
            "stock baseline"
        },
        if r.current {
            "Default objective is range unless a different role is specified."
        } else {
            ""
        }
    )];
    if missing_owned {
        rows.push("Owned ship loadout unavailable. Showing a stock illustration only. Refresh Outfitting aboard the ship before approval.".into());
    }
    if let Some(f) = fit::figures(&base) {
        rows.push(format!(
            "Baseline {:.1} ly max · {:.1} ly laden · {:.0} t cargo · {:.0} passengers · {:.0} m/s",
            f.max_range, f.laden_range, f.cargo, f.passengers, f.speed
        ));
    }
    if r.lander {
        rows.push("Nomad lander (lander01) · compatible vessel hangar Mk I or Mk II required. Frontier Operations update, 1 Jul 2026. Ship and slot eligibility from bundled fitting data. Verify vehicle stock and price separately.".into());
        if let Some(ship) = owned.filter(|s| !s.nomad_launch.is_zero()) {
            rows.push(format!("Personal journal · Nomad launched from this ship {}. Current vehicle stock unknown.",ship.nomad_launch.to_iso()));
        }
    }
    if r.engineer {
        rows.push("Engineering search compares G5 increased FSD range with compatible Mass Manager and Deep Charge alternatives. Verify engineer access before acquisition.".into());
    }
    rows.push(format!("Required minimums · {:.1} t cargo · {:.0} seats · {:.1} ly max · {:.1} ly laden · {:.0} m/s. Ceiling including rebuy {}.",r.cargo,r.seats,r.range,r.laden,r.speed,r.budget.map_or_else(||"unspecified".into(),|b|format!("{b:.0} Cr"))));
    rows.push(format!("Projection only · minimum boost {:.0} m/s · shield {:.0} MJ. Confirm installed modules in Fleet.",r.boost,r.shield));
    let stored_at=gs.fleet.stored_modules_updated;
    let current_stock=stored_at>gs.fitting_changed && stored_at>=gs.cmdr.last_login && stored_at<=gs.last_event;
    let market=gs.location.station.as_ref().filter(|s|gs.location.docked && s.market_id!=0).map(|s|s.market_id);
    let mut stock=gs.fleet.stored_modules.iter().filter(|m|current_stock && market.is_some() && m.market_id==market
        && loadout.is_some() && owned.is_some_and(|s|gs.aboard()==Some(s.id))).collect::<Vec<_>>();
    let mut candidates = search_with_storage(h, &base, loadout.is_some(), owned.map(|s| s.rebuy), &r,&stock);
    let credits=gs.trade_capital();
    // Stable partition keeps the role ranking within each affordability group.
    candidates.sort_by_key(|c| !covered(c,credits));
    for (i, c) in candidates.iter().take(3).enumerate() {
        let f = &c.fig;
        rows.push(format!(
            "{} · projected boost {} · shields {:.0} MJ",
            if covered(c,credits) {"Balance covers estimate"} else if credits.is_none() {"Balance unknown"} else {"Over available credits"},
            if f.boost_available {
                format!("{:.0} m/s", f.boost)
            } else {
                "unavailable".into()
            },
            f.shield.as_ref().map_or(0., |s| s.strength)
        ));
        let changes = c
            .plan
            .fitted
            .iter()
            .filter(|m| base.module_in(&m.slot) != Some(*m))
            .map(|m| {
                format!(
                    "{}{}",
                    component(&m.slot, &m.item),
                    m.goal
                        .as_ref()
                        .map(|g| format!(
                            " G5 increased range{}",
                            g.experimental
                                .as_deref()
                                .and_then(nexus_data::engineering::experimental)
                                .map(|e| format!(" + {}", e.name))
                                .unwrap_or_default()
                        ))
                        .unwrap_or_default()
                )
            })
            .collect::<Vec<_>>()
            .join(", ");
        rows.push(format!("{}. {} · {:.1}/{:.1} ly max/laden · {:.0} m/s · {:.0} t cargo · {:.0} passengers · {:.1}/{:.1} MW deployed · {:.1} t loaded · {:.0} Cr + {} Cr rebuy ({})",i+1,if changes.is_empty(){"Keep baseline"}else{&changes},f.max_range,f.laden_range,f.speed,f.cargo,f.passengers,f.power_deployed,f.power_generated,f.full_payload_mass,c.cost,c.reserve,if c.journal_reserve {"journal"}else{"catalogue estimate"}));
    }
    let Some(best) = candidates.first() else {
        rows.push("No verified fit in this search within the requested equipment, budget and physical limits.".into());
        return Some((rows.join("\n"), None));
    };
    for part in &best.plan.fitted {
        if base
            .module_in(&part.slot)
            .is_none_or(|old| old.item != part.item)
            && let Some(m) = fit::module(&part.item)
        {
            if take_stored(&mut stock,&part.item).is_some() {
                rows.push(format!("Retrieve {} from local storage. No purchase budgeted.",component(&part.slot,&part.item)));
                continue;
            }
            if let Some(other)=gs.fleet.stored_modules.iter().find(|s|s.name.eq_ignore_ascii_case(&part.item)) {
                rows.push(format!("Check stored {} in {} before buying. Verify transfer, modifications and availability. Estimate retains catalogue cost.",component(&part.slot,&part.item),other.system.as_deref().unwrap_or("an unverified system")));
                continue;
            }
            rows.push(format!(
                "Source {} · catalogue {:.0} Cr. Check Fleet → Where to buy for stock.",
                component(&part.slot, &part.item),
                m.cost
            ));
        }
    }
    let f = &best.fig;
    rows.push(format!("Projected distributor · ENG {:.1} MJ / {:.1} MJ per boost · WEP {:.1} MJ · plant heat {:.1}/s deployed · weapons {:.1}/s · hull heat capacity {:.1}.",f.engines_capacity,f.boost_energy,f.wep.capacity,f.heat.plant_deployed,f.heat.weapons,f.heat.capacity));
    for part in &best.plan.fitted {
        if let Some(g) = &part.goal
            && let Some(b) = nexus_data::engineering::blueprint_for(&part.item, &g.blueprint)
        {
            let providers = b
                .engineers_for_grade(g.grade)
                .map(|p| {
                    let eligible = gs.cmdr.unlocked_engineers().any(|e| {
                        e.name.eq_ignore_ascii_case(&p.engineer)
                            && e.rank.is_some_and(|rank| rank >= u32::from(g.grade))
                    });
                    format!(
                        "{} ({})",
                        p.engineer,
                        if eligible {
                            "rank recorded"
                        } else {
                            "check unlock and rank"
                        }
                    )
                })
                .collect::<Vec<_>>();
            rows.push(format!(
                "{} G{} · {}",
                b.name,
                g.grade,
                providers.join(", ")
            ));
        }
    }
    let order_draft=Order::draft(h,owned.map(|s|s.id),&base,best,&r,text);
    let materials=order_draft.fitting.as_ref().map(|o|o.remaining(loadout.as_ref())).unwrap_or_default();
    let mat = &gs.inventory.materials;
    if !materials.is_empty() {
        rows.push(format!(
            "Engineering · {} · confirm workshop access",
            materials
                .iter()
                .map(
                    |(s, n)| if mat.updated.is_zero() || mat.updated < gs.cmdr.last_login {
                        format!("{} need {n}, held unknown", material_name(s))
                    } else {
                        format!(
                            "{} short {}",
                            material_name(s),
                            (i64::from(*n) - mat.count(s)).max(0)
                        )
                    }
                )
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    let funded = covered(best,credits);
    rows.push(format!("Options ranked within the tested fits. Funds including rebuy {}. Verify availability, unlocks and transfer costs. No purchases performed.",if funded{"covered by recorded balance"}else{"insufficient or unknown"}));
    let has_change = best.plan != base || owned.is_none() || r.lander;
    let offer = (!missing_owned && funded && has_change && !(r.lander && r.budget.is_some()))
        .then_some(order_draft)
        .filter(|draft| draft.validate().is_ok());
    if r.lander && r.budget.is_some() {
        rows.push(
            "Vehicle price is unknown. I cannot verify the all-in ceiling or offer this fit."
                .into(),
        );
    }
    if offer.is_some() {
        rows.push("Review the proposed requirements before saving. Only later journal evidence can verify the fitted equipment.".into());
    }
    Some((rows.join("\n"), offer))
}
#[test]
fn distributor_uses_verified_order_and_requires_effect() {
    use nexus_journal::Timestamp;
    let mut game=nexus_model::GameState::default();
    let mut raw=Plan::stock(fit::hull("python").unwrap()).to_loadout();
    raw["ShipID"]=7.into();
    raw["Rebuy"]=1_000_000.into();
    let mut ship=nexus_model::fleet::Ship::new(7,"python");
    ship.rebuy=1_000_000;
    ship.loadout_ts=Timestamp(10);
    ship.loadout_json=Some(raw.to_string());
    game.fleet.current_ship_id=Some(7);
    game.fleet.ships.insert(7,ship);
    game.history.credit_samples.push((Timestamp(10),20_000_000));
    game.cmdr.credits=20_000_000;
    let bp="PowerDistributor_HighFrequency";
    let effect="special_powerdistributor_fast";
    let mut draft=distributor_order(&game,bp,effect).unwrap();
    let mut order=draft.fitting.take().unwrap();
    order.since=15;
    game.last_event=Timestamp(30);
    game.history.credit_observed_at=Timestamp(30);
    for (i,quality,experimental,expected) in [(20,0.5,effect,false),(21,1.0,"",false),(22,1.0,effect,true)] {
        let module=raw["Modules"].as_array_mut().unwrap().iter_mut().find(|m|m["Slot"].as_str().unwrap().eq_ignore_ascii_case("PowerDistributor")).unwrap();
        module["Engineering"]=serde_json::json!({"BlueprintName":bp,"Level":5,"Quality":quality,"ExperimentalEffect":experimental});
        let ship=game.fleet.current_mut().unwrap();
        ship.loadout_ts=Timestamp(i);
        ship.loadout_json=Some(raw.to_string());
        order.observe(&mut draft.steps,&game);
        assert_eq!(order.confirmed(&draft.steps,&game),expected,"{i} {:?}",draft.steps);
    }
    assert!(order.pending_workshops(&game).is_empty());
    assert!(distributor_order(&game,bp,effect).is_none());
}

#[test]
fn local_storage_is_allocated_once() {
    let mut module=nexus_model::fleet::StoredModuleInfo{name:"test".into(),..Default::default()};
    let mut stock=vec![&module];
    assert!(take_stored(&mut stock,"Test").is_some());
    assert!(take_stored(&mut stock,"Test").is_none());
    module.in_transit=true;
    assert!(take_stored(&mut vec![&module],"test").is_none());
}

#[test]
fn structured_requests_and_limits() {
    let r = parse(
        "Build me the highest engineered Caspian Explorer with max jump range and Nomad equipment",
    )
    .unwrap();
    let h = fit::hull("explorer_nx").unwrap();
    assert!(r.engineer && r.lander);
    assert_eq!(
        component("FrameShiftDrive", "int_hyperdrive_size5_class5")
            .matches("Frame Shift Drive")
            .count(),
        1
    );
    let plans = search(h, &Plan::stock(h), false, &r);
    assert!(
        !plans.is_empty(),
        "Caspian fit must include a compatible bay"
    );
    assert!(
        plans
            .iter()
            .all(|c| c.fig.power_generated >= c.fig.power_deployed)
    );
    assert!(
        parse("Take my current ship and optimize it.")
            .unwrap()
            .current
    );
    let h = fit::hull("python").unwrap();
    for q in [
        "Build a Python passenger ship for 6 passengers",
        "Build a Python for cargo on a medium pad with 50t",
    ] {
        let request = parse(q).unwrap();
        let options = search(h, &Plan::stock(h), false, &request);
        assert!(!options.is_empty(), "{q}");
        assert!(
            options
                .iter()
                .all(|c| score(&c.fig, request.role) >= request.minimum)
        );
    }
    assert!(
        search(
            h,
            &Plan::stock(h),
            false,
            &parse("Build a Python cargo ship on a small pad").unwrap()
        )
        .is_empty()
    );
    assert!(
        search(
            h,
            &Plan::stock(h),
            false,
            &parse("Build a Python for cargo under 1 million").unwrap()
        )
        .is_empty()
    );
    assert!(parse("Don't build a cargo ship").is_none());
}

#[test]
fn constraints_are_conjunctive_or_explicitly_unresolved() {
    let h = fit::hull("python").unwrap();
    let r=parse("Build a Python for 24 passengers with 12 ly laden range, at least 120 m/s on a medium pad under 140 million credits.").unwrap();
    assert!(r.unresolved.is_empty(), "{:?}", r.unresolved);
    assert_eq!(
        (r.seats, r.laden, r.speed, r.budget, r.pad),
        (24., 12., 120., Some(140_000_000.), 2)
    );
    let options = search(h, &Plan::stock(h), false, &r);
    assert!(!options.is_empty());
    assert!(options.iter().all(|c| c.fig.passengers >= 24.
        && c.fig.laden_range >= 12.
        && c.fig.speed >= 120.
        && c.cost + c.fig.rebuy() <= 140_000_000.));
    for q in [
        "Build a Python under 80m with max range and maximum speed",
        "Build a Python for cargo with minimum 50m",
        "Build a Python for 30 passengers with shields under 80m",
        "Build a Python for 30 passengers without weapons",
        "Build a Python for cargo and passengers",
        "Build a Python for cargo with 5A scoop",
        "Build a Python for speed under 20m and under 90m",
        "Build a Python for cargo on a small pad or medium pad",
    ] {
        let r = parse(q).unwrap();
        assert!(!r.unresolved.is_empty(), "{q}");
        assert!(search(h, &Plan::stock(h), false, &r).is_empty());
    }
    let r = parse("Build a Python for max jump range and at least 30 passengers").unwrap();
    assert!(r.role == Role::Range && r.seats == 30. && r.unresolved.is_empty());
    let r = parse("Build a Python for 30 passengers with 999 ly range").unwrap();
    assert!(search(h, &Plan::stock(h), false, &r).is_empty());
    let r = parse("Build a Python for speed with a minimum 100 m/s under 200m").unwrap();
    assert!(!search(h, &Plan::stock(h), false, &r).is_empty());
    assert!(nomad_bay("int_fighterbaymk2_size5_class1"));
    assert!(!nomad_bay("int_buggybay_size4_class2"));
}

#[test]
fn boost_and_shield_limits_are_physical_constraints() {
    let h = fit::hull("python").unwrap();
    let r = parse("Build a Python for maximum boost speed with 1 MJ shields").unwrap();
    let fits = search(h, &Plan::stock(h), false, &r);
    assert!(!fits.is_empty() && fits[0].fig.boost_available);
    assert!(
        fits.iter().any(|p| p.plan.module_in("PowerDistributor")
            != Plan::stock(h).module_in("PowerDistributor"))
    );
    assert!(fits.windows(2).all(|p| p[0].fig.boost >= p[1].fig.boost));
    for q in [
        "Build a Python for maximum boost with 999999 MJ shields",
        "Build a Python for maximum range with 5000 m/s boost",
    ] {
        assert!(search(h, &Plan::stock(h), false, &parse(q).unwrap()).is_empty());
    }
}

#[test]
fn capacity_minimum_preserves_partial_fits_and_readable_slots() {
    assert_eq!(slot_name("TinyHardpoint1"), "Utility 1");
    assert_eq!(slot_name("PowerPlant"), "Power Plant");
    assert_eq!(slot_name("Slot04_Size5"), "Optional 4 (size 5)");
    let h = fit::hull("python").unwrap();
    let r = parse("Build a Python for max jump range with at least 6 passengers").unwrap();
    let options = search(h, &Plan::stock(h), false, &r);
    assert!(options.iter().all(|c| c.fig.passengers >= 6.));
    assert!(
        options
            .iter()
            .any(|c| c.fig.passengers > options[0].fig.passengers)
    );
}

#[test]
fn recorded_rebuy_applies_only_to_unchanged_owned_equipment() {
    let h = fit::hull("python").unwrap();
    let base = Plan::stock(h);
    let mut r = parse("Optimize my current ship for range").unwrap();
    let options = search_with_rebuy(h, &base, true, Some(1200000), &r);
    assert!(
        options
            .iter()
            .any(|x| x.plan == base && x.journal_reserve && x.reserve == 1200000)
    );
    assert!(options.iter().any(|x| x.plan != base));
    let mut ranked=options.iter().collect::<Vec<_>>();
    ranked.sort_by_key(|c| !covered(c,Some(1200000)));
    assert!(covered(ranked[0],Some(1200000)));
    assert!(!covered(ranked[0],None));
    assert!(ranked.iter().any(|x|!covered(x,Some(1200000))));
    assert!(
        options
            .iter()
            .filter(|x| x.plan != base)
            .all(|x| !x.journal_reserve && x.reserve == x.fig.rebuy().ceil() as u64)
    );
    for (owned, quote) in [(false, Some(1200000)), (true, Some(0)), (true, None)] {
        let fits = search_with_rebuy(h, &base, owned, quote, &r);
        assert!(!fits.is_empty() && fits.iter().all(|x| !x.journal_reserve));
    }
    r.budget = Some(1200000.);
    assert!(
        search_with_rebuy(h, &base, true, Some(1200000), &r)
            .iter()
            .any(|x| x.plan == base)
    );
    assert!(
        !search_with_rebuy(h, &base, true, Some(1200001), &r)
            .iter()
            .any(|x| x.plan == base)
    );
}

#[cfg(test)]
pub(crate) fn fixture_order() -> (Draft, String) {
    let request =
        "Build a Python passenger ship for 24 passengers on a medium pad under 140 million";
    let r = parse(request).unwrap();
    let h = fit::hull("python").unwrap();
    let base = Plan::stock(h);
    let best = search(h, &base, false, &r).remove(0);
    let draft = Order::draft(h, None, &base, &best, &r, request);
    draft.validate().unwrap();
    (draft, best.plan.to_loadout().to_string())
}
