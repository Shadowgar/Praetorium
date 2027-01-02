//! Ephemeral Ask scope for the native income executive. No model or saved edits.
use super::research::{Report, Research};
use super::*;
use crate::jobs::Job;
use crate::objectives::{
    Draft, NoteKind,
    assessment::{AssessmentEvidence, AssessmentResult, Selection as GoalSelection, assess},
    comparison::preview_memory,
    executive::DecisionContext,
    goal::{self, IncomeDomain as Domain, IncomeIntent},
    plan::PlanInput,
};
use crate::pages::exobio::evidence::{Request, Scope, SearchEvidence};

pub(super) fn trade_answer(turns: &[Turn]) -> String {
    let data = turns
        .iter()
        .rev()
        .take_while(|t| !matches!(t, Turn::User(_)))
        .find_map(|turn| {
            if let Turn::ToolResult {
                name,
                content,
                is_error,
                ..
            } = turn
                && name == "trade_routes"
            {
                return Some(
                    (!is_error)
                        .then(|| serde_json::from_str::<serde_json::Value>(content).ok())
                        .flatten(),
                );
            }
            None
        })
        .flatten();
    let Some(data) = data else {
        return "Trade evidence unavailable. Refresh the cargo and both markets.".into();
    };
    let rows: Vec<_> = data["routes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|row| super::research::TradeOpportunity::verified_line(row, &data))
        .take(3)
        .collect();
    if rows.is_empty() {
        "No supported trade with current cargo, capital and docking evidence.".into()
    } else {
        rows.join("\n")
    }
}

struct Flight {
    cancel: Arc<AtomicBool>,
    job: Job<Option<Report>>,
}
impl Drop for Flight {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Release);
    }
}

#[derive(Clone)]
struct Preview {
    row: (Domain, String),
    choice: crate::objectives::mission::Choice,
    draft: Draft,
    revision: Option<i64>,
    expires: Instant,
    detail: String,
}

pub(super) struct Conversation {
    preview: Option<Preview>,
    previous: Option<(Domain, String)>,
    summary: Option<(String, String)>,
    evidence: Vec<String>,
    focus: Vec<Domain>,
    comparison_scope: Vec<Domain>,
    leader: Option<crate::objectives::mission::Choice>,
    refresh: Option<String>,
    wait_market: bool,
    scope: Scope,
    origin: String,
    conditions: Vec<String>,
    shared: Vec<String>,
    radius: u32,
    ship: Option<String>,
    hull: Option<u64>,
    key: Option<DecisionContext>,
    cache: SearchEvidence,
    order: Vec<(Domain, String)>,
    pending: Option<Instant>,
    flight: Option<Flight>,
}

// Comparison subjects never imply an exclusive activity filter.
fn refinements(q: &str) -> (String, Vec<String>) {
    let mut base = q.to_owned();
    let mut clauses = Vec::new();
    loop {
        let Some((index, prefix)) = [
            " within ",
            " under ",
            " without ",
            " excluding ",
            " avoiding ",
        ]
        .into_iter()
        .filter_map(|p| base.rfind(p).map(|i| (i, p)))
        .max_by_key(|p| p.0) else {
            break;
        };
        let tail = base[index + prefix.len()..].trim();
        let clause = if matches!(prefix, " within " | " under ") {
            let mut test = goal::interpret("Maximize income").unwrap();
            test.constraints = format!("within {tail}");
            if !IncomeIntent::from_draft(&test)
                .is_some_and(|i| i.minutes.is_some() && i.unresolved.is_empty())
            {
                break;
            }
            test.constraints
        } else {
            if !Domain::ALL.iter().any(|d| d.mentioned(tail))
                || !tail.split_whitespace().all(|w| {
                    matches!(w, "and" | "or" | "doing")
                        || Domain::ALL.iter().any(|d| d.mentioned(w))
                })
            {
                break;
            }
            format!("no {tail}")
        };
        clauses.push(clause);
        base.truncate(index);
        base = base
            .trim_end_matches(',')
            .trim_end_matches(" and")
            .to_string();
    }
    (base, clauses)
}

fn economic_followup(q: &str) -> bool {
    let words: Vec<_> = q.split(|c: char| !c.is_ascii_alphanumeric()).collect();
    words.iter().any(|w| {
        matches!(
            *w,
            "profit"
                | "profitable"
                | "margin"
                | "revenue"
                | "earnings"
                | "income"
                | "break-even"
                | "pays"
        )
    }) && !words.iter().any(|w| {
        matches!(
            *w,
            "only"
                | "exclude"
                | "without"
                | "avoid"
                | "within"
                | "minutes"
                | "hours"
                | "budget"
                | "except"
                | "never"
                | "no"
        )
    }) && !q.starts_with("replan ")
        && !q.starts_with("create ")
}

fn comparison_domains(q: &str) -> Vec<Domain> {
    let words: Vec<_> = q.split(|c: char| !c.is_ascii_alphabetic()).collect();
    if !words
        .iter()
        .any(|w| matches!(*w, "compare" | "versus" | "vs" | "or" | "between"))
        || words.iter().any(|w| {
            matches!(
                *w,
                "only" | "exclude" | "without" | "no" | "avoid" | "within" | "minutes" | "hours"
            )
        })
    {
        return vec![];
    }
    let domains: Vec<_> = Domain::ALL.into_iter().filter(|d| d.mentioned(q)).collect();
    if domains.len() < 2 { vec![] } else { domains }
}

fn broad(q: &str) -> Option<Option<&str>> {
    if let Some((place, request)) = q
        .strip_prefix("i'm in ")
        .or_else(|| q.strip_prefix("i am in "))
        .and_then(|s| s.split_once(" and "))
    {
        if request.starts_with("want to make as much money as possible")
            || request == "want to maximize my income"
        {
            return Some(Some(place));
        }
    }
    for prefix in [
        "i want to make as much money as possible",
        "what's the best way to make money",
        "what is the best way to make money",
        "what would be most profitable with my current ship",
        "how can i make the most money with my current ship",
        "what is most profitable with my current ship",
        "could i make more money doing something else",
        "how can i make the most money using my fleet",
        "which of my ships will make the most money",
        "which of my ships would make the most money",
        "which ship in my fleet will earn the most",
        "would i make more money mining or doing exobiology",
        "what's the fastest way for me to make money",
        "what is the fastest way for me to make money",
        "what's the fastest way to make money",
        "what is the fastest way to make money",
        "how can i maximize my income",
        "how can i maximise my income",
        "how can i maximize income",
        "how can i maximise income",
        "how do i maximize income",
        "how do i maximise my income",
        "how can i maximize my profit",
        "how can i maximize my credits per hour",
        "how do i make the most money",
        "what's the most profitable activity",
        "how do i maximize my income",
        "how can i make the most money",
        "how do i make money fast",
        "how can i make money fast",
        "how can i earn the most credits",
    ] {
        if let Some(tail) = q.strip_prefix(prefix) {
            if tail.is_empty() {
                return Some(None);
            }
            if let Some(place) = tail
                .strip_prefix(" in ")
                .or_else(|| tail.strip_prefix(" near "))
            {
                return Some(Some(place));
            }
        }
    }
    None
}

fn normalize(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

fn resolve_ship<'a>(
    game: &'a nexus_model::GameState,
    name: &str,
) -> Result<&'a nexus_model::fleet::Ship, String> {
    let needle = normalize(name);
    let mut ships = game.fleet.ships.values().filter(|s| {
        !needle.is_empty()
            && (s.id.to_string() == needle
                || [&s.name, &s.ident, &s.ship_type, &s.type_name]
                    .iter()
                    .any(|n| normalize(n) == needle)
                || (needle == "cutter" && normalize(&s.type_name) == "imperialcutter")
                || (needle == "type11" && normalize(&s.type_name).starts_with("type11")))
    });
    let Some(ship) = ships.next() else {
        return Err(format!(
            "No matching owned ship for {name}. Check Fleet and use its ship ID."
        ));
    };
    if ships.next().is_some() {
        return Err("More than one ship matches. Use my followed by its ship ID.".into());
    }
    Ok(ship)
}

fn shared_conditions(preferences: Option<&crate::objectives::Memory>) -> Vec<String> {
    let mut shared = Vec::new();
    for note in preferences
        .into_iter()
        .flat_map(|m| &m.notes)
        .rev()
        .filter(|n| n.share_with_ask && n.kind == NoteKind::Preference)
        .take(8)
    {
        let clause = note.text.trim().trim_end_matches('.').to_lowercase();
        if [
            "avoid combat",
            "no combat",
            "without combat",
            "avoid mining",
            "no mining",
            "avoid trading",
            "avoid exploration",
            "avoid exobiology",
        ]
        .contains(&clause.as_str())
            && !shared.contains(&clause)
        {
            shared.push(clause);
        }
    }

    shared
}

