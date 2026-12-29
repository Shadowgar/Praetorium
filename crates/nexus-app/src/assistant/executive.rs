use super::*;
use super::research::{DecisionEvidence, MiningEquipment, Report, Research};
use crate::jobs::Job;
use crate::objectives::assessment::{AssessmentEvidence, AssessmentResult};
use crate::objectives::executive::{Decision, DecisionContext, INSTRUCTIONS, Rejection, Schedule};
use crate::objectives::plan::PlanInput;
use crate::objectives::{NoteKind, ObjectiveService};
use crate::pages::exobio::evidence::{Scope, SearchEvidence};

#[derive(PartialEq, Eq)]
struct InputRevision {
    scope: Scope,
    epoch: u64,
    revision: i64,
    events: u64,
    searches: u64,
    aboard: bool,
    route: u64,
    services: nexus_galaxy::Services,
    research_fresh: bool,
}

#[derive(Debug)]
enum PlanningIssue {
    Blocked(String),
    Incomplete(&'static str),
    Rejected(Rejection),
    Failed(String),
    Transient(String),
    ProviderBlocked(&'static str, String),
}

fn unsupported_candidate(context: &DecisionContext) -> PlanningIssue {
    let options = context
        .offers
        .iter()
        .filter(|o| context.mission_ids.contains(&o.id))
        .take(3)
        .map(|o| o.destination.as_str())
        .collect::<Vec<_>>();
    let recovery = if options.is_empty() {
        "Refresh research for this objective. No supported mission is currently available.".into()
    } else {
        format!(
            "Review the supported options in Objectives at {}. Approval is still required.",
            options.join(" / ")
        )
    };
    PlanningIssue::Failed(format!(
        "{} {recovery}",
        Rejection::UnknownCandidate.message()
    ))
}

impl PlanningIssue {
    fn status(&self) -> &'static str {
        match self {
            Self::Blocked(_) | Self::ProviderBlocked(..) => "AI planning blocked",
            Self::Incomplete(_) | Self::Rejected(_) => "AI planning incomplete",
            Self::Failed(_) | Self::Transient(_) => "AI planning failed",
        }
    }

    fn detail(&self) -> &str {
        match self {
            Self::Blocked(detail) | Self::Failed(detail) | Self::Transient(detail)
            | Self::ProviderBlocked(_, detail) => detail,
            Self::Incomplete(detail) => detail,
            Self::Rejected(reason) => reason.message(),
        }
    }

    fn category(&self) -> &'static str {
        match self {
            Self::Blocked(_) => "budget",
            Self::ProviderBlocked(category, _) => category,
            Self::Incomplete(_) => "incomplete response",
            Self::Rejected(_) => "decision validation",
            Self::Failed(_) => "request or response error",
            Self::Transient(_) => "temporary transport or provider error",
        }
    }
}

impl From<AiError> for PlanningIssue {
    fn from(error: AiError) -> Self {
        match error {
            AiError::SpendLimit | AiError::MissingRates | AiError::UnpricedSession
            | AiError::Limit("session model requests" | "session tool calls") => {
                Self::Blocked(friendly(&error))
            }
            AiError::Limit("question model requests" | "question tool calls") =>
                Self::Incomplete("The model did not finish within the planning request allowance."),
            error if error.is_auth() => Self::ProviderBlocked("provider authentication", friendly(&error)),
            AiError::Status { code: 429, .. } => Self::ProviderBlocked("provider rate or quota", friendly(&error)),
            AiError::Destination | AiError::Credential | AiError::NoModel
            | AiError::Status { code: 404, .. } => Self::ProviderBlocked("provider configuration", friendly(&error)),
            AiError::Http(_) | AiError::Deadline | AiError::ResponseFailed
            | AiError::Status { code: 500..=599, .. } => Self::Transient(friendly(&error)),
            AiError::Incomplete => Self::Incomplete("The model stopped before completing its planning response."),
            _ => Self::Failed(friendly(&error)),
        }
    }
}

type PlanningResult = Result<Decision, PlanningIssue>;

#[derive(PartialEq)]
struct PlanningSettings {
    allowed: bool,
    limits: nexus_ai::budget::UsageLimits,
    rates: Option<TokenRates>,
}

struct Flight {
    stop: Arc<AtomicBool>,
    context: DecisionContext,
    model_allowed: bool,
    cache_deadline: Option<Instant>,
    native_preview: crossbeam_channel::Receiver<Report>,
    result: Job<(Option<PlanningResult>, QuestionUsage, Option<(DecisionContext, Report)>)>,
}

#[derive(Default)]
pub(crate) struct Executive {
    input: Option<InputRevision>,
    schedule: Schedule,
    flight: Option<Flight>,
    pub last_usage: Option<QuestionUsage>,
    overlay: Option<(String, String)>,
    ranked: Option<(DecisionContext, u8)>,
    hosted_started: Option<Instant>,
    settings: Option<PlanningSettings>,
    issue: Option<PlanningIssue>,
    configuration_issue: Option<PlanningIssue>,
}

impl Executive {
    fn should_rank(&self, context: &DecisionContext, research_ready: bool, model_allowed: bool) -> bool {
        research_ready && model_allowed
            && (!context.offers.is_empty()
                || context.income.as_ref().is_some_and(|intent| intent.unresolved.is_empty()))
            && self.ranked.as_ref().is_none_or(|(previous, attempts)| {
                !context.same_research(previous)
                    || *attempts < 2 && (!context.same_planning_inputs(previous)
                        || matches!(self.issue, Some(PlanningIssue::Transient(_))))
            })
    }

    fn hosted_wait(&self, now: Instant) -> Option<Duration> {
        if matches!(self.issue, Some(PlanningIssue::Blocked(_) | PlanningIssue::ProviderBlocked(..))) {
            return None;
        }
        let cooldown = if matches!(self.issue, Some(PlanningIssue::Transient(_))) {
            Duration::from_secs(180)
        } else {
            Duration::from_secs(120)
        };
        Some(self.hosted_started.map_or(Duration::ZERO, |started| {
            (started + cooldown).saturating_duration_since(now)
        }))
    }


    pub(crate) fn overlay_for(&self, model: &Model, live: bool) -> Option<&(String, String)> {
        let key = self.input.as_ref()?;
        let evidence = AssessmentEvidence::capture(model, live);
        (key.events == model.events_applied
            && key.aboard == evidence.aboard_mapping_ship()
            && Scope::capture(model, evidence).as_ref() == Some(&key.scope))
        .then_some(self.overlay.as_ref())
        .flatten()
    }

    pub(crate) fn model_in_flight(&self) -> bool {
        self.flight.as_ref().is_some_and(|flight| flight.model_allowed)
    }

    fn observe_settings(&mut self, settings: PlanningSettings, native_research: bool, now: Instant) {
        if self.settings.as_ref().is_some_and(|previous| previous != &settings) {
            let was_allowed = self.settings.as_ref().is_some_and(|previous| previous.allowed);
            let model_in_flight = self.model_in_flight();
            if model_in_flight {
                self.cancel();
            }
            if was_allowed != settings.allowed || self.issue.is_some() || model_in_flight {
                self.issue = None;
                self.ranked = None;
                if !native_research {
                    self.schedule.retry_native(now);
                }
            }
        }
        self.settings = Some(settings);
    }

    fn planning_issue(&self) -> Option<&PlanningIssue> {
        self.configuration_issue.as_ref().or(self.issue.as_ref())
    }

    pub(crate) fn planning_message(&self) -> Option<(&'static str, &str)> {
        self.planning_issue().map(|issue| (issue.status(), issue.detail()))
    }

    pub(crate) fn activity(&self) -> &'static str {
        match &self.flight {
            Some(flight) if flight.model_allowed => "AI-assisted planning",
            Some(_) => "Native research in progress",
            None => self.planning_issue().map_or_else(
                || if self.overlay.is_some() { "Recommendation available" } else { "Idle" },
                PlanningIssue::status,
            ),
        }
    }

    pub(super) fn cancel(&mut self) {
        if let Some(flight) = &self.flight {
            flight.stop.store(true, Ordering::Release);
        }
    }

    pub(super) fn reset(&mut self) {
        self.cancel();
        self.input = None;
        self.schedule = Schedule::default();
        self.overlay = None;
        self.ranked = None;
        self.hosted_started = None;
        self.settings = None;
        self.issue = None;
        self.configuration_issue = None;
        self.last_usage = None;
    }
}

