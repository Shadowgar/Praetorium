//! Commander identity, Frontier synchronization and existing service permissions.

use crate::secrets;
use crate::settings::Accounts;
use crate::sync::{Approval, UploadService, UploadState};
use crate::theme::{pal, size};
use crate::widgets::{self, Group, ago, badge, cards, footnote, group};
use egui::{RichText, Ui};
use egui_phosphor::regular as icon;
use nexus_uplink::{ServiceStatus, UplinkStatus};

/// What the services report, refreshed every frame while the page is open.
#[derive(Debug, Clone)]
pub struct StatusView {
    pub receipts: [Vec<String>; 4],
    pub eddn_reception: crate::market::EddnReception,
    /// One line about the incoming EDDN feed (market service).
    pub eddn_feed: Option<String>,
    pub uplink: UplinkStatus,
    pub commander_ready: bool,
    pub live_upload_source: bool,
    pub journal_version: Option<String>,
}

#[derive(Default)]
pub struct AccountsUi {
    review_owner: Option<String>,
    archives: Option<(String,u64,Vec<nexus_uplink::HeldReport>)>,
    review: Option<nexus_uplink::HeldReport>,
    review_result: Option<&'static str>,
    edsm_key_input: String,
    inara_key_input: String,
    edsm_key_error: Option<&'static str>,
    inara_key_error: Option<&'static str>,
    /// "Check again" was clicked (the app asks the uplink).
    pub check_inara: bool,
}

fn has_status(s: &ServiceStatus) -> bool {
    s.enabled || s.last_success.is_some() || s.unresolved > 0 || s.queued > 0 || s.sent > 0 || s.failed > 0 || s.paused.is_some() || s.last_error.is_some()
}

pub(crate) fn upload_label(state: UploadState) -> (&'static str, egui::Color32) {
    match state {
        UploadState::Isolated => ("Local only", pal::gray()),
        UploadState::Unavailable => ("No live session", pal::gray()),
        UploadState::AwaitingApplicationApproval => ("Awaiting application approval from Inara", pal::warn()),
        UploadState::Disabled => ("Disabled", pal::gray()),
        UploadState::MissingCommander => ("Enter your EDSM commander name", pal::warn()),
        UploadState::MissingKey => ("Missing API key", pal::warn()),
        UploadState::UnreadableKey => ("API key unreadable. Replace or remove the stored key.", pal::bad()),
        UploadState::AwaitingConsent => ("Awaiting your consent for this commander and source", pal::warn()),
        UploadState::Paused => ("Paused", pal::warn()),
        UploadState::Ready => ("Ready. Waiting for eligible live game activity.", pal::dim()),
        UploadState::Connecting => ("Connecting to verify the Inara key", pal::dim()),
        UploadState::Active => ("Active", pal::good()),
        UploadState::Failed => ("Failed. Review the service message below.", pal::bad()),
    }
}

