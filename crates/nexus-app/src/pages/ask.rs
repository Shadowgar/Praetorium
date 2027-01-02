//! Ask conversation, model setup, and usage controls.

use crate::assistant::{AssistantService, Exchange};
use crate::presentation::{Action, TextFormat as ReplyFormat};
use crate::secrets;
use crate::settings::AiSettings;
use crate::theme::{display, pal, size};
use crate::widgets;
use egui::text::LayoutJob;
use egui::{Align, FontId, Label, Layout, RichText, ScrollArea, TextEdit, TextFormat, Ui};
use egui_phosphor::regular as icon;
use nexus_ai::ProviderKind;
use nexus_ai::budget::{TaskClass, TokenRates};

#[derive(Default)]
pub struct AskUi {
    pub input: String,
    key_input: String,
    key_error: Option<String>,
    show_setup: bool,
    voice_info: bool,
    pub(crate) spoken_alerts: bool,
    pub(crate) context_open: bool,
    pub(crate) dashboard_records: Option<[String; 2]>,
    focus_dialog: bool,
    show_other: bool,
    show_budgets: bool,
    /// What Ask can see and do, open.
    show_tools: bool,
    follow_latest: [bool; 2],
    focus_composer: bool,
    composing: bool,
    #[cfg(test)]
    transcript_offset: f32,
}

impl AskUi {
    pub(crate) fn retire_draft(&mut self, ctx: &egui::Context) {
        self.input.clear();
        self.context_open = false;
        self.dashboard_records = None;
        self.voice_info = false;
        self.focus_dialog = false;
        self.focus_composer = false;
        self.composing = false;
        // TextEdit retains an undo history independently of the bound String.
        for id in [egui::Id::new("dashboard-composer"), egui::Id::new("assistant-composer")] {
            ctx.data_mut(|data| data.remove::<bool>(id));
            if TextEdit::load_state(ctx, id).is_some() {
                TextEdit::store_state(ctx, id, Default::default());
            }
            ctx.memory_mut(|memory| memory.surrender_focus(id));
        }
    }

    #[cfg(debug_assertions)]
    pub(crate) fn preview_context(&mut self) {
        self.context_open = true;
    }

    /// `show_tools`: open what Ask can
    /// see and do (screenshot runs, `--tab tools`).
    pub fn new(show_tools: bool) -> Self {
        AskUi { show_tools, ..Default::default() }
    }
}

pub enum AskAction {
    None,
    Ask { question: String, allow_expanded: bool },
    Presentation(Action),
    SettingsChanged,
    VoiceSettings,
    SetupDone,
    Dashboard,
}

const NATIVE_SUGGESTIONS: &[&str] = &["How many credits do I have?", "What system am I in?", "What ships do I own?", "What is my active objective?"];

const SUGGESTIONS: &[&str] = &[
    "Where can I make the most money in the next hour?",
    "Where should I sell my cargo?",
    "What's the best deal near me right now?",
    "Where's the nearest raw material trader for my ship?",
];

/// Readable column width for the conversation.
const COLUMN: f32 = 804.0;

