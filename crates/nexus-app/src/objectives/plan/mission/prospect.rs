//! Read-only, local projections. Keep scenario inputs out of approvals and hosted context.
use super::*;
use crate::objectives::goal::IncomeDomain as D;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Trip {
    pub(crate) domain: D,
    pub(crate) choice: Choice,
    pub(crate) detail: String,
    pub(crate) minutes: [u64; 2],
    pub(crate) net: Option<[i128; 2]>,
    pub(crate) hourly: Option<[i128; 2]>,
}

fn amount(n: i128) -> String {
    i64::try_from(n)
        .map(nexus_data::names::group_digits)
        .unwrap_or_else(|_| n.to_string())
}

impl Trip {
    pub(crate) fn brief(&self) -> String {
        let [lo, hi] = self.minutes;
        let income = match self.net.zip(self.hourly) {
            Some(([low, high], [a, b])) => format!(
                "Estimated net {}–{} Cr · {}–{} Cr/h",
                amount(low),
                amount(high),
                amount(a),
                amount(b)
            ),
            None => "Conditional · net unknown".into(),
        };
        let task = match &self.choice.provenance {
            Provenance::Trade { route: r } => {
                let number = nexus_data::names::group_unsigned;
                let work = if r.mining {
                    r.preparation()
                } else {
                    format!(
                        "Buy for {} Cr · margin {} Cr",
                        number(r.quoted_cost),
                        number(r.quoted_gross - r.quoted_cost)
                    )
                };
                format!(
                    "{} t {} · {} in {} to {} in {}. {work} · sale {} Cr",
                    r.tonnes,
                    r.commodity,
                    r.pickup.station,
                    r.pickup.system,
                    r.delivery.station,
                    r.delivery.system,
                    number(r.quoted_gross)
                )
            }
            _ => format!(
                "{} · {}",
                self.choice.destination(),
                if self.domain == D::Exobiology {
                    "Verify DSS, Artemis, sampler and Vista access"
                } else {
                    "Verify DSS and Cartographics access"
                }
            ),
        };
        format!(
            "{} · {lo}–{hi} min including preparation and sale. {income}. {task}.",
            self.domain.label()
        )
    }
}

#[derive(Debug)]
struct Projection {
    minutes: [u64; 2],
    operations: [i128; 2],
    net: [i128; 2],
    hourly: [i128; 2],
}

#[derive(Clone, Copy)]
enum Costs {
    Trip(u64),
    Limpets(u64, u64, nexus_journal::Timestamp),
    Hull(u64, usize),
    Maintenance(u64, usize),
}

fn project(
    cycle: [u64; 2],
    prep: [u64; 2],
    budget: Budget,
    costs: Costs,
    purchase: u64,
    funds: i128,
    intent: &IncomeIntent,
) -> Result<Projection, &'static str> {
    let [fast, slow] = [
        cycle[0].checked_add(prep[0]).ok_or("invalid duration")?,
        cycle[1].checked_add(prep[1]).ok_or("invalid duration")?,
    ];
    if cycle[0] == 0
        || cycle[0] > cycle[1]
        || prep[0] > prep[1]
        || fast > slow
        || slow > 525600
        || budget.net[0] > budget.net[1]
    {
        return Err("unusable time or value range");
    }
    if intent.minutes.is_some_and(|m| slow > u64::from(m)) {
        return Err("slower trip including preparation exceeds time limit");
    }
    let operations = match costs {
        Costs::Trip(n) | Costs::Hull(n, _) => [i128::from(n); 2],
        Costs::Limpets(count, price, _) => [i128::from(count.checked_mul(price).ok_or("limpet cost overflow")?); 2],
        Costs::Maintenance(rate, _) => {
            [fast, slow].map(|m| (i128::from(rate) * i128::from(m) + 59) / 60)
        }
    };
    let spend = i128::from(purchase) + i128::from(budget.fuel[1]) + operations[1];
    if spend > funds || intent.budget.is_some_and(|b| spend > i128::from(b)) {
        return Err("purchase, fuel and running costs exceed budget or funds after rebuy");
    }
    // Acquisition is already deducted from the trade margin. Evaluate both durations
    // for losses too, where a faster cycle can have the worse hourly outcome.
    let net = [budget.net[0] - operations[1], budget.net[1] - operations[0]];
    let rates = |v: i128| [fast, slow].map(|m| v * 60 / i128::from(m));
    let [a, b] = rates(net[0]);
    let [c, d] = rates(net[1]);
    Ok(Projection {
        minutes: [fast, slow],
        operations,
        net,
        hourly: [a.min(b), c.max(d)],
    })
}

