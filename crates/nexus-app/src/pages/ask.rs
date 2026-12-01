//! "Ask": the built-in assistant. One question box; setup is a single pasted key (other providers
//! and the model choice are tucked away under a disclosure).

use crate::assistant::{AssistantService, Exchange};
use crate::secrets;
use crate::settings::AiSettings;
use crate::theme::{bold, display, pal, size};
use crate::widgets;
use egui::text::LayoutJob;
use egui::{Align, Align2, Color32, CornerRadius, FontId, Frame, Label, Layout, Margin, RichText, ScrollArea, Sense, Stroke, TextEdit, TextFormat, Ui, Vec2};
use egui_phosphor::regular as icon;
use nexus_ai::ProviderKind;

#[derive(Default)]
pub struct AskUi {
    pub input: String,
    key_input: String,
    key_error: Option<String>,
    show_setup: bool,
    show_other: bool,
    /// What Ask can see and do, open.
    show_tools: bool,
}

impl AskUi {
    /// `show_tools`: open what Ask can
    /// see and do (screenshot runs, `--tab tools`).
    pub fn new(show_tools: bool) -> Self {
        AskUi { show_tools, ..Default::default() }
    }
}

pub enum AskAction {
    None,
    Ask(String),
    SettingsChanged,
}

const NATIVE_SUGGESTIONS: &[&str] = &["How many credits do I have?", "What system am I in?"];

const SUGGESTIONS: &[&str] = &[
    "Where can I make the most money in the next hour?",
    "Where should I sell my cargo?",
    "What's the best deal near me right now?",
    "Where's the nearest raw material trader for my ship?",
];

/// Readable column width for the conversation.
const COLUMN: f32 = 820.0;

pub fn show(ui: &mut Ui, svc: &mut AssistantService, st: &mut AskUi, ai: &mut AiSettings) -> AskAction {
    if st.show_setup {
        return setup(ui, st, ai);
    }
    chat(ui, svc, st, ai.provider, ai.openai_text_only && ai.provider == ProviderKind::OpenAi, ai.is_ready())
}

fn short_name(k: ProviderKind) -> &'static str {
    match k {
        ProviderKind::Gemini => "Gemini",
        ProviderKind::Claude => "Claude",
        ProviderKind::Local => "local",
        ProviderKind::Custom => "API",
        ProviderKind::OpenAi => "OpenAI",
    }
}

/// A centred column of at most `width`.
fn centered<R>(ui: &mut Ui, width: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    let w = ui.available_width().min(width);
    let side = ((ui.available_width() - w) / 2.0).max(0.0);
    ui.horizontal_top(|ui| {
        ui.add_space(side);
        ui.vertical(|ui| {
            ui.set_width(w);
            add(ui)
        })
        .inner
    })
    .inner
}

fn hero(ui: &mut Ui, title: &str, subtitle: &str) {
    ui.vertical_centered(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(68.0), Sense::hover());
        ui.painter().circle_filled(rect.center(), 34.0, pal::ACCENT_BG);
        ui.painter().text(rect.center(), Align2::CENTER_CENTER, icon::SPARKLE, FontId::proportional(32.0), pal::ACCENT);
        ui.add_space(12.0);
        ui.label(RichText::new(title).font(bold(26.0)).color(pal::TEXT));
        ui.add_space(2.0);
        ui.add(Label::new(RichText::new(subtitle).size(15.0).color(pal::DIM)).wrap());
    });
}

