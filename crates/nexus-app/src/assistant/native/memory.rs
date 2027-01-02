//! Whole-question grammar for local memory. Stored text never becomes an Ask prompt.
use super::{evidence_time, ordinal};
use crate::objectives::plan::PlanInput;
use crate::objectives::retrieval::{
    Evidence, EvidenceId, LookupResult, MemoryRetrieval, SearchTarget, record_id,
};
use crate::objectives::{Author, MAX_TITLE, Memory, NoteKind, validate_text};
use crate::objectives::assessment::{AssessmentEvidence, AssessmentResult, Selection, assess};
use std::fmt::Write;

use SearchTarget::{NoteKind as NotesOf, Objectives, ObjectivesAndNotes as All};

#[derive(Default)]
pub(in crate::assistant) struct Anchor {
    revision: i64,
    displayed: Vec<EvidenceId>,
}

pub(super) enum Intent<'a> {
    Active,
    AssessActive,
    Lookup(SearchTarget, Lookup<'a>),
    Reference(Option<usize>, SearchTarget),
    Unsupported,
}

pub(super) enum Lookup<'a> {
    List,
    Name(&'a str),
    Topic(&'a str),
    Id(EvidenceId),
}

fn take<'a>(input: &mut &'a str) -> &'a str {
    let (word, rest) = input.split_once(char::is_whitespace).unwrap_or((input, ""));
    *input = rest.trim_start();
    word
}

fn eat(input: &mut &str, choices: &[&str]) -> bool {
    let mut rest = *input;
    let word = take(&mut rest);
    if choices
        .iter()
        .any(|choice| word.eq_ignore_ascii_case(choice))
    {
        *input = rest;
        true
    } else {
        false
    }
}

fn category(word: &str) -> Option<SearchTarget> {
    match word.to_ascii_lowercase().as_str() {
        "objective" | "objectives" => Some(Objectives),
        "preference" | "preferences" => Some(NotesOf(NoteKind::Preference)),
        "decision" | "decisions" => Some(NotesOf(NoteKind::Decision)),
        _ => None,
    }
}

fn id_prefix(word: &str) -> bool {
    word.split_once(':').is_some_and(|(kind, _)| {
        kind.eq_ignore_ascii_case("objective") || kind.eq_ignore_ascii_case("note")
    })
}

fn reference(mut input: &str) -> Option<Intent<'_>> {
    let word = take(&mut input).to_ascii_lowercase();
    let position = match word.as_str() {
        "it" if input.is_empty() => None,
        "this" | "that" => None,
        "the" => Some(ordinal(&take(&mut input).to_ascii_lowercase())?),
        word => Some(ordinal(word)?),
    };
    eat(&mut input, &["one"]);
    if input.is_empty() {
        Some(Intent::Reference(position, All))
    } else {
        Some(Intent::Reference(position, category(input)?))
    }
}

fn literal(text: &str) -> Option<&str> {
    for (open, close) in [('"', '"'), ('“', '”')] {
        if let Some(text) = text.strip_prefix(open) {
            return text
                .strip_suffix(close)
                .filter(|inner| !inner.contains(close));
        }
    }
    (!text.contains(['"', '“', '”', '?', '!', ';', ',', '.', ':', '\r', '\n'])
        && !text
            .split(|ch: char| !ch.is_alphanumeric() && ch != '\'' && ch != '’')
            .any(|word| {
                matches!(
                    word.to_ascii_lowercase().as_str(),
                    "and"
                        | "or"
                        | "but"
                        | "then"
                        | "also"
                        | "except"
                        | "excluding"
                        | "exclude"
                        | "not"
                        | "never"
                        | "without"
                        | "don't"
                        | "don’t"
                        | "didn't"
                        | "didn’t"
                        | "before"
                        | "after"
                        | "previous"
                        | "previously"
                        | "prior"
                        | "yesterday"
                        | "historical"
                        | "history"
                        | "past"
                        | "last"
                        | "used"
                        | "was"
                        | "were"
                        | "save"
                        | "set"
                        | "add"
                        | "delete"
                        | "remove"
                        | "forget"
                        | "edit"
                        | "update"
                        | "change"
                        | "create"
                        | "replace"
                        | "send"
                        | "share"
                        | "recommend"
                        | "should"
                        | "compare"
                        | "explain"
                        | "tell"
                        | "show"
                        | "list"
                        | "find"
                        | "what"
                        | "how"
                        | "where"
                        | "which"
                        | "when"
                )
            }))
    .then_some(text)
}

