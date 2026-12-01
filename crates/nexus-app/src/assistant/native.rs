//! A conservative, whole-question dispatch for current commander facts.
use super::{AssistantService, Exchange, QuestionUsage};
use nexus_journal::Timestamp;
use nexus_model::Model;
use std::time::Instant;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Fact { Balance, System, Both }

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
        _ => None,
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

impl AssistantService {
    /// Return false only when the question belongs to the existing assistant path.
    pub(crate) fn dispatch_native(&mut self, question: &str, model: &Model, live: bool) -> bool {
        if question.len() > nexus_ai::agent::MAX_QUESTION_BYTES {
            return false;
        }
        let started = Instant::now();
        let Some(fact) = classify(question) else { return false };
        if self.busy() || self.draining() {
            return true;
        }
        let verified = self.scope.as_ref().is_some_and(|scope| scope.commander.matches(model))
            && model.verified_fid().is_some();
        let mut native_evidence = Vec::new();
        let answer = if verified {
            let Some(state) = model.active() else { return true };
            let session_start = model.journal_session_start().max(state.cmdr.last_login);
            let current = |at: Timestamp| live && state.game_running() && !state.at_main_menu && state.journal_login_in_session
                && !session_start.is_zero() && at >= session_start;
            let mut answers = Vec::new();
            if matches!(fact, Fact::Balance | Fact::Both) {
                let at = state.history.credit_observed_at;
                let fresh = current(at);
                let value = crate::widgets::credits(state.cmdr.credits);
                let answer = if state.history.credit_samples.is_empty() {
                    native_evidence.push("The journal has no recorded credit balance.".into());
                    "I don't have a recorded credit balance for you.".into()
                } else if let Some(transaction) = state.history.credit_adjusted_at {
                    native_evidence.push(format!(
                        "Calculated from the balance recorded in your journal at {}. The last applied transaction was recorded at {}.",
                        evidence_time(at), evidence_time(transaction),
                    ));
                    if fresh { format!("Your balance works out to {value}.") }
                    else { format!("Your last calculated balance was {value}.") }
                } else {
                    native_evidence.push(format!("Credit balance recorded directly in your journal at {}.", evidence_time(at)));
                    if fresh { format!("You have {value}.") }
                    else { format!("Your last recorded balance was {value}.") }
                };
                answers.push(answer);
            }
            if matches!(fact, Fact::System | Fact::Both) {
                let location = &state.location;
                let at = location.last_arrival;
                let answer = if location.system.is_empty() || at.is_zero() {
                    native_evidence.push("The journal has no recorded arrival or location.".into());
                    "I don't know your current system yet.".into()
                } else {
                    native_evidence.push(format!("System recorded in your journal at {}.", evidence_time(at)));
                    if current(at) && state.journal_arrival_in_session && !location.hyperspace {
                        format!("You're in {}.", location.system)
                    } else {
                        format!("You were last recorded in {}.", location.system)
                    }
                };
                answers.push(answer);
            }
            answers.join("\n\n")
        } else {
            "I need a verified commander in the selected journal to answer that.".into()
        };
        self.prepare_exchange();
        self.exchanges.push(Exchange {
            question: question.trim().into(),
            answer: Some(Ok(answer)),
            tools: Vec::new(),
            usage: Some(QuestionUsage {
                provider: None, model: None, tools_offered: Some(0), tools_invoked: 0,
                rounds: Vec::new(), elapsed: started.elapsed(),
            }),
            usage_open: false,
            native_evidence,
            stopped: false,
        });
        true
    }
}

fn evidence_time(at: Timestamp) -> String {
    format!("{} local time", at.to_local_string("%d %b %Y, %H:%M:%S"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::AiSettings;

    fn replay_line(model: &mut Model, line: &str) -> Timestamp {
        use nexus_journal::{Event, EventCtx, raw::scan_line};
        let (ts, name) = scan_line(line).unwrap();
        model.apply(&EventCtx { ts, name, line, live: false }, &Event::parse(name, line).unwrap(), &mut nexus_model::Alerts::disabled());
        ts
    }

    fn model_with_evidence(balance: Option<i64>, arrival: bool) -> Model {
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

    #[test]
    fn native_dispatch_freshness_across_main_menu_and_login() {
        let mut model = model_with_evidence(Some(1234567), true);
        let mut svc = AssistantService::default();
        let settings = AiSettings::default();
        let mut ask = |model: &Model| {
            svc.sync_scope(&settings, model);
            assert!(svc.dispatch_native("Credit balance and current system", model, true));
            svc.exchanges.last().unwrap().answer.as_ref().unwrap().as_ref().unwrap().clone()
        };

        let active = ask(&model);
        assert!(active.starts_with("You have 1,234,567 Cr."), "{active}");
        assert!(active.contains("\n\nYou're in Sol."), "{active}");

        replay_line(&mut model, r#"{"timestamp":"2026-01-02T10:02:00Z","event":"Music","MusicTrack":"MainMenu"}"#);
        assert!(model.active().unwrap().at_main_menu && model.active().unwrap().game_running());
        let menu = ask(&model);
        assert!(menu.starts_with("Your last recorded balance was 1,234,567 Cr."), "{menu}");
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

            assert!(svc.dispatch_native(question, &model, true));
            let exchange = svc.exchanges.last().unwrap();
            let answer = exchange.answer.as_ref().unwrap().as_ref().unwrap();
            let evidence = &exchange.native_evidence[0];
            assert_eq!(answer, step["expected"].as_str().unwrap());
            assert_eq!(evidence.starts_with("Calculated"), calculated, "{evidence}");
            assert!(evidence.contains(&evidence_time(absolute)), "{evidence}");
            assert!(evidence.contains(&evidence_time(ts)), "{evidence}");
            assert!(!answer.contains(&evidence_time(absolute)), "{answer}");

            assert!(svc.dispatch_native(question, &model, false));
            let stale = svc.exchanges.last().unwrap().answer.as_ref().unwrap().as_ref().unwrap();
            assert!(stale.starts_with(if calculated { "Your last calculated balance" } else { "Your last recorded balance" }), "{stale}");
        }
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
            let handled = svc.dispatch_native(case["question"].as_str().unwrap(), &model, state != "stale");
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
        assert!(svc.dispatch_native("Credit balance", &model, true));
        let line = r#"{"timestamp":"2026-01-02T11:00:00Z","event":"LoadGame","FID":"F2","Commander":"Other Fixture","Credits":9}"#;
        let (ts, name) = nexus_journal::raw::scan_line(line).unwrap();
        model.apply(&nexus_journal::EventCtx { ts, name, line, live: false },
            &nexus_journal::Event::parse(name, line).unwrap(), &mut nexus_model::Alerts::disabled());
        assert_eq!(model.verified_fid(), Some("F2"));
        assert!(svc.sync_scope(&settings, &model));
        assert!(svc.exchanges.is_empty());
        assert!(svc.dispatch_native("Credit balance and current system", &model, true));
        let answer = svc.exchanges[0].answer.as_ref().unwrap().as_ref().unwrap();
        assert!(answer.contains("You have 9 Cr.") && answer.contains("I don't know your current system yet."), "{answer}");
        assert!(!answer.contains("1,234,567") && !answer.contains("Sol"));
        assert!(svc.worker.is_none() && svc.exchanges[0].usage.as_ref().unwrap().rounds.is_empty());
    }
}