fn setup(ui: &mut Ui, st: &mut AskUi, ai: &mut AiSettings) -> AskAction {
    let mut action = AskAction::None;
    ScrollArea::vertical().id_salt("ask-setup").auto_shrink([false, false]).show(ui, |ui| {
        ui.add_space(36.0);
        centered(ui, 520.0, |ui| {
            hero(ui, "Ask Praetorium", "Ask about your current commander and available galaxy data. Credit balance and current system are answered locally. Other questions use the model service you choose.");
            ui.add_space(22.0);
            widgets::card_frame().show(ui, |ui| {
                ui.set_width(ui.available_width());
                let kind = ai.provider;
                if kind == ProviderKind::Local {
                    widgets::footnote(ui, "Start your model server. An API key is optional for Local.");
                }
                if let Some(url) = kind.key_url() {
                    ui.hyperlink_to(format!("Get a {} key {}", short_name(kind), icon::ARROW_SQUARE_OUT), url);
                }
                widgets::footnote(ui, "Credentials belong to the current app profile. Isolated launches normally use a separate temporary profile. Changing providers or addresses can change which key is available. Keys remain stored for their original destinations.");
                if let Ok(destination) = ai.destination() {
                    widgets::footnote(ui, &format!("{} at {}", kind.label(), destination.base_url()));
                    ui.horizontal(|ui| {
                        let width = (ui.available_width() - 110.0).max(80.0);
                        ui.add_sized([width, 34.0], TextEdit::singleline(&mut st.key_input).password(true).hint_text("API key"));
                        let button = ui.add_enabled_ui(!st.key_input.trim().is_empty(), |ui| widgets::primary_button(ui, "Save key")).inner;
                        if button.clicked() {
                            match ai.bind(&st.key_input) {
                                Ok(()) => {
                                    st.key_input.clear();
                                    st.key_error = None;
                                    st.show_setup = false;
                                    action = AskAction::SettingsChanged;
                                }
                                Err(error) => st.key_error = Some(error),
                            }
                        }
                    });
                    let status = ai.credential_status(&destination);
                    widgets::footnote(ui, &status.detail());
                    if status != secrets::CredentialStatus::Missing && ui.small_button("Remove").clicked() {
                        ai.remove_credential();
                        st.key_error = None;
                        action = AskAction::SettingsChanged;
                    }
                } else {
                    widgets::footnote(ui, "Set a valid model address below before saving a key. Remote addresses require HTTPS.");
                }
                let legacy = if kind == ProviderKind::OpenAi { secrets::CredentialStatus::Missing } else { ai.legacy_credential_status() };
                if legacy == secrets::CredentialStatus::Unreadable {
                    widgets::footnote(ui, "A legacy key is inactive and could not be read on this system. Enter a new key for this address.");
                } else if let secrets::CredentialStatus::Readable(_) = legacy {
                    widgets::footnote(ui, "A legacy key is readable locally and inactive. Use it here only if it belongs to this model address.");
                    if ai.destination().is_ok() && widgets::button(ui, "Use previous key for this address").clicked() {
                        match ai.rebind_legacy() {
                            Ok(()) => {
                                st.key_input.clear();
                                st.key_error = None;
                                action = AskAction::SettingsChanged;
                            }
                            Err(error) => st.key_error = Some(error),
                        }
                    }
                }
                if let Some(error) = &st.key_error {
                    ui.add(Label::new(RichText::new(error).color(pal::BAD)).wrap());
                }
                ui.add_space(8.0);
                let kept = format!("New keys are saved {}.", secrets::KEPT);
                let note = match kind {
                    ProviderKind::Gemini => format!("{kept} On Google's free tier, questions may be used to improve Google's models; paid use is not."),
                    ProviderKind::Claude => format!("{kept} API billing depends on your provider account and selected model."),
                    ProviderKind::OpenAi => format!("{kept} Your OpenAI API account is billed for requests. Ask sends the prompt and relevant tool results. It requests store=false. OpenAI account data controls and retention still apply."),
                    ProviderKind::Local => "Questions go to the configured model address. Online lookup tools are disabled for Local.".to_string(),
                    ProviderKind::Custom => kept,
                };
                ui.add(Label::new(RichText::new(note).size(12.5).color(pal::FAINT)).wrap());
            });
            ui.add_space(12.0);
            // Hidden depth: other providers, model, address.
            if ai.provider == ProviderKind::OpenAi || widgets::disclosure(ui, &mut st.show_other, "Provider and model") {
                widgets::card_frame().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    egui::Grid::new("ai-advanced").num_columns(2).spacing([14.0, 10.0]).show(ui, |ui| {
                        ui.label(RichText::new("Provider").color(pal::DIM));
                        egui::ComboBox::from_id_salt("ai-provider").selected_text(ai.provider.label()).width(300.0).show_ui(ui, |ui| {
                            for k in ProviderKind::ALL {
                                if ui.selectable_value(&mut ai.provider, k, k.label()).changed() {
                                    // The address and model belonged to the previous provider.
                                    ai.base_url.clear();
                                    ai.model.clear();
                                    st.key_input.clear();
                                    st.key_error = None;
                                    action = AskAction::SettingsChanged;
                                }
                            }
                        });
                        ui.end_row();
                        ui.label(RichText::new("Model").color(pal::DIM));
                        let auto = if ai.provider == ProviderKind::OpenAi {
                            "Required OpenAI model ID".into()
                        } else {
                            ai.provider.preferred_models().first().map(|m| format!("Automatic ({m})")).unwrap_or_else(|| "Automatic".into())
                        };
                        if ui.add(TextEdit::singleline(&mut ai.model).hint_text(auto).desired_width(300.0)).changed() {
                            action = AskAction::SettingsChanged;
                        }
                        ui.end_row();
                        if ai.provider.takes_address() {
                            ui.label(RichText::new("Address").color(pal::DIM));
                            let hint = match ai.provider.default_base_url() {
                                "" => "https://…/v1/",
                                u => u,
                            };
                            if ui.add(TextEdit::singleline(&mut ai.base_url).hint_text(hint).desired_width(300.0)).changed() {
                                st.key_input.clear();
                                st.key_error = None;
                                action = AskAction::SettingsChanged;
                            }
                            ui.end_row();
                        }
                    });
                    if ai.provider == ProviderKind::OpenAi {
                        ui.hyperlink_to("OpenAI model capabilities", "https://developers.openai.com/api/docs/models");
                        widgets::footnote(ui, "Choose a Responses model with text output and function calling for grounded gameplay. The first successful answer verifies the connection.");
                        if ui.checkbox(&mut ai.openai_text_only, "Text only (no gameplay context or tools)").changed() {
                            action = AskAction::SettingsChanged;
                        }
                        if ui.checkbox(&mut ai.openai_enabled, "Allow Ask to send requests to OpenAI").changed() {
                            action = AskAction::SettingsChanged;
                        }
                    }
                });
            }
            if st.show_setup {
                ui.add_space(12.0);
                if ui.button("Done").clicked() {
                    st.show_setup = false;
                }
            }
        });
    });
    action
}