pub(super) fn parse(
    question: &str,
    after_memory: bool,
    local_followup: bool,
) -> Option<Intent<'_>> {
    let question = question.trim();
    let question = question
        .strip_suffix(['?', '.', '!'])
        .unwrap_or(question)
        .trim_end();
    let mut body = question;
    eat(&mut body, &["please", "please,"]);
    if let Some(intent) = read(body, local_followup) {
        return Some(intent);
    }

    // Reject an unparsed local-memory request instead of passing its references to a provider.
    let words: Vec<_> = body
        .split(|c: char| !c.is_alphanumeric() && !matches!(c, ':' | '\'' | '’'))
        .filter(|word| !word.is_empty())
        .map(str::to_ascii_lowercase)
        .collect();
    let has = |tokens: &[&str]| words.iter().any(|word| tokens.contains(&word.as_str()));
    // A compound gameplay request can contain "my", "objective" or "this"
    // without referring to saved memory. Keep private references local.
    let private = words.iter().any(|word| id_prefix(word)) || has(&[
        "memory", "notes", "note", "saved", "stored", "remember", "recall", "preferences",
        "preference", "decision", "decisions", "previous", "prior", "earlier", "delete",
        "forget", "history", "objectives", "named", "called", "former", "above",
    ]);
    let explicit = nexus_ai::budget::TaskClass::requests_proposal(body);
    let domain = has(&["mining", "mine", "tritium", "deliver", "engineer", "engineers",
        "engineering", "blueprint", "blueprints", "materials", "distributor", "exobiology", "exploration"]);
    let independent = has(&["plan", "research", "mission", "upgrade", "unlock", "compare", "fit", "maximize"])
        && !has(&["that", "those", "it", "them", "save", "edit", "change", "update", "replace"])
        && (!after_memory || !has(&["this", "these", "other", "their", "its"])
            && !words.iter().any(|word| ordinal(word).is_some()));
    if !private && (crate::objectives::goal::work_order(body).is_some() || domain && (explicit || independent)) {
        return None;
    }
    let refers = has(&[
        "it", "its", "them", "their", "these", "those", "this", "that", "above", "former",
        "latter", "other", "earlier", "previous", "prior",
    ]) || words.iter().any(|word| ordinal(word).is_some());
    let memory_category = words.iter().any(|word| category(word).is_some());
    let local = has(&[
        "saved", "stored", "local", "memory", "remember", "recall", "named", "called",
    ]);
    let write_or_history = (has(&["add", "create", "set"])
        && !nexus_ai::budget::TaskClass::requests_proposal(body)) || has(&[
        "save",
        "forget",
        "delete",
        "edit",
        "update",
        "change",
        "remove",
        "history",
        "previous",
        "yesterday",
        "was",
        "were",
        "not",
        "don't",
        "don’t",
    ]);
    let detail = matches!(
        words.first().map(String::as_str),
        Some("details" | "more" | "expand" | "elaborate" | "repeat" | "continue" | "summarize")
    ) || matches!(words.as_slice(), [tell, me, more, ..] if tell == "tell" && me == "me" && more == "more")
        || matches!(words.as_slice(), [what, about, ..] if what == "what" && about == "about");
    let mixed = has(&["my"]) && !has(&["active"]) && has(&["and", "or", "but", "then"]);
    (words.iter().any(|word| id_prefix(word))
        || memory_category && (local || refers || write_or_history || mixed)
        || words.first().is_some_and(|word| word == "remember")
        || has(&["remember", "recall"]) && has(&["you"])
        || (after_memory && (refers || detail) || local_followup && detail && refers)
            && (local || memory_category || !super::gameplay(body)))
        .then_some(Intent::Unsupported)
}

