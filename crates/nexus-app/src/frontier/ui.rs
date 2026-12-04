use super::{Endpoint, Error, Frontier, Observation, Payload, Stored};
use crate::widgets::{group, section};
use egui::Ui;
use nexus_journal::Timestamp;
use nexus_model::{GameState, Model};
use std::time::{Duration, Instant};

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
            Page::Market => &[Endpoint::Market, Endpoint::Shipyard],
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

    pub(crate) fn show_status(&self, ui: &mut Ui) {
        section(ui, "Frontier Companion API");
        group(ui, |g| {
            g.row("Connection", self.status(), |_| {});
            let cache = self.cache.read();
            if let Some(at) = cache
                .snapshots
                .values()
                .filter_map(|reading| reading.last_success)
                .max()
            {
                g.row(
                    "Last successful retrieval",
                    &at.to_local_string("%Y-%m-%d %H:%M:%S"),
                    |_| {},
                );
            }
        });
    }

    pub(crate) fn show_settings(
        &mut self,
        ui: &mut Ui,
        model: &Model,
        rt: &tokio::runtime::Handle,
    ) {
        self.show_status(ui);
        if !self.enabled || self.api.is_none() {
            return;
        }
        if self
            .scope
            .as_ref()
            .is_none_or(|scope| !scope.matches(model))
        {
            return;
        }
        let ctx = ui.ctx().clone();
        let busy = self.busy();
        let now = Instant::now();
        let can_auth = !busy && self.limits.allows_auth(now);
        if !can_auth
            && !busy
            && let Some(until) = self.limits.auth.max(self.limits.provider)
        {
            ctx.request_repaint_after(until.saturating_duration_since(now));
        }
        let stored = matches!(self.stored, Stored::Refresh(_));
        let has_record =
            stored || self.session.is_some() || self.auth_issue == Some(Error::Credential);
        ui.label("Sign in on Frontier’s website to read snapshots for this journal commander.");
        ui.horizontal_wrapped(|ui| {
            let connect = if has_record {
                "Reconnect Frontier"
            } else {
                "Connect Frontier"
            };
            if ui
                .add_enabled(can_auth, egui::Button::new(connect))
                .clicked()
            {
                self.connect(&ctx, rt);
            }
            let can_refresh = can_auth
                && (stored || self.session.is_some())
                && !matches!(
                    self.auth_issue,
                    Some(Error::AuthorizationExpired | Error::Identity | Error::Permissions)
                );
            if ui
                .add_enabled(
                    can_refresh,
                    egui::Button::new(if self.pending.is_some() {
                        "Retry verification"
                    } else {
                        "Refresh authorization"
                    }),
                )
                .clicked()
            {
                self.refresh(None, &ctx, rt);
            }
            if self.job.is_some() && ui.button("Cancel").clicked() {
                self.cancel();
            }
            if ui
                .add_enabled(
                    has_record || self.job.is_some(),
                    egui::Button::new("Disconnect"),
                )
                .clicked()
            {
                self.clear(None, &ctx);
            }
        });
        let Some(local) = model.active() else { return };
        let Some(scope) = self.scope.as_ref() else {
            return;
        };
        let galaxy = scope.galaxy;
        let mut fetch = None;
        let at = Timestamp::now();
        let cache = self.cache.read();
        let may_fetch = self.session.is_some()
            || (stored
                && !matches!(
                    self.auth_issue,
                    Some(Error::AuthorizationExpired | Error::Identity | Error::Permissions)
                ));
        for endpoint in Endpoint::ALL {
            ui.push_id(endpoint.path(), |ui| {
                let remaining = self.limits.remaining(galaxy, endpoint, now);
                let reading = cache.snapshots.get(&endpoint);
                ui.collapsing(endpoint.label(), |ui| {
                    let enabled = may_fetch && !busy && remaining.is_zero();
                    if ui
                        .add_enabled(enabled, egui::Button::new("Retrieve"))
                        .clicked()
                    {
                        fetch = Some(endpoint);
                    }
                    if !remaining.is_zero() {
                        ui.label(format!(
                            "Next request in {} seconds",
                            remaining.as_secs().saturating_add(1)
                        ));
                        ctx.request_repaint_after(remaining.min(Duration::from_secs(1)));
                    }
                    if let Some(reading) = reading {
                        if let Some(issue) = reading.issue {
                            ui.label(issue.label());
                        }
                        if let Some(obs) = &reading.observation {
                            show_snapshot(ui, obs, endpoint, local, at);
                        }
                    }
                });
            });
        }
        drop(cache);
        if let Some(endpoint) = fetch {
            self.fetch(endpoint, &ctx, rt);
        }
        ui.label("Historical journals and community goals require Frontier capability verification for this registration.");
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