fn upload_state(g: &mut Group, service: UploadService, acc: &Accounts, status: &StatusView) {
    if !status.commander_ready && !crate::launch::local_only() {
        g.content(|ui| { badge(ui, "Waiting for a commander", pal::gray()); });
    }
    let transport = service.transport(&status.uplink);
    let report = service.reporting_status(
        acc,
        status.live_upload_source,
        crate::launch::local_only(),
        transport,
        status.journal_version.as_deref(),
    );
    let (label, color) = upload_label(report.primary);
    g.content(|ui| {
        badge(ui, label, color);
        if !report.restrictions.is_empty() {
            footnote(ui, &report.restrictions.join(" "));
        }
    });
    let endpoint=match service {
        UploadService::Eddn=>nexus_uplink::eddn::UPLOAD_URL,
        UploadService::Edsm=>nexus_uplink::edsm::JOURNAL_URL,
        UploadService::Edastro=>nexus_uplink::edastro::JOURNAL_URL,
        UploadService::Inara=>nexus_uplink::inara::API_URL,
    };
    let mode = report.mode.label();
    g.content(|ui| {
        footnote(ui,&format!("Outbound | {mode} | consent {} | {} queued | {} failed",if acc.upload_consent[service as usize]{"yes"}else{"no"},transport.queued,transport.failed));
        if let Some(at) = transport.rules_checked {
            let age = nexus_journal::Timestamp::now().0.saturating_sub(at.0);
            let state = if (0..21600).contains(&age) { "current" } else { "refresh required before sending" };
            footnote(ui, &format!("Provider event list checked {} · {state}", at.to_iso()));
        }
        if matches!(service, UploadService::Edsm) {
            if transport.sent > 0 {
                footnote(ui, "EDSM acknowledged events this run. Acknowledgements are separate from an explicit API key check.");
            }
            if transport.history.as_ref().is_some_and(|h| h.contains("including") && h.contains("without event-level history")) {
                footnote(ui, "History is separate from live delivery. In combined totals, subtract records without event-level history from unresolved to get unresolved jumps. Skipped records are separate.");
            }
        }
        if let Some(summary) = &transport.history {
            footnote(ui, summary);
        }
        if transport.unresolved > 0 {
            badge(ui,&format!("{} held · automatic resend blocked",transport.unresolved),pal::warn());
            footnote(ui,"Held and failed counts can overlap. Review Quarantined reports for event, attempt and response details. An acknowledgement for another event does not resolve these records.");
            if matches!(service, UploadService::Edastro) {
                footnote(ui,"A batch receipt may confirm only some events. Individual outcomes remain unknown.");
            }
        }
        if transport.enabled && !transport.transmitting && transport.queued == 0
            && transport.paused.is_none() && (transport.last_error.is_none() || transport.recovered) {
            footnote(ui, "Waiting for eligible gameplay.");
        }
        if transport.transmitting { badge(ui,"Transmitting",pal::cyan()); }
        ui.push_id(service.name(),|ui|ui.collapsing("Transmission evidence",|ui|{
            footnote(ui,endpoint);
            if let Some(id)=crate::archive::source(service.name()){
                footnote(ui,&format!("Source {id} · {} · {mode} · {}",service.name(),if transport.last_success.is_some(){"receipt available"}else{"no retained confirmation"}));
            }
            let rows=&status.receipts[service as usize];
            if rows.is_empty(){footnote(ui,"No retained evidence for this commander.");}
            for row in rows {footnote(ui,row);}
        }));
    });
    status_row(g, transport, service);
}

fn sharing_consent(g: &mut Group, service: UploadService, preferred: bool, acc: &mut Accounts, status: &StatusView) -> bool {
    let consent = service.consent(acc);
    if preferred
        && service.approval() == Approval::Approved
        && status.live_upload_source
        && !crate::launch::local_only()
    {
        g.switch(consent, "Allow sharing for this commander and source", "Persists across restarts and upgrades for this account and mode. History requires a separate recovery request. Switching off revokes recovery of pending uploads.")
    } else if !status.live_upload_source {
        false
    } else {
        std::mem::take(consent)
    }
}

/// Sent / queued / failed counts, pause reason and last error, as a row of the group.
fn status_row(g: &mut Group, s: &ServiceStatus, service: UploadService) {
    if !has_status(s) {
        return;
    }
    g.content(|ui| {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
            let sent = service.acknowledgement(s.sent);
            badge(ui, &format!("This run · {sent}"), if s.sent > 0 { pal::good() } else { pal::dim() });
            if s.queued > 0 {
                badge(ui, &format!("{} queued", s.queued), pal::cyan());
            }
            if s.failed > 0 {
                badge(ui, &format!("{} failed", s.failed), pal::bad());
            }
            if let Some(t) = s.last_success {
                ui.label(RichText::new(format!("Last acknowledgement {}", ago(t))).size(size::FOOTNOTE).color(pal::dim()));
            }
        });
        if let Some(p) = &s.paused {
            ui.add(egui::Label::new(RichText::new(format!("{} Paused: {p}", icon::PAUSE_CIRCLE)).size(size::FOOTNOTE).color(pal::warn())).wrap());
        }
        if let Some(e) = &s.last_error {
            // An error the service has recovered from since is history: shown dimmed, with its age.
            let when = s.last_error_at.map(|t| format!(" ({})", ago(t))).unwrap_or_default();
            let (text, col) = if s.recovered { (format!("Later activity acknowledged · earlier issue{when} · {e}"), pal::dim()) } else { (format!("{e}{when}"), pal::bad()) };
            ui.add(egui::Label::new(RichText::new(text).size(size::FOOTNOTE).color(col)).wrap());
        }
    });
}