impl Conversation {
    pub(super) fn clear_preview(&mut self) {
        self.preview = None;
    }

    fn modify_request(&self, preview: &Preview, fresh: bool) -> String {
        if fresh {
            let mut matching = self.order.iter().enumerate().filter(|(_, row)| *row == &preview.row);
            if let Some((index, _)) = matching.next() && matching.next().is_none() {
                return format!("Preview option {}", index + 1);
            }
        }
        "Refresh income".into()
    }

    pub(super) fn retire_results(&mut self) {
        self.summary = None;
        self.key = None;
        self.shared.clear();
        self.preview = None;
        self.leader = None;
        self.cache = SearchEvidence::default();
        self.order.clear();
    }

    pub(super) fn expired(
        &self,
        model: &Model,
        live: bool,
        preferences: Option<&crate::objectives::Memory>,
    ) -> bool {
        let e = AssessmentEvidence::capture(model, live);
        let Some(key) = &self.key else { return false };
        if self.shared != shared_conditions(preferences) {
            return true;
        }
        !e.verified_arrival()
            || Scope::capture(model, e).as_ref() != Some(&self.scope)
            || self.cache.fresh_income_report(key).is_none()
            || e.game().is_none_or(|g| {
                g.location.system != self.origin || g.awaiting_loadout || g.aboard() != self.hull
            })
    }
    pub(super) fn busy(&self) -> bool {
        self.pending.is_some()
    }

    fn draft(&self, game: &nexus_model::GameState) -> Result<Draft, String> {
        let mut d = goal::interpret("Maximize income").map_err(|_| "Income request unavailable")?;
        let mut clauses = self.conditions.clone();
        clauses.extend(self.shared.iter().cloned());
        // Intersect named operands with existing exclusions and ship constraints.
        if !self.comparison_scope.is_empty() {
            for domain in Domain::ALL {
                if !self.comparison_scope.contains(&domain) {
                    clauses.push(format!("no {}", domain.label()));
                }
            }
        }
        clauses.push(format!("within {} ly", self.radius));
        if let Some(name) = &self.ship {
            if name == "current ship" {
                return Err("Board your ship and refresh its journal loadout to restrict the comparison. Your other conditions are retained.".into());
            }
            let ship = resolve_ship(game, name)?;
            if game.aboard() != Some(ship.id)
                && (ship.modules.is_empty() || ship.loadout_ts.is_zero())
            {
                return Err(format!(
                    "{} · ship {} · last recorded at {} · {} t capacity · {} engineered modules · recorded rebuy {} Cr. Board it and refresh the loadout before comparing. Transfer cost, current readiness and loaded range are unverified. Your other conditions are retained.",
                    ship.display_name(),
                    ship.id,
                    ship.location
                        .system
                        .as_deref()
                        .unwrap_or("unknown location"),
                    ship.cargo_capacity,
                    ship.engineered_modules(),
                    ship.rebuy
                ));
            }
            clauses.push(format!("ship {}", ship.id));
        }
        d.constraints = clauses.join(". ");
        let intent = IncomeIntent::from_draft(&d).ok_or("Invalid income conditions")?;
        if !intent.unresolved.is_empty()
            || d.validate().is_err()
            || !Domain::ALL
                .iter()
                .any(|d| *d != Domain::Combat && intent.allows(*d))
        {
            return Err(
                "Conflicting or unsupported conditions. Start a new income comparison.".into(),
            );
        }
        Ok(d)
    }

    fn context(&self, e: AssessmentEvidence<'_>) -> Option<DecisionContext> {
        let game = e.game()?;
        if !e.verified_arrival() || game.location.system != self.origin {
            return None;
        }
        let m = preview_memory(game, self.draft(game).ok()?)?;
        let AssessmentResult::Assessed(a) = assess(Some((&m, 1)), GoalSelection::Active, e) else {
            return None;
        };
        DecisionContext::income(&a, e)
    }