fn domain(o: &Opportunity) -> Option<D> {
    match o.activity {
        OpportunityActivity::Trade => Some(D::Trading),
        OpportunityActivity::Mining => Some(D::Mining),
        OpportunityActivity::Map => Some(D::Exploration),
        OpportunityActivity::Sample | OpportunityActivity::Survey => Some(D::Exobiology),
        OpportunityActivity::Travel if o.id.starts_with("sample-travel/") => Some(D::Exobiology),
        OpportunityActivity::Travel if o.id.starts_with("travel/") => Some(D::Exploration),
        _ => None,
    }
}

fn preparation(d: D) -> [u64; 2] {
    match d {
        D::Mining => [5, 15],
        D::Exobiology => [4, 10],
        _ => [2, 6],
    }
}

fn gap(ours: [i128; 2], other: [i128; 2], window: bool) -> String {
    let unit = if window { "Cr" } else { "Cr/h" };
    if other[0] > ours[1] {
        format!(
            "Foregone earnings at least {} {unit} versus the leading alternative.",
            other[0] - ours[1]
        )
    } else if ours[0] > other[1] {
        format!(
            "Advantage at least {} {unit} over the next alternative.",
            ours[0] - other[1]
        )
    } else {
        if window {
            "Net estimates overlap. No clear advantage."
        } else {
            "Rates overlap. No clear advantage."
        }
        .into()
    }
}

impl Mission {
    pub(crate) fn prospects(
        &self,
        evidence: AssessmentEvidence<'_>,
        intent: &IncomeIntent,
        reserve: Option<u64>,
        selected: Option<D>,
        approved: bool,
    ) -> Vec<String> {
        let mut order = Vec::new();
        self.project_trips(
            evidence, intent, reserve, selected, approved, &mut order, &mut None,
        )
    }

