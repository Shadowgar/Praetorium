use crate::objectives::assessment::{AssessmentResult, Selection};
use crate::objectives::plan::{Fact, PlanInput, PlanProposal, PlanState, PrerequisiteState};
use crate::objectives::{
    Author, Command, Criterion, Draft, HistoryKind, Id, MAX_STEPS, MAX_TEXT, MAX_TITLE, Memory,
    Note, NoteKind, Objective, ObjectiveOffer, ObjectiveService, Status, Step,
};
use egui::Ui;
use nexus_model::Model;

#[derive(Default)]
pub struct ObjectiveUi {
    selected: Option<Id>,
    plan: Option<PlanProposal>,
    plan_expired: bool,
    editor: Option<Editor>,
    note: Option<Note>,
    report: String,
    confirm: Option<Confirm>,
    saving_editor: bool,
    saving_note: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Confirm {
    Delete(Id),
    DeleteNote(Id),
    DeleteProposal(Id),
    ResetMemory,
    ResetScope,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Metric {
    Credit,
    Survey,
    Exobiology,
    Travel,
    Manual,
}

impl Metric {
    const ALL: [Self; 5] = [
        Self::Credit,
        Self::Survey,
        Self::Exobiology,
        Self::Travel,
        Self::Manual,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Credit => "Credit balance",
            Self::Survey => "Exploration surveys",
            Self::Exobiology => "Exobiology earnings",
            Self::Travel => "Travel destination",
            Self::Manual => "Manual progress",
        }
    }

    fn target_label(self) -> &'static str {
        match self {
            Self::Credit => "Target credit balance (Cr)",
            Self::Survey => "Target number of fully surveyed systems",
            Self::Exobiology => "Target earnings (Cr)",
            Self::Travel => "Destination system name",
            Self::Manual => "Target total",
        }
    }

    fn help(self) -> &'static str {
        match self {
            Self::Credit => "Uses the last credit balance recorded by the game.",
            Self::Survey => {
                "Counts systems in your journals where the Full Spectrum System Scanner found all bodies."
            }
            Self::Exobiology => {
                "Adds up recorded Vista Genomics sales. Unsold samples are shown separately as an estimate."
            }
            Self::Travel => {
                "Checks whether your latest recorded arrival this session was in the named system."
            }
            Self::Manual => {
                "You enter the total so far in your own units, such as practice flights completed."
            }
        }
    }
}

struct Editor {
    id: Option<Id>,
    draft: Draft,
    metric: Metric,
    target: String,
    error: Option<String>,
}

impl Editor {
    fn new(id: Option<Id>, draft: Draft) -> Self {
        let (metric, target) = match &draft.criterion {
            Criterion::CreditBalance(n) => (Metric::Credit, n.to_string()),
            Criterion::ScannedSystems(n) => (Metric::Survey, n.to_string()),
            Criterion::ExobiologyEarnings(n) => (Metric::Exobiology, n.to_string()),
            Criterion::Destination(place) => (Metric::Travel, place.clone()),
            Criterion::Manual(n) => (Metric::Manual, n.to_string()),
        };
        Self {
            id,
            draft,
            metric,
            target,
            error: None,
        }
    }

    fn command(&self) -> Result<Command, String> {
        let mut draft = self.draft.clone();
        draft.title = draft.title.trim().into();
        draft.criterion = if self.metric == Metric::Travel {
            Criterion::Destination(self.target.trim().into())
        } else {
            let target = self
                .target
                .trim()
                .parse()
                .map_err(|_| "Enter a positive whole number.")?;
            match self.metric {
                Metric::Credit => Criterion::CreditBalance(target),
                Metric::Survey => Criterion::ScannedSystems(target),
                Metric::Exobiology => Criterion::ExobiologyEarnings(target),
                Metric::Manual => Criterion::Manual(target),
                Metric::Travel => unreachable!(),
            }
        };
        draft.validate()?;
        Ok(match self.id {
            Some(id) => Command::Edit(id, draft),
            None => Command::Create(draft),
        })
    }