    fn render(
        &mut self,
        e: AssessmentEvidence<'_>,
        selected: Option<(Domain, String)>,
    ) -> Option<(String, Option<Draft>)> {
        let key = self.context(e)?;
        if !self.key.as_ref()?.same_research(&key) {
            return None;
        }
        let report = self.cache.fresh_income_report(&key)?;
        let game = e.game()?;
        let draft = self.draft(game).ok()?;
        let intent = IncomeIntent::from_draft(&draft)?;
        let m = preview_memory(game, draft.clone())?;
        let e = e.with_searches(Some(&self.cache));
        let AssessmentResult::Assessed(a) = assess(Some((&m, 1)), GoalSelection::Active, e) else {
            return None;
        };
        let plan = PlanInput::mission_for(&a, e)?;
        let mut evidence = vec![format!(
            "{} area · {}. One-time research. Your saved objective is unchanged.",
            self.origin, draft.constraints
        )];
        if let Some(ship) = e.mapping_ship() {
            evidence.push(format!("Journal loadout · {} · {} engineered modules · {} t capacity · {:.1} ly recorded maximum · {} Cr rebuy. Confirm loaded route and access in Navigation.",ship.display_name(),ship.engineered_modules(),ship.cargo_capacity,ship.max_jump_range,ship.rebuy));
        }
        if let Some(ship) = e.mapping_ship() {
            let cargo = &game.inventory.cargo;
            let free = if e.current(cargo.updated) && cargo.updated <= game.last_event {
                format!(
                    "{} t",
                    i64::from(ship.cargo_capacity)
                        .saturating_sub(cargo.total())
                        .max(0)
                )
            } else {
                "unknown".into()
            };
            let funds = game
                .trade_capital()
                .filter(|_| {
                    ship.rebuy > 0
                        && e.current(game.history.credit_observed_at)
                        && game.history.credit_observed_at <= game.last_event
                })
                .map_or_else(
                    || "unknown".to_string(),
                    |cr| format!("{} Cr", i128::from(cr) - i128::from(ship.rebuy)),
                );
            evidence.push(format!(
                "Journal free hold {free} · calculated funds after rebuy {funds}."
            ));
        }
        if let Some(status) = &self.refresh {
            evidence.push(status.clone());
        }
        evidence.extend(report.regional_status.iter().cloned());
        if !intent.allows(Domain::Combat) {
            evidence
                .push("Combat activities excluded. Incidental encounters remain possible.".into());
        }
        let mut benchmark = None;
        let mut candidates = Vec::new();
        evidence.extend(plan.project_trips(
            e,
            &intent,
            None,
            selected.as_ref().map(|s| s.0),
            false,
            &mut candidates,
            &mut benchmark,
        ));
        let order: Vec<_> = candidates
            .iter()
            .map(|t| (t.domain, t.choice.opportunity_id()))
            .collect();
        let leader = candidates
            .first()
            .filter(|_| benchmark.is_some())
            .map(|row| row.choice.clone());
        evidence.extend(plan.exclusions.iter().cloned());
        evidence.extend(report.fleet.iter().map(|s| s.summary()));
        if intent.ship.is_some() && !intent.matches_ship(game.fleet.current()) {
            let target = resolve_ship(game, self.ship.as_deref()?).ok()?;
            let details = report
                .fleet
                .first()
                .map_or_else(|| super::research::fitted_roles(target), |s| s.summary());
            self.evidence = evidence;
            self.order.clear();
            self.summary = None;
            self.leader = None;
            return Some((
                format!(
                    "{} · {}. {details} Board it and refresh the loadout to verify a mission.",
                    target.display_name(),
                    draft.constraints
                ),
                None,
            ));
        }
        let name = e
            .mapping_ship()
            .map_or_else(|| "refresh ship loadout".into(), |ship| ship.display_name());
        let duration = intent
            .minutes
            .map_or_else(|| "open time".into(), |m| format!("{m} minutes"));
        let scope = format!(
            "{} · {name} · {duration} · {}",
            self.origin, draft.constraints
        );
        let mut lines = vec![format!("One-time research · {scope}")];
        if let Some(ship) = e.mapping_ship() {
            let cargo = &game.inventory.cargo;
            if e.current(cargo.updated)
                && cargo.updated <= game.last_event
                && (0..=i64::from(ship.cargo_capacity)).contains(&cargo.total())
            {
                lines.push(format!(
                    "{} t available · {} t aboard of {} t capacity · {} Cr rebuy.",
                    i64::from(ship.cargo_capacity) - cargo.total(),
                    cargo.total(),
                    ship.cargo_capacity,
                    nexus_data::names::group_digits(ship.rebuy)
                ));
            }
        }
        if let Some(t) = candidates.first() {
            let heading = if t.net.is_none() {
                "Conditional lead"
            } else if benchmark.is_some() {
                "Consider first"
            } else {
                "Risk of loss"
            };
            let summary = format!("{heading} · {}", t.brief());
            self.summary = Some((
                format!("Income · {}", t.domain.label()),
                format!("{scope} · {summary}"),
            ));
            lines.push(format!("1. {summary}"));
            for (i, other) in candidates.iter().enumerate().skip(1) {
                lines.push(format!("{}. {}", i + 1, other.brief()));
            }
        } else {
            self.summary = None;
        }
        if let Some(alternative) = report.fleet.first() {
            lines.push(format!(
                "Conditional fleet comparison · {}",
                alternative.summary()
            ));
        }
        if !self.focus.is_empty() {
            let compared: Vec<_> = candidates
                .iter()
                .filter(|t| self.focus.contains(&t.domain) && t.net.is_some())
                .collect();
            let verdict = if compared.len() == self.focus.len() {
                format!(
                    "{} leads this comparison on the conservative estimate.",
                    compared[0].domain.label()
                )
            } else if !self.comparison_scope.is_empty() {
                "No reliable net winner within the requested comparison.".into()
            } else {
                "No reliable net winner between these activities. The overall ranking still includes your other allowed activities.".into()
            };
            lines.push(format!(
                "{} · {verdict}",
                self.focus
                    .iter()
                    .map(|d| d.label())
                    .collect::<Vec<_>>()
                    .join(" vs ")
            ));
        }
        if intent.allows(Domain::Mining)
            && let Some(ship) = e.mapping_ship()
        {
            lines.push(format!(
                "Fitted roles · {}",
                super::research::fitted_roles(ship)
            ));
        }
        if selected.is_none() {
            if let Some(old) = &self.previous
                && Some(old) != order.first()
            {
                lines.push(format!("The previous {} lead changed after applying {} to refreshed evidence. See the time, cost and eligibility checks in Evidence.",old.0.label(),draft.constraints));
            }
            self.leader = leader.clone();
        }
        if let Some(minutes) = intent.minutes {
            let mut biology = None;
            use crate::objectives::valuation;
            use crate::pages::exobio::evidence::Kind;
            if intent.allows(Domain::Exobiology)
                && let Some(ship) = e.mapping_ship()
            {
                let bio = report
                    .regional
                    .iter()
                    .filter(|s| s.kind != Kind::Cartography)
                    .flat_map(|s| s.leads.iter().map(move |l| (s.kind, l)))
                    .filter_map(|(kind, l)| {
                        if !intent.permits_target(&l.system)
                            || !(0.0..=f64::from(self.radius))
                                .contains(&f64::from_bits(l.distance?))
                        {
                            return None;
                        }
                        let scenario = valuation::survey(l, kind, Some(ship.max_jump_range), None)?;
                        let gross = valuation::remaining(l, kind)?;
                        Some((
                            l,
                            kind,
                            scenario.total[0] + 4,
                            scenario.total[1] + 10,
                            gross,
                        ))
                    })
                    .max_by_key(|(_, _, fast, slow, gross)| {
                        (
                            *slow <= u64::from(minutes),
                            *fast <= u64::from(minutes),
                            *gross,
                        )
                    });
                if let Some((lead, kind, fast, slow, gross)) = bio {
                    biology = Some((gross, slow <= u64::from(minutes)));
                    let fit = if fast > u64::from(minutes) {
                        "outside the window"
                    } else if slow > u64::from(minutes) {
                        "excluded because the slower estimate exceeds your limit"
                    } else {
                        "fits the estimated window"
                    };
                    let comparison=benchmark.filter(|_| slow <= u64::from(minutes)).map(|target|{
                        let headroom=i128::from(gross)-target;
                        if headroom>0{format!("Beats the high estimate only if sold in time with costs below {headroom} Cr.")}else{"Even the base payout cannot beat the high estimate.".into()}
                    }).unwrap_or_default();
                    lines.push(format!("Conditional exobiology · {kind:?} · {} in {} · {gross} Cr base if all remaining species are sampled and sold. {fast}–{slow} min including prep, travel, sampling and sale, {fit}. {comparison} Confirm DSS, Artemis, species and Vista access. Payout could be zero.",lead.body,lead.system));
                } else {
                    lines.push("Exobiology · no comparable regional payout available locally. Check the search coverage and previously collected species.".into());
                }
            }
            let mut mine_found = false;
            for mine in report
                .mining
                .iter()
                .filter_map(|m| m.window(game, &intent, u64::from(minutes), benchmark, biology))
                .take(3)
            {
                mine_found = true;
                lines.push(mine);
            }
            if !mine_found && intent.allows(Domain::Mining) {
                lines.push("Mining · no verified mining fit, free hold and matching ring/buyer combination. Check fitted equipment and refresh local quotes.".into());
            }
        }
        let mut offer = None;
        if let Some(pick) = selected {
            let index = order.iter().position(|r| r == &pick)?;
            let trip = candidates.swap_remove(index);
            let detail = format!("{name} · {}", trip.brief());
            let choice = trip.choice;
            if self.leader.as_ref() == Some(&choice) && leader.as_ref() != Some(&choice) {
                return None;
            }
            let system = choice.system_name();
            let mut review = draft;
            if self.ship.is_none() {
                review
                    .constraints
                    .push_str(&format!(". Ship {}", game.aboard()?));
            }
            review.constraints.push_str(&format!(
                ". Only {}. Destination {}",
                pick.0.label(),
                system
            ));
            if choice.matches_income_draft(&review) && review.validate().is_ok() {
                lines = vec![format!("Proposed mission · {scope}"), detail.clone()];
                lines.extend(
                    choice
                        .preview_steps()
                        .enumerate()
                        .map(|(i, s)| format!("Step {} · {s}", i + 1)),
                );
                evidence.push(choice.journal_conditions().into());
                lines.push("Pending approval only. Accept mission activates a new income objective and switches away from your current one.".into());
                self.preview = Some(Preview {
                    choice,
                    row: pick,
                    draft: review.clone(),
                    detail,
                    expires: Instant::now() + super::ROUTE_CONFIRMATION_WINDOW,
                    revision: None,
                });
                offer = Some(review);
            }
        }
        if order.is_empty() {
            lines.push("No supported trip fits the verified conditions. Check equipment, prices and time coverage in Evidence.".into());
            evidence.push(report.public_summary());
        }
        self.evidence = evidence;
        if !order.is_empty() && offer.is_none() {
            lines.push("Choose a displayed trip with “Preview option 1” or “Select mining”. A preview changes no saved objective.".into());
        }
        if let Some(debt) = game.liabilities.last() {
            lines.push(format!("Before departure, check local access and settlement in Transactions. Latest unresolved journal entry · {}", debt.label()));
        }
        self.order = order;
        Some((lines.join("\n"), offer))
    }
}

fn pick(q: &str, order: &[(Domain, String)]) -> Option<Result<(Domain, String), String>> {
    let which = [
        "create a mission for ",
        "make a mission for ",
        "preview ",
        "select ",
        "choose ",
        "propose ",
        "go with ",
        "let's do ",
    ]
    .iter()
    .find_map(|p| q.strip_prefix(p))?;
    let which = which.strip_prefix("the ").unwrap_or(which);
    let which = which.strip_prefix("option ").unwrap_or(which);
    let which = which.strip_suffix(" option").unwrap_or(which);
    let index = match which {
        "first" | "the first one" => Some(0),
        "second" | "the second one" => Some(1),
        _ => which.parse::<usize>().ok().and_then(|n| n.checked_sub(1)),
    };
    let row = if let Some(i) = index {
        order.get(i)
    } else {
        order.iter().find(|(d, _)| {
            d.label().eq_ignore_ascii_case(which) || (*d == Domain::Trading && which == "trade")
        })
    };
    Some(row.cloned().ok_or_else(|| {
        "Choose a ranked option from the current comparison. No mission proposed.".into()
    }))
}

impl AssistantService {
    pub(crate) fn income_recommendation(
        &self,
        game: &nexus_model::GameState,
    ) -> Option<(String, String)> {
        let turn = self.income.as_ref()?;
        let key = turn.key.as_ref()?;
        turn.cache.fresh_income_report(key)?;
        if turn.origin != game.location.system
            || turn.hull != game.aboard()
            || game.awaiting_loadout
        {
            return None;
        }
        turn.summary.clone()
    }

