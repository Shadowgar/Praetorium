//! Native OpenAI Responses. Replay response items locally for stateless tool continuation.

use crate::agent::Remote;
use crate::chat::{Reply, ToolCall, ToolSpec, Turn, Usage};
use crate::provider::{AiError, ModelBudget};
use serde_json::{Value, json};

pub const TEXT_ONLY_OUTPUT_TOKENS: u32 = 256;

fn request_body(
    model: &str,
    system: &str,
    tools: &[ToolSpec],
    turns: &[Turn],
    text_only: bool,
    budget: ModelBudget,
) -> Result<Value, AiError> {
    let mut input = Vec::new();
    for turn in turns {
        match turn {
            Turn::User(text) => input.push(json!({"role": "user", "content": text})),
            Turn::Assistant { raw, .. } => {
                input.extend(raw.as_array().ok_or_else(malformed)?.iter().cloned())
            }
            Turn::ToolResult {
                call_id,
                content,
                is_error,
                ..
            } => {
                let output = if *is_error {
                    json!({"error": content}).to_string()
                } else {
                    content.clone()
                };
                input.push(
                    json!({"type": "function_call_output", "call_id": call_id, "output": output}),
                );
            }
        }
    }
    let mut body = json!({
        "model": model, "instructions": system, "input": input, "store": false,
        "include": ["reasoning.encrypted_content"],
        "max_output_tokens": budget.output_tokens
    });
    if let Some(effort) = budget.reasoning_effort {
        body["reasoning"] = json!({"effort": effort});
    }
    if !text_only && !tools.is_empty() {
        body["parallel_tool_calls"] = json!(false);
        body["tools"] = tools
            .iter()
            .map(|tool| {
                json!({
                    "type": "function", "name": tool.name, "description": tool.description,
                    "parameters": tool.parameters, "strict": false
                })
            })
            .collect();
    }
    Ok(body)
}

fn malformed() -> AiError {
    AiError::Parse("invalid Responses output".into())
}

fn parse_reply(value: Value) -> Result<Reply, AiError> {
    if value.get("error").is_some_and(|error| !error.is_null()) {
        return Err(AiError::ResponseFailed);
    }
    let truncated = match value["status"].as_str() {
        Some("completed") => false,
        Some("incomplete") => match value
            .pointer("/incomplete_details/reason")
            .and_then(Value::as_str)
        {
            Some("max_output_tokens") => true,
            Some("content_filter") => return Err(AiError::Refused),
            _ => return Err(AiError::Incomplete),
        },
        Some("failed" | "cancelled") => return Err(AiError::ResponseFailed),
        _ => return Err(malformed()),
    };
    let output = value["output"].as_array().ok_or_else(malformed)?;
    let mut calls = Vec::new();
    let mut text = String::new();
    for item in output {
        match item["type"].as_str() {
            Some("message") if item["role"] == "assistant" => {
                for part in item["content"].as_array().ok_or_else(malformed)? {
                    match part["type"].as_str() {
                        Some("output_text") => {
                            text.push_str(part["text"].as_str().ok_or_else(malformed)?)
                        }
                        Some("refusal") => return Err(AiError::Refused),
                        _ => return Err(malformed()),
                    }
                }
            }
            Some("function_call") if truncated => return Err(AiError::Incomplete),
            Some("function_call") => {
                let required = |key| {
                    item[key]
                        .as_str()
                        .filter(|s| !s.is_empty())
                        .map(str::to_owned)
                        .ok_or_else(malformed)
                };
                let args = serde_json::from_str::<Value>(
                    item["arguments"].as_str().ok_or_else(malformed)?,
                )
                .ok()
                .filter(Value::is_object)
                .ok_or_else(malformed)?;
                calls.push(ToolCall {
                    id: required("call_id")?,
                    name: required("name")?,
                    args,
                });
            }
            Some("reasoning")
                if item["encrypted_content"]
                    .as_str()
                    .is_some_and(|s| !s.is_empty()) => {}
            Some("reasoning") if truncated => {}
            _ => return Err(malformed()),
        }
    }
    if text.trim().is_empty() && calls.is_empty() {
        return Err(if truncated {
            AiError::Incomplete
        } else {
            malformed()
        });
    }
    let usage = parse_usage(&value);
    // Completed output items are replayed unchanged. A partial text response can be displayed
    // and retained as plain assistant text without replaying unfinished reasoning or item IDs.
    let raw = if truncated {
        json!([{"role": "assistant", "content": text}])
    } else {
        value["output"].clone()
    };
    Ok(Reply {
        text,
        calls,
        raw,
        usage,
        truncated,
    })
}

