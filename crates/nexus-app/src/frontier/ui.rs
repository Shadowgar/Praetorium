use super::{Endpoint, Error, Frontier, Observation, Payload, Stored};
use crate::widgets::card;
use egui::Ui;
use nexus_journal::Timestamp;
use nexus_model::{GameState, Model};
use std::time::Instant;

impl Frontier {
    pub(crate) fn show_gameplay_snapshot(
        &self,
        ui: &mut Ui,
        model: &Model,
        page: crate::pages::Page,
    ) {
        use crate::pages::Page;
        let endpoints: &[Endpoint] = match page {
            Page::Fleet => &[Endpoint::Profile],
            Page::Market => &[Endpoint::Market],
            Page::Engineering => &[Endpoint::Shipyard],
            Page::Carrier => &[Endpoint::Carrier],
            _ => return,
        };
        let cache = self.cache.read();
        if cache
            .active_until
            .is_none_or(|until| until <= Instant::now())
        {
            return;
        }
        if cache
            .scope
            .as_ref()
            .is_none_or(|scope| !scope.matches(model))
        {
            return;
        }
        let Some(local) = model.active() else { return };
        for endpoint in endpoints {
            if let Some(reading) = cache.snapshots.get(endpoint)
                && let Some(observation) = &reading.observation
            {
                ui.collapsing(format!("Frontier · {}", endpoint.label()), |ui| {
                    if let Some(issue) = reading.issue {
                        ui.label(issue.label());
                    }
                    show_snapshot(ui, observation, *endpoint, local, Timestamp::now());
                });
            }
        }
    }

    pub(crate) fn show_accounts(
        &mut self,
        ui: &mut Ui,
        model: &Model,
        rt: &tokio::runtime::Handle,
    ) {
        let ctx = ui.ctx().clone();
        card(ui, "Frontier", |ui| {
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
            let connected = cache
                .active_until
                .is_some_and(|until| until > Instant::now());
            let last = cache
                .snapshots
                .values()
                .filter_map(|reading| reading.last_success)
                .max();
            if let Some(at) = last {
                ui.label(format!(
                    "Last sync {}",
                    at.to_local_string("%Y-%m-%d %H:%M")
                ));
            }
            ui.horizontal_wrapped(|ui| {
                for (endpoint, label) in [
                    (Endpoint::Profile, "Commander & fleet"),
                    (Endpoint::Market, "Market"),
                    (Endpoint::Shipyard, "Shipyard & outfitting"),
                    (Endpoint::Carrier, "Fleet carrier"),
                ] {
                    let status = cache.snapshots.get(&endpoint).map_or("Waiting", |reading| {
                        match reading.issue {
                            Some(Error::NoData)
                                if !connected
                                    || reading.last_success.is_some_and(|at| {
                                        Timestamp::now().0.saturating_sub(at.0)
                                            >= endpoint.freshness().as_secs() as i64
                                    }) =>
                            {
                                "Last known empty"
                            }
                            Some(Error::NoData) => "No data",
                            Some(Error::Unavailable | Error::Permissions) => "Unavailable",
                            Some(_) if reading.observation.is_some() => "Last known",
                            Some(_) => "Unavailable",
                            None if !connected => "Last known",
                            None => match (reading.observation.as_ref(), model.active()) {
                                (Some(observation), Some(local)) => {
                                    match observation.assess(endpoint, local, Timestamp::now()) {
                                        super::Evidence::Stale => "Stale",
                                        super::Evidence::Conflict => "Journal differs",
                                        super::Evidence::UnknownAge => "Age unknown",
                                        _ => "Available",
                                    }
                                }
                                _ => "Waiting",
                            },
                        }
                    });
                    ui.label(format!("{label}: {status}"));
                }
            });
            ui.collapsing("Advanced diagnostics", |ui| {
                if let Some(issue) = self.auth_issue {
                    ui.label(issue.label());
                }
                if self.snapshot_issue.is_some() {
                    ui.label("The saved snapshot cache could not be read or written.");
                }
                for endpoint in Endpoint::ALL {
                    if let Some(reading) = cache.snapshots.get(&endpoint) {
                        if let Some(issue) = reading.issue {
                            ui.label(format!("{}: {}", endpoint.label(), issue.label()));
                        }
                        if let Some(super::Observation {
                            payload: Payload::Directory(directory),
                            ..
                        }) = &reading.observation
                        {
                            for (path, label) in [
                                ("/journal", "Historical journals"),
                                ("/communitygoals", "Community goals"),
                                ("/squadron", "Squadron"),
                                ("/visitedstars", "Visited stars"),
                            ] {
                                let status = if directory.advertises(path) {
                                    "Advertised, access unverified"
                                } else {
                                    "Not advertised"
                                };
                                ui.label(format!("{label}: {status}"));
                            }
                        }
                    }
                }
            });
            drop(cache);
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
                    && ui
                        .button(if self.auth_issue.is_some() {
                            "Reconnect"
                        } else {
                            "Connect Frontier"
                        })
                        .clicked()
                {
                    self.connect(&ctx, rt);
                }
                if has_credential
                    && ui
                        .add_enabled(!self.busy(), egui::Button::new("Sync now"))
                        .clicked()
                {
                    self.due.clear();
                    self.synchronize(model, &ctx, rt);
                }
                if self.busy == "Authorization required in your browser"
                    && self.job.is_some()
                    && ui.button("Cancel").clicked()
                {
                    self.cancel();
                }
                if (has_credential || self.auth_issue == Some(Error::Credential))
                    && ui.button("Disconnect").clicked()
                {
                    self.clear(None, &ctx);
                }
            });
        });
    }
}

