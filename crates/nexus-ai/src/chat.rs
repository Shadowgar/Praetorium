//! Provider-neutral conversation types.

use serde_json::Value;

/// A tool the model may call: its name, what it does, and its JSON-schema parameters.
#[derive(Debug, Clone)]
pub struct ToolSpec {
    pub name: &'static str,
    pub description: &'static str,
    pub parameters: Value,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ToolCall {
    pub id: String,
    pub name: String,
    pub args: Value,
}

/// One entry of a conversation.
#[derive(Debug, Clone)]
pub enum Turn {
    User(String),
    /// A model reply. `raw` is the message exactly as the provider returned it and is resent
    /// verbatim: providers attach hidden reasoning/signature data that must come back unchanged.
    Assistant { text: String, calls: Vec<ToolCall>, raw: Value },
    /// An authoritative answer rendered by the host, with no provider or tool metadata.
    RenderedAnswer(String),
    ToolResult { call_id: String, name: String, content: String, is_error: bool },
}

/// Token counts reported by the provider.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Usage {
    pub input_tokens: Option<u64>,
    pub output_tokens: Option<u64>,
    /// Part of the input served from the provider's prompt cache (cheaper).
    pub cached_tokens: Option<u64>,
    /// Provider-reported reasoning, normally included in output tokens.
    pub reasoning_tokens: Option<u64>,
}

impl std::ops::AddAssign for Usage {
    fn add_assign(&mut self, o: Usage) {
        self.input_tokens = self.input_tokens.zip(o.input_tokens).and_then(|(a, b)| a.checked_add(b));
        self.output_tokens = self.output_tokens.zip(o.output_tokens).and_then(|(a, b)| a.checked_add(b));
        self.cached_tokens = self.cached_tokens.zip(o.cached_tokens).and_then(|(a, b)| a.checked_add(b));
        self.reasoning_tokens = self.reasoning_tokens.zip(o.reasoning_tokens).and_then(|(a, b)| a.checked_add(b));
    }
}

/// One model response.
#[derive(Debug, Clone)]
pub struct Reply {
    pub text: String,
    pub calls: Vec<ToolCall>,
    pub raw: Value,
    pub usage: Usage,
    /// The provider stopped at its output limit.
    pub truncated: bool,
}