fn chat(ui: &mut Ui, svc: &mut AssistantService, st: &mut AskUi, provider: ProviderKind, text_only: bool, ready: bool) -> AskAction {
    let caller = crate::ai_tools::Caller::for_provider(provider);
    let mut action = AskAction::None;
    // Toolbar: the model in use, a new conversation, settings.
    ui.horizontal(|ui| {
        ui.label(if ready { provider.label() } else { "Local answers" });
        if !ready {
            widgets::footnote(ui, "Open Ask settings to connect a model for other questions.");
        } else if let Some(m) = &svc.model {
            widgets::badge(ui, m, pal::DIM).on_hover_text("Last model to answer successfully with these settings.");
        } else {
            widgets::footnote(ui, "Configured · connection untested");
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if widgets::icon_button(ui, icon::GEAR_SIX, "Assistant settings").clicked() {
                st.show_setup = true;
            }
            if ready && !text_only && widgets::icon_button(ui, icon::LIST_CHECKS, "What Ask can see and do").clicked() {
                st.show_tools = !st.show_tools;
            }
            if !svc.exchanges.is_empty() && widgets::icon_button(ui, icon::NOTE_PENCIL, "New conversation").clicked() {
                svc.clear();
            }
        });
    });
    // What Ask can see and do: under the toolbar, scrolling on its own, so a long conversation doesn't hide it.
    if ready && st.show_tools && !text_only {
        ui.add_space(6.0);
        ScrollArea::vertical().id_salt("ask-tools").max_height(ui.available_height() * 0.6).auto_shrink([false, true]).show(ui, |ui| {
            centered(ui, COLUMN, |ui| {
                if capabilities(ui, caller) {
                    st.show_tools = false;
                }
            });
        });
        ui.add_space(6.0);
    }
    let limit = if text_only {
        "Text only · no gameplay context or tools · up to 256 output tokens"
    } else {
        "Questions up to 4 KiB including game context · older context expires · up to 2,048 output tokens per response"
    };
    widgets::footnote(ui, limit);
    if svc.draining() {
        widgets::footnote(ui, "Waiting for the previous task to finish stopping.");
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(150));
    }
    let input_h = 70.0;
    ScrollArea::vertical()
        .id_salt("ask-chat")
        .max_height((ui.available_height() - input_h).max(120.0))
        .auto_shrink([false, false])
        .stick_to_bottom(true)
        .show(ui, |ui| {
            centered(ui, COLUMN, |ui| {
                if svc.exchanges.is_empty() {
                    ui.add_space(40.0);
                    hero(ui, "What do you want to do, Commander?", if !ready { "Ask about your credit balance or current system." } else if text_only { "OpenAI text-only mode is active for model requests." } else { "I can see your current ship, cargo and available market observations." });
                    ui.add_space(20.0);
                    ui.vertical_centered(|ui| {
                        for s in NATIVE_SUGGESTIONS.iter().chain(SUGGESTIONS.iter().filter(|_| ready && !text_only)) {
                            if ui.add_enabled_ui(!svc.draining(), |ui| widgets::chip(ui, s)).inner.clicked() {
                                action = AskAction::Ask(s.to_string());
                            }
                            ui.add_space(2.0);
                        }
                        if ready && !st.show_tools && !text_only {
                            ui.add_space(10.0);
                            let link = ui.add(Label::new(RichText::new(format!("{} What I can see and do", icon::LIST_CHECKS)).color(pal::ACCENT)).sense(Sense::click()));
                            if link.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                st.show_tools = true;
                            }
                        }
                    });
                }
                let width = ui.available_width();
                for ex in &mut svc.exchanges {
                    ui.add_space(14.0);
                    question_bubble(ui, &ex.question, width);
                    ui.add_space(10.0);
                    ui.horizontal_top(|ui| {
                        avatar(ui);
                        ui.vertical(|ui| {
                            ui.set_width(width - 44.0);
                            match &ex.answer {
                                None if ex.stopped => {
                                    ui.label(RichText::new(format!("{} Stopped", icon::STOP_CIRCLE)).color(pal::FAINT));
                                }
                                None => {
                                    ui.horizontal(|ui| {
                                        typing(ui);
                                        ui.label(RichText::new(svc.status.clone().unwrap_or_else(|| "Thinking…".into())).color(pal::DIM));
                                    });
                                }
                                Some(Ok(text)) => {
                                    if ex.usage.as_ref().is_some_and(|usage| usage.provider.is_none()) {
                                        widgets::footnote(ui, "Answered locally from your journal and game observations");
                                        ui.add(Label::new(text).wrap());
                                    } else {
                                        markdown(ui, text);
                                    }
                                    if !ex.tools.is_empty() {
                                        // Each source once, in the order first used: two tools can share one ("Spansh").
                                        let mut nouns: Vec<&str> = Vec::new();
                                        for n in ex.tools.iter().map(|t| crate::ai_tools::noun(t)) {
                                            if !nouns.contains(&n) {
                                                nouns.push(n);
                                            }
                                        }
                                        ui.add_space(2.0);
                                        ui.label(RichText::new(format!("{} {}", icon::CHECK, nouns.join(" · "))).size(12.0).color(pal::FAINT));
                                    }
                                }
                                Some(Err(e)) => {
                                    ui.add(Label::new(RichText::new(format!("{} {e}", icon::WARNING_CIRCLE)).color(pal::BAD)).wrap());
                                }
                            }
                            if ex.answer.is_some() || ex.stopped {
                                usage_details(ui, ex);
                            }
                        });
                    });
                }
                if let Some(ex) = svc.exchanges.last()
                    && !svc.busy() && !svc.draining()
                    && (ex.stopped || matches!(ex.answer, Some(Err(_))))
                    && ui.small_button("Edit last question and retry").clicked()
                {
                    st.input.clone_from(&ex.question);
                }
                ui.add_space(12.0);
            });
        });
    ui.add_space(8.0);
    centered(ui, COLUMN, |ui| {
        Frame::new()
            .fill(pal::CARD)
            .stroke(Stroke::new(1.0, pal::BORDER))
            .corner_radius(CornerRadius::same(24))
            .inner_margin(Margin { left: 18, right: 6, top: 6, bottom: 6 })
            .shadow(egui::Shadow { offset: [0, 6], blur: 22, spread: 0, color: Color32::from_black_alpha(80) })
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let w = (ui.available_width() - 44.0).max(120.0);
                    let field = ui.add_sized(
                        [w, 34.0],
                        TextEdit::singleline(&mut st.input).char_limit(nexus_ai::agent::MAX_QUESTION_BYTES).frame(Frame::new().inner_margin(Margin::symmetric(2, 4))).hint_text("Ask anything").font(FontId::proportional(15.5)).vertical_align(Align::Center),
                    );
                    let enter = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    let busy = svc.busy();
                    let ready = !busy && !svc.draining() && !st.input.trim().is_empty();
                    // Send, or Stop while the assistant works.
                    let (rect, send) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::click());
                    let (fill, glyph, col) = match (busy, ready) {
                        (true, _) => (pal::ACCENT, icon::STOP, pal::ON_ACCENT),
                        (false, true) => (pal::ACCENT, icon::ARROW_UP, pal::ON_ACCENT),
                        (false, false) => (pal::CARD_HI, icon::ARROW_UP, pal::FAINT),
                    };
                    ui.painter().circle_filled(rect.center(), 17.0, fill);
                    ui.painter().text(rect.center(), Align2::CENTER_CENTER, glyph, FontId::proportional(18.0), col);
                    if busy {
                        if send.on_hover_text("Stop").clicked() {
                            svc.stop();
                        }
                    } else if (enter || send.clicked()) && ready {
                        action = AskAction::Ask(std::mem::take(&mut st.input));
                        field.request_focus();
                    }
                });
            });
    });
    action
}