fn read(mut input: &str, local_followup: bool) -> Option<Intent<'_>> {
    if let Some(id) = record_id(input) {
        return Some(Intent::Lookup(All, Lookup::Id(id)));
    }
    let original = input;
    let recall = if eat(&mut input, &["what"])
        && eat(&mut input, &["do"])
        && eat(&mut input, &["you"])
        && eat(&mut input, &["remember", "recall"])
        && eat(&mut input, &["about"])
    {
        true
    } else {
        input = original;
        false
    };
    let command = if recall || eat(&mut input, &["show", "list", "find"]) {
        eat(&mut input, &["me"]);
        true
    } else if eat(&mut input, &["look"]) {
        if !eat(&mut input, &["up"]) {
            return None;
        }
        true
    } else if eat(&mut input, &["tell"]) {
        if !eat(&mut input, &["me"]) {
            return None;
        }
        if eat(&mut input, &["more"]) && input.is_empty() && local_followup {
            return Some(Intent::Reference(None, All));
        }
        if !eat(&mut input, &["about"]) {
            return None;
        }
        true
    } else if eat(&mut input, &["details"]) {
        if !eat(&mut input, &["about", "on", "for"]) {
            return None;
        }
        true
    } else if eat(&mut input, &["what", "which", "what's", "what’s"]) {
        eat(&mut input, &["about", "is", "are"]);
        true
    } else {
        false
    };
    if command
        && let Some(intent @ Intent::Reference(_, target)) = reference(input)
        && (local_followup || target != All)
    {
        return Some(intent);
    }
    if command && let Some(id) = record_id(input) {
        return Some(Intent::Lookup(All, Lookup::Id(id)));
    }
    let owned = eat(&mut input, &["my", "the"]);
    let saved = eat(&mut input, &["saved", "stored", "local"]);
    if command {
        let mut tail = input;
        if eat(&mut tail, &["active"]) {
            if !eat(&mut tail, &["objective"]) {
                return None;
            }
            if tail.is_empty() {
                return Some(Intent::Active);
            }
            return assessment_topic(tail)
                .is_some_and(str::is_empty)
                .then_some(Intent::AssessActive);
        }
        if let Some(mut tail) = assessment_topic(input)
            && eat(&mut tail, &["for", "of", "on"])
        {
            eat(&mut tail, &["my", "the"]);
            if active_objective(tail).is_some_and(str::is_empty) {
                return Some(Intent::AssessActive);
            }
        }
    }
    let mut tail = input;
    let target = category(take(&mut tail));
    if let Some(target) = target.filter(|_| command || saved) {
        if eat(&mut tail, &["have"])
            && !(eat(&mut tail, &["i"]) && eat(&mut tail, &["saved", "stored"]))
        {
            return Some(Intent::Unsupported);
        }
        if let Some(id) = record_id(tail) {
            return Some(Intent::Lookup(target, Lookup::Id(id)));
        }
        if tail.is_empty() && (saved || owned || command) {
            return Some(Intent::Lookup(target, Lookup::List));
        }
        if eat(&mut tail, &["named", "called"]) {
            return Some(literal(tail).map_or(Intent::Unsupported, |name| {
                Intent::Lookup(target, Lookup::Name(name))
            }));
        }
        if eat(&mut tail, &["about", "on", "for"])
            || eat(&mut tail, &["related"]) && eat(&mut tail, &["to"])
        {
            return Some(literal(tail).map_or(Intent::Unsupported, |topic| {
                Intent::Lookup(target, Lookup::Topic(topic))
            }));
        }
        return (saved || recall).then_some(Intent::Unsupported);
    }
    if recall {
        return Some(Intent::Lookup(All, Lookup::Topic(literal(input)?)));
    }
    None
}

fn active_objective(mut input: &str) -> Option<&str> {
    (eat(&mut input, &["active"]) && eat(&mut input, &["objective"])).then_some(input)
}

fn assessment_topic(mut input: &str) -> Option<&str> {
    (eat(&mut input, &["assessment", "progress", "plan", "outcome", "results"])
        || eat(&mut input, &["mission"]) && eat(&mut input, &["outcome", "results"])
        || eat(&mut input, &["next"]) && eat(&mut input, &["step"]))
    .then_some(input)
}

