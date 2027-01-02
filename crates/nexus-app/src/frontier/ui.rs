use super::{Endpoint, Error, Frontier, Observation, Payload, Stored};
use crate::theme::pal;
use crate::widgets;
use egui_phosphor::regular as icon;
use egui::Ui;
use nexus_journal::Timestamp;
use nexus_model::{GameState, Model};
use std::time::Instant;

impl Frontier {
    pub(crate) fn show_accounts(
        &mut self,
        ui: &mut Ui,
        model: &Model,
        rt: &tokio::runtime::Handle,
        preview: bool,
    ) {
        let ctx = ui.ctx().clone();
        let fixture = preview.then(|| screenshot_cache(model)).flatten();
        let connected = fixture.is_some() || self.session.as_ref().is_some_and(|session| {
            session.expires.saturating_duration_since(Instant::now()) > super::TOKEN_MARGIN
        });
        let header = egui::CollapsingHeader::new("Frontier").default_open(true);
        header.show(ui, |ui| {
            widgets::group(ui, |group| {
                group.content(|ui| {
                    ui.horizontal_wrapped(|ui| {
                        widgets::badge(ui, if connected { "Connected" } else { self.status() },
                            if connected { pal::good() } else if self.auth_issue.is_some() { pal::warn() } else { pal::dim() });
                        if connected
                            && let Some(scope) = fixture.as_ref().and_then(|cache| cache.scope.as_ref()).or(self.scope.as_ref())
                        {
                            ui.label(&scope.commander);
                        }
                        if fixture.is_some() || matches!(self.stored, Stored::Refresh(_)) {
                            ui.label(if self.busy() {
                                "Synchronizing"
                            } else if self.auth_issue.is_some_and(Self::terminal) {
                                "Sync paused"
                            } else if !self.automatic && fixture.is_none() {
                                "Automatic sync off"
                            } else {
                                "Automatic sync on"
                            });
                        }
                    });
                    if fixture.is_some() {
                        widgets::footnote(ui, "Synthetic connection preview. Frontier requests are disabled.");
                    } else if crate::launch::offline() {
                        widgets::footnote(ui, "Offline check. Saved sign-in is unchanged. Renewal resumes on normal launch.");
                    } else if connected && self.busy() {
                        widgets::footnote(ui, self.status());
                    }
                    let cache = self.cache.read();
                    let displayed = fixture.as_ref().unwrap_or(&cache);
                    if displayed.scope.as_ref().is_some_and(|scope| scope.matches(model)) {
                        let last_record = displayed.snapshots.values().filter_map(|reading| reading.observation.as_ref().map(|record| record.received)).max();
                        let last_check = displayed.snapshots.values().filter_map(|reading| reading.last_success).max();
                        if let Some(at) = last_record {
                            widgets::footnote(ui, &format!("Latest record retrieved {}", local_time(at)));
                        }
                        if let Some(at) = last_check.filter(|at| Some(*at) != last_record) {
                            widgets::footnote(ui, &format!("Last successful check {}", local_time(at)));
                        }
                    }
                    drop(cache);
                    if self.auth_issue.is_some_and(|issue| !Self::terminal(issue))
                        && let Some(until) = self.limits.auth.max(self.limits.provider)
                    {
                        let remaining = until.saturating_duration_since(Instant::now());
                        if !remaining.is_zero() {
                            widgets::footnote(ui, &format!("Renewal deferred · {} s remaining", remaining.as_secs().max(1)));
                            ctx.request_repaint_after(std::time::Duration::from_secs(1));
                        }
                    }
                    if self.auth_issue.is_some() || self.snapshot_issue.is_some() {
                        ui.collapsing("Sync details", |ui| {
                            if let Some(issue) = self.auth_issue {
                                ui.label(format!("Sign-in or renewal · {}", issue.label()));
                            }
                            if self.snapshot_issue.is_some() {
                                ui.label("The saved snapshot cache could not be read or written.");
                            }
                        });
                    }
                    if fixture.is_some() || self.api.is_none()
                        || self
                            .scope
                            .as_ref()
                            .is_none_or(|scope| !scope.matches(model))
                    {
                        return;
                    }
                    ui.horizontal_wrapped(|ui| {
                        let has_credential = matches!(self.stored, Stored::Refresh(_));
                        let paused = self.auth_issue.is_some_and(Self::terminal);
                        if (!has_credential || paused)
                            && !self.busy()
                            && widgets::button(ui, if self.auth_issue.is_some() {
                                    "Reconnect"
                                } else {
                                    "Connect Frontier"
                                })
                                .clicked()
                        {
                            self.connect(&ctx, rt);
                        }
                        if has_credential && !paused {
                            let sync = ui.add_enabled_ui(!self.busy(), |ui| widgets::button(ui, "Sync now")).inner;
                            if sync.on_disabled_hover_text("Wait for the current Frontier operation to finish.").clicked() {
                                self.due.clear();
                                self.synchronize(model, &ctx, rt);
                            }
                        }
                        if self.busy == "Authorization required in your browser"
                            && self.job.is_some()
                            && widgets::button(ui, "Cancel").clicked()
                        {
                            self.cancel();
                        }
                        if (has_credential || self.auth_issue == Some(Error::Credential))
                            && widgets::button(ui, "Disconnect").clicked()
                        {
                            self.clear(None, &ctx);
                        }
                    });
                });
                let cache = self.cache.read();
                show_records(group, model, fixture.as_ref().unwrap_or(&cache));
            });
        });
    }

}

