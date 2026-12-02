//! Read-only retrieval over one already-scoped memory snapshot.
use super::{
    Author, Criterion, Id, MAX_TITLE, Memory, NoteKind, Objective, Outcome, Progress, Status,
    validate_text,
};
use nexus_model::GameState;
use serde::Serialize;
use std::collections::BTreeSet;

const MAX_HITS: usize = 3;

#[derive(Serialize)]
pub(crate) struct ObjectiveEvidence {
    pub id: Id,
    pub title: String,
    pub description: String,
    pub constraints: String,
    pub(crate) author: Author,
    pub(crate) status: Status,
    pub(crate) criterion: Criterion,
    pub(crate) progress: Option<Progress>,
    evidence_status: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) progress_unavailable_reason: Option<&'static str>,
}

impl ObjectiveEvidence {
    fn new(objective: &Objective, game: Option<&GameState>) -> Self {
        let progress = objective.current_progress(game);
        Self {
            id: objective.id,
            title: objective.draft.title.clone(),
            description: objective.draft.description.clone(),
            constraints: objective.draft.constraints.clone(),
            author: objective.author,
            status: objective.status,
            criterion: objective.draft.criterion.clone(),
            evidence_status: if progress.is_some() {
                "available"
            } else {
                "unavailable"
            },
            progress_unavailable_reason: (progress.is_none() && objective.tracks_current_arrival())
                .then_some(Objective::ARRIVAL_UNAVAILABLE),
            progress,
        }
    }
}

#[derive(Serialize)]
pub(crate) struct NoteEvidence {
    pub id: Id,
    pub kind: NoteKind,
    pub text: String,
    source: &'static str,
}

pub(crate) enum LookupResult<T, A = ()> {
    Found(T),
    Ambiguous(A),
    NoMatch,
    Unavailable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum EvidenceId {
    Objective(Id),
    Note(Id),
}

impl std::fmt::Display for EvidenceId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Objective(id) => write!(f, "objective:{id}"),
            Self::Note(id) => write!(f, "note:{id}"),
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Evidence<'a> {
    Objective(&'a ObjectiveEvidence),
    Note(&'a NoteEvidence),
}

impl<'a> Evidence<'a> {
    pub(crate) fn id(self) -> EvidenceId {
        match self {
            Self::Objective(objective) => EvidenceId::Objective(objective.id),
            Self::Note(note) => EvidenceId::Note(note.id),
        }
    }

    fn name(self) -> &'a str {
        match self {
            Self::Objective(objective) => &objective.title,
            Self::Note(note) => &note.text,
        }
    }

    fn rank(self, query: &Query) -> Option<Rank> {
        match self {
            Self::Objective(objective) => {
                let title = words(&objective.title);
                let exact = if objective.title.to_lowercase() == query.literal {
                    3
                } else if title == query.words && !title.is_empty() {
                    2
                } else if !title.is_empty()
                    && query
                        .words
                        .windows(title.len())
                        .any(|window| window == title)
                {
                    1
                } else {
                    0
                };
                let description = words(&objective.description);
                let constraints = words(&objective.constraints);
                let destination = match &objective.criterion {
                    Criterion::Destination(place) => words(place),
                    _ => Vec::new(),
                };
                query.rank(
                    exact,
                    &[
                        (&title, 4),
                        (&destination, 4),
                        (&constraints, 3),
                        (&description, 2),
                    ],
                )
            }
            Self::Note(note) => query.rank(0, &[(&words(&note.text), 3)]),
        }
    }
}

pub(crate) struct RankedEvidence<'a> {
    pub hits: Vec<Evidence<'a>>,
    pub truncated: bool,
}

pub(crate) type SearchResult<'a> = LookupResult<RankedEvidence<'a>, RankedEvidence<'a>>;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum SearchTarget {
    ObjectivesAndNotes,
    Objectives,
    Notes,
    NoteKind(NoteKind),
}