fn parse_usage(value: &Value) -> Usage {
    Usage {
        input_tokens: value.pointer("/usage/input_tokens").and_then(Value::as_u64),
        output_tokens: value
            .pointer("/usage/output_tokens")
            .and_then(Value::as_u64),
        cached_tokens: value
            .pointer("/usage/input_tokens_details/cached_tokens")
            .and_then(Value::as_u64),
        reasoning_tokens: value
            .pointer("/usage/output_tokens_details/reasoning_tokens")
            .and_then(Value::as_u64),
    }
}

pub(crate) fn complete(
    remote: &Remote,
    system: &str,
    tools: &[ToolSpec],
    turns: &[Turn],
    report: &mut dyn FnMut(Usage),
) -> Result<Reply, AiError> {
    let body = request_body(
        &remote.model,
        system,
        tools,
        turns,
        remote.cfg.openai_text_only,
        remote.budget.model_budget(remote.cfg),
    )?;
    let value = remote.http.request(
        remote.rt,
        remote.cfg,
        "responses",
        Some(&body),
        remote.stop,
        remote.budget,
    )?;
    report(parse_usage(&value));
    let reply = parse_reply(value)?;
    if reply.calls.iter().any(|call| {
        turns
            .iter()
            .any(|turn| matches!(turn, Turn::ToolResult { call_id, .. } if *call_id == call.id))
    }) {
        return Err(AiError::Parse("repeated Responses call ID".into()));
    }
    Ok(reply)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent::{Backend, MAX_OUTPUT_TOKENS, ReportedModel, Step, ToolHost, ask_with_budget};
    use crate::budget::{QuestionPolicy, SessionUsage, TaskClass, TokenRates, UsageLimits};
    use crate::provider::{ProviderConfig, ProviderKind};
    use std::cell::{Cell, RefCell};
    use std::sync::atomic::AtomicBool;
    use std::time::{Duration, Instant};

    struct Fixture {
        round: Cell<usize>,
        provider: ProviderConfig,
        wire_model: Option<&'static str>,
        reported: RefCell<ReportedModel>,
    }

    impl Fixture {
        fn new(wire_model: Option<&'static str>) -> Self {
            Self {
                round: Cell::new(0),
                provider: ProviderConfig::new(ProviderKind::OpenAi, String::new(), "gpt-5.4-mini".into()),
                wire_model,
                reported: RefCell::default(),
            }
        }
    }

    impl Backend for Fixture {
        fn take_reported_model(&self) -> ReportedModel {
            self.reported.take()
        }

        fn pricing_matches(&self, reported: &str) -> bool {
            self.provider.pricing_matches(&self.provider.model, reported)
        }

        fn complete(
            &self,
            system: &str,
            tools: &[ToolSpec],
            turns: &[Turn],
        ) -> Result<Reply, AiError> {
            let round = self.round.get();
            self.round.set(round + 1);
            let budget = ModelBudget { output_tokens: MAX_OUTPUT_TOKENS, reasoning_effort: Some("low") };
            let body = request_body(&self.provider.model, system, tools, turns, false, budget)?;
            assert_eq!(body["model"], "gpt-5.4-mini");
            assert_eq!(body["store"], false);
            assert_eq!(body["include"][0], "reasoning.encrypted_content");
            if tools.is_empty() {
                assert!(body["instructions"].as_str().unwrap().contains("identify missing information"));
                assert!(body.get("tools").is_none() && body.get("parallel_tool_calls").is_none());
            } else {
                assert_eq!(body["instructions"], "system");
                assert_eq!(body["tools"][0]["type"], "function");
                assert_eq!(body["tools"][0]["name"], "commander");
            }
            assert_eq!(body["max_output_tokens"], MAX_OUTPUT_TOKENS);
            assert_eq!(body["reasoning"]["effort"], "low");
            assert!(body.get("previous_response_id").is_none());
            if round > 0 {
                let input = body["input"].as_array().unwrap();
                for prior in 0..round {
                    assert_eq!(
                        input[1 + prior * 3]["encrypted_content"],
                        format!("encrypted-{prior}")
                    );
                    assert_eq!(input[2 + prior * 3]["call_id"], format!("call-{prior}"));
                    assert_eq!(input[3 + prior * 3]["call_id"], format!("call-{prior}"));
                    assert_eq!(input[3 + prior * 3]["type"], "function_call_output");
                    assert_eq!(input[3 + prior * 3]["output"], format!("{prior}"));
                }
            }
            let output = if round < 2 && !tools.is_empty() {
                json!([
                    {"type":"reasoning","id":format!("rs_{round}"),"summary":[],"encrypted_content":format!("encrypted-{round}")},
                    {"type":"function_call","id":format!("fc_{round}"),"call_id":format!("call-{round}"),"name":"commander","arguments":format!("{{\"detail\":{round}}}")}
                ])
            } else {
                json!([{"type":"message","role":"assistant","content":[{"type":"output_text","text":"Sol"}]}])
            };
            let response = json!({
                "model": self.wire_model,
                "status": "completed",
                "output": output,
                "usage": {
                    "input_tokens": if round == 0 { 1518 } else { 120 },
                    "output_tokens": 20,
                    "input_tokens_details": {"cached_tokens": 0},
                    "output_tokens_details": {"reasoning_tokens": 4},
                }
            });
            self.reported.replace(self.provider.reported_model(&response));
            parse_reply(response)
        }
    }

    impl ToolHost for Fixture {
        fn tools(&self) -> Vec<ToolSpec> {
            vec![ToolSpec {
                name: "commander",
                description: "Fixture",
                parameters: json!({"type":"object"}),
            }]
        }

        fn call(&self, _: &str, args: &Value) -> Result<Value, String> {
            Ok(args["detail"].clone())
        }
    }

    fn priced_planning() -> QuestionPolicy {
        QuestionPolicy::new(TaskClass::Planning, false, UsageLimits {
            question_requests: 4,
            session_spend_usd: Some(0.50),
            ..UsageLimits::default()
        }).with_pricing(true, Some(TokenRates {
            cached_usd_per_million: Some(0.075), input_usd_per_million: 0.75,
            output_usd_per_million: 4.50,
        }))
    }

    #[test]
    fn replays_reasoning_and_output_call_ids_across_rounds_with_snapshot_pricing() {
        let snapshot_id = "gpt-5.4-mini-2026-03-17";
        let fixture = Fixture::new(Some(snapshot_id));
        let session = SessionUsage::default();
        let mut reported = Vec::new();
        let answer = ask_with_budget(
            &fixture,
            "system",
            &fixture,
            &mut Vec::new(),
            "question".into(),
            &AtomicBool::new(false),
            Instant::now() + Duration::from_secs(5),
            priced_planning(),
            &session,
            |step| match step {
                Step::ReportedModel(model) => reported.push(model),
                Step::PriceUnverified => panic!("the documented snapshot must be priced"),
                _ => {}
            },
        )
        .unwrap();
        assert_eq!(answer.text, "Sol");
        assert_eq!(answer.usage.input_tokens, Some(1758));
        assert_eq!(answer.usage.output_tokens, Some(60));
        assert_eq!(answer.usage.cached_tokens, Some(0));
        assert_eq!(answer.usage.reasoning_tokens, Some(12));
        assert_eq!(reported, [snapshot_id; 3]);
        let usage = session.snapshot();
        assert_eq!((usage.attempts, usage.tools, usage.failed, usage.unpriced_hosted), (3, 2, 0, 0));
        assert!(usage.reserved_usd < 1e-12);
        assert!((usage.estimated_usd.unwrap() - 0.001_588_5).abs() < 1e-12);
    }

    #[test]
    fn responses_final_synthesis_preserves_encrypted_reasoning_and_session_limits() {
        for (question, session_limit) in [(1, 4), (4, 1), (2, 4), (4, 2)] {
            let fixture = Fixture::new(Some("gpt-5.4-mini"));
            let session = SessionUsage::default();
            let mut policy = priced_planning();
            policy.requests = question;
            policy.limits.session_requests = session_limit;
            let answer = ask_with_budget(&fixture, "system", &fixture, &mut Vec::new(), "question".into(),
                &AtomicBool::new(false), Instant::now() + Duration::from_secs(5),
                policy, &session, |_| {}).unwrap();
            let rounds = question.min(session_limit);
            assert_eq!(answer.text, "Sol");
            assert_eq!(session.counts(), (rounds, rounds - 1));
            assert_eq!(answer.usage.output_tokens, Some(20 * rounds as u64));
            assert!(session.snapshot().reserved_usd < 1e-12);
        }
    }

    #[test]
    fn unknown_model_reserves_spending_and_blocks_continuation() {
        for model in ["gpt-5.4-nano-2026-03-17", "gpt-5.4-mini-2026-03-18", "invalid model"] {
            let fixture = Fixture::new(Some(model));
            let session = SessionUsage::default();
            let result = ask_with_budget(
                &fixture, "system", &fixture, &mut Vec::new(), "question".into(),
                &AtomicBool::new(false), Instant::now() + Duration::from_secs(5),
                priced_planning(), &session, |_| {},
            );
            assert_eq!(result, Err(AiError::UnpricedSession), "{model}");
            let usage = session.snapshot();
            assert_eq!((usage.attempts, usage.finished, usage.failed, usage.unpriced_hosted), (1, 1, 0, 1));
            assert!(usage.reserved_usd > 0.0);
            assert_eq!(usage.estimated_usd, None);
        }
    }

    #[test]
    fn missing_model_identity_retains_the_reservation() {
        let fixture = Fixture::new(None);
        let session = SessionUsage::default();
        let mut policy = priced_planning();
        policy.limits.session_spend_usd = Some(0.010);
        let result = ask_with_budget(
            &fixture, "system", &fixture, &mut Vec::new(), "question".into(),
            &AtomicBool::new(false), Instant::now() + Duration::from_secs(5),
            policy, &session, |_| {},
        );
        assert_eq!(result, Err(AiError::SpendLimit));
        let usage = session.snapshot();
        assert_eq!(usage.attempts, 1);
        assert!(usage.reserved_usd > 0.0);
        assert_eq!(usage.estimated_usd, None);
    }

    #[test]
    fn objective_tool_call_arguments_preserve_selectors() {
        for (wire, expected) in [
            ("{}", json!({})),
            (
                r#"{"memory_query":"practice"}"#,
                json!({"memory_query":"practice"}),
            ),
            (
                r#"{"active":false,"memory_query":"practice"}"#,
                json!({"active":false,"memory_query":"practice"}),
            ),
            (
                r#"{"active":true,"memory_query":"practice"}"#,
                json!({"active":true,"memory_query":"practice"}),
            ),
            (r#"{"title":"Missing"}"#, json!({"title":"Missing"})),
        ] {
            let reply = parse_reply(json!({"status":"completed","output":[{
                "type":"function_call","id":"fc_1","call_id":"call_1",
                "name":"objective_context","arguments":wire
            }]}))
            .unwrap();
            assert_eq!(reply.calls.len(), 1);
            assert_eq!(reply.calls[0].name, "objective_context");
            assert_eq!(reply.calls[0].id, "call_1");
            assert_eq!(reply.calls[0].args, expected);
        }
    }

    #[test]
    fn rejects_failure_refusal_and_invalid_items() {
        for (value, expected) in [
            (json!({"status":"failed"}), AiError::ResponseFailed),
            (
                json!({"status":"completed","output":[{"type":"message","role":"assistant","content":[{"type":"refusal","refusal":"fixture"}]}]}),
                AiError::Refused,
            ),
            (
                json!({"status":"incomplete","incomplete_details":{"reason":"max_output_tokens"},"output":[{"type":"function_call"}]}),
                AiError::Incomplete,
            ),
            (
                json!({"status":"completed","output":[{"type":"function_call","id":"fc_1","name":"commander","arguments":"{}"}]}),
                malformed(),
            ),
            (
                json!({"status":"completed","output":[{"type":"function_call","call_id":"call_1","name":"commander","arguments":"[]"}]}),
                malformed(),
            ),
            (
                json!({"status":"completed","output":[{"type":"reasoning","id":"rs_1"}]}),
                malformed(),
            ),
        ] {
            assert_eq!(parse_reply(value).unwrap_err(), expected);
        }
    }

    #[test]
    fn text_only_omits_tools_and_uses_smaller_output_cap() {
        let body = request_body(
            "fixture",
            "system",
            &Fixture::new(None).tools(),
            &[],
            true,
            ModelBudget { output_tokens: TEXT_ONLY_OUTPUT_TOKENS, reasoning_effort: None },
        )
        .unwrap();
        assert!(body.get("tools").is_none());
        assert!(body.get("reasoning").is_none());
        assert_eq!(body["max_output_tokens"], TEXT_ONLY_OUTPUT_TOKENS);
    }
}
