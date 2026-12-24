//! The question → tools → answer loop.

use crate::chat::{Reply, ToolSpec, Turn, Usage};
use crate::budget::{QuestionPolicy, SessionUsage, TaskClass, UsageLimits};
use crate::provider::{AiError, ProviderConfig, ProviderHttp, ProviderKind, RequestBudget};
use crate::{anthropic, openai, responses};
use serde_json::Value;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;
use tokio::runtime::Handle;

/// Per-question limits, shared across providers.
pub const MAX_ROUNDS: usize = 5;
pub const MAX_TOOL_CALLS: usize = 8;
pub const MAX_OUTPUT_TOKENS: u32 = 2048;
pub const MAX_QUESTION_BYTES: usize = 4096;
pub const MAX_RESULT_CHARS: usize = 12_000; // UTF-8 bytes, including the truncation note.
const MAX_ANSWER_BYTES: usize = 16 * 1024;
const MAX_ARGUMENT_BYTES: usize = 4096;
const MAX_HISTORY_BYTES: usize = 32 * 1024;
const MAX_HISTORY_QUESTIONS: usize = 6;

pub fn check_active(stop: &AtomicBool, deadline: Instant) -> Result<(), AiError> {
    if stop.load(Ordering::Acquire) {
        Err(AiError::Stopped)
    } else if Instant::now() >= deadline {
        Err(AiError::Deadline)
    } else {
        Ok(())
    }
}

/// Something that answers a conversation (a model service, or a script in tests).
pub trait Backend {
    fn complete(&self, system: &str, tools: &[ToolSpec], turns: &[Turn]) -> Result<Reply, AiError>;

    /// Report counters even if a received provider response cannot be used as an answer.
    fn complete_reported(&self, system: &str, tools: &[ToolSpec], turns: &[Turn], report: &mut dyn FnMut(Usage)) -> Result<Reply, AiError> {
        let reply = self.complete(system, tools, turns)?;
        report(reply.usage);
        Ok(reply)
    }

    fn take_reported_model(&self) -> ReportedModel { ReportedModel::Unavailable }
    fn pricing_matches(&self, _: &str) -> bool { false }
}

#[derive(Default)]
pub enum ReportedModel {
    #[default]
    Unavailable,
    Invalid,
    Identified(String),
}

/// Runs the tools the model asks for (the app's data: markets, journal, routes, …).
pub trait ToolHost {
    fn tools(&self) -> Vec<ToolSpec>;
    fn call(&self, name: &str, args: &Value) -> Result<Value, String>;
}

/// A model service reached over HTTP.
pub struct Remote<'a> {
    pub http: &'a ProviderHttp,
    pub rt: &'a Handle,
    pub cfg: &'a ProviderConfig,
    pub model: String,
    /// Setting it drops the request in flight (pass the flag given to [`ask`]).
    pub stop: Option<&'a AtomicBool>,
    pub budget: &'a RequestBudget,
}

impl Backend for Remote<'_> {
    fn complete(&self, system: &str, tools: &[ToolSpec], turns: &[Turn]) -> Result<Reply, AiError> {
        self.complete_reported(system, tools, turns, &mut |_| {})
    }

    fn complete_reported(&self, system: &str, tools: &[ToolSpec], turns: &[Turn], report: &mut dyn FnMut(Usage)) -> Result<Reply, AiError> {
        match self.cfg.kind {
            ProviderKind::OpenAi => responses::complete(self, system, tools, turns, report),
            ProviderKind::Claude => anthropic::complete(self, system, tools, turns, report),
            _ => openai::complete(self, system, tools, turns, report),
        }
    }

    fn take_reported_model(&self) -> ReportedModel {
        self.budget.take_reported_model()
    }

    fn pricing_matches(&self, reported: &str) -> bool {
        self.cfg.pricing_matches(&self.model, reported)
    }
}

