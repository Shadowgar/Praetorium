//! Compare recorded cash flows over whole play spans. No allocation of shared costs
//! across mixed sessions, no inference of current rates or sale inventory basis.
use super::{
    Criterion, Draft,
    goal::{IncomeDomain as Domain, IncomeIntent},
};
use nexus_model::{
    GameState,
    history::{History, LedgerCategory as Cat},
};

#[derive(Default, Debug)]
struct Cash {
    income: i128,
    acquisition: i128,
    travel: i128,
    fuel: i128,
    operating: i128,
    seconds: i128,
    sessions: usize,
}
impl Cash {
    fn net(&self) -> i128 {
        self.income - self.acquisition - self.travel - self.fuel - self.operating
    }
    fn rate(&self) -> Option<i128> {
        (self.net() * 3600).checked_div(self.seconds)
    }
}
fn domain(c: Cat) -> Option<Domain> {
    Some(match c {
        Cat::Mining => Domain::Mining,
        Cat::Trade => Domain::Trading,
        Cat::CombatBonds | Cat::Bounties => Domain::Combat,
        Cat::Exploration => Domain::Exploration,
        Cat::Exobiology => Domain::Exobiology,
        _ => return None,
    })
}
fn sample(history: &History, limit: Option<u32>, since: i64) -> Vec<(Domain, Cash)> {
    let mut result = Domain::ALL.map(|d| (d, Cash::default()));
    let mut entries = history
        .ledger
        .iter()
        .filter(|e| e.ts.0 >= since && e.category != Cat::Transfer && e.amount != 0)
        .collect::<Vec<_>>();
    entries.sort_by_key(|e| e.ts);
    let mut spans = history
        .play
        .iter()
        .filter(|s| s.start.0 >= since && s.end > s.start)
        .collect::<Vec<_>>();
    spans.sort_by_key(|s| s.start);
    let mut furthest = None;
    for (i, s) in spans.iter().enumerate() {
        let overlap = furthest.is_some_and(|end| end >= s.start)
            || spans.get(i + 1).is_some_and(|n| n.start <= s.end);
        furthest = Some(furthest.map_or(s.end, |end| std::cmp::max(end, s.end)));
        let seconds = i128::from(s.end.0) - i128::from(s.start.0);
        if overlap || limit.is_some_and(|m| seconds > i128::from(m) * 60) {
            continue;
        }
        let rows = &entries[entries.partition_point(|e| e.ts < s.start)
            ..entries.partition_point(|e| e.ts <= s.end)];
        let Some(d) = rows
            .iter()
            .find(|e| e.amount > 0)
            .and_then(|e| domain(e.category))
        else {
            continue;
        };
        if rows.iter().any(|e| {
            (e.amount > 0 && domain(e.category) != Some(d))
                || domain(e.category).is_some_and(|x| x != d)
        }) {
            continue;
        }
        let sum = &mut result.iter_mut().find(|r| r.0 == d).unwrap().1;
        sum.seconds += seconds;
        sum.sessions += 1;
        for e in rows {
            let n = i128::from(e.amount);
            if n > 0 {
                sum.income += n;
                continue;
            }
            match e.category {
                Cat::Fuel => sum.fuel -= n,
                Cat::Taxi => sum.travel -= n,
                Cat::Ships | Cat::Trade | Cat::Outfitting | Cat::Materials => sum.acquisition -= n,
                _ => sum.operating -= n,
            }
        }
    }
    result.sort_by_key(|(_, s)| std::cmp::Reverse(s.rate()));
    result.into()
}

