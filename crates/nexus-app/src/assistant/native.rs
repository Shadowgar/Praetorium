//! A conservative, whole-question dispatch for current commander facts.
use super::{AssistantService, Exchange, QuestionUsage};
use crate::objectives::assessment::{AssessmentEvidence, BalanceEvidence};
use crate::presentation::{Block, Evidence, ImageRef, MediaSubject, TextFormat, project};
use nexus_journal::Timestamp;
use nexus_model::Model;
use std::time::Instant;

pub(super) mod memory;
#[cfg(test)]
pub(crate) mod memory_tests;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Fact { Balance, System, Both, Objective, Fleet, FleetLocation(Option<usize>) }

fn fact(phrase: &str) -> Option<Fact> {
    match phrase {
        "how many credits do i have" | "how many credits do i have right now" | "how much money do i have"
        | "what is my credit balance" | "what's my credit balance"
        | "what is my current credit balance" | "what is my current balance" | "what's my current balance"
        | "what is my balance" | "what's my balance"
        | "show my credit balance" | "my current credit balance" | "credit balance" => Some(Fact::Balance),
        "what system am i in" | "what star system am i in"
        | "which system am i in" | "what system am i in right now" | "what system am i currently in"
        | "what is my current system" | "what's my current system"
        | "show my current system" | "current system" => Some(Fact::System),
        "what are my credits and current system" | "what are my credit balance and current system"
        | "show my credit balance and current system" | "credit balance and current system" => Some(Fact::Both),
        "what is my active objective" | "what's my active objective" | "show my active objective"
        | "what am i working on" => Some(Fact::Objective),
        "what ships do i own" | "which ships do i own" | "show me my fleet" | "list my ships" => Some(Fact::Fleet),
        "where is that ship" | "where is the other ship" => Some(Fact::FleetLocation(None)),
        _ => phrase.strip_prefix("where is the ").and_then(|rest| rest.strip_suffix(" ship"))
            .and_then(ordinal).map(|position| Fact::FleetLocation(Some(position))),
    }
}

fn classify(question: &str) -> Option<Fact> {
    let question = question.trim();
    let question = question.strip_suffix(['?', '.', '!']).unwrap_or(question);
    let normalized = question.replace('?', "'").to_ascii_lowercase();
    let normalized = normalized.split_whitespace().collect::<Vec<_>>().join(" ");
    let normalized = normalized.strip_prefix("please ")
        .or_else(|| normalized.strip_prefix("please, "))
        .unwrap_or(&normalized);
    fact(normalized).or_else(|| {
        let (first, second) = normalized.split_once(" and ")?;
        match (fact(first)?, fact(second)?) {
            (Fact::Balance, Fact::System) | (Fact::System, Fact::Balance) => Some(Fact::Both),
            _ => None,
        }
    })
}

/// Keep command recognition independent of the more permissive goal editor.
pub(super) fn income_command(question: &str) -> Option<crate::objectives::Draft> {
    if let Some(draft) = crate::objectives::goal::work_order(question)
        && crate::objectives::goal::researches_income(&draft) && draft.validate().is_ok()
    {
        return Some(draft);
    }
    if !nexus_ai::budget::TaskClass::is_income_objective(question) { return None; }
    crate::objectives::goal::interpret(question.trim().trim_end_matches('?')).ok()
        .filter(crate::objectives::goal::researches_income)
}

/// Recognize explicit draft requests before selecting a read-only mission scope.
/// Keep the goal editor’s precise non-income targets available through Ask.
pub(super) fn proposal_request(question: &str) -> bool {
    nexus_ai::budget::TaskClass::requests_proposal(question)
        || crate::objectives::goal::interpret(question).is_ok_and(|draft|
            !crate::objectives::goal::researches_income(&draft))
}

/// Scope gameplay reasoning to the active plan. This selects evidence only,
/// never an answer, a destination or a command.
pub(super) fn gameplay(question: &str) -> bool {
    question.split(|c: char| !c.is_ascii_alphanumeric()).any(|word| matches!(
        word.to_ascii_lowercase().as_str(),
        "mission" | "missions" | "planet" | "planets" | "star" | "stars" | "map" | "mapping"
        | "engineer" | "engineering" | "materials" | "tritium" | "mine" | "deliver"
        | "system" | "survey" | "exploration" | "exobiology" | "trade" | "mining" | "combat"
        | "income" | "money" | "profit" | "credits" | "payout" | "earn" | "earned"
        | "recommend" | "next" | "alternative" | "alternatives" | "opportunity" | "profitable"
    ))
}

// Consume the entire request before using the local station search. Unsupported
// conditions must not silently turn into a broader 50 ly recommendation.
fn vista_radius(words: &[&str]) -> Option<f64> {
    let mut radius = None;
    let mut iter = words.iter().copied();
    while let Some(word) = iter.next() {
        match word {
            "within" if radius.is_none() => {
                let raw = iter.next()?;
                let n = if let Some(n) = raw.strip_suffix("ly") {
                    n
                } else {
                    if iter.next()? != "ly" { return None; }
                    raw
                }.parse::<f64>().ok()?;
                if !(0.0..=50.0).contains(&n) { return None; }
                radius = Some(n);
            }
            "where" | "can" | "should" | "could" | "i" | "my" | "the" | "a" | "to"
            | "is" | "are" | "find" | "me" | "nearest" | "nearby" | "closest" | "sell"
            | "redeem" | "biological" | "organic" | "exobiology" | "bio" | "data"
            | "samples" | "vista" | "genomics" | "station" | "please" | "held" => (),
            _ => return None,
        }
    }
    Some(radius.unwrap_or(50.))
}

impl AssistantService {
    /// Return false only when the question belongs to the existing assistant path.
    #[cfg(test)]
    pub(crate) fn dispatch_native(&mut self, question: &str, model: &Model, live: bool, snapshot: Option<(&crate::objectives::Memory, i64)>) -> bool {
        self.dispatch_native_with_searches(question, model, live, snapshot, None)
    }