#[allow(clippy::too_many_arguments)]
pub fn show(ui: &mut Ui, svc: &mut AssistantService, st: &mut AskUi, ai: &mut AiSettings,
    media: &crate::game_media::Catalogue, gs: &nexus_model::GameState, objective: Option<(crate::objectives::Id, &str)>,
    planned: Option<&super::navigation::PlannedRoute>,
) -> AskAction {
    // Consume only the readings supplied by this frame's commander/model guard.
    let dashboard_records = st.dashboard_records.take();
    if st.show_setup {
        return setup(ui, st, ai, svc);
    }
    let cfg = ai.provider();
    let context_requested = st.context_open;
    let action = chat(ui, svc, st, ai.provider, !cfg.tools_enabled(), ai.is_ready(), media);
    if st.context_open && !context_requested {
        // The dispatcher supplies current Watch and activity on the next frame.
        // Wait for that snapshot so the dialog opens with all six controls.
        ui.ctx().request_repaint();
        return action;
    }
    if st.context_open {
        let mut inspecting = false;
        let colors = crate::theme::workspace_colors();
        let dialog = egui::Modal::new(egui::Id::new("ask-general-context"))
            .frame(egui::Frame::new().fill(colors.dialog).stroke(egui::Stroke::new(1., colors.border)).corner_radius(8).inner_margin(15))
            .backdrop_color(egui::Color32::from_black_alpha(175))
            .show(ui.ctx(), |ui| {
                let size = ui.ctx().content_rect().size() - egui::Vec2::splat(56.);
                ui.style_mut().scroll_animation = egui::style::ScrollAnimation::none();
                ui.set_width(size.x.clamp(1., 1168.));
                ui.set_max_height(size.y.max(1.));
                let first = std::mem::take(&mut st.focus_dialog);
                ui.horizontal_wrapped(|ui| {
                    let back = ui.button("Return to composer");
                    if first { back.request_focus(); }
                    if back.clicked() {
                        st.context_open = false;
                        st.focus_composer = true;
                    }
                    if ui.button("What Ask can see and do").clicked() {
                        st.context_open = false;
                        st.show_tools = true;
                    }
                });
                ui.separator();
                let height = ui.available_height().max(1.);
                let mut area = ScrollArea::vertical().id_salt("ask-context-records")
                    .min_scrolled_height(0.).max_height(height);
                if first { area = area.vertical_scroll_offset(0.); }
                area.show(ui, |ui| {
                    super::dashboard::page_detail(ui, height);
                    super::dashboard::context_heading(ui);
                    ui.strong("General Ask · Select records");
                    if !gs.last_event.is_zero() { ui.small(format!("Journal · {}", gs.last_event.to_local_string("%d %b %Y, %H:%M:%S"))); }
                    ui.label("Inspect opens the live Dashboard record. Selecting a copy keeps its original reading with this draft.");
                    if ai.is_ready() && !cfg.tools_enabled() {
                        ui.label("Text-only model requests exclude gameplay context and tools.");
                    }
                    super::dashboard::context_spacing(ui);
                    let columns = if ui.available_width() >= 540. { 2 } else { 1 };
                    for row in super::dashboard::context_records(gs, objective.map(|o| o.1), planned).chunks(columns) {
                        ui.columns(columns, |cols| {
                            for (col, &(name, value, observed)) in cols.iter_mut().zip(row) {
                                inspecting |= super::dashboard::inspect_record(col, name, value, colors);
                                super::dashboard::attach(col, svc, name, value, observed, objective.map(|o| o.0));
                            }
                        });
                    }
                    // Inspect current readings without replacing previously selected copies.
                    let copies = ["Activity intelligence", "Operational Watch"];
                    let mut remove = None;
                    for (r, row) in copies.chunks(columns).enumerate() {
                        ui.columns(columns, |cols| {
                            for (i, (col, &name)) in cols.iter_mut().zip(row).enumerate() {
                                if let Some(records) = &dashboard_records {
                                    let value = &records[r * columns + i];
                                    inspecting |= super::dashboard::inspect_record(col, name, value, colors);
                                    super::dashboard::attach(col, svc, name, value, gs.last_event, objective.map(|o| o.0));
                                    continue;
                                }
                                let copy = svc.selections.iter().find(|s| s.name == name);
                                let value = copy.map_or_else(
                                    || "Current reading unavailable.".to_string(),
                                    |s| format!("Saved copy · {}", s.value),
                                );
                                inspecting |= super::dashboard::inspect_record(col, name, &value, colors);
                                if let Some(copy) = copy {
                                    super::dashboard::selected_time(col, copy.observed);
                                    if col.add(egui::Button::new(format!("Remove {name}")).small().wrap()).clicked() {
                                        remove = Some(name);
                                    }
                                }
                            }
                        });
                    }
                    if let Some(name) = remove { svc.selections.retain(|s| s.name != name); }
                });
            });
        if inspecting {
            st.context_open = false;
            return AskAction::Dashboard;
        }
        if dialog.should_close() {
            st.context_open = false;
            st.focus_composer = true;
        }
    }
    action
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

fn setup(ui: &mut Ui, st: &mut AskUi, ai: &mut AiSettings, svc: &AssistantService) -> AskAction {
    ScrollArea::vertical().id_salt("ask-setup").auto_shrink([false, false]).show(ui, |ui| {
        ui.add_space(36.0);
        centered(ui, 520.0, |ui| {
            widgets::empty(ui, icon::GEAR_SIX, "Ask settings", "Connect a model for questions beyond the local answers.");
            ui.add_space(22.0);
            let action = provider_settings(ui, st, ai, svc, false);
            if st.show_setup {
                ui.add_space(12.0);
                if widgets::button(ui, "Done").clicked() {
                    st.show_setup = false;
                    return AskAction::SetupDone;
                }
            }
            action
        })
    }).inner
}

pub(super) fn provider_settings(ui: &mut Ui, st: &mut AskUi, ai: &mut AiSettings, svc: &AssistantService, inline: bool) -> AskAction {
    let mut action = AskAction::None;
    widgets::card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        let kind = ai.provider;
        if kind == ProviderKind::Local {
            widgets::footnote(ui, "Start your model server. An API key is optional for Local.");
        }
        if crate::launch::local_only() {
            if !inline {
                widgets::footnote(ui, "External links and provider requests are disabled in local-only mode.");
            }
        } else if let Some(url) = kind.key_url() {
            ui.hyperlink_to(format!("Get a {} key {}", short_name(kind), icon::ARROW_SQUARE_OUT), url);
        }
        widgets::footnote(ui, "Credentials belong to the current app profile. Isolated launches normally use a separate temporary profile. Changing providers or addresses can change which key is available. Keys remain stored for their original destinations.");
        if let Ok(destination) = ai.destination() {
            widgets::footnote(ui, &format!("{} at {}", kind.label(), destination.base_url()));
            ui.horizontal(|ui| {
                let width = (ui.available_width() - 110.0).max(80.0).min(440.0);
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
            if status != secrets::CredentialStatus::Missing && widgets::button(ui, "Remove key").clicked() {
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
            ui.add(Label::new(RichText::new(error).color(pal::bad())).wrap());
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
        widgets::footnote(ui, &note);
    });
    ui.add_space(12.0);
    // Hidden depth: other providers, model, address.
    if inline || ai.provider == ProviderKind::OpenAi || widgets::disclosure(ui, &mut st.show_other, "Provider and model") {
        widgets::card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            let field_width = (ui.available_width() - 88.0).clamp(100.0, 300.0);
            egui::Grid::new("ai-advanced").num_columns(2).spacing([14.0, 10.0]).show(ui, |ui| {
                ui.label(RichText::new("Provider").color(pal::dim()));
                egui::ComboBox::from_id_salt("ai-provider").selected_text(ai.provider.label()).width(field_width).show_ui(ui, |ui| {
                    for k in ProviderKind::ALL {
                        if ui.selectable_value(&mut ai.provider, k, k.label()).changed() {
                            // The address and model belonged to the previous provider.
                            ai.base_url.clear();
                            ai.model.clear();
                            ai.confirmed_tool_support = false;
                            ai.token_rates = None;
                            st.key_input.clear();
                            st.key_error = None;
                            action = AskAction::SettingsChanged;
                        }
                    }
                });
                ui.end_row();
                ui.label(RichText::new("Model").color(pal::dim()));
                if ui.add(TextEdit::singleline(&mut ai.model).hint_text("Required model ID").desired_width(field_width)).changed() {
                    ai.confirmed_tool_support = false;
                    ai.token_rates = None;
                    action = AskAction::SettingsChanged;
                }
                ui.end_row();
                if ai.provider.takes_address() {
                    ui.label(RichText::new("Address").color(pal::dim()));
                    let hint = match ai.provider.default_base_url() {
                        "" => "https://…/v1/",
                        u => u,
                    };
                    if ui.add(TextEdit::singleline(&mut ai.base_url).hint_text(hint).desired_width(field_width)).changed() {
                        ai.confirmed_tool_support = false;
                        ai.token_rates = None;
                        st.key_input.clear();
                        st.key_error = None;
                        action = AskAction::SettingsChanged;
                    }
                    ui.end_row();
                }
            });
            widgets::footnote(ui, "Hosted requests require OpenAI gpt-5.4-mini with Low or Medium reasoning. Local models require loopback.");
            if !ai.model.trim().is_empty() && !ai.provider().known_tool_support() {
                if ui.checkbox(&mut ai.confirmed_tool_support, "This model supports function calling").changed() {
                    action = AskAction::SettingsChanged;
                }
                widgets::footnote(ui, "Without confirmed function calling, model requests use text only.");
            }
            if ai.provider == ProviderKind::OpenAi {
                if !crate::launch::local_only() {
                    ui.hyperlink_to("OpenAI model capabilities", "https://developers.openai.com/api/docs/models");
                }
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
    if inline || widgets::disclosure(ui, &mut st.show_budgets, "Usage limits and cost estimates") {
        if let Some(usage) = &svc.executive.last_usage {
            let totals = usage.totals();
            let tokens = |n: Option<u64>| n.map_or_else(|| "unknown".into(), |n| n.to_string());
            ui.small(format!("Last proactive decision · {} request(s) · input {} tokens · output {} tokens",
                usage.rounds.len(), tokens(totals.input_tokens), tokens(totals.output_tokens)));
        }
        if ui.add_enabled_ui(!svc.busy() && !svc.draining() && !svc.executive.model_in_flight(), |ui| budget_settings(ui, ai, svc.session_usage())).inner {
            action = AskAction::SettingsChanged;
        }
    }
    action
}

pub(crate) fn session_usage(ui: &mut Ui, svc: &AssistantService, ai: &AiSettings, background: bool, activity: &str) {
    let usage = svc.usage_snapshot();
    let money = |value: f64| format!("US${value:.6}");
    let token = |i: usize| match usage.coverage[i] {
        0 => "Unavailable".to_owned(),
        n if n < usage.attempts => format!("{} reported ({n}/{})", nexus_data::names::group_digits(usage.tokens[i].min(i64::MAX as u64) as i64), usage.attempts),
        _ => nexus_data::names::group_digits(usage.tokens[i].min(i64::MAX as u64) as i64),
    };
    egui::Grid::new("session-ai-usage").show(ui, |ui| {
        widgets::kv(ui, "Activity", activity);
        widgets::kv(ui, "Provider and model", format!("{} / {}", ai.provider.label(),
            ai.provider().measurement_model(&ai.model).as_deref().unwrap_or("Unconfigured")));
        widgets::kv(ui, "Background AI", if background { "Authorized" } else { "Off" });
        widgets::kv(ui, "Model attempts", format!("{} / {}", usage.attempts, ai.usage_limits.session_requests));
        widgets::kv(ui, "Tool calls", format!("{} / {}", usage.tools, ai.usage_limits.session_tools));
        for (i, label) in ["Input tokens", "Cached input tokens", "Output tokens", "Reasoning tokens"].into_iter().enumerate() {
            widgets::kv(ui, label, token(i));
        }
        widgets::kv(ui, "Estimated hosted spending", usage.estimated_usd.map_or_else(|| "Unavailable".into(), money));
        widgets::kv(ui, "Outstanding or unreported reserve", money(usage.reserved_usd));
        widgets::kv(ui, "Estimated spending limit", ai.usage_limits.session_spend_usd.map_or_else(|| "Off".into(), money));
        widgets::kv(ui, "Request outcomes", format!("{} successful / {} failed / {} pending",
            usage.finished.saturating_sub(usage.failed), usage.failed, usage.attempts.saturating_sub(usage.finished)));
        if usage.unavailable > 0 {
            widgets::kv(ui, "Attempts missing billed tokens", usage.unavailable.to_string());
        }
        if usage.unpriced_hosted > 0 {
            widgets::kv(ui, "Hosted attempts without price", usage.unpriced_hosted.to_string());
        }
    });
    if let Some((status, detail)) = svc.executive.planning_message() {
        if activity != status {
            ui.label(egui::RichText::new(status).color(crate::theme::pal::warn()));
        }
        ui.label(detail);
    }
    if let Some(usage) = &svc.executive.last_usage
        && let Some(model) = &usage.reported_model
    {
        let model = if usage.multiple_models { "Multiple models reported" } else { model };
        widgets::footnote(ui, &format!("Model reported during planning / {model}"));
    }
    widgets::footnote(ui, "Estimates use configured flat rates and may differ from provider billing. Set rates and limits in Ask settings.");
}

fn budget_settings(ui: &mut Ui, ai: &mut AiSettings, (requests, tools): (usize, usize)) -> bool {
    let mut changed = false;
    widgets::card_frame().show(ui, |ui| {
        widgets::footnote(ui, &format!("This app session: {requests} model attempts / {tools} tool calls. A limit of 0 blocks that activity."));
        egui::Grid::new("ask-budget-limits").num_columns(2).spacing([14.0, 10.0]).show(ui, |ui| {
            let limits = &mut ai.usage_limits;
            for (label, count, max) in [
                ("Model attempts per question", &mut limits.question_requests, nexus_ai::agent::MAX_ROUNDS),
                ("Tool calls per question", &mut limits.question_tools, nexus_ai::agent::MAX_TOOL_CALLS),
                ("Model attempts per session", &mut limits.session_requests, 10_000),
                ("Tool calls per session", &mut limits.session_tools, 10_000),
            ] {
                ui.label(label);
                changed |= ui.add(egui::DragValue::new(count).range(0..=max)).changed();
                ui.end_row();
            }
        });
        let mut capped = ai.usage_limits.session_spend_usd.is_some();
        widgets::group(ui, |g| {
            if g.switch(&mut capped, "Limit estimated hosted spending", "Applies to Ask and background planning for this app session.") {
                ai.usage_limits.session_spend_usd = capped.then_some(0.0);
                changed = true;
            }
            if let Some(limit) = &mut ai.usage_limits.session_spend_usd {
                g.row("Session limit (USD)", "Zero blocks hosted model requests.", |ui| {
                    changed |= ui.add(egui::DragValue::new(limit).range(0.0..=10_000.0).fixed_decimals(2).speed(0.01)).changed();
                });
            }
        });
        if !ai.model.trim().is_empty() {
            let mut estimate = ai.token_rates.is_some();
            if ui.checkbox(&mut estimate, "Use my model's token rates for cost estimates").changed() {
                ai.token_rates = estimate.then(TokenRates::default);
                changed = true;
            }
            let cached = ai.effective_rates().and_then(|r| r.cached_usd_per_million);
            if let Some(rates) = &mut ai.token_rates {
                ui.horizontal(|ui| {
                    ui.label("USD / million input tokens");
                    changed |= ui.add(egui::DragValue::new(&mut rates.input_usd_per_million).range(0.0..=10_000.0).speed(0.01)).changed();
                });
                ui.horizontal(|ui| {
                    ui.label("USD / million output tokens");
                    changed |= ui.add(egui::DragValue::new(&mut rates.output_usd_per_million).range(0.0..=10_000.0).speed(0.01)).changed();
                });
                ui.horizontal(|ui| {
                    ui.label("USD / million cached input tokens");
                    let mut rate = cached.unwrap_or(rates.input_usd_per_million);
                    if ui.add(egui::DragValue::new(&mut rate).range(0.0..=rates.input_usd_per_million.max(0.0)).speed(0.001)).changed() {
                        rates.cached_usd_per_million = Some(rate);
                        changed = true;
                    }
                });
                widgets::footnote(ui, "Reported cache hits use the cached rate. Missing cache counts use full input price. Output includes reasoning.");
            }
        }
    });
    changed
}

fn chat(ui: &mut Ui, svc: &mut AssistantService, st: &mut AskUi, provider: ProviderKind, text_only: bool, ready: bool, media: &crate::game_media::Catalogue) -> AskAction {
    let caller = crate::ai_tools::Caller::for_provider(provider);
    let colors = crate::theme::workspace_colors();
    let top = ui.available_rect_before_wrap();
    let panel = ui.painter().add(egui::Shape::Noop);
    let mut back = false;
    let compact = ui.available_width() < 670.;
    let status = provider_context(provider, ready, text_only);
    let subtitle = match svc.model.as_ref().filter(|_| ready) {
        Some(model) => format!("Shared conversation · {status} · Last model {model}"),
        None => format!("Shared conversation · {status}"),
    };
    let mut toolbar = |ui: &mut Ui| {
        if ui.add(egui::Button::new(RichText::new("Return to Dashboard").size(12.))
            .fill(colors.secondary).stroke(egui::Stroke::new(1., colors.control))).clicked() {
            back = true;
        }
        if widgets::icon_button(ui, icon::GEAR_SIX, "Assistant settings").clicked() {
            st.show_setup = true;
        }
        if widgets::icon_button(ui, icon::LIST_CHECKS, "What Ask can see and do").clicked() {
            st.show_tools = !st.show_tools;
        }
        if !svc.exchanges.is_empty() && widgets::icon_button(ui, icon::NOTE_PENCIL, "New conversation").clicked() {
            svc.clear();
        }
    };
    egui::Frame::new().inner_margin(egui::Margin::symmetric(18, 10)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            let width = (ui.available_width() - if compact { 0. } else { 300. }).max(1.);
            ui.vertical(|ui| {
                ui.set_width(width);
                ui.spacing_mut().item_spacing.y = 1.;
                ui.label(RichText::new("Ask Praetorium").font(crate::theme::bold(17.)).color(colors.text));
                ui.add(Label::new(RichText::new(&subtitle).size(11.).color(colors.muted)).truncate()).on_hover_text(subtitle);
            });
            if !compact { ui.with_layout(Layout::right_to_left(Align::Center), &mut toolbar); }
        });
        if compact { ui.horizontal_wrapped(&mut toolbar); }
    });
    if back { return AskAction::Dashboard; }
    ui.painter().hline(top.x_range(), ui.cursor().top() - 4., egui::Stroke::new(1., colors.border));
    if st.voice_info {
        let mut open_settings = false;
        let voice = egui::Modal::new(egui::Id::new("ask-voice")).show(ui.ctx(), |ui| {
            let available = ui.ctx().content_rect().size() - egui::Vec2::splat(56.);
            ui.set_width(available.x.clamp(1., 640.));
            ui.set_max_height(available.y.max(1.));
            ui.style_mut().scroll_animation = egui::style::ScrollAnimation::none();
            let first = std::mem::take(&mut st.focus_dialog);
            ui.horizontal_wrapped(|ui| {
                let close = ui.button("Close");
                if first { close.request_focus(); }
                if close.clicked() { st.voice_info = false; }
                ui.label(RichText::new("Voice & speech options").font(crate::theme::bold(19.)));
            });
            ui.horizontal_wrapped(|ui| {
                open_settings = ui.button("Open Voice & alerts").clicked();
                ui.label(if st.spoken_alerts { "Speech enabled" } else { "Speech disabled" });
            });
            ui.separator();
            let height = ui.available_height().max(1.);
            let mut area = ScrollArea::vertical().id_salt("ask-voice-options").min_scrolled_height(0.);
            if first { area = area.vertical_scroll_offset(0.); }
            area.max_height(height).show(ui, |ui| {
                    super::dashboard::page_detail(ui, height);
                    ui.spacing_mut().item_spacing = egui::vec2(12., 10.);
                    ui.columns(if ui.available_width() >= 480. { 2 } else { 1 }, |cols| {
                        for (i, (title, body)) in [
                            ("Voice input", "Dictation is unavailable. The microphone is not listening."),
                            ("Spoken alerts", "Manage speech output in Settings. VoiceAttack handles its own commands."),
                        ].into_iter().enumerate() {
                            let index = i % cols.len();
                            egui::Frame::new().fill(colors.secondary)
                                .stroke(egui::Stroke::new(1., colors.control)).inner_margin(10)
                                .corner_radius(6).show(&mut cols[index], |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.strong(title);
                                    ui.label(body);
                                });
                        }
                    });
                });
        });
        if open_settings {
            st.voice_info = false;
            st.focus_composer = true;
            return AskAction::VoiceSettings;
        }
        if voice.should_close() || !st.voice_info {
            st.voice_info = false;
            st.focus_composer = true;
        }
    }
    // What Ask can see and do: under the toolbar, scrolling on its own, so a long conversation doesn't hide it.
    if st.show_tools {
        ui.add_space(6.0);
        let pill = super::dashboard::draft_height(ui, &st.input, ui.available_width());
        let room = (ui.available_height() - pill - 90.).max(1.);
        ScrollArea::vertical().id_salt("ask-tools").min_scrolled_height(0.)
            .max_height(room.min(ui.available_height() * 0.6)).auto_shrink([false, true]).show(ui, |ui| {
            centered(ui, COLUMN, |ui| {
                if capabilities(ui, caller, text_only, ready) {
                    st.show_tools = false;
                    st.focus_composer = true;
                }
            });
        });
        ui.add_space(6.0);
    }
    conversation(ui, svc, st, ready, text_only, None, media, Some((top, panel, colors)))
}

fn provider_context(provider: ProviderKind, ready: bool, text_only: bool) -> String {
    if !ready {
        return "Current session · Local answers".into();
    }
    let scope = if provider == ProviderKind::Local { "Local model" } else { "Configured model" };
    let mode = if text_only { " · Text only" } else { "" };
    format!("Current session · {scope} · {}{mode}", provider.label())
}

pub(crate) fn mission_chat(ui: &mut Ui, svc: &mut AssistantService, st: &mut AskUi, ai: &AiSettings,
    context: &str, media: &crate::game_media::Catalogue,
) -> AskAction {
    let cfg = ai.provider();
    widgets::footnote(ui, &provider_context(ai.provider, ai.is_ready(), !cfg.tools_enabled()));
    conversation(ui, svc, st, ai.is_ready(), !cfg.tools_enabled(), Some(context), media, None)
}

fn conversation(ui: &mut Ui, svc: &mut AssistantService, st: &mut AskUi, ready: bool, text_only: bool,
    context: Option<&str>, media: &crate::game_media::Catalogue,
    panel: Option<(egui::Rect, egui::layers::ShapeIdx, crate::app::shell::foundation::Colors)>,
) -> AskAction {
    let embedded = context.is_some();
    let pane = usize::from(embedded);
    let mut action = AskAction::None;
    if svc.draining() {
        widgets::footnote(ui, "Waiting for the previous task to finish stopping.");
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(150));
    }
    let offer_expanded = ready && !text_only && !svc.busy()
        && TaskClass::classify(&st.input) == TaskClass::Planning;
    // The composer is outside the transcript. Reserve its frame, inter-row
    // gaps and actions first. Short panes scroll the draft sooner.
    let gap = ui.spacing().item_spacing.y;
    let line = ui.text_style_height(&egui::TextStyle::Body);
    let width = ui.available_width().min(COLUMN) - 22.0;
    let expanded_label = "Send with expanded budget (may cost more)";
    let expanded = if offer_expanded {
        let wrap = (width - 2.0 * ui.spacing().button_padding.x).max(1.0);
        let text = ui.painter().layout(expanded_label.into(), egui::FontId::proportional(crate::theme::size::CALLOUT), pal::text(), wrap);
        gap + (text.size().y + 2.0 * ui.spacing().button_padding.y).max(32.0)
    } else { 0.0 };
    // The centered horizontal container also advances by one spacing
    // interval. Leave two physical rounding boundaries inside the pane.
    let controls = 24.0 + 3.0 * gap + 36.0 + expanded + if width < 320.0 { 32.0 + gap } else { 0.0 };
    let draft_height = (ui.available_height() - controls - 24.0).clamp(line, line * 5.0 + 8.0);
    let pill = super::dashboard::draft_height(ui, &st.input, ui.available_width());
    let input_h = if embedded { controls + draft_height } else { pill + expanded + 2. * gap };
    let transcript_height = (ui.available_height() - input_h).max(1.);
    if let Some((mut rect, shape, colors)) = panel {
        rect.max.y = ui.cursor().top() + transcript_height;
        ui.painter().set(shape, egui::Shape::rect_filled(rect, 7, colors.panel));
        ui.painter().rect_stroke(rect, 7, egui::Stroke::new(1., colors.border), egui::StrokeKind::Inside);
    }
    let scroll = ScrollArea::vertical()
        .id_salt(("ask-chat", embedded))
        .max_height(transcript_height)
        .min_scrolled_height(1.0)
        .auto_shrink([false, false])
        .stick_to_bottom(true)
        .show(ui, |ui| {
            centered(ui, COLUMN, |ui| {
                if svc.exchanges.is_empty() && embedded {
                    widgets::footnote(ui, "Ask about the recommendation, next step, sampling progress or rewards.");
                } else if svc.exchanges.is_empty() {
                    ui.add_space((ui.available_height() * 0.17).clamp(16.0, 110.0));
                    widgets::empty(ui, icon::SPARKLE, "What do you want to do, Commander?", if !ready {
                        "Ask about your credit balance, current system, fleet, or active objective. Connect a model for other questions."
                    } else if text_only {
                        "Model requests use text-only mode."
                    } else {
                        "Ask about your ship, cargo or available market observations."
                    });
                    ui.vertical_centered(|ui| {
                        for s in NATIVE_SUGGESTIONS.iter().chain(SUGGESTIONS.iter().filter(|_| ready && !text_only)) {
                            if ui.add_enabled_ui(!svc.draining(), |ui| widgets::chip(ui, s)).inner.clicked() {
                                action = AskAction::Ask { question: s.to_string(), allow_expanded: false };
                            }
                            ui.add_space(2.0);
                        }
                    });
                }
                render_exchanges(ui, svc, media, embedded, &mut action);
                if let Some(ex) = svc.exchanges.last()
                    && !svc.busy() && !svc.draining()
                    && (ex.stopped || matches!(ex.answer, Some(Err(_))))
                {
                    let retry = widgets::button(ui, "Edit last question and retry");
                    let replace = if st.input.is_empty() || st.input == ex.question {
                        retry.clicked()
                    } else {
                        let mut confirmed = false;
                        egui::Popup::menu(&retry).show(|ui| {
                            ui.label("Replace your unsent draft with the last question?");
                            ui.horizontal(|ui| {
                                if ui.button("Keep draft").clicked() { ui.close(); }
                                if ui.button("Replace draft").clicked() {
                                    confirmed = true;
                                    ui.close();
                                }
                            });
                        });
                        confirmed
                    };
                    if replace {
                        st.input.clone_from(&ex.question);
                        st.focus_composer = true;
                    }
                }
                if !svc.busy() && !svc.draining()
                    && let Some(ex) = svc.exchanges.last().filter(|ex| matches!(ex.answer, Some(Ok(_))))
                {
                    ui.horizontal_wrapped(|ui| {
                        for question in ex.presentation.follow_ups.iter().filter(|question| *question != &ex.question) {
                            if widgets::button(ui, question).clicked() {
                                action = AskAction::Ask { question: question.clone(), allow_expanded: false };
                            }
                        }
                    });
                }
                ui.add_space(12.0);
                if std::mem::take(&mut st.follow_latest[pane]) {
                    ui.scroll_to_cursor(Some(Align::BOTTOM));
                }
            });
        });
    #[cfg(test)]
    { st.transcript_offset = scroll.state.offset.y; }
    let remaining = scroll.content_size.y - scroll.inner_rect.height() - scroll.state.offset.y;
    if !embedded {
        use super::dashboard;
        let id = egui::Id::new("dashboard-composer");
        if st.focus_composer && ui.memory(|m| m.allows_interaction(ui.layer_id())) {
            st.focus_composer = false;
            ui.memory_mut(|m| m.request_focus(id));
        }
        let idle = !svc.busy() && !svc.draining();
        let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), pill), egui::Sense::hover());
        let mut editor = ui.new_child(egui::UiBuilder::new().max_rect(rect));
        match dashboard::composer(&mut editor, &format!("●  Current commander · General Ask{}", svc.selection_label()), &mut st.input, !idle) {
            Some(dashboard::Action::Ask(question)) => { svc.sending_draft = true; action = AskAction::Ask { question, allow_expanded: false }; }
            Some(dashboard::Action::Context) => {
                st.context_open = true;
                st.focus_dialog = true;
            }
            Some(dashboard::Action::Voice) => {
                st.voice_info = true;
                st.focus_dialog = true;
            }
            _ => {}
        }
        let meta = egui::Rect::from_min_size(rect.right_bottom() - egui::vec2(138., 24.), egui::vec2(128., 22.));
        let mut tools = ui.new_child(egui::UiBuilder::new().max_rect(meta).layout(Layout::right_to_left(Align::Center)));
        if svc.busy() && tools.small_button("Stop").clicked() { svc.stop(); }
        if remaining > 24. && tools.small_button("Latest").clicked() {
            st.follow_latest[pane] = true;
            ui.ctx().request_repaint();
        }
        if offer_expanded && idle && !st.input.trim().is_empty() && widgets::button(ui, expanded_label).clicked() {
            svc.sending_draft = true;
            action = AskAction::Ask { question: std::mem::take(&mut st.input), allow_expanded: true };
            st.focus_composer = true;
        }
        if matches!(action, AskAction::Ask { .. }) {
            st.follow_latest[pane] = true;
            ui.ctx().request_repaint();
        }
        return action;
    }
    centered(ui, COLUMN, |ui| {
        let hint = if embedded { "Ask about this objective" } else if svc.exchanges.is_empty() {
            "Ask a question"
        } else {
            "Ask a follow-up"
        };
        let idle = !svc.busy() && !svc.draining();
        egui::Frame::new().fill(pal::field()).corner_radius(16)
            .stroke(egui::Stroke::new(1.0, pal::boundary())).inner_margin(10).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let id = egui::Id::new("assistant-composer");
            if std::mem::take(&mut st.focus_composer) {
                ui.memory_mut(|memory| memory.request_focus(id));
            }
            let focused = ui.memory(|memory| memory.has_focus(id));
            let enter = focused && ui.input_mut(|input| {
                // IME Enter commits the composition first. A subsequent Enter submits.
                let mut used_ime = st.composing;
                for event in &input.events {
                    if let egui::Event::Ime(event) = event {
                        used_ime = true;
                        st.composing = matches!(event, egui::ImeEvent::Preedit { text, .. } if !text.is_empty());
                    }
                }
                if used_ime || !idle {
                    return false;
                }
                let mut send = false;
                input.events.retain(|event| {
                    let submit = matches!(event, egui::Event::Key {
                        key: egui::Key::Enter, pressed: true, modifiers, ..
                    } if *modifiers == egui::Modifiers::NONE);
                    send |= submit;
                    !submit
                });
                send
            });
            if !focused {
                st.composing = false;
            }
            let line_height = ui.text_style_height(&egui::TextStyle::Body);
            let field = ScrollArea::vertical().id_salt("draft-scroll").max_height(draft_height)
                .min_scrolled_height(line_height)
                .auto_shrink([false, true]).show(ui, |ui| {
                    ui.add(TextEdit::multiline(&mut st.input).id(id)
                        .return_key(egui::KeyboardShortcut::new(egui::Modifiers::SHIFT, egui::Key::Enter))
                        .desired_width(ui.available_width()).desired_rows(1)
                        .char_limit(nexus_ai::agent::MAX_QUESTION_BYTES)
                        .hint_text(hint).frame(egui::Frame::new()))
                }).inner;
            let jump = |ui: &mut Ui| widgets::button(ui, "Jump to latest").clicked();
            let stacked = ui.available_width() < 320.0;
            if stacked && remaining > 24.0 && jump(ui) {
                st.follow_latest[pane] = true;
                ui.ctx().request_repaint();
            }
            // A wrapping row treats the trailing RTL layout as a new full-width row.
            ui.horizontal(|ui| {
                if !stacked && remaining > 24.0 && jump(ui) {
                    st.follow_latest[pane] = true;
                    ui.ctx().request_repaint();
                }
                let scope = context.unwrap_or("Current session");
                let scope = format!("Context · {scope}");
                let send_width = widgets::line_width(ui, "Send", crate::theme::display(14.0)).max(52.0) + 28.0;
                ui.add_sized([(ui.available_width() - send_width).max(72.0), 24.0],
                    Label::new(RichText::new(&scope).size(12.0).color(pal::dim())).truncate())
                    .on_hover_text(scope);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if svc.busy() {
                        if widgets::primary_button(ui, "Stop").clicked() {
                            svc.stop();
                        }
                    } else {
                        let can_send = idle && !st.input.trim().is_empty();
                        let send = ui.add_enabled_ui(can_send, |ui| widgets::primary_button(ui, "Send")).inner;
                        if can_send && (enter || send.clicked()) {
                            action = AskAction::Ask { question: std::mem::take(&mut st.input), allow_expanded: false };
                            field.request_focus();
                        }
                    }
                });
            });
            if offer_expanded && idle && !st.input.trim().is_empty()
                && widgets::button(ui, expanded_label).clicked()
            {
                action = AskAction::Ask { question: std::mem::take(&mut st.input), allow_expanded: true };
                field.request_focus();
            }
        });
    });
    if matches!(action, AskAction::Ask { .. }) {
        st.follow_latest[pane] = true;
        ui.ctx().request_repaint();
    }
    action
}