/// An API key row: a masked field and Save (and Remove once a key is stored). Returns true when
/// the stored (sealed) value changed.
fn key_row(g: &mut Group, stored: &mut String, input: &mut String, error: &mut Option<&'static str>, hint: &str) -> bool {
    let mut changed = false;
    let detail = secrets::status(stored).detail();
    g.row("API key", &detail, |ui| {
        // Right to left: the buttons, then the field.
        if !stored.is_empty() && widgets::button(ui, "Remove").clicked() {
            stored.clear();
            changed = true;
        }
        let save = ui.add_enabled_ui(!input.trim().is_empty(), |ui| widgets::button(ui, "Save")).inner;
        let field = ui.add(egui::TextEdit::singleline(input).password(true).hint_text(if stored.is_empty() { hint } else { "Paste a new key to replace it" }).desired_width(200.0).margin(egui::Margin::symmetric(10, 6)));
        if (save.clicked() || field.lost_focus()) && !input.trim().is_empty() {
            match secrets::seal(input.trim()) {
                Ok(sealed) => {
                    *stored = sealed;
                    input.clear();
                    *error = None;
                    changed = true;
                }
                Err(message) => *error = Some(message),
            }
        }
    });
    if let Some(message) = *error {
        g.content(|ui| footnote(ui, message));
    }
    changed
}

fn link_row(g: &mut Group, text: &str, url: &str) {
    g.content(|ui| {
        if crate::launch::local_only() {
            footnote(ui, &format!("{text} — external links are disabled in local-only mode."));
        } else {
            ui.hyperlink_to(format!("{text} {}", icon::ARROW_SQUARE_OUT), url);
        }
    });
}

pub(crate) fn inara_available(acc: &Accounts, status: &StatusView) -> bool {
    status.commander_ready && matches!(
        UploadService::Inara.state(acc, status.live_upload_source, crate::launch::local_only(), &status.uplink.inara),
        UploadState::Ready | UploadState::Active | UploadState::Connecting | UploadState::Failed
    )
}

fn inara_profile_url(url: &str) -> bool {
    url.strip_prefix("https://inara.cz/elite/cmdr/").is_some_and(|tail| {
        let id = tail.strip_suffix('/').unwrap_or(tail);
        !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit())
    })
}

