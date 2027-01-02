//! Read-only projection of the accepted trade leg. No access or settlement inference.
use crate::objectives::mission::{MissionLeg, MissionView, commerce::Trade};
use nexus_galaxy::{CarrierAccess, GalaxyDb, Services, StationMarket};
use nexus_journal::Timestamp;
use nexus_model::{GameState, location::StationInfo};
use std::time::{Duration, Instant};

/// Current journal origin for travel and nearby searches. Docking alone cannot confirm coordinates.
pub(crate) fn departure(gs: &GameState) -> Option<&str> {
    let loc = &gs.location;
    if loc.hyperspace || loc.system.trim().is_empty() { return None; }
    let arrival = gs.journal_arrival_in_session && loc.last_arrival >= gs.session.start;
    let dock = loc.station.as_ref().and_then(|s| crate::station::station_time(gs, s))
        .is_some_and(|at| at >= gs.session.start && gs.journal_docked());
    (arrival || dock).then_some(loc.system.as_str())
}

pub(crate) fn departure_pos(gs: &GameState) -> Option<[f64; 3]> {
    departure(gs)?;
    gs.location.star_pos.filter(|p| gs.journal_arrival_in_session
        && gs.location.last_arrival >= gs.session.start && p.iter().all(|v| v.is_finite()))
}

pub(crate) fn station_time(g: &GameState, s: &StationInfo) -> Option<Timestamp> {
    let l = &g.location;
    if !l.docked
        || (g.journal_login_in_session && !g.journal_docked())
        || l.hyperspace
        || l.system_address == 0
        || s.display_name().trim().is_empty()
        || s.system_address != l.system_address
        || !s.system.eq_ignore_ascii_case(&l.system)
    {
        return None;
    }
    // Status can switch the docked flag before the journal identifies the next station.
    if g.feed
        .iter()
        .rev()
        .take_while(|e| e.ts >= l.last_arrival)
        .find(|e| {
            matches!(
                e.event.as_str(),
                "Docked" | "Undocked" | "Location" | "CarrierJump"
            )
        })
        .is_some_and(|e| e.event == "Undocked")
    {
        return None;
    }
    if let Some(d) = g.history.docks.last().filter(|d| d.ts > l.last_arrival) {
        if d.market_id != s.market_id
            || !d.system.eq_ignore_ascii_case(&s.system)
            || !d.station.eq_ignore_ascii_case(&s.name)
        {
            return None;
        }
        return Some(d.ts);
    }
    Some(l.last_arrival)
}
pub(crate) fn local_market(g: &GameState) -> Option<&nexus_journal::companion::MarketFile> {
    g.market.as_deref().filter(|m| {
        matches_visit(g, m.market_id, &m.star_system, &m.station_name, m.timestamp)
    })
}

/// Market, outfitting and shipyard files must describe the same confirmed visit.
pub(crate) fn matches_visit(g: &GameState, market: u64, system: &str, name: &str, at: Timestamp) -> bool {
    let Some(station) = g.location.station.as_ref() else { return false };
    market != 0 && station.market_id == market
        && !at.is_zero() && at <= Timestamp::now()
        && station_time(g, station).is_some_and(|arrival| at >= arrival)
        && system.eq_ignore_ascii_case(&station.system)
        && (name.is_empty() || [&station.name, &station.journal_name]
            .iter().any(|candidate| candidate.eq_ignore_ascii_case(name)))
}

pub(crate) fn offer<'a>(
    file: &'a nexus_journal::companion::MarketFile,
    symbol: &str,
) -> Option<&'a nexus_journal::companion::MarketItem> {
    let symbol = nexus_galaxy::normalize_symbol(symbol);
    let mut rows = file.items.iter().filter(|row| row.symbol() == symbol);
    rows.next()
        .filter(|_| !symbol.is_empty() && rows.next().is_none())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Stop {
    pub route: Trade,
    pub pickup: bool,
    pub remaining: u64,
}