    pub(crate) fn project_trips(
        &self,
        evidence: AssessmentEvidence<'_>,
        intent: &IncomeIntent,
        reserve: Option<u64>,
        selected: Option<D>,
        approved: bool,
        order: &mut Vec<Trip>,
        benchmark: &mut Option<i128>,
    ) -> Vec<String> {
        let Some(game) = evidence.game().filter(|_| evidence.verified_arrival()) else {
            return vec!["Forward estimates need a current journal arrival.".into()];
        };
        let choices = self.choices(&game.location.system);
        let offers = self.ranked_opportunities();
        let history = if reserve.is_some() || offers.is_empty() {
            Vec::new()
        } else {
            crate::objectives::comparison::overhead(game)
        };
        let mut lines = vec![format!(
            "Prospective trips from {} · conditional on completion and sale. Ranked by lower estimated {}. Preparation is a planning allowance for preflight and supplies. No refit or engineering assumed.",
            game.location.system,
            if intent.minutes.is_some() {
                "net per completed trip"
            } else {
                "net Cr/h"
            }
        )];
        let mut projections = std::collections::HashMap::new();
        let mut ranked = Vec::new();
        let mut gaps = Vec::new();
        let mut conditional = Vec::new();
        let now = Timestamp::now();
        for (d, hint) in [
            (
                D::Trading,
                "refresh both market quotes, free hold and capital",
            ),
            (
                D::Mining,
                "check laser, refinery, ring, recorded yield and buyer",
            ),
            (D::Exploration, "refresh mapping targets and DSS loadout"),
            (
                D::Exobiology,
                "refresh species leads and verify suit and sampler",
            ),
        ] {
            if !intent.allows(d) {
                continue;
            }
            let mut reason = format!("no eligible lead, {hint}");
            let mut best = None;
            let mut partial = None;
            for o in offers.iter().copied().filter(|o| domain(o) == Some(d)) {
                let mut evaluate = || {
                    let mut matches = choices
                        .iter()
                        .filter(|c| c.opportunity_id() == o.id && c.valid());
                    let choice = matches.next().ok_or("no current mission choice")?;
                    if matches.next().is_some() {
                        return Err("ambiguous choice, refresh targets");
                    }
                    let ship = evidence.mapping_ship().ok_or("refresh loadout")?;
                    if game.aboard() != Some(ship.id)
                        || game.fleet.left_at.is_some()
                        || game.location.in_srv
                        || game.location.in_fighter
                        || !intent.matches_ship(Some(ship))
                        || !(1.0..=1000.).contains(&ship.max_jump_range)
                    {
                        return Err("board the requested ship and confirm fitted jump range");
                    }
                    if ship.rebuy <= 0
                        || !evidence.current(game.history.credit_observed_at)
                        || game.history.credit_observed_at > game.last_event
                    {
                        return Err("refresh current balance and rebuy");
                    }
                    let funds = i128::from(game.trade_capital().ok_or("refresh balance")?)
                        - i128::from(ship.rebuy);
                    if d == D::Exobiology {
                        let gear = &game.inventory;
                        if evidence.current(gear.selected_suit_at)
                            && gear.selected_suit_at <= game.last_event
                            && let Some(suit) = gear
                                .current_suit_loadout
                                .and_then(|id| gear.suit_loadouts.get(&id))
                            && !suit.suit_name.is_empty()
                            && !["explorationsuit", "artemis"]
                                .iter()
                                .any(|name| suit.suit_name.to_ascii_lowercase().contains(name))
                        {
                            return Err("select an Artemis suit and verify the sampler");
                        }
                    }
                    let (purchase, at, source) = if let Some((route, _)) =
                        self.trades.iter().find(|(r, _)| r.key() == o.id)
                    {
                        let cargo = &game.inventory.cargo;
                        if !evidence.current(cargo.updated)
                            || cargo.updated > game.last_event
                            || i128::from(ship.cargo_capacity) - i128::from(cargo.total())
                                < i128::from(route.tonnes)
                        {
                            return Err("refresh free cargo capacity");
                        }
                        (route.quoted_cost, route.oldest_quote_at, "oldest quote")
                    } else {
                        if !ship.modules.iter().any(|m| {
                            m.on && m.health > 0.
                                && m.item
                                    .eq_ignore_ascii_case("int_detailedsurfacescanner_tiny")
                        }) {
                            return Err("verify enabled functional DSS");
                        }
                        let lead = self
                            .survey
                            .as_ref()
                            .and_then(|s| s.leads.iter().find(|l| l.opportunity().id == o.id))
                            .ok_or("travel and redemption time unknown")?;
                        (0, lead.source_time(), "search request")
                    };
                    let age = now
                        .0
                        .checked_sub(at.0)
                        .filter(|v| *v >= 0 && !at.is_zero())
                        .ok_or("source time unverified")?;
                    let e = self
                        .income_economics
                        .iter()
                        .find(|(key, _)| key == &o.id)
                        .map(|p| p.1)
                        .filter(|e| !e.held_inventory)
                        .ok_or("no comparable cycle")?;
                    let cycle = e.minutes.ok_or("travel or activity duration unknown")?;
                    let prep = preparation(d);
                    // Expose a comparison before unobserved expenses only if the
                    // known spend and the full time window fit. Never rank it as net.
                    if reserve.is_none()
                        && intent.budget.is_none()
                        && funds >= i128::from(purchase)
                        && e.budget
                            .is_none_or(|b| funds >= i128::from(purchase) + i128::from(b.fuel[1]))
                        && let Some([fast, slow]) = cycle[0]
                            .checked_add(prep[0])
                            .zip(cycle[1].checked_add(prep[1]))
                            .map(|(a, b)| [a, b])
                        && fast > 0
                        && fast <= slow
                        && intent.minutes.is_none_or(|m| slow <= u64::from(m))
                        && let Some([lo, hi]) = e.rate
                        && let Some((basis, _)) = self.hourly(&o.id)
                    {
                        let floor = u128::from(lo) * u128::from(cycle[1]) / u128::from(slow);
                        let ceiling = u128::from(hi) * u128::from(cycle[0]) / u128::from(fast);
                        let score = if intent.minutes.is_some() {
                            self.trades
                                .iter()
                                .find(|(r, _)| r.key() == o.id)
                                .map(|(r, _)| {
                                    u128::from(r.quoted_gross.saturating_sub(r.quoted_cost))
                                })
                                .unwrap_or_else(|| u128::from(lo) * u128::from(cycle[1]) / 60)
                        } else {
                            floor
                        };
                        if partial
                            .as_ref()
                            .is_none_or(|(prior, _, _): &(u128, String, &Choice)| score > *prior)
                        {
                            partial = Some((
                                score,
                                format!(
                                    "{} · {} · {source} {} · {fast}–{slow} min with preparation · {basis} {floor}–{ceiling} Cr/h before fuel and operating costs. Net unknown. {}. {}",
                                    o.destination,
                                    o.action.trim_end_matches('.'),
                                    at.to_iso(),
                                    o.outcome.trim_end_matches('.'),
                                    o.requires
                                ),
                                choice,
                            ));
                        }
                    }
                    let b = e
                        .budget
                        .ok_or("missing payout or fuel evidence, record jumps and refuelling")?;
                    let cost = if let Some(n) = reserve {
                        Costs::Trip(n)
                    } else if d == D::Mining
                        && let Some((at, unit)) = game.limpet_unit_cost()
                        && let Some(count) = self.trades.iter().find(|(r, _)| r.key() == o.id)
                            .and_then(|(r, _)| r.limpets).filter(|n| *n > 0)
                    {
                        Costs::Limpets(count, unit, at)
                    } else if d != D::Mining
                        && let Some((_, rate, n)) =
                            history.iter().find(|(activity, _, _)| *activity == d)
                    {
                        Costs::Maintenance(*rate, *n)
                    } else if let Some((amount, days)) =
                        crate::objectives::comparison::hull_allowance(game, d == D::Mining)
                    {
                        Costs::Hull(amount, days)
                    } else if d == D::Mining {
                        return Err("no recent limpet purchase on this ship, check supply costs");
                    } else {
                        return Err("running costs unknown, specify an operating reserve");
                    };
                    if partial
                        .as_ref()
                        .is_some_and(|(_, _, c)| c.opportunity_id() == o.id)
                    {
                        partial = None;
                    }
                    let p = project(cycle, prep, b, cost, purchase, funds, intent)?;
                    let basis = match cost {
                        Costs::Trip(_) => "commander allowance per trip".into(),
                        Costs::Limpets(count, unit, at) => format!(
                            "replacement allowance for {count} estimated limpets at {unit} Cr each from same-ship receipt {}, other expenses unknown", at.to_iso()
                        ),
                        Costs::Hull(_, days) => format!(
                            "conservative allowance per trip using highest recorded daily {} spend on this hull over {days} observed spending days in 30 journal days, other expenses unknown",
                            if d == D::Mining { "limpet" } else { "repair" }
                        ),
                        Costs::Maintenance(rate, n) => format!(
                            "repair/ammo proxy {rate} Cr/h from {n} single-activity sessions with expenses in last 30 journal days"
                        ),
                    };
                    let predicted = choice.collection().is_some_and(|c| c.predicted);
                    let confidence = if predicted {
                        "low, predicted species may be absent and payout zero"
                    } else if d == D::Exobiology {
                        "low, confirm Artemis suit, sampler and species on arrival"
                    } else if age >= 86400
                        || b.observations.unwrap_or_default() < 3
                        || d == D::Mining
                        || matches!(cost, Costs::Maintenance(_, 0..=2) | Costs::Hull(..))
                    {
                        "low, verify yield and costs"
                    } else {
                        "moderate, verify access and current quotes"
                    };
                    let fuel_basis = match b.observations {
                        None => "prior comparable collection trips".into(),
                        Some(0) => "fitted drive limit at paid price, no observed burn".into(),
                        Some(n) => format!("{n} same-ship jumps at last paid price"),
                    };
                    let detail = format!(
                        "{} · {} {} · Confidence {confidence}. {}–{} min prep + {}–{} min travel, work and sale = {}–{} min. Purchase {purchase} Cr, fuel {}–{} Cr ({fuel_basis}), operations {}–{} Cr ({basis}). Estimated net {}–{} Cr, {}–{} Cr/h. {}. {}.",
                        o.destination,
                        source,
                        at.to_iso(),
                        prep[0],
                        prep[1],
                        cycle[0],
                        cycle[1],
                        p.minutes[0],
                        p.minutes[1],
                        b.fuel[0],
                        b.fuel[1],
                        p.operations[0],
                        p.operations[1],
                        p.net[0],
                        p.net[1],
                        p.hourly[0],
                        p.hourly[1],
                        o.action.trim_end_matches('.'),
                        o.requires.trim_end_matches('.')
                    );
                    projections.insert(o.id.clone(), (p.minutes, p.net, p.hourly));
                    Ok((
                        if intent.minutes.is_some() {
                            p.net
                        } else {
                            p.hourly
                        },
                        detail,
                        choice,
                    ))
                };
                match evaluate() {
                    Ok(row)
                        if best.as_ref().is_none_or(
                            |(rates, _, _): &([i128; 2], String, &Choice)| row.0[0] > rates[0],
                        ) =>
                    {
                        best = Some(row)
                    }
                    Ok(_) => (),
                    Err(why) => reason = format!("{} · {why}", o.destination),
                }
            }
            if let Some((rate, detail, c)) = best {
                ranked.push((d, rate, detail, c));
            } else {
                if let Some((floor, detail, choice)) = partial {
                    conditional.push((d, floor, detail, choice));
                } else {
                    gaps.push(format!("{} · unranked, {reason}.", d.label()));
                }
            }
        }
        ranked.sort_by_key(|(_, rate, _, _)| std::cmp::Reverse(rate[0]));
        if let Some(minutes) = intent.minutes {
            lines.push(format!("Comparing one completed trip in {minutes} minutes by conservative net credits. No repeat sales assumed. Cr/h describes the trip itself."));
        }
        *benchmark = ranked.first().filter(|r| r.1[0] > 0).map(|r| r.1[1]);
        for (i, (d, rate, detail, choice)) in ranked.iter().enumerate() {
            let (minutes, net, hourly) = projections[&choice.opportunity_id()];
            order.push(Trip {
                domain: *d,
                choice: (*choice).clone(),
                detail: detail.clone(),
                minutes,
                net: Some(net),
                hourly: Some(hourly),
            });
            if i == 0 {
                lines.push(if ranked.iter().all(|(_,r,_,_)| r[1]<=0) {
                    "Even the best supported scenario has no upside. Refresh evidence before committing.".into()
                } else if rate[0] <= 0 {
                    "Every ranked trip risks a loss under the slower or higher-cost assumptions.".into()
                } else if ranked.len()==1 {
                    format!("{} is the only supported positive option. Other activities lack comparable evidence.",d.label())
                } else {
                    format!("Consider {} first. It has the highest conservative {} among these trips, including preflight and sale.",d.label(),if intent.minutes.is_some(){"net for this window"}else{"net rate"})
                });
            }
            let comparison = ranked
                .iter()
                .filter(|(x, _, _, _)| x != d)
                .map(|(_, r, _, _)| *r)
                .reduce(|a, b| [a[0].max(b[0]), a[1].max(b[1])])
                .map(|r| gap(*rate, r, intent.minutes.is_some()))
                .unwrap_or_default();
            lines.push(format!("{}. {} · {detail} {comparison}", i + 1, d.label()));
            if selected == Some(*d) && !approved {
                // Use fixed topics and public Codex entries only. References cannot
                // supply a quote, modify a projection or authorize an action.
                let topic = match d {
                    D::Trading => "Cargo Rack",
                    D::Mining => "Mining Laser",
                    D::Exploration => "Detailed Surface Scanner",
                    D::Exobiology => "Genetic Sampler",
                    D::Combat => unreachable!(),
                };
                if let Some(reference) = crate::archive::lookup(None, topic).first() {
                    lines.push(format!(
                        "Codex preflight reference only · {}",
                        reference.chars().take(360).collect::<String>()
                    ));
                }
                lines.push(format!("Proposed mission · {} · preview only. Confirm assumptions before approving this candidate. The operating allowance applies to this comparison only.",choice.destination()));
                lines.extend(
                    choice
                        .preview_steps()
                        .enumerate()
                        .map(|(n, s)| format!("Step {} · {s}", n + 1)),
                );
            }
        }
        if !conditional.is_empty() {
            lines.push("Conditional leads · running costs unknown or fuel unverified. Low confidence. Compare these separately from net rates.".into());
            conditional.sort_by_key(|(_, floor, _, _)| std::cmp::Reverse(*floor));
            if ranked.is_empty() {
                let (domain, score, _, _) = &conditional[0];
                let basis = if intent.minutes.is_some() {
                    "Cr before fuel and operations for one trip"
                } else {
                    "Cr/h before fuel and operations"
                };
                if *score > 0 {
                    *benchmark = i128::try_from(*score).ok();
                    lines.push(format!("Check {} first on a conditional basis at {score} {basis}. Unknown expenses could change the order. No verified net winner.",domain.label()));
                }
            }
            for (d, _, detail, choice) in conditional {
                let Some([lo, hi]) = self
                    .income_economics
                    .iter()
                    .find(|(id, _)| *id == choice.opportunity_id())
                    .and_then(|(_, e)| e.minutes)
                else {
                    continue;
                };
                let prep = preparation(d);
                order.push(Trip {
                    domain: d,
                    choice: choice.clone(),
                    detail: detail.clone(),
                    minutes: [lo + prep[0], hi + prep[1]],
                    net: None,
                    hourly: None,
                });
                lines.push(format!("{}. {} · {detail}", order.len(), d.label()));
                if selected == Some(d) && !approved {
                    lines.push(format!("Proposed mission · {} · preview only. Check missing expenses, range and funding before approval.",choice.destination()));
                    lines.extend(
                        choice
                            .preview_steps()
                            .enumerate()
                            .map(|(i, step)| format!("Step {} · {step}", i + 1)),
                    );
                }
            }
        }
        lines.extend(gaps);
        if selected.is_some() && !order.iter().any(|r| Some(r.domain) == selected) {
            lines.push(
                "No supported projection for the selected activity. No mission proposed.".into(),
            );
        }
        if !ranked.is_empty() {
            lines.push("Conditional estimates exclude unverified fees, losses and costs beyond the allowance. Opportunity cost compares the alternatives and is not deducted twice.".into());
        }
        if reserve.is_none() && order.is_empty() {
            lines.push("For a scenario including supplies and fees, append “with operating reserve N Cr” using your own per-trip estimate excluding purchase and fuel.".into());
        }
        lines
    }
}