fn show_snapshot(
    ui: &mut Ui,
    obs: &Observation,
    endpoint: Endpoint,
    local: &GameState,
    now: Timestamp,
) {
    ui.label(obs.assess(endpoint, local, now).label());
    ui.label(format!(
        "Retrieved {}",
        obs.received.to_local_string("%Y-%m-%d %H:%M:%S")
    ));
    if let Some(at) = obs.source_time {
        ui.label(format!(
            "Provider Last-Modified {}",
            at.to_local_string("%Y-%m-%d %H:%M:%S")
        ));
    }
    match &obs.payload {
        Payload::Directory(directory) => {
            for (path, name) in [
                ("/profile", "Profile"),
                ("/market", "Market"),
                ("/shipyard", "Shipyard"),
                ("/fleetcarrier", "Fleet carrier"),
                ("/journal", "Journal"),
                ("/communitygoals", "Community goals"),
                ("/squadron", "Squadron"),
                ("/visitedstars", "Visited stars"),
            ] {
                let state = if directory.advertises(path) {
                    "Advertised"
                } else {
                    "Not advertised"
                };
                ui.label(format!("{name} · {state}"));
            }
        }
        Payload::Profile(profile) => {
            field(ui, "Credit balance", profile.credits());
            field(ui, "Debt", profile.debt());
            field(ui, "Owned ships", profile.fleet_size());
            if let Some(ship) = &profile.ship {
                field(ui, "Ship type", ship.name().map(short_text));
                field(ui, "Fitted modules", ship.module_count());
            }
        }
        Payload::Market(market) => {
            field(ui, "Station", market.name.as_deref().map(short_text));
            if let Some(items) = &market.commodities {
                field(ui, "Commodity listings", Some(items.len()));
                for item in items.iter().filter(|item| item.name.is_some()).take(8) {
                    ui.horizontal_wrapped(|ui| {
                        field(ui, "Commodity", item.name.as_deref().map(short_text));
                        field(ui, "Buy", item.buy_price);
                        field(ui, "Sell", item.sell_price);
                        field(ui, "Stock", item.stock);
                        field(ui, "Demand", item.demand);
                    });
                }
            }
        }
        Payload::Shipyard(yard) => {
            field(ui, "Station", yard.name.as_deref().map(short_text));
            field(ui, "Ships for sale", yard.ship_count());
            field(ui, "Modules for sale", yard.module_count());
        }
        Payload::Carrier(carrier) => {
            field(ui, "Callsign", carrier.callsign().map(short_text));
            field(
                ui,
                "System",
                carrier.current_star_system.as_deref().map(short_text),
            );
            field(ui, "Carrier bank", carrier.balance);
            field(ui, "Tritium reserve", carrier.fuel);
        }
    }
}

fn short_text(value: &str) -> String {
    value.chars().filter(|c| !c.is_control()).take(96).collect()
}

fn field(ui: &mut Ui, label: &str, value: Option<impl std::fmt::Display>) {
    if let Some(value) = value {
        ui.label(format!("{label} · {value}"));
    }
}