fn usage_details(ui: &mut Ui, exchange: &mut Exchange) {
    let Some(usage) = &exchange.usage else { return };
    if !widgets::disclosure(ui, &mut exchange.usage_open, "Usage details") {
        return;
    }
    let outcome = match &exchange.answer {
        Some(Ok(_)) => "Answered",
        Some(Err(_)) => "Failed",
        None => "Stopped",
    };
    let Some(provider) = usage.provider else {
        widgets::footnote(ui, &format!("Local answer / {:.3} s / 0 model requests", usage.elapsed.as_secs_f64()));
        return;
    };
    let model = usage.model.as_deref().unwrap_or("Unavailable");
    widgets::footnote(ui, &format!("{} / {model} / {outcome} / {:.2} s", provider.label(), usage.elapsed.as_secs_f64()));
    let offered = usage.tools_offered.map_or_else(|| "unavailable".into(), |n| n.to_string());
    widgets::footnote(ui, &format!("Model requests: {} / Tools offered: {offered} / Tool calls run: {}", usage.rounds.len(), usage.tools_invoked));

    let totals = usage.totals();
    if usage.rounds.is_empty() {
        widgets::footnote(ui, "No model requests started.");
        return;
    }
    let complete = [totals.input_tokens, totals.cached_tokens, totals.output_tokens, totals.reasoning_tokens]
        .iter().all(Option::is_some);
    let coverage = if complete { "Totals" } else { "Totals (incomplete reporting)" };
    token_counts(ui, coverage, totals);
    for (index, round) in usage.rounds.iter().enumerate() {
        token_counts(ui, &format!("Request {}", index + 1), *round);
    }
    widgets::footnote(ui, "Cached tokens are part of input. Reported reasoning tokens are part of output. A total is unavailable if any request omitted that count. Your provider may bill differently.");
}