#[test]
fn expenses_time_loss_and_opportunity_cost() {
    let mut intent = IncomeIntent::default();
    let fuel = Budget {
        fuel: [10, 30],
        net: [70, 90],
        hourly: [70, 180],
        observations: Some(2),
    };
    let run = |intent: &IncomeIntent, cost, funds| {
        project([28, 54], [2, 6], fuel, cost, 200, funds, intent)
    };
    let row = run(&intent, Costs::Trip(100), 330).unwrap();
    let supplied = run(&intent, Costs::Limpets(4, 25, nexus_journal::Timestamp(1)), 330).unwrap();
    assert_eq!(supplied.net, row.net);
    assert_eq!(supplied.operations, [100, 100]);
    assert!(run(&intent, Costs::Limpets(4, 25, nexus_journal::Timestamp(1)), 329).is_err());
    assert_eq!(row.net, [-30, -10]);
    assert_eq!(row.hourly, [-60, -10]);
    assert!(run(&intent, Costs::Trip(100), 329).is_err());
    assert_eq!(
        run(&intent, Costs::Maintenance(15, 1), 400)
            .unwrap()
            .operations,
        [8, 15]
    );
    assert!(gap(row.hourly, [10, 70], false).contains("20 Cr/h"));
    assert!(gap(row.hourly, [-20, 40], false).contains("overlap"));
    intent.minutes = Some(45);
    assert!(project([48, 122], [4, 10], fuel, Costs::Trip(1), 0, 400, &intent).is_err());
    assert!(project([20, 36], [4, 10], fuel, Costs::Trip(1), 0, 400, &intent).is_err());
    assert!(project([20, 35], [4, 10], fuel, Costs::Trip(1), 0, 400, &intent).is_ok());
    intent.minutes = Some(59);
    assert!(run(&intent, Costs::Trip(1), 400).is_err());
    intent.minutes = Some(60);
    intent.budget = Some(230);
    assert!(run(&intent, Costs::Trip(1), 400).is_err());
}

