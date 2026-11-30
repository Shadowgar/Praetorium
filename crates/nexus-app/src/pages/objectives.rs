use crate::objectives::{
    Author, Command, Criterion, Draft, HistoryKind, Id, MAX_STEPS, MAX_TEXT, MAX_TITLE, Memory,
    Note, NoteKind, Objective, ObjectiveOffer, ObjectiveService, Status, Step,
};
use egui::Ui;

#[derive(Default)]
pub struct ObjectiveUi {
    selected: Option<Id>,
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
        ui.add(
            egui::TextEdit::singleline(&mut self.draft.title)
                .hint_text("Title")
                .char_limit(MAX_TITLE),
        );
        ui.add(
            egui::TextEdit::multiline(&mut self.draft.description)
                .hint_text("Description and purpose")
                .desired_rows(2)
                .char_limit(MAX_TEXT),
        );
        ui.add(
            egui::TextEdit::multiline(&mut self.draft.constraints)
                .hint_text("Constraints")
                .desired_rows(2)
                .char_limit(MAX_TEXT),
        );
        ui.horizontal(|ui| {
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
            let hint = if self.metric == Metric::Travel {
                "System name"
            } else {
                "Target"
            };
            ui.add(
                egui::TextEdit::singleline(&mut self.target)
                    .hint_text(hint)
                    .char_limit(MAX_TITLE),
            );
        });
        let mut remove = None;
        for (index, step) in self.draft.steps.iter_mut().enumerate() {
            ui.push_id(index, |ui| {
                ui.horizontal(|ui| {
                    ui.checkbox(&mut step.done, "Done");
                    ui.checkbox(&mut step.milestone, "Milestone");
                    ui.add(
                        egui::TextEdit::singleline(&mut step.text)
                            .hint_text("Subtask or milestone")
                            .char_limit(MAX_TITLE),
                    );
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
                egui::Button::new("Add subtask"),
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
    memory: Option<&Memory>,
    service: &ObjectiveService,
    bound: bool,
    game: Option<&nexus_model::GameState>,
) -> Option<Action> {
    if !bound {
        ui.label("Objectives require a journal source and a verified commander.");
        return None;
    }
    if let Some(message) = service.issue() {
        ui.label(message);
        if ui.button("Reload objective memory").clicked() {
            return Some(Action::Reload);
        }
    }
    if service.busy() {
        ui.label("Reading or saving objective memory…");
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
        if let Some(memory) = memory {
            return show_memory(ui, state, memory, game).map(Action::Write);
        }
        if service.damaged()
            && confirmation(
                ui,
                &mut state.confirm,
                Confirm::ResetScope,
                "Reset damaged objective memory",
            )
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
    game: Option<&nexus_model::GameState>,
) -> Option<Command> {
    let initial = state.selected.filter(|id| memory.objective(*id).is_some());
    state.selected = initial
        .or(memory.active)
        .or_else(|| memory.objectives.first().map(|objective| objective.id));
    ui.horizontal(|ui| {
        if ui.button("New objective").clicked() {
            state.editor = Some(Editor::new(None, Draft::default()));
        }
        if !memory.objectives.is_empty() {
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
    }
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
            game,
        ) {
            return Some(command);
        }
    } else {
        ui.label("Create an objective to track your next goal.");
    }
    ui.separator();
    ui.collapsing("Contextual memory", |ui| show_notes(ui, state, memory))
        .body_returned
        .flatten()
}

fn show_objective(
    ui: &mut Ui,
    state: &mut ObjectiveUi,
    objective: &Objective,
    active: bool,
    game: Option<&nexus_model::GameState>,
) -> Option<Command> {
    let id = objective.id;
    ui.heading(&objective.draft.title);
    let author = match objective.author {
        Author::Commander => "Commander entered",
        Author::Model => "Accepted Ask proposal",
    };
    let status = if active {
        "Active"
    } else {
        objective.status.label()
    };
    ui.label(format!("{status} · {author}"));
    draft_details(ui, &objective.draft);
    if let Some(progress) = objective.current_progress(game) {
        let target = objective.draft.criterion.target();
        let fraction = (progress.confirmed as f32 / target as f32).min(1.0);
        let label = if progress.confirmed >= target {
            "Criterion met"
        } else {
            "In progress"
        };
        let source = progress.source.label();
        ui.add(
            egui::ProgressBar::new(fraction)
                .text(format!("{} / {target} · {label}", progress.confirmed)),
        );
        ui.label(match progress.observed_at {
            Some(at) => format!("{source} · {}", at.to_iso()),
            None => source.into(),
        });
        if let Some(estimate) = progress.estimate {
            ui.label(format!("Estimated additional payout {estimate} Cr"));
        }
    } else if objective.tracks_current_arrival() {
        ui.label(Objective::ARRIVAL_UNAVAILABLE);
    } else {
        ui.label("No recorded progress yet.");
    }
    for step in &objective.draft.steps {
        ui.label(format!(
            "{} · {} · {}",
            if step.milestone {
                "Milestone"
            } else {
                "Subtask"
            },
            if step.done { "Done" } else { "Open" },
            step.text
        ));
    }
    if objective.status == Status::Running
        && matches!(objective.draft.criterion, Criterion::Manual(_))
    {
        let command = ui
            .horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut state.report)
                        .hint_text("Progress value")
                        .char_limit(20),
                );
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
    let command = ui
        .horizontal_wrapped(|ui| {
            if ui.button("Edit").clicked() {
                state.editor = Some(Editor::new(Some(id), objective.draft.clone()));
            }
            if objective.status == Status::Running {
                if !active && ui.button("Set active").clicked() {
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
    ui.collapsing("Objective history", |ui| {
        if objective.history.is_empty() {
            ui.label("No retained history.");
        }
        for entry in objective.history.iter().rev() {
            ui.label(format!("{} · {}", entry.at.to_iso(), entry.change.label()));
            if let HistoryKind::Progress(progress) = &entry.change
                && let Some(estimate) = progress.estimate
            {
                ui.label(format!("Estimated additional payout {estimate} Cr"));
            }
        }
    });
    confirmation(
        ui,
        &mut state.confirm,
        Confirm::Delete(id),
        "Delete objective and history",
    )
    .then_some(Command::Delete(id))
}

fn draft_details(ui: &mut Ui, draft: &Draft) {
    ui.label(draft.criterion.summary());
    if !draft.description.trim().is_empty() {
        ui.label(&draft.description);
    }
    if !draft.constraints.trim().is_empty() {
        ui.label("Constraints");
        ui.label(&draft.constraints);
    }
}

fn show_notes(ui: &mut Ui, state: &mut ObjectiveUi, memory: &Memory) -> Option<Command> {
    ui.label(
        "Save commander preferences and decisions here. Keep credentials out of these fields.",
    );
    if ui.button("New note").clicked() {
        state.note = Some(Note {
            id: 0,
            kind: NoteKind::Preference,
            text: String::new(),
            share_with_ask: false,
        });
    }
    if let Some(note) = &mut state.note {
        ui.horizontal(|ui| {
            ui.selectable_value(&mut note.kind, NoteKind::Preference, "Preference");
            ui.selectable_value(&mut note.kind, NoteKind::Decision, "Decision");
        });
        ui.add(
            egui::TextEdit::multiline(&mut note.text)
                .hint_text("Note text")
                .desired_rows(2)
                .char_limit(MAX_TEXT),
        );
        ui.checkbox(&mut note.share_with_ask, "Include in opt-in Ask searches");
        if ui.button("Save note").clicked() {
            state.saving_note = true;
            return Some(Command::SaveNote(note.clone()));
        }
        if ui.button("Close note editor").clicked() {
            state.note = None;
        }
    }
    for note in &memory.notes {
        let command = ui
            .push_id(note.id, |ui| {
                ui.label(format!(
                    "{} · {}",
                    note.kind.label(),
                    if note.share_with_ask {
                        "Searchable by Ask with permission"
                    } else {
                        "Local only"
                    }
                ));
                ui.label(&note.text);
                if ui.button("Edit note").clicked() {
                    state.note = Some(note.clone());
                }
                ui.button("Delete note")
                    .clicked()
                    .then_some(Command::DeleteNote(note.id))
            })
            .inner;
        if command.is_some() {
            return command;
        }
    }
    if !memory.proposals.is_empty() {
        ui.separator();
        ui.heading("Ask proposal decisions");
        for proposal in memory.proposals.iter().rev() {
            let command = ui
                .push_id(proposal.id, |ui| {
                    let status = if proposal.accepted_objective.is_some() {
                        "Accepted"
                    } else {
                        "Rejected"
                    };
                    ui.collapsing(
                        format!(
                            "{status} · {} · {}",
                            proposal.at.to_iso(),
                            proposal.draft.title
                        ),
                        |ui| {
                            draft_details(ui, &proposal.draft);
                            ui.button("Delete decision")
                                .clicked()
                                .then_some(Command::DeleteProposal(proposal.id))
                        },
                    )
                    .body_returned
                    .flatten()
                })
                .inner;
            if command.is_some() {
                return command;
            }
        }
    }
    ui.separator();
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
        "Reset all objectives and memory for this source",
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