    pub(super) fn dispatch_native_with_searches(
        &mut self, question: &str, model: &Model, live: bool,
        snapshot: Option<(&crate::objectives::Memory, i64)>,
        searches: Option<&crate::pages::exobio::evidence::SearchEvidence>,
    ) -> bool {
        let started = Instant::now();
        if self.busy() || self.draining() {
            return true;
        }
        let verified = self.scope.as_ref().is_some_and(|scope| scope.commander.matches(model))
            && model.verified_fid().is_some();
        let within_limit = question.len() <= nexus_ai::agent::MAX_QUESTION_BYTES;
        if verified && within_limit {
            if let Some(gs)=model.active() && let Some(text)=mining_fleet(question, gs) {
                self.record_native(question,text,Vec::new(),started);
                return true;
            }
            if let Some((text, draft)) = crate::objectives::comparison::answer(
                question,
                AssessmentEvidence::capture(model, live).with_searches(searches),
                snapshot,
            ) {
                self.record_native(question, text.clone(), Vec::new(), started);
                if let Some((memory, _)) = snapshot
                    && let Some(id) = memory.active
                    && memory
                        .objective(id)
                        .is_some_and(|o| crate::objectives::goal::researches_income(&o.draft))
                    && let Some(ex) = self.exchanges.last_mut()
                {
                    ex.presentation.blocks = vec![
                        Block::text(text),
                        Block::Action(crate::presentation::Action::OpenObjective(id)),
                    ];
                }
                self.stage_native(draft, model);
                return true;
            }
            if let Some(query)=question.trim().to_lowercase().strip_prefix("codex "){
                let rows=crate::archive::lookup(Some(model),query.trim_matches(['?',' ']));
                self.record_native(question,if rows.is_empty(){"No matching local evidence.".into()}else{rows.join("\n")},Vec::new(),started);
                return true;
            }
            if !crate::refit::Order::integrated_request(&question.to_ascii_lowercase()) && let Some((text,draft))=crate::refit::answer(question,model){
                self.record_native(question,text,Vec::new(),started);
                self.stage_native(draft, model);
                return true;
            }
        }
        if within_limit && verified && let Some((text, draft)) = crate::ai_tools::engineering::proposal(
            question, AssessmentEvidence::capture(model, live),
        ) {
            self.record_native(question, text, Vec::new(), started);
            self.traders = draft.as_ref().map(|_| super::traders::Lookup::Start);
            self.stage_native(draft, model);
            return true;
        }
        let query = question.trim().trim_end_matches(['?', '.', '!']).to_ascii_lowercase();
        let words = query.split_whitespace().collect::<Vec<_>>();
        let has = |options: &[&str]| words.iter().any(|w| options.contains(w));
        let positive = within_limit && !has(&["no", "not", "don't", "never", "cancel", "without"]);
        if verified && positive && has(&["sell", "redeem", "nearby", "nearest", "where", "closest"])
            && (query.contains("vista genomics")
                || has(&["biological", "organic", "exobiology", "bio"]) && has(&["data", "samples"]))
        {
            let Some(radius) = vista_radius(&words) else {
                self.record_native(question, format!("Please clarify “{question}”. I can check held samples and Vista stations within a radius of up to 50 ly. I cannot verify all the requested conditions."), Vec::new(), started);
                return true;
            };
            let options = crate::objectives::opportunities::vista_options(
                AssessmentEvidence::capture(model, live).with_searches(searches), radius, has(&["nearest", "closest"]));
            let answer = if options.is_empty() {
                format!("No verified pairing of held samples and Vista services within {radius} ly. Check Exobiology inventory and refresh station data in Navigation.")
            } else {
                format!("Vista alternatives for held data within {radius} ly straight-line. Verify access before departure.\n{}", options.join("\n"))
            };
            self.record_native(question, answer, Vec::new(), started);
            return true;
        }
        if verified && within_limit && has(&["replan","recalculate","revise"]) && has(&["expedition","itinerary","objective","mission"]) {
            use crate::objectives::{assessment::{assess,AssessmentResult,Selection},plan::PlanInput};
            let evidence=AssessmentEvidence::capture(model,live).with_searches(searches);
            let mut lines=vec!["Reassessment for review. No objective or mission was changed.".to_owned()];
            if words.iter().any(|w|!matches!(*w,"replan"|"recalculate"|"revise"|"my"|"the"|"current"|"active"|"expedition"|"itinerary"|"objective"|"mission"|"please"|"now")) {
                lines.push(format!("I cannot safely apply the extra conditions in “{question}”. Review the revised constraints before replacing the plan."));
            } else if let (Some((memory,_)),AssessmentResult::Assessed(check))=(snapshot,assess(snapshot,Selection::Active,evidence)){
                let id=check.objective.id;
                lines.push(check.objective.draft.title.clone());
                if let Some(order)=&check.objective.draft.fitting {
                    lines.push(model.active().and_then(|g|order.itinerary(g)).unwrap_or_else(||order.requirements()));
                }else if let Some(recovery)=memory.mission_recovery(id) {
                    lines.extend(recovery.lines());
                }else if memory.has_current_mission(id){
                    lines.push("No verified replacement for the accepted mission. Check its progress in Objectives.".into());
                }else if let Some(mission)=PlanInput::mission_for(&check,evidence) {
                    lines.extend(mission.ranked_opportunities().into_iter().take(3).map(|o|format!("{} {}",o.line(),mission.comparison_line(o))));
                    if lines.len()==2 {lines.push("No ranked option has sufficient evidence yet.".into());}
                    else {lines.push("Open Dashboard → Compare candidates to inspect costs and travel assumptions. Choose a candidate there for approval. Estimates exclude unverified costs.".into());}
                } else { lines.push("Current evidence does not support a new route or earnings comparison.".into()); }
            } else { lines.push("No verified active objective is available.".into()); }
            self.record_native(question,lines.join("\n"),Vec::new(),started);
            return true;
        }
        let fact = within_limit.then(||classify(question)).flatten();
        let memory_intent = if fact == Some(Fact::Objective) {
            Some(memory::Intent::Active)
        } else if fact.is_none() && within_limit {
            let after_model = self.model_ordinal_context && self.exchanges.last().is_some_and(|exchange| {
                exchange.usage.as_ref().is_some_and(|usage| usage.provider.is_some())
                    && matches!(exchange.answer, Some(Ok(_)))
            });
            memory::parse(question, self.native_memory.is_some(), !after_model)
        } else {
            None
        };
        if let Some(intent) = memory_intent {
            let (answer, evidence, anchor) = memory::answer(
                intent,
                self.native_memory.as_ref(),
                verified,
                snapshot,
                AssessmentEvidence::capture(model, live).with_searches(searches),
            );
            self.record_native(question, answer, evidence, started);
            self.native_memory = Some(anchor);
            return true;
        }
        if verified && within_limit
            && let Some(draft) = crate::objectives::goal::work_order(question)
            && matches!(draft.criterion, crate::objectives::Criterion::Manual(_))
            && draft.validate().is_ok()
        {
            self.record_native(question, "Review delivery quantity and destination. Report verified delivered tonnes manually. Your active objective stays unchanged until approval.".into(), Vec::new(), started);
            self.stage_native(Some(draft), model);
            return true;
        }
        if verified && within_limit && let Some(draft) = income_command(question)
        {
            if snapshot.is_some_and(|(memory, _)| memory.active
                .and_then(|id| memory.objective(id))
                .is_some_and(|goal| crate::objectives::goal::same_income_goal(&goal.draft, &draft)))
            {
                let (answer, evidence, anchor) = memory::answer(
                    memory::Intent::Active, self.native_memory.as_ref(), true, snapshot,
                    AssessmentEvidence::capture(model, live).with_searches(searches),
                );
                self.record_native(question, answer, evidence, started);
                self.native_memory = Some(anchor);
            } else {
                self.record_native(question, "Review the income objective to start scoped research. Your current objective stays active until you choose to activate this one.".into(), Vec::new(), started);
                self.stage_native(Some(draft), model);
            }
            return true;
        }
        let Some(fact) = fact else { return false };
        let mut native_evidence = Vec::new();
        let mut blocks = Vec::new();
        let mut balance_present = false;
        let answer = if verified {
            let Some(state) = model.active() else { return true };
            if matches!(fact, Fact::Fleet | Fact::FleetLocation(_)) {
                let answer = match fact {
                    Fact::Fleet => {
                        self.model_ordinal_context = false;
                        fleet_roster(state, &mut self.native_roster)
                    }
                    Fact::FleetLocation(Some(_)) if self.model_ordinal_context => return false,
                    Fact::FleetLocation(index) => fleet_location(state, &self.native_roster, index),
                    _ => unreachable!(),
                };
                let ids = match fact {
                    Fact::Fleet => self.native_roster.as_slice(),
                    Fact::FleetLocation(index) => index.and_then(|position| self.native_roster.get(position - 1))
                        .map_or(&[][..], std::slice::from_ref),
                    _ => &[],
                };
                let mut cards = ids.iter().filter_map(|id| state.fleet.ships.get(id)).map(|ship| {
                    let title = ship_label(ship);
                    let image = ImageRef { subject: MediaSubject::Ship, journal_key: ship.ship_type.clone(), alt: title.clone() };
                    Block::Card { title, body: vec![
                        Block::text(ship_location(state, ship, Timestamp::now())), Block::Image(image),
                    ] }
                }).peekable();
                if cards.peek().is_some() {
                    blocks.push(Block::text(answer.clone()));
                    blocks.extend(cards);
                }
                self.record_native(question, answer, native_evidence, started);
                let exchange = self.exchanges.last_mut().expect("native exchange was recorded");
                if !blocks.is_empty() {
                    exchange.presentation.suggest(&["Where is the first ship?"]);
                }
                exchange.presentation.blocks = blocks;
                return true;
            }
            let session_start = model.journal_session_start().max(state.cmdr.last_login);
            let current = |at: Timestamp| live && state.game_running() && !state.at_main_menu && state.journal_login_in_session
                && !session_start.is_zero() && at >= session_start;
            let mut answers = Vec::new();
            if matches!(fact, Fact::Balance | Fact::Both) {
                let balance = BalanceEvidence::capture(AssessmentEvidence::capture(model, live));
                let mut card = None;
                let answer = if let Some(balance) = balance {
                    native_evidence.push(format!(
                        "Game-confirmed balance recorded at {}.",
                        evidence_time(balance.confirmed_at)
                    ));
                    let samples = state.history.credit_samples.iter().rev()
                        .take_while(|(at, _)| state.journal_login_in_session && *at >= session_start)
                        .take(16).copied().collect::<Vec<_>>();
                    card = Some(balance_card(balance, samples.into_iter().rev().collect()));
                    balance_present = true;
                    let value = crate::widgets::credits(balance.confirmed);
                    if let (Some(tracked), Some((_, transaction))) = (balance.tracked_text(), balance.tracked) {
                        native_evidence.push(format!(
                            "Last transaction applied to the tracked estimate was recorded at {}.",
                            evidence_time(transaction)
                        ));
                        let mut answer = format!("{tracked}. {}.", balance.confirmed_text());
                        if let Some(freshness) = balance.freshness_text() {
                            answer.push(' ');
                            answer.push_str(freshness);
                        }
                        answer
                    } else if balance.fresh {
                        format!("You have {value}.")
                    } else {
                        format!("Your last game-confirmed balance was {value}.")
                    }
                } else {
                    native_evidence.push("The selected game records have no confirmed credit balance.".into());
                    "I don't have a recorded credit balance for you.".into()
                };
                if let Some(Block::Card {body, ..}) = &mut card
                    && !state.session.start.is_zero() && state.journal_login_in_session && state.session.start >= session_start {
                    let flow = state.cash_flow();
                    body.push(Block::text(format!("Session ledger movement {} · Operating costs {}. Held assets are separate.",
                        crate::widgets::credits(flow.movement), crate::widgets::credits(flow.operating()))));
                    if let Some(diff) = flow.unexplained.filter(|n| *n != 0) {
                        body.push(Block::text(format!("Unexplained difference {}.", crate::widgets::credits(diff))));
                    }
                }
                blocks.push(Block::text(answer.clone()));
                blocks.extend(card);
                answers.push(answer);
            }
            if matches!(fact, Fact::System | Fact::Both) {
                let location = &state.location;
                let at = location.last_arrival;
                let mut card = None;
                let answer = if let Some(record) = self.sending.iter().find(|r| r.name == "Current system") {
                    record.line()
                } else if location.system.is_empty() || at.is_zero() {
                    native_evidence.push("The journal has no recorded arrival or location.".into());
                    "I don't know your current system yet.".into()
                } else {
                    native_evidence.push(format!("System recorded in your journal at {}.", evidence_time(at)));
                    if current(at) && state.journal_arrival_in_session && !location.hyperspace {
                        if let Some(station) = location.station.as_ref().filter(|_| location.docked) {
                            card = Some(Block::Card { title: station.name.clone(), body: vec![
                                Block::text(&location.system), project::recorded("Journal location", at),
                            ] });
                        }
                        format!("You're in {}.", location.system)
                    } else {
                        format!("You were last recorded in {}.", location.system)
                    }
                };
                blocks.push(Block::text(answer.clone()));
                blocks.extend(card);
                answers.push(answer);
            }
            answers.join("\n\n")
        } else {
            "I need a verified commander in the selected journal to answer that.".into()
        };
        self.record_native(question, answer, native_evidence, started);
        if let Some(exchange) = self.exchanges.last_mut() {
            exchange.presentation.blocks = blocks;
            if balance_present {
                exchange.presentation.suggest(&["What system am I in?", "What is my active objective?"]);
            }
        }
        true
    }

