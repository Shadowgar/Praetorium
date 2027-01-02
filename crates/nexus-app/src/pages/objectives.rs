use crate::objectives::assessment::{AssessmentResult, EvidenceState, Selection};
use crate::objectives::goal::{interpret, whole_number};
use crate::objectives::plan::{Fact, PlanError, PlanInput, PlanProposal, PlanState, PrerequisiteState};
use crate::objectives::{
    Author, Command, Criterion, Draft, HistoryKind, Id, MAX_STEPS, MAX_TEXT, MAX_TITLE, Memory,
    Note, NoteKind, Objective, ObjectiveOffer, ObjectiveService, Status, Step,
};
use crate::presentation::{Recommendation, project};
use crate::widgets;
use egui::Ui;
use nexus_data::names::group_unsigned;
use nexus_model::Model;

pub(crate) struct TrackedMission {
    title: String,
    status: &'static str,
    progress: Option<(i64, i64)>,
}

#[derive(Default)]
pub struct ObjectiveUi {
    selected: Option<Id>,
    pub(crate) conversation_hidden: bool,
    pub(crate) narrow_conversation: bool,
    tracked: Option<TrackedMission>,
    journal_rewards: Vec<crate::objectives::mission::RewardRow>,
    pub(crate) open_tracked: bool,
    plan: Option<PlanProposal>,
    plan_expired: bool,
    plan_error: Option<(Id, PlanError)>,
    pub(crate) reset_scroll: bool,
    reveal_preview: bool,
    reveal_evidence: Option<Id>,
    mission_preview: Option<(Id, crate::objectives::mission::Choice)>,
    editor: Option<Editor>,
    note: Option<Note>,
    report: String,
    confirm: Option<Confirm>,
    saving_report: bool,
    saving_editor: bool,
    saving_note: bool,
    saving_offer: Option<bool>,
    offer_receipt: Option<bool>,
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
    Income,
    Credit,
    Survey,
    Exobiology,
    Travel,
    Manual,
}

impl Metric {
    const ALL: [Self; 6] = [
        Self::Income,
        Self::Credit,
        Self::Survey,
        Self::Exobiology,
        Self::Travel,
        Self::Manual,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Income => "Maximize ongoing income",
            Self::Credit => "Reach a credit balance",
            Self::Survey => "Fully survey systems",
            Self::Exobiology => "Total exobiology sales",
            Self::Travel => "Arrive in a system",
            Self::Manual => "Enter my own total",
        }
    }

    fn target_label(self) -> &'static str {
        match self {
            Self::Income => "",
            Self::Credit => "Target credit balance (Cr)",
            Self::Survey => "Target number of fully surveyed systems",
            Self::Exobiology => "Target earnings (Cr)",
            Self::Travel => "Destination system name",
            Self::Manual => "Target total",
        }
    }

    fn example(self) -> &'static str {
        match self {
            Self::Income => "For example, earn as many credits as possible near your current system.",
            Self::Credit => "For example, build your balance to 7,000,000,000 Cr.",
            Self::Survey => {
                "For example, fully survey 50 systems with the Full Spectrum System Scanner."
            }
            Self::Exobiology => {
                "For example, sell 500,000,000 Cr worth of samples to Vista Genomics."
            }
            Self::Travel => "For example, arrive in Colonia.",
            Self::Manual => "For example, log 5 practice flights.",
        }
    }

    fn criterion(self, target: u64) -> Criterion {
        match self {
            Self::Income => Criterion::OngoingIncome,
            Self::Credit => Criterion::CreditBalance(target),
            Self::Survey => Criterion::ScannedSystems(target),
            Self::Exobiology => Criterion::ExobiologyEarnings(target),
            Self::Travel => Criterion::Destination(String::new()),
            Self::Manual => Criterion::Manual(target),
        }
    }
}

struct Editor {
    id: Option<Id>,
    original: Option<Draft>,
    draft: Draft,
    metric: Metric,
    target: String,
    error: Option<String>,
    goal_text: Option<String>,
    interpreted: bool,
}

impl Editor {
    fn describe() -> Self {
        Self { goal_text: Some(String::new()), ..Self::new(None, Draft::default()) }
    }

    fn new(id: Option<Id>, draft: Draft) -> Self {
        let (metric, target) = match &draft.criterion {
            Criterion::OngoingIncome => (Metric::Income, String::new()),
            Criterion::CreditBalance(n) => (Metric::Credit, group_unsigned(*n)),
            Criterion::ScannedSystems(n) => (Metric::Survey, group_unsigned(*n)),
            Criterion::ExobiologyEarnings(n) => (Metric::Exobiology, group_unsigned(*n)),
            Criterion::Destination(place) => (Metric::Travel, place.clone()),
            Criterion::Manual(n) => (Metric::Manual, group_unsigned(*n)),
        };
        let target = if id.is_some() || !draft.title.is_empty() {
            target
        } else {
            String::new()
        };
        Self {
            id,
            original: id.map(|_| draft.clone()),
            draft,
            metric,
            target,
            error: None,
            goal_text: None,
            interpreted: false,
        }
    }

    fn command(&self, activate: bool) -> Result<Command, String> {
        let mut draft = self.draft.clone();
        draft.title = draft.title.trim().into();
        if draft.title.is_empty() {
            return Err("Give your goal a name.".into());
        }
        if draft.title.len() > MAX_TITLE {
            return Err("Shorten the goal name.".into());
        }
        if draft.description.len() > MAX_TEXT || draft.constraints.len() > MAX_TEXT {
            return Err("Shorten the purpose or conditions.".into());
        }
        draft.criterion = if self.metric == Metric::Travel {
            let place = self.target.trim();
            if place.is_empty() {
                return Err("Enter the name of the destination system.".into());
            }
            if place.len() > MAX_TITLE {
                return Err("Shorten the destination system name.".into());
            }
            Criterion::Destination(place.into())
        } else if self.metric == Metric::Income {
            Criterion::OngoingIncome
        } else {
            let target = whole_number(&self.target)
                .filter(|n| (1..=i64::MAX as u64).contains(n))
                .ok_or(
                    "Enter a whole number greater than zero, such as 50 or 1,000,000. Omit units.",
                )?;
            self.metric.criterion(target)
        };
        for (index, step) in draft.steps.iter().enumerate() {
            let task = index + 1;
            if step.text.trim().is_empty() {
                return Err(format!(
                    "Enter a name for checklist task {task} or remove it."
                ));
            }
            if step.text.len() > MAX_TITLE {
                return Err(format!("Shorten the name of checklist task {task}."));
            }
        }
        draft.validate()?;
        Ok(match self.id {
            Some(id) => Command::Edit(id, draft),
            None if activate => Command::CreateActive(draft),
            None => Command::Create(draft),
        })
    }

    fn show(
        &mut self,
        ui: &mut Ui,
        active: Option<&Objective>,
        current_draft: bool,
    ) -> Option<Command> {
        if let Some(text) = &mut self.goal_text {
            ui.heading("Describe a goal");
            ui.label("Describe what you want to achieve. Include any time limit, restrictions or preferences.");
            ui.small("Try Make as many credits as possible without combat, Reach 7B Cr through exploration and exobiology around Colonia, Fully survey 50 systems total, Reach 500M Cr in total exobiology sales, Arrive in \"Colonia\", or Report 5 completed total.");
            ui.add(
                egui::TextEdit::multiline(text)
                    .desired_rows(4)
                    .desired_width(f32::INFINITY),
            );
            if let Some(error) = &self.error {
                ui.colored_label(crate::theme::pal::warn(), error);
            }
            let choice = ui
                .horizontal_wrapped(|ui| {
                    if widgets::primary_button(ui, "Review draft").clicked() {
                        Some(true)
                    } else if widgets::button(ui, "Manual entry").clicked() {
                        Some(false)
                    } else {
                        None
                    }
                })
                .inner;
            match choice {
                Some(true) => match interpret(text) {
                    Ok(draft) => {
                        *self = Self::new(None, draft);
                        self.interpreted = true;
                    }
                    Err(error) => self.error = Some(error),
                },
                Some(false) => {
                    self.goal_text = None;
                    self.error = None;
                }
                None => {}
            }
            return None;
        }
        ui.heading(if self.id.is_some() {
            "Edit objective"
        } else if self.interpreted {
            "Review objective draft"
        } else {
            "New objective"
        });
        if self.id.is_none()
            && !self.interpreted
            && self.draft == Draft::default()
            && self.target.is_empty()
            && widgets::button(ui, "Describe a goal").clicked()
        {
            self.goal_text = Some(String::new());
            self.error = None;
            return None;
        }
        if self.draft.fitting.is_some() {
            ui.heading(&self.draft.title);
            ui.label(&self.draft.description);
            ui.label(&self.draft.constraints);
            if let Some(order)=&self.draft.fitting {ui.collapsing("Full loadout and materials",|ui|ui.label(order.requirements()));}
            for step in &self.draft.steps {ui.label(format!("• {}",step.text));}
            ui.small("Changes require a fresh comparison. No purchases are automated.");
            if self.id.is_some() {return None;}
        } else {
        ui.label("What do you want to achieve?");
        ui.add(
            egui::TextEdit::singleline(&mut self.draft.title)
                .hint_text("e.g. Build my exploration fund")
                .char_limit(MAX_TITLE),
        );
        ui.label("How will you measure it?");
        let before = self.metric;
        egui::ComboBox::from_id_salt("objective_metric")
            .selected_text(self.metric.label())
            .show_ui(ui, |ui| {
                for metric in Metric::ALL {
                    ui.selectable_value(&mut self.metric, metric, metric.label());
                }
            });
        if self.metric != before {
            self.target.clear();
        }
        ui.label(self.metric.criterion(1).measurement());
        ui.label(self.metric.example());
        if self.metric != Metric::Income {
            ui.label(self.metric.target_label());
            ui.add(egui::TextEdit::singleline(&mut self.target).char_limit(MAX_TITLE));
        }

        egui::CollapsingHeader::new("Purpose and conditions (optional)")
            .id_salt(("purpose_and_conditions", self.interpreted))
            .default_open(self.interpreted)
            .show(ui, |ui| {
                ui.label("Purpose");
                ui.add(
                    egui::TextEdit::multiline(&mut self.draft.description)
                        .hint_text("e.g. Fund a longer exploration trip")
                        .desired_rows(2)
                        .char_limit(MAX_TEXT),
                );
                ui.label("Conditions you want to follow");
                ui.add(
                    egui::TextEdit::multiline(&mut self.draft.constraints)
                        .hint_text("e.g. Stay near Colonia and avoid combat")
                        .desired_rows(2)
                        .char_limit(MAX_TEXT),
                );
                ui.label("Praetorium keeps these as reminders for you to review.");
            });
        ui.collapsing("Checklist (optional)", |ui| self.checklist(ui));
        }

        if let Some(error) = &self.error {
            ui.colored_label(crate::theme::pal::warn(), error);
        }
        if !current_draft {
            ui.label("This objective changed while you were editing. Close the editor and reopen the latest version.");
            return None;
        }
        if self.id.is_none() {
            if let Some(active) = active {
                ui.label(format!(
                    "Save and make active switches Ask’s focus from “{}” to this new goal.",
                    active.draft.title
                ));
            } else {
                ui.label("Make this goal active to make it Ask’s default objective.");
            }
        }
        let choice = ui
            .horizontal_wrapped(|ui| {
                let can_activate = self.id.is_none();
                if can_activate && widgets::primary_button(ui, "Save and make active").clicked() {
                    Some(true)
                } else if (if can_activate {
                    widgets::button(ui, "Save objective")
                } else {
                    widgets::primary_button(ui, "Save objective")
                })
                .clicked()
                {
                    Some(false)
                } else {
                    None
                }
            })
            .inner?;
        match self.command(choice) {
            Ok(command) => {
                self.error = None;
                Some(command)
            }
            Err(error) => {
                self.error = Some(error);
                None
            }
        }
    }

