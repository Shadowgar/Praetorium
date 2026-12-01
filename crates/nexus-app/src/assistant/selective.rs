//! Exact standalone question forms only. Keep modifiers and follow-ups on the full catalog.

use nexus_ai::{AiError, Reply, ToolSpec, Turn};
use std::cell::Cell;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Selection(&'static str);

impl Selection {
    pub(super) fn capture_fleet_answer(
        self,
        turns: &[Turn],
        reply: &Reply,
        captured: &Cell<Option<String>>,
    ) {
        // The final backend round still sees the active tool results. The agent may
        // discard the entire exchange before returning its smaller replay history.
        if self.is_fleet() && reply.calls.is_empty() {
            captured.set(fleet_answer(turns));
        }
    }

    pub(super) fn is_fleet(self) -> bool {
        self.0 == "fleet"
    }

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
        let partial_fleet = self.is_fleet()
            && reply
                .calls
                .iter()
                .any(|call| call.name == self.0 && call.args.get("ship").is_some());
        let missing_evidence = reply.calls.is_empty() && !reply.text.trim().is_empty()
            && !turns.iter().rev().take_while(|turn| !matches!(turn, Turn::User(_))).any(|turn| {
                matches!(turn, Turn::ToolResult { name, is_error: false, .. } if name == self.0)
            });
        if unavailable_call || partial_fleet || missing_evidence {
            return Err(AiError::InsufficientTools);
        }
        Ok(reply)
    }
}

pub(super) fn keep_fleet_exchange(turns: &mut Vec<Turn>, question: String, answer: &str) {
    // Selected fleet turns start a new conversation. Replay only what the commander saw.
    *turns = vec![Turn::User(question), Turn::RenderedAnswer(answer.into())];
}

