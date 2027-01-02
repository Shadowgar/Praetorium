//! Bounded model work after native dispatch has declined a question.

use crate::{AiError, Usage};
use serde::{Deserialize, Serialize};
use std::sync::{Mutex, atomic::{AtomicUsize, Ordering}};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskClass {
    Explanation,
    ToolReasoning,
    Planning,
}

/// Strip the speaker and addressee from a request, leaving its main verb.
/// Never search for a command inside a purpose clause or an advice question.
fn requested_action<'a>(words: &'a [&'a str]) -> &'a [&'a str] {
    let words = words.strip_prefix(&["please"]).unwrap_or(words);
    let action = match words {
        ["can" | "could" | "will" | "would", "you", rest @ ..] => rest,
        ["i", "would", "like", rest @ ..] | ["i'd", "like", rest @ ..]
        | ["i", "want" | "need", rest @ ..] => rest,
        ["i" | "i'm" | "i’m", ..] => {
            let Some(and) = words.iter().position(|w| *w == "and") else { return words };
            match &words[and+1..] {
                ["need" | "want", rest @ ..] => rest,
                _ => return words,
            }
        }
        _ => return words.strip_prefix(&["help", "me"]).unwrap_or(words),
    };
    let action = action.strip_prefix(&["please"]).unwrap_or(action);
    let action = action.strip_prefix(&["you", "to"]).or_else(|| action.strip_prefix(&["to"])).unwrap_or(action);
    let action = action.strip_prefix(&["help", "me"]).unwrap_or(action);
    action.strip_prefix(&["to"]).unwrap_or(action)
}

impl TaskClass {
    /// Chat needs a directive. The budget and explicit goal editor only need a topic.
    pub fn is_income_objective(text: &str) -> bool {
        let text = text.trim().trim_end_matches('?');
        if text.contains('?') || !Self::has_income_signal(text) { return false; }
        let lower = text.to_ascii_lowercase();
        let mut directive = false;
        for clause in lower.split([',', ';', '.', '!', '\n']) {
            let words: Vec<_> = clause.split_whitespace().collect();
            let action = requested_action(&words);
            if action.iter().any(|w| matches!(*w, "should" | "would" | "could" | "whether"
                | "why" | "what" | "which" | "how" | "compare" | "explain" | "if")) {
                return false;
            }
            if !Self::has_income_signal(clause) { continue; }
            if action.windows(2).any(|pair| matches!(pair, ["to", "maximize" | "maximise"])) {
                return false;
            }
            directive |= matches!(action, ["maximize" | "maximise" | "earn" | "make", ..])
                || (action.len() < words.len() && matches!(action, ["more", "money" | "credits" | "income", ..]));
        }
        directive
    }

    /// A request for a new draft is distinct from editing a saved record.
    pub fn requests_proposal(text: &str) -> bool {
        let lower = text.trim().trim_end_matches(['?', '.', '!']).to_ascii_lowercase();
        let words: Vec<_> = lower.split_whitespace().collect();
        let ["create" | "set" | "add" | "propose", rest @ ..] = requested_action(&words) else { return false };
        let rest = match rest { ["a" | "an", rest @ ..] => rest, _ => rest };
        matches!(rest.strip_prefix(&["new"]).unwrap_or(rest), ["goal" | "objective", ..])
    }

    pub fn has_income_signal(text: &str) -> bool {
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
        if Self::has_income_signal(question)
            || words.iter().any(|w| matches!(*w,"engineering" | "engineer" | "optimise" | "optimize"))
            || planning && words.iter().any(|w| matches!(*w,"fleet" | "ships" | "profit" | "income" | "routes" | "earnings" | "mission"))
            || lower.contains("step by step") || lower.contains("trade-offs") || multiple_domains && planning {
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

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UsageLimits {
    pub question_requests: usize,
    pub question_tools: usize,
    pub session_requests: usize,
    pub session_tools: usize,
    pub session_spend_usd: Option<f64>,
}

impl Default for UsageLimits {
    fn default() -> Self {
        Self {
            question_requests: crate::agent::MAX_ROUNDS,
            question_tools: crate::agent::MAX_TOOL_CALLS,
            session_requests: 60,
            session_tools: 80,
            session_spend_usd: None,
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
    hosted: bool,
    rates: Option<TokenRates>,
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
            class, expanded, context_bytes, output_tokens, history_questions, limits, hosted: false, rates: None,
            requests: requests.min(limits.question_requests),
            tools: tools.min(limits.question_tools),
        }
    }
    pub fn with_pricing(mut self, hosted: bool, rates: Option<TokenRates>) -> Self {
        self.hosted = hosted;
        self.rates = rates;
        self
    }

    pub(crate) fn is_hosted(self) -> bool {
        self.hosted
    }
}

/// Reservations persist across cleared conversations and provider changes until the app exits.
#[derive(Default)]
pub struct SessionUsage {
    requests: AtomicUsize,
    tools: AtomicUsize,
    spending: Mutex<Ledger>,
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

    pub fn snapshot(&self) -> SessionSnapshot {
        let (attempts, tools) = self.counts();
        let ledger = self.spending.lock().unwrap_or_else(|err| err.into_inner());
        SessionSnapshot {
            attempts, tools, finished: ledger.finished, unavailable: ledger.unavailable, failed: ledger.failed,
            tokens: ledger.tokens, coverage: ledger.coverage,
            estimated_usd: (ledger.priced > 0).then_some(ledger.estimated),
            reserved_usd: ledger.outstanding + ledger.unreconciled,
            unpriced_hosted: ledger.unpriced + ledger.outstanding_unpriced,
        }
    }

    pub(crate) fn request(&self, policy: QuestionPolicy, payload_bytes: usize) -> Result<Attempt<'_>, AiError> {
        // Conservative estimate for the request envelope. Use flat input rates even for cached tokens.
        let reserve_usd = policy.hosted.then(|| policy.rates?.estimate(Usage {
            input_tokens: Some(payload_bytes.saturating_add(1024) as u64),
            output_tokens: Some(u64::from(policy.output_tokens)),
            ..Usage::default()
        })).flatten();
        let mut ledger = self.spending.lock().unwrap_or_else(|err| err.into_inner());
        if policy.hosted && let Some(limit) = policy.limits.session_spend_usd {
            if !limit.is_finite() || limit <= 0.0 {
                return Err(AiError::SpendLimit);
            }
            let amount = reserve_usd.ok_or(AiError::MissingRates)?;
            if ledger.unpriced > 0 || ledger.outstanding_unpriced > 0 {
                return Err(AiError::UnpricedSession);
            }
            if ledger.estimated + ledger.unreconciled + ledger.outstanding + amount > limit {
                return Err(AiError::SpendLimit);
            }
        }
        reserve(&self.requests, policy.limits.session_requests, "session model requests")?;
        if let Some(amount) = reserve_usd {
            ledger.outstanding += amount;
        } else if policy.hosted {
            ledger.outstanding_unpriced += 1;
        }
        Ok(Attempt { session: self, policy, reserved: reserve_usd, settled: false })
    }

    pub(crate) fn tool(&self, limits: UsageLimits) -> Result<(), AiError> {
        reserve(&self.tools, limits.session_tools, "session tool calls")
    }
}

#[derive(Default)]
struct Ledger {
    tokens: [u64; 4],
    coverage: [usize; 4],
    finished: usize,
    unavailable: usize,
    failed: usize,
    priced: usize,
    estimated: f64,
    unreconciled: f64,
    outstanding: f64,
    unpriced: usize,
    outstanding_unpriced: usize,
}

pub struct SessionSnapshot {
    pub attempts: usize,
    pub tools: usize,
    pub finished: usize,
    /// Attempts without a reported input/output pair.
    pub unavailable: usize,
    pub failed: usize,
    /// Input, cached input, output and reasoning, in order.
    pub tokens: [u64; 4],
    pub coverage: [usize; 4],
    pub estimated_usd: Option<f64>,
    pub reserved_usd: f64,
    pub unpriced_hosted: usize,
}

pub(crate) struct Attempt<'a> {
    session: &'a SessionUsage,
    policy: QuestionPolicy,
    reserved: Option<f64>,
    settled: bool,
}

impl Attempt<'_> {
    pub(crate) fn finish(&mut self, usage: Usage, price_matches: Option<bool>, failed: bool) {
        let mut ledger = self.session.spending.lock().unwrap_or_else(|err| err.into_inner());
        ledger.finished += 1;
        ledger.failed += usize::from(failed);
        ledger.unavailable += usize::from(usage.input_tokens.is_none() || usage.output_tokens.is_none());
        for (index, value) in [usage.input_tokens, usage.cached_tokens, usage.output_tokens, usage.reasoning_tokens].into_iter().enumerate() {
            if let Some(value) = value {
                ledger.tokens[index] = ledger.tokens[index].saturating_add(value);
                ledger.coverage[index] += 1;
            }
        }
        if self.policy.hosted {
            if let Some(amount) = self.reserved {
                ledger.outstanding = (ledger.outstanding - amount).max(0.0);
            } else {
                ledger.outstanding_unpriced -= 1;
            }
            let estimate = (price_matches == Some(true)).then(|| self.policy.rates?.estimate(usage)).flatten();
            if let Some(cost) = estimate {
                ledger.estimated += cost;
                ledger.priced += 1;
            } else {
                if let Some(amount) = self.reserved {
                    ledger.unreconciled += amount;
                }
                if price_matches == Some(false) || self.reserved.is_none() {
                    ledger.unpriced += 1;
                }
            }
        }
        self.settled = true;
    }
}

impl Drop for Attempt<'_> {
    fn drop(&mut self) {
        if !self.settled {
            self.finish(Usage::default(), None, true);
        }
    }
}