/// Returns true if settings changed.
pub fn show(ui: &mut Ui, acc: &mut Accounts, st: &mut AccountsUi, cmdr_name: Option<&str>, status: &StatusView, frontier: impl FnOnce(&mut Ui)) -> bool {
    let mut changed = false;
    widgets::split_min(ui, 0.46, 280.0, 340.0, |ui| {
        widgets::card(ui, "Commander profile", |ui| {
            ui.label(RichText::new(cmdr_name.map_or_else(|| "Waiting for commander".into(), |name| format!("CMDR {name}")))
                .font(crate::theme::display(25.0)));
            if let Some(version) = &status.journal_version {
                footnote(ui, &format!("Local journal · game version {version}"));
            }
            if cmdr_name.is_none() {
                footnote(ui, "Load a commander to change market reception or access live sharing and connection checks.");
            }
        });
    }, |ui| {
        widgets::card(ui, "Profile and sharing", |ui| {
        if crate::launch::offline() && !crate::launch::isolated() {
            badge(ui, "Local only · ordinary profile", pal::dim());
            footnote(ui, "The local journal remains available. Service traffic and external links are disabled for this run. Settings are saved to your usual profile.");
        } else if crate::launch::local_only() {
            badge(ui, "Isolated test profile", pal::dim());
            footnote(ui, "Service traffic and external links are disabled. Settings are saved to the test profile. The default test profile is temporary, and an explicitly configured PRAETORIUM_HOME can be reused.");
        }
        footnote(ui, &format!("Preferences and API keys belong to this app profile. New keys are {}. Sharing requires approval for the service and your consent for this commander and source.", secrets::KEPT));
        if cmdr_name.is_none() {
            footnote(ui, "You can save account names, keys and sharing preferences now.");
        }
        });
    });
    ui.add_space(widgets::GAP);
    widgets::card(ui, "Frontier connection and records", frontier);
    ui.add_space(widgets::GAP);
    widgets::section(ui, "Service permissions and preferences");
    cards(ui, 2, 420.0, |c| {
        c.add(|ui| {
            widgets::evidence_details(ui, "EDDN · Elite Dangerous Data Network", |ui| {
                group(ui, |g| {
                    if status.commander_ready {
                        changed |= g.switch(&mut acc.eddn_listen, "Receive the live market feed", "Every commander's station data, in real time.");
                    }
                    g.content(|ui| footnote(ui, status.eddn_reception.label()));
                    if let Some(f) = &status.eddn_feed {
                        g.content(|ui| {
                            ui.label(RichText::new(format!("{} {f}", icon::BROADCAST)).size(size::FOOTNOTE).color(pal::cyan()));
                        });
                    }
                    changed |= g.switch(
                        &mut acc.eddn_upload,
                        "Prefer to share market and exploration data",
                        "Includes station prices and services, system and body scans and routes. EDDN receives your commander name as the uploader identifier and publishes a gateway-hashed identifier to listeners.",
                    );
                    if acc.eddn_upload {
                        changed |= g.switch(
                            &mut acc.eddn_paused,
                            "Pause sharing",
                            "Send nothing until you resume (also in the toolbar). What happens while paused is dropped, not sent later. Prices are only sent when you undock, so pausing while docked keeps a market you just found to yourself.",
                        );
                    }
                    if g.switch(&mut acc.eddn_test_mode, "Test mode", "Use EDDN test schemas. Unqualified senders and non-live game data cannot use live schemas.") {
                        *UploadService::Eddn.consent(acc) = false;
                        changed = true;
                    }
                    changed |= sharing_consent(g, UploadService::Eddn, acc.eddn_upload, acc, status);
                    upload_state(g, UploadService::Eddn, acc, status);
                });
            });
            widgets::evidence_details(ui, "EDAstro", |ui| {
                group(ui, |g| {
                    changed |= g.switch(&mut acc.edastro_enabled, "Prefer to share with EDAstro", "Carrier jumps and stats, station docking and organic scans requested by EDAstro. No key needed.");
                    if acc.edastro_enabled {
                        changed |= g.switch(&mut acc.edastro_paused, "Pause sharing", "Send nothing until you resume (also in the toolbar). What happens while paused is dropped, not sent later.");
                    }
                    changed |= sharing_consent(g, UploadService::Edastro, acc.edastro_enabled, acc, status);
                    upload_state(g, UploadService::Edastro, acc, status);
                });
            });
            widgets::evidence_details(ui, "EDGalaxyData", |ui| {
                footnote(ui, crate::ai_tools::archive_status(crate::launch::local_only()));
            });
        });
        c.add(|ui| {
            widgets::evidence_details(ui, "EDSM · flight log and star map", |ui| {
                group(ui, |g| {
                    changed |= g.switch(&mut acc.edsm_enabled, "Prefer to sync my journal to EDSM", "Shares supported live journal events and their current game context with your EDSM account.");
                    if acc.edsm_enabled {
                        changed |= g.switch(
                            &mut acc.edsm_paused,
                            "Pause sync",
                            "Send nothing until you resume (also in the toolbar). What happens while paused is dropped, not sent later, so your EDSM flight log has a gap for that time.",
                        );
                    }
                    g.row("EDSM account name", "", |ui| {
                        if ui.add(egui::TextEdit::singleline(&mut acc.edsm_commander).desired_width(200.0).margin(egui::Margin::symmetric(10, 6))).changed() {
                            *UploadService::Edsm.consent(acc) = false;
                            changed = true;
                        }
                    });
                    if let Some(name) = cmdr_name.filter(|name| !name.trim().is_empty() && acc.edsm_commander.trim().is_empty()) {
                        g.content(|ui| {
                            if widgets::button(ui, &format!("Use {name} for EDSM")).clicked() {
                                acc.edsm_commander = name.to_owned();
                                *UploadService::Edsm.consent(acc) = false;
                                changed = true;
                            }
                        });
                    }
                    g.row("In-game commander name", "Leave blank if it matches your EDSM account name.", |ui| {
                        let field = egui::TextEdit::singleline(&mut acc.edsm_journal_commander).desired_width(200.0).margin(egui::Margin::symmetric(10, 6));
                        if ui.add(field).changed() {
                            *UploadService::Edsm.consent(acc) = false;
                            changed = true;
                        }
                    });
                    if key_row(g, &mut acc.edsm_api_key, &mut st.edsm_key_input, &mut st.edsm_key_error, "EDSM API key") {
                        *UploadService::Edsm.consent(acc) = false;
                        changed = true;
                    }
                    link_row(g, "Get your EDSM API key", "https://www.edsm.net/en/settings/api");
                    changed |= sharing_consent(g, UploadService::Edsm, acc.edsm_enabled, acc, status);
                    upload_state(g, UploadService::Edsm, acc, status);
                });
            });
            widgets::evidence_details(ui, "Inara · commander profile", |ui| {
                group(ui, |g| {
                    changed |= g.switch(&mut acc.inara_enabled, "Prefer to sync my live activity to Inara", "When authorized, sends supported commander and activity events as they occur.");
                    if !acc.inara_enabled && acc.inara_profile_consent {
                        acc.inara_profile_consent = false;
                        changed = true;
                    }
                    if acc.inara_enabled {
                        if g.switch(
                            &mut acc.inara_paused,
                            "Pause sync",
                            "Pauses live synchronization and key checks. Resume and give fresh snapshot consent to share the current profile.",
                        ) {
                            acc.inara_profile_consent = false;
                            changed = true;
                        }
                    }
                    if key_row(g, &mut acc.inara_api_key, &mut st.inara_key_input, &mut st.inara_key_error, "Inara API key") {
                        *UploadService::Inara.consent(acc) = false;
                        acc.inara_profile_consent = false;
                        changed = true;
                    }
                    changed |= sharing_consent(g, UploadService::Inara, acc.inara_enabled, acc, status);
                    let inara_consent = *UploadService::Inara.consent(acc);
                    if inara_consent && !acc.inara_paused && !acc.inara_api_key.is_empty() {
                        changed |= g.switch(
                            &mut acc.inara_profile_consent,
                            "Allow a current-session profile snapshot",
                            "At startup, enablement or resume, Inara can receive credits, ranks, reputation, ship and loadout, materials, cargo and location from the verified current game session. Some entries can predate startup or consent. This sends state and excludes past activity.",
                        );
                    } else {
                        changed |= std::mem::take(&mut acc.inara_profile_consent);
                    }
                    g.content(|ui| footnote(ui, "Turn off sync or remove your key to withdraw authorization. Revoke the key at Inara to stop its reuse. Replacing it requires fresh snapshot consent."));
                    link_row(g, "Get your Inara API key", "https://inara.cz/elite/cmdr-settings-api/");
                    // Proof that it works: who Inara says the key belongs to, with a link to the profile.
                    let s = &status.uplink.inara;
                    if inara_available(acc, status) {
                        g.content(|ui| {
                            ui.horizontal_wrapped(|ui| {
                                match (&s.account, s.checking) {
                                    (Some(a), _) => {
                                        ui.label(RichText::new(format!("{} Connected as CMDR {}", icon::CHECK_CIRCLE, a.name)).color(pal::good()));
                                        if let Some(url) = a.url.as_deref().filter(|url| inara_profile_url(url)) {
                                            ui.hyperlink_to(format!("View your Inara profile {}", icon::ARROW_SQUARE_OUT), url);
                                        }
                                    }
                                    (None, true) => {
                                        ui.spinner();
                                        ui.label(RichText::new("Checking the key with Inara…").color(pal::dim()));
                                    }
                                    (None, false) => {
                                        ui.label(RichText::new("Not confirmed yet").color(pal::dim()));
                                    }
                                }
                                if !s.checking
                                    && widgets::button(ui, "Check again").on_hover_text("Asks Inara who this key belongs to (counts towards its limit of about 2 requests a minute)").clicked()
                                {
                                    st.check_inara = true;
                                }
                            });
                        });
                    }
                    // An upstream approval does not authorize the Praetorium software identity.
                    let refused = s.last_error.as_deref().is_some_and(|e| e.to_ascii_lowercase().contains("no access allowed"));
                    if refused {
                        g.content(|ui| {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(format!(
                                        "{} Inara answered \"no access allowed\": it is not accepting requests from this application identity.",
                                        icon::WARNING
                                    ))
                                    .color(pal::warn()),
                                )
                                .wrap(),
                            );
                        });
                        link_row(g, "Contact Inara", "https://inara.cz/elite/cmdr/1/");
                    }
                    upload_state(g, UploadService::Inara, acc, status);
                });
            });
        });
    });
    changed
}

