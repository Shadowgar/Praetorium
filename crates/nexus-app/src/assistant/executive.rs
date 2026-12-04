use super::*;
use crate::jobs::Job;
use crate::objectives::assessment::{AssessmentEvidence, AssessmentResult};
use crate::objectives::executive::{Advice, DecisionContext, INSTRUCTIONS, Schedule};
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
}

struct Flight {
    stop: Arc<AtomicBool>,
    result: Job<(Option<Advice>, QuestionUsage)>,
}

#[derive(Default)]
pub(crate) struct Executive {
    input: Option<InputRevision>,
    schedule: Schedule,
    flight: Option<Flight>,
    pub last_usage: Option<QuestionUsage>,
    overlay: Option<(String, String)>,
}

impl Executive {
    pub(crate) fn overlay_for(&self, model: &Model, live: bool) -> Option<&(String, String)> {
        let key = self.input.as_ref()?;
        let evidence = AssessmentEvidence::capture(model, live);
        (key.events == model.events_applied
            && key.aboard == evidence.aboard_mapping_ship()
            && Scope::capture(model, evidence).as_ref() == Some(&key.scope))
        .then_some(self.overlay.as_ref())
        .flatten()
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
    packet: String,
    context: DecisionContext,
    stop: &AtomicBool,
    deadline: Instant,
    policy: QuestionPolicy,
    session: &SessionUsage,
    usage: &mut QuestionUsage,
) -> Option<Advice> {
    let offered = serde_json::from_str::<Value>(&packet)
        .ok()?
        .get("choices")?
        .as_array()?
        .len();
    let reply = nexus_ai::ask_with_budget(
        backend,
        INSTRUCTIONS,
        &NoTools,
        &mut Vec::new(),
        packet,
        stop,
        deadline,
        policy,
        session,
        |step| usage.record(&step),
    )
    .ok()?;
    if reply.truncated {
        return None;
    }
    Advice::validate(context, &reply.text, offered)
}

impl AssistantService {
    pub(crate) fn update_executive(
        &mut self,
        ctx: &egui::Context,
        rt: &tokio::runtime::Handle,
        ai: &AiSettings,
        objectives: &ObjectiveService,
        model: &Model,
        shared: &Arc<parking_lot::RwLock<Model>>,
        live: bool,
        searches: &mut SearchEvidence,
    ) {
        let now = Instant::now();
        let evidence = AssessmentEvidence::capture(model, live);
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
            })
        });
        let enabled = key.is_some()
            && objectives.issue().is_none()
            && !crate::launch::isolated()
            && objectives
                .ask_scope(model)
                .is_some_and(|(fid, source)| ai.proactive_enabled(fid, source))
            && !(ai.provider == ProviderKind::OpenAi && ai.openai_text_only);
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
                    PlanInput::mission_for(&assessment, evidence.with_searches(Some(searches)))?
                        .decision_context
                });
            if self.executive.schedule.observe(context, now) {
                searches.advice = None;
                if let Some(f) = &self.executive.flight {
                    f.stop.store(true, Ordering::Release);
                }
            }
        }
        if !enabled {
            searches.advice = None;
            if let Some(f) = &self.executive.flight {
                f.stop.store(true, Ordering::Release);
            }
        }
        let storage_ready = objectives.local_memory(model).is_some();
        if (!enabled || storage_ready)
            && let Some(flight) = &mut self.executive.flight
            && let Some(result) = flight.result.poll_outcome()
        {
            if let Ok((advice, usage)) = result {
                if enabled && !flight.stop.load(Ordering::Acquire) {
                    searches.advice =
                        advice.filter(|a| Some(&a.context) == self.executive.schedule.current());
                }
                if !flight.stop.load(Ordering::Acquire) {
                    self.executive.last_usage = Some(usage);
                }
            }
            self.executive.flight = None;
        }
        let current = self.executive.schedule.current();
        self.executive.overlay =
            current.and_then(|context| context.overlay(searches.advice.as_ref()));
        if !enabled
            || !storage_ready
            || self.busy()
            || self.draining()
            || self.executive.flight.is_some()
        {
            return;
        }
        let Some(wait) = self.executive.schedule.wait(now) else {
            return;
        };
        if !wait.is_zero() {
            ctx.request_repaint_after(wait);
            return;
        }
        let Some((context, (memory, _))) = current.cloned().zip(snapshot) else {
            return;
        };
        self.executive.schedule.started(now);
        let cfg = ai.provider();
        if !cfg.is_ready()
            || !cfg.tools_enabled()
            || !model_service_allowed(crate::launch::isolated(), &cfg)
        {
            return;
        }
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
            .and_then(|id| memory.mission_lines(id))
            .unwrap_or_default()
            .into_iter()
            .take(3)
            .map(|line| line.chars().take(180).collect::<String>())
            .collect();
        let Some(packet) = context.prompt(&notes, &history) else {
            return;
        };
        let mut policy = QuestionPolicy::new(TaskClass::Planning, false, ai.usage_limits);
        policy.requests = policy.requests.min(1);
        policy.tools = 0;
        let model_budget = cfg.model_budget(policy);
        let stop = Arc::new(AtomicBool::new(false));
        let cancel = stop.clone();
        let owner = CommanderScope::capture(model);
        let shared = shared.clone();
        let (http, session, rt) = (self.http.clone(), self.session_usage.clone(), rt.clone());
        let rates = ai.token_rates;
        let result = Job::spawn(ctx, move || {
            let deadline = now + QUESTION_TIMEOUT;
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
            let still_owned = owner.matches(&shared.read());
            let advice = still_owned
                .then(|| {
                    run_decision(
                        &remote, packet, context, &cancel, deadline, policy, &session, &mut usage,
                    )
                })
                .flatten();
            usage.elapsed = now.elapsed();
            (advice, usage)
        });
        self.executive.flight = Some(Flight { stop, result });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::objectives::plan::{fixture_input, mapping_fixture};
    use nexus_ai::budget::UsageLimits;

    struct Script(Option<String>);
    impl Backend for Script {
        fn complete(&self, _: &str, tools: &[ToolSpec], _: &[Turn]) -> Result<Reply, AiError> {
            assert!(tools.is_empty());
            Ok(Reply {
                text: self.0.clone().ok_or(AiError::NoModel)?,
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
            serde_json::json!({"primary":{"id":id,"evidence":0},"alternatives":[]}).to_string();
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
                context.prompt(&[], &[]).unwrap(),
                context.clone(),
                &stop,
                Instant::now() + Duration::from_secs(1),
                limits,
                &session,
                &mut usage,
            )
        };
        let advice = run(Some(reply.clone()), policy).unwrap();
        assert_eq!(advice.primary, 0);
        for invalid in [
            serde_json::json!({"primary":{"id":"fabricated station","evidence":0},"alternatives":[]}),
            serde_json::json!({"primary":{"id":id,"evidence":0},"alternatives":[],"reward":100}),
            serde_json::json!({"primary":{"id":id,"evidence":0},"alternatives":[{"id":id,"evidence":0}]}),
            serde_json::json!({"primary":{"id":id,"evidence":1},"alternatives":[]}),
        ] {
            assert!(Advice::validate(context.clone(), &invalid.to_string(), 1).is_none());
        }
        assert!(Advice::validate(context.clone(), &reply, 0).is_none());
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
        searches.advice = Some(Advice {
            context: initial,
            primary: 0,
            basis: Default::default(),
            after: None,
            alternatives: vec![],
        });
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