    pub(crate) fn invalidate_native_memory(&mut self) {
        self.mission_anchor = None;
        if let Some(anchor) = &mut self.native_memory {
            *anchor = memory::Anchor::default();
        }
    }

    pub(crate) fn record_native(&mut self, question: &str, answer: String, native_evidence: Vec<String>, started: Instant) {
        self.prepare_exchange();
        self.exchanges.push(Exchange {
            question: question.trim().into(),
            mission: None,
            answer: Some(Ok(answer)),
            tools: Vec::new(),
            usage: Some(QuestionUsage {
                provider: None, model: None, tools_offered: Some(0), tools_invoked: 0,
                rounds: Vec::new(), elapsed: started.elapsed(),
                ..Default::default()
            }),
            usage_open: false,
            native_evidence,
            presentation: Default::default(),
            stopped: false,
        });
    }
}

fn balance_card(balance: BalanceEvidence, samples: Vec<(Timestamp, i64)>) -> Block {
    let mut body = vec![
        Block::Text { text: crate::widgets::credits(balance.confirmed), format: TextFormat::Metric },
        project::recorded("Game-confirmed balance", balance.confirmed_at),
    ];
    body.extend(balance.tracked_text().map(Block::text));
    body.extend(balance.freshness_text().map(|source| Block::Evidence(Evidence {
        source: source.into(), observed_at: None,
    })));
    if samples.len() >= 2 {
        body.push(Block::CreditHistory(samples));
    }
    Block::Card { title: "Credit balance".into(), body }
}