/// What the agent is doing (for a status line).
#[derive(Debug, Clone, PartialEq)]
pub enum Step {
    Thinking { tools_offered: usize },
    Tool(String),
    Usage(Usage),
    ReportedModel(String),
    PriceUnverified,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Answer {
    pub text: String,
    /// Tools used, in order, without repeats.
    pub tools_used: Vec<String>,
    pub usage: Usage,
    pub truncated: bool,
}

/// Stage a question privately, committing only when its final answer succeeds.
pub fn ask(
    backend: &dyn Backend, system: &str, host: &dyn ToolHost, conv: &mut Vec<Turn>,
    question: String, stop: &AtomicBool, deadline: Instant, step: impl FnMut(Step),
) -> Result<Answer, AiError> {
    let policy = QuestionPolicy::new(TaskClass::Planning, true, UsageLimits::default());
    ask_with_budget(backend, system, host, conv, question, stop, deadline, policy, &SessionUsage::default(), step)
}

pub fn ask_with_budget(
    backend: &dyn Backend, system: &str, host: &dyn ToolHost, conv: &mut Vec<Turn>,
    question: String, stop: &AtomicBool, deadline: Instant, policy: QuestionPolicy,
    session: &SessionUsage, mut step: impl FnMut(Step),
) -> Result<Answer, AiError> {
    check_active(stop, deadline)?;
    if question.len() > MAX_QUESTION_BYTES {
        return Err(AiError::Limit("question size"));
    }
    if policy.requests == 0 {
        return Err(AiError::Limit("question model requests"));
    }
    let tools = host.tools();
    let mut draft = conv.clone();
    trim_history(&mut draft, policy.history_questions);
    let mut start = draft.len();
    draft.push(Turn::User(question));
    let mut usage = Usage::default();
    let mut used = Vec::new();
    let mut attempted = Vec::<(String, Value)>::new();
    let mut total_calls = 0;
    let synthesis = format!("{system}\n\nFinal request. No tools are available. Answer now in the required format using only available evidence. Qualify conclusions, identify missing information and say what would resolve it. Do not invent facts or request another tool.");
    let catalog_size = system.len() + tools.iter().map(|tool| {
        tool.name.len() + tool.description.len() + tool.parameters.to_string().len()
    }).sum::<usize>();
    let mut repeated = false;
    for round in 0..policy.requests {
        check_active(stop, deadline)?;
        let (requests, executed) = session.counts();
        let finish = repeated || round + 1 == policy.requests
            || requests.saturating_add(1) >= policy.limits.session_requests
            || total_calls >= policy.tools || executed >= policy.limits.session_tools;
        // A concurrent worker can claim a session slot before our reservation.
        // Bound both possible payloads and check the remaining slots again afterwards.
        let fixed_size = if tools.is_empty() { catalog_size } else if finish {
            synthesis.len()
        } else { catalog_size.max(synthesis.len()) };
        while fixed_size.saturating_add(context_bytes(&draft)) > policy.context_bytes {
            if start == 0 {
                return Err(AiError::Limit("conversation context"));
            }
            start -= drop_oldest(&mut draft);
        }
        let mut attempt = session.request(policy, fixed_size.saturating_add(context_bytes(&draft)))?;
        let (requests, executed) = session.counts();
        let answer_only = !tools.is_empty() && (finish || requests >= policy.limits.session_requests
            || executed >= policy.limits.session_tools);
        let (instructions, offered) = if answer_only {
            (synthesis.as_str(), &[][..])
        } else { (system, tools.as_slice()) };
        let mut observed = Usage::default();
        step(Step::Thinking { tools_offered: offered.len() });
        let reply = backend.complete_reported(instructions, offered, &draft, &mut |reported| {
            if round == 0 { usage = reported; } else { usage += reported; }
            observed = reported;
            step(Step::Usage(reported));
        });
        let reported_model = backend.take_reported_model();
        let price_matches = match &reported_model {
            ReportedModel::Identified(model) => Some(backend.pricing_matches(model)),
            ReportedModel::Invalid => Some(false),
            ReportedModel::Unavailable => None,
        };
        let unexpected_call = offered.is_empty() && reply.as_ref().is_ok_and(|r| !r.calls.is_empty());
        attempt.finish(observed, price_matches, unexpected_call || reply.is_err() || stop.load(Ordering::Acquire));
        if policy.is_hosted() && price_matches != Some(true) {
            step(Step::PriceUnverified);
        }
        if let ReportedModel::Identified(model) = reported_model {
            step(Step::ReportedModel(model));
        }
        let reply = reply?;
        check_active(stop, deadline)?;
        if unexpected_call {
            if answer_only {
                return Err(AiError::Parse("the provider requested a tool during the final answer-only request".into()));
            }
            return Err(AiError::Parse("the model requested a tool when none were available".into()));
        }
        total_calls += reply.calls.len();
        if total_calls > policy.tools {
            return Err(AiError::Limit("tool calls"));
        }
        if reply.text.len() > MAX_ANSWER_BYTES {
            return Err(AiError::Limit("answer size"));
        }
        if reply.truncated && !reply.calls.is_empty() {
            return Err(AiError::Incomplete);
        }
        let calls = reply.calls.clone();
        draft.push(Turn::Assistant { text: reply.text.clone(), calls: calls.clone(), raw: reply.raw });
        if calls.is_empty() {
            let mut text = reply.text.trim().to_string();
            if text.is_empty() {
                return Err(AiError::Parse("no answer text".into()));
            }
            if reply.truncated {
                text.push_str("\n\n(The answer was cut short.)");
            }
            bound_replay(&mut draft);
            *conv = draft;
            return Ok(Answer { text, tools_used: used, usage, truncated: reply.truncated });
        }
        session.check_request(policy.limits)?;
        for (i, call) in calls.iter().enumerate() {
            if call.id.len() > 256 || call.id.is_empty() || calls[..i].iter().any(|prior| prior.id == call.id) {
                return Err(AiError::Parse("invalid or duplicate tool call ID".into()));
            }
        }
        // A repeated batch cannot add evidence. Use the next request to answer.
        repeated = calls.iter().all(|c| attempted.iter().any(|(name, args)| *name == c.name && *args == c.args));
        for c in calls {
            check_active(stop, deadline)?;
            let permitted = tools.iter().any(|tool| tool.name == c.name);
            let result = if !permitted {
                Err("This tool is unavailable.".into())
            } else if !c.args.is_object() || c.args.to_string().len() > MAX_ARGUMENT_BYTES {
                Err("Tool arguments must be a small JSON object.".into())
            } else if attempted.iter().any(|(name, args)| *name == c.name && *args == c.args) {
                Err("An identical tool call already ran for this question. Use its previous result.".into())
            } else {
                session.tool(policy.limits)?;
                attempted.push((c.name.clone(), c.args.clone()));
                step(Step::Tool(c.name.clone()));
                if !used.contains(&c.name) {
                    used.push(c.name.clone());
                }
                host.call(&c.name, &c.args).map(|value| value.to_string())
            };
            check_active(stop, deadline)?;
            let (content, is_error) = match result {
                Ok(value) if value.len() <= MAX_RESULT_CHARS => (value, false),
                Ok(_) => ("Tool result exceeded the response size limit. Narrow the query.".into(), true),
                Err(error) if error.len() <= MAX_RESULT_CHARS => (error, true),
                Err(_) => ("Tool error exceeded the response size limit.".into(), true),
            };
            draft.push(Turn::ToolResult { call_id: c.id, name: c.name, content, is_error });
        }
    }
    Err(AiError::Limit("question model requests"))
}

/// Apply the existing replay limits after combining complete exchanges.
pub fn bound_replay(conv: &mut Vec<Turn>) {
    trim_history(conv, MAX_HISTORY_QUESTIONS);
    while !conv.is_empty() && context_bytes(conv) > MAX_HISTORY_BYTES {
        drop_oldest(conv);
    }
}

fn context_bytes(turns: &[Turn]) -> usize {
    turns.iter().map(|turn| match turn {
        Turn::User(text) => text.len(),
        Turn::Assistant { text, calls, raw } => text.len() + raw.to_string().len()
            + calls.iter().map(|call| call.id.len() + call.name.len() + call.args.to_string().len()).sum::<usize>(),
        Turn::ToolResult { call_id, name, content, .. } => call_id.len() + name.len() + content.len(),
    }).sum()
}

fn drop_oldest(conv: &mut Vec<Turn>) -> usize {
    let end = conv.iter().enumerate().skip(1)
        .find_map(|(i, t)| matches!(t, Turn::User(_)).then_some(i)).unwrap_or(conv.len());
    conv.drain(..end);
    end
}

/// Keep whole exchanges so tool outputs are never separated from their calls.
pub fn trim_history(conv: &mut Vec<Turn>, questions: usize) {
    let cut = conv.iter().enumerate().rev().filter(|(_, t)| matches!(t, Turn::User(_)))
        .nth(questions).map(|(i, _)| i);
    if let Some(cut) = cut {
        let next = conv.iter().enumerate().skip(cut + 1).find_map(|(i, t)| matches!(t, Turn::User(_)).then_some(i)).unwrap_or(conv.len());
        conv.drain(..next);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chat::ToolCall;
    use serde_json::json;
    use std::cell::RefCell;

    fn deadline() -> Instant {
        Instant::now() + std::time::Duration::from_secs(5)
    }

    /// Replies from a script, recording what it was sent.
    struct Script {
        replies: RefCell<Vec<Result<Reply, AiError>>>,
        seen: RefCell<Vec<usize>>,
    }

    impl Backend for Script {
        fn complete(&self, _system: &str, _tools: &[ToolSpec], turns: &[Turn]) -> Result<Reply, AiError> {
            self.seen.borrow_mut().push(turns.len());
            self.replies.borrow_mut().remove(0)
        }
    }

    fn reply(text: &str, calls: Vec<ToolCall>) -> Result<Reply, AiError> {
        Ok(Reply { text: text.into(), calls, raw: json!({ "role": "assistant" }), usage: Usage { input_tokens: Some(100), output_tokens: Some(10), cached_tokens: Some(0), reasoning_tokens: Some(3) }, truncated: false })
    }

    struct Host;
    impl ToolHost for Host {
        fn tools(&self) -> Vec<ToolSpec> {
            vec![ToolSpec { name: "commander", description: "", parameters: json!({}) }]
        }
        fn call(&self, name: &str, args: &Value) -> Result<Value, String> {
            match name {
                "commander" => Ok(json!({ "system": "Sol", "asked": args })),
                other => Err(format!("unknown tool {other}")),
            }
        }
    }

    #[test]
    fn calls_tools_then_answers() {
        let script = Script {
            replies: RefCell::new(vec![
                reply("", vec![ToolCall { id: "1".into(), name: "commander".into(), args: json!({ "detail": true }) }, ToolCall { id: "2".into(), name: "nope".into(), args: json!({}) }]),
                reply("You are in Sol.", vec![]),
            ]),
            seen: RefCell::new(vec![]),
        };
        let mut conv = Vec::new();
        let mut steps = Vec::new();
        let a = ask(&script, "sys", &Host, &mut conv, "Where am I?".into(), &AtomicBool::new(false), deadline(), |s| steps.push(s)).unwrap();
        assert_eq!(a.text, "You are in Sol.");
        assert_eq!(a.tools_used, vec!["commander"]);
        assert_eq!(a.usage.input_tokens, Some(200));
        assert_eq!(*script.seen.borrow(), vec![1, 4], "second request carries the call and both results");
        match &conv[2] {
            Turn::ToolResult { content, is_error, .. } => assert!(content.contains("Sol") && !is_error),
            t => panic!("{t:?}"),
        }
        assert!(matches!(&conv[3], Turn::ToolResult { is_error: true, .. }), "unknown tool reported as an error, not a crash");
        assert_eq!(steps.into_iter().filter(|step| !matches!(step, Step::Usage(_))).collect::<Vec<_>>(), vec![Step::Thinking { tools_offered: 1 }, Step::Tool("commander".into()), Step::Thinking { tools_offered: 1 }]);
    }

    #[test]
    fn core08_limits_stop_before_tools_and_followup_requests() {
        let tool = || reply("", vec![ToolCall {
            id: "1".into(), name: "commander".into(), args: json!({}),
        }]);
        let session = SessionUsage::default();
        let mut history = Vec::new();
        let stop = AtomicBool::new(false);
        let mut steps = Vec::new();
        let script = Script { replies: RefCell::new(vec![tool(), tool(), tool()]), seen: RefCell::new(vec![]) };
        let refused = || AiError::Parse("the provider requested a tool during the final answer-only request".into());
        for (limits, expected) in [
            (UsageLimits { question_requests: 0, ..UsageLimits::default() }, AiError::Limit("question model requests")),
            (UsageLimits { session_requests: 1, ..UsageLimits::default() }, refused()),
            (UsageLimits { session_requests: 1, ..UsageLimits::default() }, AiError::Limit("session model requests")),
            (UsageLimits { session_tools: 0, ..UsageLimits::default() }, refused()),
            (UsageLimits { question_tools: 0, ..UsageLimits::default() }, refused()),
        ] {
            let policy = QuestionPolicy::new(TaskClass::ToolReasoning, false, limits);
            assert_eq!(ask_with_budget(&script, "sys", &Host, &mut history, "question".into(),
                &stop, deadline(), policy, &session, |step| steps.push(step)), Err(expected));
            assert!(history.is_empty());
        }
        assert!(steps.iter().all(|step| !matches!(step, Step::Thinking { tools_offered } if *tools_offered != 0)));
        assert_eq!(session.counts(), (3, 0));
        assert_eq!(script.seen.borrow().len(), 3);
        assert_eq!(steps.iter().filter(|step| matches!(step, Step::Usage(_))).count(), 3);
        assert!(!steps.iter().any(|step| matches!(step, Step::Tool(_))));
    }

    #[test]
    fn errors_roll_back_and_history_trims() {
        let script = Script { replies: RefCell::new(vec![Err(AiError::Http("offline".into()))]), seen: RefCell::new(vec![]) };
        let mut conv = vec![Turn::User("old".into())];
        assert!(ask(&script, "s", &Host, &mut conv, "new".into(), &AtomicBool::new(false), deadline(), |_| {}).is_err());
        assert_eq!(conv.len(), 1, "failed question removed");

        let mut conv = vec![
            Turn::User("q1".into()),
            Turn::Assistant { text: "a1".into(), calls: vec![], raw: json!({}) },
            Turn::User("q2".into()),
            Turn::Assistant { text: "a2".into(), calls: vec![], raw: json!({}) },
            Turn::User("q3".into()),
        ];
        trim_history(&mut conv, 2);
        assert!(matches!(&conv[0], Turn::User(q) if q == "q2"));
    }

    #[test]
    fn stop_ends_the_question_between_steps() {
        /// A tool during which the commander presses Stop.
        struct Stopper<'a>(&'a AtomicBool);
        impl ToolHost for Stopper<'_> {
            fn tools(&self) -> Vec<ToolSpec> {
                Host.tools()
            }
            fn call(&self, _name: &str, _args: &Value) -> Result<Value, String> {
                self.0.store(true, Ordering::Relaxed);
                Ok(json!("done"))
            }
        }
        let calls = vec![ToolCall { id: "1".into(), name: "commander".into(), args: json!({}) }, ToolCall { id: "2".into(), name: "commander".into(), args: json!({}) }];
        let script = Script { replies: RefCell::new(vec![reply("", calls), reply("never sent", vec![])]), seen: RefCell::new(vec![]) };
        let stop = AtomicBool::new(false);
        let mut conv = vec![Turn::User("old".into())];
        let mut steps = Vec::new();
        assert_eq!(ask(&script, "s", &Stopper(&stop), &mut conv, "new".into(), &stop, deadline(), |s| steps.push(s)), Err(AiError::Stopped));
        assert_eq!(conv.len(), 1, "the stopped question is removed");
        assert_eq!(*script.seen.borrow(), vec![2], "no model request after the stop");
        assert_eq!(steps.into_iter().filter(|step| !matches!(step, Step::Usage(_))).collect::<Vec<_>>(), vec![Step::Thinking { tools_offered: 1 }, Step::Tool("commander".into())], "the second tool never ran");
    }