    fn show(&mut self, ui: &mut Ui) -> Option<Command> {
        ui.heading(if self.id.is_some() {
            "Edit objective"
        } else {
            "New objective"
        });
        ui.label("Title");
        ui.add(egui::TextEdit::singleline(&mut self.draft.title).char_limit(MAX_TITLE));
        ui.label("Description (optional)");
        ui.add(
            egui::TextEdit::multiline(&mut self.draft.description)
                .desired_rows(2)
                .char_limit(MAX_TEXT),
        );
        ui.label("Limits or conditions (optional)");
        ui.add(
            egui::TextEdit::multiline(&mut self.draft.constraints)
                .desired_rows(2)
                .char_limit(MAX_TEXT),
        );
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.label("Objective type");
            egui::ComboBox::from_id_salt("objective_metric")
                .selected_text(self.metric.label())
                .show_ui(ui, |ui| {
                    for metric in Metric::ALL {
                        if ui
                            .selectable_value(&mut self.metric, metric, metric.label())
                            .clicked()
                        {
                            self.target.clear();
                        }
                    }
                });
        });
        ui.label(self.metric.help());
        ui.horizontal_wrapped(|ui| {
            ui.label(self.metric.target_label());
            ui.add(egui::TextEdit::singleline(&mut self.target).char_limit(MAX_TITLE));
        });
        ui.add_space(8.0);
        if !self.draft.steps.is_empty() {
            ui.strong("Checklist");
        }
        let mut remove = None;
        for (index, step) in self.draft.steps.iter_mut().enumerate() {
            ui.push_id(index, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut step.done, "Done");
                    ui.checkbox(&mut step.milestone, "Milestone")
                        .on_hover_text("Mark this step as an important checkpoint.");
                    ui.label("Step");
                    ui.add(egui::TextEdit::singleline(&mut step.text).char_limit(MAX_TITLE));
                    if ui.small_button("Remove").clicked() {
                        remove = Some(index);
                    }
                });
            });
        }
        if let Some(index) = remove {
            self.draft.steps.remove(index);
        }
        if ui
            .add_enabled(
                self.draft.steps.len() < MAX_STEPS,
                egui::Button::new("Add checklist step"),
            )
            .clicked()
        {
            self.draft.steps.push(Step {
                text: String::new(),
                milestone: false,
                done: false,
            });
        }
        if let Some(error) = &self.error {
            ui.label(error);
        }
        if ui.button("Save objective").clicked() {
            match self.command() {
                Ok(command) => {
                    self.error = None;
                    return Some(command);
                }
                Err(error) => self.error = Some(error),
            }
        }
        None
    }
}

pub enum Action {
    Write(Command),
    Reload,
}

pub fn show(
    ui: &mut Ui,
    state: &mut ObjectiveUi,
    service: &ObjectiveService,
    model: &Model,
    live: bool,
) -> Option<Action> {
    let bound = service.is_bound(model);
    if let Some(message) = service.issue() {
        let reload = crate::widgets::card(ui, "Objective storage", |ui| {
            ui.label(message);
            bound && crate::widgets::button(ui, "Reload objectives and notes").clicked()
        });
        if reload {
            return Some(Action::Reload);
        }
    } else if let Some(message) = service.read_only_notice() {
        crate::widgets::card(ui, "Objective storage", |ui| {
            ui.label(message);
        });
    }
    if !bound {
        state.plan = None;
        state.plan_expired = false;
        ui.label(
            "Choose your Elite Dangerous journal folder and load your commander to use Objectives.",
        );
        return None;
    }
    if service.busy() {
        ui.label("Loading or saving objectives and notes…");
    } else {
        if service.issue().is_none() {
            if state.saving_editor {
                state.editor = None;
            }
            if state.saving_note {
                state.note = None;
            }
        }
        state.saving_editor = false;
        state.saving_note = false;
    }
    ui.add_enabled_ui(!service.busy(), |ui| {
        if let Some(memory) = service.memory(model) {
            return show_memory(
                ui,
                state,
                memory,
                service.plan_input(model, live),
                service.read_only_notice().is_none(),
            )
            .map(Action::Write);
        }
        state.plan = None;
        state.plan_expired = false;
        if service.damaged()
            && ui
                .collapsing("Manage saved data", |ui| {
                    confirmation(
                        ui,
                        &mut state.confirm,
                        Confirm::ResetScope,
                        "Reset damaged objectives and notes",
                    )
                })
                .body_returned
                .unwrap_or_default()
        {
            return Some(Action::Write(Command::ResetScope));
        }
        None
    })
    .inner
}