fn usage_details(ui: &mut Ui, exchange: &mut Exchange) {
    let Some(usage) = &exchange.usage else { return };
    let heading = if exchange.native_evidence.is_empty() { "Usage details" } else { "Evidence · Usage details" };
    if !widgets::disclosure(ui, &mut exchange.usage_open, heading) {
        return;
    }
    if exchange.native_evidence.is_empty() && exchange.mission.is_none() {
        widgets::footnote(ui, "No historical context snapshot is available for this turn.");
    }
    let outcome = match &exchange.answer {
        Some(Ok(_)) => "Answered",
        Some(Err(_)) => "Failed",
        None => "Stopped",
    };
    let Some(provider) = usage.provider else {
        widgets::footnote(ui, &format!("Local answer / {:.3} s / 0 model requests", usage.elapsed.as_secs_f64()));
        for evidence in &exchange.native_evidence {
            widgets::footnote(ui, evidence);
        }
        return;
    };
    widgets::footnote(ui, &format!("{} / {outcome} / {:.2} s", provider.label(), usage.elapsed.as_secs_f64()));
    let model = usage.model.as_deref().unwrap_or("Unavailable");
    let reported = if usage.multiple_models { "Multiple models reported" } else { usage.reported_model.as_deref().unwrap_or("Unavailable") };
    widgets::footnote(ui, &format!("Configured model: {model} / Reported model: {reported}"));
    if let (Some(policy), Some(model_budget)) = (usage.policy, usage.model_budget) {
        let budget = if policy.expanded { "Expanded with permission" } else { "Standard" };
        let effort = model_budget.reasoning_effort.unwrap_or("Provider default");
        widgets::footnote(ui, &format!("{} / {budget} / Reasoning: {effort}", policy.class.label()));
        widgets::footnote(ui, &format!("Per question: up to {} model attempts and {} tool calls", policy.requests, policy.tools));
        widgets::footnote(ui, &format!("Per attempt: up to {} KiB context and {} output tokens",
            policy.context_bytes / 1024, model_budget.output_tokens));
    }
    if usage.text_fallback {
        widgets::footnote(ui, "Text-only fallback. Function calling support is unconfirmed.");
    }
    if let Some(limit) = usage.limit {
        widgets::footnote(ui, &format!("Budget reached: {limit}"));
    }
    let offered = usage.tools_offered.map_or_else(|| "unavailable".into(), |n| n.to_string());
    widgets::footnote(ui, &format!("Model attempts: {} / Tools offered: {offered} / Tool calls run: {}", usage.rounds.len(), usage.tools_invoked));

    let totals = usage.totals();
    if usage.rounds.is_empty() {
        return;
    }
    let cost = usage.estimated_cost().map_or_else(|| "Unavailable".into(), |cost| format!("US${cost:.6}"));
    widgets::footnote(ui, &format!("Estimated token cost: {cost}"));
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
        ui.horizontal_wrapped(|ui| {
            let accept = widgets::primary_button(ui, "Accept route").clicked();
            let reject = widgets::button(ui, "Reject route").clicked();
            (accept || reject).then_some(accept)
        }).inner
    }).inner
}