    #[test]
    fn oversized_input_and_expired_questions_never_reach_the_model() {
        let script = Script { replies: RefCell::new(vec![]), seen: RefCell::new(vec![]) };
        let mut history = vec![Turn::User("previous".into())];
        let stop = AtomicBool::new(false);
        assert_eq!(
            ask(&script, "s", &Host, &mut history, "x".repeat(MAX_QUESTION_BYTES + 1), &stop, deadline(), |_| {}),
            Err(AiError::Limit("question size")),
        );
        assert_eq!(
            ask(&script, "s", &Host, &mut history, "valid".into(), &stop, Instant::now(), |_| {}),
            Err(AiError::Deadline),
        );
        assert_eq!(history.len(), 1);
        assert!(script.seen.borrow().is_empty());
    }

    #[test]
    fn rejects_large_batches_and_retires_old_context_by_whole_exchange() {
        let oversized_batch = (0..=MAX_TOOL_CALLS).map(|i| ToolCall {
            id: i.to_string(), name: "commander".into(), args: json!({}),
        }).collect();
        let script = Script {
            replies: RefCell::new(vec![reply("", oversized_batch), reply("valid", vec![])]),
            seen: RefCell::new(vec![]),
        };
        let mut history = vec![Turn::User("x".repeat(80 * 1024)), Turn::Assistant {
            text: "old".into(), calls: vec![], raw: json!({}),
        }];
        let stop = AtomicBool::new(false);
        let mut steps = Vec::new();
        assert_eq!(
            ask(&script, "s", &Host, &mut history, "new".into(), &stop, deadline(), |s| steps.push(s)),
            Err(AiError::Limit("tool calls")),
        );
        assert!(!steps.iter().any(|s| matches!(s, Step::Tool(_))));
        assert_eq!(history.len(), 2, "failure keeps the completed conversation");
        ask(&script, "s", &Host, &mut history, "new".into(), &stop, deadline(), |_| {}).unwrap();
        assert!(matches!(&history[0], Turn::User(q) if q == "new"));
        assert_eq!(*script.seen.borrow(), [1, 1]);
    }

    #[test]
    fn repeated_tools_and_malformed_args_do_not_run_and_rounds_end() {
        let make = |id: usize, args| ToolCall { id: id.to_string(), name: "commander".into(), args };
        let replies = (0..MAX_ROUNDS).map(|i| {
            let args = if i == 1 { json!([]) } else { json!({"detail":true}) };
            reply("", vec![make(i, args)])
        }).collect();
        let script = Script { replies: RefCell::new(replies), seen: RefCell::new(vec![]) };
        let mut history = vec![];
        let mut executions = 0;
        let result = ask(&script, "s", &Host, &mut history, "new".into(), &AtomicBool::new(false), deadline(), |s| {
            executions += usize::from(matches!(s, Step::Tool(_)));
        });
        assert!(matches!(result, Err(AiError::Parse(reason)) if reason.contains("answer-only")));
        assert_eq!(executions, 1);
        assert_eq!(script.seen.borrow().len(), 4, "a repeated lookup forces synthesis early");
        assert!(history.is_empty());
    }
}
