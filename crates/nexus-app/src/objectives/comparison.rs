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
    // Only positive, observed maintenance expenses contribute to the proxy.
    maintenance: i128,
    maintained_seconds: i128,
    maintained_sessions: usize,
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
        let maintenance: i128 = rows.iter()
            .filter(|e| e.amount < 0 && matches!(e.category, Cat::Repairs | Cat::Ammo))
            .map(|e| -i128::from(e.amount)).sum();
        if maintenance > 0 {
            sum.maintenance += maintenance;
            sum.maintained_seconds += seconds;
            sum.maintained_sessions += 1;
        }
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

/// Positive running-cost samples only. Missing receipts cannot imply free operation.
pub(super) fn overhead(game: &GameState) -> Vec<(Domain, u64, usize)> {
    let end = game.last_event.0;
    if end <= 0 || game.history.play.iter().any(|s| s.end.0 > end) {
        return Vec::new();
    }
    sample(&game.history, None, end.saturating_sub(30 * 86400)).into_iter()
        .filter_map(|(d, s)| {
            let n = s.maintained_seconds;
            let hourly = (s.maintenance * 3600 + n - 1).checked_div(n)?;
            Some((d, u64::try_from(hourly).ok()?, s.maintained_sessions))
        }).collect()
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
            format!("{} session{} / {} s · gross {} less acquisition {}, taxi {}, fuel {}, other {} = {} Cr recorded cash flow · {} Cr/h · historical gap {} Cr/h",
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
    for (key, old, next) in [
        ("ship", &prior.ship, &extra.ship),
        ("destination", &prior.destination, &extra.destination),
        ("stay in", &prior.stay_in, &extra.stay_in),
    ] {
        if let Some(value) = next
            && old.as_ref() != Some(value)
        {
            if old.is_some() {
                return None;
            }
            add(format!("{key} {value}"));
        }
    }
    if let Some(n) = extra.budget
        && prior.budget.is_none_or(|v| n < v)
    {
        add(format!("budget {n} Cr"));
    }
    if let Some((ly, anchor)) = extra.radius.clone()
        && prior.radius.as_ref() != Some(&(ly, anchor.clone()))
    {
        if prior
            .radius
            .as_ref()
            .is_some_and(|(old, center)| center != &anchor || *old < ly)
        {
            return None;
        }
        let center = anchor.map_or_else(String::new, |v| format!(" of {v}"));
        add(format!("within {ly} ly{center}"));
    }
    let final_intent = IncomeIntent::from_draft(&out)?;
    if final_intent
        .stay_in
        .as_ref()
        .is_some_and(|s| !final_intent.permits_target(s))
        || !final_intent.unresolved.is_empty()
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

/// Isolate one Ask request from the saved objective, its approvals and research cache.
pub(crate) fn preview_memory(game: &GameState, draft: Draft) -> Option<super::Memory> {
    let mut preview = super::Memory::default();
    preview.active = Some(preview.create(game.last_event, draft, super::Author::Commander).ok()?);
    Some(preview)
}

/// Use only positive expense observations from the current hull. Each operating
/// day is a sample, including all maintenance in that day. No empty-day zeros.
pub(super) fn hull_allowance(game: &GameState, mining: bool) -> Option<(u64,usize)> {
    let ship = game.fleet.current()?;
    let end = game.last_event.0;
    let mut daily = std::collections::BTreeMap::<i64,u64>::new();
    for row in game.history.ledger.iter().rev().take(10000) {
        if row.ship != Some(ship.id) || row.amount >= 0 || row.ts.is_zero()
            || !(0..30*86400).contains(&end.checked_sub(row.ts.0)?) { continue; }
        let limpets = row.category == Cat::Ammo && row.note == "Limpets";
        let relevant = if mining { limpets } else { row.category == Cat::Repairs };
        if !relevant { continue; }
        let cost = daily.entry(row.ts.0.div_euclid(86400)).or_default();
        *cost = cost.checked_add(row.amount.unsigned_abs())?;
    }
    Some((*daily.values().max()?,daily.len()))
}

pub(crate) fn income_question(question: &str) -> bool {
    let q = question.trim().trim_end_matches(['.', '?', '!']).to_ascii_lowercase();
    income_tail(q.strip_prefix("please ").unwrap_or(&q)).is_some()
}

fn income_tail(body: &str) -> Option<&str> {
    for start in ["how can i ", "how do i ", "how to ", "what is the best way to ", "how should i "] {
        if let Some(request) = body.strip_prefix(start) {
            for action in ["maximize ", "maximise "] {
                if let Some(rest) = request.strip_prefix(action) {
                    let rest = rest.strip_prefix("my ").unwrap_or(rest);
                    for noun in ["income", "profit", "credits per hour"] {
                        if let Some(tail) = rest.strip_prefix(noun)
                            && (tail.is_empty() || tail.starts_with(' ')) {
                            return Some(tail);
                        }
                    }
                }
            }
        }
    }
    None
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
    let normalized;
    let body = if let Some(tail) = income_tail(body) {
        normalized = format!("compare income{tail}");
        &normalized
    } else { body };
    let text = body
        .strip_prefix("compare ")
        .or_else(|| body.strip_prefix("rank "))
        .or_else(|| body.strip_prefix("replan my income objective "))?;
    let replanning = body.starts_with("replan my income objective ");
    // Explicit scenario inputs never change saved objectives or authorize spending.
    let (text, reserve) = if let Some((head, amount)) = text.rsplit_once(" with operating reserve ") {
        let Some(cr) = super::goal::credit_number(amount.strip_suffix(" cr").unwrap_or(amount)).filter(|&v| v > 0) else {
            return Some(("Specify a positive operating reserve in Cr per trip. Nothing changed.".into(), None));
        };
        (head, Some(cr))
    } else { (text, None) };
    let (text, selected) = if let Some((head, activity)) = text.rsplit_once(" and preview ") {
        let Some(d) = Domain::ALL.into_iter().find(|d| *d != Domain::Combat
            && (activity == d.label().to_ascii_lowercase() || (*d == Domain::Trading && activity == "trade"))) else {
            return Some(("Choose one preview activity from trade, mining, exploration or exobiology.".into(), None));
        };
        (head, Some(d))
    } else { (text, None) };
    let mut domains = Vec::new();
    let mut restrictions = Vec::new();
    let mut proposal = false;
    let tokens = text.as_bytes();
    let separated: String = text.char_indices().map(|(i, ch)| {
        if ch == ';' || (ch == ',' && !(i > 0 && tokens[i-1].is_ascii_digit()
            && tokens.get(i+1).is_some_and(u8::is_ascii_digit))) { ' ' } else { ch }
    }).collect();
    let mut terms = separated
        .replace("credits per hour", "cr/h")
        .replace("versus", "and")
        .replace("using ship ", "ship ")
        .replace("with a budget of ", "budget ")
        .replace("stay in ", "stay-in ");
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
    let mut words = terms.split_whitespace().peekable();
    let read_name = |words: &mut std::iter::Peekable<std::str::SplitWhitespace<'_>>| {
        let mut name = Vec::new();
        while words.peek().is_some_and(|w| {
            !matches!(
                *w,
                "within"
                    | "under"
                    | "without"
                    | "no"
                    | "avoid"
                    | "exclude"
                    | "and"
                    | "only"
                    | "budget"
                    | "ship"
                    | "destination"
                    | "stay-in"
                    | "using"
                    | "with"
                    | "for"
                    | "then"
            )
        }) {
            name.push(words.next().unwrap());
        }
        name.join(" ")
    };
    let clarify = || {
        Some(("Specify each condition, for example “within 30 minutes, ship 41, destination Sol, budget 5 million Cr”. Nothing changed.".into(),None))
    };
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
                let (Some(n), Some(unit)) = (words.next(), words.next()) else {
                    return clarify();
                };
                if matches!(unit, "cr" | "credits" | "million" | "billion") {
                    let multiplier = if matches!(unit, "cr" | "credits") {
                        ""
                    } else {
                        unit
                    };
                    words.next_if(|s| matches!(*s, "credits" | "cr"));
                    let Some(value) = super::goal::credit_number(&format!("{n}{multiplier}")) else {
                        return clarify();
                    };
                    restrictions.push(format!("budget {value} cr"));
                } else if unit == "ly" && words.next_if_eq(&"of").is_some() {
                    restrictions.push(format!("within {n} ly of {}", read_name(&mut words)));
                } else {
                    restrictions.push(format!("within {n} {unit}"));
                }
                excluding = false;
            }
            "ship" | "destination" | "stay-in" | "to" | "using" => {
                let key = match w {
                    "to" => "destination",
                    "using" => "ship",
                    "stay-in" => "stay in",
                    _ => w,
                };
                let value = read_name(&mut words);
                if !super::goal::named_area(&value) {
                    return clarify();
                }
                restrictions.push(format!("{key} {value}"));
                excluding = false;
            }
            "budget" => {
                let Some(n) = words.next() else {
                    return clarify();
                };
                let suffix = words
                    .next_if(|s| matches!(*s, "million" | "billion"))
                    .unwrap_or("");
                words.next_if(|s| matches!(*s, "cr" | "credits"));
                let Some(amount) = super::goal::credit_number(&format!("{n}{suffix}")) else {
                    return clarify();
                };
                restrictions.push(format!("budget {amount} cr"));
                excluding = false;
            }
            "only" => {
                if !words
                    .peek()
                    .is_some_and(|w| Domain::ALL.into_iter().any(|d| d.mentioned(w)))
                {
                    return clarify();
                }
                excluding = false;
            }
            "no" | "without" | "exclude" | "avoid" => {
                excluding = true;
                let Some(value) = words.next() else {
                    return clarify();
                };
                restrictions.push(format!("no {value}"))
            }
            "all" | "my" | "the" | "best" | "activities" | "income" | "and" | "vs" | "or"
            | "for" | "by" | "net" | "profit" | "cr/h" | "then" | "options" | "hourly"
            | "earnings" | "prospective" | "current" | "now" | "next" => (),
            _ => unknown.push(w),
        }
    }
    if !unknown.is_empty()
        && !proposal
        && !replanning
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
    // Named comparison operands define the candidate set. General income
    // requests and explicit exclusions alone leave the other activities open.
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
        || intent
            .stay_in
            .as_ref()
            .is_some_and(|s| !intent.permits_target(s))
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
    let mut review;
    let mut revision = 0;
    let mut approved = false;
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
        approved = memory.has_current_mission(obj.id);
        combined
    } else {
        // Never attach research for a saved objective to this unsaved preview.
        review = preview_memory(game, draft.clone())?;
        draft
    };
    let intent = IncomeIntent::from_draft(&draft)?;
    let mut evidence = if active.is_some() {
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
    // Re-evaluate only the current objective's raw evidence. Never reuse a
    // previous decision or issue a search on behalf of a draft.
    let prior = if active.is_some()
        && let AssessmentResult::Assessed(check) = assess(snapshot, Selection::Active, evidence)
    {
        Some((
            super::executive::DecisionContext::income(&check, evidence),
            PlanInput::mission_for(&check, evidence),
        ))
    } else {
        None
    };
    evidence.preview_key = prior.as_ref().and_then(|p| p.0.as_ref());
    let mission = if let AssessmentResult::Assessed(check) =
        assess(Some((&review, revision)), Selection::Active, evidence)
    {
        PlanInput::mission_for(&check, evidence)
    } else {
        None
    };
    if approved {
        lines.push("Preview only. The approved mission remains active. Use Objectives to review progress and recovery before replacing it.".into());
    }
    if let Some(budget) = intent.budget {
        lines.push(format!("Budget {budget} Cr includes purchases and estimated jump fuel. Other expenses remain unverified. Rebuy stays reserved."));
    }
    if !intent.matches_ship(evidence.mapping_ship()) {
        lines.push("Requested ship does not match a verified current loadout. Board it and refresh before planning.".into());
    }
    if let Some(mission) = &mission {
        lines.extend(mission.exclusions.iter().take(6).cloned());
    }
    if let Some(m) = &mission {
        lines.extend(m.prospects(evidence, &intent, reserve, selected, approved));
    }
    if active.is_none() {
        lines.push("For fresh market, ring and survey leads, ask “Maximize income” with your conditions and review the objective. Activating it enables automatic discovery from permitted sources.".into());
    }
    if let Some(before) = prior.as_ref().and_then(|p| p.1.as_ref()) {
        let current = mission
            .as_ref()
            .map(|m| m.ranked_opportunities())
            .unwrap_or_default();
        for old in before
            .ranked_opportunities()
            .into_iter()
            .filter(|o| !current.iter().any(|c| c.id == o.id))
            .take(5)
        {
            let reason = if !intent.matches_ship(evidence.mapping_ship()) {
                "ship condition failed"
            } else if let Some(reason) = before.commerce_exclusion(&old.id, &intent) {
                reason
            } else if intent.minutes.is_some() && before.duration(&old.id).is_none() {
                "no complete duration estimate"
            } else if intent.minutes.is_some_and(|n| {
                before
                    .duration(&old.id)
                    .is_some_and(|t| t[1] > u64::from(n))
            }) {
                "slower scenario exceeds the time limit"
            } else if intent.budget.is_some() && before.net_hourly(&old.id).is_none() {
                "fuel spend unverified"
            } else {
                "outside the revised activity, destination, area or spending limits, or no longer among eligible leads"
            };
            lines.push(format!(
                "Removed {} · {} · {reason}.",
                old.short_action(),
                old.destination
            ));
        }
    }
    if let Some(mission) = mission
        .as_ref()
        .filter(|m| !m.ranked_opportunities().is_empty())
    {
        lines.push("Conditional candidates before preparation and operating allowances. Confirm access, costs and travel before accepting.".into());
        for o in mission.ranked_opportunities().into_iter().take(5) {
            lines.push(format!("{} {}", o.line(), mission.comparison_line(o)));
        }
    } else {
        lines.push(if !evidence.verified_arrival(){"Current location unverified. Refresh the journal arrival before choosing a route."}
            else{"No current candidate meets the evidence and constraint checks. Review candidates on Dashboard after refreshing local observations and quotes."}.into());
    }
    if let Some(ship) = evidence.mapping_ship() {
        if (1.0..=1000.).contains(&ship.max_jump_range) {
            lines.push(format!("Recorded maximum jump {:.1} ly with the current fit. Check loaded range and plot the legs in Navigation. No uninstalled upgrades credited.",ship.max_jump_range));
        }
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
        if evidence.verified_arrival() && intent.matches_ship(evidence.mapping_ship()) {
            let now = nexus_journal::Timestamp::now();
            for job in game
                .missions
                .active
                .values()
                .filter(|j| j.is_massacre() && !j.details_unknown && !j.redirected)
                .take(5)
            {
                let Some(target) = job.destination_system.as_deref() else {
                    continue;
                };
                if !intent.permits_target(target) || job.expiry.is_some_and(|t| t <= now) {
                    continue;
                }
                let local = target.eq_ignore_ascii_case(&game.location.system)
                    && job.source_system.eq_ignore_ascii_case(target);
                if intent
                    .stay_in
                    .as_ref()
                    .is_some_and(|s| !local || !s.eq_ignore_ascii_case(target))
                    || intent.radius.as_ref().is_some_and(|(_, a)| {
                        !local || a.as_ref().is_some_and(|s| !s.eq_ignore_ascii_case(target))
                    })
                {
                    continue;
                }
                let promised = job
                    .reward
                    .filter(|n| *n > 0)
                    .map_or_else(|| "reward unknown".into(), |n| format!("{n} Cr offered"));
                let expiry = job
                    .expiry
                    .map_or_else(|| "deadline unknown".into(), |t| t.to_iso());
                let step = if job.target_reached() {
                    "Verify the counter in game and review hand-in"
                } else {
                    "Check remaining targets and legal status"
                };
                lines.push(format!("Unranked contract #{} · {} in {target} · {} kills remaining by local estimate · {promised} · {expiry}. {step} in Missions. Travel, deadline fit, expenses and net rate unverified.",job.id,job.faction,job.kills_remaining()));
            }
        }
    }
    if intent.radius.is_none()
        && intent.stay_in.is_none()
        && intent.ship.is_none()
        && intent.budget.is_none()
        && intent.destination.is_none()
    {
        lines.push(BASIS.into());
        lines.extend(recorded(game, 0, &intent));
    } else {
        lines.push(
            "Session history cannot establish all requested constraints. Historical ranking omitted."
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
        if proposal && obj.draft != draft && !approved {
            lines.push("Review a separate, more restricted objective. Accepting makes it active. Approve any mission separately on Dashboard.".into());
            return Some((lines.join("\n"), Some(draft)));
        }
        if !approved && obj.draft != draft && !proposal {
            lines.push("To review this as a separate objective, repeat with “and propose an objective”. Check refreshed choices before approval.".into());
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
fn explicit_income_comparison_intersects_time_and_exclusions() {
    let (model, _) = super::plan::mapping_fixture();
    let query = |q| {
        let (_, draft) = answer(
            q,
            super::assessment::AssessmentEvidence::capture(&model, true),
            None,
        )
        .unwrap();
        IncomeIntent::from_draft(&draft.unwrap()).unwrap()
    };
    let narrow = query(
        "Compare mining and trading and exploration within 2 hours without exploration and propose an objective",
    );
    assert_eq!(narrow.minutes, Some(120));
    for domain in Domain::ALL {
        assert_eq!(
            narrow.allows(domain),
            matches!(domain, Domain::Mining | Domain::Trading)
        );
    }
    let broad = query("Compare income within 45 minutes and propose an objective");
    assert_eq!(broad.minutes, Some(45));
    assert!(Domain::ALL.into_iter().all(|d| broad.allows(d)));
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
fn compound_preview_retains_prior_constraints_and_rejects_contradictions() {
    use super::assessment::AssessmentEvidence;
    let (model, mut memory) = super::plan::mapping_fixture();
    memory.objectives[0].draft = Draft {
        title: "Local work".into(),
        criterion: Criterion::OngoingIncome,
        constraints: "No combat. Within 50 ly of Sol. Budget 5000000 Cr. Within 60 minutes".into(),
        ..Default::default()
    };
    let saved = memory.clone();
    let query = |q| {
        answer(
            q,
            AssessmentEvidence::capture(&model, true),
            Some((&memory, 1)),
        )
        .unwrap()
    };
    let (text, draft) = query(
        "Replan my income objective within 20 ly of Sol within 40 minutes without mining ship 41 destination Alpha Centauri budget 9 million Cr and propose an objective",
    );
    let out = draft.unwrap_or_else(|| panic!("{text}"));
    let i = IncomeIntent::from_draft(&out).unwrap();
    assert_eq!(i.destination.as_deref(), Some("alpha centauri"));
    assert_eq!(i.ship.as_deref(), Some("41"));
    assert_eq!(i.budget, Some(5000000));
    let (_, grouped) = query("Replan my income objective budget 1,250,000 Cr and propose an objective");
    assert_eq!(IncomeIntent::from_draft(&grouped.unwrap()).unwrap().budget, Some(1_250_000));
    assert!(query("Replan my income objective budget 1,25,000 Cr and propose an objective").1.is_none());
    assert_eq!(i.radius, Some((20, Some("sol".into()))));
    assert_eq!(i.minutes, Some(40));
    assert!(!i.allows(Domain::Combat) && !i.allows(Domain::Mining));
    assert!(
        query("Replan my income objective only combat and propose an objective")
            .1
            .is_none()
    );
    assert!(
        query(
            "Replan my income objective destination Sol destination Sirius and propose an objective"
        )
        .1
        .is_none()
    );
    assert_eq!(saved, memory);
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

#[test]
fn overhead_requires_recent_positive_unmixed_running_costs() {
    use nexus_journal::Timestamp as T;
    let mut game = GameState::default();
    game.last_event = T(4_000_000);
    for t in [1, 3_000_000, 3_010_000, 3_020_000] {
        let h = &mut game.history;
        h.login(T(t));
        h.played(T(t + 1800));
        h.ledger(T(t + 1), Cat::Trade, 1000, "sale");
        h.ledger(T(t + 2), Cat::Trade, -100, "stock");
        h.ledger(T(t + 3), Cat::Fuel, -20, "fuel");
    }
    game.history.ledger(T(4), Cat::Repairs, -100, "old");
    game.history.ledger(T(3_000_004), Cat::Repairs, -40, "maintenance");
    game.history.ledger(T(3_000_005), Cat::Mining, 99, "mixed");
    assert!(overhead(&game).is_empty());
    game.history.ledger(T(3_010_004), Cat::Repairs, -15, "maintenance");
    assert_eq!(overhead(&game), [(Domain::Trading, 30, 1)]);
}