fn token_counts(ui: &mut Ui, label: &str, tokens: nexus_ai::Usage) {
    let count = |value: Option<u64>| value.map_or_else(|| "unavailable".into(), |n| n.to_string());
    widgets::footnote(ui, &format!(
        "{label}: {} input / {} cached / {} output / {} reasoning",
        count(tokens.input_tokens), count(tokens.cached_tokens), count(tokens.output_tokens), count(tokens.reasoning_tokens),
    ));
}

/// The first sentence of a tool's description: what it is, without the details the model gets. "e.g." and "i.e." don't
/// end one.
fn first_sentence(text: &str) -> &str {
    let mut from = 0;
    while let Some(i) = text[from..].find(". ").map(|i| i + from) {
        if !(text[..i].ends_with("e.g") || text[..i].ends_with("i.e")) {
            return &text[..=i];
        }
        from = i + 2;
    }
    text
}

/// Which tools a group of the list shows.
type Pick = fn(&crate::ai_tools::Tool) -> bool;

/// "your fleet" for "Your fleet", inside a sentence.
fn lower_first(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_lowercase().chain(c).collect()).unwrap_or_default()
}

/// What Ask can see and do, from the tool registry (`ai_tools::TOOLS`), so it is always the list the model gets: what
/// it reads, what it asks online services, what it changes, and what AI agents may read besides. True when closed.
pub(crate) fn confirm_route(ui: &mut Ui, route: &crate::pages::navigation::PlannedRoute) -> Option<bool> {
    widgets::card_frame().show(ui, |ui| {
        let destination = route.waypoints.last().map_or("", |stop| stop.system.as_str());
        ui.heading(format!("Proposed route to {destination}"));
        ui.label(format!("{} · {}", route.kind, route.summary));
        egui::ScrollArea::vertical().id_salt(("assistant_route_waypoints", route.id)).max_height(96.0).show(ui, |ui| {
            for stop in &route.waypoints {
                ui.label(&stop.system);
            }
        });
        ui.horizontal(|ui| {
            let accept = ui.button("Accept route").clicked();
            let reject = ui.button("Reject route").clicked();
            (accept || reject).then_some(accept)
        }).inner
    }).inner
}