pub(super) fn answer(
    intent: Intent<'_>,
    previous: Option<&Anchor>,
    verified: bool,
    snapshot: Option<(&Memory, i64)>,
    gameplay: AssessmentEvidence<'_>,
) -> (String, Vec<String>, Anchor) {
    let mut anchor = Anchor::default();
    let mut evidence = Vec::new();
    let answer = if matches!(intent, Intent::Unsupported) {
        "That request isn’t supported by local memory lookup. Ask for current saved records by topic, name or record ID. For a follow-up, use a displayed record ID or position.".into()
    } else if !verified {
        "I need a verified commander in the selected journal to read local memory.".into()
    } else if matches!(intent, Intent::AssessActive) {
        show_assessment(assess(snapshot, Selection::Active, gameplay), snapshot.map(|(memory, _)| memory), gameplay, &mut anchor, &mut evidence)
    } else if let Some((memory, revision)) = snapshot {
        anchor.revision = revision;
        let retrieval = MemoryRetrieval::local(Some(memory), gameplay.game());
        resolve(intent, previous, &retrieval, &mut anchor, &mut evidence)
    } else if matches!(intent, Intent::Active) {
        "I can't verify your active objective from local records yet.".into()
    } else {
        "Local memory is unavailable. Try again when your saved records are ready.".into()
    };
    (answer, evidence, anchor)
}

fn show_assessment(
    result: AssessmentResult<'_>,
    memory: Option<&crate::objectives::Memory>,
    gameplay: AssessmentEvidence<'_>,
    anchor: &mut Anchor,
    evidence: &mut Vec<String>,
) -> String {
    let AssessmentResult::Assessed(assessment) = result else {
        return result.missing_message().unwrap_or_default().into();
    };
    let objective = assessment.objective;
    let id = EvidenceId::Objective(objective.id);
    anchor.revision = assessment.revision;
    anchor.displayed.push(id);
    let author = match objective.author {
        Author::Commander => "objective saved by the commander",
        Author::Model => "model proposal accepted by the commander",
    };
    evidence.push(format!("Local memory, {id} · {author} · revision {}.", assessment.revision));
    if let Some(source) = assessment.evidence_source() {
        let time = assessment.progress.as_ref().and_then(|progress| progress.recorded.observed_at)
            .map_or_else(|| "No evidence timestamp recorded".into(), evidence_time);
        evidence.push(format!("{source} · {time}"));
    } else {
        evidence.push("No matching progress evidence is available.".into());
    }
    let mut answer = format!(
        "{} ({id}) · {}\n{}\n{}",
        inline(&objective.draft.title),
        objective.status.label(),
        objective.draft.criterion.summary(),
        assessment.progress_text(),
    );
    if let Some(tracked) = assessment.tracked_balance_text() {
        let _ = write!(answer, "\n{tracked}");
    }
    if let Some((_, at)) = assessment.balance.and_then(|balance| balance.tracked) {
        evidence.push(format!("Last transaction applied to the tracked estimate · {}", evidence_time(at)));
    }
    if let Some(freshness) = assessment.balance_freshness_text() {
        let _ = write!(answer, "\n{freshness}");
    }
    if let Some(estimate) = assessment.estimate_text() {
        let _ = write!(answer, "\n{estimate}");
    }
    if !objective.draft.description.trim().is_empty() {
        let _ = write!(answer, "\nPurpose\n{}", objective.draft.description);
    }
    if !objective.draft.constraints.trim().is_empty() {
        let _ = write!(answer, "\nYour conditions\n{}", objective.draft.constraints);
    }
    if let Some(summary) = assessment.checklist_summary() {
        let _ = write!(answer, "\n{summary}");
    }
    if let Some(lines) = memory.filter(|m| m.has_current_mission(objective.id)).and_then(|memory| memory.mission_lines(objective.id)) {
        let _ = write!(answer, "\nAccepted mission\n{}", lines.join("\n"));
        if let Some(memory) = memory {
            if let Some(line) = crate::objectives::executive::DecisionContext::recovery_line(memory, assessment.revision, gameplay) {
                let _ = write!(answer, "\n{line}");
            }
        }
    }
    if memory.is_none_or(|m| !m.has_current_mission(objective.id)) && let Some(mission) = PlanInput::mission_for(&assessment, gameplay) {
        let _ = write!(answer, "\nMission plan\n{}", mission.summary());
        for action in mission.action_lines() {
            let _ = write!(answer, "\n{action}");
        }
        for option in mission.options() {
            let _ = write!(answer, "\n\n{option}");
        }
    } else if memory.is_none_or(|m| !m.has_current_mission(objective.id)) {
        let _ = write!(answer, "\nNext step · {}", assessment.next_text());
    }
    if assessment.guidance.is_some() && let Some(notice) = assessment.evidence_notice() {
        let _ = write!(answer, "\nEvidence update · {notice}");
    }
    if let Some(notice) = assessment.guidance.as_ref().and_then(|guidance| guidance.evidence_notice()) {
        let _ = write!(answer, "\nJournal evidence · {notice}");
    }
    answer
}

