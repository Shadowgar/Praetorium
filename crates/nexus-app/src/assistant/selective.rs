//! Exact standalone question forms only. Keep modifiers and follow-ups on the full catalog.

use nexus_ai::{AiError, Reply, ToolSpec, Turn};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Selection(&'static str);

impl Selection {
    pub(super) fn recognize(question: &str, standalone: bool) -> Option<Self> {
        if !standalone || question.trim().contains(['\r', '\n']) {
            return None;
        }
        let question = question.trim();
        let question = question.strip_suffix('?').unwrap_or(question);
        let normalized = question
            .split_ascii_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_ascii_lowercase();
        match normalized.as_str() {
            "what ships do i own"
            | "which ships do i own"
            | "show me my fleet"
            | "list my ships" => Some(Self("fleet")),
            "where should i sell my cargo"
            | "where can i sell my cargo"
            | "where should i sell my current cargo"
            | "where can i sell my current cargo" => Some(Self("sell_my_cargo")),
            _ => None,
        }
    }

    pub(super) fn restrict(self, tools: &mut Vec<ToolSpec>) {
        // A registry change can make the primary tool unavailable to this caller.
        if tools.iter().any(|tool| tool.name == self.0) {
            tools.retain(|tool| tool.name == self.0 || tool.name == "commander");
        }
    }

    pub(super) fn validate(
        self,
        tools: &[ToolSpec],
        turns: &[Turn],
        reply: Reply,
    ) -> Result<Reply, AiError> {
        if !tools.iter().any(|tool| tool.name == self.0) {
            return Ok(reply);
        }
        let unavailable_call = reply
            .calls
            .iter()
            .any(|call| !tools.iter().any(|tool| tool.name == call.name));
        let missing_evidence = reply.calls.is_empty() && !reply.text.trim().is_empty()
            && !turns.iter().rev().take_while(|turn| !matches!(turn, Turn::User(_))).any(|turn| {
                matches!(turn, Turn::ToolResult { name, is_error: false, .. } if name == self.0)
            });
        if unavailable_call || missing_evidence {
            return Err(AiError::InsufficientTools);
        }
        Ok(reply)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai_tools::{Caller, specs};
    use crate::assistant::QuestionUsage;
    use nexus_ai::{Backend, ProviderKind, ToolCall, ToolHost};
    use serde_json::{Value, json};
    use std::{
        cell::Cell,
        sync::atomic::AtomicBool,
        time::{Duration, Instant},
    };

    struct Host {
        caller: Caller,
        selection: Option<Selection>,
        tool: &'static str,
        evidence: String,
    }

    impl ToolHost for Host {
        fn tools(&self) -> Vec<ToolSpec> {
            let mut tools = specs(self.caller);
            if let Some(selection) = self.selection {
                selection.restrict(&mut tools);
            }
            tools
        }

        fn call(&self, name: &str, _: &Value) -> Result<Value, String> {
            assert_eq!(name, self.tool);
            Ok(json!({ "evidence": self.evidence }))
        }
    }

    struct Script {
        selection: Option<Selection>,
        request: &'static str,
        rounds: Cell<usize>,
    }

    impl Backend for Script {
        fn complete(&self, _: &str, tools: &[ToolSpec], turns: &[Turn]) -> Result<Reply, AiError> {
            self.rounds.set(self.rounds.get() + 1);
            let (text, calls) = match turns.last() {
                Some(Turn::User(_)) => (
                    String::new(),
                    vec![ToolCall {
                        id: "1".into(),
                        name: self.request.into(),
                        args: json!({}),
                    }],
                ),
                Some(Turn::ToolResult {
                    content,
                    is_error: false,
                    ..
                }) => {
                    let value: Value = serde_json::from_str(content).unwrap();
                    (value["evidence"].as_str().unwrap().into(), Vec::new())
                }
                other => panic!("unexpected turn: {other:?}"),
            };
            let reply = Reply {
                text,
                calls,
                raw: json!({}),
                usage: Default::default(),
                truncated: false,
            };
            match self.selection {
                Some(selection) => selection.validate(tools, turns, reply),
                None => Ok(reply),
            }
        }
    }

    #[test]
    fn matched_catalogs_and_fallback() {
        let fixture: Value =
            serde_json::from_str(include_str!("../../tests/fixtures/ask-evaluation-v1.json"))
                .unwrap();
        for question in fixture["selective_tools"]["held_out"].as_array().unwrap() {
            assert_eq!(
                Selection::recognize(question.as_str().unwrap(), true),
                None,
                "{question}"
            );
        }
        for case in fixture["selective_tools"]["matched"].as_array().unwrap() {
            let question = case["question"].as_str().unwrap();
            let selection = Selection::recognize(question, true).unwrap();
            assert_eq!(selection.0, case["tool"].as_str().unwrap());
            assert_eq!(Selection::recognize(question, false), None);
            for caller in [Caller::Ask, Caller::LocalAsk] {
                let evidence = case["evidence"].as_str().unwrap();
                for selected in [None, Some(selection)] {
                    let host = Host {
                        caller,
                        selection: selected,
                        tool: selection.0,
                        evidence: evidence.into(),
                    };
                    let tools = host.tools();
                    let schema_bytes = json!(tools.iter().map(|tool| json!({
                        "name": tool.name, "description": tool.description, "parameters": tool.parameters,
                    })).collect::<Vec<_>>()).to_string().len();
                    if selected.is_some() {
                        assert_eq!(
                            tools.iter().map(|tool| tool.name).collect::<Vec<_>>(),
                            ["commander", selection.0]
                        );
                    }
                    let script = Script {
                        selection: selected,
                        request: selection.0,
                        rounds: Cell::new(0),
                    };
                    let mut usage = QuestionUsage::new(ProviderKind::OpenAi, None);
                    let mut conv = Vec::new();
                    let answer = nexus_ai::ask(
                        &script,
                        nexus_ai::SYSTEM_PROMPT,
                        &host,
                        &mut conv,
                        question.into(),
                        &AtomicBool::new(false),
                        Instant::now() + Duration::from_secs(5),
                        |step| usage.record(&step),
                    )
                    .unwrap();
                    assert_eq!(answer.text, evidence);
                    assert_eq!(answer.tools_used, vec![selection.0]);
                    assert_eq!(usage.tools_offered, Some(tools.len()));
                    assert_eq!(usage.tools_invoked, 1);
                    assert_eq!(script.rounds.get(), 2);
                    println!(
                        "{caller:?} {}: {} tools, {schema_bytes} schema bytes, 2 requests, {evidence}",
                        selection.0,
                        tools.len()
                    );
                }
            }
            let host = Host {
                caller: Caller::Ask,
                selection: Some(selection),
                tool: selection.0,
                evidence: String::new(),
            };
            let script = Script {
                selection: Some(selection),
                request: "knowledge",
                rounds: Cell::new(0),
            };
            let mut conv = Vec::new();
            let answer = nexus_ai::ask(
                &script,
                nexus_ai::SYSTEM_PROMPT,
                &host,
                &mut conv,
                question.into(),
                &AtomicBool::new(false),
                Instant::now() + Duration::from_secs(5),
                |_| {},
            );
            assert!(matches!(answer, Err(AiError::InsufficientTools)));
            assert_eq!(script.rounds.get(), 1);
            assert!(conv.is_empty());
            let unsupported_answer = Reply {
                text: "An answer without evidence.".into(),
                calls: Vec::new(),
                raw: json!({}),
                usage: Default::default(),
                truncated: false,
            };
            assert!(matches!(
                selection.validate(
                    &host.tools(),
                    &[Turn::User(question.into())],
                    unsupported_answer
                ),
                Err(AiError::InsufficientTools)
            ));
        }
    }
}