fn capabilities(ui: &mut Ui, caller: crate::ai_tools::Caller) -> bool {
    use crate::ai_tools::{Caller, TOOLS, Tool};
    let groups: [(&str, Pick, &str); 2] = [
        ("Reads your game and Praetorium's own database", |t| t.read_only && !t.online, "Searches cover available local observations."),
        ("Uses online lookups", |t| t.read_only && t.online, "Route planners use Spansh. A proposal requires your approval here."),
    ];
    let mut closed = false;
    widgets::card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(RichText::new("What I can see and do").font(display(size::HEADLINE)).color(pal::TEXT));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| closed = widgets::icon_button(ui, icon::X, "Close").clicked());
        });
        ui.add(Label::new(RichText::new("Every answer comes from these tools, and the line under it names the ones it used. Hover over one for what the model is told about it.").size(size::FOOTNOTE).color(pal::DIM)).wrap());
        let cols = if ui.available_width() > 620.0 { 2 } else { 1 };
        for (heading, pick, note) in groups {
            let tools: Vec<&Tool> = TOOLS.iter().filter(|t| t.available_to(caller) && pick(t)).collect();
            if tools.is_empty() {
                continue;
            }
            ui.add_space(12.0);
            ui.label(RichText::new(heading).font(display(size::CALLOUT)).color(pal::ACCENT));
            ui.columns(cols, |c| {
                for (i, t) in tools.iter().enumerate() {
                    // Plain top-down: the columns' own layout would justify the text.
                    c[i % cols].vertical(|ui| {
                        ui.add_space(6.0);
                        ui.label(RichText::new(t.title).color(pal::TEXT)).on_hover_text(t.description);
                        ui.add(Label::new(RichText::new(first_sentence(t.description)).size(size::FOOTNOTE).color(pal::DIM)).wrap());
                    });
                }
            });
            if !note.is_empty() {
                ui.add_space(4.0);
                widgets::footnote(ui, note);
            }
        }
        let agents: Vec<String> = TOOLS.iter().filter(|t| t.available_to(Caller::Mcp) && !t.available_to(caller)).map(|t| lower_first(t.title)).collect();
        if !agents.is_empty() {
            ui.add_space(12.0);
            widgets::footnote(ui, &format!("AI agents (Settings › AI agents) may also read {}. They can't change anything.", agents.join(", ")));
        }
    });
    closed
}