fn show_memory(
    ui: &mut Ui,
    state: &mut ObjectiveUi,
    memory: &Memory,
    plan_input: Option<PlanInput<'_>>,
    editable: bool,
) -> Option<Command> {
    ui.label("Create a goal, then select it below to record or review progress. Choose one active objective for Ask to find.");
    ui.add_space(8.0);
    let initial = state.selected.filter(|id| memory.objective(*id).is_some());
    state.selected = initial
        .or(memory.active)
        .or_else(|| memory.objectives.first().map(|objective| objective.id));
    if let Some(active) = memory.active.and_then(|id| memory.objective(id)) {
        if ui
            .link(format!("Active objective — {}", active.draft.title))
            .clicked()
        {
            state.selected = Some(active.id);
            state.editor = None;
        }
    } else {
        ui.label("No active objective selected.");
    }
    ui.horizontal_wrapped(|ui| {
        if editable && ui.button("New objective").clicked() {
            state.editor = Some(Editor::new(None, Draft::default()));
        }
        if !memory.objectives.is_empty() {
            ui.label("View objective");
            let selected = state.selected.and_then(|id| memory.objective(id));
            egui::ComboBox::from_id_salt("saved_objectives")
                .selected_text(selected.map_or("Choose an objective", |objective| {
                    objective.draft.title.as_str()
                }))
                .show_ui(ui, |ui| {
                    for objective in &memory.objectives {
                        let status = if Some(objective.id) == memory.active {
                            "Active"
                        } else {
                            objective.status.label()
                        };
                        ui.selectable_value(
                            &mut state.selected,
                            Some(objective.id),
                            format!("{} · {status}", objective.draft.title),
                        );
                    }
                });
        }
    });
    if state.selected != initial {
        state.report.clear();
        state.confirm = None;
        state.plan = None;
        state.plan_expired = false;
    }
    ui.add_space(8.0);
    if let Some(editor) = &mut state.editor {
        if ui.button("Close editor").clicked() {
            state.editor = None;
        } else if let Some(command) = editor.show(ui) {
            state.saving_editor = true;
            return Some(command);
        }
    } else if let Some(objective) = state.selected.and_then(|id| memory.objective(id)) {
        if let Some(command) = show_objective(
            ui,
            state,
            objective,
            Some(objective.id) == memory.active,
            plan_input,
            editable,
        ) {
            return Some(command);
        }
    } else if editable {
        ui.label("Create an objective to track your next goal.");
    } else {
        ui.label("No saved objectives.");
    }
    ui.separator();
    if let Some(command) = ui
        .collapsing("Contextual memory", |ui| show_notes(ui, state, memory, editable))
        .body_returned
        .flatten()
    {
        return Some(command);
    }
    if editable {
        return ui.collapsing("Manage saved data", |ui| manage_memory(ui, state, memory))
            .body_returned
            .flatten();
    }
    None
}