#[derive(Default)]
pub(crate) struct MemoryRetrieval {
    unavailable: Option<&'static str>,
    active: Option<Id>,
    objectives: Vec<ObjectiveEvidence>,
    notes: Vec<NoteEvidence>,
}

impl MemoryRetrieval {
    pub(crate) fn local(memory: Option<&Memory>, game: Option<&GameState>) -> Self {
        match memory {
            Some(memory) => Self::project(memory, game, false),
            None => Self::unavailable("storage_not_ready"),
        }
    }

    // The caller must authorize objective sharing for this commander, source and destination.
    pub(super) fn external(memory: &Memory, game: Option<&GameState>) -> Self {
        Self::project(memory, game, true)
    }

    fn project(memory: &Memory, game: Option<&GameState>, shared_only: bool) -> Self {
        Self {
            unavailable: None,
            active: memory.active,
            objectives: memory
                .objectives
                .iter()
                .map(|objective| ObjectiveEvidence::new(objective, game))
                .collect(),
            notes: memory
                .notes
                .iter()
                .filter(|note| !shared_only || note.share_with_ask)
                .map(|note| NoteEvidence {
                    id: note.id,
                    kind: note.kind,
                    text: note.text.clone(),
                    source: "commander",
                })
                .collect(),
        }
    }

    pub(super) fn unavailable(reason: &'static str) -> Self {
        Self {
            unavailable: Some(reason),
            ..Self::default()
        }
    }

    pub(super) fn unavailable_reason(&self) -> Option<&'static str> {
        self.unavailable
    }

    pub(crate) fn active(&self) -> LookupResult<&ObjectiveEvidence> {
        if self.unavailable.is_some() {
            return LookupResult::Unavailable;
        }
        match self.active {
            None => LookupResult::NoMatch,
            Some(id) => self
                .objectives
                .iter()
                .find(|objective| objective.id == id)
                .map_or(LookupResult::Unavailable, LookupResult::Found),
        }
    }

    pub(super) fn title(&self, title: &str) -> LookupResult<&ObjectiveEvidence> {
        if self.unavailable.is_some() {
            return LookupResult::Unavailable;
        }
        let mut matches = self
            .objectives
            .iter()
            .filter(|objective| objective.title.eq_ignore_ascii_case(title.trim()));
        match (matches.next(), matches.next()) {
            (Some(_), Some(_)) => LookupResult::Ambiguous(()),
            (Some(objective), None) => LookupResult::Found(objective),
            _ => LookupResult::NoMatch,
        }
    }

    fn candidates(&self, target: SearchTarget) -> impl Iterator<Item = Evidence<'_>> {
        self.objectives
            .iter()
            .filter(move |_| {
                matches!(
                    target,
                    SearchTarget::ObjectivesAndNotes | SearchTarget::Objectives
                )
            })
            .map(Evidence::Objective)
            .chain(
                self.notes
                    .iter()
                    .filter(move |note| match target {
                        SearchTarget::Objectives => false,
                        SearchTarget::NoteKind(kind) => note.kind == kind,
                        _ => true,
                    })
                    .map(Evidence::Note),
            )
    }

    pub(crate) fn record(
        &self,
        id: EvidenceId,
        target: SearchTarget,
    ) -> LookupResult<Evidence<'_>> {
        if self.unavailable.is_some() {
            return LookupResult::Unavailable;
        }
        self.candidates(target)
            .find(|entry| entry.id() == id)
            .map_or(LookupResult::NoMatch, LookupResult::Found)
    }

    pub(crate) fn list(&self, target: SearchTarget, name: Option<&str>) -> SearchResult<'_> {
        if self.unavailable.is_some() {
            return LookupResult::Unavailable;
        }
        let mut hits: Vec<_> = self
            .candidates(target)
            .filter(|entry| name.is_none_or(|name| entry.name().eq_ignore_ascii_case(name)))
            .collect();
        hits.sort_unstable_by_key(|entry| entry.id());
        let ambiguous = name.is_some() && hits.len() > 1;
        let truncated = hits.len() > MAX_HITS;
        hits.truncate(MAX_HITS);
        let result = RankedEvidence { hits, truncated };
        if result.hits.is_empty() {
            LookupResult::NoMatch
        } else if ambiguous {
            LookupResult::Ambiguous(result)
        } else {
            LookupResult::Found(result)
        }
    }

    pub(crate) fn search(&self, text: &str, target: SearchTarget) -> Outcome<SearchResult<'_>> {
        validate_text(text, MAX_TITLE, true)?;
        if self.unavailable.is_some() {
            return Ok(LookupResult::Unavailable);
        }
        if let Some(id) = record_id(text) {
            return Ok(self
                .candidates(target)
                .find(|entry| entry.id() == id)
                .map_or(LookupResult::NoMatch, |entry| {
                    LookupResult::Found(RankedEvidence {
                        hits: vec![entry],
                        truncated: false,
                    })
                }));
        }
        let query = Query::new(text);
        let mut ranked: Vec<_> = self
            .candidates(target)
            .filter_map(|entry| Some((entry.rank(&query)?, entry)))
            .collect();
        // Stable IDs break ties without suggesting recency or supersession.
        ranked.sort_unstable_by_key(|(rank, entry)| (std::cmp::Reverse(*rank), entry.id()));
        let Some((best, _)) = ranked.first() else {
            return Ok(LookupResult::NoMatch);
        };
        let exact = best.exact;
        let ambiguous = exact > 0 && ranked.get(1).is_some_and(|(rank, _)| rank.exact == exact);
        if ambiguous {
            ranked.retain(|(rank, _)| rank.exact == exact);
        }
        let result = RankedEvidence {
            truncated: ranked.len() > MAX_HITS,
            hits: ranked
                .into_iter()
                .take(MAX_HITS)
                .map(|(_, entry)| entry)
                .collect(),
        };
        Ok(if ambiguous {
            LookupResult::Ambiguous(result)
        } else {
            LookupResult::Found(result)
        })
    }
}