#[test]
fn four_domain_projection_and_selected_mission_are_read_only() {
    use crate::assistant::research::Report;
    use crate::objectives::{
        assessment::{AssessmentResult, Selection, assess},
        comparison::answer,
        tests::event,
    };
    use crate::pages::exobio::evidence::{colonia_fixture, colonia_income_searches};
    use serde_json::json;
    let (mut model, mut memory, mut searches) = colonia_fixture(false);
    let t = model.active().unwrap().location.last_arrival.0;
    event(
        &mut model,
        t + 1,
        "Loadout",
        r#"{"Ship":"sidewinder","ShipID":7,"CargoCapacity":20,"MaxJumpRange":20.0,"Rebuy":300,"Modules":[{"Slot":"SmallHardpoint1","Item":"Hpt_MiningLaser_Fixed_Small","On":true,"Health":1.0},{"Slot":"Slot01","Item":"Int_Refinery_Size2_Class1","On":true,"Health":1.0},{"Slot":"Slot02","Item":"Int_DetailedSurfaceScanner_Tiny","On":true,"Health":1.0}]}"#,
    );
    event(
        &mut model,
        t + 2,
        "Docked",
        r#"{"StarSystem":"Colonia","SystemAddress":12345,"StationName":"Fixture Port","MarketID":50}"#,
    );
    let game = model.active_mut().unwrap();
    game.inventory.cargo.updated = Timestamp(t + 2);
    game.fleet.measurements.refuel = Some((Timestamp(t + 2), 100, 10.));
    let drive = nexus_model::fleet::ShipModule {
        slot: "FrameShiftDrive".into(),
        item: "int_hyperdrive_size5_class5".into(),
        on: true,
        health: 1.,
        ..Default::default()
    };
    game.fleet.current_mut().unwrap().modules.push(drive);
    let cap = Fuel::capture(game)
        .unwrap()
        .trade(500, [5, 10], [0., 5.], 20.)
        .unwrap();
    assert!(cap.fuel[0] > 0 && cost_line(Some(cap)).contains("fitted drive"));
    game.fleet
        .current_mut()
        .unwrap()
        .modules
        .last_mut()
        .unwrap()
        .engineering = Some(Default::default());
    assert!(Fuel::capture(game).is_none());
    game.fleet
        .current_mut()
        .unwrap()
        .modules
        .last_mut()
        .unwrap()
        .engineering
        .as_mut()
        .unwrap()
        .modifiers
        .push(nexus_model::fleet::Modifier {
            label: "MaxFuelPerJump".into(),
            value: Some(4.25),
            ..Default::default()
        });
    let cap = Fuel::capture(game)
        .unwrap()
        .trade(500, [5, 10], [0., 5.], 20.)
        .unwrap();
    assert_eq!(cap.fuel, [43, 43]);
    game.history.jumps.push(nexus_model::history::JumpRecord {
        ts: Timestamp(t + 1),
        ship: Some(7),
        system: "Colonia".into(),
        address: 12345,
        pos: None,
        dist: 10.,
        fuel_used: 1.,
        carrier: false,
    });
    for start in [t - 4000, t - 2000] {
        game.mining.scope_session(
            Some(7),
            false,
            "Fixture Ring",
            Some("Fixture A Ring"),
            Timestamp(start),
        );
        let s = game.mining.session.as_mut().unwrap();
        s.prospected = 2;
        s.by_symbol.insert("platinum".into(), 2);
        s.last_activity = Timestamp(start + 600);
        game.mining.end_session();
    }
    memory.objectives[0].draft = crate::objectives::goal::interpret("Maximize income").unwrap();
    let original = memory.clone();
    let e = AssessmentEvidence::capture(&model, true);
    let snapshot = Some((&memory, 1));
    let AssessmentResult::Assessed(a) = assess(snapshot, Selection::Active, e) else {
        panic!()
    };
    let key = DecisionContext::income(&a, e).unwrap();
    let now = Timestamp::now().0 - 60;
    let mut report = Report::trade_fixture(&json!({
        "commodity":"Gold","commodity_symbol":"gold","tonnes":10,"hop_ly":4.0,
        "buy_at":{"station":"Fixture Port","system":"Colonia","system_address":12345,"market_id":50,
            "observed_unix":now,"stock":10,"price":100,"distance_ly":0.0,"age_hours":0.02},
        "sell_at":{"station":"Buyer Port","system":"Fixture Buyer","system_address":2,"market_id":70,
            "observed_unix":now,"demand":10,"price":250,"age_hours":0.02}
    }));
    report.mining=Report::mining_fixture(&json!({
        "commodity":"Platinum","commodity_symbol":"platinum",
        "hotspots":[{"ring":"Fixture A Ring","system":"Fixture Ring","system_address":10,"ring_type":"Metallic","distance_ly":4.0}],
        "best_sell_prices":[{"station":"Buyer Port","system":"Fixture Buyer","system_address":2,"market_id":70,
            "observed_unix":now,"demand":20,"price":200000,"distance_ly":5.0,"fleet_carrier":false}]
    })).mining;
    report.regional = colonia_income_searches(&model, None);
    searches.set_regional(Some((key.clone(), report.regional.clone())));
    searches.set_income_report(key, report);
    let e = e.with_searches(Some(&searches));
    let (missing, _) = answer("How can I maximize my income?", e, snapshot).unwrap();
    assert!(!missing.contains("Estimated net "));
    assert!(missing.contains("running costs unknown"), "{missing}");
    for activity in ["trade", "mining", "exploration", "exobiology"] {
        let (text, offer) = answer(
            &format!(
                "How can I maximize income and preview {activity} with operating reserve 100 Cr?"
            ),
            e,
            snapshot,
        )
        .unwrap();
        assert_eq!(text.matches("Estimated net ").count(), 4, "{text}");
        assert!(
            text.contains("Proposed mission") && text.contains("Step 2") && text.contains("1390"),
            "{text}"
        );
        assert!(offer.is_none());
    }
    for query in [
        "Compare income within 1 minute and preview trade with operating reserve 100 Cr",
        "Compare income without mining and preview mining with operating reserve 100 Cr",
        "Compare income and preview trade with operating reserve 0 Cr",
        "Compare income and preview trade with operating reserve 9000000000 Cr",
    ] {
        let (text, offer) = answer(query, e, snapshot).unwrap();
        assert!(!text.contains("Proposed mission"), "{text}");
        assert!(offer.is_none());
    }
    let game = model.active_mut().unwrap();
    game.history.ledger(
        Timestamp(t + 1),
        nexus_model::history::LedgerCategory::Ammo,
        -360,
        "Limpets",
    );
    game.history.ledger.last_mut().unwrap().ship = Some(7);
    let (automatic, _) = answer(
        "Compare income and preview mining",
        AssessmentEvidence::capture(&model, true).with_searches(Some(&searches)),
        snapshot,
    )
    .unwrap();
    assert!(
        automatic.contains("limpet spend")
            && automatic.contains("Proposed mission")
            && automatic.contains("refine 20 t Platinum")
            && automatic.contains("3999620")
            && automatic.contains("117–145 min"),
        "{automatic}"
    );
    let gear = &mut model.active_mut().unwrap().inventory;
    gear.selected_suit_at = Timestamp(t + 2);
    gear.current_suit_loadout = Some(2);
    gear.suit_loadouts.insert(
        2,
        nexus_model::inventory::SuitLoadoutInfo {
            suit_name: "TacticalSuit_Class1".into(),
            ..Default::default()
        },
    );
    let query = "Compare income and preview exobiology with operating reserve 100 Cr";
    let (text, _) = answer(
        query,
        AssessmentEvidence::capture(&model, true).with_searches(Some(&searches)),
        snapshot,
    )
    .unwrap();
    assert!(!text.contains("Proposed mission"), "{text}");
    let (offline, _) = answer(
        query,
        AssessmentEvidence::capture(&model, false).with_searches(Some(&searches)),
        snapshot,
    )
    .unwrap();
    assert!(!offline.contains("Estimated net ") && !offline.contains("Proposed mission"));
    assert_eq!(original, memory);
}