fn reserve(used: &AtomicUsize, limit: usize, label: &'static str) -> Result<(), AiError> {
    used.try_update(Ordering::Relaxed, Ordering::Relaxed, |count| {
        (count < limit).then(|| count + 1)
    }).map(|_| ()).map_err(|_| AiError::Limit(label))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TokenRates {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cached_usd_per_million: Option<f64>,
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
        // Both detail counters are subsets. Missing cache coverage is charged conservatively.
        let cached = usage.cached_tokens.unwrap_or(0);
        let fresh = usage.input_tokens?.checked_sub(cached)?;
        let discount = self.cached_usd_per_million.unwrap_or(self.input_usd_per_million);
        if !discount.is_finite() || !(0.0..=self.input_usd_per_million).contains(&discount)
            || usage.reasoning_tokens.unwrap_or(0) > usage.output_tokens? { return None; }
        let cost = (self.input_usd_per_million * fresh as f64 + discount * cached as f64
            + self.output_usd_per_million * usage.output_tokens? as f64) / 1_000_000.0;
        cost.is_finite().then_some(cost)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ProviderConfig, ProviderKind};

    #[test]
    fn hosted_budget_reserves_outstanding_and_incomplete_requests() {
        let session = SessionUsage::default();
        let rates = TokenRates { cached_usd_per_million: None, input_usd_per_million: 5.0, output_usd_per_million: 10.0 };
        let mut policy = QuestionPolicy::new(TaskClass::Explanation, false, UsageLimits {
            session_spend_usd: Some(0.020), ..UsageLimits::default()
        }).with_pricing(true, Some(rates));
        let outstanding = session.request(policy, 1000).expect("one request fits");
        assert!(session.request(policy, 1000).is_err());
        assert!(session.snapshot().reserved_usd > 0.0);
        drop(outstanding);
        let failed = session.snapshot();
        assert_eq!((failed.attempts, failed.failed, failed.unavailable), (1, 1, 1));
        assert!(failed.estimated_usd.is_none());
        assert!(session.request(policy, 1000).is_err(), "unreported spend retains its allowance");
        policy.limits.session_spend_usd = Some(0.050);
        let mut next = session.request(policy, 1000).unwrap();
        next.finish(Usage {
            input_tokens: Some(800), cached_tokens: Some(300), output_tokens: Some(100), reasoning_tokens: None,
        }, Some(true), false);
        let final_usage = session.snapshot();
        assert_eq!(final_usage.tokens, [800, 300, 100, 0]);
        assert_eq!(final_usage.coverage, [1, 1, 1, 0]);
        assert_eq!(final_usage.estimated_usd, Some(0.005));
    }

    #[test]
    fn income_recognition_preserves_coordinated_activities() {
        for (text, expected) in [
            ("Maximize exploration and exobiology income.", true),
            ("Maximize income, do not do combat.", true),
            ("Maximize income through trading and mining.", true),
            ("I am in Colonia and need to make the most money possible.", true),
            ("I want to map a planet to maximize my income", false),
            ("Maximize my income and explain the alternatives", false),
            ("Can you help me make a plan to maximize income?", false),
            ("Should I maximize income", false),
            ("Could you help me decide which planets to map to maximize income?", false),
            ("Can you tell me how to maximize my income?", false),
            ("Can you maximize my income? Should I map here?", false),
            ("Would you please help me earn as many credits as possible?", true),
            ("What is the most profitable way to earn credits?", false),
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
        for model in ["gpt-5.4-mini", "gpt-5.4-mini-2026-03-17"] {
            let provider = ProviderConfig::new(ProviderKind::OpenAi, String::new(), model.into());
            assert!(provider.tools_enabled());
            assert_eq!(provider.model_budget(standard).reasoning_effort, Some("medium"));
            assert_eq!(provider.model_budget(standard).output_tokens, standard.output_tokens);
        }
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
    fn mini_cache_and_reasoning_are_subsets() {
        let rates = TokenRates { cached_usd_per_million: Some(0.075), input_usd_per_million: 0.75, output_usd_per_million: 4.50 };
        let usage = Usage { input_tokens: Some(1000), cached_tokens: Some(800), output_tokens: Some(200), reasoning_tokens: Some(150) };
        assert_eq!(rates.estimate(usage), Some(0.00111));
        assert_eq!(rates.estimate(Usage {cached_tokens:Some(1001), ..usage}), None);
        let config = crate::ProviderConfig::new(crate::ProviderKind::OpenAi, String::new(), "gpt-5.4-mini".into());
        for (q, effort) in [("Where am I?", "low"), ("Compare my fleet for profit","medium"), ("Engineer my FSD","medium")] {
            let policy = QuestionPolicy::new(TaskClass::classify(q), false, UsageLimits::default());
            assert_eq!(config.model_budget(policy).reasoning_effort, Some(effort));
        }
    }

    #[test]
    fn core08_cost_requires_configured_rates_and_reported_counts() {
        let rates = TokenRates { cached_usd_per_million: None, input_usd_per_million: 2.0, output_usd_per_million: 4.0 };
        let usage = Usage { input_tokens: Some(100), output_tokens: Some(50), ..Usage::default() };
        assert_eq!(rates.estimate(usage), Some(0.0004));
        assert_eq!(TokenRates::default().estimate(usage), None);
        assert_eq!(rates.estimate(Usage { output_tokens: None, ..usage }), None);
    }
}