#[derive(Clone)]
pub(crate) struct Brief {
    pub market: u64,
    inspectable: bool,
    pub target: String,
    pub pad: String,
    pub access: String,
    pub warning: bool,
    pub details: Vec<String>,
    receipts: Vec<String>,
}

#[derive(Default)]
pub(crate) struct Lookup {
    key: Option<(u64, u64, MissionLeg)>,
    job: Option<crate::jobs::Job<Option<StationMarket>>>,
    checked: Option<Instant>,
    record: Option<StationMarket>,
}

impl Lookup {
    pub fn read(
        &mut self,
        ctx: &egui::Context,
        db: Option<&GalaxyDb>,
        scope: (u64, u64),
        game: &GameState,
        mission: Option<&MissionView>,
        live: bool,
    ) -> Option<Brief> {
        let Some((view, leg, stop)) = mission.and_then(|view| {
            let leg = view.leg.as_ref()?;
            Some((view, leg, leg.stop.as_ref()?))
        }) else {
            *self = Self::default();
            return None;
        };
        let key = (scope.0, scope.1, leg.clone());
        if self.key.as_ref() != Some(&key) {
            *self = Self {
                key: Some(key),
                ..Default::default()
            };
        }
        if let Some(result) = self.job.as_mut().and_then(crate::jobs::Job::poll_outcome) {
            self.job = None;
            self.checked = Some(Instant::now());
            self.record = result.ok().flatten();
        }
        let target = if stop.pickup {
            &stop.route.pickup
        } else {
            &stop.route.delivery
        };
        if self.job.is_none()
            && self
                .checked
                .is_none_or(|at| at.elapsed() >= Duration::from_secs(30))
            && let Some(db) = db.cloned()
        {
            let id = target.id;
            self.job = Some(crate::jobs::Job::spawn(ctx, move || {
                db.station_market(id).ok().flatten()
            }));
        }
        let mut brief = stop.assess(game, self.record.as_ref(), live, Timestamp::now());
        if let Some((sample, credits)) = game.history.credit_samples.last() {
            brief.receipts.push(format!(
                "Last game-confirmed balance · {} · {}",
                crate::widgets::credits(*credits),
                date(game.history.credit_observed_at.max(*sample))
            ));
            if let Some(at) = game.history.credit_adjusted_at {
                brief.receipts.push(format!(
                    "Tracked estimate · {} · {}",
                    crate::widgets::credits(game.cmdr.credits),
                    date(at)
                ));
            }
        } else {
            brief
                .receipts
                .push("Game-confirmed balance unavailable".into());
        }
        brief.receipts.extend(view.rewards.iter().cloned());
        if let Some(expenses) = &view.settlement.recorded_expenses {
            brief
                .receipts
                .push(format!("Recorded expenses · {expenses}"));
        }
        Some(brief)
    }
}

fn date(at: Timestamp) -> String {
    if at.is_zero() {
        "time unknown".into()
    } else {
        at.to_local_string("%d %b %Y %H:%M")
    }
}

fn pad_label(need: Option<char>, have: Option<char>) -> (String, bool) {
    match crate::ai_tools::engineering::pad_fits(need, have) {
        Some(true) => (format!("{} fits {}", need.unwrap(), have.unwrap()), false),
        Some(false) => (
            format!("{} needs larger than {}", need.unwrap(), have.unwrap()),
            true,
        ),
        None => ("Fit unverified".into(), false),
    }
}

pub(crate) fn journal_pad(g: &GameState, station: &StationInfo) -> String {
    let need = g
        .fleet
        .current()
        .and_then(|ship| nexus_data::ships::known_pad_size(&ship.ship_type));
    let have = station.pads.as_ref().and_then(|p| {
        if p.large > 0 {
            Some('L')
        } else if p.medium > 0 {
            Some('M')
        } else if p.small > 0 {
            Some('S')
        } else {
            None
        }
    });
    // Zero counts may be omitted fields. They cannot rule out a larger pad.
    if crate::ai_tools::engineering::pad_fits(need, have) == Some(true) {
        pad_label(need, have).0
    } else {
        "Fit unverified".into()
    }
}

