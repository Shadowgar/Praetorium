//! In-memory presentation data for native workspaces and future renderers.
//! Producers project existing decisions and evidence. Renderers choose widgets.

use crate::objectives::Id;
use nexus_journal::Timestamp;

pub(crate) mod project;

#[derive(Default)]
pub(crate) struct Presentation {
    pub snapshots: Vec<crate::assistant::Snapshot>,
    pub blocks: Vec<Block>,
    pub follow_ups: Vec<String>,
}

impl Presentation {
    /// Text is the readable equivalent when a producer cannot supply supported blocks.
    pub fn content<'a>(&'a self, text: &'a str, format: TextFormat) -> Content<'a> {
        if self.blocks.is_empty() {
            Content::Fallback { text, format }
        } else {
            Content::Blocks(&self.blocks)
        }
    }

    pub fn suggest(&mut self, questions: &[&str]) {
        self.follow_ups = questions.iter().map(|question| (*question).into()).collect();
    }
}

pub(crate) enum Content<'a> {
    Blocks(&'a [Block]),
    Fallback { text: &'a str, format: TextFormat },
}

#[derive(Clone, Copy)]
pub(crate) enum TextFormat {
    Plain,
    Markdown,
    Metric,
}

pub(crate) enum Block {
    Text { text: String, format: TextFormat },
    Card { title: String, body: Vec<Block> },
    Recommendation(Recommendation),
    Table(Table),
    CreditHistory(Vec<(Timestamp, i64)>),
    Image(ImageRef),
    Timeline(Vec<TimelineStep>),
    Evidence(Evidence),
    Action(Action),
}

impl Block {
    pub fn text(text: impl Into<String>) -> Self {
        Self::Text { text: text.into(), format: TextFormat::Plain }
    }
}

pub(crate) struct Recommendation {
    pub title: String,
    pub text: String,
}

pub(crate) struct Table {
    pub headings: [&'static str; 3],
    pub rows: Vec<[String; 3]>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MediaSubject {
    Ship,
    BodyClass,
    StationClass,
}

pub(crate) struct ImageRef {
    pub subject: MediaSubject,
    pub journal_key: String,
    pub alt: String,
}

#[derive(Clone, Copy)]
pub(crate) enum StepState {
    Completed,
    Current,
    Pending,
    Blocked,
}

pub(crate) struct TimelineStep {
    pub title: &'static str,
    pub state: StepState,
    pub evidence: Vec<String>,
}

pub(crate) struct Evidence {
    pub source: String,
    pub observed_at: Option<Timestamp>,
}

/// The host resolves these against current context. Display text cannot authorize an action.
#[derive(Clone, Copy)]
pub(crate) enum Action {
    OpenObjective(Id),
}