fn show_objective(
    ui: &mut Ui,
    state: &mut ObjectiveUi,
    objective: &Objective,
    active: bool,
    plan_input: Option<PlanInput<'_>>,
    editable: bool,
) -> Option<Command> {
    let id = objective.id;
    ui.heading(&objective.draft.title);
    let author = match objective.author {
        Author::Commander => "Created by you",
        Author::Model => "Accepted Ask proposal",
    };
    let status = if active {
        "Active objective"
    } else {
        objective.status.label()
    };
    ui.label(format!("{status} · {author}"));
    draft_details(ui, &objective.draft);
    ui.add_space(8.0);
    let assessment = plan_input.map_or(AssessmentResult::Unavailable, |input| {
        input.assess(Selection::Selected(id))
    });
    if let AssessmentResult::Assessed(assessment) = assessment {
        crate::widgets::card(ui, "Next step", |ui| {
            ui.label(assessment.next_text());
            ui.label(assessment.progress_text());
            if let Some(progress) = &assessment.progress {
                let target = assessment.objective.draft.criterion.target();
                let fraction = progress.recorded.confirmed.min(target) as f32 / target as f32;
                ui.add(egui::ProgressBar::new(fraction));
                if let Some(source) = assessment.evidence_source() {
                    evidence(ui, source, progress.recorded.observed_at);
                }
            }
            if let Some(estimate) = assessment.estimate_text() {
                ui.label(estimate);
            }
            if let Some(summary) = assessment.checklist_summary() {
                ui.label(summary);
            }
        });
    } else if let Some(message) = assessment.missing_message() {
        ui.label(message);
    }
    show_plan_preview(ui, state, id, plan_input);
    for step in &objective.draft.steps {
        ui.label(format!(
            "{} · {} · {}",
            if step.milestone {
                "Milestone"
            } else {
                "Subtask"
            },
            if step.done { "Marked done" } else { "Open" },
            step.text
        ));
    }
    if editable && objective.status == Status::Running
        && matches!(objective.draft.criterion, Criterion::Manual(_))
    {
        ui.add_space(8.0);
        ui.label("Enter your total so far. If you recorded 2 and completed one more, enter 3.");
        let command = ui
            .horizontal_wrapped(|ui| {
                ui.label("Total completed");
                ui.add(egui::TextEdit::singleline(&mut state.report).char_limit(20));
                let value = state.report.trim().parse().ok();
                if ui
                    .add_enabled(value.is_some(), egui::Button::new("Record progress"))
                    .clicked()
                {
                    return value.map(|value| Command::Report(id, value));
                }
                None
            })
            .inner;
        if command.is_some() {
            return command;
        }
    }
    if editable {
        ui.add_space(8.0);
        let command = ui
            .horizontal_wrapped(|ui| {
                if ui.button("Edit").clicked() {
                    state.editor = Some(Editor::new(Some(id), objective.draft.clone()));
                }
                if objective.status == Status::Running {
                    if !active
                        && ui
                            .button("Set active")
                            .on_hover_text(
                                "Make this the default objective when you ask about your active goal.",
                            )
                            .clicked()
                    {
                        return Some(Command::Select(id));
                    }
                    if ui.button("Pause").clicked() {
                        return Some(Command::SetStatus(id, Status::Paused));
                    }
                } else if objective.status == Status::Paused && ui.button("Resume").clicked() {
                    return Some(Command::SetStatus(id, Status::Running));
                }
                if objective.status != Status::Completed && ui.button("Complete").clicked() {
                    return Some(Command::SetStatus(id, Status::Completed));
                }
                None
            })
            .inner;
        if command.is_some() {
            return command;
        }
    }
    ui.collapsing("Objective history", |ui| {
        if objective.history.is_empty() {
            ui.label("No history yet.");
        }
        for entry in objective.history.iter().rev() {
            ui.label(format!(
                "{} · {}",
                local_time(entry.at),
                entry.change.label()
            ))
            .on_hover_text(format!("Recorded at {} (UTC)", entry.at.to_iso()));
            if let HistoryKind::Progress(progress) = &entry.change {
                if let Some(at) = progress.observed_at {
                    ui.label(format!("Evidence from {}", local_time(at)))
                        .on_hover_text(format!("Original evidence time {} (UTC)", at.to_iso()));
                }
                if let Some(estimate) = progress.estimate {
                    ui.label(format!("Estimated additional payout {estimate} Cr"));
                }
            }
        }
    });
    (editable && confirmation(
        ui,
        &mut state.confirm,
        Confirm::Delete(id),
        "Delete objective and history",
    )).then_some(Command::Delete(id))
}

fn show_plan_preview(ui: &mut Ui, state: &mut ObjectiveUi, id: Id, input: Option<PlanInput<'_>>) {
    let Some(input) = input else {
        if state.plan.is_some() {
            ui.label(
                "Plan preview is temporarily unavailable while objective evidence is checked.",
            );
        }
        return;
    };
    if state
        .plan
        .as_ref()
        .is_some_and(|plan| !input.is_current(plan))
    {
        state.plan = None;
        state.plan_expired = true;
    }
    ui.horizontal_wrapped(|ui| {
        if state.plan.is_some() {
            if crate::widgets::button(ui, "Hide plan preview").clicked() {
                state.plan = None;
            }
        } else if crate::widgets::button(ui, "Preview plan").clicked() {
            match input.generate(id) {
                Ok(plan) => {
                    state.plan = Some(plan);
                    state.plan_expired = false;
                }
                Err(_) => {
                    ui.label("A plan preview could not be created for this objective.");
                }
            }
        }
    });
    if state.plan_expired {
        ui.label("Objective details or evidence changed. Preview the plan again to review the latest information.");
    }
    if let Some(plan) = &state.plan {
        render_plan(ui, plan);
    }
}