impl Stop {
    fn assess(
        &self,
        g: &GameState,
        record: Option<&StationMarket>,
        live: bool,
        now: Timestamp,
    ) -> Brief {
        let route = &self.route;
        let target = if self.pickup {
            &route.pickup
        } else {
            &route.delivery
        };
        let l = &g.location;
        let here = !l.hyperspace
            && l.system_address == target.address
            && l.system.eq_ignore_ascii_case(&target.system);
        let dock = l.station.as_ref().filter(|s| {
            here && station_time(g, s).is_some()
                && s.market_id == target.id
                && [s.name.as_str(), s.journal_name.as_str(), s.display_name()]
                    .iter()
                    .any(|name| name.eq_ignore_ascii_case(&target.station))
        });
        let grant = l.docking.as_ref().filter(|d| {
            here && !l.docked
                && d.market_id == target.id
                && (d.station.is_empty() || d.station.eq_ignore_ascii_case(&target.station))
                && d.at >= l.last_arrival
                && !d.at.is_zero()
                && d.at <= now
        });
        let matched = record.filter(|m| {
            let s = &m.station;
            s.market_id == target.id
                && s.system_id64 == Some(target.address)
                && s.name.eq_ignore_ascii_case(&target.station)
                && s.system.eq_ignore_ascii_case(&target.system)
        });
        let station = matched.map(|m| &m.station);
        let need = g
            .fleet
            .current()
            .and_then(|s| nexus_data::ships::known_pad_size(&s.ship_type));
        let (mut pad, mut incompatible) = pad_label(need, station.and_then(|s| s.max_pad));
        if let Some(s) = dock
            && journal_pad(g, s) != "Fit unverified"
        {
            pad = journal_pad(g, s);
            incompatible = false;
        }
        let mut details = Vec::new();
        let mut restricted = false;
        if let Some(current) = l.station.as_ref().filter(|s| station_time(g, s).is_some()) {
            let scope = if live {
                "Current dock"
            } else {
                "Recorded dock"
            };
            details.push(format!(
                "{scope} · {} · {} · {}",
                current.display_name(),
                current.system,
                date(station_time(g, current).unwrap())
            ));
        }
        if let Some(s) = station {
            let updated = Timestamp(s.updated_unix);
            let age = now.0.saturating_sub(updated.0);
            let old = updated.is_zero()
                || !(0..if s.is_carrier { 3600 } else { 72 * 3600 }).contains(&age);
            let freshness = if old { "stale or undated" } else { "reported" };
            details.push(format!(
                "Local catalogue · {} · {freshness} · {}",
                s.station_type.as_deref().unwrap_or("type unknown"),
                date(updated)
            ));
            let listed = |flag| {
                if s.services.contains(flag) {
                    "listed"
                } else {
                    "unknown"
                }
            };
            details.push(format!(
                "Market {} · Shipyard {} · Outfitting {}",
                listed(Services::MARKET),
                listed(Services::SHIPYARD),
                listed(Services::OUTFITTING)
            ));
            if s.is_carrier {
                let access = CarrierAccess::classify(s.carrier_docking_access.as_deref());
                restricted = access.status() == "restricted";
                details.push(format!(
                    "Carrier docking · {} · verify current policy",
                    access.status()
                ));
            }
        } else {
            details.push(
                if record.is_some() {
                    "Catalogue identity mismatch · check for relocation"
                } else {
                    "Station catalogue unverified"
                }
                .into(),
            );
        }
        let prohibited = matched.is_some_and(|m| {
            m.prohibited.iter().any(|name| {
                name.eq_ignore_ascii_case(&route.commodity)
                    || name.eq_ignore_ascii_case(&route.symbol)
            })
        });
        if prohibited {
            details.push(
                "Commodity listed as prohibited · review a different market before delivery".into(),
            );
        }
        let ship_changed = g.fleet.current_ship_id != Some(route.ship_id);
        let access = if ship_changed {
            "Check approved ship"
        } else if dock.is_some() {
            if live {
                "Docked at stop"
            } else {
                "Recorded dock"
            }
        } else if grant.is_some() && live {
            "Docking grant recorded"
        } else if incompatible {
            "Pad mismatch"
        } else if restricted {
            "Restricted docking"
        } else if here && l.docked {
            "Check station"
        } else if here {
            "In system · verify dock"
        } else {
            "Docking unverified"
        };
        if let Some(d) = grant {
            details.push(format!(
                "Journal grant · pad {} · {}",
                d.pad.map_or("?".into(), |n| n.to_string()),
                date(d.at)
            ));
        }
        let mismatch = record.is_some() && matched.is_none();
        let mut warning = mismatch
            || prohibited
            || ship_changed
            || incompatible
            || restricted
            || (here && l.docked && dock.is_none());
        if here
            && !l.docked
            && grant.is_none()
            && let Some(e) = g
                .feed
                .iter()
                .rev()
                .take_while(|e| e.ts >= l.last_arrival)
                .find(|e| {
                    matches!(
                        e.event.as_str(),
                        "DockingGranted" | "DockingDenied" | "Docked" | "Undocked"
                    )
                })
            && e.event == "DockingDenied"
        {
            details.push(format!("Last local denial · {} · {}", e.text, date(e.ts)));
        }
        let side = if self.pickup { "stock" } else { "demand" };
        details.push(format!(
            "Commodity market required · {} t {} remaining · verify {side} and price",
            self.remaining, route.commodity
        ));
        let local = dock.and_then(|_| local_market(g));
        let quote = if let Some(file) = local {
            offer(file, &route.symbol).map(|i| {
                let (price, qty) = if self.pickup {
                    (i.buy_price, i.stock)
                } else {
                    (i.sell_price, i.demand)
                };
                ("Market.json", file.timestamp, price, qty)
            })
        } else {
            matched.and_then(|m| {
                let row = m
                    .items
                    .iter()
                    .find(|i| i.symbol.eq_ignore_ascii_case(&route.symbol))?;
                let (price, qty) = if self.pickup {
                    (row.buy, row.stock)
                } else {
                    (row.sell, row.demand)
                };
                Some(("Catalogue", Timestamp(row.updated_unix), price, Some(qty)))
            })
        };
        if let Some((source, at, price, qty)) = quote {
            let qty = qty.and_then(|n| u64::try_from(n).ok());
            let stale = at.is_zero()
                || !(0..if route.carrier { 3600 } else { 48 * 3600 })
                    .contains(&now.0.saturating_sub(at.0));
            let short = qty.is_some_and(|q| q < self.remaining);
            let valid_price = price > 0;
            let price = if valid_price {
                format!("{price} Cr/t")
            } else {
                "price unverified".into()
            };
            let limit = qty.map_or("unknown".into(), |q| format!("{q} t"));
            details.push(format!(
                "{source} · {} · {price} · {side} {limit}{}{}",
                date(at),
                if stale { " · stale or undated" } else { "" },
                if short { " · below plan" } else { "" }
            ));
            if !valid_price && qty == Some(0) {
                details.push(format!(
                    "No {} offer in this observation",
                    if self.pickup { "purchase" } else { "sale" }
                ));
            }
            warning |= stale || short || !valid_price || qty.is_none();
        } else {
            details.push(format!("Current {side} and price unverified"));
        }
        let cr = nexus_data::names::group_unsigned;
        if let Some(margin) = route.quoted_gross.checked_sub(route.quoted_cost) {
            details.push(format!(
                "Projected commodity margin · {} Cr before expenses",
                cr(margin)
            ));
        }
        details.push(format!(
            "Original projection · {} t · cost {} Cr · proceeds {} Cr · oldest quote {}{}",
            route.tonnes,
            cr(route.quoted_cost),
            cr(route.quoted_gross),
            date(route.oldest_quote_at),
            if route.current_quote(now) {
                ""
            } else {
                " · refresh needed"
            }
        ));
        details.push("Access and fill require confirmation. Only journal transactions count toward completion.".into());
        let access = if prohibited {
            "Prohibited commodity"
        } else if mismatch {
            "Check station identity"
        } else if warning
            && !ship_changed
            && !incompatible
            && !restricted
            && (!l.docked || dock.is_some())
        {
            details.push(format!("Docking · {access}"));
            "Check quote or quantity"
        } else {
            access
        };
        Brief {
            market: target.id,
            inspectable: matched.is_some(),
            target: format!("{} · {}", target.station, target.system),
            pad,
            access: access.into(),
            warning,
            details,
            receipts: Vec::new(),
        }
    }
}