pub(crate) fn recorded(game: &GameState, since: i64, filter: &IncomeIntent) -> Vec<String> {
    let rows = sample(&game.history, filter.minutes, since);
    let best = rows
        .iter()
        .filter(|(d, _)| filter.allows(*d))
        .find_map(|(_, c)| c.rate());
    rows.into_iter().filter(|(d,_)|filter.allows(*d)).map(|(d,c)|{
        let next=match d{
            Domain::Mining=>"Mining → verify hotspots, refinery and tools",
            Domain::Trading=>"Market → compare margins and cargo capacity",
            Domain::Exobiology=>"Exobiology → check signals, suit and Vista return",
            Domain::Exploration=>"Exploration → inspect unmapped bodies and DSS",
            Domain::Combat=>"Combat → check loadout, rebuy and bounty claims"
        };
        let evidence=if let Some(rate)=c.rate(){
            format!("{} session{} / {} s · gross {} less acquisition {}, taxi {}, fuel {}, other {} = {} Cr net · {} Cr/h · gap to best {} Cr/h",
                c.sessions,if c.sessions==1{""}else{"s"},c.seconds,c.income,c.acquisition,c.travel,c.fuel,c.operating,c.net(),rate,best.unwrap()-rate)
        } else {"no comparable receipts and elapsed time".into()};
        let ship=game.fleet.current().filter(|s|!game.awaiting_loadout && !s.loadout_ts.is_zero() && s.loadout_ts>=game.cmdr.last_login);
        let powered=|item:&str|ship.is_some_and(|s|s.modules.iter().any(|m|m.on && m.item.to_ascii_lowercase().contains(item)));
        let equipment=match d {
            Domain::Mining if powered("refinery") && powered("mininglaser")=>"laser and refinery on",
            Domain::Trading if ship.is_some_and(|s|s.cargo_capacity>0)=>"cargo capacity recorded, verify free space",
            Domain::Exploration if powered("detailedsurfacescanner")=>"DSS on",
            Domain::Exobiology if game.inventory.current_suit_loadout.and_then(|id|game.inventory.suit_loadouts.get(&id))
                .is_some_and(|s|s.suit_name.to_ascii_lowercase().contains("explorationsuit")) && game.inventory.selected_suit_at>=game.cmdr.last_login && !game.inventory.selected_suit_at.is_zero()=>"Artemis selection recorded",
            Domain::Combat if ship.is_some_and(|s|s.rebuy>0 && game.trade_capital().is_some_and(|n|n>=s.rebuy))=>"recorded rebuy covered, check weapons",
            _=>"readiness unverified"
        };
        format!("{next} · {equipment} · {evidence}")
    }).collect()
}

pub(crate) const BASIS: &str = "Journal cash flow by sole recorded income activity. Includes travel time and recorded expenses. Mixed proceeds and transfers excluded. Unsold stock, prior costs, missing records and future rates remain unverified.";

// Narrow an existing request by intersection. Adding another "only" clause
// would widen its domain list because the goal parser unions alternatives.
fn constrained(saved: &Draft, request: &Draft) -> Option<Draft> {
    let prior = IncomeIntent::from_draft(saved)?;
    let extra = IncomeIntent::from_draft(request)?;
    let mut out = saved.clone();
    let mut add = |s: String| {
        if !out.constraints.is_empty() {
            out.constraints.push_str(". ");
        }
        out.constraints.push_str(&s);
    };
    for d in Domain::ALL {
        if prior.allows(d) && !extra.allows(d) {
            add(format!("no {}", d.label()));
        }
    }
    if let Some(n) = extra.minutes
        && prior.minutes.is_none_or(|m| n < m)
    {
        add(format!("within {n} minutes"));
    }
    if let Some((ly, None)) = extra.radius
        && prior.radius.as_ref() != Some(&(ly, None))
    {
        if prior.stay_in.is_some() || prior.radius.is_some() {
            return None;
        }
        add(format!("within {ly} ly"));
    }
    let final_intent = IncomeIntent::from_draft(&out)?;
    if !final_intent.unresolved.is_empty()
        || out.validate().is_err()
        || !Domain::ALL.into_iter().any(|d| final_intent.allows(d))
        || Domain::ALL
            .into_iter()
            .any(|d| final_intent.allows(d) != (prior.allows(d) && extra.allows(d)))
    {
        return None;
    }
    Some(out)
}