pub(crate) fn record_id(text: &str) -> Option<EvidenceId> {
    let (kind, id) = text.trim().split_once(':')?;
    let id = id.parse().ok()?;
    if kind.eq_ignore_ascii_case("objective") {
        Some(EvidenceId::Objective(id))
    } else if kind.eq_ignore_ascii_case("note") {
        Some(EvidenceId::Note(id))
    } else {
        None
    }
}

fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .collect()
}

struct Query {
    literal: String,
    words: Vec<String>,
    terms: BTreeSet<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Rank {
    exact: u8,
    coverage: usize,
    weight: usize,
}

impl Query {
    fn new(text: &str) -> Self {
        let words = words(text);
        let terms = words
            .iter()
            .filter(|word| {
                !matches!(
                    word.as_str(),
                    "a" | "an"
                        | "and"
                        | "are"
                        | "about"
                        | "did"
                        | "do"
                        | "does"
                        | "for"
                        | "i"
                        | "in"
                        | "is"
                        | "me"
                        | "my"
                        | "of"
                        | "on"
                        | "or"
                        | "s"
                        | "should"
                        | "the"
                        | "to"
                        | "was"
                        | "we"
                        | "what"
                        | "where"
                        | "which"
                        | "with"
                )
            })
            .cloned()
            .collect();
        Self {
            literal: text.trim().to_lowercase(),
            words,
            terms,
        }
    }

    fn rank(&self, exact: u8, fields: &[(&[String], usize)]) -> Option<Rank> {
        let mut coverage = 0;
        let mut weight = 0;
        for term in &self.terms {
            if let Some(strongest) = fields
                .iter()
                .filter(|(words, _)| words.contains(term))
                .map(|(_, weight)| weight)
                .max()
            {
                coverage += 1;
                weight += strongest;
            }
        }
        // Match at least half the distinct terms, and require two when the query has two or more.
        let required = self.terms.len().div_ceil(2).max(2).min(self.terms.len());
        (exact > 0 || required > 0 && coverage >= required).then_some(Rank {
            exact,
            coverage,
            weight,
        })
    }
}
