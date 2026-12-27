//! Shared read-only fitting search for Ask and the fleet tool.
use crate::objectives::{Draft, Step};
use nexus_data::fitting::{self as fit, Figures, Goal, Hull, Plan};
use nexus_model::Model;
#[derive(Clone, Copy, PartialEq)]
enum Role {
    Range,
    Cargo,
    Passenger,
    Speed,
}
struct Request {
    role: Role,
    current: bool,
    pad: u8,
    budget: Option<f64>,
    minimum: f64,
    engineer: bool,
    lander: bool,
}
fn parse(text: &str) -> Option<Request> {
    let q = text.to_ascii_lowercase().replace(',', "");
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
        || ["don't", "do not", "never ", "cancel "]
            .iter()
            .any(|p| q.contains(p))
    {
        return None;
    }
    let role = if q.contains("passenger") {
        Role::Passenger
    } else if q.contains("cargo") || q.contains("haul") || q.contains("trader") {
        Role::Cargo
    } else if q.contains("speed") || q.contains("racing") {
        Role::Speed
    } else if q.contains("range") || q.contains("explor") || q.contains("current ship") {
        Role::Range
    } else {
        return None;
    };
    let tokens = q.split_whitespace().collect::<Vec<_>>();
    let mut budget = None;
    let mut minimum = 0.;
    for (i, w) in tokens.iter().enumerate() {
        let next = tokens.get(i + 1).copied().unwrap_or("");
        if let Ok(n) = w.trim_end_matches(['m', 't']).parse::<f64>() {
            if !n.is_finite() || n <= 0. {
                return None;
            }
            if w.ends_with('m') || next == "million" {
                budget = Some(n * 1e6)
            } else if next.starts_with("cr") {
                budget = Some(n)
            } else if w.ends_with('t')
                || ["tonnes", "tons", "t", "passengers", "ly", "m/s"].contains(&next)
            {
                minimum = n
            }
        }
    }
    Some(Request {
        role,
        budget,
        minimum,
        current: q.contains("current ship") || q.contains("my ship"),
        pad: if q.contains("small pad") {
            1
        } else if q.contains("medium pad") || q.contains("outpost") {
            2
        } else {
            3
        },
        engineer: q.contains("engineered")
            && !q.contains("unengineered")
            && !q.contains("no engineering"),
        lander: q.contains("nomad") || q.contains("lander"),
    })
}
fn score(f: &Figures, r: Role) -> f64 {
    match r {
        Role::Range => f.max_range,
        Role::Cargo => f.cargo,
        Role::Passenger => f.passengers,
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
}
fn search(h: &Hull, base: &Plan, owned: bool, r: &Request) -> Vec<Candidate> {
    if pad(h.pad) > r.pad {
        return vec![];
    }
    let mut seed = base.clone();
    // Keep existing equipment. Fit only vacant optional slots and replace the selected core.
    let mut slots = h.slots.iter().collect::<Vec<_>>();
    slots.sort_by_key(|s| s.size);
    if r.lander {
        let bay = slots.iter().find_map(|s| {
            if seed.module_in(&s.name).is_some() {
                return None;
            }
            h.fits(s)
                .into_iter()
                .find(|m| m.grp == "fhmkii")
                .map(|m| (s, m))
        });
        if let Some((s, m)) = bay {
            seed.set(&s.name, Some(&m.symbol));
        } else {
            return vec![];
        }
    }
    if matches!(r.role, Role::Cargo | Role::Passenger) {
        for slot in slots.iter().rev().filter(|s| s.name.starts_with("Slot")) {
            if seed.module_in(&slot.name).is_some() {
                continue;
            }
            let metric = if r.role == Role::Cargo {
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
            }
        }
    }
    let mut plans = vec![seed.clone()];
    let core = if r.role == Role::Speed {
        "MainEngines"
    } else {
        "FrameShiftDrive"
    };
    if let Some(slot) = h.slot(core) {
        for m in h.fits(slot) {
            let mut plan = seed.clone();
            plan.set(&slot.name, Some(&m.symbol));
            if r.engineer
                && nexus_data::engineering::blueprint_for(&m.symbol, "FSD_LongRange").is_some()
            {
                if let Some(f) = plan.fitted.iter_mut().find(|f| f.slot == slot.name) {
                    f.goal = Some(Goal::new("FSD_LongRange", 5));
                }
            }
            if !plans.contains(&plan) {
                plans.push(plan);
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
            || score(&f, r.role) < r.minimum
            || plan.fitted.iter().any(|m| fit::module(&m.item).is_none())
        {
            continue;
        }
        let cost = if owned {
            plan.fitted
                .iter()
                .filter(|m| base.module_in(&m.slot).is_none_or(|old| old.item != m.item))
                .filter_map(|m| fit::module(&m.item))
                .map(|m| m.cost)
                .sum()
        } else {
            f.total_cost()
        };
        if !cost.is_finite() || r.budget.is_some_and(|b| cost + f.rebuy() > b) {
            continue;
        }
        out.push(Candidate { plan, fig: f, cost });
    }
    out.sort_by(|a, b| {
        score(&b.fig, r.role)
            .total_cmp(&score(&a.fig, r.role))
            .then(b.fig.laden_range.total_cmp(&a.fig.laden_range))
            .then(a.cost.total_cmp(&b.cost))
    });
    out
}
pub fn answer(text: &str, model: &Model) -> Option<(String, Option<Draft>)> {
    let r = parse(text)?;
    let gs = model.verified_fid().and_then(|_| model.active())?;
    let q = text.to_ascii_lowercase();
    let current = gs.fleet.current();
    let h = if r.current {
        current.and_then(|s| fit::hull(&s.ship_type))
    } else {
        fit::hulls()
            .iter()
            .filter(|h| q.contains(&h.name.to_lowercase()))
            .max_by_key(|h| h.name.len())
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
        gs.fleet.ships.values().find(|s| s.ship_type == h.symbol)
    };
    let loadout = owned
        .and_then(|s| s.loadout_json.as_ref())
        .and_then(|v| serde_json::from_str(v).ok())
        .and_then(|v| Plan::from_loadout(&v))
        .filter(|p| p.hull == h.symbol);
    if r.current && (loadout.is_none() || current.is_none_or(|s| s.loadout_ts < gs.cmdr.last_login))
    {
        return Some(("Current loadout unverified. Open Outfitting in game to refresh equipment before refitting.".into(),None));
    }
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
    if let Some(f) = fit::figures(&base) {
        rows.push(format!(
            "Baseline {:.1} ly max · {:.1} ly laden · {:.0} t cargo · {:.0} passengers · {:.0} m/s",
            f.max_range, f.laden_range, f.cargo, f.passengers, f.speed
        ));
    }
    if r.lander {
        rows.push(format!("Nomad lander requested. Mk II vessel hangar support {}. Lander equipment, stock and compatibility need confirmation.",h.vessel_hangars_mk2));
    }
    let candidates = search(h, &base, loadout.is_some(), &r);
    for (i, c) in candidates.iter().take(3).enumerate() {
        let f = &c.fig;
        let changes = c
            .plan
            .fitted
            .iter()
            .filter(|m| base.module_in(&m.slot) != Some(*m))
            .map(|m| {
                format!(
                    "{} {}{}",
                    m.slot,
                    m.item,
                    if m.goal.is_some() {
                        " G5 increased range"
                    } else {
                        ""
                    }
                )
            })
            .collect::<Vec<_>>()
            .join(", ");
        rows.push(format!("{}. {} · {:.1}/{:.1} ly max/laden · {:.0} m/s · {:.0} t cargo · {:.0} passengers · {:.1}/{:.1} MW deployed · {:.1} t loaded · {:.0} Cr + {:.0} rebuy",i+1,if changes.is_empty(){"Keep baseline"}else{&changes},f.max_range,f.laden_range,f.speed,f.cargo,f.passengers,f.power_deployed,f.power_generated,f.full_payload_mass,c.cost,f.rebuy()));
    }
    let Some(best) = candidates.first() else {
        rows.push("No verified fit in this search within the requested equipment, budget and physical limits.".into());
        return Some((rows.join("\n"), None));
    };
    let materials = fit::goal_materials(&best.plan);
    let mat = &gs.inventory.materials;
    if !materials.is_empty() {
        rows.push(format!(
            "Engineering · {} · engineer access unverified",
            materials
                .iter()
                .map(
                    |(s, n)| if mat.updated.is_zero() || mat.updated < gs.cmdr.last_login {
                        format!("{s} need {n}, held unknown")
                    } else {
                        format!("{s} short {}", (i64::from(*n) - mat.count(s)).max(0))
                    }
                )
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    let funded = gs
        .trade_capital()
        .is_some_and(|n| n as f64 >= best.cost + best.fig.rebuy());
    rows.push(format!("Options ranked within the tested fits. Funds including rebuy {}. Verify availability, unlocks and transfer costs. No purchases performed.",if funded{"covered by recorded balance"}else{"insufficient or unknown"}));
    let changes = best
        .plan
        .fitted
        .iter()
        .filter(|m| base.module_in(&m.slot) != Some(*m))
        .map(|m| Step {
            text: format!(
                "Check {} for {}{}",
                m.item,
                m.slot,
                if m.goal.is_some() { " G5 range" } else { "" }
            ),
            milestone: false,
            done: false,
        })
        .collect::<Vec<_>>();
    let draft = Draft {
        title: format!("Review {} fitting", h.name),
        description: text.to_owned(),
        constraints: format!(
            "Verify modules and reserve {:.0} Cr rebuy before refitting. Manual confirmation.",
            best.fig.rebuy()
        ),
        steps: changes,
        ..Default::default()
    };
    let offer = (funded && !r.lander && !draft.steps.is_empty() && draft.validate().is_ok())
        .then_some(draft);
    Some((rows.join("\n"), offer))
}
#[test]
fn structured_requests_and_limits() {
    let r = parse(
        "Build me the highest engineered Caspian Explorer with max jump range and Nomad equipment",
    )
    .unwrap();
    let h = fit::hull("explorer_nx").unwrap();
    assert!(r.engineer && r.lander);
    let plans = search(h, &Plan::stock(h), false, &r);
    assert!(!plans.is_empty(), "Caspian fit must include a compatible bay");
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