fn render_plan(ui: &mut Ui, plan: &PlanProposal) {
    crate::widgets::card(ui, "Plan preview", |ui| {
        ui.label(match plan.state {
            PlanState::Paused => "Paused. Resume tracking to preview steps for this objective.",
            PlanState::Completed => "Completed. The objective retains its saved progress.",
            PlanState::NeedsVerification => "Needs verification",
            PlanState::ReadyForReview => "Ready for review",
        });
        if plan.steps.is_empty() {
            return;
        }
        for prerequisite in &plan.prerequisites {
            let state = match prerequisite.state {
                PrerequisiteState::Satisfied => "Satisfied",
                PrerequisiteState::Unmet => "Unmet",
                PrerequisiteState::Unknown => "Unknown",
            };
            ui.label(format!("{} · {state}", fact_label(prerequisite.fact)));
        }
        if let Some(progress) = plan.progress() {
            evidence(
                ui,
                progress.recorded.source.label(),
                progress.recorded.observed_at,
            );
        }
        for (index, step) in plan.steps.iter().enumerate() {
            ui.label(format!("{}. {}", index + 1, step.action.text(plan.goal())));
            if !step.after.is_empty() {
                let predecessors = step
                    .after
                    .iter()
                    .filter_map(|id| {
                        plan.steps
                            .iter()
                            .position(|step| step.id == *id)
                            .map(|position| (position + 1).to_string())
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                ui.small(format!("After step {predecessors}"));
            }
            for prerequisite in &plan.prerequisites {
                if !step.requires.contains(&prerequisite.fact) {
                    continue;
                }
                match prerequisite.state {
                    PrerequisiteState::Unmet => {
                        ui.small(format!("Blocked · {}", fact_label(prerequisite.fact)));
                    }
                    PrerequisiteState::Unknown => {
                        ui.small(format!("Verify first · {}", fact_label(prerequisite.fact)));
                    }
                    PrerequisiteState::Satisfied => {}
                }
            }
        }
    });
}

fn fact_label(fact: Fact) -> &'static str {
    match fact {
        Fact::Baseline => "Progress evidence available",
        Fact::SavedConditions => "Saved conditions verified",
        Fact::TargetReached => "Recorded target reached",
    }
}

fn draft_details(ui: &mut Ui, draft: &Draft) {
    ui.label(draft.criterion.summary());
    if !draft.description.trim().is_empty() {
        ui.label(&draft.description);
    }
    if !draft.constraints.trim().is_empty() {
        ui.label("Conditions to verify");
        ui.label(&draft.constraints);
    }
}

fn local_time(at: nexus_journal::Timestamp) -> String {
    at.to_local_string("%d %b %Y, %H:%M:%S")
}

fn evidence(ui: &mut Ui, source: &str, observed_at: Option<nexus_journal::Timestamp>) {
    if let Some(at) = observed_at {
        ui.label(format!("{source} · {}", local_time(at)))
            .on_hover_text(format!("Original evidence time {} (UTC)", at.to_iso()));
    } else {
        ui.label(format!("{source} · No evidence timestamp recorded"));
    }
}

fn show_notes(ui: &mut Ui, state: &mut ObjectiveUi, memory: &Memory, editable: bool) -> Option<Command> {
    if editable {
        ui.label("Save preferences and decisions you want to remember, such as where you prefer to practise.");
    }
    ui.collapsing("How sharing with Ask works", |ui| {
        ui.label("Notes are saved on this computer. To let your Ask provider see a matching note, enable sharing on the note and allow objective and memory lookup for that question in Ask. Leave passwords and API keys out of notes.");
    });
    ui.add_space(6.0);
    if editable && ui.button("New note").clicked() {
        state.note = Some(Note {
            id: 0,
            kind: NoteKind::Preference,
            text: String::new(),
            share_with_ask: false,
        });
    }
    if let Some(note) = &mut state.note {
        ui.horizontal(|ui| {
            ui.label("Note type");
            ui.selectable_value(&mut note.kind, NoteKind::Preference, "Preference");
            ui.selectable_value(&mut note.kind, NoteKind::Decision, "Decision");
        });
        ui.label("Note text");
        ui.add(
            egui::TextEdit::multiline(&mut note.text)
                .desired_rows(2)
                .char_limit(MAX_TEXT),
        );
        ui.checkbox(
            &mut note.share_with_ask,
            "Allow Ask to find this note when I give permission",
        );
        if ui.button("Save note").clicked() {
            state.saving_note = true;
            return Some(Command::SaveNote(note.clone()));
        }
        if ui.button("Close note editor").clicked() {
            state.note = None;
        }
    }
    for note in &memory.notes {
        ui.push_id(note.id, |ui| {
            ui.label(format!(
                "{} · {}",
                note.kind.label(),
                if note.share_with_ask {
                    "Ask can search with permission"
                } else {
                    "Local only"
                }
            ));
            ui.label(&note.text);
            if editable && ui.button("Edit note").clicked() {
                state.note = Some(note.clone());
            }
        });
    }
    if !memory.proposals.is_empty() {
        ui.separator();
        ui.heading("Ask proposal decisions");
        for proposal in memory.proposals.iter().rev() {
            ui.push_id(proposal.id, |ui| {
                let status = if proposal.accepted_objective.is_some() {
                    "Accepted"
                } else {
                    "Rejected"
                };
                ui.collapsing(
                    format!(
                        "{status} · {} · {}",
                        local_time(proposal.at),
                        proposal.draft.title
                    ),
                    |ui| {
                        draft_details(ui, &proposal.draft);
                    },
                )
                .header_response
                .on_hover_text(format!("Original time {} (UTC)", proposal.at.to_iso()));
            });
        }
    }
    None
}

fn manage_memory(ui: &mut Ui, state: &mut ObjectiveUi, memory: &Memory) -> Option<Command> {
    ui.label("Permanently remove saved notes, proposal decisions or history for this commander and journal folder.");
    for note in &memory.notes {
        if ui
            .push_id(note.id, |ui| {
                ui.label(&note.text);
                confirmation(
                    ui,
                    &mut state.confirm,
                    Confirm::DeleteNote(note.id),
                    "Delete note",
                )
            })
            .inner
        {
            return Some(Command::DeleteNote(note.id));
        }
    }
    for proposal in memory.proposals.iter().rev() {
        if ui
            .push_id(("proposal", proposal.id), |ui| {
                ui.label(format!(
                    "Ask proposal — {} · {}",
                    proposal.draft.title,
                    local_time(proposal.at)
                ));
                confirmation(
                    ui,
                    &mut state.confirm,
                    Confirm::DeleteProposal(proposal.id),
                    "Delete proposal decision",
                )
            })
            .inner
        {
            return Some(Command::DeleteProposal(proposal.id));
        }
    }
    ui.add_space(6.0);
    if confirmation(
        ui,
        &mut state.confirm,
        Confirm::ResetMemory,
        "Clear notes, proposal decisions and objective history",
    ) {
        return Some(Command::ResetNotesAndHistory);
    }
    confirmation(
        ui,
        &mut state.confirm,
        Confirm::ResetScope,
        "Delete all objectives, history, notes and decisions for this journal folder",
    )
    .then_some(Command::ResetScope)
}

fn confirmation(ui: &mut Ui, pending: &mut Option<Confirm>, action: Confirm, label: &str) -> bool {
    if *pending != Some(action) {
        if ui.button(label).clicked() {
            *pending = Some(action);
        }
        return false;
    }
    ui.horizontal_wrapped(|ui| {
        let accepted = ui.button(format!("Confirm: {label}")).clicked();
        if accepted || ui.button("Cancel").clicked() {
            *pending = None;
        }
        accepted
    })
    .inner
}

pub fn confirm_offer(ui: &mut Ui, offer: &ObjectiveOffer, ready: bool) -> Option<bool> {
    ui.group(|ui| {
        ui.heading(format!("Proposed objective · {}", offer.draft.title));
        draft_details(ui, &offer.draft);
        ui.horizontal(|ui| {
            if ui
                .add_enabled(ready, egui::Button::new("Accept objective"))
                .clicked()
            {
                Some(true)
            } else if ui
                .add_enabled(ready, egui::Button::new("Reject objective"))
                .clicked()
            {
                Some(false)
            } else {
                None
            }
        })
        .inner
    })
    .inner
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::objectives::plan::fixture_input;
    use crate::objectives::{EvidenceKind, Progress};
    use nexus_journal::{Event, EventCtx, Timestamp};

    #[test]
    fn objective_plan_detail_renders_assessment_preview_and_expiration() {
        let mut model = Model::default();
        let login = r#"{"Commander":"Fixture","FID":"F1"}"#;
        model.apply(
            &EventCtx {
                ts: Timestamp(1),
                name: "LoadGame",
                line: login,
                live: false,
            },
            &Event::parse("LoadGame", login).unwrap(),
            &mut nexus_model::Alerts::disabled(),
        );
        let mut memory = Memory::default();
        memory.active = Some(1);
        memory.objectives.push(Objective {
            id: 1,
            draft: Draft {
                title: "Fixture practice".into(),
                criterion: Criterion::Manual(5),
                constraints: "Training ship only".into(),
                steps: vec![Step {
                    text: "Check instruments".into(),
                    milestone: false,
                    done: false,
                }],
                ..Draft::default()
            },
            author: Author::Commander,
            status: Status::Running,
            progress: Some(Progress {
                confirmed: 2,
                estimate: None,
                source: EvidenceKind::CommanderReport,
                observed_at: Some(Timestamp(2)),
            }),
            history: Vec::new(),
        });
        let input = fixture_input(&memory, 1, &model);
        let mut state = ObjectiveUi {
            selected: Some(1),
            ..Default::default()
        };
        let ctx = egui::Context::default();
        crate::theme::install(&ctx);
        ctx.enable_accesskit();
        let raw_input = || egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(400.0, 1100.0),
            )),
            ..Default::default()
        };
        let mut output = ctx.run_ui(raw_input(), |ui| {
            assert!(show_memory(ui, &mut state, &memory, Some(input), false).is_none());
        });
        output.textures_delta.clear();
        let mut nodes = output.platform_output.accesskit_update.unwrap().nodes;
        assert!(state.plan.is_none());
        let target = nodes
            .iter()
            .find(|(_, node)| node.label() == Some("Preview plan"))
            .map(|(id, _)| *id)
            .expect("accessible plan preview button");
        let mut click = raw_input();
        click.events.push(egui::Event::AccessKitActionRequest(
            egui::accesskit::ActionRequest {
                action: egui::accesskit::Action::Click,
                target_tree: egui::accesskit::TreeId::ROOT,
                target_node: target,
                data: None,
            },
        ));
        let mut output = ctx.run_ui(click, |ui| {
            assert!(show_memory(ui, &mut state, &memory, Some(input), false).is_none());
        });
        output.textures_delta.clear();
        assert!(state.plan.is_some());
        nodes.extend(output.platform_output.accesskit_update.unwrap().nodes);
        let labels: Vec<_> = nodes
            .iter()
            .filter_map(|(_, node)| node.label().or_else(|| node.value()))
            .collect();
        let AssessmentResult::Assessed(assessment) = input.assess(Selection::Active) else {
            panic!("expected assessment");
        };
        for label in [
            "Next step".into(),
            "Training ship only".into(),
            "Plan preview".into(),
            "Needs verification".into(),
            "Saved conditions verified · Unknown".into(),
            "Blocked · Recorded target reached".into(),
            assessment.progress_text(),
            assessment.next_text(),
        ] {
            assert!(
                labels.contains(&label.as_str()),
                "missing {label:?} from {labels:?}"
            );
        }
        let mut output = ctx.run_ui(raw_input(), |ui| {
            let updated = fixture_input(&memory, 2, &model);
            assert!(show_memory(ui, &mut state, &memory, Some(updated), false).is_none());
        });
        output.textures_delta.clear();
        assert!(state.plan.is_none());
        assert!(state.plan_expired);
    }
}