fn capabilities(ui: &mut Ui, caller: crate::ai_tools::Caller, text_only: bool, ready: bool) -> bool {
    use crate::ai_tools::{Caller, TOOLS, Tool};
    let groups: [(&str, Pick, &str); 2] = [
        ("Reads your game and Praetorium's own database", |t| t.read_only && !t.online, "Searches cover available local observations."),
        ("Uses online lookups", |t| t.read_only && t.online, "Route planners use Spansh. A proposal requires your approval here."),
    ];
    let mut closed = false;
    widgets::card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(RichText::new("What I can see and do").font(display(size::HEADLINE)).color(pal::text()));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| closed = widgets::icon_button(ui, icon::X, "Close").clicked());
        });
        widgets::footnote(ui, "Ask can answer credit balance, current system, fleet, and active objective questions from local records.");
        let output = if text_only { nexus_ai::TEXT_ONLY_OUTPUT_TOKENS } else { nexus_ai::agent::MAX_OUTPUT_TOKENS };
        widgets::footnote(ui, &format!(
            "Questions can use up to {} KiB, including any game context. Model responses can use up to {} output tokens.",
            nexus_ai::agent::MAX_QUESTION_BYTES / 1024, nexus_data::names::group_digits(i64::from(output)),
        ));
        if !ready || text_only {
            if text_only {
                widgets::footnote(ui, "Text-only model requests exclude gameplay context and tools.");
            }
            return;
        }
        let cols = if ui.available_width() > 620.0 { 2 } else { 1 };
        for (heading, pick, note) in groups {
            let tools: Vec<&Tool> = TOOLS.iter().filter(|t| t.available_to(caller) && pick(t)).collect();
            if tools.is_empty() {
                continue;
            }
            ui.add_space(12.0);
            ui.label(RichText::new(heading).font(display(size::CALLOUT)).color(pal::text()));
            ui.columns(cols, |c| {
                for (i, t) in tools.iter().enumerate() {
                    // Plain top-down: the columns' own layout would justify the text.
                    c[i % cols].vertical(|ui| {
                        ui.add_space(6.0);
                        ui.label(RichText::new(t.title).color(pal::text())).on_hover_text(t.description);
                        ui.add(Label::new(RichText::new(first_sentence(t.description)).size(size::FOOTNOTE).color(pal::dim())).wrap());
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

/// The commander's question, aligned to the right of the conversation.
fn question_bubble(ui: &mut Ui, text: &str, width: f32) {
    ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
        egui::Frame::new().fill(if ui.visuals().dark_mode { egui::Color32::from_rgb(41,52,64) } else { pal::card_hi() }).corner_radius(egui::CornerRadius { se: 3, ..egui::CornerRadius::same(12) }).stroke(egui::Stroke::new(1., pal::separator())).inner_margin(egui::Margin::symmetric(12,9)).show(ui, |ui| {
            ui.set_max_width((width * 0.88 - 24.0).max(0.0));
            ui.add(Label::new(RichText::new(text).size(size::BODY)).wrap());
        });
    });
}

/// Simple Markdown: headings, bullet and numbered lists (hanging indent), **bold**.
pub(super) fn markdown(ui: &mut Ui, text: &str) {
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
        let size = if heading { size::TITLE3 } else { size::BODY };
        let mut job = LayoutJob::default();
        let normal = TextFormat { font_id: if heading { display(size) } else { FontId::proportional(size) }, color: pal::text(), line_height: Some(size * 1.42), ..Default::default() };
        let strong = TextFormat { font_id: display(size), color: pal::text(), line_height: Some(size * 1.42), ..Default::default() };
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
                    ui.add_sized([16.0, size * 1.42], Label::new(RichText::new(m).size(size).color(pal::dim())));
                    ui.add(Label::new(job).wrap());
                });
            }
            None => {
                ui.add(Label::new(job).wrap());
            }
        }
    }
}