pub(super) fn fleet_answer(turns: &[Turn]) -> Option<String> {
    use serde_json::Value;
    use std::fmt::Write;

    let content = turns
        .iter()
        .rev()
        .take_while(|turn| !matches!(turn, Turn::User(_)))
        .find_map(|turn| match turn {
            Turn::ToolResult {
                name,
                content,
                is_error: false,
                ..
            } if name == "fleet" => Some(content),
            _ => None,
        })?;
    let fleet: Value = serde_json::from_str(content).ok()?;
    let ships = fleet["ships"].as_array()?;
    let known = fleet["ships_known"].as_u64()?;
    let omitted = fleet["ships_omitted"].as_u64().unwrap_or(0);
    if (ships.len() as u64).checked_add(omitted)? != known {
        return None;
    }
    let mut answer = format!(
        "Your local fleet records show {known} known {}.",
        if known == 1 { "ship" } else { "ships" }
    );
    if omitted > 0 {
        write!(
            answer,
            " Showing {}. {omitted} known records were omitted for size.",
            ships.len()
        )
        .ok()?;
    }
    let mut ids = std::collections::HashSet::new();
    for ship in ships {
        let id = ship["id"].as_u64()?;
        if !ids.insert(id) {
            return None;
        }
        let field = |value: &Value| {
            value.as_str().map(|text| {
                text.chars()
                    .filter(|ch| !ch.is_control())
                    .collect::<String>()
            })
        };
        let kind = field(&ship["type"])
            .filter(|kind| !kind.is_empty())
            .unwrap_or_else(|| "Unknown ship type".into());
        let name = field(&ship["name"]).filter(|name| !name.is_empty());
        let ident = field(&ship["ident"]).unwrap_or_else(|| format!("ID {id}"));
        let place = &ship["where"];
        let location = [
            field(&place["station"]),
            field(&place["body"]),
            field(&place["system"]),
        ]
        .into_iter()
        .flatten()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(", ");
        let location = if location.is_empty() {
            "Location unknown".into()
        } else if place["in_transit"] == true {
            format!("Recorded transfer destination: {location}")
        } else {
            format!("Last recorded location: {location}")
        };
        let name = name.map(|name| format!(" — {name}")).unwrap_or_default();
        writeln!(answer, "\n• {kind}{name} ({ident}) · {location}").ok()?;
    }
    Some(answer)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai_tools::{Caller, specs};
    use crate::assistant::QuestionUsage;
    use nexus_ai::{Backend, ProviderKind, ToolCall, ToolHost};
    use serde_json::{Value, json};

    #[test]
    fn fleet_answer_uses_only_unique_local_records_and_labels_omissions() {
        let mut value = json!({
            "ships_known": 3, "ships_omitted": 1,
            "ships": [
                {"id": 2, "type": "Anaconda", "name": "Mule", "where": {"station": "Beta Hub", "system": "Beta"}},
                {"id": 4, "type": "Cobra", "where": {"unknown": "Missing"}}
            ]
        });
        let render = |value: &Value| {
            fleet_answer(&[
                Turn::User("What ships do I own?".into()),
                Turn::ToolResult {
                    call_id: "1".into(),
                    name: "fleet".into(),
                    content: value.to_string(),
                    is_error: false,
                },
                Turn::Assistant {
                    text: "You have eleven ships, including a Python.".into(),
                    calls: Vec::new(),
                    raw: json!({}),
                },
            ])
        };
        let answer = render(&value).unwrap();
        assert!(answer.contains("3 known ships. Showing 2. 1 known records were omitted"));
        assert_eq!(answer.matches('•').count(), 2);
        assert!(answer.contains("Anaconda — Mule (ID 2) · Last recorded location: Beta Hub, Beta"));
        assert!(answer.contains("Cobra (ID 4) · Location unknown"));
        assert!(!answer.contains("Python"));
        let question = "What ships do I own?";
        let mut history = vec![Turn::Assistant {
            text: "Eleven ships".into(),
            calls: Vec::new(),
            raw: json!({"raw": "Python"}),
        }];
        keep_fleet_exchange(&mut history, question.into(), &answer);
        history.push(Turn::User("Which ship was listed second?".into()));
        assert!(matches!(&history[..],
            [Turn::User(original), Turn::RenderedAnswer(roster), Turn::User(follow_up)]
            if original == question && roster == &answer && follow_up.contains("second")
        ));
        let roster = answer
            .lines()
            .filter(|line| line.starts_with('•'))
            .collect::<Vec<_>>();
        assert!(roster[0].contains("Anaconda") && roster[1].contains("Cobra"));
        value["ships"][1]["id"] = json!(2);
        assert!(render(&value).is_none());
        value["ships"][1]["id"] = json!(4);
        value["ships_known"] = json!(11);
        assert!(render(&value).is_none());
    }
    use std::{
        sync::atomic::AtomicBool,
        time::{Duration, Instant},
    };

    struct Host {
        caller: Caller,
        selection: Option<Selection>,
        tool: &'static str,
        evidence: String,
    }

    #[test]
    fn fleet_roster_survives_oversized_exchange_and_supports_follow_up() {
        struct FleetHost;
        impl ToolHost for FleetHost {
            fn tools(&self) -> Vec<ToolSpec> {
                let mut tools = specs(Caller::Ask);
                Selection("fleet").restrict(&mut tools);
                tools
            }

            fn call(&self, name: &str, _: &Value) -> Result<Value, String> {
                assert_eq!(name, "fleet");
                Ok(json!({"ships_known": 2, "ships": [
                    {"id": 1, "type": "Anaconda"}, {"id": 2, "type": "Cobra"}
                ]}))
            }
        }

        #[derive(Default)]
        struct Model {
            roster: Cell<Option<String>>,
        }
        impl Backend for Model {
            fn complete(
                &self,
                _: &str,
                tools: &[ToolSpec],
                turns: &[Turn],
            ) -> Result<Reply, AiError> {
                let mut reply = Reply {
                    text: String::new(),
                    calls: Vec::new(),
                    raw: json!({}),
                    usage: Default::default(),
                    truncated: false,
                };
                match turns {
                    [Turn::User(_)] => {
                        reply.calls.push(ToolCall {
                            id: "1".into(),
                            name: "fleet".into(),
                            args: json!({}),
                        });
                        reply.raw = json!({"opaque": "x".repeat(40 * 1024)});
                    }
                    [
                        Turn::User(_),
                        Turn::Assistant { .. },
                        Turn::ToolResult {
                            is_error: false, ..
                        },
                    ] => {
                        reply.text = "There are nine ships.".into();
                    }
                    [
                        Turn::User(question),
                        Turn::RenderedAnswer(roster),
                        Turn::User(follow_up),
                    ] => {
                        assert_eq!(question, "What ships do I own?");
                        assert_eq!(follow_up, "Which ship was listed second?");
                        let second = roster
                            .lines()
                            .filter(|line| line.starts_with('•'))
                            .nth(1)
                            .unwrap();
                        assert!(second.contains("Cobra"));
                        reply.text = "Cobra".into();
                        return Ok(reply);
                    }
                    other => panic!("unexpected history: {other:?}"),
                }
                let selection = Selection("fleet");
                let reply = selection.validate(tools, turns, reply)?;
                selection.capture_fleet_answer(turns, &reply, &self.roster);
                Ok(reply)
            }
        }

        let backend = Model::default();
        let mut turns = Vec::new();
        let question = "What ships do I own?";
        let stop = AtomicBool::new(false);
        let deadline = Instant::now() + Duration::from_secs(5);
        let answer = nexus_ai::ask(
            &backend,
            nexus_ai::SYSTEM_PROMPT,
            &FleetHost,
            &mut turns,
            question.into(),
            &stop,
            deadline,
            |_| {},
        )
        .unwrap();
        assert_eq!(answer.tools_used, ["fleet"]);
        assert!(
            turns.is_empty(),
            "the successful exchange exceeded the replay budget"
        );
        let roster = backend.roster.take().unwrap();
        assert!(roster.contains("2 known ships"));
        assert!(!roster.contains("nine"));
        keep_fleet_exchange(&mut turns, question.into(), &roster);
        let follow_up = nexus_ai::ask(
            &backend,
            nexus_ai::SYSTEM_PROMPT,
            &FleetHost,
            &mut turns,
            "Which ship was listed second?".into(),
            &stop,
            deadline,
            |_| {},
        )
        .unwrap();
        assert_eq!(follow_up.text, "Cobra");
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
