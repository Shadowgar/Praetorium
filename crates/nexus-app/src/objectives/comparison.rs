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
            format!("{} sessions / {} s · gross {} less acquisition {}, taxi {}, fuel {}, other {} = {} Cr net · {} Cr/h · gap to best {} Cr/h",
                c.sessions,c.seconds,c.income,c.acquisition,c.travel,c.fuel,c.operating,c.net(),rate,best.unwrap()-rate)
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

pub(crate) fn answer(question: &str, game: &GameState) -> Option<(String, Option<Draft>)> {
    let q = question
        .trim()
        .trim_end_matches(['.', '?', '!'])
        .to_ascii_lowercase();
    let body = q.strip_prefix("please ").unwrap_or(&q);
    let text = body
        .strip_prefix("compare ")
        .or_else(|| body.strip_prefix("rank "))?;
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
            | "earnings" => (),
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
    if domains.is_empty()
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
        title: "Compare recorded income opportunities".into(),
        description: "Review current opportunities before choosing a mission.".into(),
        constraints: restrictions.join(". "),
        criterion: Criterion::OngoingIncome,
        ..Default::default()
    };
    let intent = IncomeIntent::from_draft(&draft)?;
    if !unknown.is_empty()
        || !intent.unresolved.is_empty()
        || intent.radius.is_some()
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
    let mut lines = vec![BASIS.to_owned(), draft.constraints.clone()];
    lines.extend(recorded(game, 0, &intent));
    if let Some(s) = game.fleet.current().filter(|s| {
        !game.awaiting_loadout && s.loadout_ts >= game.cmdr.last_login && !s.loadout_ts.is_zero()
    }) {
        lines.push(format!("Last loadout · {} · {} t capacity · {} engineered modules · recorded rebuy {} Cr. Check activity equipment and current availability before departure.",s.type_name,s.cargo_capacity,s.engineered_modules(),s.rebuy));
    } else {
        lines.push("Refresh the ship loadout before relying on equipment eligibility.".into())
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