fn resolve(
    intent: Intent<'_>,
    previous: Option<&Anchor>,
    retrieval: &MemoryRetrieval,
    anchor: &mut Anchor,
    evidence: &mut Vec<String>,
) -> String {
    match intent {
        Intent::AssessActive => unreachable!("handled before retrieval"),
        Intent::Active => {
            return match retrieval.active() {
                LookupResult::Found(objective) => {
                    let entry = Evidence::Objective(objective);
                    anchor.displayed.push(entry.id());
                    evidence.push(provenance(entry));
                    format!(
                        "Your active objective is {} ({}).",
                        inline(&objective.title),
                        entry.id()
                    )
                }
                LookupResult::NoMatch => "You have no active objective in local records.".into(),
                _ => "I can't verify your active objective from local records yet.".into(),
            };
        }
        Intent::Reference(position, target) => {
            let Some(previous) = previous.filter(|previous| !previous.displayed.is_empty()) else {
                return "Look up a saved record first, or ask for its record ID.".into();
            };
            let id = match position {
                Some(position) => previous.displayed.get(position - 1),
                None if previous.displayed.len() == 1 => previous.displayed.first(),
                None => return "Which saved record did you mean? Use its displayed position or record ID.".into(),
            };
            let Some(&id) = id else {
                return "No saved record was displayed at that position.".into();
            };
            if previous.revision != anchor.revision {
                return if matches!(retrieval.record(id, All), LookupResult::NoMatch) {
                    "That displayed record is no longer in your saved memory.".into()
                } else {
                    "Saved memory changed since that answer. Look up the record again or ask for its record ID.".into()
                };
            }
            return match retrieval.record(id, target) {
                LookupResult::NoMatch
                    if matches!(retrieval.record(id, All), LookupResult::Found(_)) =>
                {
                    "The record at that position has a different type. Use its displayed record ID."
                        .into()
                }
                LookupResult::NoMatch => {
                    "That displayed record is no longer in your saved memory.".into()
                }
                result => show_record(result, anchor, evidence),
            };
        }
        Intent::Lookup(target, lookup) => {
            let result = match lookup {
                Lookup::Id(id) => {
                    return show_record(retrieval.record(id, target), anchor, evidence);
                }
                Lookup::List => retrieval.list(target, None),
                Lookup::Name(text) | Lookup::Topic(text) => {
                    if let Err(reason) = validate_text(text, MAX_TITLE, true) {
                        return reason;
                    }
                    match lookup {
                        Lookup::Name(_) => retrieval.list(target, Some(text)),
                        _ => match retrieval.search(text, target) {
                            Ok(result) => result,
                            Err(reason) => return reason,
                        },
                    }
                }
            };
            let (ranked, ambiguous) = match result {
                LookupResult::Found(ranked) => (ranked, false),
                LookupResult::Ambiguous(ranked) => (ranked, true),
                LookupResult::NoMatch => return "No saved records match that lookup.".into(),
                LookupResult::Unavailable => return "Local memory is unavailable.".into(),
            };
            if !ambiguous
                && !ranked.truncated
                && let [entry] = ranked.hits.as_slice()
            {
                return show_record(LookupResult::Found(*entry), anchor, evidence);
            }
            let mut answer = if ambiguous {
                "More than one saved record matches that name. Use a record ID or position."
                    .to_owned()
            } else {
                "Saved matches".to_owned()
            };
            for (index, entry) in ranked.hits.into_iter().enumerate() {
                let (label, text) = match entry {
                    Evidence::Objective(objective) => ("Objective", inline(&objective.title)),
                    Evidence::Note(note) => (note.kind.label(), preview(&note.text)),
                };
                let _ = write!(answer, "\n{}. {label} ({}) — {text}", index + 1, entry.id());
                anchor.displayed.push(entry.id());
                evidence.push(provenance(entry));
            }
            if ranked.truncated {
                answer.push_str("\nMore matches are available. Narrow your lookup to see others.");
            }
            answer
        }
        Intent::Unsupported => {
            unreachable!("unsupported requests are handled before reading memory")
        }
    }
}

