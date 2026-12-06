//! Bounded model work after native dispatch has declined a question.

use crate::{AiError, Usage};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskClass {
    Explanation,
    ToolReasoning,
    Planning,
}

impl TaskClass {
    pub fn is_income_objective(text: &str) -> bool {
        let text = text.to_lowercase().replace('’', "'").replace("don't", "do not");
        // A conjunction can join activity names. Only an explicit negation
        // starts a separate restriction clause here.
        let text = text.replace(" and do not ", "; do not ").replace(" and never ", "; never ");
        text.split([',', ';', '.', '\n', '!', '?']).any(|clause| {
            let words: Vec<_> = clause.split(|ch: char| !ch.is_ascii_alphanumeric())
                .filter(|word| !word.is_empty()).collect();
            let quantity = words.iter().position(|word| {
                matches!(*word, "most" | "maximize" | "maximise" | "maximum" | "best"
                    | "fastest" | "highest" | "more" | "profitable")
            }).or_else(|| words.windows(2).position(|pair| pair == ["as", "possible"]));
            let Some(quantity) = quantity else { return false };
            let income = words.iter().any(|word| {
                matches!(*word, "money" | "credits" | "income" | "profit" | "earnings")
            });
            income && !matches!(words.first(), Some(&("define" | "explain" | "reach")))
                && !words.windows(2).any(|pair| matches!(pair, ["how", "much"]))
                && !words[..quantity].iter().any(|word| matches!(*word, "not" | "never"))
        })
    }

