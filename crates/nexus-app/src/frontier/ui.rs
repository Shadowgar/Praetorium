use super::{Endpoint, Error, Frontier, Observation, Payload, Stored};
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
    ) {
        let ctx = ui.ctx().clone();
        let header = egui::CollapsingHeader::new("Frontier").default_open(true);
        header.show(ui, |ui| {
            widgets::group(ui, |group| {
                group.content(|ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.strong(if self.session.is_some() {
                            "Connected"
                        } else {
                            self.status()
                        });
                        if self.session.is_some()
                            && let Some(scope) = &self.scope
                        {
                            ui.label(&scope.commander);
                        }
                        if matches!(self.stored, Stored::Refresh(_)) {
                            ui.label(if self.busy() {
                                "Synchronizing"
                            } else {
                                "Automatic sync on"
                            });
                        }
                    });
                    let cache = self.cache.read();
                    if let Some(at) = cache.snapshots.values().filter_map(|reading| reading.last_success).max() {
                        widgets::footnote(ui, &format!("Last sync {}", local_time(at)));
                    }
                    drop(cache);
                    if self.auth_issue.is_some() || self.snapshot_issue.is_some() {
                        ui.collapsing("Sync details", |ui| {
                            if let Some(issue) = self.auth_issue {
                                ui.label(issue.label());
                            }
                            if self.snapshot_issue.is_some() {
                                ui.label("The saved snapshot cache could not be read or written.");
                            }
                        });
                    }
                    if self.api.is_none()
                        || self
                            .scope
                            .as_ref()
                            .is_none_or(|scope| !scope.matches(model))
                    {
                        return;
                    }
                    ui.horizontal_wrapped(|ui| {
                        let has_credential = matches!(self.stored, Stored::Refresh(_));
                        if !has_credential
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
                        if has_credential
                            && ui.add_enabled_ui(!self.busy(), |ui| widgets::button(ui, "Sync now")).inner.clicked()
                        {
                            self.due.clear();
                            self.synchronize(model, &ctx, rt);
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
                self.show_records(group, model);
            });
        });
    }

    fn show_records(&self, group: &mut widgets::Group<'_>, model: &Model) {
        let cache = self.cache.read();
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
                ui.collapsing(endpoint.label(), |ui| {
                    let Some(reading) = cache.snapshots.get(&endpoint) else {
                        widgets::footnote(ui, "Waiting for the first sync.");
                        return;
                    };
                    if let Some(issue) = reading.issue {
                        widgets::footnote(ui, issue.label());
                    }
                    if let Some(obs) = &reading.observation {
                        show_snapshot(ui, obs, endpoint, local, now);
                    } else if let Some(at) = reading.last_success {
                        widgets::footnote(ui, &format!("Last checked {}", local_time(at)));
                    }
                });
            });
        }
    }

}

fn show_snapshot(ui: &mut Ui, obs: &Observation, endpoint: Endpoint, local: &GameState, now: Timestamp) {
    widgets::footnote(ui, &format!("{} / Retrieved {}", obs.assess(endpoint, local, now).label(), local_time(obs.received)));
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