impl AccountsUi {
    pub fn quarantine(&mut self, ui: &mut Ui, owner: Option<&str>, service: Option<&nexus_uplink::Uplink>) {
        let owner = owner.filter(|_| service.is_some());
        if self.review_owner.as_deref() != owner {
            self.review_owner = owner.map(str::to_owned);
            self.archives = None;
            self.review = None;
            self.review_result = None;
        }
        let Some((owner, service)) = owner.zip(service) else { return };
        ui.collapsing("Quarantined reports", |ui| {
            let mut rows=service.held_reports(owner);
            let epoch=service.review_epoch();
            if self.archives.as_ref().is_some_and(|(who,e,_)|who!=owner||*e!=epoch){self.archives=None;}
            if ui.button("Inspect inactive reporting partitions").clicked(){
                self.review=None;
                self.archives=Some((owner.to_owned(),epoch,service.archived_reports(owner)));
            }
            if let Some((_,_,old))=&self.archives {
                ui.label("Including readable held records from inactive accounts. No consent is restored. Unattributed or inaccessible records stay isolated.");
                rows.extend(old.iter().cloned());
            }
            if self.review.as_ref().is_some_and(|r|!rows.contains(r)){self.review=None;}
            ui.label("Current commander only. Compare the event reference with provider records before closing. No action here sends data.");
            if let Some(msg)=self.review_result {ui.label(msg);}
            if rows.is_empty(){ui.label("No held submissions available for review.");}
            for row in rows {
                ui.separator();
                ui.label(&row.summary);
                if self.review.as_ref()==Some(&row){
                    ui.label("Closing permanently discards this queued payload. The local receipt remains. Delivery stays unverified.");
                    if ui.button("Confirm closure without sending").clicked(){
                        self.archives=None;
                        self.review_result=Some(if service.retire_report(owner,&row){"Closed locally. No data sent."}else{"Closure failed. Check service status and refresh."});
                        self.review=None;
                    }
                    if ui.button("Keep quarantined").clicked(){self.review=None;}
                } else if ui.button("Review closure").clicked(){self.review=Some(row);self.review_result=None;}
            }
        });
    }
}

#[test]
fn viewing_accounts_keeps_blank_identity_and_obeys_service_holds() {
    let mut screen = crate::interaction::Screen::new(900.0, 1600.0);
    let mut acc = Accounts::default();
    let mut st = AccountsUi::default();
    let status = StatusView {
        receipts: Default::default(), eddn_reception: crate::market::EddnReception::Disabled,
        eddn_feed: None, uplink: Default::default(), commander_ready: true,
        live_upload_source: false, journal_version: None,
    };
    screen.settle(|ui| {
        assert!(!show(ui, &mut acc, &mut st, Some("Fixture"), &status, |_| {}));
    });
    assert!(acc.edsm_commander.is_empty());
    assert!(!inara_available(&acc, &status));
    assert!(!st.check_inara);
}

#[test]
fn provider_links_only_open_an_inara_commander_profile() {
    assert!(inara_profile_url("https://inara.cz/elite/cmdr/123/"));
    for invalid in ["https://inara.cz/elite/cmdr/", "https://example.org/elite/cmdr/123",
                    "https://inara.cz/elite/cmdr/123/other", "http://inara.cz/elite/cmdr/123"] {
        assert!(!inara_profile_url(invalid));
    }
}