    pub fn classify(question: &str) -> Self {
        let lower = question.trim().to_ascii_lowercase();
        let words: Vec<_> = lower.split(|ch: char| !ch.is_ascii_alphanumeric()).collect();
        let domains: &[&[&str]] = &[
            &["route", "travel", "jump", "colonia"],
            &["trade", "cargo", "market", "sell", "buy"],
            &["mining", "mine", "asteroid"],
            &["exploration", "exobiology", "survey", "scan"],
            &["engineering", "outfit", "materials", "build"],
            &["combat", "bounty", "fight"],
        ];
        let multiple_domains = domains.iter().filter(|domain| domain.iter().any(|word| words.contains(word))).nth(1).is_some();
        let planning = ["plan", "compare", "optimize", "strategy"].iter().any(|word| words.contains(word));
        if Self::is_income_objective(question) || lower.contains("step by step") || lower.contains("trade-offs") || multiple_domains && planning {
            Self::Planning
        } else if lower.len() <= 180 && !multiple_domains && !planning
            && (lower.starts_with("define ") || lower.starts_with("explain the term ")
                || lower.starts_with("what does ") && lower.trim_end_matches('?').ends_with(" mean"))
        {
            Self::Explanation
        } else {
            Self::ToolReasoning
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Explanation => "Short explanation",
            Self::ToolReasoning => "Tool reasoning",
            Self::Planning => "Cross-domain planning",
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct UsageLimits {
    pub question_requests: usize,
    pub question_tools: usize,
    pub session_requests: usize,
    pub session_tools: usize,
}

impl Default for UsageLimits {
    fn default() -> Self {
        Self {
            question_requests: crate::agent::MAX_ROUNDS,
            question_tools: crate::agent::MAX_TOOL_CALLS,
            session_requests: 60,
            session_tools: 80,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct QuestionPolicy {
    pub class: TaskClass,
    pub expanded: bool,
    pub requests: usize,
    pub tools: usize,
    pub context_bytes: usize,
    pub output_tokens: u32,
    pub history_questions: usize,
    pub limits: UsageLimits,
}

impl QuestionPolicy {
    pub fn new(class: TaskClass, allow_expanded: bool, limits: UsageLimits) -> Self {
        let expanded = class == TaskClass::Planning && allow_expanded;
        let (requests, tools, context_bytes, output_tokens, history_questions) = match (class, expanded) {
            (TaskClass::Explanation, _) => (2, 1, 12 * 1024, 768, 1),
            (_, true) => (crate::agent::MAX_ROUNDS, crate::agent::MAX_TOOL_CALLS, 80 * 1024, crate::agent::MAX_OUTPUT_TOKENS, 5),
            _ => (4, 5, 56 * 1024, 1536, 3),
        };
        Self {
            class, expanded, context_bytes, output_tokens, history_questions, limits,
            requests: requests.min(limits.question_requests),
            tools: tools.min(limits.question_tools),
        }
    }
}

/// Reservations persist across cleared conversations and provider changes until the app exits.
#[derive(Default)]
pub struct SessionUsage {
    requests: AtomicUsize,
    tools: AtomicUsize,
}

impl SessionUsage {
    pub fn counts(&self) -> (usize, usize) {
        (self.requests.load(Ordering::Relaxed), self.tools.load(Ordering::Relaxed))
    }

    pub(crate) fn check_request(&self, limits: UsageLimits) -> Result<(), AiError> {
        if self.requests.load(Ordering::Relaxed) >= limits.session_requests {
            return Err(AiError::Limit("session model requests"));
        }
        Ok(())
    }

    pub(crate) fn request(&self, limits: UsageLimits) -> Result<(), AiError> {
        reserve(&self.requests, limits.session_requests, "session model requests")
    }

    pub(crate) fn tool(&self, limits: UsageLimits) -> Result<(), AiError> {
        reserve(&self.tools, limits.session_tools, "session tool calls")
    }
}

fn reserve(used: &AtomicUsize, limit: usize, label: &'static str) -> Result<(), AiError> {
    used.try_update(Ordering::Relaxed, Ordering::Relaxed, |count| {
        (count < limit).then(|| count + 1)
    }).map(|_| ()).map_err(|_| AiError::Limit(label))
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct TokenRates {
    pub input_usd_per_million: f64,
    pub output_usd_per_million: f64,
}

impl TokenRates {
    pub fn estimate(self, usage: Usage) -> Option<f64> {
        if ![self.input_usd_per_million, self.output_usd_per_million].into_iter()
            .all(|rate| rate.is_finite() && rate > 0.0)
        {
            return None;
        }
        let cost = (self.input_usd_per_million * usage.input_tokens? as f64
            + self.output_usd_per_million * usage.output_tokens? as f64) / 1_000_000.0;
        cost.is_finite().then_some(cost)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ProviderConfig, ProviderKind};

    #[test]
    fn income_recognition_preserves_coordinated_activities() {
        for (text, expected) in [
            ("Maximize exploration and exobiology income.", true),
            ("Maximize income, do not do combat.", true),
            ("Maximize income through trading and mining.", true),
            ("I am in Colonia and need to make the most money possible.", true),
            ("Do not maximize income.", false),
            ("Do not maximize exploration and exobiology income.", false),
        ] {
            assert_eq!(TaskClass::is_income_objective(text), expected, "{text}");
        }
    }

    #[test]
    fn core08_policy_requires_explicit_expansion_and_known_reasoning_support() {
        let class = |question| TaskClass::classify(question);
        assert_eq!(class("What does mass lock mean?"), TaskClass::Explanation);
        assert_eq!(class("Where should I sell my cargo?"), TaskClass::ToolReasoning);
        assert_eq!(class("Compare mining and exobiology near Colonia"), TaskClass::Planning);
        let limits = UsageLimits::default();
        let short = QuestionPolicy::new(TaskClass::Explanation, true, limits);
        let standard = QuestionPolicy::new(TaskClass::Planning, false, limits);
        let expanded = QuestionPolicy::new(TaskClass::Planning, true, limits);
        assert!(!short.expanded && !standard.expanded && expanded.expanded);
        assert!(short.context_bytes < standard.context_bytes && standard.context_bytes < expanded.context_bytes);
        let openai = ProviderConfig::new(ProviderKind::OpenAi, String::new(), "gpt-5-mini".into());
        assert!(openai.tools_enabled());
        assert_eq!(openai.model_budget(short).reasoning_effort, Some("minimal"));
        assert_eq!(openai.model_budget(standard).reasoning_effort, Some("low"));
        assert_eq!(openai.model_budget(expanded).reasoning_effort, Some("medium"));
        let gemini = ProviderConfig::new(ProviderKind::Gemini, String::new(), "gemini-2.5-flash".into());
        assert_eq!(gemini.model_budget(short).reasoning_effort, Some("none"));
        let claude = ProviderConfig::new(ProviderKind::Claude, String::new(), "claude-haiku-5-5".into());
        assert_eq!(claude.model_budget(standard).reasoning_effort, Some("low"));
        assert_eq!(claude.model_budget(expanded).reasoning_effort, Some("medium"));
        let mut custom = ProviderConfig::new(ProviderKind::Custom, "https://example.invalid/v1".into(), "gpt-5-mini".into());
        assert!(!custom.tools_enabled());
        custom.confirmed_tool_support = true;
        assert!(custom.tools_enabled());
        assert_eq!(custom.model_budget(expanded).reasoning_effort, None);
        assert_eq!(custom.model_budget(expanded).output_tokens, expanded.output_tokens);
        assert!(!ProviderConfig::new(ProviderKind::Local, String::new(), String::new()).is_ready());
    }

    #[test]
    fn core08_cost_requires_configured_rates_and_reported_counts() {
        let rates = TokenRates { input_usd_per_million: 2.0, output_usd_per_million: 4.0 };
        let usage = Usage { input_tokens: Some(100), output_tokens: Some(50), ..Usage::default() };
        assert_eq!(rates.estimate(usage), Some(0.0004));
        assert_eq!(TokenRates::default().estimate(usage), None);
        assert_eq!(rates.estimate(Usage { output_tokens: None, ..usage }), None);
    }
}