pub(crate) fn answer(
    question: &str,
    evidence: super::assessment::AssessmentEvidence<'_>,
    snapshot: Option<(&super::Memory, i64)>,
) -> Option<(String, Option<Draft>)> {
    use super::{
        assessment::{AssessmentResult, Selection, assess},
        plan::PlanInput,
    };
    let game = evidence.game()?;
    let q = question
        .trim()
        .trim_end_matches(['.', '?', '!'])
        .to_ascii_lowercase();
    let body = q.strip_prefix("please ").unwrap_or(&q);
    let text = body
        .strip_prefix("compare ")
        .or_else(|| body.strip_prefix("rank "))
        .or_else(|| body.strip_prefix("replan my income objective "))?;
    let replanning = body.starts_with("replan my income objective ");
    let mut domains = Vec::new();
    let mut restrictions = Vec::new();
    let mut proposal = false;
    let mut terms = text
        .replace([',', ';'], " ")
        .replace("credits per hour", "cr/h")
        .replace("versus", "and");
    for phrase in [
        "propose a mission",
        "propose an objective",
        "draft a mission",
        "suggest a mission",
    ] {
        if terms.contains(phrase) {
            proposal = true;
            terms = terms.replace(phrase, " ");
        }
    }
    let mut words = terms.split_whitespace();
    let mut excluding = false;
    let mut unknown = vec![];
    while let Some(w) = words.next() {
        if let Some(d) = Domain::ALL.into_iter().find(|d| d.mentioned(w)) {
            if excluding {
                restrictions.push(format!("no {}", d.label()))
            } else {
                domains.push(d.label())
            }
            continue;
        }
        match w {
            "within" | "under" => {
                let (n, unit) = (words.next()?, words.next()?);
                restrictions.push(format!("within {n} {unit}"));
            }
            "no" | "without" | "exclude" | "avoid" => {
                excluding = true;
                restrictions.push(format!("no {}", words.next()?))
            }
            "all" | "my" | "the" | "best" | "activities" | "income" | "and" | "vs" | "or"
            | "for" | "by" | "net" | "profit" | "cr/h" | "then" | "options" | "hourly"
            | "earnings" | "prospective" | "current" | "now" | "next" => (),
            _ => unknown.push(w),
        }
    }
    if !unknown.is_empty()
        && !proposal
        && !["income", "activities", "cr/h", "earnings", "profit"]
            .iter()
            .any(|s| terms.contains(s))
    {
        return None;
    }
    if !replanning
        && domains.is_empty()
        && !["income", "activities", "cr/h", "earnings"]
            .iter()
            .any(|s| terms.contains(s))
    {
        return None;
    }
    if !domains.is_empty() {
        restrictions.push(format!("Only {}", domains.join(" or ")))
    }
    let draft = Draft {
        title: "Compare income opportunities".into(),
        description: "Review current opportunities before choosing a mission.".into(),
        constraints: restrictions.join(". "),
        criterion: Criterion::OngoingIncome,
        ..Default::default()
    };
    let intent = IncomeIntent::from_draft(&draft)?;
    if !unknown.is_empty()
        || !intent.unresolved.is_empty()
        || draft.validate().is_err()
        || !Domain::ALL.iter().any(|d| intent.allows(*d))
    {
        return Some((
            format!(
                "Clarify the activity list, exclusions and session duration in “{question}”. No constraints were dropped and no objective was proposed."
            ),
            None,
        ));
    }
    let active = snapshot
        .and_then(|(m, _)| m.objective(m.active?))
        .filter(|o| super::goal::researches_income(&o.draft));
    if replanning && active.is_none() {
        return Some((
            "No active income objective to revise. Open Objectives to select one.".into(),
            None,
        ));
    }
    let mut review = super::Memory::default();
    let mut revision = 0;
    let mut source = "Independent preview";
    let draft = if let Some(obj) = active {
        let Some(combined) = constrained(&obj.draft, &draft) else {
            return Some(("These conditions conflict with the active income objective or need clarification. Review the saved constraints in Objectives. Nothing changed.".into(),None));
        };
        let (memory, rev) = snapshot?;
        revision = rev;
        review = memory.clone();
        review.objective_mut(obj.id).ok()?.draft = combined.clone();
        source = "Active objective preview";
        if memory.has_current_mission(obj.id) {
            return Some((
                format!(
                    "{} already has an approved mission. Review its progress and recovery options in Objectives before replacing it. Saved constraints retained · {}",
                    combined.title, combined.constraints
                ),
                None,
            ));
        }
        combined
    } else {
        // Never attach research for a saved objective to this unsaved preview.
        review.active = Some(
            review
                .create(game.last_event, draft.clone(), super::Author::Commander)
                .ok()?,
        );
        draft
    };
    let intent = IncomeIntent::from_draft(&draft)?;
    let evidence = if active.is_some() {
        evidence
    } else {
        evidence.with_searches(None)
    };
    let mut lines = vec![format!(
        "{source} · {} · {}. No changes made.",
        draft.title,
        if draft.constraints.is_empty() {
            "no added restrictions"
        } else {
            &draft.constraints
        }
    )];
    if let AssessmentResult::Assessed(check) =
        assess(Some((&review, revision)), Selection::Active, evidence)
        && let Some(mission) = PlanInput::mission_for(&check, evidence)
        && !mission.ranked_opportunities().is_empty()
    {
        lines.push("Conditional candidates from current evidence. Confirm access, costs and travel before accepting.".into());
        for o in mission.ranked_opportunities().into_iter().take(5) {
            lines.push(format!("{} {}", o.line(), mission.comparison_line(o)));
        }
    } else {
        lines.push(if !evidence.verified_arrival(){"Current location unverified. Refresh the journal arrival before choosing a route."}
            else{"No current candidate meets the evidence and constraint checks. Review candidates on Dashboard after refreshing local observations and quotes."}.into());
    }
    if let Some(ship) = evidence.mapping_ship() {
        let cargo = &game.inventory.cargo;
        let free = if evidence.current(cargo.updated) && cargo.updated <= game.last_event {
            (i64::from(ship.cargo_capacity) - cargo.total())
                .max(0)
                .to_string()
        } else {
            "unknown".into()
        };
        let spend = game
            .trade_capital()
            .filter(|_| ship.rebuy > 0 && evidence.current(game.history.credit_observed_at))
            .map_or_else(|| "unknown".into(), |v| format!("{} Cr", v - ship.rebuy));
        lines.push(format!("Free hold {free} t · funds after recorded rebuy {spend}. Check materials in Fleet before assuming a refit."));
    }
    if intent.allows(Domain::Combat) {
        lines.push("Combat · verify weapons, local targets and rebuy in Combat. Future vouchers and repair costs unknown.".into());
    }
    if intent.radius.is_none() && intent.stay_in.is_none() {
        lines.push(BASIS.into());
        lines.extend(recorded(game, 0, &intent));
    } else {
        lines.push(
            "Session history cannot establish the requested area. Historical ranking omitted."
                .into(),
        );
    }
    if let Some(s) = game.fleet.current().filter(|s| {
        !game.awaiting_loadout && s.loadout_ts >= game.cmdr.last_login && !s.loadout_ts.is_zero()
    }) {
        lines.push(format!("Last loadout · {} · {} t capacity · {} engineered modules · recorded rebuy {} Cr. Check activity equipment and current availability before departure.",s.type_name,s.cargo_capacity,s.engineered_modules(),s.rebuy));
    } else {
        lines.push("Refresh the ship loadout before relying on equipment eligibility.".into())
    }
    if let Some(obj) = active {
        if proposal && obj.draft != draft && !replanning {
            lines.push("Review a separate, more restricted objective. Accepting makes it active. Approve any mission separately on Dashboard.".into());
            return Some((lines.join("\n"), Some(draft)));
        }
        lines.push("Saved constraints retained. Review changes in Objectives and approve a mission separately on Dashboard.".into());
        return Some((lines.join("\n"), None));
    }
    if proposal {
        lines.push("Review the income objective first. Compare current candidates on Dashboard and explicitly approve a mission separately.".into())
    }
    Some((lines.join("\n"), proposal.then_some(draft)))
}