    fn checklist(&mut self, ui: &mut Ui) {
        ui.label("New tasks start unfinished. Choose Milestone for a major checkpoint, such as reaching Colonia.");
        ui.label("Check off tasks from the objective details.");
        let mut remove = None;
        let task_id = ui.id().with("checklist-entry");
        for (index, step) in self.draft.steps.iter_mut().enumerate() {
            ui.push_id(index, |ui| {
                ui.horizontal_wrapped(|ui| {
                    let label = ui.label(format!("Task {}", index + 1));
                    ui.add(egui::TextEdit::singleline(&mut step.text)
                        .id(task_id.with(index))
                        .desired_width((ui.available_width() - 8.).clamp(80., 280.))
                        .char_limit(MAX_TITLE))
                        .labelled_by(label.id);
                    egui::ComboBox::from_id_salt("task_kind")
                        .selected_text(if step.milestone { "Milestone" } else { "Task" })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut step.milestone, false, "Task");
                            ui.selectable_value(&mut step.milestone, true, "Milestone");
                        });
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
                egui::Button::new("Add checklist task"),
            )
            .clicked()
        {
            ui.memory_mut(|m| m.request_focus(task_id.with(self.draft.steps.len())));
            self.draft.steps.push(Step {
                text: String::new(),
                milestone: false,
                done: false,
            });
        }
    }
}

impl ObjectiveUi {
    // Reuse the same editor and preserve drafts even when opened from the Dashboard.
    pub(crate) fn dashboard_entry(&mut self, create: bool) {
        self.narrow_conversation = false;
        if !self.has_draft() {
            self.reset_scroll = true;
            self.selected = None;
            if create { self.editor = Some(Editor::describe()); }
        }
    }

    pub(crate) fn proposal_guidance(proposal: &PlanProposal) -> Option<super::dashboard::Guidance> {
        use crate::objectives::executive::Decision;
        use super::dashboard::Guidance;
        let mission = proposal.mission.as_ref()?;
        let (label, item) = match mission.executive_decision() {
            Some(Decision::Conditional { candidate, .. }) => ("Verify preparation first", candidate),
            Some(Decision::Insufficient(_)) => return None,
            _ => (if mission.ai_source_local() { "Local recommendation" } else { "AI-assisted recommendation" },
                mission.ranked_opportunities().first()?.to_owned()),
        };
        Some(Guidance { label, action: item.short_action().to_string(), target: item.destination.clone(),
            reason: if item.requires.is_empty() { item.outcome.clone() } else { item.requires.clone() } })
    }

    pub(crate) fn retire_scope(&mut self) {
        let conversation_hidden = self.conversation_hidden;
        *self = Self { conversation_hidden, ..Default::default() };
    }

    pub(crate) fn show_active_conversation(&mut self) {
        self.narrow_conversation = true;
        self.selected = None;
        self.conversation_hidden = false;
    }

    pub(crate) fn has_draft(&self) -> bool {
        self.editor.is_some() || self.note.is_some() || self.confirm.is_some() || !self.report.trim().is_empty()
            || self.saving_editor || self.saving_note
    }

    pub(crate) fn preview_candidate(&mut self, id: Id, choice: crate::objectives::mission::Choice) {
        self.select_for_review(id);
        self.reveal_preview = true;
        self.mission_preview = Some((id, choice));
    }

    pub(crate) fn review_evidence(&mut self, id: Id) -> bool {
        self.narrow_conversation = false;
        if self.has_draft() {
            return false;
        }
        self.select_for_review(id);
        self.reveal_evidence = Some(id);
        true
    }

    pub(crate) fn select_for_review(&mut self, id: Id) {
        self.reveal_evidence = None;
        self.narrow_conversation = false;
        self.reset_scroll = true;
        self.reveal_preview = false;
        self.selected = Some(id);
        self.editor = None;
        self.confirm = None;
        self.report.clear();
        self.plan = None;
        self.mission_preview = None;
        self.plan_error = None;
        self.plan_expired = false;
    }