    pub(crate) fn prepare_income_market(
        &mut self,
        ctx: &egui::Context,
        model: &Model,
        live: bool,
        frontier: &mut crate::frontier::Frontier,
        rt: &tokio::runtime::Handle,
    ) {
        let Some(turn) = self.income.as_mut() else {
            return;
        };
        let Some(start) = turn.pending else { return };
        if !live
            || turn.flight.is_some()
            || turn.refresh.is_some()
            || Scope::capture(model, AssessmentEvidence::capture(model, live)).as_ref()
                != Some(&turn.scope)
        {
            return;
        }
        if let Some(message) = frontier.income_market(model, ctx, rt) {
            turn.refresh = Some(message.into());
        } else if start.elapsed() >= std::time::Duration::from_secs(4) {
            turn.refresh = Some(
                "No confirmed dock refresh within four seconds. Checking local quotes.".into(),
            );
        } else {
            turn.wait_market = true;
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
            return;
        }
        turn.wait_market = false;
    }

    pub(crate) fn trip_submitted(&mut self) {
        if let Some(turn) = &mut self.income {
            turn.retire_results();
        }
        self.retire_objective_context();
    }

    pub(crate) fn pending_trip(&self) -> bool {
        self.income.as_ref().and_then(|t| t.preview.as_ref()).is_some_and(|p|
            self.objective_offer.as_ref().is_some_and(|plan|plan.trip.as_ref()==Some(&p.choice) && plan.offer.draft==p.draft))
    }