#[test]
fn cash_flow_is_weighted_and_excludes_mixed_receipts() {
    use nexus_journal::Timestamp as T;
    let mut h = History::default();
    for (t, n, d) in [
        (1, 1000, Cat::Mining),
        (4001, 1200, Cat::Trade),
        (8001, 100000, Cat::CombatBonds),
    ] {
        h.login(T(t));
        h.played(T(t + 3600));
        h.ledger(T(t + 1), d, n, "sale");
        h.ledger(T(t + 2), Cat::Fuel, -100, "fuel");
        h.ledger(T(t + 2), Cat::Transfer, 5000, "transfer");
    }
    h.ledger(T(4100), Cat::Trade, -400, "stock");
    h.ledger(T(8100), Cat::Exploration, 99, "mixed");
    let rows = sample(&h, None, 0);
    assert_eq!(rows[0].0, Domain::Mining);
    assert_eq!(rows[0].1.rate(), Some(900));
    assert_eq!(rows[1].1.rate(), Some(700));
    assert!(rows[2].1.rate().is_none());
    assert!(sample(&h, Some(59), 0)[0].1.rate().is_none());
}

#[test]
fn income_replan_intersects_saved_domains_and_time_without_relaxing_area() {
    let make = |c: &str| Draft {
        title: "Earn".into(),
        criterion: Criterion::OngoingIncome,
        constraints: c.into(),
        ..Default::default()
    };
    let saved = make("Only trading or mining. Within 30 minutes. Within 40 ly");
    let d = constrained(&saved, &make("Only mining or combat. Within 2 hours")).unwrap();
    let i = IncomeIntent::from_draft(&d).unwrap();
    assert_eq!(i.minutes, Some(30));
    assert_eq!(i.radius, Some((40, None)));
    assert!(i.allows(Domain::Mining) && !i.allows(Domain::Trading) && !i.allows(Domain::Combat));
    assert!(constrained(&saved, &make("Only exploration")).is_none());
    assert!(constrained(&saved, &make("Within 50 ly")).is_none());
}