#[test]
fn refinement_objectives_drag_scroll_and_five_line_draft() {
    use egui::{Event, Modifiers, pos2, vec2};
    let ctx = egui::Context::default();
    crate::theme::install(&ctx);
    let media = crate::game_media::Catalogue::load(&ctx);
    let mut svc = AssistantService::demo();
    let mut st = AskUi::default();
    st.input = "line one\ntwo\nthree\nfour\nfive".into();
    let mut frame = |events| {
        let mut divider = 0.0;
        let mut mission = 0.0;
        let mut output = ctx.run_ui(egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(pos2(0.0, 0.0), vec2(1300.0, 450.0))),
            events, ..Default::default()
        }, |ui| {
            let limit = widgets::inspector_limit(ui.available_width(), 580.0, 420.0, 600.0).unwrap();
            let panel = egui::Panel::right("objectives-conversation-right").resizable(true)
                .default_size(520.0).min_size(420.0).max_size(limit)
                .frame(widgets::card_frame().outer_margin(egui::Margin { left: 18, ..Default::default() }))
                .show(ui, |ui| {
                    ui.set_height(ui.available_height());
                    let bottom = ui.max_rect().bottom();
                    mission_chat(ui, &mut svc, &mut st, &AiSettings::default(), "Survey", &media);
                    assert!(ui.min_rect().bottom() <= bottom + 1.0, "composer bottom {} exceeds {bottom}", ui.min_rect().bottom());
                });
            divider = panel.response.rect.left();
            mission = ScrollArea::vertical().id_salt("mission").auto_shrink([false, false]).show(ui, |ui| {
                ui.set_min_height(2000.0);
            }).state.offset.y;
        });
        output.textures_delta.clear();
        (divider, mission, st.transcript_offset)
    };
    let button = |pos, pressed| Event::PointerButton {
        pos, button: egui::PointerButton::Primary, pressed, modifiers: Modifiers::NONE,
    };
    let wheel = |x, y| vec![Event::PointerMoved(pos2(x, 100.0)), Event::MouseWheel {
        phase: egui::TouchPhase::Move, unit: egui::MouseWheelUnit::Point, delta: vec2(0.0, y), modifiers: Modifiers::NONE,
    }];
    frame(vec![]);
    let (left, _, _) = frame(vec![]);
    let start = pos2(left + 2.0, 180.0);
    let end = start - vec2(55.0, 0.0);
    frame(vec![Event::PointerMoved(start)]);
    frame(vec![button(start, true)]);
    for step in 1..=5 { frame(vec![Event::PointerMoved(start.lerp(end, step as f32 / 5.0))]); }
    frame(vec![button(end, false)]);
    let (moved, _, bottom) = frame(vec![]);
    assert!(moved < left - 20.0, "{left} -> {moved}");
    frame(wheel(1000.0, 80.0));
    for _ in 0..20 { frame(vec![]); }
    let (_, stationary, chat) = frame(vec![]);
    assert!(chat < bottom && stationary == 0.0, "{bottom} {chat} {stationary}");
    frame(vec![Event::PointerMoved(pos2(200.0, 100.0))]);
    frame(wheel(200.0, -80.0));
    let (_, scrolled, same) = frame(vec![]);
    assert!(scrolled > 0.0 && (same - chat).abs() < 1.0, "{scrolled} {same} {chat}");
}