fn show_record(
    result: LookupResult<Evidence<'_>>,
    anchor: &mut Anchor,
    evidence: &mut Vec<String>,
) -> String {
    let entry = match result {
        LookupResult::Found(entry) => entry,
        LookupResult::NoMatch => return "No matching saved record with that ID.".into(),
        LookupResult::Unavailable => return "Local memory is unavailable.".into(),
        LookupResult::Ambiguous(()) => unreachable!("typed IDs are unique in a validated snapshot"),
    };
    anchor.displayed.push(entry.id());
    evidence.push(provenance(entry));
    let id = entry.id();
    match entry {
        Evidence::Note(note) => format!("{} ({id}) — {}", note.kind.label(), note.text),
        Evidence::Objective(objective) => {
            let mut answer = format!(
                "{} ({id}) — {}\nGoal — {}",
                inline(&objective.title),
                objective.status.label(),
                objective.criterion.summary()
            );
            if !objective.description.trim().is_empty() {
                let _ = write!(answer, "\n{}", objective.description);
            }
            if !objective.constraints.trim().is_empty() {
                let _ = write!(answer, "\nConstraints — {}", objective.constraints);
            }
            if let Some(progress) = &objective.progress {
                let criterion = &objective.criterion;
                let label = match criterion {
                    crate::objectives::Criterion::CreditBalance(_) => "Saved game-confirmed balance",
                    crate::objectives::Criterion::Manual(_) => "Commander-reported progress",
                    _ => "Recorded progress",
                };
                if let crate::objectives::Criterion::Destination(place) = criterion {
                    let result = if progress.confirmed == 0 { "was elsewhere" } else { "matched the target" };
                    let _ = write!(answer, "\nRecorded arrival {result} · {place}.");
                } else {
                    let _ = write!(answer, "\n{label} · {} of {}", criterion.amount(progress.confirmed), criterion.amount(criterion.target()));
                }
                if let Some(estimate) = progress.estimate {
                    let _ = write!(answer, "\nUnsold sample estimate · {}", criterion.amount(estimate));
                }
                let mut source = format!("Progress for {id} — {}", progress.source.label());
                if let Some(at) = progress.observed_at {
                    let _ = write!(source, " at {}", evidence_time(at));
                }
                evidence.push(source);
            } else {
                let _ = write!(
                    answer,
                    "\n{}",
                    objective
                        .progress_unavailable_reason
                        .unwrap_or("Progress unavailable in local records.")
                );
            }
            answer
        }
    }
}

fn provenance(entry: Evidence<'_>) -> String {
    let source = match entry {
        Evidence::Objective(objective) if objective.author == Author::Model => {
            "model proposal accepted by the commander"
        }
        Evidence::Objective(_) => "objective saved by the commander",
        Evidence::Note(_) => "note saved by the commander",
    };
    format!("Local memory, {} — {source}.", entry.id())
}

fn inline(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn preview(text: &str) -> String {
    let text = inline(text);
    match text.char_indices().nth(120) {
        Some((end, _)) => format!("{}…", &text[..end]),
        None => text,
    }
}