#[test]
fn prospective_preview_uses_current_candidate_and_keeps_saved_objective() {
    use super::assessment::AssessmentEvidence;
    let (model, mut memory) = super::plan::mapping_fixture();
    memory.objectives[0].draft = super::goal::interpret("Maximize income").unwrap();
    let prior = memory.clone();
    let query = "Compare prospective exploration income";
    let (text, draft) = answer(
        query,
        AssessmentEvidence::capture(&model, true),
        Some((&memory, 1)),
    )
    .unwrap();
    assert!(
        text.contains("Conditional candidates") && text.contains("Sol A"),
        "{text}"
    );
    assert!(draft.is_none());
    assert_eq!(prior, memory);
    let (_, offer) = answer(
        "Compare income without combat within 90 minutes and propose a mission",
        AssessmentEvidence::capture(&model, true),
        Some((&memory, 1)),
    )
    .unwrap();
    let restrictions = IncomeIntent::from_draft(&offer.unwrap()).unwrap();
    assert!(!restrictions.allows(Domain::Combat));
    assert_eq!(restrictions.minutes, Some(90));
    let (offline, _) = answer(
        query,
        AssessmentEvidence::capture(&model, false),
        Some((&memory, 1)),
    )
    .unwrap();
    assert!(!offline.contains("Conditional candidates"));
}