const MAX_ROSTER: usize = 40;

pub(super) fn ordinal(word: &str) -> Option<usize> {
    let words = ["first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth", "eleventh", "twelfth"];
    if let Some(index) = words.iter().position(|item| *item == word) {
        return Some(index + 1);
    }
    let (digits, suffix) = word.split_at_checked(word.len().checked_sub(2)?)?;
    let n: usize = digits.parse().ok()?;
    let expected = match n % 100 {
        11..=13 => "th",
        _ => match n % 10 { 1 => "st", 2 => "nd", 3 => "rd", _ => "th" },
    };
    (n > 0 && suffix == expected).then_some(n)
}

pub(super) fn is_fleet_roster(question: &str) -> bool {
    classify(question) == Some(Fact::Fleet)
}

fn mining_fleet(question: &str, gs: &nexus_model::GameState) -> Option<String> {
    use super::research::MiningEquipment;
    let q = question.trim().trim_end_matches(['?', '.']).to_lowercase();
    let improve = q
        .strip_prefix("how can i improve my ")
        .or_else(|| q.strip_prefix("how do i improve my "));
    if improve.is_none()
        && !matches!(
            q.as_str(),
            "what is the best ship i own for platinum mining"
                | "what's the best ship i own for platinum mining"
                | "which of my ships is best for platinum mining"
                | "which of my ships is best for mining"
                | "what is my best mining ship"
        )
    {
        return None;
    }
    let current = |at: Timestamp| !at.is_zero() && at >= gs.cmdr.last_login && at <= gs.last_event;
    let cargo = &gs.inventory.cargo;
    let occupied = current(cargo.updated).then(|| cargo.total()).filter(|n| *n >= 0);
    let funds = gs
        .trade_capital()
        .filter(|_| current(gs.history.credit_observed_at));
    let market = gs
        .location
        .station
        .as_ref()
        .filter(|s| gs.location.docked && s.market_id != 0)
        .map(|s| s.market_id);
    let mut ships = Vec::new();
    for s in gs.fleet.ships.values() {
        if let Some(target) = improve {
            let alias = target.replace('-', " ");
            if !s.name.eq_ignore_ascii_case(target)
                && !s.type_name.eq_ignore_ascii_case(target)
                && !(alias == "type 11" && s.ship_type.eq_ignore_ascii_case("lakonminer"))
                && !(target == "current ship" && gs.fleet.current_ship_id == Some(s.id))
            {
                continue;
            }
        }
        let fit = MiningEquipment::for_ship(s);
        let (laser, support) = fit.laser_score();
        let aboard = gs.aboard() == Some(s.id);
        let transit = s.location.in_transit_at(Timestamp::now());
        let local = aboard
            || (!transit
                && market.is_some()
                && s.location.market_id == market
                && s.location
                    .system
                    .as_ref()
                    .is_none_or(|n| n.eq_ignore_ascii_case(&gs.location.system)));
        let known = !s.loadout_ts.is_zero()
            && s.loadout_ts <= gs.last_event
            && !s.modules.is_empty()
            && (!aboard || current(s.loadout_ts) && !gs.awaiting_loadout);
        let free = occupied
            .filter(|_| known)
            .map(|n| i64::from(s.cargo_capacity) - n);
        let covered = funds.filter(|_| s.rebuy > 0).map(|n| n >= s.rebuy);
        let usable = known && laser && free.is_some_and(|n| n > 0) && covered != Some(false) && !transit;
        let key = (
            usable,
            known && laser,
            local,
            support,
            covered == Some(true),
            free,
            aboard,
            std::cmp::Reverse(s.id),
        );
        let position = if aboard {
            "aboard"
        } else if transit {
            "transfer pending"
        } else if local {
            "same station, switch and verify cargo"
        } else {
            "verify travel or transfer"
        };
        let space = free.map_or_else(
            || "hold unverified".into(),
            |n| {
                if n < 0 {
                    format!("cargo exceeds capacity by {} t", -n)
                } else {
                    format!("{n} t free after transfer")
                }
            },
        );
        let reserve = covered.map_or_else(
            || "rebuy coverage unknown".into(),
            |ok| {
                format!(
                    "{} Cr rebuy {}",
                    nexus_data::names::group_unsigned(s.rebuy as u64),
                    if ok { "covered" } else { "shortfall" }
                )
            },
        );
        let equipment = if known {
            fit.methods()
        } else {
            "refresh Loadout in Outfitting".into()
        };
        let mut row = format!(
            "{} · {position} · {}. {equipment}. {space}, {reserve}.",
            ship_label(s),
            ship_location(gs, s, Timestamp::now())
        );
        if known {
            let mods = s
                .modules
                .iter()
                .filter_map(|m| {
                    let e = m.engineering.as_ref()?;
                    Some(format!(
                        "{} G{}",
                        nexus_data::engineering::blueprint_name(&m.item, &e.blueprint),
                        e.level
                    ))
                })
                .take(4)
                .collect::<Vec<_>>();
            if !mods.is_empty() {
                row.push_str(&format!(" Installed · {}.", mods.join(", ")));
            }
            if improve.is_some() {
                if laser && support == 2 {
                    row.push_str(" Keep the mining tools. Check sustained distributor recharge and laden range before changing modules.");
                } else if s.ship_type.eq_ignore_ascii_case("lakonminer") || laser {
                    for need in fit.gaps() {
                        row.push_str(&format!(
                            " Check {need} power, health and storage before sourcing."
                        ));
                    }
                } else {
                    row.push_str(" Specify a refit goal such as laden range, cargo or boost for a projected comparison.");
                }
            }
        }
        ships.push((key, row));
    }
    if ships.is_empty() {
        return Some(
            "No matching owned ship is recorded. Refresh Stored Ships and Loadout before comparing fits."
                .into(),
        );
    }
    ships.sort_by_key(|s| std::cmp::Reverse(s.0));
    let headline = if improve.is_some() {
        "Recorded fit and upgrade checks"
    } else if ships[0].0.0 {
        "Best recorded laser fit first · local access, limpet support, rebuy and free capacity"
    } else {
        "No verified usable laser fit. Check equipment, cargo and rebuy."
    };
    Some(format!(
        "{headline}\n{}\nStored fits are conditional. Verify equipment after boarding and reserve space for limpets. Yield and transfer costs remain unverified.",
        ships
            .into_iter()
            .take(5)
            .enumerate()
            .map(|(i, (_, row))| format!("{}. {row}", i + 1))
            .collect::<Vec<_>>()
            .join("\n")
    ))
}