impl Drop for Executive {
    fn drop(&mut self) {
        if let Some(flight) = &self.flight {
            flight.stop.store(true, Ordering::Release);
        }
    }
}

struct NoTools;
impl ToolHost for NoTools {
    fn tools(&self) -> Vec<ToolSpec> {
        Vec::new()
    }
    fn call(&self, _: &str, _: &Value) -> Result<Value, String> {
        Err("No executive tools".into())
    }
}

fn run_decision(
    backend: &dyn Backend,
    host: &dyn ToolHost,
    packet: String,
    context: DecisionContext,
    stop: &AtomicBool,
    deadline: Instant,
    policy: QuestionPolicy,
    session: &SessionUsage,
    usage: &mut QuestionUsage,
    evidence: Option<&DecisionEvidence<'_>>,
) -> PlanningResult {
    let packet = serde_json::from_str::<Value>(&packet).map_err(|_| {
        PlanningIssue::Failed("Could not prepare the planning choices.".into())
    })?;
    let packet = if let Some(host) = evidence { host.packet(packet) } else { packet };
    let offered = packet["choices"].as_array().map_or(0, Vec::len);
    let packet = packet.to_string();
    let reply = nexus_ai::ask_with_budget(
        backend,
        INSTRUCTIONS,
        host,
        &mut Vec::new(),
        packet,
        stop,
        deadline,
        policy,
        session,
        |step| usage.record(&step),
    )?;
    if reply.truncated {
        return Err(PlanningIssue::Incomplete("The model's planning response was cut short."));
    }
    let candidates = evidence.map(|host| host.candidates());
    let decision = Decision::validate(context, &reply.text, offered, candidates.as_deref().map_or(&[], Vec::as_slice));
    match &decision {
        Ok(value) => tracing::info!(outcome = value.kind(), "Income decision"),
        Err(reason) => tracing::info!(rejection = ?reason, "Income decision rejected"),
    }
    decision.map_err(PlanningIssue::Rejected)
}

pub(super) fn hosted_income_context(
    snapshot: (&crate::objectives::Memory, i64),
    evidence: AssessmentEvidence<'_>,
) -> Option<DecisionContext> {
    use crate::objectives::assessment::{Selection, assess};
    let evidence = evidence.without_frontier();
    let AssessmentResult::Assessed(assessment) = assess(Some(snapshot), Selection::Active, evidence) else {
        return None;
    };
    PlanInput::mission_for(&assessment, evidence).and_then(|mission| mission.decision_context)
        .or_else(|| DecisionContext::income(&assessment, evidence))
}