pub(super) fn render_exchanges(ui: &mut Ui, svc: &mut AssistantService, media: &crate::game_media::Catalogue, embedded: bool, action: &mut AskAction) {
    let width = ui.available_width();
    for (index, ex) in svc.exchanges.iter_mut().enumerate() {
        ui.push_id(index, |ui| {
        ui.add_space(if index == 0 { 10.0 } else { 17.0 });
        if let Some(mission) = &ex.mission {
            widgets::footnote(ui, mission);
        }
        question_bubble(ui, &ex.question, width);
        for snapshot in &ex.presentation.snapshots { ui.small(snapshot.line()); }
        ui.add_space(8.0);
        ui.label(RichText::new(format!("{} PRAETORIUM", icon::SPARKLE)).size(11.).strong().color(pal::accent()));
        ui.add_space(8.0);
        match &ex.answer {
            None if ex.stopped => {
                widgets::recommendation(ui, "Response stopped", |ui| {
                    widgets::footnote(ui, "The question is available to edit and retry.");
                });
            }
            None => {
                widgets::recommendation(ui, svc.status.as_deref().unwrap_or("Thinking…"), |ui| {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        widgets::footnote(ui, "Waiting for the response");
                    });
                });
            }
            Some(Ok(text)) => {
                let format = if ex.usage.as_ref().is_some_and(|usage| usage.provider.is_none()) {
                    ReplyFormat::Plain
                } else {
                    ReplyFormat::Markdown
                };
                if let Some(selected) = super::response::show(ui, ex.presentation.content(text, format), media, embedded) {
                    *action = AskAction::Presentation(selected);
                }
                ui.add_space(6.0);
                let copied = ui.id().with("copy-reply");
                let now = ui.input(|input| input.time);
                let feedback = ui.ctx().data(|data| data.get_temp::<f64>(copied)).is_some_and(|until| until > now);
                if widgets::button(ui, if feedback { "Copied" } else { "Copy reply" }).clicked() {
                    ui.ctx().copy_text(text.clone());
                    ui.ctx().data_mut(|data| data.insert_temp(copied, now + 2.0));
                    ui.ctx().request_repaint_after(std::time::Duration::from_secs(2));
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
                    ui.label(RichText::new(format!("{} {}", icon::CHECK, nouns.join(" · "))).size(size::CAPTION).color(pal::dim()));
                }
            }
            Some(Err(e)) => {
                ui.add(Label::new(RichText::new(format!("{} {e}", icon::WARNING_CIRCLE)).color(pal::bad())).wrap());
            }
        }
        if ex.answer.is_some() || ex.stopped {
            usage_details(ui, ex);
        }
        });
    }
}