fn show_records(group: &mut widgets::Group<'_>, model: &Model, cache: &super::Cache) {
        if cache.scope.as_ref().is_none_or(|scope| !scope.matches(model)) {
            group.content(|ui| widgets::footnote(ui, "Connect a verified commander to see Frontier snapshots."));
            return;
        }
        let Some(local) = model.active() else { return };
        let connected = cache.active_until.is_some_and(|until| until > Instant::now());
        group.content(|ui| {
            widgets::footnote(ui, "Frontier snapshots supplement the local journal.");
            if !connected {
                widgets::footnote(ui, "Showing last known records. Frontier is not currently connected.");
            }
        });
        let now = Timestamp::now();
        for endpoint in Endpoint::ALL {
            group.content(|ui| {
                let reading = cache.snapshots.get(&endpoint);
                let state = record_status(reading, endpoint, local, now);
                egui::CollapsingHeader::new(format!("{} · {state}", endpoint.label())).id_salt(endpoint).show(ui, |ui| {
                    let Some(reading) = reading else {
                        widgets::footnote(ui, "Waiting for the first sync.");
                        return;
                    };
                    if let Some(issue) = reading.issue {
                        widgets::footnote(ui, issue.label());
                    }
                    if let Some(obs) = &reading.observation {
                        if reading.issue.is_some() || !connected {
                            let age = now.secs_since(obs.received).max(0);
                            widgets::footnote(ui, &format!("Retained record · retrieved {} h {} min ago · unverified", age / 3600, age / 60 % 60));
                        }
                        show_snapshot(ui, obs, endpoint, local, now);
                    } else if let Some(at) = reading.last_success {
                        widgets::footnote(ui, &format!("Last checked {}", local_time(at)));
                    }
                });
            });
        }
}

fn record_status(reading: Option<&super::Reading>, endpoint: Endpoint, local: &GameState, now: Timestamp) -> &'static str {
    let Some(reading) = reading else { return "Waiting for first sync" };
    match reading.issue {
        Some(Error::GatewayTimeout) => "Gateway timeout · HTTP 504",
        Some(Error::Malformed) if endpoint == Endpoint::Shipyard => "Cannot decode shipyard and outfitting response",
        Some(Error::Malformed) if endpoint == Endpoint::Carrier => "Unexpected carrier response",
        Some(Error::Unavailable) => "Unavailable",
        Some(Error::Unsupported) => "Unsupported",
        Some(Error::Permissions) => "Permission denied",
        Some(Error::RefreshRequired) => "Authorization required",
        Some(Error::NoData) => "No data",
        Some(Error::Incomplete) => "Incomplete",
        Some(_) if reading.observation.is_some() => "Last check failed · saved record",
        Some(_) => "Error",
        None => reading.observation.as_ref().map_or("No record", |obs| match obs.assess(endpoint, local, now) {
            super::data::Evidence::Stale => "Stale",
            super::data::Evidence::UnknownAge => "Unknown observation time",
            super::data::Evidence::Conflict if endpoint == Endpoint::Profile => "Journal conflict · credit balance",
            super::data::Evidence::Conflict => "Journal conflict",
            _ => "Available",
        }),
    }
}

#[test]
fn design_02a_r5_endpoint_labels_distinguish_waiting_unavailable_and_partial() {
    let local = GameState::default();
    let status = |issue| {
        let reading = super::Reading { issue, ..Default::default() };
        record_status(Some(&reading), Endpoint::Profile, &local, Timestamp(1000))
    };
    assert_eq!(record_status(None, Endpoint::Profile, &local, Timestamp(1000)), "Waiting for first sync");
    assert_eq!(status(Some(Error::Unavailable)), "Unavailable");
    assert_eq!(status(Some(Error::Incomplete)), "Incomplete");
    assert_eq!(status(Some(Error::Unsupported)), "Unsupported");
    assert_eq!(status(Some(Error::Permissions)), "Permission denied");
    assert_eq!(status(Some(Error::RefreshRequired)), "Authorization required");
    assert_eq!(status(Some(Error::Network)), "Error");
    assert_eq!(status(Some(Error::NoData)), "No data");
}