fn avatar(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
    ui.painter().circle_filled(rect.center(), 15.0, pal::ACCENT_BG);
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, icon::SPARKLE, FontId::proportional(15.0), pal::ACCENT);
    ui.add_space(4.0);
}

/// The commander's question: an accent bubble on the right, wrapping at 75 % of the column.
fn question_bubble(ui: &mut Ui, text: &str, width: f32) {
    let max_w = (width * 0.75).max(220.0);
    let galley = ui.painter().layout(text.to_owned(), FontId::proportional(15.0), pal::ON_ACCENT, max_w - 30.0);
    let size = galley.size() + Vec2::new(30.0, 20.0);
    ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
        ui.painter().rect_filled(rect, CornerRadius::same(19), pal::ACCENT);
        ui.painter().galley(rect.min + Vec2::new(15.0, 10.0), galley, pal::ON_ACCENT);
    });
}

/// Three pulsing dots while the assistant works, as in Messages.
fn typing(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(44.0, 24.0), Sense::hover());
    let t = ui.input(|i| i.time) as f32;
    for i in 0..3 {
        let phase = (t * 4.0 - i as f32 * 0.7).sin() * 0.5 + 0.5;
        let c = egui::pos2(rect.left() + 10.0 + i as f32 * 12.0, rect.center().y);
        ui.painter().circle_filled(c, 3.5, pal::DIM.gamma_multiply(0.35 + 0.65 * phase));
    }
    ui.ctx().request_repaint();
}

/// Simple Markdown: headings, bullet and numbered lists (hanging indent), **bold**.
fn markdown(ui: &mut Ui, text: &str) {
    for line in text.lines() {
        let t = line.trim_end();
        if t.trim().is_empty() {
            ui.add_space(6.0);
            continue;
        }
        let trimmed = t.trim_start();
        let level = ((t.len() - trimmed.len()) / 2).min(3) as f32;
        let (heading, body, marker) = if let Some(h) = trimmed.strip_prefix("### ").or_else(|| trimmed.strip_prefix("## ")).or_else(|| trimmed.strip_prefix("# ")) {
            (true, h, None)
        } else if let Some(b) = trimmed.strip_prefix("- ").or_else(|| trimmed.strip_prefix("* ")).or_else(|| trimmed.strip_prefix("• ")) {
            (false, b, Some("•".to_string()))
        } else if let Some((n, rest)) = trimmed.split_once(". ").filter(|(n, _)| !n.is_empty() && n.len() <= 2 && n.chars().all(|c| c.is_ascii_digit())) {
            (false, rest, Some(format!("{n}.")))
        } else {
            (false, trimmed, None)
        };
        let size = if heading { 17.0 } else { 15.0 };
        let mut job = LayoutJob::default();
        let normal = TextFormat { font_id: if heading { display(size) } else { FontId::proportional(size) }, color: pal::TEXT, line_height: Some(size * 1.42), ..Default::default() };
        let strong = TextFormat { font_id: display(size), color: pal::TEXT, line_height: Some(size * 1.42), ..Default::default() };
        for (i, part) in body.split("**").enumerate() {
            if !part.is_empty() {
                // Single *emphasis* markers are dropped rather than shown.
                let part = part.replace('*', "");
                job.append(&part, 0.0, if i % 2 == 1 || heading { strong.clone() } else { normal.clone() });
            }
        }
        if heading {
            ui.add_space(4.0);
        }
        match marker {
            Some(m) => {
                ui.horizontal_top(|ui| {
                    ui.add_space(level * 16.0 + 2.0);
                    ui.add_sized([16.0, size * 1.42], Label::new(RichText::new(m).size(size).color(pal::ACCENT)));
                    ui.add(Label::new(job).wrap());
                });
            }
            None => {
                ui.add(Label::new(job).wrap());
            }
        }
    }
}