    pub(crate) fn conversation_objective<'a>(&self, memory: &'a Memory) -> Option<&'a Objective> {
        self.selected.and_then(|id| memory.objective(id))
            .or_else(|| memory.active.and_then(|id| memory.objective(id)))
            .or_else(|| memory.objectives.first())
    }

    pub fn proposal_submitted(&mut self, accept: bool) {
        self.saving_offer = Some(accept);
        self.offer_receipt = None;
    }

    pub fn submission_failed(&mut self) {
        self.saving_report = false;
        self.saving_editor = false;
        self.saving_note = false;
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
    searches: &crate::pages::exobio::evidence::SearchEvidence,
    planning_message: Option<(&str, &str)>,
) -> Option<Action> {
    state.tracked = model.active().and_then(|game| game.missions.active.values().max_by_key(|mission| mission.accepted))
        .map(|mission| {
            let progress = if let Some(total) = mission.kill_count.filter(|total| *total > 0) {
                Some((mission.kills, total))
            } else if mission.cargo_total > 0 {
                Some((mission.cargo_delivered, mission.cargo_total))
            } else {
                None
            };
            TrackedMission {
                title: mission.title.clone(),
                status: if mission.details_unknown { "Journal snapshot · details unavailable" }
                    else if mission.redirected { "Redirected · check in game" }
                    else if mission.target_reached() { "Target count reached · verify" }
                    else { "Active in game" },
                progress,
            }
        });
    state.journal_rewards = model.active().map_or_else(Vec::new, |game| {
        use crate::objectives::mission::RewardRow;
        let bio = &game.exobio;
        let last_sale = bio.sales.iter().max_by_key(|(at, _)| at);
        let unlisted = bio.unlisted_sales.iter().max();
        let (sale, basis) = match (last_sale, unlisted) {
            (Some((at, credits)), later) if later.is_none_or(|later| later <= at) => (
                widgets::credits(*credits), format!("Commander’s Vista journal · {}", local_time(*at)),
            ),
            (_, Some(at)) => ("Unknown".into(), format!("Unitemized Vista receipt · {}", local_time(*at))),
            _ => ("—".into(), "No Vista sale in available journal evidence".into()),
        };
        vec![
            RewardRow { label: "Held biological data estimate",
                value: if bio.unsold.is_empty() { "—".into() } else { widgets::credits(bio.unsold_value()) },
                basis: if bio.unsold.is_empty() { "No held specimens in available records".into() }
                    else if bio.doubtful_sales().next().is_some() { "Commander inventory estimate · may include data already sold".into() }
                    else { "Commander inventory estimate".into() } },
            RewardRow { label: "Observed Vista sale", value: sale, basis },
            RewardRow { label: "Objective-attributed Vista payout", value: "Unknown".into(),
                basis: "No verified attribution in the selected objective".into() },
        ]
    });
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
        state.mission_preview = None;
        state.plan_error = None;
        state.plan_expired = false;
        ui.label(
            "Choose your Elite Dangerous journal folder and load your commander to use Objectives.",
        );
        return None;
    }
    if service.busy() {
        if service.catching_up() {
            ui.label("Updating mission progress from the journal. Saved progress is shown until the remaining events are processed.");
        } else if service.memory(model).is_none() {
            ui.label("Loading objectives and notes…");
        }
    } else {
        let saved_offer = state.saving_offer.take();
        if service.issue().is_none() {
            let focus_latest = (saved_offer == Some(true) && state.editor.is_none())
                || state.saving_editor
                    && state
                        .editor
                        .as_ref()
                        .is_some_and(|editor| editor.id.is_none());
            if focus_latest {
                state.selected = service
                    .memory(model)
                    .and_then(|memory| memory.objectives.last())
                    .map(|objective| objective.id);
                state.report.clear();
                state.confirm = None;
                state.plan = None;
                state.mission_preview = None;
                state.plan_error = None;
                state.plan_expired = false;
            }
            if state.saving_report {
                state.report.clear();
            }
            if state.saving_editor {
                state.editor = None;
            }
            if state.saving_note {
                state.note = None;
            }
            if saved_offer.is_some() {
                state.offer_receipt = saved_offer;
            }
        }
        state.saving_report = false;
        state.saving_editor = false;
        state.saving_note = false;
    }
    if let Some((status, detail)) = planning_message
        && service.memory(model).is_some_and(|memory| memory.active.is_some())
    {
        widgets::card(ui, "Active objective planning", |ui| {
            ui.label(egui::RichText::new(status).color(crate::theme::pal::warn()));
            ui.label(detail);
        });
    }
    ui.add_enabled_ui(!service.busy(), |ui| {
        if let Some(memory) = service.memory(model) {
            return show_memory(
                ui,
                state,
                memory,
                service.plan_input(model, live).map(|input| input.with_searches(searches)),
                service.read_only_notice().is_none() && service.issue().is_none(),
            )
            .map(Action::Write);
        }
        state.plan = None;
        state.mission_preview = None;
        state.plan_error = None;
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

#[cfg(debug_assertions)]
pub(crate) fn show_review(ui: &mut Ui, state: &mut ObjectiveUi, memory: &Memory, model: &Model) {
    let input = crate::objectives::plan::fixture_input(memory, 1, model, true);
    // No service or submission path in this read-only presentation.
    let _ = show_memory(ui, state, memory, Some(input), false);
}

fn show_memory(
    ui: &mut Ui,
    state: &mut ObjectiveUi,
    memory: &Memory,
    plan_input: Option<PlanInput<'_>>,
    editable: bool,
) -> Option<Command> {
    if let Some(accepted) = state.offer_receipt {
        ui.horizontal_wrapped(|ui| {
            ui.label(if accepted {
                "Ask’s proposed objective was saved locally."
            } else {
                "Ask’s proposal was rejected."
            });
            if ui.small_button("Dismiss").clicked() {
                state.offer_receipt = None;
            }
        });
    }
    ui.add_space(8.0);
    let initial = state.selected.filter(|id| memory.objective(*id).is_some());
    state.selected = initial
        .or(memory.active)
        .or_else(|| memory.objectives.first().map(|objective| objective.id));
    // Switching the selected objective would discard its pending edit or manual total.
    let pending_total = !state.report.trim().is_empty();
    if pending_total {
        ui.horizontal_wrapped(|ui| {
            ui.label("Record or clear the progress entry before switching objectives.");
            if ui.small_button("Clear progress entry").clicked() {
                state.report.clear();
            }
        });
    }
    ui.add_enabled_ui(state.editor.is_none() && state.report.trim().is_empty(), |ui| {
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
                state.editor = Some(Editor::describe());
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
    });
    if state.selected != initial {
        state.report.clear();
        state.confirm = None;
        state.plan = None;
        state.mission_preview = None;
        state.plan_error = None;
        state.plan_expired = false;
    }
    ui.add_space(8.0);
    if let Some(editor) = &mut state.editor {
        if ui.button("Close editor").clicked() {
            state.editor = None;
        } else if editable {
            let active = memory.active.and_then(|id| memory.objective(id));
            let current_draft = editor.id.is_none()
                || editor
                    .id
                    .and_then(|id| memory.objective(id))
                    .map(|o| &o.draft)
                    == editor.original.as_ref();
            if let Some(command) = editor.show(ui, active, current_draft) {
                state.saving_editor = true;
                return Some(command);
            }
        }
    } else if let Some(objective) = state.selected.and_then(|id| memory.objective(id)) {
        if let Some(command) = show_objective(
            ui,
            state,
            objective,
            memory,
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
        .collapsing("Contextual memory", |ui| {
            show_notes(ui, state, memory, editable)
        })
        .body_returned
        .flatten()
    {
        return Some(command);
    }
    if editable {
        return ui
            .collapsing("Manage saved data", |ui| manage_memory(ui, state, memory))
            .body_returned
            .flatten();
    }
    None
}

fn show_objective(
    ui: &mut Ui,
    state: &mut ObjectiveUi,
    objective: &Objective,
    memory: &Memory,
    active: bool,
    plan_input: Option<PlanInput<'_>>,
    editable: bool,
) -> Option<Command> {
    let id = objective.id;
    let author = match objective.author {
        Author::Commander => "Created by you",
        Author::Model => "Accepted Ask proposal",
    };
    let assessment = plan_input.map_or(AssessmentResult::Unavailable, |input| {
        input.assess(Selection::Selected(id))
    });
    let mut command = None;
    let mission_view = memory.current_mission(id);
    let has_current_mission = mission_view.is_some();
    let current_mission = mission_view.as_ref();
    let reveal = state.reveal_evidence.take() == Some(id);
    let generated = plan_input.filter(|_| active && !has_current_mission)
        .and_then(|input| input.recommendation(id));
    let summary = |ui: &mut Ui| {
        use crate::theme::display;
        ui.label(egui::RichText::new(&objective.draft.title).font(display(30.0)));
        widgets::footnote(ui, &format!("{} · {author}", objective.status.label()));
        ui.add_space(8.0);
        if let AssessmentResult::Assessed(assessment) = &assessment {
            ui.label(assessment.progress_text());
            if let Some(progress) = &assessment.progress {
                let target = objective.draft.criterion.target();
                if target > 0 {
                    let confirmed = progress.recorded.confirmed;
                    if matches!(objective.draft.criterion, Criterion::CreditBalance(_) | Criterion::Destination(_)) {
                        ui.strong(format!("{} of {}", group_unsigned(confirmed), group_unsigned(target)));
                    }
                    let fraction = confirmed.min(target) as f32 / target as f32;
                    let basis = match progress.state {
                        EvidenceState::Reported => "Commander report",
                        EvidenceState::LastRecorded => "Last recorded progress",
                        _ => "Journal evidence",
                    };
                    ui.add(egui::ProgressBar::new(fraction).text(format!("{:.0}% · {basis}", fraction * 100.0)));
                }
            }
        } else if let Some(message) = assessment.missing_message() {
            ui.label(message);
        }
    };
    let mut next = |ui: &mut Ui| {
        ui.label(egui::RichText::new("Next action").color(crate::theme::pal::accent()).strong());
            if active && let Some(sale) = memory.pending_sale(id) { ui.label(sale); }
            if generated.is_some() && let Some(change) = plan_input.and_then(|p| p.proposal_change(id)) {
                widgets::footnote(ui, change);
            }
            if let Some(view) = current_mission {
                if let Some(leg)=&view.leg {
                    ui.strong(format!("Next stop / {}",leg.target()));
                }
                widgets::footnote(ui,&view.journal_summary());
                super::response::recommendation(ui, &Recommendation {
                    title: view.status.clone(), text: view.action.clone().unwrap_or_default(),
                });
                if let Some(line) = plan_input.and_then(|input| input.recovery_line(id)) { ui.label(line); }
                if editable
                    && let Some(recovery) = memory.mission_recovery(id)
                    && !recovery.choices.is_empty()
                {
                    ui.small("Approving a replacement keeps your earlier mission and its verified steps in mission history.");
                    for (position, choice) in recovery.choices.iter().enumerate() {
                        ui.push_id((id, "replacement", position), |ui| {
                            ui.horizontal_wrapped(|ui| {
                                if widgets::button(ui, &format!("Approve replacement: {}", choice.destination())).clicked() {
                                    command = Some(recovery.command(choice));
                                }
                                if ui.small_button("Copy system").clicked() {
                                    ui.ctx().copy_text(choice.system_name().to_owned());
                                }
                            });
                        });
                    }
                }
                let finish = if view.finish_early { "Finish early" } else { "Abandon mission" };
                if editable && widgets::button(ui, finish).clicked() {
                    command = Some(Command::AbandonMission(id));
                }
            } else if let Some(mission) = generated.as_ref().and_then(|plan| plan.mission.as_ref()) {
                use crate::objectives::executive::Decision;
                match mission.executive_decision() {
                    Some(Decision::Conditional { candidate, preparation }) => {
                        widgets::footnote(ui, "Preparation or verification required");
                        show_opportunity(ui, candidate);
                        if candidate.outcome.is_empty() {
                            widgets::footnote(ui, &candidate.action);
                        }
                        if let Some(step) = preparation {
                            ui.collapsing("Preparation", |ui| { ui.label(&step.action); });
                        }
                    }
                    Some(Decision::Insufficient(gap)) => {
                        ui.label(gap.message());
                        if let Some(native) = mission.ranked_opportunities().first() {
                            ui.collapsing("Available native opportunity", |ui| show_opportunity(ui, native));
                        }
                    }
                    _ => {
                        widgets::footnote(ui, if mission.ai_source_local() { "Native recommendation" } else { "AI-assisted recommendation" });
                        let opportunities = mission.ranked_opportunities();
                        if let Some(opportunity) = opportunities.first() {
                            show_opportunity(ui, opportunity);
                            if crate::objectives::goal::researches_income(&objective.draft) {
                                widgets::footnote(ui, &mission.comparison_line(opportunity));
                            }
                            if let Some(advice) = mission.strategic_advice() {
                                if advice.rationale() != opportunity.outcome {
                                    widgets::footnote(ui, advice.rationale());
                                }
                                if let Some(phase) = advice.next_phase() {
                                    widgets::footnote(ui, &phase);
                                }
                            }
                        } else {
                            ui.label(mission.opportunity_summary());
                        }
                    }
                }
                if let Some(details) = mission.research_details() {
                    let (status, evidence) = details.split_once('\n').unwrap_or((details, ""));
                    widgets::footnote(ui, status);
                    if !evidence.is_empty() {
                        ui.collapsing("Research evidence", |ui| {
                            for line in evidence.lines() {
                                widgets::footnote(ui, line);
                            }
                        });
                    }
                }
                ui.collapsing("Mission steps", |ui| {
                    for action in mission.action_lines() {
                        ui.label(action);
                    }
                });
            } else if let AssessmentResult::Assessed(assessment) = &assessment {
                if assessment.guidance.is_some() || assessment.evidence_notice().is_none() {
                    ui.label(assessment.next_text());
                } else {
                    ui.small("See Progress evidence and refresh for how to update the journal evidence.");
                }
            }
            if editable && objective.status == Status::Running
                && objective.draft.fitting.is_none()
                && matches!(objective.draft.criterion, Criterion::Manual(_))
                && matches!(assessment, AssessmentResult::Assessed(_))
            {
                command = ui.horizontal_wrapped(|ui| {
                    ui.label("Total completed");
                    ui.add(egui::TextEdit::singleline(&mut state.report).char_limit(26).desired_width(110.0));
                    let value = whole_number(&state.report);
                    let click = ui.add_enabled(value.is_some(), egui::Button::new("Record progress")).clicked();
                    value.filter(|_| click).map(|value| {
                        state.saving_report = true;
                        Command::Report(id, value)
                    })
                }).inner;
            }
    };
    let mut checklist_command = None;
    let mut recommendation = |ui: &mut Ui| {
        if current_mission.is_some() {
            next(ui);
        } else {
            egui::Frame::new().fill(crate::theme::pal::accent_bg()).corner_radius(12)
                .inner_margin(14).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    next(ui);
                });
        }
    };
    if ui.available_width() >= 860.0 {
        widgets::card(ui, "", |ui| widgets::split(ui, 0.58, 275.0, summary, recommendation));
        mission_timeline(ui, objective, current_mission, reveal, editable, &mut checklist_command);
    } else {
        widgets::card(ui, "", summary);
        mission_timeline(ui, objective, current_mission, reveal, editable, &mut checklist_command);
        ui.add_space(12.0);
        recommendation(ui);
    }
    command = command.or(checklist_command);
    let rewards = |ui: &mut Ui| {
        widgets::card(ui, "Rewards and evidence", |ui| {
            if let Some(view) = &mission_view {
                if !view.reward_rows.is_empty() {
                    super::response::table(ui, &project::rewards(&view.reward_rows));
                }
                for reward in &view.rewards {
                    ui.label(reward);
                }
            } else {
                super::response::table(ui, &project::rewards(&state.journal_rewards));
            }
        });
    };
    ui.add_space(12.0);
    if let Some(mission) = &state.tracked {
        widgets::split(ui, 0.66, 220.0, rewards, |ui| {
            widgets::card(ui, "Tracked game mission", |ui| {
                ui.strong(&mission.title);
                if let Some((done, total)) = mission.progress {
                    ui.label(egui::RichText::new(format!("{done} of {total}")).font(crate::theme::display(26.0)));
                    widgets::bar(ui, done as f32 / total as f32, crate::theme::pal::accent(), 7.0, None);
                }
                widgets::footnote(ui, mission.status);
                if widgets::button(ui, "Open mission").clicked() {
                    state.open_tracked = true;
                }
            });
        });
    } else if mission_view.is_some() || !state.journal_rewards.is_empty() {
        rewards(ui);
    }
    ui.add_space(12.0);
    egui::CollapsingHeader::new("Objective details").id_salt("Progress").default_open(mission_view.is_none()).show(ui, |ui| {
        if objective.draft.fitting.is_some() {
            ui.strong(format!("{} of {} fitting checks verified",objective.draft.steps.iter().filter(|s|s.done).count(),objective.draft.steps.len()));
        }else{ui.strong(objective.draft.criterion.summary());}
        if active && let Some(report) = plan_input.and_then(|input| input.engineering(&objective.draft)) {
            ui.label(report);
        }
        if !objective.draft.constraints.trim().is_empty() {
            ui.strong("Conditions");
            ui.label(&objective.draft.constraints);
        }
        if !objective.draft.description.trim().is_empty() {
            ui.label(&objective.draft.description);
        }
        let AssessmentResult::Assessed(assessment) = &assessment else { return };
        if let Some(tracked) = assessment.tracked_balance_text() {
            ui.label(tracked);
        }
        if let Some(estimate) = assessment.estimate_text() {
            ui.label(estimate);
        }
        if let Some(freshness) = assessment.balance_freshness_text() {
            ui.small(freshness);
        }
        if let Some(notice) = assessment
            .guidance
            .as_ref()
            .and_then(|guidance| guidance.evidence_notice())
        {
            ui.small(notice);
        }
        let refresh = assessment.evidence_notice();
        let evidence_title = if refresh.is_some() {
            "Progress evidence and refresh"
        } else {
            "Progress evidence"
        };
        widgets::evidence_details(ui, evidence_title, |ui| {
            if objective.draft.fitting.is_some(){ui.label("Refresh Outfitting on the intended ship to verify changes.");}
            else {ui.label(objective.draft.criterion.measurement());}
            if let Some(refresh) = refresh {
                ui.label(refresh);
            }
            if let Some(progress) = &assessment.progress {
                if let Some(source) = assessment.evidence_source() {
                    evidence(ui, source, progress.recorded.observed_at);
                }
                if let Some((_, at)) = assessment.balance.and_then(|b| b.tracked) {
                    evidence(
                        ui,
                        "Last transaction applied to the tracked estimate",
                        Some(at),
                    );
                }
            }
        });
    });
    if command.is_some() {
        return command;
    }
    let mut history = memory.earlier_missions(id).peekable();
    if history.peek().is_some() {
        let show_history = reveal && !has_current_mission;
        if show_history { ui.scroll_to_cursor(Some(egui::Align::TOP)); }
        egui::CollapsingHeader::new("Mission history and receipts")
            .id_salt(("mission-history", id)).open(show_history.then_some(true)).show(ui, |ui| {
            if let Some(view) = memory.mission_view(id).filter(|v| v.historical) {
                super::response::timeline(ui, &view.timeline);
                if !view.reward_rows.is_empty() {
                    super::response::table(ui, &project::rewards(&view.reward_rows));
                }
            }
            for mission in history {
                for line in mission {
                    ui.label(line);
                }
                ui.separator();
            }
        });
    }
    if let Some(proposal) = generated.as_ref()
        && let Some(mission) = proposal.mission.as_ref()
    {
        let opportunities = mission.ranked_opportunities();
        if opportunities.len() > 1 {
            widgets::evidence_details(ui, "Alternatives", |ui| {
                super::response::table(ui, &project::comparison(opportunities.iter().copied()));
                for (index, opportunity) in opportunities.iter().skip(1).enumerate() {
                    if index > 0 {
                        ui.separator();
                    }
                    ui.strong(&opportunity.destination);
                    ui.label(&opportunity.action);
                    widgets::footnote(ui, if opportunity.outcome.is_empty() {
                        "Outcome unknown"
                    } else {
                        &opportunity.outcome
                    });
                    if !opportunity.requires.is_empty() {
                        widgets::footnote(ui, &opportunity.requires);
                    }
                    widgets::footnote(ui, &mission.comparison_line(opportunity));
                    ui.push_id(&opportunity.id, |ui| {
                        if !opportunity.evidence.is_empty() {
                            ui.collapsing("Source evidence", |ui| widgets::footnote(ui, &opportunity.evidence));
                        }
                        if editable && memory.mission_available()
                            && let Some(input) = plan_input
                            && let Some(choice) = input.mission_choices(proposal).into_iter()
                                .find(|choice| choice.opportunity_id() == opportunity.id)
                            && widgets::button(ui, "Preview this mission").clicked()
                        {
                            state.reveal_preview = true;
                            state.mission_preview = Some((id, choice));
                            state.plan_expired = false;
                        }
                    });
                }
            });
        }
        let mut shown = std::collections::HashSet::new();
        for reason in mission.exclusions.iter().filter(|s| shown.insert(s.as_str())).take(5) {
            widgets::footnote(ui, reason);
        }
        let options = mission.options();
        if !options.is_empty() {
            egui::CollapsingHeader::new("Opportunity evidence and unverified leads")
                .show(ui, |ui| {
                    for option in options {
                        ui.label(option);
                        ui.add_space(6.0);
                    }
                });
        }
        if !memory.mission_available() {
            ui.small("Accepted missions require explicitly enabled V3 objective storage. See the offline objective storage procedure in the user guide.");
        } else if editable && let Some(input) = plan_input {
            let choices = input.mission_choices(proposal);
            if let Some((objective, choice)) = &state.mission_preview
                && (*objective != id || !choices.contains(choice))
            {
                state.mission_preview = None;
                state.plan_expired = true;
            }
            if state.plan_expired {
                ui.label("Mission evidence changed. Preview the current choice again.");
            }
            if let Some((_, choice)) = &state.mission_preview {
                if std::mem::take(&mut state.reveal_preview) {
                    ui.scroll_to_cursor(Some(egui::Align::Min));
                }
                let accept = widgets::card(ui, "Mission preview", |ui| {
                    ui.strong(choice.destination());
                    ui.label(choice.label());
                    if let Some(offer) = opportunities.iter().find(|o| o.id == choice.opportunity_id()) {
                        ui.label(&offer.requires);
                        widgets::footnote(ui, &mission.comparison_line(offer));
                    }
                    for step in choice.preview_steps() {
                        ui.label(step);
                    }
                    ui.horizontal_wrapped(|ui| {
                        ui.label(format!("Next travel system · {}", choice.preview_system_name()));
                        copy_destination(ui, choice.preview_system_name());
                        let accept = widgets::primary_button(ui, "Accept mission").clicked();
                        let close = widgets::button(ui, "Close preview").clicked();
                        (accept, close)
                    }).inner
                });
                let (accept, close) = accept;
                if accept && input.is_current(proposal) {
                    return Some(Command::AcceptMission(id, choice.clone()));
                }
                if close {
                    state.mission_preview = None;
                }
            } else if let Some((first, more)) = choices.split_first() {
                ui.label(format!("{} / {}", first.label(), first.destination()));
                let label = if matches!(mission.executive_decision(),
                    Some(crate::objectives::executive::Decision::Conditional { .. } | crate::objectives::executive::Decision::Insufficient(_)))
                {
                    "Preview native mission"
                } else {
                    "Preview plan"
                };
                if widgets::primary_button(ui, label).clicked() {
                    state.reveal_preview = true;
                            state.mission_preview = Some((id, first.clone()));
                    state.plan_expired = false;
                }
                if !more.is_empty() {
                    ui.collapsing("Preview another mission", |ui| {
                        for (position, choice) in more.iter().enumerate() {
                            ui.push_id(position, |ui| {
                                let label = format!("{} / {}", choice.label(), choice.destination());
                                if widgets::button(ui, &label).clicked() {
                                    state.reveal_preview = true;
                            state.mission_preview = Some((id, choice.clone()));
                                    state.plan_expired = false;
                                }
                            });
                        }
                    });
                }
            }
        }
    } else if mission_view.is_none() {
        ui.collapsing("Plan", |ui| show_plan_preview(ui, state, id, plan_input));
    }
    if editable {
        ui.add_space(8.0);
        let command = ui
            .horizontal_wrapped(|ui| {
                if widgets::button(ui, "Edit objective").clicked() {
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
                    ui.label(format!(
                        "Estimated additional payout {} Cr",
                        group_unsigned(estimate)
                    ));
                }
            }
        }
    });
    (editable
        && confirmation(
            ui,
            &mut state.confirm,
            Confirm::Delete(id),
            "Delete objective and history",
        ))
    .then_some(Command::Delete(id))
}

fn mission_timeline(
    ui: &mut Ui, objective: &Objective, mission: Option<&crate::objectives::mission::MissionView>,
    reveal: bool, editable: bool, checklist_command: &mut Option<Command>,
) {
    if mission.is_none() && objective.draft.steps.is_empty() {
        return;
    }
    ui.add_space(12.0);
    widgets::card(ui, if mission.is_some() { "Mission progress" } else { "Checklist" }, |ui| {
        if let Some(view) = mission {
            if let Some(summary) = &view.collection {
                ui.label(summary);
            }
            super::response::timeline(ui, &view.timeline);
            ui.add_space(8.0);
            if reveal { ui.scroll_to_cursor(Some(egui::Align::TOP)); }
            ui.push_id(("mission-evidence", objective.id), |ui| {
                widgets::evidence_details_open(ui, "Activities and evidence", reveal, |ui| {
                    if view.progress.is_empty() {
                        ui.label("No journal evidence recorded for this mission yet.");
                    }
                    for line in &view.progress {
                        ui.label(line);
                    }
                });
            });
        }
        if !objective.draft.steps.is_empty() {
            if mission.is_some() {
                ui.strong("Checklist");
            }
            *checklist_command = show_checklist(ui, objective, editable);
        }
    });
}

fn show_opportunity(ui: &mut Ui, opportunity: &crate::objectives::opportunities::Opportunity) {
    ui.strong(format!("{} / {}", opportunity.short_action(), opportunity.destination));
    if !opportunity.outcome.is_empty() {
        ui.label(&opportunity.outcome);
    }
    if !opportunity.requires.is_empty() {
        widgets::footnote(ui, &opportunity.requires);
    }
    ui.push_id(&opportunity.id, |ui| ui.collapsing("Activity and evidence", |ui| {
        ui.label(&opportunity.action);
        if !opportunity.evidence.is_empty() {
            widgets::footnote(ui, &opportunity.evidence);
        }
    }));
}

fn copy_destination(ui: &mut Ui, system: &str) {
    if ui.add_enabled_ui(!crate::launch::local_only(), |ui| {
        widgets::icon_button(ui, egui_phosphor::regular::COPY, "Copy destination system")
    }).inner.clicked() {
        ui.ctx().copy_text(system.to_owned());
    }
}

fn show_checklist(ui: &mut Ui, objective: &Objective, editable: bool) -> Option<Command> {
    if let Some(order)=&objective.draft.fitting {ui.collapsing("Approved loadout and materials",|ui|ui.label(order.requirements()));}
    let current = (objective.status == Status::Running)
        .then(|| objective.draft.steps.iter().position(|step| !step.done)).flatten();
    for (index, step) in objective.draft.steps.iter().enumerate() {
        let mut done = step.done;
        let label = if step.milestone {
            format!("Milestone · {}", step.text)
        } else {
            step.text.clone()
        };
        if ui
            .push_id(index, |ui| {
                ui.horizontal_top(|ui| {
                    let response = ui.add_enabled(editable && objective.draft.fitting.is_none(), egui::Checkbox::new(&mut done, label));
                    let status = if step.done && objective.draft.fitting.is_some() {"Journal verified"} else if step.done { "Commander confirmed" }
                        else if current == Some(index) { "Current" } else { "Pending" };
                    widgets::footnote(ui, status);
                    response
                }).inner
            })
            .inner
            .changed()
        {
            return Some(Command::SetStepDone(objective.id, index, done));
        }
    }
    None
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
    ui.label("Preview the steps, evidence and conditions for this objective.");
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
                    state.plan_error = None;
                }
                Err(error) => {
                    tracing::info!(reason = ?error, "Objective plan preview rejected");
                    state.plan_error = Some((id, error));
                }
            }
        }
    });
    if let Some((objective, error)) = &state.plan_error
        && *objective == id
    {
        ui.label(error.preview_message());
    }
    if state.plan_expired {
        ui.label("Objective details or evidence changed. Preview the plan again to review the latest information.");
    }
    if let Some(plan) = &state.plan {
        render_plan(ui, plan);
    }
}