impl AssistantService {
    pub(crate) fn update_executive(
        &mut self,
        ctx: &egui::Context,
        mut tools: NexusTools,
        ai: &AiSettings,
        objectives: &ObjectiveService,
        model: &Model,
        shared: &Arc<parking_lot::RwLock<Model>>,
        live: bool,
        searches: &mut SearchEvidence,
        regional: Option<crate::pages::exobio::evidence::Request>,
    ) {
        let now = Instant::now();
        let evidence = AssessmentEvidence::capture(model, live);
        if let Some(turn) = &self.income {
            let preferences = objectives.ask_scope(model)
                .filter(|(fid, source)| !crate::launch::local_only()
                    && !(ai.provider == ProviderKind::OpenAi && ai.openai_text_only)
                    && ai.memory_enabled(fid, source))
                .and_then(|_| objectives.local_snapshot(model).map(|(m, _)| m));
            if turn.busy() {
                self.poll_income(ctx, tools, model, live, regional, preferences);
                return;
            }
            if turn.expired(model, live, preferences) {
                if let Some(turn) = &mut self.income {
                    turn.retire_results();
                }
                self.dismiss_objective_offer();
            }
        }
        let snapshot = objectives.local_snapshot(model);
        let key = snapshot.and_then(|(m, revision)| {
            m.active?;
            Some(InputRevision {
                scope: Scope::capture(model, evidence)?,
                epoch: objectives.scope_epoch(),
                revision,
                events: model.events_applied,
                searches: searches.revision(),
                aboard: evidence.aboard_mapping_ship(),
                route: model.active()?.nav_route_revision,
                services: crate::objectives::opportunities::needed_services(evidence),
                research_fresh: self.executive.schedule.current().and_then(|context| searches.income_expires(context))
                    .is_some_and(|expires| now < expires),
            })
        });
        let model_authorized = !crate::launch::local_only()
            && objectives
                .ask_scope(model)
                .is_some_and(|(fid, source)| ai.proactive_enabled(fid, source));
        if key != self.executive.input {
            self.executive.input = key;
            let context = snapshot
                .filter(|_| self.executive.input.is_some())
                .and_then(|(memory, rev)| {
                    let id = memory.active?;
                    if memory.has_current_mission(id) {
                        return DecisionContext::recovery(
                            memory,
                            rev,
                            evidence.with_searches(Some(searches)),
                        );
                    }
                    let AssessmentResult::Assessed(assessment) =
                        crate::objectives::assessment::assess(
                            Some((memory, rev)),
                            crate::objectives::assessment::Selection::Active,
                            evidence,
                        )
                    else {
                        return None;
                    };
                    let gameplay = evidence.with_searches(Some(searches));
                    let research = DecisionContext::income(&assessment, gameplay);
                    let mut mission_context = PlanInput::mission_for(&assessment, gameplay)
                        .and_then(|mission| mission.decision_context);
                    if let (Some(research), Some(context)) = (research.as_ref(), mission_context.as_mut()) {
                        context.match_income_scope(research);
                    }
                    mission_context.or(research)
                });
            self.executive.schedule.observe(context, now);
        }
        let native_research = self.executive.schedule.current().is_some_and(|context| context.income.is_some());
        let cfg = ai.provider();
        self.executive.configuration_issue = if model_authorized {
            if !cfg.is_ready() || !model_service_allowed(crate::launch::local_only(), &cfg) {
                Some(PlanningIssue::Blocked("Check the model connection and request permissions in Ask settings.".into()))
            } else if cfg.kind == ProviderKind::OpenAi && cfg.openai_text_only {
                Some(PlanningIssue::Blocked("Turn off text-only mode in Ask settings to allow AI planning.".into()))
            } else if !cfg.tools_enabled() {
                Some(PlanningIssue::Blocked("Enable function calling for the configured model in Ask settings.".into()))
            } else {
                None
            }
        } else {
            None
        };
        let model_configured = model_authorized && self.executive.configuration_issue.is_none();
        let executing_mission = snapshot.is_some_and(|(memory, _)| {
            memory.active.is_some_and(|id| memory.has_current_mission(id)
                || memory.awaiting_collection_redemption(id))
        });
        let model_allowed = model_configured && objectives.issue().is_none() && !executing_mission;
        self.executive.observe_settings(PlanningSettings {
            allowed: model_configured,
            // Treat invalid settings consistently so NaN cannot look like an edit
            // on every frame and continually restart background planning.
            limits: nexus_ai::budget::UsageLimits {
                session_spend_usd: ai.usage_limits.session_spend_usd
                    .map(|limit| if limit.is_finite() { limit } else { 0.0 }),
                ..ai.usage_limits
            },
            rates: ai.effective_rates().filter(|rates| {
                [rates.input_usd_per_million, rates.output_usd_per_million].into_iter()
                    .all(|rate| rate.is_finite() && rate > 0.0)
            }),
        }, native_research, now);
        let enabled = model_allowed || native_research;
        if !model_configured {
            searches.set_decision(None);
        }
        if let Some(flight) = &self.executive.flight
            && (flight.cache_deadline.is_some_and(|at| now >= at) || flight.model_allowed && !model_allowed
                || self.executive.schedule.current().is_none_or(|context| {
                    if flight.model_allowed {
                        !context.same_planning_inputs(&flight.context)
                    } else {
                        !context.same_research(&flight.context)
                    }
                }))
        {
            flight.stop.store(true, Ordering::Release);
        }
        let storage_ready = objectives.local_memory(model).is_some();
        let mut published_research = false;
        if storage_ready
            && let Some(flight) = &self.executive.flight
            && let Ok(report) = flight.native_preview.try_recv()
            && !flight.stop.load(Ordering::Acquire)
            && self.executive.schedule.current().is_some_and(|context| context.same_research(&flight.context))
            && searches.fresh_income_report(&flight.context).is_none()
        {
            searches.set_income_report(flight.context.clone(), report);
            published_research = true;
        }
        if (!enabled || storage_ready)
            && let Some(flight) = &mut self.executive.flight
            && let Some(result) = flight.result.poll_outcome()
        {
            if let Ok((decision, usage, report)) = result {
                let current = self.executive.schedule.current();
                if enabled && !flight.stop.load(Ordering::Acquire) {
                    if flight.model_allowed && model_allowed {
                        match (decision, current.filter(|context| context.same_planning_inputs(&flight.context))) {
                            (Some(Ok(decision)), Some(context)) => {
                                let decision = decision.for_native(context);
                                self.executive.issue = decision.is_none().then_some(PlanningIssue::Incomplete(
                                    "The recommendation could not be matched to the current objective choices.",
                                ));
                                searches.set_decision(decision.map(|value| (context.clone(), value)));
                            }
                            // Progress-only changes can invalidate a recommendation while
                            // the request failure still applies to the same planned work.
                            (Some(Err(PlanningIssue::Rejected(Rejection::UnknownCandidate))), Some(context)) => {
                                searches.set_decision(None);
                                self.executive.issue = Some(unsupported_candidate(context));
                            }
                            (Some(Err(issue)), _) => self.executive.issue = Some(issue),
                            _ => {}
                        }
                    }
                    if let Some((key, report)) = report
                        && current.is_some_and(|context| context.same_research(&key))
                    {
                        searches.set_regional(Some((key.clone(), report.regional.clone())));
                        searches.set_income_report(key, report);
                        published_research = true;
                    }
                } else if flight.model_allowed && !model_allowed
                    && current.is_some_and(|context| context.same_research(&flight.context))
                {
                    self.executive.schedule.retry_native(now);
                }
                if flight.model_allowed && !flight.stop.load(Ordering::Acquire) {
                    self.executive.last_usage = Some(usage);
                }
            } else if flight.model_allowed && !flight.stop.load(Ordering::Acquire) {
                self.executive.issue = Some(PlanningIssue::Failed("The planning worker stopped before returning a decision.".into()));
            }
            searches.clear_income_pending(&flight.context);
            self.executive.flight = None;
        }
        if published_research {
            // Rebuild the planner from the new evidence before asking for a decision.
            ctx.request_repaint();
            return;
        }
        let current = self.executive.schedule.current();
        self.executive.overlay = current.and_then(|context| {
            match searches.decision_for(context) {
                Some(Decision::Conditional { candidate, .. }) =>
                    Some(("Preparation or verification required".into(), candidate.destination.clone())),
                decision => context.overlay(decision.as_ref().and_then(Decision::ranking)),
            }
        });
        if !enabled
            || !storage_ready
            || self.busy()
            || self.draining()
            || self.executive.flight.is_some()
        {
            return;
        }
        let Some((context, (memory, revision))) = current.cloned().zip(snapshot) else {
            return;
        };
        let expires = native_research.then(|| searches.income_expires(&context)).flatten();
        let research_ready = expires.is_some_and(|at| at > now);
        if let Some(expires) = expires.filter(|at| *at > now) {
            ctx.request_repaint_after(expires.saturating_duration_since(now));
        }
        let allow_frontier = cfg.kind == ProviderKind::Local;
        let model_context = if research_ready && model_allowed && !allow_frontier {
            hosted_income_context((memory, revision), evidence.with_searches(Some(searches)))
        } else {
            Some(context.clone())
        };
        let sampling = model.active().is_some_and(|game| game.exobio.current.is_some());
        let rank_now = !sampling && searches.decision_for(&context).is_none() && model_context.as_ref().is_some_and(|context| {
            self.executive.should_rank(context, research_ready, model_allowed)
        });
        let research_now = native_research && !research_ready;
        if !research_now {
            if sampling || !model_allowed {
                return;
            }
            let Some(wait) = self.executive.hosted_wait(now) else { return };
            let wait = wait.max(self.executive.schedule.coalescing(now));
            if !wait.is_zero() {
                ctx.request_repaint_after(wait);
                return;
            }
        }
        if !rank_now {
            if research_ready {
                return;
            }
            let wait = if native_research {
                self.executive.schedule.wait_for_income(now, expires)
            } else {
                self.executive.schedule.wait(now)
            };
            let Some(wait) = wait else { return };
            if !wait.is_zero() {
                ctx.request_repaint_after(wait);
                return;
            }
            self.executive.schedule.started(now);
        }
        let call_model = !research_now;
        if call_model {
            self.executive.hosted_started = Some(now);
        }
        let ranking_report = if rank_now {
            self.executive.ranked = model_context.clone().map(|context| {
                let attempts = self.executive.ranked.as_ref().filter(|(previous, _)| context.same_research(previous))
                    .map_or(1, |(_, attempts)| attempts.saturating_add(1));
                (context, attempts)
            });
            searches.fresh_income_report(&context).cloned()
        } else {
            None
        };
        let notes: Vec<_> = memory
            .notes
            .iter()
            .rev()
            .filter(|n| n.share_with_ask && n.kind == NoteKind::Preference)
            .take(2)
            .map(|n| n.text.clone())
            .collect();
        let history: Vec<_> = memory
            .active
            .filter(|&id| memory.has_current_mission(id)).and_then(|id| memory.mission_lines(id))
            .unwrap_or_default()
            .into_iter()
            .take(3)
            .map(|line| line.chars().take(180).collect::<String>())
            .collect();
        let packet = model_context.as_ref().and_then(|context| context.prompt(&notes, &history));
        let mut policy = QuestionPolicy::new(TaskClass::Planning, false, ai.usage_limits)
            .with_pricing(cfg.kind != ProviderKind::Local, ai.effective_rates());
        if ranking_report.is_some() {
            policy.requests = policy.requests.min(4);
            policy.tools = policy.tools.min(policy.requests.saturating_sub(1).saturating_mul(2).min(4));
        } else {
            policy.requests = policy.requests.min(1);
            policy.tools = 0;
        }
        let model_budget = cfg.model_budget(policy);
        let stop = Arc::new(AtomicBool::new(false));
        let cancel = stop.clone();
        let owner = CommanderScope::capture(model);
        let shared = shared.clone();
        let cache_deadline = rank_now.then_some(expires).flatten();
        let deadline = cache_deadline.map_or(now + QUESTION_TIMEOUT, |expiry| expiry.min(now + QUESTION_TIMEOUT));
        tools.commander_scope = Some(owner.clone());
        if call_model && !allow_frontier {
            tools.frontier = None;
            tools.caller = crate::ai_tools::Caller::for_provider(cfg.kind);
        }
        tools.ask_work = Some(crate::ai_tools::AskWork {
            stop: cancel.clone(),
            deadline,
            db_budget: nexus_galaxy::ReadBudget::new(5_000, cancel.clone(), deadline),
        });
        let position = model.active().is_some_and(|game| game.location.star_pos
            .is_some_and(|coordinates| coordinates.iter().all(|coordinate| coordinate.is_finite())));
        let (http, session, rt) = (self.http.clone(), self.session_usage.clone(), tools.rt.clone());
        let jump = model.active().map(crate::tours::jump_range).unwrap_or(20.0);
        let fuel = model.active().and_then(crate::objectives::valuation::Fuel::capture);
        let observed_jump = model.active().and_then(|game| game.fleet.current()).map(|ship| ship.max_jump_range);
        let mining_equipment = model.active().and_then(MiningEquipment::observed);
        let flight_context = context.clone();
        let rates = ai.effective_rates();
        let (publish_native, native_preview) = crossbeam_channel::bounded(1);
        let repaint = ctx.clone();
        let result = Job::spawn(ctx, move || {
            let budget = RequestBudget::new(deadline).with_model_budget(model_budget);
            let remote = Remote {
                http: &http,
                rt: &rt,
                cfg: &cfg,
                model: cfg.model.clone(),
                stop: Some(&cancel),
                budget: &budget,
            };
            let mut usage = QuestionUsage::new(cfg.kind, cfg.measurement_model(&cfg.model));
            usage.policy = Some(policy);
            usage.model_budget = Some(model_budget);
            usage.rates = rates;
            if !owner.matches(&shared.read()) {
                return (None, usage, None);
            }
            let research = research_now.then(|| Research::new(&tools, &context, position)).flatten().map(|research| {
                let research = research.with_readiness(&tools);
                let mut report = research.finish();
                if regional.is_some() && !cancel.load(Ordering::Acquire) {
                    let _ = publish_native.try_send(report.clone());
                    repaint.request_repaint();
                }
                research.regional(&tools, regional.as_ref(), jump, &mut report);
                report.log_coverage();
                report
            });
            // Cached research can outlive a journal analysis at the same location.
            let mut ranking_report = ranking_report;
            if let Some(report) = &mut ranking_report {
                for search in &mut report.regional {
                    super::research::personalize(&tools, search);
                }
            }
            let follow_up = ranking_report.as_ref().zip(model_context.as_ref())
                .map(|(report, context)| {
                    let host = DecisionEvidence::new(&tools, context, report, allow_frontier)
                        .with_jump(observed_jump).with_fuel(fuel)
                        .with_mining_equipment(mining_equipment);
                    if let Some(request) = regional.as_ref() {
                        host.with_regional(&tools, request, jump)
                    } else {
                        host
                    }
                });
            let host: &dyn ToolHost = follow_up.as_ref().map_or(&NoTools as &dyn ToolHost, |host| host);
            let advice = call_model.then(|| {
                let (packet, context) = packet.zip(model_context.clone())
                    .ok_or_else(|| PlanningIssue::Failed("Could not prepare the objective for AI planning.".into()))?;
                let decision = run_decision(&remote, host, packet, context, &cancel, deadline, policy, &session, &mut usage, follow_up.as_ref());
                if let Err(issue) = &decision {
                    tracing::info!(status = issue.status(), category = issue.category(), "Income planning ended");
                }
                decision
            });
            let report = if cancel.load(Ordering::Acquire) {
                None
            } else {
                research.map(|report| (context.clone(), report))
            };
            usage.elapsed = now.elapsed();
            (advice, usage, report)
        });
        if research_now {
            searches.set_income_pending(flight_context.clone());
        }
        self.executive.flight = Some(Flight { stop, context: flight_context, model_allowed: call_model, cache_deadline, native_preview, result });
    }
}