fn fleet_roster(state: &nexus_model::GameState, roster: &mut Vec<u64>) -> String {
    use std::fmt::Write;
    let mut ships: Vec<_> = state.fleet.ships.values().collect();
    ships.sort_by_key(|ship| crate::ai_tools::fleet_order(state, ship));
    let known = ships.len();
    let mut answer = format!("Your local fleet records show {known} known {}.", if known == 1 { "ship" } else { "ships" });
    if known > MAX_ROSTER {
        let _ = write!(answer, " Showing the first {MAX_ROSTER}. {} records are omitted.", known - MAX_ROSTER);
    }
    roster.clear();
    let now = Timestamp::now();
    for (index, ship) in ships.into_iter().take(MAX_ROSTER).enumerate() {
        roster.push(ship.id);
        let _ = write!(answer, "\n{}. {} · {}", index + 1, ship_label(ship), ship_location(state, ship, now));
    }
    answer
}

fn fleet_location(state: &nexus_model::GameState, roster: &[u64], ordinal: Option<usize>) -> String {
    if roster.is_empty() {
        return "Ask to see your fleet first so I can use its displayed order.".into();
    }
    let Some(ordinal) = ordinal else { return "Which ship in the displayed fleet roster did you mean?".into() };
    let Some(id) = roster.get(ordinal - 1) else { return format!("The displayed roster has no ship at position {ordinal}.") };
    let Some(ship) = state.fleet.ships.get(id) else { return format!("Ship ID {id} from position {ordinal} is no longer in your known fleet.") };
    format!("Ship {ordinal} was {}. {}.", ship_label(ship), ship_location(state, ship, Timestamp::now()))
}

fn visible_field(text: &str) -> String {
    text.chars().filter(|ch| !ch.is_control()).take(100).collect()
}

fn ship_label(ship: &nexus_model::fleet::Ship) -> String {
    let kind = visible_field(&ship.type_name);
    let kind = if kind.is_empty() { "Unknown ship type" } else { &kind };
    let name = visible_field(&ship.name);
    let ident = visible_field(&ship.ident);
    let name = if name.is_empty() { String::new() } else { format!(" — {name}") };
    let ident = if ident.is_empty() { String::new() } else { format!("{ident}, ") };
    format!("{kind}{name} ({ident}ID {})", ship.id)
}

fn ship_location(state: &nexus_model::GameState, ship: &nexus_model::fleet::Ship, now: Timestamp) -> String {
    let place = crate::ai_tools::whereabouts(state, ship, now);
    let location = ["station", "body", "system"].into_iter().filter_map(|key| place[key].as_str())
        .map(visible_field).filter(|part| !part.is_empty()).collect::<Vec<_>>().join(", ");
    if location.is_empty() { "Location unknown".into() }
    else if place["in_transit"] == true { format!("Recorded transfer destination: {location}") }
    else { format!("Last recorded location: {location}") }
}

