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
        let answer = if verified {
            let Some(state) = model.active() else { return true };
            let session_start = model.journal_session_start().max(state.cmdr.last_login);
            let current = |at: Timestamp| live && state.game_running() && state.journal_login_in_session
                && !session_start.is_zero() && at >= session_start;
            let balance = || {
                if state.history.credit_samples.is_empty() {
                    return "Credit balance is unknown. No balance has been recorded.".into();
                }
                let at = state.history.credit_observed_at;
                let value = format!("{} Cr", state.cmdr.credits);
                describe("Credit balance", &value, at, current(at))
            };
            let system = || {
                let location = &state.location;
                if location.system.is_empty() || location.last_arrival.is_zero() {
                    return "Current system is unknown. No arrival or location has been recorded.".into();
                }
                describe("System", &location.system, location.last_arrival, current(location.last_arrival) && state.journal_arrival_in_session && !location.hyperspace)
            };
            match fact {
                Fact::Balance => balance(),
                Fact::System => system(),
                Fact::Both => format!("{}\n\n{}", balance(), system()),
            }
        } else {
            "Current commander information is unavailable. Ask needs a verified commander in the selected journal.".into()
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
            stopped: false,
        });
        true
    }
}

fn describe(label: &str, value: &str, at: Timestamp, current: bool) -> String {
    let time = at.to_local_string("%d %b %Y, %H:%M:%S");
    if current {
        format!("{label}: {value} (evidence from {time} local time).")
    } else {
        format!("Last recorded {label_lower}: {value} ({time} local time). Current value is unconfirmed.", label_lower = label.to_lowercase())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::AiSettings;

    fn model_with_evidence(balance: Option<i64>, arrival: bool) -> Model {
        use nexus_journal::{Event, EventCtx, raw::scan_line};
        let mut model = Model::default();
        let mut alerts = nexus_model::Alerts::disabled();
        let mut replay = |line: &str| {
            let (ts, name) = scan_line(line).unwrap();
            model.apply(&EventCtx { ts, name, line, live: false }, &Event::parse(name, line).unwrap(), &mut alerts);
        };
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
                if answer.contains("Credit balance:") {
                    assert!(answer.contains(&balance_at), "{id}: {answer}");
                    assert_eq!(state.history.credit_samples.len(), 1);
                    assert_eq!(state.history.credit_observed_at, state.cmdr.last_login);
                }
                if answer.contains("System:") {
                    assert!(answer.contains(&arrival_at), "{id}: {answer}");
                }
            }
            if state == "scope" {
                assert!(!answer.contains("Sol") && !answer.contains("1234567"), "{id}");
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
        assert!(answer.contains("Credit balance: 9 Cr") && answer.contains("Current system is unknown"), "{answer}");
        assert!(!answer.contains("1234567") && !answer.contains("Sol"));
        assert!(svc.worker.is_none() && svc.exchanges[0].usage.as_ref().unwrap().rounds.is_empty());
    }
}
