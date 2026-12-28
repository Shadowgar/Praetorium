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

struct Flight {
    cancel: Arc<AtomicBool>,
    job: Job<Option<Report>>,
}
impl Drop for Flight {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Release);
    }
}

pub(super) struct Conversation {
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

fn broad(q: &str) -> Option<Option<&str>> {
    for prefix in [
        "what's the fastest way for me to make money",
        "what is the fastest way for me to make money",
        "what's the fastest way to make money",
        "what is the fastest way to make money",
        "how can i maximize my income",
        "how can i maximise my income",
        "how can i maximize income",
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
    pub(super) fn retire_results(&mut self) {
        self.key = None;
        self.shared.clear();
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
        clauses.push(format!("within {} ly", self.radius));
        if let Some(name) = &self.ship {
            let ship = resolve_ship(game, name)?;
            if game.aboard() != Some(ship.id) {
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
        let mut lines = vec![format!(
            "{} area · {}. One-time research. Your saved objective is unchanged.",
            self.origin, draft.constraints
        )];
        if let Some(ship) = e.mapping_ship() {
            lines.push(format!("Journal loadout · {} · {} engineered modules · {} t capacity · {:.1} ly recorded maximum · {} Cr rebuy. Confirm loaded route and access in Navigation.",ship.display_name(),ship.engineered_modules(),ship.cargo_capacity,ship.max_jump_range,ship.rebuy));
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
            lines.push(format!(
                "Journal free hold {free} · calculated funds after rebuy {funds}."
            ));
        }
        let mut order = Vec::new();
        lines.extend(plan.project_trips(
            e,
            &intent,
            None,
            selected.as_ref().map(|s| s.0),
            false,
            &mut order,
        ));
        let mut offer = None;
        if let Some(pick) = selected {
            if !order.contains(&pick) {
                return None;
            }
            let system = plan.review_destination(&game.location.system, &pick.1)?;
            let mut review = draft;
            review.constraints.push_str(&format!(
                ". Only {}. Destination {}",
                pick.0.label(),
                system
            ));
            if review.validate().is_ok()
                && IncomeIntent::from_draft(&review).is_some_and(|intent| {
                    intent.unresolved.is_empty()
                        && intent.allows(pick.0)
                        && intent
                            .destination
                            .as_ref()
                            .is_some_and(|s| s.eq_ignore_ascii_case(&system))
                })
            {
                lines.push("Review the activity objective separately. Activating it can replace your current objective. Verify the exact candidate again before approving a mission.".into());
                offer = Some(review);
            }
        }
        if order.is_empty() {
            lines.push(
                "No supported net winner. These research observations may fail the time, equipment or cost checks above."
                    .into(),
            );
            for o in plan.ranked_opportunities().into_iter().take(5) {
                lines.push(format!("{} {}", o.line(), plan.comparison_line(o)));
            }
            if plan.ranked_opportunities().is_empty() {
                lines.push(report.public_summary());
            }
        }
        if !order.is_empty() {
            lines.push("Choose a displayed trip with “Preview option 1” or “Select mining”. A preview changes no saved objective.".into());
        }
        self.order = order;
        Some((lines.join("\n"), offer))
    }
}

fn pick(q: &str, order: &[(Domain, String)]) -> Option<Result<(Domain, String), String>> {
    let which = [
        "preview ",
        "select ",
        "choose ",
        "propose ",
        "go with ",
        "let's do ",
    ]
    .iter()
    .find_map(|p| q.strip_prefix(p))?;
    let which = which.strip_prefix("option ").unwrap_or(which);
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
    pub(super) fn income_turn(
        &mut self,
        question: &str,
        ctx: mission::Context<'_>,
        verified: bool,
    ) -> bool {
        let q = question
            .trim_end_matches(['?', '!', '.'])
            .to_lowercase()
            .replace('’', "'");
        let start = broad(&q);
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
        self.hosted_mission = None;
        self.mission_anchor = None;
        let mut turn = if let Some(place) = start {
            if place.is_some_and(|p| !p.eq_ignore_ascii_case(&game.location.system)) {
                self.record_native(question,format!("Your current journal location is {}. Confirm the requested system on arrival before comparing local income.",game.location.system),vec![],now);
                return true;
            }
            Conversation {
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
            if let Some(pick) = pick(&q, &prior.order) {
                let (answer,draft)=match pick {
                    Err(reason)=>(reason,None),
                    Ok(row)=>prior.render(e,Some(row)).unwrap_or_else(||("The candidate or evidence changed. Ask “What would earn more?” to refresh before selecting.".into(),None)),
                };
                self.record_native(question, answer, vec![], now);
                self.objective_offer = draft.map(|draft| {
                    (
                        ObjectiveOffer { draft },
                        now + super::ROUTE_CONFIRMATION_WINDOW,
                        true,
                    )
                });
                self.income = Some(prior);
                return true;
            }
            if let Some(limit) = q
                .strip_prefix("i only have ")
                .or_else(|| q.strip_prefix("i have "))
            {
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
                if !prior.conditions.contains(&condition) {
                    prior.conditions.push(condition);
                }
            } else if matches!(
                q.as_str(),
                "i don't want combat"
                    | "no combat"
                    | "avoid combat"
                    | "without combat"
                    | "i do not want combat"
            ) {
                if !prior.conditions.iter().any(|s| s == "no combat") {
                    prior.conditions.push("no combat".into());
                }
            } else if let Some(name) = q
                .strip_prefix("use my ")
                .or_else(|| q.strip_prefix("what about my "))
            {
                prior.ship = (name != "current ship").then(|| name.into());
            } else if q == "use current ship" {
                prior.ship = None;
            } else if matches!(
                q.as_str(),
                "find something closer" | "something closer" | "closer"
            ) {
                prior.radius = (prior.radius / 2).max(1);
            } else if !matches!(
                q.as_str(),
                "what would earn more" | "what pays more" | "refresh income" | "compare again"
            ) {
                return false;
            }
            prior
        };
        turn.hull = game.aboard();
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
                if request.is_some() {
                    research.regional(&tools, request.as_ref(), jump, &mut report);
                }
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
            IncomeIntent::from_draft(&s.objective_offer.as_ref().unwrap().0.draft).unwrap();
        assert!(proposed.destination.is_some() && proposed.allows(Domain::Exploration));
        assert!(!s.income.as_ref().unwrap().expired(&m, true, None));
        assert!(s.income.as_ref().unwrap().expired(&m, false, None));
        assert_eq!(original, memory);
        m.active_mut().unwrap().awaiting_loadout = true;
        submit(&mut s, &m, "Preview option 2");
        assert!(s.objective_offer.is_none());
        assert_eq!(s.session_usage(), (0, 0));
    }
}