fn evidence_time(at: Timestamp) -> String {
    format!("{} local time", at.to_local_string("%d %b %Y, %H:%M:%S"))
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::settings::AiSettings;

    pub(super) fn replay_line(model: &mut Model, line: &str) -> Timestamp {
        use nexus_journal::{Event, EventCtx, raw::scan_line};
        let (ts, name) = scan_line(line).unwrap();
        model.apply(&EventCtx { ts, name, line, live: false }, &Event::parse(name, line).unwrap(), &mut nexus_model::Alerts::disabled());
        ts
    }

    pub(in crate::assistant) fn model_with_evidence(balance: Option<i64>, arrival: bool) -> Model {
        let mut model = Model::default();
        let mut replay = |line: &str| replay_line(&mut model, line);
        let credit = balance.map_or_else(String::new, |value| format!(r#","Credits":{value}"#));
        replay(&format!(r#"{{"timestamp":"2026-01-01T10:00:00Z","event":"LoadGame","FID":"F1","Commander":"Fixture"{credit}}}"#));
        // An unchanged absolute observation still refreshes the evidence in the next session.
        replay(&format!(r#"{{"timestamp":"2026-01-02T10:00:00Z","event":"LoadGame","FID":"F1","Commander":"Fixture"{credit}}}"#));
        if arrival {
            replay(r#"{"timestamp":"2026-01-02T10:01:00Z","event":"Location","StarSystem":"Sol","SystemAddress":10477373803}"#);
        }
        model
    }

    fn native_answer(svc: &mut AssistantService, model: &Model, question: &str, memory: Option<&crate::objectives::Memory>) -> String {
        assert!(svc.dispatch_native(question, model, false, memory.map(|memory| (memory, 0))));
        let exchange = svc.exchanges.last().unwrap();
        let usage = exchange.usage.as_ref().unwrap();
        assert_eq!(usage.tools_offered, Some(0));
        assert_eq!(usage.tools_invoked, 0);
        assert!(usage.provider.is_none() && usage.rounds.is_empty());
        assert!(!svc.busy());
        exchange.answer.as_ref().unwrap().as_ref().unwrap().clone()
    }

    #[test]
    fn comparison_respects_duration_exclusions_and_explicit_review() {
        let model=model_with_evidence(Some(1_000_000),true);
        let mut svc=AssistantService::default();
        svc.sync_scope(&AiSettings::default(),&model);
        let read=native_answer(&mut svc,&model,"Compare mining and trading by net credits per hour within 2 hours",None);
        assert!(read.contains("Mining") && read.contains("Market") && !read.contains("Combat"),"{read}");
        assert!(svc.objective_offer.is_none());
    }

    #[test]
    fn proposal_continuity_comparison_clarification() {
        let model = model_with_evidence(Some(1_000_000), true);
        let mut svc = AssistantService::default();
        svc.sync_scope(&AiSettings::default(), &model);
        let proposed = native_answer(
            &mut svc,
            &model,
            "Compare income without combat within 90 minutes and propose a mission",
            None,
        );
        assert!(
            !proposed.contains("Combat →") && proposed.contains("approve a mission"),
            "{proposed}"
        );
        assert!(
            svc.objective_offer
                .as_ref()
                .unwrap()
                .offer
                .draft
                .constraints
                .contains("90 minutes")
        );
        let blocked = native_answer(
            &mut svc,
            &model,
            "Compare trading with 400 tonnes and propose a mission",
            None,
        );
        assert!(
            blocked.contains("Clarify")
                && svc
                    .objective_offer
                    .as_ref()
                    .unwrap()
                    .offer
                    .draft
                    .constraints
                    .contains("90 minutes")
        );
    }

    #[test]
    fn same_second_equipment_change_requires_a_following_loadout() {
        let mut model=model_with_evidence(None,true);
        let load=r#"{"timestamp":"2026-01-02T10:02:00Z","event":"Loadout","Ship":"python","ShipID":12,"Modules":[]}"#;
        replay_line(&mut model,load);
        replay_line(&mut model,r#"{"timestamp":"2026-01-02T10:02:00Z","event":"ModuleBuy","ShipID":12,"BuyPrice":500}"#);
        assert!(model.active().unwrap().awaiting_loadout);
        replay_line(&mut model,load);
        assert!(!model.active().unwrap().awaiting_loadout);
    }

    #[test]
    fn mining_fleet_uses_equipment_and_verifies_rebuy() {
        let mut model=model_with_evidence(Some(1_000_000),true);
        replay_line(&mut model,r#"{"timestamp":"2026-01-02T10:02:00Z","event":"Loadout","Ship":"lakonminer","ShipName":"Miner","ShipID":7,"Rebuy":300,"CargoCapacity":40,"Modules":[{"Slot":"SmallHardpoint1","Item":"Hpt_MiningLaser_Fixed_Small","On":true,"Health":1.0},{"Slot":"Slot01","Item":"Int_Refinery_Size2_Class1","On":true,"Health":1.0}]}"#);
        let gs=model.active_mut().unwrap();
        gs.inventory.cargo.updated=gs.last_event;
        let mut large=gs.fleet.current().unwrap().clone();
        large.id=8;
        large.modules.clear();
        large.cargo_capacity=300;
        large.name="Freighter".into();
        gs.fleet.ships.insert(8,large);
        let question="What is the best ship I own for platinum mining?";
        let text=mining_fleet(question,gs).unwrap();
        assert!(text.contains("40 t free") && text.find("ID 7")<text.find("ID 8"),"{text}");
        assert!(mining_fleet("How can I improve my Type-11?",gs).unwrap().contains("prospector"));
        gs.fleet.ships.get_mut(&7).unwrap().rebuy=2_000_000;
        assert!(mining_fleet(question,gs).unwrap().contains("shortfall"));
    }

    #[test]
    fn native_dispatch_fleet_tracks_displayed_order_and_resets_scope() {
        use nexus_model::fleet::Ship;
        let mut model = model_with_evidence(None, false);
        let fleet = &mut model.active_mut().unwrap().fleet;
        for id in 1..=11 {
            let mut ship = Ship::new(id, "sidewinder");
            ship.name = format!("Fixture {id}");
            if id == 2 {
                ship.location.system = Some("Beta".into());
                ship.location.station = Some("Beta Hub".into());
            }
            fleet.ships.insert(id, ship);
        }
        fleet.current_ship_id = Some(1);
        let settings = AiSettings::default();
        let mut svc = AssistantService::default();
        svc.sync_scope(&settings, &model);
        let roster = native_answer(&mut svc, &model, "What ships do I own?", None);
        assert!(roster.contains("11 known ships"));
        assert!(roster.lines().nth(2).unwrap().contains("Fixture 2 (ID 2)"));
        model.active_mut().unwrap().fleet.current_ship_id = Some(5);
        let second = native_answer(&mut svc, &model, "Where is the second ship?", None);
        assert!(second.contains("Fixture 2 (ID 2)") && second.contains("Last recorded location: Beta Hub, Beta"));
        assert!(native_answer(&mut svc, &model, "Where is the 3rd ship?", None).contains("Location unknown"));
        assert!(native_answer(&mut svc, &model, "Where is that ship?", None).contains("Which ship"));
        assert!(native_answer(&mut svc, &model, "Where is the 12th ship?", None).contains("no ship at position 12"));
        for earlier_native_roster in [true, false] {
            if !earlier_native_roster { svc.clear(); }
            let (send, _) = super::super::tests::pending(&mut svc);
            send.send(super::super::tests::done("1. Fixture 1\n2. Fixture 5")).unwrap();
            svc.poll();
            assert!(svc.native_roster.is_empty());
            assert!(!svc.conv.is_empty(), "the model exchange remains in conversation history");
            let exchanges = svc.exchanges.len();
            assert!(!svc.dispatch_native("Where is the second ship?", &model, false, None));
            assert_eq!(svc.exchanges.len(), exchanges);
        }
        native_answer(&mut svc, &model, "What ships do I own?", None);
        assert!(native_answer(&mut svc, &model, "Where is the second ship?", None).contains("Fixture 1 (ID 1)"));
        svc.clear();
        assert!(native_answer(&mut svc, &model, "Where is the second ship?", None).contains("Ask to see your fleet first"));
        native_answer(&mut svc, &model, "What ships do I own?", None);
        replay_line(&mut model, r#"{"timestamp":"2026-01-03T10:00:00Z","event":"LoadGame","FID":"F2","Commander":"Other"}"#);
        assert!(!native_answer(&mut svc, &model, "Where is the second ship?", None).contains("Beta"));
        assert!(svc.sync_scope(&settings, &model));
        assert!(native_answer(&mut svc, &model, "Where is the second ship?", None).contains("Ask to see your fleet first"));
        assert!(svc.conv.is_empty());
    }

    #[test]
    fn native_dispatch_objective_is_local_and_distinguishes_unknown_from_absent() {
        use crate::objectives::retrieval::{Evidence, LookupResult, MemoryRetrieval, SearchTarget};
        use crate::objectives::{Author, Draft, Memory, Objective, Status};
        let mut model = model_with_evidence(None, false);
        let settings = AiSettings::default();
        assert!(!settings.is_ready());
        let mut svc = AssistantService::default();
        svc.sync_scope(&settings, &model);
        let mut memory = Memory::default();
        let replan = native_answer(&mut svc, &model, "Replan my active objective", Some(&memory));
        assert!(replan.contains("No objective or mission was changed") && replan.contains("No verified active objective"));
        let bounded = native_answer(&mut svc, &model, "Where can I sell my biological data within 7.5 ly?", Some(&memory));
        assert!(bounded.contains("within 7.5 ly"));
        for q in ["Nearest Vista Genomics within 80ly", "Sell my biological data within 10ly and 5 minutes", "Nearest Vista Genomics within 2ly within 3ly"] {
            assert!(native_answer(&mut svc, &model, q, Some(&memory)).contains("Please clarify"));
        }
        let question = "What is my active objective?";
        assert!(native_answer(&mut svc, &model, question, None).contains("can't verify"));
        assert!(native_answer(&mut svc, &model, question, Some(&memory)).contains("no active objective"));
        memory.objectives.push(Objective {
            id: 1, draft: Draft { title: "Flight Practice".into(), ..Default::default() },
            author: Author::Commander, status: Status::Running, progress: None, history: Vec::new(),
        });
        memory.active = Some(1);
        assert!(native_answer(&mut svc, &model, question, Some(&memory)).contains("Flight Practice"));
        let retrieval = MemoryRetrieval::local(Some(&memory), model.active());
        let LookupResult::Found(ranked) = retrieval.search("objective:1", SearchTarget::ObjectivesAndNotes).unwrap() else {
            panic!("native objective evidence unavailable");
        };
        assert!(matches!(ranked.hits.as_slice(), [Evidence::Objective(objective)] if objective.title == "Flight Practice"));
        assert!(svc.worker.is_none());
        assert!(svc.exchanges.last().unwrap().usage.as_ref().unwrap().rounds.is_empty());
        model.set_source_generation(1);
        assert!(!native_answer(&mut svc, &model, question, Some(&memory)).contains("Flight Practice"));
        assert!(svc.conv.is_empty());
    }

    #[test]
    fn native_dispatch_freshness_across_main_menu_and_login() {
        let mut model = model_with_evidence(Some(1234567), true);
        let mut svc = AssistantService::default();
        let settings = AiSettings::default();
        let mut ask = |model: &Model| {
            svc.sync_scope(&settings, model);
            assert!(svc.dispatch_native("Credit balance and current system", model, true, None));
            svc.exchanges.last().unwrap().answer.as_ref().unwrap().as_ref().unwrap().clone()
        };

        let active = ask(&model);
        assert!(active.starts_with("You have 1,234,567 Cr."), "{active}");
        assert!(active.contains("\n\nYou're in Sol."), "{active}");

        replay_line(&mut model, r#"{"timestamp":"2026-01-02T10:02:00Z","event":"Music","MusicTrack":"MainMenu"}"#);
        assert!(model.active().unwrap().at_main_menu && model.active().unwrap().game_running());
        let menu = ask(&model);
        assert!(menu.starts_with("Your last game-confirmed balance was 1,234,567 Cr."), "{menu}");
        assert!(menu.contains("\n\nYou were last recorded in Sol."), "{menu}");

        replay_line(&mut model, r#"{"timestamp":"2026-01-02T10:03:00Z","event":"LoadGame","FID":"F1","Commander":"Fixture","Credits":0}"#);
        assert!(!model.active().unwrap().at_main_menu);
        let login = ask(&model);
        assert!(login.starts_with("You have 0 Cr."), "{login}");
        assert!(login.contains("\n\nYou were last recorded in Sol."), "{login}");

        replay_line(&mut model, r#"{"timestamp":"2026-01-02T10:04:00Z","event":"Location","StarSystem":"Achenar","SystemAddress":1}"#);
        let arrived = ask(&model);
        assert!(arrived.starts_with("You have 0 Cr."), "{arrived}");
        assert!(arrived.contains("\n\nYou're in Achenar."), "{arrived}");
    }

    #[test]
    fn native_dispatch_balance_provenance() {
        let suite: serde_json::Value = serde_json::from_str(include_str!("../../tests/fixtures/ask-evaluation-v1.json")).unwrap();
        let case = &suite["credit_provenance"];
        let settings = AiSettings::default();
        let mut svc = AssistantService::default();
        let mut model = Model::default();
        let question = case["question"].as_str().unwrap();
        let mut absolute = Timestamp::default();
        for step in case["steps"].as_array().unwrap() {
            let ts = replay_line(&mut model, &step["event"].to_string());
            svc.sync_scope(&settings, &model);
            let calculated = step["calculated"].as_bool().unwrap();
            if !calculated { absolute = ts; }
            let history = &model.active().unwrap().history;
            assert_eq!(history.credit_observed_at, absolute);
            assert_eq!(history.credit_adjusted_at, calculated.then_some(ts));

            assert!(svc.dispatch_native(question, &model, true, None));
            let exchange = svc.exchanges.last().unwrap();
            let answer = exchange.answer.as_ref().unwrap().as_ref().unwrap();
            let evidence = &exchange.native_evidence[0];
            assert_eq!(answer, step["expected"].as_str().unwrap());
            assert!(evidence.starts_with("Game-confirmed balance"), "{evidence}");
            assert!(evidence.contains(&evidence_time(absolute)), "{evidence}");
            if calculated {
                let adjustment = &exchange.native_evidence[1];
                assert!(adjustment.contains(&evidence_time(ts)), "{adjustment}");
                let [Block::Text { text, .. }, Block::Card { body, .. }] = exchange.presentation.blocks.as_slice() else {
                    panic!("expected ordered narrative and balance card");
                };
                assert_eq!(text, answer);
                assert!(!body.iter().any(|block| matches!(block, Block::CreditHistory(_))),
                    "a tracked-only adjustment must not generate a confirmed sample");
            } else {
                assert_eq!(exchange.native_evidence.len(), 1);
            }
            assert!(!answer.contains(&evidence_time(absolute)), "{answer}");

            assert!(svc.dispatch_native(question, &model, false, None));
            let stale = svc.exchanges.last().unwrap().answer.as_ref().unwrap().as_ref().unwrap();
            assert!(stale.starts_with(if calculated { "Last tracked balance (estimate)" } else { "Your last game-confirmed balance" }), "{stale}");
        }
    }

    #[test]
    fn design_02a_native_balance_and_system_compose_in_order() {
        let mut model = Model::default();
        replay_line(&mut model, r#"{"timestamp":"2026-01-02T10:00:00Z","event":"LoadGame","FID":"F1","Commander":"Fixture","Credits":1000}"#);
        replay_line(&mut model, r#"{"timestamp":"2026-01-02T10:01:00Z","event":"Location","StarSystem":"Sol","SystemAddress":10477373803}"#);
        let time = replay_line(&mut model, r#"{"timestamp":"2026-01-02T10:02:00Z","event":"CarrierBankTransfer","CarrierID":2,"PlayerBalance":1750,"CarrierBalance":12000,"Withdraw":750,"Deposit":0}"#);
        let mut service = AssistantService::default();
        service.sync_scope(&AiSettings::default(), &model);
        assert!(service.dispatch_native("Credit balance and current system", &model, true, None));
        let blocks = &service.exchanges[0].presentation.blocks;
        let [Block::Text { text: balance, .. }, Block::Card { body, .. }, Block::Text { text: system, .. }] = blocks.as_slice() else {
            panic!("each narrative statement should appear with its own evidence");
        };
        assert!(balance.contains("1,750 Cr"));
        assert_eq!(system, "You're in Sol.");
        let samples = body.iter().find_map(|block| match block {
            Block::CreditHistory(samples) => Some(samples),
            _ => None,
        }).expect("two confirmed samples support a chart");
        assert_eq!(samples.first().unwrap().1, 1000);
        assert_eq!(samples.last(), Some(&(time, 1750)));
    }

    #[test]
    fn native_dispatch_evaluation() {
        let suite: serde_json::Value = serde_json::from_str(include_str!("../../tests/fixtures/ask-evaluation-v1.json")).unwrap();
        let settings = AiSettings::default();
        assert!(!settings.is_ready());
        let mut seen = 0;
        for case in suite["cases"].as_array().unwrap() {
            let Some(check) = case.get("native") else { continue };
            seen += 1;
            let id = case["id"].as_str().unwrap();
            let state = check["state"].as_str().unwrap();
            let model = model_with_evidence(match state { "unknown" => None, "zero" => Some(0), _ => Some(1234567) }, state != "unknown");
            let mut svc = AssistantService::default();
            svc.sync_scope(&settings, &model);
            let mut model = model;
            if state == "scope" {
                model.set_source_generation(1);
            }
            let handled = svc.dispatch_native(case["question"].as_str().unwrap(), &model, state != "stale", None);
            assert_eq!(handled, state != "fallback", "{id}");
            assert!(svc.worker.is_none() && !svc.busy() && svc.conv.is_empty(), "{id}");
            if !handled {
                assert!(svc.exchanges.is_empty(), "{id}");
                continue;
            }
            let exchange = svc.exchanges.last().unwrap();
            let answer = exchange.answer.as_ref().unwrap().as_ref().unwrap();
            for part in check["contains"].as_array().unwrap() {
                assert!(answer.contains(part.as_str().unwrap()), "{id}: {answer}");
            }
            if matches!(state, "current" | "zero") {
                let state = model.active().unwrap();
                let balance_at = state.history.credit_observed_at.to_local_string("%d %b %Y, %H:%M:%S");
                let arrival_at = state.location.last_arrival.to_local_string("%d %b %Y, %H:%M:%S");
                if answer.contains("You have") {
                    assert!(exchange.native_evidence.iter().any(|line| line.contains(&balance_at)), "{id}");
                    assert_eq!(state.history.credit_samples.len(), 1);
                    assert_eq!(state.history.credit_observed_at, state.cmdr.last_login);
                }
                if answer.contains("You're in") {
                    assert!(exchange.native_evidence.iter().any(|line| line.contains(&arrival_at)), "{id}");
                }
            }
            if state == "scope" {
                assert!(exchange.native_evidence.is_empty(), "{id}");
                assert!(!answer.contains("Sol") && !answer.contains("1,234,567"), "{id}");
            }
            let usage = exchange.usage.as_ref().unwrap();
            assert!(usage.provider.is_none() && usage.rounds.is_empty(), "{id}");
            assert_eq!((usage.tools_offered, usage.tools_invoked), (Some(0), 0), "{id}");
        }
        assert_eq!(seen, 16);

        let mut model = model_with_evidence(Some(1234567), true);
        let mut svc = AssistantService::default();
        svc.sync_scope(&settings, &model);
        assert!(svc.dispatch_native("Credit balance", &model, true, None));
        let line = r#"{"timestamp":"2026-01-02T11:00:00Z","event":"LoadGame","FID":"F2","Commander":"Other Fixture","Credits":9}"#;
        let (ts, name) = nexus_journal::raw::scan_line(line).unwrap();
        model.apply(&nexus_journal::EventCtx { ts, name, line, live: false },
            &nexus_journal::Event::parse(name, line).unwrap(), &mut nexus_model::Alerts::disabled());
        assert_eq!(model.verified_fid(), Some("F2"));
        assert!(svc.sync_scope(&settings, &model));
        assert!(svc.exchanges.is_empty());
        assert!(svc.dispatch_native("Credit balance and current system", &model, true, None));
        let answer = svc.exchanges[0].answer.as_ref().unwrap().as_ref().unwrap();
        assert!(answer.contains("You have 9 Cr.") && answer.contains("I don't know your current system yet."), "{answer}");
        assert!(!answer.contains("1,234,567") && !answer.contains("Sol"));
        assert!(svc.worker.is_none() && svc.exchanges[0].usage.as_ref().unwrap().rounds.is_empty());
    }
}