impl Brief {
    pub fn show(&self, ui: &mut egui::Ui, can_open: bool) -> bool {
        let mut open = false;
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(
                    can_open && self.inspectable,
                    egui::Button::new("Inspect mission market"),
                )
                .clicked()
            {
                open = true;
            }
            let text = format!("{} · {} · {}", self.target, self.pad, self.access);
            if self.warning {
                ui.colored_label(ui.visuals().warn_fg_color, text);
            } else {
                ui.label(text);
            }
        });
        egui::CollapsingHeader::new("Station access & trade evidence")
            .id_salt(("accepted-market", self.market))
            .show(ui, |ui| {
                let tab = ui.make_persistent_id(("receipt-tab", self.market));
                let mut receipts = ui.data(|d| d.get_temp::<bool>(tab)).unwrap_or_default();
                ui.horizontal_wrapped(|ui| {
                    ui.selectable_value(&mut receipts, false, "Station & quote");
                    ui.selectable_value(&mut receipts, true, "Receipts & balance");
                });
                ui.data_mut(|d| d.insert_temp(tab, receipts));
                egui::ScrollArea::vertical()
                    .max_height(140.)
                    .id_salt(("trade-evidence", receipts))
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
                    .show(ui, |ui| {
                        for line in if receipts {
                            &self.receipts
                        } else {
                            &self.details
                        } {
                            ui.label(line);
                        }
                    });
            });
        open
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::objectives::mission::commerce::{Market, Method};
    use crate::testutil::{TempDb, good, station};
    use serde_json::json;

    fn fixture() -> (GameState, Stop) {
        let mut g = GameState::default();
        g.fleet.current_ship_id = Some(7);
        g.fleet
            .ships
            .insert(7, nexus_model::fleet::Ship::new(7, "cutter"));
        g.location.system = "Buyer".into();
        g.location.system_address = 2;
        g.location.last_arrival = Timestamp(90);
        let route = Trade {
            pickup: Market {
                system: "Supplier".into(),
                station: "Port A".into(),
                address: 1,
                id: 50,
            },
            delivery: Market {
                system: "Buyer".into(),
                station: "Port B".into(),
                address: 2,
                id: 70,
            },
            commodity: "Gold".into(),
            symbol: "gold".into(),
            tonnes: 10,
            ship_id: 7,
            quoted_cost: 1000,
            quoted_gross: 1600,
            oldest_quote_at: Timestamp(80),
            travel_to_pickup: true,
            mining: false,
            reserved: 0,
            carrier: false,
            limpets: None,
            method: Method::default(),
        };
        (
            g,
            Stop {
                route,
                pickup: false,
                remaining: 6,
            },
        )
    }

    #[test]
    fn station_access_requires_scope_and_does_not_follow_inspection() {
        let (mut g, stop) = fixture();
        let db = TempDb::new("station-target");
        station(
            db.db(),
            ("Buyer", 2, 1.),
            "Port B",
            70,
            json!([good("gold", 0, 0, 160, 6)]),
        );
        db.db().flush().unwrap();
        let mut m = db.db().station_market(70).unwrap().unwrap();
        let now = Timestamp::now();
        let v = stop.assess(&g, Some(&m), true, now);
        assert_eq!(v.pad, "L fits L");
        assert_eq!(v.access, "In system · verify dock");
        assert!(v.details.iter().any(|line| line.contains("demand 6 t")));
        m.station.max_pad = Some('M');
        assert_eq!(stop.assess(&g, Some(&m), true, now).access, "Pad mismatch");
        m.station.max_pad = None;
        m.station.is_carrier = true;
        m.station.carrier_docking_access = Some("friends".into());
        assert_eq!(
            stop.assess(&g, Some(&m), true, now).access,
            "Restricted docking"
        );
        m.station.system_id64 = Some(3);
        let conflict = stop.assess(&g, Some(&m), true, now);
        assert!(!conflict.inspectable);
        assert_eq!(conflict.pad, "Fit unverified");
        assert!(
            conflict
                .details
                .iter()
                .any(|line| line.contains("identity mismatch"))
        );
        g.location.docking = Some(nexus_model::location::DockingGrant {
            station: "Port B".into(),
            market_id: 70,
            pad: Some(12),
            at: Timestamp(100),
        });
        assert_eq!(
            stop.assess(&g, None, true, now).access,
            "Docking grant recorded"
        );
        assert_ne!(
            stop.assess(&g, None, false, now).access,
            "Docking grant recorded"
        );
        g.location.docking.as_mut().unwrap().market_id = 71;
        assert_ne!(
            stop.assess(&g, None, true, now).access,
            "Docking grant recorded"
        );
        g.fleet.current_ship_id = Some(8);
        assert_eq!(
            stop.assess(&g, None, true, now).access,
            "Check approved ship"
        );
    }

    #[test]
    fn status_alone_cannot_reactivate_a_station_after_login() {
        let (mut g, _) = fixture();
        let mut station = StationInfo::default();
        station.name = "Port B".into();
        station.system = "Buyer".into();
        station.system_address = 2;
        g.location.docked = true;
        g.location.station = Some(station.clone());
        assert_eq!(station_time(&g, &station), Some(Timestamp(90)));
        g.journal_login_in_session = true;
        assert_eq!(station_time(&g, &station), None);
    }

    #[test]
    fn station_market_rejects_previous_visit_and_tracks_remaining_demand() {
        use nexus_journal::companion::{MarketFile, MarketItem};
        let (mut g, stop) = fixture();
        let mut s = StationInfo::default();
        s.name = "Port B".into();
        s.system = "Buyer".into();
        s.market_id = 70;
        s.system_address = 2;
        g.location.station = Some(s);
        g.location.docked = true;
        g.history.docks.push(nexus_model::history::DockRecord {
            ts: Timestamp(101),
            station: "Port B".into(),
            system: "Buyer".into(),
            station_type: "Port".into(),
            market_id: 70,
        });
        g.market = Some(std::sync::Arc::new(MarketFile {
            timestamp: Timestamp(100),
            market_id: 70,
            station_name: "Port B".into(),
            star_system: "Buyer".into(),
            items: vec![MarketItem {
                name: "$gold_name;".into(),
                sell_price: 160,
                demand: Some(0),
                ..Default::default()
            }],
            ..Default::default()
        }));
        assert!(local_market(&g).is_none());
        let file = std::sync::Arc::make_mut(g.market.as_mut().unwrap());
        file.timestamp = Timestamp(102);
        let at = Timestamp(103);
        let brief = stop.assess(&g, None, true, at);
        assert!(brief.warning && brief.details.iter().any(|l| l.contains("demand 0 t")));
        for qty in [None, Some(5), Some(6)] {
            std::sync::Arc::make_mut(g.market.as_mut().unwrap()).items[0].demand = qty;
            let brief = stop.assess(&g, None, true, at);
            assert_eq!(brief.warning, qty != Some(6));
            assert_eq!(brief.market, 70);
        }
        assert_eq!(stop.assess(&g, None, false, at).access, "Recorded dock");
        g.location.station.as_mut().unwrap().market_id = 71;
        assert!(local_market(&g).is_none());
        assert_eq!(stop.assess(&g, None, true, at).access, "Check station");
        g.location.docked = false;
        assert!(local_market(&g).is_none());
    }
}