#[test]
fn six_dashboard_copies_survive_short_ask_and_keep_the_draft() {
    use crate::interaction::Screen;
    let mut screen = Screen::new(420., 475.);
    let media = crate::game_media::Catalogue::load(&screen.ctx);
    let mut svc = AssistantService::default();
    let mut st = AskUi { input: "Keep this draft".into(), ..Default::default() };
    let mut ai = AiSettings::default();
    let gs = nexus_model::GameState::default();
    let names = ["Current system", "Active objective", "Navigation", "Active ship",
        "Activity intelligence", "Operational Watch"];
    let mut select = |ui: &mut Ui| {
        for name in names {
            super::dashboard::attach(ui, &mut svc, name, &format!("{name} {}", "Long recorded value ".repeat(4)), gs.last_event, Some(7));
        }
    };
    // Select in reverse so each remaining button stays in view as copies wrap.
    screen.settle(&mut select);
    for name in names.into_iter().rev() {
        screen.click(&format!("Attach {name}"), &mut select);
    }
    let copies = |s: &AssistantService| s.selections.iter().map(|r| r.line()).collect::<Vec<_>>();
    let before = copies(&svc);
    assert_eq!(before.len(), 6);
    assert!(before.iter().all(|line| line.ends_with("journal time unknown")));
    let mut draw = |ui: &mut Ui| {
        st.dashboard_records = Some(["Docked".into(), "Before action · Journal not live".into()]);
        assert!(matches!(show(ui, &mut svc, &mut st, &mut ai, &media, &gs, Some((7,"Changed")), None), AskAction::None));
    };
    screen.settle(&mut draw);
    screen.click(icon::PLUS, &mut draw);
    let back = screen.rect("Return to composer");
    let title = screen.rect("Context for your next message");
    screen.key(egui::Key::PageDown, &mut draw);
    assert!(screen.find("Context for your next message").is_none());
    assert_eq!(back, screen.rect("Return to composer"));
    screen.key(egui::Key::PageUp, &mut draw);
    assert_eq!(title, screen.rect("Context for your next message"));
    screen.scroll(210., 310., -2400., &mut draw);
    assert_eq!(back, screen.rect("Return to composer"));
    screen.click("Return to composer", &mut draw);
    assert_eq!(copies(&svc), before);
    assert_eq!(st.input, "Keep this draft");
    assert!(svc.exchanges.is_empty());
}