    pub(crate) fn trip_controls(
        &mut self,
        ui: &mut egui::Ui,
        model: &Model,
        live: bool,
        snapshot: Option<(&crate::objectives::Memory, i64)>,
        input: &mut String,
    ) -> Option<crate::objectives::Command> {
        let turn = self.income.as_mut()?;
        let p = turn.preview.as_ref()?.clone();
        let saved = snapshot.is_some_and(|(m, _)| m.pending_plan == self.objective_offer && m.pending_plan.is_some());
        let fresh = self.objective_offer.as_ref().is_some_and(|plan|plan.current(model))
            && Instant::now() < p.expires
            && !turn.expired(
                model,
                live,
                snapshot.filter(|_| !turn.shared.is_empty()).map(|s| s.0),
            );
        let ready = saved && fresh && snapshot.is_some_and(|(m, r)| {
                (Some(r) == p.revision || (p.revision.and_then(|v|v.checked_add(1)) == Some(r)
                        && m.pending_plan == self.objective_offer))
                    && m.mission_available()
                    && !m.active.is_some_and(|id| m.has_current_mission(id))
            });
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_secs(1));
        let action=ui.group(|ui|{
            ui.set_max_width(ui.available_width().min(580.));
            ui.heading("Pending mission");
            egui::ScrollArea::vertical().max_height(ui.ctx().content_rect().height()*0.48).show(ui,|ui|{
                ui.label(&p.draft.constraints);
                ui.label(&p.detail);
                for (i,step) in p.choice.preview_steps().enumerate(){ui.label(format!("{}. {step}",i+1));}
                ui.label(p.choice.journal_conditions());
                ui.strong("Accepting activates a new income objective in place of the current objective.");
                if !ready {ui.label("Check objective storage, active missions and live evidence. Refresh before accepting.");}
            });
            ui.horizontal_wrapped(|ui|{
                if ui.add_enabled(ready,egui::Button::new("Accept mission")).clicked(){return 1;}
                if ui.add_enabled(input.is_empty(), egui::Button::new("Modify"))
                    .on_disabled_hover_text("Finish or clear your Ask draft first.").clicked(){return 2;}
                if ui.add_enabled(saved, egui::Button::new("Cancel"))
                    .on_disabled_hover_text("Waiting for the saved proposal.").clicked(){return 3;}
                0
            }).inner
        }).inner;
        match action {
            1 => {
                turn.preview = None;
                turn.render(
                    AssessmentEvidence::capture(model, live),
                    Some(p.row.clone()),
                );
                if turn.preview.as_ref().is_some_and(|fresh| {
                    fresh.choice == p.choice && fresh.draft == p.draft && fresh.detail == p.detail
                }) {
                    turn.preview = Some(p.clone());
                    return Some(crate::objectives::Command::ApproveIncomeTrip {
                        draft: p.draft,
                        choice: p.choice,
                    });
                }
                if input.is_empty() {
                    *input = "Refresh income".into();
                }
            }
            2 => {
                *input = turn.modify_request(&p, fresh);
                turn.preview = None;
            }
            3 => {
                // A failed storage decision must leave the same review available.
                return Some(crate::objectives::Command::ResolvePlan {
                    expected:self.objective_offer.clone()?, accept:false,
                });
            }
            _ => (),
        }
        None
    }

    pub(super) fn income_turn(
        &mut self,
        question: &str,
        ctx: mission::Context<'_>,
        verified: bool,
    ) -> bool {
        let q = question
            .trim_end_matches(['?', '!', '.'])
            .to_lowercase()
            .replace('’', "'")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        let q = q.strip_prefix("please ").unwrap_or(&q).to_owned();
        let best = matches!(
            q.as_str(),
            "create a mission for the best option"
                | "create a mission for the best one"
                | "create a mission for the best"
                | "create the best mission"
                | "create a mission for that option"
                | "create a mission for the top option"
                | "turn the best option into a mission"
                | "make a mission for the best option"
                | "propose the best option"
        ) || (self.income.is_some()
            && matches!(
                q.as_str(),
                "create a mission"
                    | "create the mission"
                    | "make a mission"
                    | "make that a mission"
            ));
        let (base, refinements) = refinements(&q);
        let q = if !refinements.is_empty()
            && (broad(&base).is_some()
                || !comparison_domains(&base).is_empty()
                || base == "compare income"
                || self.income.is_some() && economic_followup(&base))
        {
            base
        } else {
            q
        };
        let compare = comparison_domains(&q);
        let start = broad(&q)
            .or_else(|| {
                (!compare.is_empty() || q == "compare income" && !refinements.is_empty())
                    .then_some(None)
            })
            .filter(|_| self.income.is_none());
        if best && self.income.is_none() {
            self.record_native(question,"No current ranked trip. Ask for an income comparison before selecting the best option.".into(),vec![],Instant::now());
            return true;
        }
        if self.income.is_some() && matches!(q.as_str(), "reset income" | "start over with income")
        {
            self.income = None;
            self.record_native(
                question,
                "Income conditions cleared. Ask for a new comparison.".into(),
                vec![],
                Instant::now(),
            );
            return true;
        }
        if start.is_none() && self.income.is_none() {
            return false;
        }
        // The ordinary Ask surface supplies a search context. Pure native calls
        // without a research driver keep the immediate local comparison.
        if ctx.searches.is_none() && crate::objectives::comparison::income_question(question) {
            return false;
        }
        let now = Instant::now();
        let e = AssessmentEvidence::capture(ctx.model, ctx.live);
        let Some((scope, game)) = Scope::capture(ctx.model, e)
            .zip(e.game())
            .filter(|_| verified && e.verified_arrival())
        else {
            self.record_native(
                question,
                "Refresh the current commander and journal location before comparing trips.".into(),
                vec![],
                now,
            );
            return true;
        };
        if let Some(Some(place)) = broad(&q)
            && !place.eq_ignore_ascii_case(&game.location.system)
        {
            self.record_native(question,format!("Your current journal location is {}. Confirm the requested system on arrival before comparing local income.",game.location.system),vec![],now);
            return true;
        }
        self.hosted_mission = None;
        self.mission_anchor = None;
        let mut turn = if start.is_some() {
            Conversation {
                preview: None,
                previous: None,
                summary: None,
                evidence: vec![],
                focus: vec![],
                comparison_scope: vec![],
                leader: None,
                refresh: None,
                wait_market: false,
                scope,
                origin: game.location.system.clone(),
                radius: 40,
                conditions: Vec::new(),
                shared: Vec::new(),
                ship: None,
                hull: game.aboard(),
                cache: SearchEvidence::default(),
                key: None,
                pending: None,
                flight: None,
                order: Vec::new(),
            }
        } else {
            let mut prior = self.income.take().unwrap();
            if prior.scope != scope || prior.origin != game.location.system {
                self.record_native(
                    question,
                    "Location or commander changed. Ask for a new income comparison.".into(),
                    vec![],
                    now,
                );
                return true;
            }
            prior.preview = None;
            let selection = if best {
                Some(prior.order.first().filter(|_|prior.leader.is_some()).cloned().ok_or_else(||"No positive comparison available. Choose a specific displayed option for review.".to_string()))
            } else {
                pick(&q, &prior.order)
            };
            if let Some(pick) = selection {
                let (answer, draft) = match pick {
                    Err(reason) => (reason, None),
                    Ok(row) => prior.render(e, Some(row.clone()))
                        .filter(|(_,draft)| draft.is_some() && (!best ||
                            (prior.order.first() == Some(&row)
                                && prior.preview.as_ref().is_some_and(|p| Some(&p.choice) == prior.leader.as_ref()))))
                        .unwrap_or_else(|| (
                            "The candidate or evidence changed. Ask “What would earn more?” to refresh before selecting.".into(), None
                        )),
                };
                self.record_native(question, answer, prior.evidence.clone(), now);
                if draft.is_none() {
                    prior.preview = None;
                }
                if let Some(p) = &mut prior.preview {
                    p.revision = ctx.snapshot.map(|s| s.1);
                    self.stage_plan(super::PendingPlan {
                        offer: super::ObjectiveOffer { draft: p.draft.clone() },
                        native: true,
                        trip: Some(p.choice.clone()),
                        evidence: super::PlanEvidence::capture(ctx.model),
                        explanation: self.exchanges.last().and_then(|e|e.answer.as_ref()?.as_ref().ok()).cloned().unwrap_or_default(),
                    });
                }
                self.income = Some(prior);
                return true;
            }
            if let Some(limit) = q
                .strip_prefix("i only have ")
                .or_else(|| q.strip_prefix("i have about "))
                .or_else(|| q.strip_prefix("i have "))
            {
                let limit = limit.strip_prefix("about ").unwrap_or(limit);
                let condition = format!("within {limit}");
                let mut check = goal::interpret("Maximize income").unwrap();
                check.constraints = condition.clone();
                if !IncomeIntent::from_draft(&check)
                    .is_some_and(|i| i.minutes.is_some() && i.unresolved.is_empty())
                {
                    self.record_native(
                        question,
                        "Give the time available in whole minutes or hours.".into(),
                        vec![],
                        now,
                    );
                    self.income = Some(prior);
                    return true;
                }
                prior.conditions.retain(|c| !c.starts_with("within "));
                if !prior.conditions.contains(&condition) {
                    prior.conditions.push(condition);
                }
            } else if matches!(
                q.as_str(),
                "i don't want combat"
                    | "i don't want to do combat"
                    | "no combat"
                    | "avoid combat"
                    | "without combat"
                    | "i do not want combat"
            ) {
                if !prior.conditions.iter().any(|s| s == "no combat") {
                    prior.conditions.push("no combat".into());
                }
            } else if let Some(activity) = [
                "no ",
                "avoid ",
                "exclude ",
                "without ",
                "i don't want to do ",
                "i do not want to do ",
            ]
            .iter()
            .find_map(|p| q.strip_prefix(p))
            .filter(|s| {
                !s.is_empty()
                    && s.split_whitespace().all(|w| {
                        matches!(w, "and" | "or") || Domain::ALL.iter().any(|d| d.mentioned(w))
                    })
            }) {
                let clause = format!("no {activity}");
                if !prior.conditions.contains(&clause) {
                    prior.conditions.push(clause);
                }
            } else if q == "use my fleet" {
                prior.ship = None;
            } else if let Some(name) = q
                .strip_prefix("use my ")
                .or_else(|| q.strip_prefix("what about my "))
            {
                prior.ship = Some(name.into());
            } else if matches!(
                q.as_str(),
                "use my fleet" | "compare my fleet" | "use any ship" | "use the fleet"
            ) {
                prior.ship = None;
            } else if q == "use current ship"
                || q == "what would be most profitable with my current ship"
            {
                prior.ship = None;
            } else if matches!(
                q.as_str(),
                "find something closer" | "something closer" | "closer"
            ) {
                prior.radius = (prior.radius / 2).max(1);
            } else if compare.is_empty()
                && broad(&q).is_none()
                && !economic_followup(&q)
                && !matches!(
                    q.as_str(),
                    "would i make more money mining or doing exobiology"
                        | "compare mining and exobiology"
                        | "mining or exobiology"
                        | "would i make more money mining or exobiology"
                        | "which pays more, mining or exobiology"
                        | "what would earn more"
                        | "what pays more"
                        | "refresh income"
                        | "compare again"
                )
            {
                self.income = Some(prior);
                return false;
            }
            prior
        };
        for clause in refinements {
            if !turn.conditions.contains(&clause) {
                turn.conditions.push(clause);
            }
        }
        if q.contains("current ship") {
            turn.ship = Some(
                game.aboard()
                    .map_or_else(|| "current ship".into(), |id| id.to_string()),
            );
        }
        if q.starts_with("compare ") && !compare.is_empty() {
            turn.comparison_scope.clone_from(&compare);
        } else if !matches!(q.as_str(), "refresh income" | "compare again")
            && (broad(&q).is_some() || q == "compare income" || !compare.is_empty())
        {
            turn.comparison_scope.clear();
        }
        if !compare.is_empty() || !matches!(q.as_str(), "refresh income" | "compare again") {
            turn.focus = compare;
        }
        turn.summary = None;
        turn.evidence.clear();
        turn.hull = game.aboard();
        turn.previous = turn.order.first().cloned();
        turn.refresh = None;
        turn.leader = None;
        turn.order.clear();
        turn.cache = SearchEvidence::default();
        turn.key = None;
        let draft = turn.draft(game);
        if let Err(reason) = draft {
            self.record_native(question, reason, vec![], now);
        } else {
            self.record_native(question, String::new(), vec![], now);
            self.exchanges.last_mut().unwrap().answer = None;
            turn.pending = Some(now);
            self.status = Some("Comparing local income opportunities…".into());
        }
        self.income = Some(turn);
        true
    }

    pub(super) fn poll_income(
        &mut self,
        ctx: &egui::Context,
        mut tools: NexusTools,
        model: &Model,
        live: bool,
        regional: Option<Request>,
        preferences: Option<&crate::objectives::Memory>,
    ) {
        let Some(turn) = self.income.as_mut() else {
            return;
        };
        let Some(started) = turn.pending else { return };
        if turn.wait_market && started.elapsed() < std::time::Duration::from_secs(4) {
            return;
        }
        let e = AssessmentEvidence::capture(model, live);
        let result = (|| -> Result<Option<String>, &'static str> {
            if Scope::capture(model, e).as_ref() != Some(&turn.scope) || !e.verified_arrival() {
                return Err("Research stopped because the live commander or location changed.");
            }
            if started.elapsed() >= QUESTION_TIMEOUT {
                return Err("Research timed out. Refresh the comparison.");
            }
            let shared = shared_conditions(preferences);
            if turn.key.is_some() && shared != turn.shared {
                return Err("Shared preferences changed. Refresh the comparison.");
            }
            turn.shared = shared;
            let key = turn.context(e).ok_or(
                "Cannot verify the requested ship, region or conditions. Refresh before comparing.",
            )?;
            if let Some(f) = &mut turn.flight {
                if !turn.key.as_ref().is_some_and(|k| k.same_research(&key)) {
                    return Err(
                        "Ship, location or evidence changed during research. Refresh the comparison.",
                    );
                }
                let Some(report) = f.job.poll_outcome() else {
                    return Ok(None);
                };
                let report = report
                    .ok()
                    .flatten()
                    .ok_or("Income research was interrupted. Refresh the comparison.")?;
                turn.cache
                    .set_regional(Some((key.clone(), report.regional.clone())));
                turn.cache.set_income_report(key, report);
                let (text, _) = turn
                    .render(e, None)
                    .ok_or("Evidence is no longer current. Refresh the comparison.")?;
                return Ok(Some(text));
            }
            let game = e.game().ok_or("Journal unavailable.")?;
            let position = game
                .location
                .star_pos
                .is_some_and(|p| p.iter().all(|v| v.is_finite()));
            let jump = crate::tours::jump_range(game);
            let owner = CommanderScope::capture(model);
            let cancel = Arc::new(AtomicBool::new(false));
            let stop = cancel.clone();
            let deadline = started + QUESTION_TIMEOUT;
            tools.commander_scope = Some(owner.clone());
            tools.ask_work = Some(crate::ai_tools::AskWork {
                stop: stop.clone(),
                deadline,
                db_budget: nexus_galaxy::ReadBudget::new(5000, stop.clone(), deadline),
            });
            turn.key = Some(key.clone());
            let request = regional.filter(|r| {
                !crate::launch::local_only() && position && r.valid_for(&turn.scope, &turn.origin)
            });
            let job = Job::spawn(ctx, move || {
                if !owner.matches(&tools.model.read()) || stop.load(Ordering::Acquire) {
                    return None;
                }
                let research = Research::new(&tools, &key, position)?.with_readiness(&tools);
                let mut report = research.finish();
                if stop.load(Ordering::Acquire) || !owner.matches(&tools.model.read()) {
                    return None;
                }
                research.regional(&tools, request.as_ref(), jump, &mut report);
                (!stop.load(Ordering::Acquire) && owner.matches(&tools.model.read()))
                    .then_some(report)
            });
            turn.flight = Some(Flight { cancel, job });
            ctx.request_repaint_after(QUESTION_TIMEOUT);
            Ok(None)
        })();
        let answer = match result {
            Ok(None) => return,
            Ok(Some(text)) => text,
            Err(reason) => reason.into(),
        };
        turn.flight = None;
        turn.pending = None;
        self.status = None;
        if let Some(last) = self.exchanges.last_mut() {
            last.native_evidence = turn.evidence.clone();
            last.answer = Some(Ok(answer));
            if let Some(usage) = &mut last.usage {
                usage.elapsed = started.elapsed();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages::exobio::evidence::{colonia_fixture, colonia_income_searches};
    use nexus_journal::Timestamp;

    fn submit(s: &mut AssistantService, m: &Model, q: &str) {
        s.submit_question_with_searches(
            q.into(),
            m,
            true,
            None,
            Some(&SearchEvidence::default()),
            |_, _| panic!("no model fallback for {q}"),
        );
    }
    fn tools(m: &Model, rt: &tokio::runtime::Runtime) -> NexusTools {
        NexusTools {
            model: Arc::new(parking_lot::RwLock::new(m.clone())),
            commander_scope: None,
            ask_work: None,
            db: None,
            index: Default::default(),
            rt: rt.handle().clone(),
            spansh: nexus_spansh::Spansh::new(),
            routes: Default::default(),
            frontier: None,
            caller: crate::ai_tools::Caller::LocalAsk,
            budget: 5000,
        }
    }
    fn wait(s: &mut AssistantService, m: &Model, rt: &tokio::runtime::Runtime) {
        let ctx = egui::Context::default();
        for _ in 0..200 {
            s.poll_income(&ctx, tools(m, rt), m, true, None, None);
            if !s.busy() {
                return;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        panic!("native lookup did not complete");
    }
    const QUESTION: &str = "What's the fastest way for me to make money in Colonia?";

    #[test]
    fn m1_named_comparison_and_broad_income_research() {
        let (m, _, _) = colonia_fixture(false);
        let mut s = AssistantService::default();
        s.sync_scope(&AiSettings::default(), &m);
        let rt = tokio::runtime::Runtime::new().unwrap();
        let intent = |s: &AssistantService| {
            IncomeIntent::from_draft(
                &s.income
                    .as_ref()
                    .unwrap()
                    .draft(m.active().unwrap())
                    .unwrap(),
            )
            .unwrap()
        };
        submit(
            &mut s,
            &m,
            "Compare mining and trading within 35 minutes without combat",
        );
        let narrow = intent(&s);
        assert_eq!(narrow.minutes, Some(35));
        for d in Domain::ALL {
            assert_eq!(
                narrow.allows(d),
                matches!(d, Domain::Trading | Domain::Mining)
            );
        }
        wait(&mut s, &m, &rt);
        submit(&mut s, &m, "Refresh income");
        assert!(!intent(&s).allows(Domain::Exploration));
        wait(&mut s, &m, &rt);
        submit(&mut s, &m, QUESTION);
        let broad = intent(&s);
        assert!(broad.allows(Domain::Exobiology) && broad.allows(Domain::Exploration));
        assert!(!broad.allows(Domain::Combat));
        assert_eq!(broad.minutes, Some(35));
        s.stop();
    }

    #[test]
    fn independent_lookup_followups_stop_and_ship_scope() {
        let (mut m, _, _) = colonia_fixture(false);
        let mut s = AssistantService::default();
        s.sync_scope(&AiSettings::default(), &m);
        let rt = tokio::runtime::Runtime::new().unwrap();
        let g = m.active_mut().unwrap();
        let mut ship = nexus_model::fleet::Ship::new(8, "type11");
        ship.type_name = "Type-11 Prospector".into();
        g.fleet.ships.insert(8, ship);
        let mut cutter = nexus_model::fleet::Ship::new(9, "cutter");
        cutter.type_name = "Imperial Cutter".into();
        g.fleet.ships.insert(9, cutter);
        for q in [
            QUESTION,
            "I only have 45 minutes.",
            "I don't want combat.",
            "Find something closer.",
            "What would earn more?",
        ] {
            submit(&mut s, &m, q);
            assert!(s.busy(), "{q}");
            wait(&mut s, &m, &rt);
            let text = s
                .exchanges
                .last()
                .unwrap()
                .answer
                .as_ref()
                .unwrap()
                .as_ref()
                .unwrap();
            assert!(text.contains("One-time research"), "{text}");
        }
        for (q, id) in [("Use my Type-11.", 8), ("What about my Cutter?", 9)] {
            submit(&mut s, &m, q);
            let text = s
                .exchanges
                .last()
                .unwrap()
                .answer
                .as_ref()
                .unwrap()
                .as_ref()
                .unwrap();
            assert!(
                text.contains(&format!("ship {id}")) && text.contains("Board it"),
                "{text}"
            );
        }
        submit(&mut s, &m, "Use my current ship");
        assert!(!s.busy() && !s.pending_trip());
        assert!(s.exchanges.last().unwrap().answer.as_ref().unwrap().as_ref().unwrap().contains("Board your ship"));
        let ts = m.active().unwrap().location.last_arrival;
        let line = r#"{"Ship":"sidewinder","ShipID":7,"CargoCapacity":20,"MaxJumpRange":20.0,"Rebuy":300,"Modules":[{"Slot":"Slot02","Item":"Int_DetailedSurfaceScanner_Tiny","On":true,"Health":1.0}]}"#;
        m.apply(&nexus_journal::EventCtx { ts:Timestamp(ts.0+1), name:"Loadout", line, live:false },
            &nexus_journal::Event::parse("Loadout",line).unwrap(), &mut nexus_model::Alerts::disabled());
        submit(&mut s, &m, "Use my current ship");
        let draft = s
            .income
            .as_ref()
            .unwrap()
            .draft(m.active().unwrap())
            .unwrap();
        let intent = IncomeIntent::from_draft(&draft).unwrap();
        assert_eq!(intent.minutes, Some(45));
        assert_eq!(intent.radius, Some((20, None)));
        assert!(!intent.allows(Domain::Combat));
        s.poll_income(
            &egui::Context::default(),
            tools(&m, &rt),
            &m,
            true,
            None,
            None,
        );
        let cancel = s
            .income
            .as_ref()
            .unwrap()
            .flight
            .as_ref()
            .unwrap()
            .cancel
            .clone();
        s.stop();
        assert!(cancel.load(Ordering::Acquire) && !s.busy() && s.income.is_none());
        assert_eq!(s.session_usage(), (0, 0));
        submit(&mut s, &m, QUESTION);
        m.active_mut().unwrap().location.system = "Elsewhere".into();
        wait(&mut s, &m, &rt);
        assert!(s.income.as_ref().unwrap().order.is_empty());
        assert!(s.objective_offer.is_none());
    }

    #[test]
    fn hosted_trade_result_uses_checked_prices_and_pads() {
        use serde_json::json;
        let mut data = json!({"capital_cr":600000, "free_cargo_t":226,"station_search_pad":"M",
            "routes":[{"commodity":"Copper","tonnes":226,"hop_ly":3,"profit_per_trip":1,
            "buy_at":{"station":"Alpha","system":"A","system_address":1,"market_id":1,"max_pad":"M",
                "price":2312,"stock":250,"distance_ly":1,"age_hours":0.1},
            "sell_at":{"station":"Beta","system":"B","system_address":2,"market_id":2,"max_pad":"L",
                "price":15292,"demand":300,"distance_ly":2,"age_hours":0.2}}]});
        let answer = |data: &serde_json::Value| {
            trade_answer(&[Turn::ToolResult {
                call_id: "route".into(),
                name: "trade_routes".into(),
                content: data.to_string(),
                is_error: false,
            }])
        };
        assert!(answer(&data).contains("2,933,480"));
        data["routes"][0]["sell_at"]["max_pad"] = json!("S");
        assert!(!answer(&data).contains("2,933,480"));
        data["routes"][0]["sell_at"]["max_pad"] = json!("M");
        data["free_cargo_t"] = json!(225);
        assert!(!answer(&data).contains("2,933,480"));
        assert_eq!(broad("which of my ships will make the most money in colonia"),Some(Some("colonia")));
        let (q, clauses) =
            refinements("compare exploration and trading within 35 minutes without mining");
        assert_eq!(clauses, ["no mining", "within 35 minutes"]);
        assert_eq!(
            comparison_domains(&q),
            [Domain::Trading, Domain::Exploration]
        );
    }

    #[test]
    fn colonia_gameplay_dispatch_and_mission_controls() {
        replay_income(false);
    }

    #[test]
    fn simulated_hosted_colonia_conversation() {
        replay_income(true);
    }

    fn replay_income(hosted: bool) {
        use serde_json::{Value, json};
        struct LocalData(bool);
        impl ToolHost for LocalData {
            fn tools(&self) -> Vec<ToolSpec> {
                Vec::new()
            }
            fn call(&self, name: &str, args: &Value) -> Result<Value, String> {
                let now = nexus_journal::Timestamp::now().0;
                match name {
                    "trade_routes" => Ok(
                        json!({"capital_cr": 448000000, "free_cargo_t": 226, "routes":[{
                            "commodity":"Silver", "commodity_symbol":"silver", "tonnes":226,"hop_ly":2,
                            "buy_at":{"station":"Jaques Station", "system":"Colonia", "system_address":12345,
                                "market_id":50, "observed_unix":now-60,"price":2312,"stock":226,"age_hours":0.02,"distance_ly":0},
                            "sell_at":{"station":"Fixture Buyer", "system":"Nearby", "system_address":2,
                                "market_id":70, "observed_unix":now-60,"price":15292,"demand":226,"age_hours":0.02,"distance_ly":2}
                        }]}),
                    ),
                    "mining_hotspots" if args["commodity"] == "Platinum" => Ok(json!({
                        "commodity":"Platinum","commodity_symbol":"platinum",
                        "hotspots":[{"ring":"Ring B", "system":"Nearby", "system_address":2,
                            "distance_ly":2,"ring_type":"Metallic"}],
                        "best_sell_prices":[{"system":"Colonia","station":"Fixture Buyer","market_id":50,
                            "system_address":12345,"price":287956,"demand":226,
                            "observed_unix":now-60,"fleet_carrier":false,"distance_ly":0}]
                    })),
                    "conflicts_near" if self.0 => panic!("combat excluded"),
                    "mining_hotspots" | "conflicts_near" => Ok(json!({})),
                    "exobiology_here" => Ok(json!({"bio_bodies": []})),
                    "nearest_service" if args["service"] == "vista_genomics" => {
                        Ok(json!({"stations":[{
                            "station":"Fixture Vista","system":"Colonia","distance_ly":0,
                        }]}))
                    }
                    _ => panic!("unexpected controlled lookup {name}"),
                }
            }
        }
        let (mut m, mut memory, searches) = colonia_fixture(false);
        memory.enable_fixture_missions();
        memory.objectives[0].draft = goal::interpret("Maximize income").unwrap();
        let original = memory.clone();
        let mut s = AssistantService::default();
        let mut settings = AiSettings::default();
        if hosted {
            settings.provider = ProviderKind::OpenAi;
            settings.model = "gpt-5.4-mini".into();
            settings.openai_enabled = true;
        }
        s.sync_scope(&settings, &m);
        let t = m.active().unwrap().location.last_arrival.0;
        let line = r#"{"Ship":"lakonminer","ShipID":7,"CargoCapacity":256,"MaxJumpRange":20.0,"Rebuy":3000000,"Modules":[{"Slot":"SmallHardpoint1","Item":"Hpt_MiningToolV2_Fixed_Large","On":true,"Health":1.0},{"Slot":"Slot01","Item":"Int_Refinery_Size2_Class1","On":true,"Health":1.0},{"Slot":"Slot02","Item":"Int_DetailedSurfaceScanner_Tiny","On":true,"Health":1.0}]}"#;
        m.apply(
            &nexus_journal::EventCtx {
                ts: Timestamp(t + 1),
                name: "Loadout",
                line,
                live: false,
            },
            &nexus_journal::Event::parse("Loadout", line).unwrap(),
            &mut nexus_model::Alerts::disabled(),
        );
        let line = r#"{"StarSystem":"Colonia","SystemAddress":12345,"StationName":"Jaques Station","MarketID":50}"#;
        m.apply(
            &nexus_journal::EventCtx {
                ts: Timestamp(t + 2),
                name: "Docked",
                line,
                live: false,
            },
            &nexus_journal::Event::parse("Docked", line).unwrap(),
            &mut nexus_model::Alerts::disabled(),
        );
        let g = m.active_mut().unwrap();
        g.fleet.current_mut().unwrap().type_name = "Type-11 Prospector".into();
        let mut stored = g.fleet.current().unwrap().clone();
        stored.id = 8;
        stored.name = "Hauler Eight".into();
        stored.ship_type = "cutter".into();
        stored.type_name = "Imperial Cutter".into();
        stored.cargo_capacity = 512;
        stored.location.market_id = Some(50);
        stored.location.system = Some("Colonia".into());
        g.fleet.ships.insert(8, stored);
        g.cmdr.credits = 451000000;
        g.history.credit_sample(Timestamp(t + 2), g.cmdr.credits);
        g.inventory.cargo.updated = Timestamp(t + 2);
        g.inventory
            .cargo
            .items
            .push(nexus_model::inventory::CargoEntry {
                symbol: "water".into(),
                name: "Water".into(),
                count: 30,
                stolen: 0,
                mission_id: None,
            });
        g.fleet.measurements.refuel = Some((Timestamp(t + 1), 100, 10.));
        g.history.jumps.push(nexus_model::history::JumpRecord {
            ts: Timestamp(t + 1),
            ship: Some(7),
            system: "Colonia".into(),
            address: 12345,
            pos: None,
            dist: 10.,
            fuel_used: 1.,
            carrier: false,
        });
        g.history.ledger(
            Timestamp(t + 1),
            nexus_model::history::LedgerCategory::Repairs,
            -500,
            "repair",
        );
        g.history.ledger.last_mut().unwrap().ship = Some(7);
        let ask = |s: &mut AssistantService, q: &str| {
            s.submit_question_with_searches(
                q.into(),
                &m,
                true,
                Some((&memory, 1)),
                Some(&searches),
                |_, _| panic!("paid fallback"),
            )
        };

        let rt = tokio::runtime::Runtime::new().unwrap();
        for (i, q) in [
            "I'm in Colonia and want to make as much money as possible. What should I do?",
            "I have about 45 minutes.",
            "I don't want to do combat.",
            "What would be most profitable with my current ship?",
            "Would I make more money mining or doing exobiology?",
        ]
        .into_iter()
        .enumerate()
        {
            ask(&mut s, q);
            assert!(s.busy(), "{q}");
            let turn = s.income.as_mut().unwrap();
            let key = turn.context(AssessmentEvidence::capture(&m, true)).unwrap();
            let mut report = Research::new(&LocalData(i >= 2), &key, true)
                .unwrap()
                .with_readiness(&tools(&m, &rt))
                .finish();
            report.regional = colonia_income_searches(&m, None);
            turn.key = Some(key);
            turn.flight = Some(Flight {
                cancel: Default::default(),
                job: Job::spawn(&egui::Context::default(), move || Some(report)),
            });
            wait(&mut s, &m, &rt);
            let text = s
                .exchanges
                .last()
                .unwrap()
                .answer
                .as_ref()
                .unwrap()
                .as_ref()
                .unwrap();
            assert!(text.contains("226 t") && text.contains("Silver"), "{text}");
            assert!(
                text.contains("2,933,480")
                    && text.contains("522,512")
                    && text.contains("3,455,992"),
                "{text}"
            );
            assert_eq!(text.contains("Hauler Eight"), i < 3, "{text}");
            if i < 3 {
                assert!(
                    text.contains("482 t free") && text.contains("same station"),
                    "{text}"
                );
            }
            let turn = s.income.as_ref().unwrap();
            let game = m.active().unwrap();
            let draft = turn.draft(game).unwrap();
            let intent = IncomeIntent::from_draft(&draft).unwrap();
            assert_eq!(intent.ship.as_deref(), (i >= 3).then_some("7"));
            assert_eq!(intent.minutes, (i >= 1).then_some(45));
            assert_eq!(intent.allows(Domain::Combat), i < 2);
            assert!(
                [
                    Domain::Mining,
                    Domain::Exobiology,
                    Domain::Exploration,
                    Domain::Trading
                ]
                .into_iter()
                .all(|d| intent.allows(d))
            );
            if i == 4 {
                assert!(text.contains("Mining vs Exobiology"));
            }
            let dashboard = s.income_recommendation(game).unwrap();
            assert!(dashboard.0.contains(turn.order[0].0.label()));
            assert!(dashboard.1.contains("2,933,480") || i == 0);
            assert!(text.contains("226 t available") && text.contains("30 t aboard"));
            if hosted {
                let mem = preview_memory(game, draft).unwrap();
                let evidence =
                    AssessmentEvidence::capture(&m, true).with_searches(Some(&turn.cache));
                let context =
                    crate::assistant::executive::hosted_income_context((&mem, 1), evidence)
                        .unwrap();
                crate::assistant::executive::simulate_income(
                    context,
                    &turn.order[0].1,
                    intent.minutes,
                );
            }
            if i >= 1 {
                assert!(
                    text.contains("Conditional exobiology")
                        && text.contains("45 minutes")
                        && text.contains("11 t")
                        && text.contains("287,956"),
                    "{text}"
                );
            }
            if i >= 2 {
                assert!(text.contains("no combat"), "{text}");
            }
        }
        for label in ["Modify", "Cancel", "Accept mission"] {
            ask(&mut s, "Create a mission for the best option.");
            assert!(s.pending_trip(), "{:?}", s.exchanges.last().unwrap().answer);
            let turn = s.income.as_ref().unwrap();
            let preview = turn.preview.as_ref().unwrap();
            assert_eq!(preview.choice.opportunity_id(), turn.order[0].1);
            assert!(preview.detail.contains("2,933,480"));
            assert!(preview.detail.contains("12–33 min"), "{}", preview.detail);
            let intent = IncomeIntent::from_draft(&preview.draft).unwrap();
            assert_eq!(intent.minutes, Some(45));
            assert_eq!(intent.ship.as_deref(), Some("7"));
            assert!(!intent.allows(Domain::Combat));
            let saved = crate::objectives::reopen_pending(s.objective_offer.clone().unwrap());
            assert_eq!(saved.pending_plan.as_ref().unwrap().trip.as_ref(),Some(&preview.choice));
            let mut staged = memory.clone();
            staged.pending_plan = saved.pending_plan;
            s.sync_plan(&staged);
            if label == "Modify" {
                let turn = s.income.as_mut().unwrap();
                let preview = turn.preview.clone().unwrap();
                assert_eq!(turn.modify_request(&preview, false), "Refresh income");
                let order = std::mem::take(&mut turn.order);
                assert_eq!(turn.modify_request(&preview, true), "Refresh income");
                turn.order = order;
                turn.order.push(preview.row.clone());
                assert_eq!(turn.modify_request(&preview, true), "Refresh income");
                turn.order.pop();
                let mut draft = "Unsent question".to_string();
                let mut review = crate::interaction::Screen::new(950., 720.);
                let mut draw = |ui: &mut egui::Ui| {
                    assert!(s.trip_controls(ui, &m, true, None, &mut draft).is_none());
                };
                review.settle(&mut draw);
                review.click("Modify", &mut draw);
                review.click("Cancel", &mut draw);
                assert_eq!(draft, "Unsent question");
                assert!(s.pending_trip());
            }
            let mut screen = crate::interaction::Screen::new(950., 720.);
            let mut input = String::new();
            let mut command = None;
            let mut draw = |ui: &mut egui::Ui| {
                if let Some(c) = s.trip_controls(ui, &m, true, Some((&staged, 2)), &mut input) {
                    if matches!(c, crate::objectives::Command::ApproveIncomeTrip { .. }) {
                        s.trip_submitted();
                    }
                    command = Some(c);
                }
            };
            screen.settle(&mut draw);
            screen.click(label, &mut draw);
            assert_eq!(s.pending_trip(), label == "Cancel");
            assert_eq!(input.starts_with("Preview option"), label == "Modify");
            if label == "Accept mission" {
                let Some(crate::objectives::Command::ApproveIncomeTrip { draft, choice }) = command
                else {
                    panic!("missing approval")
                };
                assert!(choice.matches_income_draft(&draft));
                assert!(
                    choice
                        .preview_steps()
                        .any(|step| step.contains("226 t Silver")),
                    "{:?}",
                    choice
                );
            } else if label == "Cancel" {
                assert!(matches!(command,Some(crate::objectives::Command::ResolvePlan{accept:false,..})));
                s.sync_plan(&staged);
                assert!(s.pending_trip());
                s.sync_plan(&memory);
                assert!(s.objective_offer.is_none());
                assert!(s.income.as_ref().unwrap().preview.is_none());
            } else {
                assert!(command.is_none());
                assert!(s.objective_offer.as_ref().unwrap().trip.is_some());
            }
            assert_eq!(original, memory);
        }
        assert_eq!(s.session_usage(), (0, 0));
    }
    #[test]
    fn selected_trip_uses_ephemeral_evidence_and_never_activates() {
        let (mut m, memory, searches) = colonia_fixture(false);
        let original = memory.clone();
        let mut s = AssistantService::default();
        s.sync_scope(&AiSettings::default(), &m);
        let t = m.active().unwrap().location.last_arrival.0;
        let line = r#"{"Ship":"sidewinder","ShipID":7,"CargoCapacity":20,"MaxJumpRange":20.0,"Rebuy":300,"Modules":[{"Slot":"Slot02","Item":"Int_DetailedSurfaceScanner_Tiny","On":true,"Health":1.0}]}"#;
        m.apply(
            &nexus_journal::EventCtx {
                ts: Timestamp(t + 1),
                name: "Loadout",
                line,
                live: false,
            },
            &nexus_journal::Event::parse("Loadout", line).unwrap(),
            &mut nexus_model::Alerts::disabled(),
        );
        let g = m.active_mut().unwrap();
        g.fleet.measurements.refuel = Some((Timestamp(t + 1), 100, 10.));
        g.history.jumps.push(nexus_model::history::JumpRecord {
            ts: Timestamp(t + 1),
            ship: Some(7),
            system: "Colonia".into(),
            address: 12345,
            pos: None,
            dist: 10.,
            fuel_used: 1.,
            carrier: false,
        });
        g.history.ledger(
            Timestamp(t + 1),
            nexus_model::history::LedgerCategory::Repairs,
            -500,
            "repair",
        );
        g.history.ledger.last_mut().unwrap().ship = Some(7);
        let ask = |s: &mut AssistantService, q: &str| {
            s.submit_question_with_searches(
                q.into(),
                &m,
                true,
                Some((&memory, 1)),
                Some(&searches),
                |_, _| panic!("paid fallback"),
            )
        };
        ask(&mut s, QUESTION);
        let e = AssessmentEvidence::capture(&m, true);
        let turn = s.income.as_mut().unwrap();
        let key = turn.context(e).unwrap();
        let mut report = Report::mining_fixture(&serde_json::json!({
            "commodity":"Platinum","commodity_symbol":"platinum",
            "hotspots":[{"ring":"Fixture A Ring","system":"Fixture Ring","system_address":10,"ring_type":"Metallic","distance_ly":4.0}],
            "best_sell_prices":[{"station":"Buyer Port","system":"Fixture Buyer","system_address":2,"market_id":70,
                "observed_unix":Timestamp::now().0-60,"demand":20,"price":200000,"distance_ly":5.0,"fleet_carrier":false}]
        }));
        report.regional = colonia_income_searches(&m, None);
        turn.key = Some(key);
        turn.flight = Some(Flight {
            cancel: Default::default(),
            job: Job::spawn(&egui::Context::default(), move || Some(report)),
        });
        let rt = tokio::runtime::Runtime::new().unwrap();
        wait(&mut s, &m, &rt);
        let result = s
            .exchanges
            .last()
            .unwrap()
            .answer
            .as_ref()
            .unwrap()
            .as_ref()
            .unwrap();
        assert!(
            result.contains("Estimated net") && result.contains("Consider "),
            "{result}"
        );
        ask(&mut s, "Preview option 2");
        let result = s
            .exchanges
            .last()
            .unwrap()
            .answer
            .as_ref()
            .unwrap()
            .as_ref()
            .unwrap();
        assert!(
            result.contains("Proposed mission") && result.contains("Step 2"),
            "{result}"
        );
        let proposed =
            IncomeIntent::from_draft(&s.income.as_ref().unwrap().preview.as_ref().unwrap().draft)
                .unwrap();
        assert!(proposed.destination.is_some() && proposed.allows(Domain::Exploration));
        assert!(!s.income.as_ref().unwrap().expired(&m, true, None));
        assert!(s.income.as_ref().unwrap().expired(&m, false, None));
        assert_eq!(original, memory);
        m.active_mut().unwrap().awaiting_loadout = true;
        submit(&mut s, &m, "Preview option 2");
        assert!(!s.objective_offer.as_ref().unwrap().current(&m));
        assert_eq!(s.session_usage(), (0, 0));
    }
}