#[cfg(test)]
pub(crate) use tests::{colonia_decide, simulate_income};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::objectives::plan::{fixture_input, mapping_fixture};
    use nexus_ai::budget::UsageLimits;

    pub(crate) fn simulate_income(context:DecisionContext, expected:&str, minutes:Option<u32>) {
        use serde_json::json;
        let policy = QuestionPolicy::new(TaskClass::Planning, false, UsageLimits::default())
            .with_pricing(true, None);
        let packet = context.prompt(&[], &[]).unwrap();
        let data: Value = serde_json::from_str(&packet).unwrap();
        assert_eq!(data["choices"][0]["id"], expected);
        assert_eq!(data["choices"][0]["actionable"], true);
        assert_eq!(context.income.as_ref().unwrap().minutes, minutes);
        let session = SessionUsage::default();
        let execute = |reply:Value| run_decision(
            &Script(Some(reply.to_string())), &NoTools, packet.clone(), context.clone(),
            &AtomicBool::new(false), Instant::now()+Duration::from_secs(2),
            policy, &session, &mut QuestionUsage::default(), None);
        let good = json!({"outcome":"actionable","candidate":expected,"basis":"estimate"});
        let decision = execute(good.clone()).unwrap();
        let ranking = decision.ranking().unwrap();
        assert_eq!(ranking.primary,0);
        assert_eq!(ranking.rationale(),context.offers[0].outcome);
        let mut wrong = good;
        wrong["margin_cr"] = json!(99999999);
        assert!(matches!(execute(wrong),Err(PlanningIssue::Rejected(_))));
    }

    pub(crate) fn colonia_decide(
        model: &Model,
        memory: &crate::objectives::Memory,
        revision: i64,
        searches: &mut SearchEvidence,
        exclude: Option<&str>,
    ) -> String {
        use nexus_ai::ToolCall;
        use serde_json::json;
        struct LocalData;
        impl ToolHost for LocalData {
            fn tools(&self) -> Vec<ToolSpec> { Vec::new() }
            fn call(&self, name: &str, args: &Value) -> Result<Value, String> {
                let now = nexus_journal::Timestamp::now().0;
                match name {
                    "trade_routes" => Ok(json!({"capital_cr": 50_000, "free_cargo_t": 8, "routes":[{
                        "commodity":"Gold", "commodity_symbol":"gold", "tonnes":8,"hop_ly":2,
                        "buy_at":{"station":"Fixture Pickup", "system":"Colonia", "system_address":12345,
                            "market_id":50, "observed_unix":now-60,"price":100,"stock":12,"age_hours":0.02,"distance_ly":0},
                        "sell_at":{"station":"Fixture Buyer", "system":"Nearby", "system_address":2,
                            "market_id":70, "observed_unix":now-60,"price":350,"demand":12,"age_hours":0.02,"distance_ly":2}
                    }]})),
                    "mining_hotspots" if args["commodity"] == "Platinum" => Ok(json!({
                        "commodity":"Platinum","commodity_symbol":"platinum",
                        "hotspots":[{"ring":"Ring B", "system":"Nearby", "system_address":2,
                            "distance_ly":2,"ring_type":"Metallic"}],
                        "best_sell_prices":[{"system":"Colonia","station":"Fixture Buyer","market_id":50,
                            "system_address":12345,"price":250000,"demand":12,
                            "observed_unix":now-60,"fleet_carrier":false,"distance_ly":0}]
                    })),
                    "mining_hotspots" | "conflicts_near" => Ok(json!({})),
                    "exobiology_here" => Ok(json!({"bio_bodies": []})),
                    "nearest_service" if args["service"] == "vista_genomics" => Ok(json!({"stations":[{
                        "station":"Fixture Vista","system":"Colonia","distance_ly":0,
                    }]})),
                    _ => panic!("unexpected controlled lookup {name}"),
                }
            }
        }

        struct Replay;
        impl Backend for Replay {
            fn complete(&self, system: &str, tools: &[ToolSpec], turns: &[Turn]) -> Result<Reply, AiError> {
                assert!(system.contains("insufficient"));
                assert_eq!(tools[0].name, "investigate_income");
                let Some(Turn::User(packet)) = turns.first() else { panic!("native packet expected") };
                let packet: Value = serde_json::from_str(packet).unwrap();
                let research = &packet["research"];
                assert!(research["trading"].as_str().unwrap().contains("Gold"));
                assert!(research["mining"].as_str().unwrap().contains("Platinum"));
                assert!(research["exploration"].as_str().unwrap().contains("650000 Cr"));
                assert!(research["exobiology"].as_str().unwrap().contains("Genetic Sampler"));
                let (text, calls) = if let Some(Turn::ToolResult { content, is_error, .. }) = turns.last() {
                    assert!(!is_error && content.contains("Fixture Vista"));
                    let choice = packet["choices"].as_array().unwrap().iter().find(|row| {
                        row["actionable"] == true && row["id"].as_str().unwrap().starts_with("sample-travel/")
                    }).expect("advertised journal-trackable biology candidate");
                    (json!({"outcome":"actionable","candidate":choice["id"],"basis":"estimate"}).to_string(), vec![])
                } else {
                    (String::new(), vec![ToolCall {
                        id: "check-vista".into(), name: "investigate_income".into(), args: json!({"check":"vista"}),
                    }])
                };
                Ok(Reply { text, calls, raw: Value::Null, usage: Usage::default(), truncated: false })
            }
        }

        let assessment_evidence = AssessmentEvidence::capture(model, true);
        let AssessmentResult::Assessed(assessment) = crate::objectives::assessment::assess(
            Some((memory, revision)), crate::objectives::assessment::Selection::Active, assessment_evidence,
        ) else { panic!("running Colonia objective expected") };
        let key = DecisionContext::income(&assessment, assessment_evidence).unwrap();
        let local = LocalData;
        let mut report = Research::new(&local, &key, true).unwrap().finish();
        report.regional = crate::pages::exobio::evidence::colonia_income_searches(model, exclude);
        searches.set_regional(Some((key.clone(), report.regional.clone())));
        searches.set_income_report(key, report.clone());

        let input = fixture_input(memory, revision, model, true).with_searches(searches);
        let native_plan = input.generate(memory.active.unwrap()).unwrap();
        assert!(!input.mission_choices(&native_plan).is_empty(), "native mission preview");
        let context = native_plan.mission.unwrap().decision_context.unwrap();
        let packet = context.prompt(&[], &[]).unwrap();
        let host = DecisionEvidence::new(&local, &context, &report, false).with_jump(Some(20.0));
        let policy = QuestionPolicy::new(TaskClass::Planning, false, UsageLimits::default());
        let session = SessionUsage::default();
        let run = |backend: &dyn Backend| run_decision(
            backend, &host, packet.clone(), context.clone(), &AtomicBool::new(false),
            Instant::now() + Duration::from_secs(2), policy, &session, &mut QuestionUsage::default(), Some(&host),
        );
        assert!(matches!(run(&Script(None)), Err(PlanningIssue::ProviderBlocked(..))));
        assert!(!input.mission_choices(&input.generate(memory.active.unwrap()).unwrap()).is_empty());
        let decision = run(&Replay).unwrap();
        assert_eq!(session.counts(), (3, 1));
        let ranking = decision.ranking().unwrap();
        let id = context.offers[ranking.primary].id.clone();
        searches.set_decision(Some((context, decision)));
        id
    }

    struct Script(Option<String>);
    impl Backend for Script {
        fn complete(&self, _: &str, tools: &[ToolSpec], _: &[Turn]) -> Result<Reply, AiError> {
            let text = self.0.clone().ok_or(AiError::NoModel)?;
            assert!(tools.is_empty());
            Ok(Reply {
                text,
                calls: Vec::new(),
                raw: Value::Null,
                usage: Usage {
                    input_tokens: Some(31),
                    output_tokens: Some(12),
                    ..Default::default()
                },
                truncated: false,
            })
        }
    }

    #[test]
    fn hosted_income_requests_exclude_frontier_values_and_native_vetoes() {
        use crate::objectives::assessment::{Selection, assess};
        use nexus_journal::{Event, EventCtx, Timestamp};
        use serde_json::json;

        let (mut model, mut memory, mut searches) = crate::pages::exobio::evidence::colonia_fixture(false);
        let arrival = model.active().unwrap().location.last_arrival.0;
        for (offset, name, line) in [
            (1, "Loadout", r#"{"Ship":"sidewinder","ShipID":7,"CargoCapacity":20,"Modules":[{"Slot":"Slot01_Size2","Item":"Int_CargoRack_Size2_Class1","On":true,"Health":1.0}]}"#),
            (2, "Docked", r#"{"StarSystem":"Colonia","SystemAddress":12345,"StationName":"Fixture Port","MarketID":50}"#),
        ] {
            let ts = Timestamp(arrival + offset);
            model.apply(&EventCtx { ts, name, line, live: false }, &Event::parse(name, line).unwrap(),
                &mut nexus_model::Alerts::disabled());
        }
        model.active_mut().unwrap().inventory.cargo.updated = Timestamp(arrival + 2);
        memory.objectives[0].draft = crate::objectives::goal::interpret("Maximize income. Only trading.").unwrap();
        let evidence = AssessmentEvidence::capture(&model, true);
        let AssessmentResult::Assessed(assessment) = assess(Some((&memory, 1)), Selection::Active, evidence) else {
            panic!("active fixture");
        };
        let key = DecisionContext::income(&assessment, evidence).unwrap();
        let now = Timestamp::now();
        let mut route = json!({
            "commodity":"Gold", "commodity_symbol":"gold", "tonnes":10, "hop_ly":4.0,
            "buy_at":{"station":"Fixture Port","system":"Colonia","system_address":12345,"market_id":50,
                "observed_unix":now.0-60,"stock":10,"price":100,"distance_ly":0.0,"age_hours":0.02},
            "sell_at":{"station":"Buyer Port","system":"Fixture Buyer","system_address":2,"market_id":70,
                "observed_unix":now.0-60,"demand":10,"price":250,"age_hours":0.02},
            "frontier_quote":{"market_id":50,"observed_at":now.to_iso(),"stock":73,"buy_price":101,"demand":987654}
        });
        let report = Report::trade_fixture(&route);
        searches.set_income_report(key.clone(), report.clone());
        let gameplay = evidence.with_searches(Some(&searches));
        let native = PlanInput::mission_for(&assessment, gameplay).unwrap().decision_context.unwrap();
        assert!(native.offers[0].evidence.contains("987,654"));
        assert!(
            native.offers[0].outcome.contains("1,490 Cr")
                && native.offers[0].outcome.contains("1,010 Cr")
        );
        let hosted = hosted_income_context((&memory, 1), gameplay).unwrap();
        let packet = hosted.prompt(&[], &[]).unwrap();
        assert!(packet.contains("trade/50/70/gold/10"));
        assert!(!packet.contains("Frontier") && !packet.contains("987,654"));
        let hosted_packet = DecisionEvidence::new(&NoTools, &hosted, &report, false)
            .packet(serde_json::from_str(&packet).unwrap()).to_string();
        assert!(hosted_packet.contains("Gold") && hosted_packet.contains("trade/50/70/gold/10"));
        assert!(!hosted_packet.contains("Frontier") && !hosted_packet.contains("987,654"));
        let conversation_packet = |searches: &SearchEvidence| {
            super::super::mission::Context {
                snapshot: Some((&memory, 1)), model: &model, live: true, searches: Some(searches),
                plan: Some(crate::objectives::plan::fixture_input(&memory, 1, &model, true).with_searches(searches)),
            }.shared_memory(memory.active.unwrap()).unwrap()
                .call(crate::objectives::RETRIEVE, &json!({})).unwrap().to_string()
        };
        let discussion = conversation_packet(&searches);
        assert!(discussion.contains("Gold") && discussion.contains("Fixture Buyer"), "{discussion}");
        assert!(discussion.contains("1,500 Cr") && discussion.contains("1,000 Cr"));
        assert!(!discussion.contains("1,490 Cr") && !discussion.contains("1,010 Cr"));
        assert!(!discussion.contains("Frontier") && !discussion.contains("987,654"), "{discussion}");
        let comparison = |allow_frontier| DecisionEvidence::new(&NoTools, &hosted, &report, allow_frontier)
            .call("investigate_income", &json!({"check":"comparison"})).unwrap().to_string();
        assert!(comparison(true).contains("987,654"));
        assert!(!comparison(false).contains("Frontier") && !comparison(false).contains("987,654"));

        route["frontier_quote"]["stock"] = json!(1);
        searches.set_income_report(key, Report::trade_fixture(&route));
        let gameplay = evidence.with_searches(Some(&searches));
        assert!(PlanInput::mission_for(&assessment, gameplay).unwrap().decision_context.is_none());
        let projected = hosted_income_context((&memory, 1), gameplay).unwrap();
        assert_eq!(hosted.offers, projected.offers);
        assert!(!conversation_packet(&searches).contains("Fixture Buyer"));
    }

    #[test]
    fn regional_refresh_keeps_matching_native_income_evidence() {
        let (model, mut memory) = mapping_fixture();
        memory.objectives[0].draft = crate::objectives::goal::interpret("Maximize income.").unwrap();
        let evidence = AssessmentEvidence::capture(&model, true);
        let AssessmentResult::Assessed(assessment) = crate::objectives::assessment::assess(
            Some((&memory, 1)), crate::objectives::assessment::Selection::Active, evidence,
        ) else { panic!("active fixture") };
        let key = DecisionContext::income(&assessment, evidence).unwrap();
        let report = Report::trade_fixture(&serde_json::json!({
            "commodity":"Gold", "tonnes":1, "hop_ly":1,
            "buy_at":{"station":"A","price":100,"distance_ly":0,"stock":2,"age_hours":1},
            "sell_at":{"station":"B","price":200,"demand":2,"age_hours":1}
        }));
        let mut searches = SearchEvidence::default();
        searches.set_income_report(key.clone(), report);
        let expires = searches.income_expires(&key);
        searches.set_income_pending(key.clone());
        assert!(searches.income_report(&key).unwrap().contains("Research in progress"));
        assert_eq!(searches.trades(&key).len(), 1);
        searches.clear_income_pending(&key);
        assert_eq!(searches.income_expires(&key), expires);
        assert_eq!(searches.trades(&key).len(), 1);
        assert!(!searches.income_report(&key).unwrap().contains("Research in progress"));
    }

    #[test]
    fn income_recommendation_waits_for_research_and_ranks_once() {
        let (model, mut memory) = mapping_fixture();
        memory.objectives[0].draft = crate::objectives::goal::interpret("Maximize income.").unwrap();
        let game = AssessmentEvidence::capture(&model, true);
        let AssessmentResult::Assessed(assessment) = crate::objectives::assessment::assess(
            Some((&memory, 1)), crate::objectives::assessment::Selection::Active, game,
        ) else { panic!("active fixture") };
        let initial = DecisionContext::income(&assessment, game).unwrap();
        let known = fixture_input(&memory, 1, &model, true).generate(1).unwrap()
            .mission.unwrap().decision_context.unwrap().offers;
        let mut reviewed = initial.clone();
        reviewed.offers = known;
        if reviewed.offers.len() == 1 {
            let mut discovered = reviewed.offers[0].clone();
            discovered.id = "confirmed-new-opportunity".into();
            reviewed.offers.push(discovered);
        }
        assert!(reviewed.offers.len() > 1);
        let mut executive = Executive::default();
        assert!(!executive.should_rank(&reviewed, false, true));
        assert!(executive.should_rank(&initial, true, true));
        assert!(!executive.should_rank(&reviewed, true, false));
        assert!(executive.should_rank(&reviewed, true, true));
        executive.ranked = Some((reviewed.clone(), 1));
        assert!(!executive.should_rank(&reviewed, true, true));
        let now = Instant::now();
        executive.hosted_started = Some(now);
        executive.issue = Some(AiError::Status { code: 503, message: "fixture".into() }.into());
        assert_eq!(executive.hosted_wait(now), Some(Duration::from_secs(180)));
        assert_eq!(executive.hosted_wait(now + Duration::from_secs(180)), Some(Duration::ZERO));
        assert!(executive.should_rank(&reviewed, true, true));
        executive.ranked = Some((reviewed.clone(), 2));
        assert!(!executive.should_rank(&reviewed, true, true));
        executive.issue = Some(AiError::Status { code: 429, message: "fixture".into() }.into());
        assert_eq!(executive.hosted_wait(now + Duration::from_secs(600)), None);
        executive.issue = None;
        executive.ranked = Some((reviewed.clone(), 1));
        reviewed.offers[0].outcome = "Materially different estimate".into();
        assert!(executive.should_rank(&reviewed, true, true));
    }

    #[test]
    fn empty_income_choices_can_propose_a_validated_strategy() {
        use nexus_ai::ToolCall;
        use serde_json::json;
        struct Market;
        impl ToolHost for Market {
            fn tools(&self) -> Vec<ToolSpec> { Vec::new() }
            fn call(&self, name: &str, args: &Value) -> Result<Value, String> {
                assert_eq!(name, "trade_routes");
                assert_eq!(args["radius_ly"], 100);
                Ok(json!({"capital_cr": 50000, "free_cargo_t": 8, "routes":[{
                    "commodity": "Gold", "tonnes": 8, "hop_ly": 2,
                    "buy_at":{"station":"Depot", "system":"Alpha", "system_address":100,"market_id":88,
                        "price":200,"stock":12,"age_hours":1,"distance_ly":24},
                    "sell_at":{"station":"Exchange", "system":"Beta", "system_address":200,"market_id":89,
                        "price":500,"demand":12,"age_hours":1,"distance_ly":25}
                }]}))
            }
        }
        struct Strategist(&'static str);
        impl Backend for Strategist {
            fn complete(&self, _: &str, _: &[ToolSpec], turns: &[Turn]) -> Result<Reply, AiError> {
                let result = turns.iter().find_map(|t| match t {
                    Turn::ToolResult { content, .. } => Some(content), _ => None,
                });
                let (text, calls) = if let Some(result) = result {
                    assert!(result.contains("2,400 Cr commodity margin"));
                    assert!(result.contains("expanded_trade/0"));
                    (json!({"outcome":"conditional","candidate":self.0}).to_string(), Vec::new())
                } else {
                    assert!(matches!(turns.last(), Some(Turn::User(text)) if text.contains("\"choices\":[]")));
                    (String::new(), vec![ToolCall { id: "compare".into(), name: "investigate_income".into(),
                        args: json!({"check":"expanded_trade"}) }])
                };
                Ok(Reply { text, calls, raw: Value::Null, truncated: false, usage: Usage {
                    input_tokens: Some(420), output_tokens: Some(64), cached_tokens: Some(120), reasoning_tokens: Some(16),
                } })
            }
        }
        let (model, mut memory) = mapping_fixture();
        memory.objectives[0].draft = crate::objectives::goal::interpret("I am in Colonia and need to make the most money possible.").unwrap();
        let evidence = AssessmentEvidence::capture(&model, true);
        let AssessmentResult::Assessed(assessment) = crate::objectives::assessment::assess(
            Some((&memory, 1)), crate::objectives::assessment::Selection::Active, evidence,
        ) else { panic!("active income fixture") };
        let context = DecisionContext::income(&assessment, evidence).unwrap();
        assert!(context.offers.is_empty() && Executive::default().should_rank(&context, true, true));
        let report = Report::trade_fixture(&json!({
            "commodity":"Gold","tonnes":1,"hop_ly":1,
            "buy_at":{"station":"A","price":100,"distance_ly":0,"stock":2,"age_hours":1},
            "sell_at":{"station":"B","price":200,"demand":2,"age_hours":1}
        }));
        let session = SessionUsage::default();
        let rates = Some(TokenRates { cached_usd_per_million: None, input_usd_per_million: 1.0, output_usd_per_million: 1.0 });
        let policy = QuestionPolicy::new(TaskClass::Planning, false, UsageLimits {
            session_spend_usd: Some(1.0), ..Default::default()
        }).with_pricing(true, rates);
        let execute = |id, policy| {
            let host = DecisionEvidence::new(&Market, &context, &report, false);
            run_decision(&Strategist(id), &host, context.prompt(&[], &[]).unwrap(), context.clone(),
                &AtomicBool::new(false), Instant::now() + Duration::from_secs(1),
                policy, &session, &mut QuestionUsage::default(), Some(&host))
        };
        let Ok(Decision::Conditional { candidate, .. }) = execute("expanded_trade/0", policy) else {
            panic!("the real executive loop should accept a supported conditional strategy")
        };
        assert!(candidate.action.contains("Depot"));
        assert!(matches!(execute("invented/0", policy), Err(PlanningIssue::Rejected(Rejection::UnknownCandidate))));
        assert!(unsupported_candidate(&context).detail().contains("Refresh research"));
        let mut fallback = context.clone();
        fallback.offers.push(candidate.clone());
        fallback.mission_ids.push(candidate.id.clone());
        let message = unsupported_candidate(&fallback);
        assert!(message.detail().contains(&candidate.destination));
        assert!(!message.detail().contains("invented/0"));
        let mut blocked = policy;
        blocked.limits.session_spend_usd = Some(0.0);
        assert!(matches!(execute("expanded_trade/0", blocked), Err(PlanningIssue::Blocked(_))));
        assert_eq!(session.snapshot().tokens, [1680, 480, 256, 64]);
        assert_eq!(session.counts(), (4, 2));
        let mut searches = SearchEvidence::default();
        searches.set_income_report(context.clone(), report);
        assert_eq!(searches.trades(&context).len(), 1, "native results remain usable after budget refusal");
    }

    #[test]
    fn income_recommendation_investigates_scoped_outlets_after_native_research() {
        use std::cell::Cell;
        use nexus_ai::ToolCall;
        use serde_json::json;

        struct LocalEvidence(Cell<usize>);
        impl ToolHost for LocalEvidence {
            fn tools(&self) -> Vec<ToolSpec> { Vec::new() }
            fn call(&self, tool: &str, args: &Value) -> Result<Value, String> {
                self.0.set(self.0.get() + 1);
                match tool {
                    "fleet" => Ok(json!({"ships":[{"type":"Asp Explorer","max_jump_range_ly":43}],"commander":"Omit Commander Identity"})),
                    "nearest_service" => {
                        assert_eq!((args["service"].as_str(), args["max_distance_ly"].as_u64()), (Some("universal_cartographics"), Some(20)));
                        Ok(json!({"stations":[{"station":"Verified Catalog Port","system":"Nearby"}]}))
                    }
                    _ => panic!("unexpected lookup"),
                }
            }
        }
        struct ModelChoice<'a>(&'a str);
        impl Backend for ModelChoice<'_> {
            fn complete(&self, _: &str, tools: &[ToolSpec], turns: &[Turn]) -> Result<Reply, AiError> {
                let new_evidence = turns.iter().filter_map(|turn| match turn {
                    Turn::ToolResult { content, .. } => Some(content.as_str()), _ => None,
                }).collect::<Vec<_>>();
                let (text, calls) = if !new_evidence.is_empty() {
                    assert!(tools.is_empty(), "the second request must synthesize both results");
                    assert!(new_evidence[0].contains("Verified Catalog Port"));
                    assert!(new_evidence[1].contains("Asp Explorer"));
                    assert!(!new_evidence[1].contains("Omit Commander Identity"));
                    (json!({"outcome":"actionable","candidate":self.0}).to_string(), Vec::new())
                } else {
                    assert_eq!(tools[0].name, "investigate_income");
                    let rendered = format!("{turns:?}");
                    assert!(rendered.contains(self.0));
                    (String::new(), vec![ToolCall {
                        id:"check".into(), name:"investigate_income".into(),
                        args:json!({"check":"cartographics"}),
                    }, ToolCall {
                        id:"fleet".into(), name:"investigate_income".into(), args:json!({"check":"fleet"}),
                    }])
                };
                Ok(Reply { text, calls, raw: Value::Null, usage: Usage::default(), truncated: false })
            }
        }

        let (model, mut memory) = mapping_fixture();
        let known = fixture_input(&memory, 1, &model, true).generate(1).unwrap()
            .mission.unwrap().decision_context.unwrap().offers;
        memory.objectives[0].draft = crate::objectives::goal::interpret("Maximize income within 20 ly. Only exploration.").unwrap();
        let evidence = AssessmentEvidence::capture(&model, true);
        let AssessmentResult::Assessed(assessment) = crate::objectives::assessment::assess(
            Some((&memory, 1)), crate::objectives::assessment::Selection::Active, evidence,
        ) else { panic!("active fixture") };
        let mut context = DecisionContext::income(&assessment, evidence).unwrap();
        context.offers = known;
        let mut option = context.offers[0].clone();
        option.id = "mapped-native-alternative".into();
        context.offers.truncate(1);
        context.offers.push(option);
        context.mission_ids = context.offers.iter().map(|offer| offer.id.clone()).collect();
        let report = Report::trade_fixture(&json!({
            "commodity":"Gold","tonnes":1,"hop_ly":1,
            "buy_at":{"station":"A","price":100,"distance_ly":0,"stock":2,"age_hours":1},
            "sell_at":{"station":"B","price":200,"demand":2,"age_hours":1}
        }));
        let local = LocalEvidence(Cell::new(0));
        let host = DecisionEvidence::new(&local, &context, &report, false);
        assert!(host.call("investigate_income", &json!({"check":"vista"})).is_err());
        let mut executive = Executive::default();
        assert!(!executive.should_rank(&context, false, true));
        assert!(executive.should_rank(&context, true, true));
        let session = SessionUsage::default();
        let mut usage = QuestionUsage::default();
        let mut policy = QuestionPolicy::new(TaskClass::Planning, false, UsageLimits::default());
        policy.requests = 2;
        policy.tools = 2;
        let ranked = run_decision(
            &ModelChoice(&context.offers[1].id), &host, context.prompt(&[], &[]).unwrap(), context.clone(),
            &AtomicBool::new(false), Instant::now() + Duration::from_secs(1),
            policy, &session, &mut usage, Some(&host),
        ).unwrap();
        let Decision::Actionable(ranked) = ranked else { panic!("expected validated mission") };
        assert_eq!(ranked.primary, 1);
        assert_eq!(local.0.get(), 2);
        assert_eq!(session.counts(), (2, 2));
        executive.ranked = Some((context.clone(), 1));
        assert!(!executive.should_rank(&context, true, true));

        let now = Instant::now();
        let blocked = PlanningSettings { allowed: true, limits: policy.limits, rates: None };
        executive.observe_settings(blocked, true, now);
        executive.issue = Some(AiError::MissingRates.into());
        assert_eq!(executive.activity(), "AI planning blocked");
        assert!(executive.planning_message().unwrap().1.contains("input and output rates"));
        assert!(!executive.should_rank(&context, true, true));
        executive.observe_settings(PlanningSettings {
            allowed: true,
            limits: policy.limits,
            rates: Some(TokenRates { cached_usd_per_million: None, input_usd_per_million: 0.75, output_usd_per_million: 4.50 }),
        }, true, now);
        assert!(executive.planning_message().is_none());
        assert!(executive.should_rank(&context, true, true));
        assert_eq!(session.counts(), (2, 2));
    }

    #[test]
    fn income_cache_renews_unchanged_scope_once_after_expiry() {
        let (model, mut memory) = mapping_fixture();
        memory.objectives[0].draft = crate::objectives::goal::interpret("Maximize income.").unwrap();
        let evidence = AssessmentEvidence::capture(&model, true);
        let AssessmentResult::Assessed(assessment) = crate::objectives::assessment::assess(
            Some((&memory, 1)), crate::objectives::assessment::Selection::Active, evidence,
        ) else { panic!("active fixture") };
        let context = DecisionContext::income(&assessment, evidence).unwrap();
        let now = Instant::now();
        let expiry = now + crate::pages::exobio::evidence::INCOME_TTL;
        let mut schedule = Schedule::default();
        schedule.observe(Some(context.clone()), now);
        schedule.started(now);
        assert_eq!(schedule.wait_for_income(now, Some(expiry)), Some(Duration::from_secs(900)));
        assert_eq!(schedule.wait_for_income(expiry, Some(expiry)), Some(Duration::ZERO));
        schedule.started(expiry);
        assert!(!schedule.observe(Some(context), expiry));
        assert_eq!(schedule.wait_for_income(expiry, Some(expiry)), Some(Duration::from_secs(120)));
    }

    #[test]
    fn core11_mock_provider_validates_references_and_shares_cost_limits() {
        let (model, memory) = mapping_fixture();
        let context = fixture_input(&memory, 1, &model, true)
            .generate(1)
            .unwrap()
            .mission
            .unwrap()
            .decision_context
            .unwrap();
        let id = &context.offers[0].id;
        let reply =
            serde_json::json!({"outcome":"actionable","candidate":id}).to_string();
        let session = SessionUsage::default();
        let policy = QuestionPolicy::new(
            TaskClass::Planning,
            false,
            UsageLimits {
                session_requests: 3,
                ..Default::default()
            },
        );
        let stop = AtomicBool::new(false);
        let mut usage = QuestionUsage::default();
        let mut run = |response, limits| {
            run_decision(
                &Script(response),
                &NoTools,
                context.prompt(&[], &[]).unwrap(),
                context.clone(),
                &stop,
                Instant::now() + Duration::from_secs(1),
                limits,
                &session,
                &mut usage,
                None,
            ).ok().and_then(|decision| match decision {
                Decision::Actionable(ranking) => Some(ranking),
                _ => None,
            })
        };
        let advice = run(Some(reply.clone()), policy).unwrap();
        assert_eq!(advice.primary, 0);
        for invalid in [
            serde_json::json!({"outcome":"actionable","candidate":"fabricated station"}),
            serde_json::json!({"outcome":"actionable","candidate":id,"reward":100}),
            serde_json::json!({"outcome":"actionable","candidate":id,"alternatives":[id]}),
            serde_json::json!({"outcome":"actionable","candidate":id,"after":"unoffered"}),
        ] {
            assert!(Decision::validate(context.clone(), &invalid.to_string(), 1, &[]).is_err());
        }
        assert!(Decision::validate(context.clone(), &reply, 0, &[]).is_err());
        assert!(run(None, policy).is_none());
        stop.store(true, Ordering::Release);
        assert!(run(Some(reply.clone()), policy).is_none());
        assert_eq!(session.counts(), (2, 0));
        stop.store(false, Ordering::Release);
        assert!(run(Some("{}".into()), policy).is_none());
        assert!(run(Some(reply), policy).is_none());
        assert_eq!(session.counts(), (3, 0));
        assert_eq!(usage.rounds.len(), 3);
    }

    #[test]
    fn ongoing_income_agent_reads_scoped_tools_from_an_empty_cache_and_falls_back() {
        use std::cell::{Cell, RefCell};
        use nexus_ai::ToolCall;

        struct LocalData(RefCell<Vec<String>>);
        impl ToolHost for LocalData {
            fn tools(&self) -> Vec<ToolSpec> { Vec::new() }
            fn call(&self, name: &str, args: &Value) -> Result<Value, String> {
                self.0.borrow_mut().push(name.into());
                match name {
                    "trade_routes" => {
                        assert_eq!(args["radius_ly"], 20);
                        Ok(serde_json::json!({
                            "free_cargo_t": 24,
                            "capital_cr": 10_000,
                            "routes": [{"commodity":"Gold","tonnes":10,"hop_ly":4.5,
                                "buy_at":{"station":"Hill Port","distance_ly":0.0,"price":100,"stock":10,"age_hours":2.0},
                                "sell_at":{"station":"Dell Port","distance_ly":4.5,"price":250,"demand":10,"age_hours":3.0}}]
                        }))
                    }
                    "exobiology_here" => Ok(serde_json::json!({"bio_bodies":[{"body":"A 1"}]})),
                    other => panic!("unexpected tool {other}"),
                }
            }
        }
        struct Investigate(Cell<u8>);
        impl Backend for Investigate {
            fn complete(&self, _: &str, tools: &[ToolSpec], turns: &[Turn]) -> Result<Reply, AiError> {
                assert_eq!(tools.iter().map(|tool| tool.name).collect::<Vec<_>>(), ["investigate_income"]);
                let round = self.0.get();
                self.0.set(round + 1);
                if round != 0 {
                    assert!(turns.iter().any(|turn| matches!(turn, Turn::ToolResult { content, .. } if content.contains("1500 Cr margin"))));
                    return Err(AiError::NoModel);
                }
                Ok(Reply {
                    text: String::new(),
                    calls: vec![ToolCall {
                        id: "trade".into(), name: "investigate_income".into(),
                        args: serde_json::json!({"check": "comparison"}),
                    }],
                    raw: Value::Null,
                    usage: Usage::default(),
                    truncated: false,
                })
            }
        }

        let (model, mut memory) = mapping_fixture();
        memory.objectives[0].draft = crate::objectives::goal::interpret(
            "Maximize income within 20 ly without mining or combat.",
        ).unwrap();
        let evidence = AssessmentEvidence::capture(&model, true);
        let AssessmentResult::Assessed(assessment) = crate::objectives::assessment::assess(
            Some((&memory, 1)), crate::objectives::assessment::Selection::Active, evidence,
        ) else { panic!("active objective should be assessable") };
        let context = DecisionContext::income(&assessment, evidence).unwrap();
        assert!(context.offers.is_empty());
        let local = LocalData(RefCell::default());
        let report = Research::new(&local, &context, true).unwrap().finish();
        let host = DecisionEvidence::new(&local, &context, &report, false);
        let session = SessionUsage::default();
        let mut usage = QuestionUsage::default();
        let decision = run_decision(
            &Investigate(Cell::new(0)), &host, context.prompt(&[], &[]).unwrap(), context.clone(),
            &AtomicBool::new(false), Instant::now() + Duration::from_secs(1),
            QuestionPolicy::new(TaskClass::Planning, false, UsageLimits::default()),
            &session, &mut usage, Some(&host),
        );
        assert!(matches!(decision, Err(PlanningIssue::ProviderBlocked(..))));
        let output = report.summary();
        assert!(output.contains("1,500 Cr commodity margin"));
        assert!(output.contains("Exobiology · 1 current-system bodies"));
        assert!(output.contains("Mining · Skipped"));
        assert_eq!(session.counts(), (2, 1));
        assert_eq!(&*local.0.borrow(), &["trade_routes", "exobiology_here"]);
    }

    #[test]
    fn decision_contract_bounds_preparation_and_has_explicit_evidence_gaps() {
        use crate::objectives::executive::Gap;
        use crate::objectives::opportunities::{Activity, Opportunity};
        let (model, memory) = mapping_fixture();
        let context = fixture_input(&memory, 1, &model, true)
            .generate(1).unwrap().mission.unwrap().decision_context.unwrap();
        let candidate = |id: &str, activity| Opportunity {
            id: id.into(), activity, destination: "Fixture".into(), action: "Verify in game".into(),
            evidence: String::new(), outcome: String::new(), requires: String::new(),
        };
        let additional = [candidate("mining/0", Activity::Mining), candidate("refit_mining/1", Activity::Prepare)];
        let validate = |text| Decision::validate(context.clone(), text, context.offers.len(), &additional);
        assert_eq!(validate(r#"{"outcome":"insufficient","gap":"returns"}"#), Ok(Decision::Insufficient(Gap::Returns)));
        assert!(matches!(validate(r#"{"outcome":"conditional","candidate":"mining/0","preparation":"refit_mining/1"}"#),
            Ok(Decision::Conditional { preparation: Some(_), .. })));
        assert_eq!(validate(r#"{"outcome":"conditional","candidate":"mining/0","preparation":"mining/0"}"#),
            Err(Rejection::InvalidPreparation));
        assert_eq!(validate(r#"{"outcome":"actionable","candidate":"mining/0"}"#), Err(Rejection::UnknownCandidate));
    }

    #[test]
    fn core11_events_coalesce_and_stale_results_cannot_replace_local_advice() {
        let (model, mut memory) = mapping_fixture();
        let get = |m: &crate::objectives::Memory, revision| {
            fixture_input(m, revision, &model, true)
                .generate(1)
                .unwrap()
                .mission
                .unwrap()
                .decision_context
                .unwrap()
        };
        let initial = get(&memory, 1);
        let now = Instant::now();
        let mut schedule = Schedule::default();
        assert!(schedule.observe(Some(initial.clone()), now));
        assert!(!schedule.observe(Some(initial.clone()), now + Duration::from_secs(1)));
        assert_eq!(schedule.wait(now), Some(Duration::from_secs(3)));
        schedule.started(now + Duration::from_secs(3));
        assert_eq!(schedule.wait(now + Duration::from_secs(300)), None);
        let refreshed = get(&memory, 2);
        assert!(initial.same_strategy(&refreshed));
        schedule.observe(Some(refreshed), now + Duration::from_secs(4));
        assert_eq!(schedule.wait(now + Duration::from_secs(301)), None);
        let mut searches = SearchEvidence::default();
        searches.set_decision(Some((initial.clone(), Decision::Actionable(crate::objectives::executive::Ranking {
            context: initial,
            primary: 0,
            basis: Default::default(),
            after: None,
            alternatives: vec![],
        }))));
        let current = fixture_input(&memory, 1, &model, true)
            .with_searches(&searches)
            .generate(1)
            .unwrap()
            .mission
            .unwrap();
        assert!(!current.ai_source_local());
        let mut other_source = model.clone();
        other_source.set_source_generation(model.source_generation().wrapping_add(1));
        let scoped = fixture_input(&memory, 1, &other_source, true)
            .with_searches(&searches)
            .generate(1)
            .unwrap()
            .mission
            .unwrap();
        assert!(scoped.ai_source_local());
        memory.objectives[0].draft.title = "Revised expedition".into();
        let changed = fixture_input(&memory, 2, &model, true)
            .with_searches(&searches)
            .generate(1)
            .unwrap()
            .mission
            .unwrap();
        assert!(changed.ai_source_local());
        schedule.observe(changed.decision_context, now + Duration::from_secs(5));
        assert_eq!(
            schedule.wait(now + Duration::from_secs(5)),
            Some(Duration::from_secs(118))
        );
        schedule.observe(None, now + Duration::from_secs(6));
        assert_eq!(schedule.wait(now + Duration::from_secs(500)), None);
    }
}