#[test]
fn ask_voice_settings_keeps_unsubmitted_input() {
    use crate::interaction::Screen;
    let mut screen = Screen::new(380., 410.);
    let media = crate::game_media::Catalogue::load(&screen.ctx);
    let mut svc = AssistantService::default();
    let mut st = AskUi { input: "Unsaved".into(), spoken_alerts: true, ..Default::default() };
    let mut ai = AiSettings::default();
    let gs = nexus_model::GameState::default();
    let mut opened = false;
    let mut draw = |ui: &mut Ui| {
        match show(ui, &mut svc, &mut st, &mut ai, &media, &gs, None, None) {
            AskAction::VoiceSettings => opened = true,
            AskAction::None => {},
            _ => panic!("unexpected action"),
        }
    };
    screen.settle(&mut draw);
    screen.click(icon::MICROPHONE, &mut draw);
    screen.whole("Speech enabled");
    screen.click("Open Voice & alerts", &mut draw);
    assert!(opened && !st.voice_info);
    assert_eq!(st.input, "Unsaved");
    assert!(svc.exchanges.is_empty());
}

#[test]
fn commander_change_retires_shared_draft_focus_and_composition() {
    let ctx = egui::Context::default();
    let mut st = AskUi { input: "Prior commander".into(), composing: true, context_open: true,
        dashboard_records: Some(["Travel".into(), "Low fuel".into()]), ..Default::default() };
    let id = egui::Id::new("dashboard-composer");
    ctx.data_mut(|d| d.insert_temp(id, true));
    ctx.memory_mut(|m| m.request_focus(id));
    st.retire_draft(&ctx);
    assert!(st.input.is_empty() && !st.composing && !st.context_open && st.dashboard_records.is_none());
    assert!(!ctx.memory(|m| m.has_focus(id)));
    assert!(ctx.data(|d| d.get_temp::<bool>(id)).is_none());
}

#[test]
fn full_ask_attaches_watch_and_activity_without_sending_or_replacing_copies() {
    use crate::interaction::Screen;
    let mut screen = Screen::new(1220., 850.);
    let media = crate::game_media::Catalogue::load(&screen.ctx);
    let mut svc = AssistantService::default();
    let mut st = AskUi { input: "Unsaved".into(), ..Default::default() };
    let mut ai = AiSettings::default();
    let gs = nexus_model::GameState::default();
    let mut draw = |ui: &mut Ui| {
        if st.context_open {
            st.dashboard_records = Some(["Travel".into(), "Immediate · Low fuel".into()]);
        }
        assert!(matches!(show(ui, &mut svc, &mut st, &mut ai, &media, &gs, None, None), AskAction::None));
    };
    screen.settle(&mut draw);
    screen.click(icon::PLUS, &mut draw);
    screen.click("Attach Operational Watch", &mut draw);
    screen.click("Attach Activity intelligence", &mut draw);
    screen.click("Return to composer", &mut draw);
    assert_eq!(st.input, "Unsaved");
    assert_eq!(svc.selections.len(), 2);
    assert_eq!(svc.selections[0].value, "Immediate · Low fuel");
    assert!(svc.exchanges.is_empty());
}

#[test]
fn short_ask_dialogs_return_focus_without_sending() {
    use crate::interaction::Screen;
    for width in [380., 640., 980.] {
        let mut screen = Screen::new(width, 410.);
        let media = crate::game_media::Catalogue::load(&screen.ctx);
        let mut svc = AssistantService::default();
        let mut st = AskUi { input: "Unsaved\nquestion".into(), ..Default::default() };
        let mut ai = AiSettings::default();
        let gs = nexus_model::GameState::default();
        let mut draw = |ui: &mut Ui| {
            assert!(matches!(show(ui, &mut svc, &mut st, &mut ai, &media, &gs, None, None), AskAction::None));
        };
        screen.settle(&mut draw);
        screen.click(icon::PLUS, &mut draw);
        let back = screen.rect("Return to composer");
        screen.scroll(width / 2., 240., -800., &mut draw);
        assert_eq!(back, screen.rect("Return to composer"));
        screen.click("Return to composer", &mut draw);
        let id = egui::Id::new("dashboard-composer");
        assert!(screen.ctx.memory(|m| m.has_focus(id)));
        screen.click(icon::MICROPHONE, &mut draw);
        screen.whole("Voice input");
        screen.whole("Spoken alerts");
        let input = screen.rect("Voice input");
        let output = screen.rect("Spoken alerts");
        if width < 480. {
            assert!(output.top() > input.bottom());
        } else {
            assert!(output.left() > input.right());
        }
        screen.click("Close", &mut draw);
        assert!(screen.ctx.memory(|m| m.has_focus(id)));
        screen.click(icon::LIST_CHECKS, &mut draw);
        screen.rect("Unsaved");
        screen.whole(icon::ARROW_UP);
        assert_eq!(st.input, "Unsaved\nquestion");
        assert!(svc.exchanges.is_empty());
    }
}

#[test]
fn ask10r_retry_and_general_scope() {
    use crate::interaction::Screen;
    for draft in ["", "Unsent message", "   "] {
        let mut screen = Screen::new(950., 620.);
        let media = crate::game_media::Catalogue::load(&screen.ctx);
        let mut svc = AssistantService::screenshot_pending(true);
        let question = svc.exchanges[0].question.clone();
        let mut st = AskUi { input: draft.into(), ..Default::default() };
        let mut ai = AiSettings::default();
        let gs = nexus_model::GameState::default();
        let mut draw = |ui: &mut Ui| {
            assert!(matches!(show(ui, &mut svc, &mut st, &mut ai, &media, &gs, Some((1,"Read-only goal")), None), AskAction::None));
        };
        screen.settle(&mut draw);
        screen.click(icon::PLUS, &mut draw);
        screen.whole("Read-only goal");
        screen.whole("General Ask · Select records");
        screen.click("Attach Active objective", &mut draw);
        screen.whole("Remove · Read-only goal");
        screen.click("Remove · Read-only goal", &mut draw);
        screen.click("What Ask can see and do", &mut draw);
        screen.whole("What I can see and do");
        screen.click(icon::LIST_CHECKS, &mut draw);
        screen.click("Edit last question and retry", &mut draw);
        if !draft.is_empty() {
            screen.click("Replace draft", &mut draw);
        }
        assert_eq!(st.input, question);
        assert_eq!(svc.exchanges.len(), 1);
        assert!(svc.exchanges[0].stopped);
    }
}