fn render_plan(ui: &mut Ui, plan: &PlanProposal) {
    widgets::card(ui, "Proposed workflow", |ui| {
        ui.label(match plan.state {
            PlanState::Paused => "Paused. Resume tracking to preview steps for this objective.",
            PlanState::Completed => "Completed. The objective retains its saved progress.",
            PlanState::NeedsVerification => "Some details still need checking.",
            PlanState::ReadyForReview => "Review the steps for your goal.",
        });
        if plan.steps.is_empty() {
            return;
        }
        for (index, step) in plan.steps.iter().enumerate() {
            ui.label(format!("{}. {}", index + 1, plan.step_text(step)));
        }
        ui.collapsing("Requirements, step order and evidence", |ui| {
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
                ui.strong(format!("Step {}", index + 1));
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
    });
}

pub(super) fn fact_label(fact: Fact) -> &'static str {
    match fact {
        Fact::Baseline => "Progress evidence available",
        Fact::SavedConditions => "Saved conditions verified",
        Fact::TargetReached => "Recorded target reached",
        Fact::SurveyAccess => "Survey access and equipment verified",
    }
}

fn draft_details(ui: &mut Ui, draft: &Draft) {
    if let Some(order)=&draft.fitting {
        ui.label("Progress requires later ship, equipment and loadout evidence from the journal.");
        ui.collapsing("Required equipment and engineering",|ui|{
            egui::ScrollArea::vertical().max_height(160.).show(ui,|ui|ui.label(order.requirements()));
        });
    } else {
        ui.label(draft.criterion.summary());
        ui.label(draft.criterion.measurement());
    }
    if !draft.description.trim().is_empty() {
        ui.strong("Purpose");
        ui.label(&draft.description);
    }
    if !draft.constraints.trim().is_empty() {
        ui.strong("Conditions");
        ui.label(&draft.constraints);
        ui.label("Review these conditions yourself as you play.");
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

fn show_notes(
    ui: &mut Ui,
    state: &mut ObjectiveUi,
    memory: &Memory,
    editable: bool,
) -> Option<Command> {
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

pub(crate) enum PlanAction {
    Fleet,
    Modify,
    Replace,
    Keep,
    Decide(bool),
}

pub(crate) fn pending_review(
    ui: &mut Ui,
    plan: &crate::objectives::PendingPlan,
    alternative: Option<&crate::objectives::PendingPlan>,
    ready: bool,
    model: &nexus_model::Model,
) -> Option<PlanAction> {
    let mut action = None;
    egui::CollapsingHeader::new(format!("Pending proposal  /  {}", plan.offer.draft.title))
        .id_salt(("pending-ask-plan", model.source_generation(), model.active_generation()))
        .show(ui, |ui| {
            egui::ScrollArea::vertical().id_salt("pending-plan-details")
                .max_height((ui.available_height()*0.4).max(120.)).show(ui, |ui| {
                    if !plan.explanation.is_empty() {ui.label(&plan.explanation);}
                    let current = plan.current(model);
                    if !current {ui.label("Commander evidence changed. Request a fresh comparison before accepting.");}
                    if current && plan.offer.draft.fitting.is_some() && ui.button("Review shopping list in Fleet").clicked() {
                        action = Some(PlanAction::Fleet);
                    }
                    if ui.button("Modify plan in Ask").clicked() {action = Some(PlanAction::Modify);}
                    if let Some(next) = alternative {
                        ui.strong(format!("Alternative / {}", next.offer.draft.title));
                        ui.label(&next.explanation);
                        draft_details(ui, &next.offer.draft);
                        let applicable = next.current(model);
                        if !applicable {
                            ui.label("The alternative uses older commander evidence. Compare again before replacing the proposal.");
                        }
                        if ui.add_enabled(ready && applicable,egui::Button::new("Replace pending proposal")).clicked() {action = Some(PlanAction::Replace);}
                        if ui.button("Keep original").clicked() {action = Some(PlanAction::Keep);}
                    }
                    if plan.trip.is_some() {
                        ui.label("Refresh income research and preview the trip again before accepting.");
                        if ui.add_enabled(ready, egui::Button::new("Cancel pending mission")).clicked() {
                            action = Some(PlanAction::Decide(false));
                        }
                    } else if let Some(choice) = offer_controls(ui,&plan.offer,ready,plan.native,current) {
                        action = Some(PlanAction::Decide(choice));
                    }
                });
        });
    action
}

#[cfg(test)]
pub fn confirm_offer(ui: &mut Ui, offer: &ObjectiveOffer, ready: bool, from_commander: bool) -> Option<bool> {
    offer_controls(ui, offer, ready, from_commander, true)
}

fn offer_controls(ui: &mut Ui, offer: &ObjectiveOffer, ready: bool, from_commander: bool, current: bool) -> Option<bool> {
    widgets::card(ui, "Review Ask’s proposed objective", |ui| {
        ui.heading(&offer.draft.title);
        if offer.draft.fitting.is_some() {
            let height = (ui.available_height() * 0.29).clamp(80., 230.);
            egui::ScrollArea::vertical()
                .id_salt((
                    "ask-fitting-review",
                    &offer.draft.title,
                    &offer.draft.constraints,
                ))
                .max_height(height)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    ui.label(&offer.draft.description);
                    ui.label(&offer.draft.constraints);
                    ui.collapsing("Required equipment and engineering", |ui| {
                        if let Some(order) = &offer.draft.fitting {
                            ui.label(order.requirements());
                        }
                    });
                });
        } else {
            draft_details(ui, &offer.draft);
        }
        if from_commander {
            ui.label("Save this objective and make it active. Mission acceptance is separate.");
        } else {
            ui.label("Accepting saves a running objective on this computer. To make it Ask’s focus, select Set active in Objectives.");
            ui.label("Rejecting records your decision on this computer.");
        }
        if !ready {
            ui.label("Local saving is unavailable. Check the storage message in Objectives.");
        }
        ui.add_enabled_ui(ready, |ui| {
            ui.horizontal_wrapped(|ui| {
                let accept = if from_commander { "Save and set active" } else { "Accept and save locally" };
                let reject = if from_commander { "Cancel" } else { "Reject proposal" };
                if ui.add_enabled_ui(current, |ui| widgets::primary_button(ui, accept).clicked()).inner {
                    Some(true)
                } else if widgets::button(ui, reject).clicked() {
                    Some(false)
                } else {
                    None
                }
            })
            .inner
        })
        .inner
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::objectives::plan::fixture_input;
    use crate::objectives::{EvidenceKind, Progress};
    use nexus_journal::{Event, EventCtx, Timestamp};

    fn frame() -> egui::RawInput {
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(400.0, 1250.0),
            )),
            ..Default::default()
        }
    }

    fn render(
        ctx: &egui::Context,
        input: egui::RawInput,
        show: impl FnMut(&mut Ui),
    ) -> egui::FullOutput {
        let mut output = ctx.run_ui(input, show);
        output.textures_delta.clear();
        output
    }

    fn click(output: egui::FullOutput, label: &str) -> egui::RawInput {
        let nodes = output.platform_output.accesskit_update.unwrap().nodes;
        let target = nodes
            .iter()
            .find(|(_, node)| node.label() == Some(label) || node.value() == Some(label))
            .map(|(id, _)| *id)
            .unwrap_or_else(|| panic!("missing accessible control {label}"));
        let mut input = frame();
        input.events.push(egui::Event::AccessKitActionRequest(
            egui::accesskit::ActionRequest {
                action: egui::accesskit::Action::Click,
                target_tree: egui::accesskit::TreeId::ROOT,
                target_node: target,
                data: None,
            },
        ));
        input
    }

    fn context() -> egui::Context {
        let ctx = egui::Context::default();
        crate::theme::install(&ctx);
        ctx.all_styles_mut(|style| style.animation_time = 0.0);
        ctx.enable_accesskit();
        ctx
    }

    #[test]
    fn core0307_objectives_replaces_only_on_commander_approval() {
        let ctx = context();
        let (model, mut memory) = crate::objectives::plan::mapping_fixture();
        crate::objectives::populate_recovery_fixture(&mut memory, &model);
        let mut state = ObjectiveUi::default();
        let initial = render(&ctx, frame(), |ui| {
            assert!(show_memory(ui, &mut state, &memory, None, true).is_none());
        });
        let _ = render(&ctx, click(initial, "Approve replacement: Sol · Sol A"), |ui| {
            let command = show_memory(ui, &mut state, &memory, None, true);
            assert!(matches!(
                command, Some(Command::ReplaceMission(1, 1, choice))
                    if choice.destination() == "Sol · Sol A"
            ));
        });
    }

    #[test]
    fn preview_reveals_selected_mission_and_close_without_accepting() {
        let (model, mut memory) = crate::objectives::plan::mapping_fixture();
        memory.enable_fixture_missions();
        let input=fixture_input(&memory,1,&model,true);
        let mut service=crate::objectives::plan::Recommendations::default();
        service.refresh(input,1);
        let input=input.with_recommendations(&service);
        let proposal=input.recommendation(1).unwrap();
        let choice=input.mission_choices(&proposal).into_iter().next().unwrap().clone();
        for width in [620.,940.] {
            let mut state=ObjectiveUi::default();
            state.preview_candidate(1,choice.clone());
            let mut screen=crate::interaction::Screen::new(width,610.);
            let mut draw=|ui:&mut Ui| {
                egui::ScrollArea::vertical().show(ui,|ui|{
                    ui.add_space(1100.);
                    assert!(show_memory(ui,&mut state,&memory,Some(input),true).is_none());
                });
            };
            for _ in 0..30 {screen.frame(vec![],&mut draw);}
            screen.rect("Mission preview");
            screen.rect("Accept mission");
            screen.click("Close preview",&mut draw);
            assert!(state.mission_preview.is_none());
        }
    }

    #[test]
    fn fixed_dashboard_editor_and_recommendation() {
        let (model, memory) = crate::objectives::plan::mapping_fixture();
        let mut state = ObjectiveUi::default();
        let mut screen = crate::interaction::Screen::new(1280., 2000.);
        let input = fixture_input(&memory, 1, &model, true);
        let mut service = crate::objectives::plan::Recommendations::default();
        service.refresh(input, 1);
        let first = input.with_recommendations(&service).recommendation(1).unwrap();
        assert!(ObjectiveUi::proposal_guidance(&first).is_some());
        service.refresh(input, 1);
        assert!(std::sync::Arc::ptr_eq(&first, &input.with_recommendations(&service).recommendation(1).unwrap()));
        let newer = fixture_input(&memory, 2, &model, true);
        assert!(newer.with_recommendations(&service).recommendation(1).is_none());
        service.refresh(newer, 1);
        let fresh = newer.with_recommendations(&service).recommendation(1).unwrap();
        assert!(!std::sync::Arc::ptr_eq(&first, &fresh));
        let choices = newer.mission_choices(&fresh);
        for c in choices {
            let key = c.opportunity_id();
            let chosen = fresh.unique_choice(&model.active().unwrap().location.system, &key).unwrap();
            assert_eq!(chosen, c);
            state.preview_candidate(1, chosen);
            assert_eq!(state.mission_preview.as_ref().unwrap().1, c);
        }
        assert!(fresh.unique_choice("Alpha", "stale").is_none());
        screen.settle(|ui| { show_memory(ui,&mut state,&memory,Some(newer),true); });
        state.dashboard_entry(true);
        assert!(state.editor.as_ref().unwrap().goal_text.is_some());
        state.dashboard_entry(false);
        assert!(state.editor.is_some());
    }

    #[test]
    fn review_opens_mission_and_scope_change_retains_only_display_choice() {
        let mut state = ObjectiveUi::default();
        state.show_active_conversation();
        assert!(state.narrow_conversation);
        state.select_for_review(9);
        assert!(!state.narrow_conversation);
        assert_eq!(state.selected, Some(9));
        state.narrow_conversation = true;
        state.conversation_hidden = true;
        state.note = Some(Note { id: 1, kind: NoteKind::Preference,
            text: "Private draft".into(), share_with_ask: false });
        assert!(state.has_draft());
        state.retire_scope();
        assert!(state.conversation_hidden && !state.narrow_conversation);
        assert!(state.selected.is_none() && !state.has_draft());
    }

    #[test]
    fn fitting_review_scroll_keeps_choices_and_chat_reachable() {
        let offer = ObjectiveOffer {
            draft: crate::refit::fixture_order().0,
        };
        for (w, h, scale) in [
            (1280., 720., 1.),
            (1536., 816., 1.25),
            (1920., 1080., 1.5),
            (960., 720., 1.5),
        ] {
            let mut screen = crate::interaction::Screen::new(w / scale, h / scale);
            screen.ctx.set_pixels_per_point(scale);
            let mut result = None;
            let mut draw = |ui: &mut Ui| {
                if let Some(choice) = confirm_offer(ui, &offer, true, true) {
                    result = Some(choice);
                }
                ui.label("Conversation below");
            };
            screen.settle(&mut draw);
            screen.whole("Save and set active");
            screen.whole("Cancel");
            let edge = screen.rect("Conversation below").bottom();
            assert!(edge < h / scale * 0.75, "{w} {h} {scale} {edge}");
            screen.click("Cancel", &mut draw);
            assert_eq!(result, Some(false));
        }
    }

    #[test]
    fn navigation_evidence_preserves_unsaved_progress_and_reveals_current_records() {
        let (model, mut memory) = crate::objectives::plan::mapping_fixture();
        crate::objectives::populate_mission_fixture(&mut memory, false);
        let id = memory.active.unwrap();
        let mut state = ObjectiveUi { report: "120".into(), selected: Some(42), ..Default::default() };
        state.dashboard_entry(false);
        assert!(!state.review_evidence(id));
        assert_eq!(state.selected, Some(42));
        assert_eq!(state.report, "120");
        state.report.clear();
        assert!(state.review_evidence(id));
        let mut screen = crate::interaction::Screen::new(1300., 3600.);
        let mut draw = |ui: &mut Ui| {
            show_memory(ui, &mut state, &memory, Some(fixture_input(&memory, 1, &model, true)), true);
        };
        for _ in 0..4 { screen.settle(&mut draw); }
        for line in &memory.current_mission(id).unwrap().progress { screen.rect(line); }
        assert!(state.reveal_evidence.is_none());
        assert_eq!(state.selected, Some(id));
    }

    #[test]
    fn fixed_dashboard_mission_evidence() {
        let (model, mut memory) = crate::objectives::plan::mapping_fixture();
        crate::objectives::populate_mission_fixture(&mut memory, false);
        let view = memory.mission_view(memory.active.unwrap()).unwrap();
        let mut state = ObjectiveUi::default();
        let mut screen = crate::interaction::Screen::new(1300., 3600.);
        let mut draw = |ui: &mut Ui| {
            show_memory(ui, &mut state, &memory, Some(fixture_input(&memory, 1, &model, true)), true);
        };
        screen.settle(&mut draw);
        screen.click("Activities and evidence", &mut draw);
        for _ in 0..3 { screen.settle(&mut draw); }
        for step in &view.timeline {
            screen.rect(&step.title);
            for line in &step.evidence { screen.rect(line); }
        }
        for line in &view.progress { screen.rect(line); }
    }

    #[test]
    fn core03d_objective_scroll_position_survives_committed_update() {
        let ctx = context();
        let (model, mut memory) = crate::objectives::plan::mapping_fixture();
        crate::objectives::populate_mission_fixture(&mut memory, false);
        let mut state = ObjectiveUi::default();
        let mut offset = 0.0;
        for (revision, blocked) in [(1, false), (2, false), (3, true)] {
            crate::objectives::populate_mission_fixture(&mut memory, blocked);
            let mut input = frame();
            input.screen_rect.as_mut().unwrap().max.y = 240.0;
            let _ = render(&ctx, input, |ui| {
                let mut scroll = egui::ScrollArea::vertical().id_salt("objectives-scroll-fixture")
                    .auto_shrink([false, false]);
                if revision == 2 {
                    scroll = scroll.vertical_scroll_offset(65.0);
                }
                let area = scroll.show(ui, |ui| {
                    show_memory(ui, &mut state, &memory, Some(fixture_input(&memory, revision, &model, true)), true);
                });
                if revision == 2 {
                    offset = area.state.offset.y;
                    assert!(offset >= 60.0);
                } else if blocked {
                    assert_eq!(offset, area.state.offset.y);
                }
            });
        }
    }

    #[test]
    fn core_regression_01_dashboard_creation_reviews_balance_before_save() {
        let mut state = ObjectiveUi::default();
        state.dashboard_entry(true);
        let editor = state.editor.as_mut().unwrap();
        *editor.goal_text.as_mut().unwrap() =
            "Make as much money as possible in this area. I want 7 billion".into();
        let ctx = context();
        let entry = render(&ctx, frame(), |ui| assert!(editor.show(ui, None, true).is_none()));
        let _ = render(&ctx, click(entry, "Review draft"), |ui| {
            assert!(editor.show(ui, None, true).is_none());
        });
        let Command::CreateActive(draft) = editor.command(true).unwrap() else { panic!() };
        assert_eq!(draft.criterion, Criterion::CreditBalance(7_000_000_000));
        assert!(crate::objectives::goal::researches_income(&draft));
        let manual = Draft { title: draft.title.clone(), criterion: Criterion::Manual(7_000_000_000), ..draft };
        assert!(!crate::objectives::goal::researches_income(&manual));
    }

    #[test]
    fn objective_text_entry_requires_explicit_review_and_activation() {
        let ctx = context();
        let mut editor = Editor::new(None, Draft::default());
        let initial = render(&ctx, frame(), |ui| {
            assert!(editor.show(ui, None, true).is_none())
        });
        let _ = render(&ctx, click(initial, "Describe a goal"), |ui| {
            assert!(editor.show(ui, None, true).is_none());
        });
        *editor.goal_text.as_mut().unwrap() = "Earn another 500M Cr".into();
        let entry = render(&ctx, frame(), |ui| {
            assert!(editor.show(ui, None, true).is_none())
        });
        let _ = render(&ctx, click(entry, "Review draft"), |ui| {
            assert!(editor.show(ui, None, true).is_none());
        });
        assert!(editor.error.as_deref().unwrap().contains("starting point"));
        *editor.goal_text.as_mut().unwrap() =
            "Reach 7B Cr through exploration and exobiology around Colonia\nConditions: Avoid combat".into();
        let entry = render(&ctx, frame(), |ui| {
            assert!(editor.show(ui, None, true).is_none())
        });
        let _ = render(&ctx, click(entry, "Review draft"), |ui| {
            assert!(editor.show(ui, None, true).is_none());
        });
        assert!(editor.interpreted);
        let review = render(&ctx, frame(), |ui| {
            assert!(editor.show(ui, None, true).is_none())
        });
        let mut command = None;
        let _ = render(&ctx, click(review, "Save and make active"), |ui| {
            command = editor.show(ui, None, true);
        });
        let Some(Command::CreateActive(draft)) = command else {
            panic!("explicit activation required");
        };
        assert_eq!(draft.criterion, Criterion::CreditBalance(7_000_000_000));
        assert_eq!(
            draft.description,
            "exploration and exobiology around Colonia"
        );
        assert_eq!(draft.constraints, "Avoid combat");
    }

    #[test]
    fn objective_progress_and_guidance_share_a_row_then_stack() {
        let mut model = Model::default();
        let login = r#"{"Commander":"Fixture","FID":"F1","Credits":5}"#;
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
        model.active_mut().unwrap().exobio.cleared = Some(Timestamp(1));
        let mut memory = Memory::default();
        memory.active = Some(1);
        memory.objectives.push(Objective {
            id: 1,
            draft: crate::objectives::goal::exploration_fortune_fixture(),
            author: Author::Commander,
            status: Status::Running,
            progress: None,
            history: Vec::new(),
        });
        let input = fixture_input(&memory, 1, &model, false);
        for width in [920.0, 385.0] {
            let mut raw = frame();
            raw.screen_rect.as_mut().unwrap().max.x = width;
            let ctx = context();
            let output = render(&ctx, raw, |ui| {
                assert!(
                    show_memory(
                        ui,
                        &mut ObjectiveUi {
                            selected: Some(1),
                            ..Default::default()
                        },
                        &memory,
                        Some(input),
                        true
                    )
                    .is_none()
                );
            });
            let nodes = output.platform_output.accesskit_update.unwrap().nodes;
            let bounds = |label: &str| {
                nodes
                    .iter()
                    .find_map(|(_, node)| {
                        node.label()
                            .or_else(|| node.value())
                            .filter(|text| *text == label)
                            .and_then(|_| node.bounds())
                    })
                    .unwrap_or_else(|| panic!("missing {label}"))
            };
            let details = bounds("Objective details");
            let action = bounds("Next action");
            assert!(details.y0 > action.y1);
            for label in [
                "The available sample list may be incomplete.",
                "Conditions",
                "Progress evidence and refresh",
                "Edit objective",
            ] {
                assert!(
                    nodes
                        .iter()
                        .any(|(_, node)| node.label().or_else(|| node.value()) == Some(label)),
                    "{label}"
                );
            }
            let plan = input.generate(1).unwrap();
            let summary = plan.mission.unwrap().summary();
            assert!(
                nodes
                    .iter()
                    .any(|(_, node)| node.value() == Some(summary.as_str()))
            );
        }
    }

    #[test]
    fn objective_mission_search_destinations_are_visible_in_objectives() {
        let (model, memory, searches) = crate::pages::exobio::evidence::colonia_fixture(true);
        let input = fixture_input(&memory, 1, &model, true).with_searches(&searches);
        let mission = input.generate(1).unwrap().mission.unwrap();
        let ctx = context();
        let mut raw = frame();
        raw.screen_rect.as_mut().unwrap().max.x = 920.0;
        let output = render(&ctx, raw, |ui| {
            let mut state = ObjectiveUi { selected: Some(1), ..Default::default() };
            assert!(show_memory(ui, &mut state, &memory, Some(input), true).is_none());
        });
        let nodes = output.platform_output.accesskit_update.unwrap().nodes;
        let ranked = mission.ranked_opportunities();
        let lead = ranked.first().unwrap();
        for label in [
            format!("{} / {}", lead.short_action(), lead.destination),
            lead.outcome.clone(),
            "Alternatives".to_owned(),
        ] {
            assert!(nodes.iter().any(|(_, node)| node.label().or_else(|| node.value()) == Some(label.as_str())), "{label}");
        }
    }

    #[test]
    fn objective_mission_is_visible_without_opening_the_manual_preview() {
        let (model, memory) = crate::objectives::plan::mapping_fixture();
        let input = fixture_input(&memory, 1, &model, true);
        let mission = input.generate(1).unwrap().mission.unwrap();
        let ctx = context();
        let mut raw = frame();
        raw.screen_rect.as_mut().unwrap().max.x = 920.0;
        let output = render(&ctx, raw, |ui| {
            let mut state = ObjectiveUi {
                selected: Some(1),
                ..Default::default()
            };
            assert!(show_memory(ui, &mut state, &memory, Some(input), true).is_none());
        });
        let nodes = output.platform_output.accesskit_update.unwrap().nodes;
        let ranked = mission.ranked_opportunities();
        let mapping = ranked.first().unwrap();
        for label in [
            format!("{} / {}", mapping.short_action(), mapping.destination),
            mapping.outcome.clone(),
            mapping.requires.clone(),
        ] {
            assert!(nodes.iter().any(|(_, node)| node.label().or_else(|| node.value()) == Some(label.as_str())), "{label}");
        }
    }

    #[test]
    fn core11_mock_strategy_reaches_objectives_native_ask_and_pip_with_the_same_destination() {
        use crate::assistant::AssistantService;
        use crate::objectives::executive::Decision;
        use crate::overlay::{Inputs, Rhythm, Size};
        use nexus_model::context::{Activity, Context};
        let (model, memory, mut searches) = crate::pages::exobio::evidence::colonia_fixture(true);
        let local = fixture_input(&memory, 1, &model, true).with_searches(&searches).generate(1).unwrap();
        let context = local.mission.unwrap().decision_context.unwrap();
        assert!(context.offers.len() >= 2);
        let packet = serde_json::json!({"outcome":"actionable", "candidate":context.offers[1].id,
            "basis":"estimate", "after":context.offers[0].id});
        let decision = Decision::validate(context.clone(), &packet.to_string(), context.offers.len(), &[]).unwrap();
        let display = context.overlay(decision.ranking()).unwrap();
        searches.set_decision(Some((context.clone(), decision)));
        assert_eq!(display.1, context.offers[1].destination);
        let input = fixture_input(&memory,1,&model,true).with_searches(&searches);
        let mission = input.generate(1).unwrap().mission.unwrap();
        let text = mission.summary();
        assert!(text.contains("AI-assisted") && text.contains(&display.1) && text.contains("After journal confirmation"));
        let desktop = render(&self::context(), frame(), |ui| {
            let mut state = ObjectiveUi {selected:Some(1), ..Default::default()};
            assert!(show_memory(ui,&mut state,&memory,Some(input),true).is_none());
        });
        let primary = &context.offers[1];
        let after = &context.offers[0];
        let heading = format!("{} / {}", primary.short_action(), primary.destination);
        let next_phase = format!("After journal confirmation, reassess {} · {}", after.destination, after.action);
        let nodes = desktop.platform_output.accesskit_update.unwrap().nodes;
        for expected in [
            "AI-assisted recommendation",
            heading.as_str(),
            primary.outcome.as_str(),
            next_phase.as_str(),
        ] {
            assert!(
                nodes.iter().any(|(_, node)| node.label().or_else(|| node.value()) == Some(expected)),
                "Objectives is missing {expected:?}",
            );
        }
        let mut ask = AssistantService::default();
        ask.sync_scope(&crate::settings::AiSettings::default(), &model);
        ask.submit_question_with_searches("What's the next step for my active objective?".into(), &model,true,
            Some((&memory,1)),Some(&searches),|_,_|panic!("native request reached provider"));
        assert!(ask.exchanges.last().unwrap().answer.as_ref().unwrap().as_ref().unwrap().contains(&text));
        let pip = Inputs {context: Context {activity:Activity::Space, ..Default::default()},objective:Some(display.clone()),..Default::default()};
        let view = Rhythm::default().view(&pip,false,0.0);
        assert_eq!(view.size,Size::Compact);
        assert!(view.compact.unwrap().trail.iter().any(|p| matches!(p,crate::overlay::Piece::Text(span) if span.text == display.1)));
    }

    #[test]
    fn metric_menu_switches_examples_validates_and_saves_without_activation() {
        let mut screen=crate::interaction::Screen::new(720.,900.);
        for metric in Metric::ALL {
            let mut editor=Editor::new(None,Draft{title:"Local goal".into(),..Default::default()});
            editor.metric=if metric==Metric::Manual {Metric::Credit} else {Metric::Manual};
            editor.target="999".into();
            let before=editor.metric.label();
            let mut result=None;
            let mut draw=|ui:&mut Ui| {
                if let Some(cmd)=editor.show(ui,None,true){result=Some(cmd);}
            };
            screen.settle(&mut draw);
            screen.click(before,&mut draw);
            screen.click(metric.label(),&mut draw);
            screen.rect(metric.example());
            screen.rect(metric.criterion(1).measurement());
            if metric!=Metric::Income {
                screen.rect(metric.target_label());
                screen.click("Save objective",&mut draw);
                assert!(result.is_none() && editor.target.is_empty() && editor.error.is_some());
                editor.target=if metric==Metric::Travel {"Colonia"} else {"12"}.into();
            }
            let mut draw=|ui:&mut Ui| {
                if let Some(cmd)=editor.show(ui,None,true){result=Some(cmd);}
            };
            screen.settle(&mut draw);
            screen.click("Save objective",&mut draw);
            let Some(Command::Create(draft))=result else {panic!("plain save should never activate")};
            let expected=if metric==Metric::Travel {Criterion::Destination("Colonia".into())} else {metric.criterion(12)};
            assert_eq!(draft.criterion,expected);
        }
    }

    #[test]
    fn objective_editor_supports_all_five_measurements_and_exact_grouped_input() {
        for (metric, target, expected) in [
            (
                Metric::Credit,
                "7,000,000,000",
                Criterion::CreditBalance(7_000_000_000),
            ),
            (Metric::Survey, "50", Criterion::ScannedSystems(50)),
            (
                Metric::Exobiology,
                "500000000",
                Criterion::ExobiologyEarnings(500_000_000),
            ),
            (
                Metric::Travel,
                " Colonia ",
                Criterion::Destination("Colonia".into()),
            ),
            (
                Metric::Manual,
                "9,007,199,254,740,993",
                Criterion::Manual(9_007_199_254_740_993),
            ),
        ] {
            let mut editor = Editor::new(
                None,
                Draft {
                    title: "  My goal  ".into(),
                    ..Draft::default()
                },
            );
            editor.metric = metric;
            editor.target = target.into();
            let Command::Create(draft) = editor.command(false).unwrap() else {
                panic!("plain save should create an objective");
            };
            assert_eq!(draft.title, "My goal");
            assert_eq!(draft.criterion, expected);
            assert!(draft.steps.is_empty());
        }

        let mut editor = Editor::new(None, Draft::default());
        assert_eq!(editor.command(false).unwrap_err(), "Give your goal a name.");
        editor.draft.title = "Fixture goal".into();
        for target in [
            "",
            "0",
            "-10",
            "1.5",
            "1,20",
            "1,000 Cr",
            "1,,000",
            "9,223,372,036,854,775,808",
        ] {
            editor.target = target.into();
            assert!(editor.command(false).is_err(), "accepted {target:?}");
        }
        editor.metric = Metric::Travel;
        editor.target = " ".into();
        assert_eq!(
            editor.command(false).unwrap_err(),
            "Enter the name of the destination system."
        );
    }

    #[test]
    fn checklist_validation_recovery_and_milestone_selection() {
        let mut screen = crate::interaction::Screen::new(720., 900.);
        screen.ctx.all_styles_mut(|style| style.animation_time = 0.);
        let mut editor = Editor::new(None, Draft { title: "Review".into(), ..Draft::default() });
        editor.target = "2".into();
        let mut commands = Vec::new();
        let mut draw = |ui: &mut Ui| {
            if let Some(command) = editor.show(ui, None, true) {
                commands.push(command);
            }
        };
        screen.settle(&mut draw);
        screen.click("Checklist (optional)", &mut draw);
        screen.rect("New tasks start unfinished");
        screen.rect("Check off tasks from the objective details.");
        screen.click("Add checklist task", &mut draw);
        screen.whole("Task 1");
        screen.click("Save objective", &mut draw);
        screen.rect("Enter a name for checklist task 1 or remove it.");
        screen.click("Remove", &mut draw);
        assert!(screen.find("Task 1").is_none());
        screen.click("Add checklist task", &mut draw);
        // The text editor counts characters but the persisted title has a byte limit.
        screen.frame(vec![egui::Event::Text("é".repeat(MAX_TITLE / 2 + 1))], &mut draw);
        screen.settle(&mut draw);
        screen.click("Save objective", &mut draw);
        screen.rect("Shorten the name of checklist task 1.");
        screen.click("Remove", &mut draw);
        screen.click("Add checklist task", &mut draw);
        screen.frame(vec![egui::Event::Text("Inspect outfitting".into())], &mut draw);
        screen.settle(&mut draw);
        screen.whole("Inspect outfitting");
        let combo = screen.text.iter().find(|t| t.0 == "Task").unwrap().1;
        screen.click_at(combo.center(), &mut draw);
        let milestone = screen.text.iter().find(|t| t.0 == "Milestone").unwrap().1;
        screen.click_at(milestone.center(), &mut draw);
        let selected = screen.text.iter().find(|t| t.0 == "Milestone").unwrap().1;
        screen.click_at(selected.center(), &mut draw);
        let task = screen.text.iter().find(|t| t.0 == "Task").unwrap().1;
        screen.click_at(task.center(), &mut draw);
        assert!(screen.text.iter().any(|t| t.0 == "Task"));
        assert!(!screen.text.iter().any(|t| t.0 == "Milestone"));
        screen.click_at(combo.center(), &mut draw);
        let milestone = screen.text.iter().find(|t| t.0 == "Milestone").unwrap().1;
        screen.click_at(milestone.center(), &mut draw);
        screen.click("Save objective", &mut draw);
        assert_eq!(commands.len(), 1);
        let Command::Create(saved) = commands.pop().unwrap() else { panic!("unexpected activation") };
        assert_eq!(saved.steps, [Step { text: "Inspect outfitting".into(), milestone: true, done: false }]);
    }

    #[test]
    fn objective_editor_accessible_save_and_activate_and_default_checklist_task() {
        let ctx = context();
        let mut editor = Editor::new(
            None,
            Draft {
                title: "My goal".into(),
                ..Draft::default()
            },
        );
        editor.target = "2".into();
        let first = render(&ctx, frame(), |ui| {
            assert!(editor.show(ui, None, true).is_none());
        });
        let expanded = render(&ctx, click(first, "Checklist (optional)"), |ui| {
            assert!(editor.show(ui, None, true).is_none());
        });
        let _ = render(&ctx, click(expanded, "Add checklist task"), |ui| {
            assert!(editor.show(ui, None, true).is_none());
        });
        assert_eq!(
            editor.draft.steps,
            [Step {
                text: String::new(),
                milestone: false,
                done: false
            }]
        );
        let mut typing = frame();
        typing.events.push(egui::Event::Text("Check instruments".into()));
        let typed = render(&ctx, typing, |ui| {
            assert!(editor.show(ui, None, true).is_none());
        });
        assert_eq!(editor.draft.steps[0].text, "Check instruments");
        let mut command = None;
        let _ = render(&ctx, click(typed, "Save and make active"), |ui| {
            command = editor.show(ui, None, true);
        });
        assert!(
            matches!(&command, Some(Command::CreateActive(draft)) if draft.steps == editor.draft.steps)
        );
        let saved = crate::objectives::reopen_checklist(command.unwrap());
        assert_eq!(saved.steps, editor.draft.steps);
        assert_eq!(saved.title, "My goal");
    }

    #[test]
    fn objective_checklist_click_is_targeted_and_read_only_disables_it() {
        let objective = Objective {
            id: 14,
            draft: Draft {
                steps: vec![Step {
                    text: "Check instruments".into(),
                    milestone: false,
                    done: false,
                }],
                ..Draft::default()
            },
            author: Author::Commander,
            status: Status::Paused,
            progress: None,
            history: Vec::new(),
        };
        let ctx = context();
        let initial = render(&ctx, frame(), |ui| {
            assert!(show_checklist(ui, &objective, true).is_none())
        });
        let mut command = None;
        let clicked = render(&ctx, click(initial, "Check instruments"), |ui| {
            command = show_checklist(ui, &objective, true)
        });
        assert!(matches!(command, Some(Command::SetStepDone(14, 0, true))));
        assert!(
            !objective.draft.steps[0].done,
            "the widget waits for the storage reply"
        );
        let _ = render(&ctx, click(clicked, "Check instruments"), |ui| {
            assert!(show_checklist(ui, &objective, false).is_none())
        });
    }

    #[test]
    fn proposal_continuity_expand_edit_and_return() {
        let model = crate::assistant::type11_model();
        let mut assistant = crate::assistant::AssistantService::default();
        assistant.sync_scope(&crate::settings::AiSettings::default(), &model);
        let mut draft = Draft::default();
        draft.title = "Workshop order".into();
        assistant.stage_native(Some(draft), &model);
        let plan = assistant.objective_offer.as_deref().unwrap();
        let mut screen = crate::interaction::Screen::new(950., 720.);
        let mut edit = false;
        let mut draw = |ui: &mut Ui| {
            if matches!(
                pending_review(ui, plan, None, true, &model),
                Some(PlanAction::Modify)
            ) {
                edit = true;
            }
        };
        screen.settle(&mut draw);
        assert!(!screen.labels().contains(&"Modify plan in Ask"));
        screen.click("Pending proposal  /  Workshop order", &mut draw);
        screen.settle(&mut draw);
        screen.click("Modify plan in Ask", &mut draw);
        screen.frame(vec![], |ui| {
            ui.label("Other workspace");
        });
        screen.settle(&mut draw);
        assert!(edit);
        assert!(
            screen
                .labels()
                .contains(&"Pending proposal  /  Workshop order")
        );
    }

    #[test]
    fn objective_offer_buttons_require_local_storage_and_report_the_explicit_choice() {
        let ctx = context();
        let offer = ObjectiveOffer {
            draft: Draft {
                title: "Exploration fund".into(),
                description: "Fund a longer stay in Colonia".into(),
                constraints: "Avoid combat".into(),
                criterion: Criterion::CreditBalance(7_000_000_000),
                ..Draft::default()
            },
        };
        for (label, accept) in [
            ("Accept and save locally", true),
            ("Reject proposal", false),
        ] {
            let output = render(&ctx, frame(), |ui| {
                assert_eq!(confirm_offer(ui, &offer, true, false), None)
            });
            let mut choice = None;
            let _ = render(&ctx, click(output, label), |ui| {
                choice = confirm_offer(ui, &offer, true, false)
            });
            assert_eq!(choice, Some(accept));
        }
        let output = render(&ctx, frame(), |ui| {
            assert_eq!(confirm_offer(ui, &offer, true, false), None)
        });
        let _ = render(&ctx, click(output, "Accept and save locally"), |ui| {
            assert_eq!(confirm_offer(ui, &offer, false, false), None)
        });
    }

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
        let input = fixture_input(&memory, 1, &model, false);
        let mut state = ObjectiveUi {
            selected: Some(1),
            ..Default::default()
        };
        let ctx = context();
        let initial = render(&ctx, frame(), |ui| {
            assert!(show_memory(ui, &mut state, &memory, Some(input), false).is_none());
        });
        let mut nodes = initial
            .platform_output
            .accesskit_update
            .as_ref()
            .unwrap()
            .nodes
            .clone();
        assert!(state.plan.is_none());
        let expanded = render(&ctx, click(initial, "Plan"), |ui| {
            assert!(show_memory(ui, &mut state, &memory, Some(input), false).is_none());
        });
        let preview = render(&ctx, click(expanded, "Preview plan"), |ui| {
            assert!(show_memory(ui, &mut state, &memory, Some(input), false).is_none());
        });
        assert!(state.plan.is_some());
        nodes.extend(
            preview
                .platform_output
                .accesskit_update
                .as_ref()
                .unwrap()
                .nodes
                .clone(),
        );
        let details = render(
            &ctx,
            click(preview, "Requirements, step order and evidence"),
            |ui| {
                assert!(show_memory(ui, &mut state, &memory, Some(input), false).is_none());
            },
        );
        nodes.extend(details.platform_output.accesskit_update.unwrap().nodes);
        let labels: Vec<_> = nodes
            .iter()
            .filter_map(|(_, node)| node.label().or_else(|| node.value()))
            .collect();
        let AssessmentResult::Assessed(assessment) = input.assess(Selection::Active) else {
            panic!("expected assessment");
        };
        for label in [
            "Objective details".into(),
            "Next action".into(),
            "Checklist".into(),
            "Training ship only".into(),
            "Proposed workflow".into(),
            "Some details still need checking.".into(),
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
        let _ = render(&ctx, frame(), |ui| {
            let updated = fixture_input(&memory, 2, &model, false);
            assert!(show_memory(ui, &mut state, &memory, Some(updated), false).is_none());
        });
        assert!(state.plan.is_none());
        assert!(state.plan_expired);
    }
}
