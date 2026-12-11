# Ask source items

These spans pin the alpha.14 interface at `fe76f6efac9a2bb06d1cc9a853518498a0929fdc`. Entries list literal labels, choices, messages and selected binding expressions. A source line with a formatter or generated row includes its underlying data, conditions, default state and available actions. The linked full span governs each item and captures dynamic values and branches that do not have a literal label. Short excerpts omit source formatting.

For each item, apply the destination row in the [mandatory UI parity register](../UI_PARITY_REGISTER.md). The same-page region and checks in that row apply to each linked span. Preserve original trigger/visibility and keyboard/pointer access. Runtime parity evidence is pending DESIGN-02.

## Setup, chat, usage, capabilities, route and response widgets

[pages/ask.rs, lines 1–731](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/ask.rs#L1-L731)

### new

[Source lines 29–52](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/ask.rs#L29-L52)

- L41 · How many credits do I have? · What system am I in? · What ships do I own? · What is my active objective?
- L44 · Where can I make the most money in the next hour?
- L45 · Where should I sell my cargo?
- L46 · What's the best deal near me right now?
- L47 · Where's the nearest raw material trader for my ship?

### short_name

[Source lines 61–71](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/ask.rs#L61-L71)

- L63 · Gemini
- L64 · Claude
- L65 · local
- L66 · API
- L67 · OpenAI

### setup

[Source lines 86–246](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/ask.rs#L86-L246)

- L88 · ask-setup
- L91 · Ask settings · Connect a model for questions beyond the local answers. — `widgets::empty(ui, icon::GEAR_SIX, "Ask settings", "Connect a model for questions beyond the local answers.");`
- L97 · Start your model server. An API key is optional for Local. — `widgets::footnote(ui, "Start your model server. An API key is optional for Local.");`
- L100 · Get a {} key {} — `ui.hyperlink_to(format!("Get a {} key {}", short_name(kind), icon::ARROW_SQUARE_OUT), url);`
- L102 · Credentials belong to the current app profile. Isolated launches normally use a separate temporary profile. Changing providers or addresses can change which key is available. Keys remain st… — `widgets::footnote(ui, "Credentials belong to the current app profile. Isolated launches normally use a separate temporary profile. Changing providers or addresses can ch…`
- L107 · API key — `ui.add_sized([width, 34.0], TextEdit::singleline(&mut st.key_input).password(true).hint_text("API key"));`
- L108 · Save key
- L122 · `widgets::footnote(ui, &status.detail());`
- L123 · Remove key — `if status != secrets::CredentialStatus::Missing && widgets::button(ui, "Remove key").clicked() {`
- L129 · Set a valid model address below before saving a key. Remote addresses require HTTPS. — `widgets::footnote(ui, "Set a valid model address below before saving a key. Remote addresses require HTTPS.");`
- L133 · A legacy key is inactive and could not be read on this system. Enter a new key for this address. — `widgets::footnote(ui, "A legacy key is inactive and could not be read on this system. Enter a new key for this address.");`
- L135 · A legacy key is readable locally and inactive. Use it here only if it belongs to this model address. — `widgets::footnote(ui, "A legacy key is readable locally and inactive. Use it here only if it belongs to this model address.");`
- L136 · Use previous key for this address — `if ai.destination().is_ok() && widgets::button(ui, "Use previous key for this address").clicked() {`
- L148 · `ui.add(Label::new(RichText::new(error).color(pal::BAD)).wrap());`
- L151 · New keys are saved {}.
- L153 · {kept} On Google's free tier, questions may be used to improve Google's models; paid use is not.
- L154 · {kept} API billing depends on your provider account and selected model.
- L155 · {kept} Your OpenAI API account is billed for requests. Ask sends the prompt and relevant tool results. It requests store=false. OpenAI account data controls and retention still apply.
- L156 · Questions go to the configured model address. Online lookup tools are disabled for Local.
- L159 · `widgets::footnote(ui, &note);`
- L163 · Provider and model
- L166 · ai-advanced
- L167 · Provider — `ui.label(RichText::new("Provider").color(pal::DIM));`
- L168 · ai-provider — `egui::ComboBox::from_id_salt("ai-provider").selected_text(ai.provider.label()).width(300.0).show_ui(ui, |ui| {`
- L170 · `if ui.selectable_value(&mut ai.provider, k, k.label()).changed() {`
- L183 · Model — `ui.label(RichText::new("Model").color(pal::DIM));`
- L184 · Required model ID — `if ui.add(TextEdit::singleline(&mut ai.model).hint_text("Required model ID").desired_width(300.0)).changed() {`
- L191 · Address — `ui.label(RichText::new("Address").color(pal::DIM));`
- L193 · https://…/v1/
- L196 · `if ui.add(TextEdit::singleline(&mut ai.base_url).hint_text(hint).desired_width(300.0)).changed() {`
- L207 · This model supports function calling — `if ui.checkbox(&mut ai.confirmed_tool_support, "This model supports function calling").changed() {`
- L210 · Without confirmed function calling, model requests use text only. — `widgets::footnote(ui, "Without confirmed function calling, model requests use text only.");`
- L213 · OpenAI model capabilities · https://developers.openai.com/api/docs/models — `ui.hyperlink_to("OpenAI model capabilities", "https://developers.openai.com/api/docs/models");`
- L214 · Choose a Responses model with text output and function calling for grounded gameplay. The first successful answer verifies the connection. — `widgets::footnote(ui, "Choose a Responses model with text output and function calling for grounded gameplay. The first successful answer verifies the connection.");`
- L215 · Text only (no gameplay context or tools) — `if ui.checkbox(&mut ai.openai_text_only, "Text only (no gameplay context or tools)").changed() {`
- L218 · Allow Ask to send requests to OpenAI — `if ui.checkbox(&mut ai.openai_enabled, "Allow Ask to send requests to OpenAI").changed() {`
- L224 · Usage limits and cost estimates
- L227 · unknown
- L228 · Last proactive decision · {} request(s) · input {} tokens · output {} tokens — `ui.small(format!("Last proactive decision · {} request(s) · input {} tokens · output {} tokens",`
- L237 · Done — `if widgets::button(ui, "Done").clicked() {`

### session_usage

[Source lines 247–291](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/ask.rs#L247-L291)

- L249 · US${value:.6}
- L251 · Unavailable
- L252 · {} reported ({n}/{})
- L255 · session-ai-usage
- L256 · Activity — `widgets::kv(ui, "Activity", activity);`
- L257 · Provider and model — `widgets::kv(ui, "Provider and model", format!("{} / {}", ai.provider.label(),`
- L258 · Unconfigured
- L259 · Background AI · Authorized · Off — `widgets::kv(ui, "Background AI", if background { "Authorized" } else { "Off" });`
- L260 · Model attempts — `widgets::kv(ui, "Model attempts", format!("{} / {}", usage.attempts, ai.usage_limits.session_requests));`
- L261 · Tool calls — `widgets::kv(ui, "Tool calls", format!("{} / {}", usage.tools, ai.usage_limits.session_tools));`
- L262 · Input tokens · Cached input tokens · Output tokens · Reasoning tokens
- L263 · `widgets::kv(ui, label, token(i));`
- L265 · Estimated hosted spending · Unavailable — `widgets::kv(ui, "Estimated hosted spending", usage.estimated_usd.map_or_else(|| "Unavailable".into(), money));`
- L266 · Outstanding or unreported reserve — `widgets::kv(ui, "Outstanding or unreported reserve", money(usage.reserved_usd));`
- L267 · Estimated spending limit · Off — `widgets::kv(ui, "Estimated spending limit", ai.usage_limits.session_spend_usd.map_or_else(|| "Off".into(), money));`
- L268 · Request outcomes · {} successful / {} failed / {} pending — `widgets::kv(ui, "Request outcomes", format!("{} successful / {} failed / {} pending",`
- L271 · Attempts missing billed tokens — `widgets::kv(ui, "Attempts missing billed tokens", usage.unavailable.to_string());`
- L274 · Hosted attempts without price — `widgets::kv(ui, "Hosted attempts without price", usage.unpriced_hosted.to_string());`
- L279 · `ui.label(egui::RichText::new(status).color(crate::theme::pal::WARN));`
- L281 · `ui.label(detail);`
- L286 · Multiple models reported
- L287 · Model reported during planning / {model} — `widgets::footnote(ui, &format!("Model reported during planning / {model}"));`
- L289 · Estimates use configured flat rates and may differ from provider billing. Set rates and limits in Ask settings. — `widgets::footnote(ui, "Estimates use configured flat rates and may differ from provider billing. Set rates and limits in Ask settings.");`

### budget_settings

[Source lines 292–342](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/ask.rs#L292-L342)

- L295 · This app session: {requests} model attempts / {tools} tool calls. A limit of 0 blocks that activity. — `widgets::footnote(ui, &format!("This app session: {requests} model attempts / {tools} tool calls. A limit of 0 blocks that activity."));`
- L296 · ask-budget-limits
- L299 · Model attempts per question
- L300 · Tool calls per question
- L301 · Model attempts per session
- L302 · Tool calls per session
- L304 · `ui.label(label);`
- L305 · `changed |= ui.add(egui::DragValue::new(count).range(0..=max)).changed();`
- L310 · `widgets::group(ui, |g| {`
- L311 · Limit estimated hosted spending · Applies to Ask and background planning for this app session. — `if g.switch(&mut capped, "Limit estimated hosted spending", "Applies to Ask and background planning for this app session.") {`
- L316 · Session limit (USD) · Zero blocks hosted model requests. — `g.row("Session limit (USD)", "Zero blocks hosted model requests.", |ui| {`
- L317 · `changed |= ui.add(egui::DragValue::new(limit).range(0.0..=10_000.0).fixed_decimals(2).speed(0.01)).changed();`
- L323 · Use my model's token rates for cost estimates — `if ui.checkbox(&mut estimate, "Use my model's token rates for cost estimates").changed() {`
- L329 · USD / million input tokens — `ui.label("USD / million input tokens");`
- L330 · `changed |= ui.add(egui::DragValue::new(&mut rates.input_usd_per_million).range(0.0..=10_000.0).speed(0.01)).changed();`
- L333 · USD / million output tokens — `ui.label("USD / million output tokens");`
- L334 · `changed |= ui.add(egui::DragValue::new(&mut rates.output_usd_per_million).range(0.0..=10_000.0).speed(0.01)).changed();`
- L336 · Enter both rates. Estimates apply flat rates to reported tokens and exclude billing adjustments. — `widgets::footnote(ui, "Enter both rates. Estimates apply flat rates to reported tokens and exclude billing adjustments.");`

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

### confirm_route

[Source lines 600–617](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/ask.rs#L600-L617)

- L600 · `pub(crate) fn confirm_route(ui: &mut Ui, route: &crate::pages::navigation::PlannedRoute) -> Option<bool> {`
- L603 · Proposed route to {destination} — `ui.heading(format!("Proposed route to {destination}"));`
- L605 · assistant_route_waypoints
- L607 · `ui.label(&stop.system);`
- L611 · Accept route — `let accept = ui.button("Accept route").clicked();`
- L612 · Reject route — `let reject = ui.button("Reject route").clicked();`

### capabilities

[Source lines 618–675](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/ask.rs#L618-L675)

- L621 · Reads your game and Praetorium's own database · Searches cover available local observations.
- L622 · Uses online lookups · Route planners use Spansh. A proposal requires your approval here.
- L628 · What I can see and do — `ui.label(RichText::new("What I can see and do").font(display(size::HEADLINE)).color(pal::TEXT));`
- L629 · Close
- L631 · Ask can answer credit balance, current system, fleet, and active objective questions from local records. — `widgets::footnote(ui, "Ask can answer credit balance, current system, fleet, and active objective questions from local records.");`
- L633 · `widgets::footnote(ui, &format!(`
- L634 · Questions can use up to {} KiB, including any game context. Model responses can use up to {} output tokens.
- L639 · Text-only model requests exclude gameplay context and tools. — `widgets::footnote(ui, "Text-only model requests exclude gameplay context and tools.");`
- L645 · `let tools: Vec<&Tool> = TOOLS.iter().filter(|t| t.available_to(caller) && pick(t)).collect();`
- L650 · `ui.label(RichText::new(heading).font(display(size::CALLOUT)).color(pal::TEXT));`
- L656 · `ui.label(RichText::new(t.title).color(pal::TEXT)).on_hover_text(t.description);`
- L657 · `ui.add(Label::new(RichText::new(first_sentence(t.description)).size(size::FOOTNOTE).color(pal::DIM)).wrap());`
- L663 · `widgets::footnote(ui, note);`
- L666 · `let agents: Vec<String> = TOOLS.iter().filter(|t| t.available_to(Caller::Mcp) && !t.available_to(caller)).map(|t| lower_first(t.title)).collect();`
- L669 · AI agents (Settings › AI agents) may also read {}. They can't change anything. — `widgets::footnote(ui, &format!("AI agents (Settings › AI agents) may also read {}. They can't change anything.", agents.join(", ")));`

### question_bubble

[Source lines 676–685](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/ask.rs#L676-L685)

- L680 · `ui.add(Label::new(RichText::new(text).size(size::BODY)).wrap());`

### markdown

[Source lines 686–731](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/ask.rs#L686-L731)

- L699 · `} else if let Some((n, rest)) = trimmed.split_once(". ").filter(|(n, _)| !n.is_empty() && n.len() <= 2 && n.chars().all(|c| c.is_ascii_digit())) {`
- L722 · `ui.add_sized([16.0, size * 1.42], Label::new(RichText::new(m).size(size).color(pal::DIM)));`
- L723 · `ui.add(Label::new(job).wrap());`
- L727 · `ui.add(Label::new(job).wrap());`

## Setup/chat results, objective offer and route actions

[app.rs, lines 901–952](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/app.rs#L901-L952)

### Declarations and enclosing branches

[Source lines 901–952](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/app.rs#L901-L952)

- L910 · `if let Some(accept) = pages::objectives::confirm_offer(ui, offer, ready, from_commander) {`
- L931 · `if let Some(accept) = pages::ask::confirm_route(ui, route)`

## Offer review shared with Objectives

[pages/objectives.rs, lines 1404–1451](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/objectives.rs#L1404-L1451)

### confirmation

[Source lines 1404–1420](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/objectives.rs#L1404-L1420)

- L1406 · `if ui.button(label).clicked() {`
- L1412 · Confirm: {label} — `let accepted = ui.button(format!("Confirm: {label}")).clicked();`
- L1413 · Cancel — `if accepted || ui.button("Cancel").clicked() {`

### confirm_offer

[Source lines 1421–1451](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/objectives.rs#L1421-L1451)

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