fn screenshot_cache(model: &Model) -> Option<super::Cache> {
    use super::{Cache, Reading, Scope};
    if !cfg!(debug_assertions) || !crate::launch::isolated() { return None }
    let scope = Scope::capture(model, std::path::Path::new("synthetic accounts screenshot"))?;
    let local = model.active()?;
    let now = Timestamp::now();
    let profile = serde_json::json!({"commander":{"name":scope.commander,"credits":local.cmdr.credits,"debt":0},
        "ship":{"id":7,"name":"Krait Phantom"},"ships":[{"id":7,"name":"Krait Phantom"}]});
    let directory = serde_json::json!({"links":[{"href":"/profile","type":"GET"},{"href":"/journal","type":"GET"}]});
    let mut cache = Cache { scope: Some(scope.clone()), active_until: Some(Instant::now() + std::time::Duration::from_secs(60)), ..Default::default() };
    for (endpoint, data, at) in [(Endpoint::Profile, profile, Timestamp(now.0 - 120)), (Endpoint::Directory, directory, Timestamp(now.0 - 3700))] {
        let payload = Payload::parse(endpoint, data.to_string().as_bytes(), &scope).ok()?;
        cache.snapshots.entry(endpoint).or_default().set(Ok(Observation { payload, source_time: Some(at), received: at }));
    }
    cache.snapshots.insert(Endpoint::Market, Reading { issue: Some(Error::Unavailable), ..Default::default() });
    cache.snapshots.insert(Endpoint::Shipyard, Reading { issue: Some(Error::Incomplete), ..Default::default() });
    Some(cache)
}

