# Objectives source items

These spans pin the alpha.14 interface at `fe76f6efac9a2bb06d1cc9a853518498a0929fdc`. Entries list literal labels, choices, messages and selected binding expressions. A source line with a formatter or generated row includes its underlying data, conditions, default state and available actions. The linked full span governs each item and captures dynamic values and branches that do not have a literal label. Short excerpts omit source formatting.

For each item, apply the destination row in the [mandatory UI parity register](../UI_PARITY_REGISTER.md). The same-page region and checks in that row apply to each linked span. Preserve original trigger/visibility and keyboard/pointer access. Runtime parity evidence is pending DESIGN-02.

## Criteria, editor, store/memory, active objective, mission guidance, rewards, previews and confirmations

[pages/objectives.rs, lines 1–2067](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/objectives.rs#L1-L2067)

### label

[Source lines 61–71](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/objectives.rs#L61-L71)

- L61 · `fn label(self) -> &'static str {`
- L63 · Maximize ongoing income
- L64 · Reach a credit balance
- L65 · Fully survey systems
- L66 · Total exobiology sales
- L67 · Arrive in a system
- L68 · Enter my own total

### target_label

[Source lines 72–82](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/objectives.rs#L72-L82)

- L75 · Target credit balance (Cr)
- L76 · Target number of fully surveyed systems
- L77 · Target earnings (Cr)
- L78 · Destination system name
- L79 · Target total

### example

[Source lines 83–97](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/objectives.rs#L83-L97)

- L85 · For example, earn as many credits as possible near your current system.
- L86 · For example, build your balance to 7,000,000,000 Cr.
- L88 · For example, fully survey 50 systems with the Full Spectrum System Scanner.
- L91 · For example, sell 500,000,000 Cr worth of samples to Vista Genomics.
- L93 · For example, arrive in Colonia.
- L94 · For example, log 5 practice flights.

### command

[Source lines 148–197](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/objectives.rs#L148-L197)

- L152 · Give your goal a name.
- L155 · Shorten the goal name.
- L158 · Shorten the purpose or conditions.
- L163 · Enter the name of the destination system.
- L166 · Shorten the destination system name.
- L173 · `.filter(|n| (1..=i64::MAX as u64).contains(n))`
- L175 · Enter a whole number greater than zero, such as 50 or 1,000,000. Omit units.
- L183 · Enter a name for checklist task {task} or remove it.
- L187 · Shorten the name of checklist task {task}.

### show

[Source lines 198–353](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/objectives.rs#L198-L353)

- L205 · Describe a goal — `ui.heading("Describe a goal");`
- L206 · Describe what you want to achieve. Include any time limit, restrictions or preferences. — `ui.label("Describe what you want to achieve. Include any time limit, restrictions or preferences.");`
- L207 · Try Make as many credits as possible without combat, Reach 7B Cr through exploration and exobiology around Colonia, Fully survey 50 systems total, Reach 500M Cr in total exobiology sales, A… — `ui.small("Try Make as many credits as possible without combat, Reach 7B Cr through exploration and exobiology around Colonia, Fully survey 50 systems total, Reach 500M C…`
- L214 · `ui.colored_label(crate::theme::pal::WARN, error);`
- L218 · Review draft
- L220 · Back to manual entry — `} else if widgets::button(ui, "Back to manual entry").clicked() {`
- L243 · `ui.heading(if self.id.is_some() {`
- L244 · Edit objective
- L246 · Review objective draft
- L248 · New objective
- L254 · Describe a goal — `&& widgets::button(ui, "Describe a goal").clicked()`
- L260 · What do you want to achieve? — `ui.label("What do you want to achieve?");`
- L263 · e.g. Build my exploration fund — `.hint_text("e.g. Build my exploration fund")`
- L266 · How will you measure it? — `ui.label("How will you measure it?");`
- L268 · objective_metric — `egui::ComboBox::from_id_salt("objective_metric")`
- L269 · `.selected_text(self.metric.label())`
- L272 · `ui.selectable_value(&mut self.metric, metric, metric.label());`
- L278 · `ui.label(self.metric.criterion(1).measurement());`
- L279 · `ui.label(self.metric.example());`
- L281 · `ui.label(self.metric.target_label());`
- L285 · Purpose and conditions (optional)
- L286 · purpose_and_conditions
- L289 · Purpose — `ui.label("Purpose");`
- L292 · e.g. Fund a longer exploration trip — `.hint_text("e.g. Fund a longer exploration trip")`
- L296 · Conditions you want to follow — `ui.label("Conditions you want to follow");`
- L299 · e.g. Stay near Colonia and avoid combat — `.hint_text("e.g. Stay near Colonia and avoid combat")`
- L303 · Praetorium keeps these as reminders for you to review. — `ui.label("Praetorium keeps these as reminders for you to review.");`
- L305 · Checklist (optional) — `ui.collapsing("Checklist (optional)", |ui| self.checklist(ui));`
- L308 · `ui.colored_label(crate::theme::pal::WARN, error);`
- L311 · This objective changed while you were editing. Close the editor and reopen the latest version. — `ui.label("This objective changed while you were editing. Close the editor and reopen the latest version.");`
- L316 · `ui.label(format!(`
- L317 · Save and make active switches Ask’s focus from “{}” to this new goal.
- L321 · Make this goal active to make it Ask’s default objective. — `ui.label("Make this goal active to make it Ask’s default objective.");`
- L327 · Save and make active
- L330 · Save objective — `widgets::button(ui, "Save objective")`
- L332 · Save objective

### checklist

[Source lines 354–394](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/objectives.rs#L354-L394)

- L355 · New tasks start unfinished. Choose Milestone for a major checkpoint, such as reaching Colonia. — `ui.label("New tasks start unfinished. Choose Milestone for a major checkpoint, such as reaching Colonia.");`
- L356 · Check off tasks from the objective details. — `ui.label("Check off tasks from the objective details.");`
- L361 · Task {} — `ui.label(format!("Task {}", index + 1));`
- L363 · task_kind — `egui::ComboBox::from_id_salt("task_kind")`
- L364 · Milestone · Task
- L366 · Task — `ui.selectable_value(&mut step.milestone, false, "Task");`
- L367 · Milestone — `ui.selectable_value(&mut step.milestone, true, "Milestone");`
- L369 · Remove — `if ui.small_button("Remove").clicked() {`
- L381 · Add checklist task

### show

[Source lines 417–530](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/objectives.rs#L417-L530)

- L428 · Objective storage — `let reload = crate::widgets::card(ui, "Objective storage", |ui| {`
- L429 · `ui.label(message);`
- L430 · Reload objectives and notes — `bound && crate::widgets::button(ui, "Reload objectives and notes").clicked()`
- L436 · Objective storage — `crate::widgets::card(ui, "Objective storage", |ui| {`
- L437 · `ui.label(message);`
- L445 · `ui.label(`
- L446 · Choose your Elite Dangerous journal folder and load your commander to use Objectives.
- L452 · Loading objectives and notes… — `ui.label("Loading objectives and notes…");`
- L491 · Active objective planning — `widgets::card(ui, "Active objective planning", |ui| {`
- L492 · `ui.label(egui::RichText::new(status).color(crate::theme::pal::WARN));`
- L493 · `ui.label(detail);`
- L513 · Manage saved data — `.collapsing("Manage saved data", |ui| {`
- L518 · Reset damaged objectives and notes

### show_memory

[Source lines 531–653](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/objectives.rs#L531-L653)

- L540 · `ui.label(if accepted {`
- L541 · Ask’s proposed objective was saved locally.
- L543 · Ask’s proposal was rejected.
- L545 · Dismiss — `if ui.small_button("Dismiss").clicked() {`
- L551 · `let initial = state.selected.filter(|id| memory.objective(*id).is_some());`
- L557 · Active objective — {} — `.link(format!("Active objective — {}", active.draft.title))`
- L564 · No active objective selected. — `ui.label("No active objective selected.");`
- L567 · New objective — `if editable && ui.button("New objective").clicked() {`
- L571 · View objective — `ui.label("View objective");`
- L573 · saved_objectives — `egui::ComboBox::from_id_salt("saved_objectives")`
- L574 · Choose an objective
- L580 · Active
- L582 · `objective.status.label()`
- L584 · `ui.selectable_value(`
- L587 · {} · {status}
- L603 · Close editor — `if ui.button("Close editor").clicked() {`
- L631 · Create an objective to track your next goal. — `ui.label("Create an objective to track your next goal.");`
- L633 · No saved objectives. — `ui.label("No saved objectives.");`
- L637 · Contextual memory — `.collapsing("Contextual memory", |ui| {`
- L647 · Manage saved data — `.collapsing("Manage saved data", |ui| manage_memory(ui, state, memory))`

### show_objective

[Source lines 654–1061](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/objectives.rs#L654-L1061)

- L664 · `ui.heading(&objective.draft.title);`
- L666 · Created by you
- L667 · Accepted Ask proposal
- L670 · Active objective
- L672 · `objective.status.label()`
- L674 · {status} · {author} — `ui.label(format!("{status} · {author}"));`
- L681 · `let generated = if let Some(input) = plan_input.filter(|_| active && !has_current_mission) {`
- L684 · `let proposal = input.generate(id).ok().filter(|p| p.mission.is_some()).map(std::sync::Arc::new);`
- L692 · Next action — `widgets::card(ui, "Next action", |ui| {`
- L693 · `if let Some(view) = mission_view.as_ref().filter(|_| has_current_mission) {`
- L694 · `ui.strong(&view.status);`
- L696 · `ui.label(action);`
- L698 · `if let Some(line) = plan_input.and_then(|input| input.recovery_line(id)) { ui.label(line); }`
- L703 · Approving a replacement keeps your earlier mission and its verified steps in mission history. — `ui.small("Approving a replacement keeps your earlier mission and its verified steps in mission history.");`
- L705 · replacement
- L707 · Approve replacement: {} — `if widgets::button(ui, &format!("Approve replacement: {}", choice.destination())).clicked() {`
- L710 · Copy system — `if ui.small_button("Copy system").clicked() {`
- L711 · `ui.ctx().copy_text(choice.system_name().to_owned());`
- L717 · Finish early · Abandon mission
- L718 · `if editable && widgets::button(ui, finish).clicked() {`
- L725 · Preparation or verification required — `widgets::footnote(ui, "Preparation or verification required");`
- L728 · `widgets::footnote(ui, &candidate.action);`
- L731 · Preparation — `ui.collapsing("Preparation", |ui| { ui.label(&step.action); });`
- L735 · `ui.label(gap.message());`
- L737 · Available native opportunity — `ui.collapsing("Available native opportunity", |ui| show_opportunity(ui, native));`
- L741 · Native recommendation · AI-assisted recommendation — `widgets::footnote(ui, if mission.ai_source_local() { "Native recommendation" } else { "AI-assisted recommendation" });`
- L747 · `widgets::footnote(ui, advice.rationale());`
- L750 · `widgets::footnote(ui, &phase);`
- L754 · `ui.label(mission.opportunity_summary());`
- L760 · `widgets::footnote(ui, status);`
- L762 · Research evidence — `ui.collapsing("Research evidence", |ui| {`
- L764 · `widgets::footnote(ui, line);`
- L769 · Mission steps — `ui.collapsing("Mission steps", |ui| {`
- L771 · `ui.label(action);`
- L776 · `ui.label(assessment.next_text());`
- L778 · See Progress evidence and refresh for how to update the journal evidence. — `ui.small("See Progress evidence and refresh for how to update the journal evidence.");`
- L786 · Total completed — `ui.label("Total completed");`
- L789 · Record progress
- L790 · `value.filter(|_| click).map(|value| Command::Report(id, value))`
- L794 · Checklist — `ui.strong("Checklist");`
- L802 · Mission progress · Latest mission — `widgets::card(ui, if has_current_mission { "Mission progress" } else { "Latest mission" }, |ui| {`
- L804 · `ui.strong(&view.status);`
- L807 · `ui.label(reward);`
- L810 · `ui.label(summary);`
- L812 · Activities and evidence — `ui.collapsing("Activities and evidence", |ui| {`
- L814 · `ui.label(line);`
- L819 · Progress
- L820 · `ui.strong(objective.draft.criterion.summary());`
- L822 · Conditions — `ui.strong("Conditions");`
- L823 · `ui.label(&objective.draft.constraints);`
- L826 · `ui.label(&objective.draft.description);`
- L830 · `ui.label(message);`
- L834 · `ui.label(assessment.progress_text());`
- L839 · Commander report
- L840 · Last recorded progress
- L841 · Journal evidence
- L844 · `egui::ProgressBar::new(fraction)`
- L845 · {:.0}% ? {basis}
- L849 · `ui.label(tracked);`
- L852 · `ui.label(estimate);`
- L855 · `ui.small(freshness);`
- L862 · `ui.small(notice);`
- L866 · Progress evidence and refresh
- L868 · Progress evidence
- L870 · `ui.collapsing(evidence_title, |ui| {`
- L871 · `ui.label(objective.draft.criterion.measurement());`
- L873 · `ui.label(refresh);`
- L882 · Last transaction applied to the tracked estimate
- L894 · Earlier missions — `ui.collapsing("Earlier missions", |ui| {`
- L897 · `ui.label(line);`
- L908 · Alternatives — `ui.collapsing("Alternatives", |ui| {`
- L910 · `ui.strong(&opportunity.destination);`
- L911 · `ui.label(&opportunity.action);`
- L913 · `widgets::footnote(ui, &opportunity.outcome);`
- L918 · `let options = mission.options();`
- L920 · Opportunity evidence and unverified leads
- L923 · `ui.label(option);`
- L929 · Accepted missions require explicitly enabled V3 objective storage. See the offline objective storage procedure in the user guide. — `ui.small("Accepted missions require explicitly enabled V3 objective storage. See the offline objective storage procedure in the user guide.");`
- L931 · `let choices = input.mission_choices(proposal);`
- L939 · Mission evidence changed. Preview the current choice again. — `ui.label("Mission evidence changed. Preview the current choice again.");`
- L942 · Mission preview — `let accept = widgets::card(ui, "Mission preview", |ui| {`
- L943 · `ui.strong(choice.destination());`
- L945 · `ui.label(step);`
- L948 · Next travel system · {} — `ui.label(format!("Next travel system · {}", choice.preview_system_name()));`
- L950 · Accept mission
- L951 · Close preview — `let close = widgets::button(ui, "Close preview").clicked();`
- L966 · `ui.label(first.destination());`
- L967 · Preview native mission
- L969 · Preview plan
- L976 · Preview another mission — `ui.collapsing("Preview another mission", |ui| {`
- L980 · `if widgets::button(ui, &label).clicked() {`
- L991 · Plan — `ui.collapsing("Plan", |ui| show_plan_preview(ui, state, id, plan_input));`
- L997 · Edit objective — `if widgets::button(ui, "Edit objective").clicked() {`
- L1003 · Set active — `.button("Set active")`
- L1004 · `.on_hover_text(`
- L1005 · Make this the default objective when you ask about your active goal.
- L1011 · Pause — `if ui.button("Pause").clicked() {`
- L1014 · Resume — `} else if objective.status == Status::Paused && ui.button("Resume").clicked() {`
- L1017 · Complete — `if objective.status != Status::Completed && ui.button("Complete").clicked() {`
- L1027 · Objective history — `ui.collapsing("Objective history", |ui| {`
- L1029 · No history yet. — `ui.label("No history yet.");`
- L1032 · `ui.label(format!(`
- L1035 · `entry.change.label()`
- L1037 · Recorded at {} (UTC) — `.on_hover_text(format!("Recorded at {} (UTC)", entry.at.to_iso()));`
- L1040 · Evidence from {} — `ui.label(format!("Evidence from {}", local_time(at)))`
- L1041 · Original evidence time {} (UTC) — `.on_hover_text(format!("Original evidence time {} (UTC)", at.to_iso()));`
- L1044 · `ui.label(format!(`
- L1045 · Estimated additional payout {} Cr
- L1057 · Delete objective and history

### show_opportunity

[Source lines 1062–1077](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/objectives.rs#L1062-L1077)

- L1065 · `ui.label(&opportunity.outcome);`
- L1068 · `widgets::footnote(ui, &opportunity.requires);`
- L1070 · Activity and evidence — `ui.push_id(&opportunity.id, |ui| ui.collapsing("Activity and evidence", |ui| {`
- L1071 · `ui.label(&opportunity.action);`
- L1073 · `widgets::footnote(ui, &opportunity.evidence);`

### copy_destination

[Source lines 1078–1085](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/objectives.rs#L1078-L1085)

- L1080 · Copy destination system
- L1082 · `ui.ctx().copy_text(system.to_owned());`

### show_checklist

[Source lines 1086–1106](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/objectives.rs#L1086-L1106)

- L1090 · Milestone · {}

### show_plan_preview

[Source lines 1107–1156](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/objectives.rs#L1107-L1156)

- L1110 · `ui.label(`
- L1111 · Plan preview is temporarily unavailable while objective evidence is checked.
- L1124 · Preview the steps, evidence and conditions for this objective. — `ui.label("Preview the steps, evidence and conditions for this objective.");`
- L1127 · Hide plan preview — `if crate::widgets::button(ui, "Hide plan preview").clicked() {`
- L1130 · Preview plan — `} else if crate::widgets::button(ui, "Preview plan").clicked() {`
- L1138 · Objective plan preview rejected
- L1147 · `ui.label(error.preview_message());`
- L1150 · Objective details or evidence changed. Preview the plan again to review the latest information. — `ui.label("Objective details or evidence changed. Preview the plan again to review the latest information.");`

### render_plan

[Source lines 1157–1221](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/objectives.rs#L1157-L1221)

- L1158 · Proposed workflow — `widgets::card(ui, "Proposed workflow", |ui| {`
- L1159 · `ui.label(match plan.state {`
- L1160 · Paused. Resume tracking to preview steps for this objective.
- L1161 · Completed. The objective retains its saved progress.
- L1162 · Some details still need checking.
- L1163 · Review the steps for your goal.
- L1171 · Requirements, step order and evidence — `ui.collapsing("Requirements, step order and evidence", |ui| {`
- L1174 · Satisfied
- L1175 · Unmet
- L1176 · Unknown
- L1178 · {} · {state} — `ui.label(format!("{} · {state}", fact_label(prerequisite.fact)));`
- L1183 · `progress.recorded.source.label(),`
- L1188 · Step {} — `ui.strong(format!("Step {}", index + 1));`
- L1201 · After step {predecessors} — `ui.small(format!("After step {predecessors}"));`
- L1209 · Blocked · {} — `ui.small(format!("Blocked · {}", fact_label(prerequisite.fact)));`
- L1212 · Verify first · {} — `ui.small(format!("Verify first · {}", fact_label(prerequisite.fact)));`

### fact_label

[Source lines 1222–1230](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/objectives.rs#L1222-L1230)

- L1224 · Progress evidence available
- L1225 · Saved conditions verified
- L1226 · Recorded target reached
- L1227 · Survey access and equipment verified

### draft_details

[Source lines 1231–1244](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/objectives.rs#L1231-L1244)

- L1232 · `ui.label(draft.criterion.summary());`
- L1233 · `ui.label(draft.criterion.measurement());`
- L1235 · Purpose — `ui.strong("Purpose");`
- L1236 · `ui.label(&draft.description);`
- L1239 · Conditions — `ui.strong("Conditions");`
- L1240 · `ui.label(&draft.constraints);`
- L1241 · Review these conditions yourself as you play. — `ui.label("Review these conditions yourself as you play.");`

### local_time

[Source lines 1245–1248](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/objectives.rs#L1245-L1248)

- L1246 · %d %b %Y, %H:%M:%S

### evidence

[Source lines 1249–1257](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/objectives.rs#L1249-L1257)

- L1251 · {source} · {} — `ui.label(format!("{source} · {}", local_time(at)))`
- L1252 · Original evidence time {} (UTC) — `.on_hover_text(format!("Original evidence time {} (UTC)", at.to_iso()));`
- L1254 · {source} · No evidence timestamp recorded — `ui.label(format!("{source} · No evidence timestamp recorded"));`

### show_notes

[Source lines 1258–1347](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/objectives.rs#L1258-L1347)

- L1265 · Save preferences and decisions you want to remember, such as where you prefer to practise. — `ui.label("Save preferences and decisions you want to remember, such as where you prefer to practise.");`
- L1267 · How sharing with Ask works — `ui.collapsing("How sharing with Ask works", |ui| {`
- L1268 · Notes are saved on this computer. To let your Ask provider see a matching note, enable sharing on the note and allow objective and memory lookup for that question in Ask. Leave passwords an… — `ui.label("Notes are saved on this computer. To let your Ask provider see a matching note, enable sharing on the note and allow objective and memory lookup for that quest…`
- L1271 · New note — `if editable && ui.button("New note").clicked() {`
- L1281 · Note type — `ui.label("Note type");`
- L1282 · Preference — `ui.selectable_value(&mut note.kind, NoteKind::Preference, "Preference");`
- L1283 · Decision — `ui.selectable_value(&mut note.kind, NoteKind::Decision, "Decision");`
- L1285 · Note text — `ui.label("Note text");`
- L1291 · `ui.checkbox(`
- L1293 · Allow Ask to find this note when I give permission
- L1295 · Save note — `if ui.button("Save note").clicked() {`
- L1299 · Close note editor — `if ui.button("Close note editor").clicked() {`
- L1305 · `ui.label(format!(`
- L1307 · `note.kind.label(),`
- L1309 · Ask can search with permission
- L1311 · Local only
- L1314 · `ui.label(&note.text);`
- L1315 · Edit note — `if editable && ui.button("Edit note").clicked() {`
- L1322 · Ask proposal decisions — `ui.heading("Ask proposal decisions");`
- L1326 · Accepted
- L1328 · Rejected
- L1330 · `ui.collapsing(`
- L1332 · {status} · {} · {}
- L1341 · Original time {} (UTC) — `.on_hover_text(format!("Original time {} (UTC)", proposal.at.to_iso()));`

### manage_memory

[Source lines 1348–1403](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/objectives.rs#L1348-L1403)

- L1349 · Permanently remove saved notes, proposal decisions or history for this commander and journal folder. — `ui.label("Permanently remove saved notes, proposal decisions or history for this commander and journal folder.");`
- L1353 · `ui.label(&note.text);`
- L1358 · Delete note
- L1368 · proposal
- L1369 · `ui.label(format!(`
- L1370 · Ask proposal — {} · {}
- L1378 · Delete proposal decision
- L1391 · Clear notes, proposal decisions and objective history
- L1399 · Delete all objectives, history, notes and decisions for this journal folder

### confirmation

[Source lines 1404–1420](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/objectives.rs#L1404-L1420)

- L1406 · `if ui.button(label).clicked() {`
- L1412 · Confirm: {label} — `let accepted = ui.button(format!("Confirm: {label}")).clicked();`
- L1413 · Cancel — `if accepted || ui.button("Cancel").clicked() {`

### confirm_offer

[Source lines 1421–2067](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/objectives.rs#L1421-L2067)

- L1421 · `pub fn confirm_offer(ui: &mut Ui, offer: &ObjectiveOffer, ready: bool, from_commander: bool) -> Option<bool> {`
- L1422 · Review Ask’s proposed objective — `widgets::card(ui, "Review Ask’s proposed objective", |ui| {`
- L1423 · `ui.heading(&offer.draft.title);`
- L1426 · Set this as your active income objective. — `ui.label("Set this as your active income objective.");`
- L1428 · Accepting saves a running objective on this computer. To make it Ask’s focus, select Set active in Objectives. — `ui.label("Accepting saves a running objective on this computer. To make it Ask’s focus, select Set active in Objectives.");`
- L1429 · Rejecting records your decision on this computer. — `ui.label("Rejecting records your decision on this computer.");`
- L1432 · Local saving is unavailable. Check the storage message in Objectives. — `ui.label("Local saving is unavailable. Check the storage message in Objectives.");`
- L1436 · Save and set active · Accept and save locally
- L1437 · Cancel · Reject proposal
- L1440 · `} else if widgets::button(ui, reject).clicked() {`

## Mission conversation pane sizing, scope, setup and context

[app.rs, lines 826–876](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/app.rs#L826-L876)

### Declarations and enclosing branches

[Source lines 826–876](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/app.rs#L826-L876)

- L830 · Hide conversation · Show conversation
- L831 · `if widgets::button(ui, action).clicked() {`
- L839 · objectives-conversation-right
- L845 · Active objective · Selected inactive objective
- L846 · Conversation · {scope} · {} — `widgets::footnote(ui, &format!("Conversation · {scope} · {}", objective.draft.title));`
- L848 · `widgets::footnote(ui, &mission);`
- L851 · Conversation · No objective selected — `widgets::footnote(ui, "Conversation · No objective selected");`
- L860 · page

## Reward visibility and partial or unmatched sale evidence

[objectives/mission/outcome.rs, lines 341–578](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/objectives/mission/outcome.rs#L341-L578)

### Declarations and enclosing branches

[Source lines 341–357](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/objectives/mission/outcome.rs#L341-L357)

- L346 · · {} if first logged
- L349 · Search estimate · {name} · {} base{conditional}
- L353 · Accepted reward estimate · unknown
- L354 · Replacement reward estimate · unknown

### lines

[Source lines 358–479](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/objectives/mission/outcome.rs#L358-L479)

- L376 · Mapping reward · unknown · map verified, sellable value unverified
- L378 · Mapping
- L381 · Biology
- L398 · Vista base versus estimated base · {difference}
- L401 · Vista base comparison unavailable · the predicted species match is unverified.
- L416 · Wall time to finish or close · {}
- L436 · Confirmed Vista receipts {} · Expenses {} · Net {} · Net Cr/h {}
- L437 · unknown
- L439 · 0 Cr recorded through Vista sale
- L441 · unknown
- L443 · unknown
- L445 · `.filter(|(_, seconds)| *seconds > 0)`
- L447 · unknown
- L453 · Vista cash result over {} from acceptance, including return time.
- L458 · Review this attempt alongside the next mission. Each attempt keeps its own estimate and journal evidence.
- L460 · Review the lost data before choosing another trip. Only a confirmed sale contributes receipts.
- L462 · Check the sample at Vista Genomics. A unique itemized sale can verify the payout.
- L466 · The sale could not be linked to this mission. Check the specialist sale history for commander totals.
- L468 · Check Exploration → Unsold data after the recorded death. Attributable mapping loss is unknown.
- L470 · Check Exploration → Unsold data. Cartographic sale totals may cover several bodies.
- L472 · Journal coverage is incomplete for this attempt. Use verified steps and treat remaining rewards as unknown.
- L474 · Compare missions using confirmed receipts and covered costs. Check return distance before committing to a destination.

### collection_lines

[Source lines 480–544](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/objectives/mission/outcome.rs#L480-L544)

- L512 · Biology reward · held {held} · {} estimated base
- L513 · unknown
- L516 · Biology reward · redeemed {} across {redeemed} species
- L517 · unknown
- L520 · Biology reward · {unknown} unknown · {lost} lost
- L526 · Elapsed activity from arrival · {}
- L529 · Arrival through latest confirmed Vista redemption · {}
- L534 · Fuel recorded while holding mission samples · {}
- L535 · `let verified_net = latest.filter(|record| record.no_spend && !track.gap && held == 0 && unknown == 0)`
- L538 · Additional expenses and net proceeds · unknown
- L539 · Vista proceeds less recorded expenses · {net} Cr

### reward_line

[Source lines 545–577](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/objectives/mission/outcome.rs#L545-L577)

- L552 · %d %b %Y, %H:%M:%S
- L555 · {label} reward · unknown attribution after sale · {at}
- L558 · {label} reward · unknown loss after journal death · {at}
- L560 · {label} reward · lost · journal death {at}
- L562 · {label} reward · redeemed {} ({} base, {} bonus) · Vista journal {at}
- L571 · {label} reward · held at last verified checkpoint · payout unknown
- L573 · {label} reward · held when recorded · current status unknown
- L574 · {label} reward · unknown · no verified acquisition

## Shared mission conversation renderer

[pages/ask.rs, lines 343–599](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/ask.rs#L343-L599)

### chat

[Source lines 343–377](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/ask.rs#L343-L377)

- L347 · Local answers — `ui.label(if ready { provider.label() } else { "Local answers" });`
- L348 · `if let Some(m) = svc.model.as_ref().filter(|_| ready) {`
- L349 · Last model to answer successfully with these settings. — `widgets::badge(ui, m, pal::DIM).on_hover_text("Last model to answer successfully with these settings.");`
- L352 · Assistant settings
- L355 · What Ask can see and do
- L358 · New conversation
- L366 · ask-tools

### conversation

[Source lines 383–513](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/ask.rs#L383-L513)

- L386 · Waiting for the previous task to finish stopping. — `widgets::footnote(ui, "Waiting for the previous task to finish stopping.");`
- L393 · ask-chat
- L400 · Ask about the recommendation, next step, sampling progress or rewards. — `widgets::footnote(ui, "Ask about the recommendation, next step, sampling progress or rewards.");`
- L402 · What do you want to do, Commander? — `widgets::empty(ui, icon::SPARKLE, "What do you want to do, Commander?", if !ready {`
- L403 · Ask about your credit balance, current system, fleet, or active objective. Connect a model for other questions.
- L405 · Model requests use text-only mode.
- L407 · Ask about your ship, cargo or available market observations.
- L410 · `for s in NATIVE_SUGGESTIONS.iter().chain(SUGGESTIONS.iter().filter(|_| ready && !text_only)) {`
- L411 · `if ui.add_enabled_ui(!svc.draining(), |ui| widgets::chip(ui, s)).inner.clicked() {`
- L422 · `widgets::footnote(ui, mission);`
- L427 · `ui.label(RichText::new(icon::SPARKLE).size(size::HEADLINE).color(pal::DIM));`
- L432 · {} Stopped — `ui.label(RichText::new(format!("{} Stopped", icon::STOP_CIRCLE)).color(pal::DIM));`
- L436 · `ui.spinner();`
- L437 · Thinking… — `ui.label(RichText::new(svc.status.clone().unwrap_or_else(|| "Thinking…".into())).color(pal::DIM));`
- L442 · `ui.add(Label::new(text).wrap());`
- L471 · Edit last question and retry — `&& widgets::button(ui, "Edit last question and retry").clicked()`
- L486 · assistant-composer
- L488 · Ask a question — `.hint_text("Ask a question"),`
- L492 · Stop — `if widgets::button(ui, "Stop").clicked() {`
- L497 · Send
- L505 · Send with expanded budget (may cost more) — `&& ui.add_enabled_ui(!svc.draining(), |ui| widgets::button(ui, "Send with expanded budget (may cost more)")).inner.clicked()`

### usage_details

[Source lines 514–567](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/ask.rs#L514-L567)

- L516 · Usage details
- L520 · Answered
- L521 · Failed
- L522 · Stopped
- L525 · Local answer / {:.3} s / 0 model requests — `widgets::footnote(ui, &format!("Local answer / {:.3} s / 0 model requests", usage.elapsed.as_secs_f64()));`
- L527 · `widgets::footnote(ui, evidence);`
- L531 · {} / {outcome} / {:.2} s — `widgets::footnote(ui, &format!("{} / {outcome} / {:.2} s", provider.label(), usage.elapsed.as_secs_f64()));`
- L532 · Unavailable
- L533 · Multiple models reported · Unavailable
- L534 · Configured model: {model} / Reported model: {reported} — `widgets::footnote(ui, &format!("Configured model: {model} / Reported model: {reported}"));`
- L536 · Expanded with permission · Standard
- L537 · Provider default
- L538 · {} / {budget} / Reasoning: {effort} — `widgets::footnote(ui, &format!("{} / {budget} / Reasoning: {effort}", policy.class.label()));`
- L539 · Per question: up to {} model attempts and {} tool calls — `widgets::footnote(ui, &format!("Per question: up to {} model attempts and {} tool calls", policy.requests, policy.tools));`
- L540 · Per attempt: up to {} KiB context and {} output tokens — `widgets::footnote(ui, &format!("Per attempt: up to {} KiB context and {} output tokens",`
- L544 · Text-only fallback. Function calling support is unconfirmed. — `widgets::footnote(ui, "Text-only fallback. Function calling support is unconfirmed.");`
- L547 · Budget reached: {limit} — `widgets::footnote(ui, &format!("Budget reached: {limit}"));`
- L549 · unavailable
- L550 · Model attempts: {} / Tools offered: {offered} / Tool calls run: {} — `widgets::footnote(ui, &format!("Model attempts: {} / Tools offered: {offered} / Tool calls run: {}", usage.rounds.len(), usage.tools_invoked));`
- L556 · Unavailable · US${cost:.6}
- L557 · Estimated token cost: {cost} — `widgets::footnote(ui, &format!("Estimated token cost: {cost}"));`
- L560 · Totals · Totals (incomplete reporting)
- L563 · Request {}
- L565 · Cached tokens are part of input. Reported reasoning tokens are part of output. A total is unavailable if any request omitted that count. Your provider may bill differently. — `widgets::footnote(ui, "Cached tokens are part of input. Reported reasoning tokens are part of output. A total is unavailable if any request omitted that count. Your prov…`

### token_counts

[Source lines 568–577](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/ask.rs#L568-L577)

- L569 · unavailable
- L570 · `widgets::footnote(ui, &format!(`
- L571 · {label}: {} input / {} cached / {} output / {} reasoning
