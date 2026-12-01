//! Exact question forms with verified anchors. Other requests keep the full catalog.

use super::{AssistantService, native};
use nexus_ai::{AiError, Reply, ToolSpec, Turn};
use nexus_model::Model;
use serde_json::{Value, json};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Selection(&'static str, Option<u64>);

impl AssistantService {
    pub(super) fn contextual_selection(
        &self,
        question: &str,
        model: &Model,
    ) -> Option<(Selection, String)> {
        if !self.scope.as_ref()?.commander.matches(model) || model.verified_fid().is_none() {
            return None;
        }
        let state = model.active()?;
        let previous = self.exchanges.last()?;
        previous.answer.as_ref()?.as_ref().ok()?;
        let phrase = normalized(question)?;
        if let Some(word) = phrase
            .strip_prefix("what is the jump range of the ")
            .and_then(|s| s.strip_suffix(" ship"))
        {
            if !native::is_fleet_roster(&previous.question)
                || previous.usage.as_ref()?.provider.is_some()
            {
                return None;
            }
            let ordinal = native::ordinal(word)?;
            let id = *self.native_roster.get(ordinal - 1)?;
            state.fleet.ships.get(&id)?;
            return Some((
                Selection("fleet", Some(id)),
                format!(
                    "Position {ordinal} in the displayed fleet roster is ship ID {id}. Call fleet with ship set to the string \"{id}\". Report the last recorded jump range if available."
                ),
            ));
        }
        if phrase != "where should i sell it now"
            || Selection::recognize(&previous.question, true).is_none()
            || previous.tools != ["sell_my_cargo"]
        {
            return None;
        }
        let recorded = self
            .conv
            .iter()
            .rev()
            .take_while(|turn| !matches!(turn, Turn::User(_)))
            .find_map(|turn| match turn {
                Turn::ToolResult {
                    name,
                    content,
                    is_error: false,
                    ..
                } if name == "sell_my_cargo" => serde_json::from_str::<Value>(content).ok(),
                _ => None,
            })?;
        let current = crate::finder::sellable_hold(state);
        if current.is_empty() || current.len() > 8 {
            return None;
        }
        let hold = json!(
            current
                .iter()
                .map(|(_, name, tonnes)| json!({"name": name, "tonnes": tonnes}))
                .collect::<Vec<_>>()
        );
        if recorded["hold"] != hold {
            return None;
        }
        let hold = hold.to_string();
        (hold.len() <= 512).then(|| (Selection("sell_my_cargo", None), format!(
            "The reference is to the same sellable hold as the previous sale lookup. Current hold data: {hold}. Call sell_my_cargo for updated market evidence."
        )))
    }
}

fn normalized(question: &str) -> Option<String> {
    let question = question.trim();
    if question.contains(['\r', '\n']) {
        return None;
    }
    Some(
        question
            .strip_suffix('?')
            .unwrap_or(question)
            .split_ascii_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_ascii_lowercase(),
    )
}

impl Selection {
    pub(super) fn recognize(question: &str, standalone: bool) -> Option<Self> {
        if !standalone {
            return None;
        }
        let normalized = normalized(question)?;
        match normalized.as_str() {
            "where should i sell my cargo"
            | "where can i sell my cargo"
            | "where should i sell my current cargo"
            | "where can i sell my current cargo" => Some(Self("sell_my_cargo", None)),
            _ => None,
        }
    }

    pub(super) fn check_result(self, name: &str, result: Value) -> Result<Value, String> {
        if let Some(id) = self.1
            && name == self.0
            && !matches!(result["ships"].as_array().map(Vec::as_slice), Some([ship]) if ship["id"].as_u64() == Some(id))
        {
            return Err("The referenced ship could not be verified.".into());
        }
        Ok(result)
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
        let wrong_ship = self.1.is_some_and(|id| {
            reply.calls.iter().any(|call| {
                call.name == self.0 && call.args["ship"].as_str() != Some(id.to_string().as_str())
            })
        });
        let missing_evidence = reply.calls.is_empty() && !reply.text.trim().is_empty()
            && !turns.iter().rev().take_while(|turn| !matches!(turn, Turn::User(_))).any(|turn| {
                matches!(turn, Turn::ToolResult { name, is_error: false, .. } if name == self.0)
            });
        if unavailable_call || wrong_ship || missing_evidence {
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

        fn call(&self, name: &str, args: &Value) -> Result<Value, String> {
            assert_eq!(name, self.tool);
            if name == "fleet" && args["ship"] != "2" {
                return Ok(json!({ "evidence": "Wrong ship: 12 ly" }));
            }
            Ok(json!({ "evidence": self.evidence }))
        }
    }

    struct Script {
        selection: Option<Selection>,
        request: &'static str,
        rounds: Cell<usize>,
        ship: Option<&'static str>,
        initial_bytes: Cell<usize>,
    }

    impl Backend for Script {
        fn complete(&self, _: &str, tools: &[ToolSpec], turns: &[Turn]) -> Result<Reply, AiError> {
            if self.rounds.get() == 0 {
                self.initial_bytes.set(json!(turns.iter().map(|turn| match turn {
                    Turn::User(text) => json!({"role":"user","content":text}),
                    Turn::Assistant { raw, .. } => json!({"role":"assistant","raw":raw}),
                    Turn::ToolResult { name, call_id, content, is_error } =>
                        json!({"name":name,"call_id":call_id,"content":content,"is_error":is_error}),
                }).collect::<Vec<_>>()).to_string().len());
            }
            self.rounds.set(self.rounds.get() + 1);
            let (text, calls) = match turns.last() {
                Some(Turn::User(_)) => (
                    String::new(),
                    vec![ToolCall {
                        id: "1".into(),
                        name: self.request.into(),
                        args: self
                            .ship
                            .map_or_else(|| json!({}), |id| json!({"ship": id})),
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
    fn contextual_followups_match_verified_anchors_offline() {
        use crate::settings::AiSettings;
        use nexus_model::{fleet::Ship, inventory::CargoEntry};
        let mut model = native::tests::model_with_evidence(None, true);
        let state = model.active_mut().unwrap();
        for id in [1, 2, 5] {
            state.fleet.ships.insert(id, Ship::new(id, "sidewinder"));
        }
        let mut svc = AssistantService::default();
        svc.sync_scope(&AiSettings::default(), &model);
        assert!(svc.dispatch_native("What ships do I own?", &model, false, None));
        // The live order changes. Context must still refer to the displayed ship ID.
        model.active_mut().unwrap().fleet.current_ship_id = Some(5);
        let fleet = "What is the jump range of the second ship?";
        compare(&svc, &model, fleet, "Ship 2: 25 ly", "Wrong ship: 12 ly");
        for question in [
            "How far does it go?",
            "What is the jump range of the ninth ship?",
            "What is the jump range of the second ship and where is it?",
        ] {
            assert!(
                svc.contextual_selection(question, &model).is_none(),
                "{question}"
            );
        }
        let selected = svc.contextual_selection(fleet, &model).unwrap().0;
        assert!(
            selected
                .check_result("fleet", json!({"ships":[{"id":2}]}))
                .is_ok()
        );
        assert!(
            selected
                .check_result("fleet", json!({"ships":[{"id":2},{"id":5}]}))
                .is_err()
        );

        svc.clear();
        let state = model.active_mut().unwrap();
        state.inventory.cargo.items.push(CargoEntry {
            symbol: "gold".into(),
            name: "Gold".into(),
            count: 100,
            ..Default::default()
        });
        let initial = "Where should I sell my cargo?";
        let (send, _) = super::super::tests::pending(&mut svc);
        svc.exchanges.last_mut().unwrap().question = initial.into();
        let mut event = super::super::tests::done("Sell at Beta Hub.");
        if let super::super::Event::Done(Ok(answer), _, turns, _) = &mut event {
            answer.tools_used = vec!["sell_my_cargo".into()];
            *turns = vec![
                Turn::User(initial.into()),
                Turn::Assistant { text: String::new(), calls: vec![ToolCall { id: "old".into(), name: "sell_my_cargo".into(), args: json!({}) }], raw: json!({"role":"assistant"}) },
                Turn::ToolResult { name: "sell_my_cargo".into(), call_id: "old".into(), is_error: false,
                    content: json!({"hold":[{"name":"Gold","tonnes":100}], "market_details":"x".repeat(2048)}).to_string() },
                Turn::Assistant { text: answer.text.clone(), calls: Vec::new(), raw: json!({"role":"assistant","content":answer.text}) },
            ];
        }
        send.send(event).unwrap();
        svc.poll();
        let cargo = "Where should I sell it now?";
        compare(&svc, &model, cargo, "Sell at Beta Hub", "Sell at Beta Hub");
        for question in [
            "Where can I sell it?",
            "Where should I sell it now and buy tritium?",
        ] {
            assert!(
                svc.contextual_selection(question, &model).is_none(),
                "{question}"
            );
        }
        model.active_mut().unwrap().inventory.cargo.items[0].count = 99;
        assert!(svc.contextual_selection(cargo, &model).is_none());
        model.set_source_generation(1);
        assert!(svc.contextual_selection(cargo, &model).is_none());

        fn compare(
            svc: &AssistantService,
            model: &Model,
            question: &str,
            expected: &str,
            baseline: &str,
        ) {
            let (selection, compact) = svc.contextual_selection(question, model).unwrap();
            for candidate in [false, true] {
                let selected = candidate.then_some(selection);
                let host = Host {
                    caller: Caller::Ask,
                    selection: selected,
                    tool: selection.0,
                    evidence: expected.into(),
                };
                let catalog = host.tools();
                let schema_bytes = json!(catalog.iter().map(|tool| json!({
                    "name":tool.name,"description":tool.description,"parameters":tool.parameters
                })).collect::<Vec<_>>())
                .to_string()
                .len();
                let mut turns = if candidate {
                    Vec::new()
                } else {
                    svc.conv.clone()
                };
                let prompt = if candidate {
                    nexus_ai::with_context(&compact, question)
                } else {
                    question.into()
                };
                let ship = if selection.0 == "fleet" {
                    if candidate {
                        assert!(prompt.contains("ship ID 2"));
                        Some("2")
                    } else {
                        assert!(turns.is_empty());
                        Some("5")
                    }
                } else {
                    assert!(if candidate {
                        prompt.contains("Gold") && prompt.contains("100")
                    } else {
                        turns.iter().any(|turn| matches!(turn, Turn::ToolResult { content, .. } if content.contains("Gold") && content.contains("100")))
                    });
                    None
                };
                let script = Script {
                    selection: selected,
                    request: selection.0,
                    rounds: Cell::new(0),
                    ship,
                    initial_bytes: Cell::new(0),
                };
                let answer = nexus_ai::ask(
                    &script,
                    nexus_ai::SYSTEM_PROMPT,
                    &host,
                    &mut turns,
                    prompt,
                    &AtomicBool::new(false),
                    Instant::now() + Duration::from_secs(5),
                    |_| {},
                )
                .unwrap();
                assert_eq!(answer.text, if candidate { expected } else { baseline });
                assert_eq!(script.rounds.get(), 2);
                println!(
                    "{} candidate={candidate}: {} tools, {schema_bytes} schema bytes, {} initial context bytes, 2 rounds, {}",
                    selection.0,
                    catalog.len(),
                    script.initial_bytes.get(),
                    answer.text
                );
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
                        ship: None,
                        initial_bytes: Cell::new(0),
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
                ship: None,
                initial_bytes: Cell::new(0),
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