fn show_snapshot(ui: &mut Ui, obs: &Observation, endpoint: Endpoint, local: &GameState, now: Timestamp) {
    let assessment = obs.assess(endpoint, local, now);
    widgets::footnote(ui, &format!("{} / Retrieved {}", assessment.label(), local_time(obs.received)));
    if obs.source_time.is_none() {
        widgets::footnote(ui, "Provider observation time unknown. Retrieval time only.");
    }
    if let Some(at) = obs.source_time {
        widgets::footnote(ui, &format!("Provider updated {}", local_time(at)));
    }
    match &obs.payload {
        Payload::Directory(directory) => {
            ui.collapsing("Advertised endpoints", |ui| {
                egui::Grid::new("frontier-directory").show(ui, |ui| {
                    for (path, name) in [
                        ("/profile", "Profile"), ("/market", "Market"), ("/shipyard", "Shipyard and outfitting"),
                        ("/fleetcarrier", "Fleet carrier"), ("/journal", "Historical journals"),
                        ("/communitygoals", "Community goals"), ("/squadron", "Squadron"), ("/visitedstars", "Visited stars"),
                    ] {
                        widgets::kv(ui, name, if directory.advertises(path) { "Advertised" } else { "Not advertised" });
                    }
                });
            });
        }
        Payload::Profile(profile) => {
            if let Some((at, balance)) = local.history.credit_samples.last() {
                widgets::footnote(ui, &format!(
                    "Balance comparison only · Local observation {} at {}. Fleet and modules are supplemental.",
                    crate::widgets::credits(*balance), local_time(local.history.credit_observed_at.max(*at))));
            }
            egui::Grid::new("frontier-commander").show(ui, |ui| {
                widgets::kv(ui, "Commander", profile.commander_name());
                widgets::kv(ui, "Credit balance", credits(profile.credits()));
                widgets::kv(ui, "Debt", credits(profile.debt()));
                widgets::kv(ui, "Owned ships", count(profile.fleet_size()));
                widgets::kv(ui, "Current ship", profile.ship.as_ref().and_then(|ship| ship.name()).unwrap_or("Unavailable"));
            });
            if let Some(ship) = &profile.ship {
                ui.collapsing("Current ship loadout", |ui| show_loadout(ui, ship));
            }
            if let Some(ships) = profile.owned_ships() {
                ui.collapsing("Owned ships", |ui| {
                    for (row, ship) in ships.enumerate() {
                        ui.push_id(row, |ui| {
                            let title = ship.name().unwrap_or("Unknown ship");
                            let title = ship.id.map_or_else(|| title.to_owned(), |id| format!("{title} #{id}"));
                            ui.collapsing(title, |ui| show_loadout(ui, ship));
                        });
                    }
                });
            }
        }
        Payload::Market(market) => {
            copyable_name(ui, "Station", market.name.as_deref());
            if let Some(items) = &market.commodities {
                ui.collapsing(format!("Commodities ({})", items.len()), |ui| {
                    widgets::table(ui, "frontier-commodities", |table| {
                        use egui::{Align, Layout};
                        use egui_extras::Column;
                        table.vscroll(false)
                            .column(widgets::flex_column(80.0))
                            .columns(Column::auto(), 4)
                            .header(24.0, |mut header| {
                                for heading in ["Commodity", "Buy", "Sell", "Stock", "Demand"] {
                                    header.col(|ui| widgets::th(ui, heading));
                                }
                            }).body(|body| body.rows(24.0, items.len(), |mut row| {
                                let item = &items[row.index()];
                                row.col(|ui| { ui.label(item.name.as_deref().unwrap_or("Unknown")); });
                                for value in [credits(item.buy_price), credits(item.sell_price), count(item.stock), count(item.demand)] {
                                    row.col(|ui| { ui.with_layout(Layout::right_to_left(Align::Center), |ui| ui.label(value)); });
                                }
                            }));
                    });
                });
            } else {
                widgets::footnote(ui, "Commodity list unavailable.");
            }
        }
        Payload::Shipyard(yard) => {
            copyable_name(ui, "Station", yard.name.as_deref());
            if yard.ships_invalid { widgets::footnote(ui, "Ship inventory could not be decoded."); }
            if yard.modules_invalid { widgets::footnote(ui, "Outfitting inventory could not be decoded."); }
            listings(ui, "Ships for sale", yard.ship_count(), yard.ships_for_sale());
            listings(ui, "Modules for sale", yard.module_count(), yard.modules_for_sale());
        }
        Payload::Carrier(carrier) => {
            copyable_name(ui, "Callsign", carrier.callsign());
            copyable_name(ui, "System", carrier.current_star_system.as_deref());
            egui::Grid::new("frontier-carrier").show(ui, |ui| {
                widgets::kv(ui, "Carrier bank", credits(carrier.balance));
                widgets::kv(ui, "Tritium reserve", carrier.fuel.map_or_else(|| "Unavailable".into(), |fuel| format!("{} t", count(Some(fuel)))));
            });
        }
    }
}

fn show_loadout(ui: &mut Ui, ship: &super::data::Ship) {
    match ship.module_count() {
        Some(count) if count > 0 => {
            egui::Grid::new("frontier-loadout").show(ui, |ui| {
                for (slot, module) in ship.fitted_modules() {
                    widgets::kv(ui, slot, module);
                }
            });
        }
        Some(_) => widgets::footnote(ui, "No fitted modules listed."),
        None => widgets::footnote(ui, "Loadout unavailable."),
    }
}

fn listings<'a>(ui: &mut Ui, label: &str, size: Option<usize>, names: impl Iterator<Item = &'a str>) {
    match size {
        Some(size) if size > 0 => {
            ui.collapsing(format!("{label} ({size})"), |ui| {
                for name in names {
                    ui.label(name);
                }
            });
        }
        Some(_) => widgets::footnote(ui, &format!("{label}: none listed.")),
        None => widgets::footnote(ui, &format!("{label}: unavailable.")),
    }
}

fn copyable_name(ui: &mut Ui, label: &str, name: Option<&str>) {
    ui.horizontal_wrapped(|ui| {
        ui.label(egui::RichText::new(label).color(crate::theme::pal::dim()));
        let Some(name) = name else { ui.label("Unavailable"); return };
        ui.label(name);
        if ui.add_enabled_ui(!crate::launch::isolated(), |ui| widgets::icon_button(ui, icon::COPY, &format!("Copy {label}"))).inner.clicked() {
            ui.ctx().copy_text(name.to_owned());
        }
    });
}

fn local_time(at: Timestamp) -> String {
    at.to_local_string("%d %b %Y, %H:%M:%S")
}

fn credits(value: Option<u64>) -> String {
    value.and_then(|value| i64::try_from(value).ok())
        .map_or_else(|| "Unavailable".into(), widgets::credits)
}

fn count(value: Option<impl TryInto<i64>>) -> String {
    value.and_then(|value| value.try_into().ok())
        .map_or_else(|| "Unavailable".into(), |value| widgets::grouped(value as f64, 0))
}
