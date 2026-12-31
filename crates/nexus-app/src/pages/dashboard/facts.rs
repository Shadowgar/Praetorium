use super::super::{
    Page,
    navigation::class_fuel_evidence,
};
use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub(crate) enum Activity {
    #[default]
    Docked,
    Travel,
    Survey,
    Sampling,
    Trade,
    Mining,
    Combat,
    Redemption,
    Degraded,
}
use Activity::*;

impl Activity {
    pub(super) const ALL: [Self; 9] = [
        Docked, Travel, Survey, Sampling, Trade, Mining, Combat, Redemption, Degraded,
    ];
    pub(super) fn title(self) -> &'static str {
        match self {
            Docked => "Opportunities",
            Travel => "Arrival",
            Survey => "Survey priorities",
            Sampling => "Collection",
            Trade => "Demand",
            Mining => "Extraction",
            Combat => "Encounter",
            Redemption => "Settlement",
            Degraded => "Recovery",
        }
    }
    pub(super) fn label(self) -> &'static str {
        match self {
            Docked => "Docked",
            Travel => "Travel",
            Survey => "Survey",
            Sampling => "Sampling",
            Trade => "Trade",
            Mining => "Mining",
            Combat => "Combat",
            Redemption => "Redemption",
            Degraded => "Degraded",
        }
    }
    pub(super) fn page(self) -> Page {
        match self {
            Docked => Page::Objectives,
            Travel => Page::Navigation,
            Survey => Page::Exploration,
            Sampling => Page::Exobiology,
            Trade => Page::Market,
            Mining => Page::Mining,
            Combat => Page::Combat,
            Redemption => Page::Statistics,
            Degraded => Page::Accounts,
        }
    }
}

fn transaction(event: &str) -> bool {
    matches!(
        event,
        "SellOrganicData"
            | "MultiSellExplorationData"
            | "SellExplorationData"
            | "MarketSell"
            | "MarketBuy"
            | "RedeemVoucher"
    )
}

pub(super) fn sampling_here(gs: &GameState) -> bool {
    let l = &gs.location;
    gs.exobio.current.as_ref().is_some_and(|s| {
        s.system_address != 0 && s.system_address == l.system_address
            && Some(s.body_id) == l.body_id && !l.hyperspace
            && l.body.as_ref().is_none_or(|name| s.body_name.is_empty() || name.eq_ignore_ascii_case(&s.body_name))
    })
}

pub(super) fn activity(gs: &GameState, live: bool, warnings: &[&str]) -> Activity {
    let l = &gs.location;
    if warnings
        .iter()
        .any(|w| matches!(*w, "Interdiction" | "Danger"))
    {
        return Combat;
    }
    if !live {
        return Degraded;
    }
    if l.hyperspace {
        return Travel;
    }
    let recent = gs
        .feed
        .iter()
        .rev()
        .take_while(|e| e.ts >= gs.session.start && e.ts >= l.last_arrival)
        .take_while(|e| {
            !matches!(
                e.event.as_str(),
                "Location" | "Docked" | "Undocked" | "FSDJump" | "CarrierJump"
            )
        })
        .map(|e| e.event.as_str());
    if l.docked {
        if let Some(event) = recent.clone().find(|name| transaction(name)) {
            return match event {
                "MarketBuy" | "MarketSell" => Trade,
                _ => Redemption,
            };
        }
        if local_market(gs).is_some() && !gs.inventory.cargo.transfer_pending() && !gs.inventory.cargo.items.is_empty() {
            return Trade;
        }
        return Docked;
    }
    if sampling_here(gs)
        || (!l.supercruise && recent.clone().any(|e| e == "ScanOrganic"))
    {
        return Sampling;
    }
    if !l.supercruise
        && gs.mining.session.as_ref().is_some_and(|m| {
            m.system == l.system
                && m.last_activity >= l.last_arrival
                && m.last_activity >= gs.session.start
        })
    {
        return Mining;
    }
    if l.landed
        || l.on_foot
        || l.in_srv
        || (l.fsd_target.is_none()
            && recent.clone().any(|e| {
                matches!(
                    e,
                    "FSSDiscoveryScan"
                        | "SAAScanComplete"
                        | "FSSBodySignals"
                        | "FSSAllBodiesFound"
                        | "Scan"
                )
            }))
    {
        return Survey;
    }
    Travel
}

pub(super) fn local_market(gs: &GameState) -> Option<&nexus_journal::companion::MarketFile> {
    crate::station::local_market(gs)
}
pub(super) fn stamp(ts: Timestamp) -> String {
    if ts.is_zero() {
        "time unknown".into()
    } else {
        ts.to_local_string("%d %b %H:%M:%S")
    }
}
fn scoop(value: Option<bool>) -> &'static str {
    match value {
        Some(true) => "Scoopable",
        Some(false) => "Non-scoopable",
        None => "Fuel unknown",
    }
}
fn star(class: &str) -> String {
    if class.is_empty() {
        return "Star class unknown".into();
    }
    format!("{class} · {}", scoop(class_fuel_evidence(class)))
}
pub(in crate::pages::dashboard) fn receipts(gs: &GameState) -> impl Iterator<Item = (Page, String, Option<String>, Timestamp, i64)> + '_ {
    gs.exploration.sales.iter().rev().take(5).map(|sale| {
        (Page::Exploration, format!("Cartography sold · {} · {}", credits(sale.earnings), stamp(sale.ts)),
            Some(format!("Systems reported · {}", sale.systems)), sale.ts, sale.earnings)
    }).chain(gs.exobio.sales.iter().enumerate().rev().take(5).map(|(index, &(ts, amount))| {
        let detail = gs.exobio.receipts.get(index).filter(|r| r.at == ts && r.total == amount)
            .map(crate::pages::exobio::receipt_summary);
        (Page::Exobiology, format!("Biology sold · {} · {}", credits(amount), stamp(ts)), detail, ts, amount)
    }))
}

pub(super) fn intelligence(
    gs: &GameState,
    mode: Activity,
    options: &[String],
    source: &Source,
    links: &Connections,
) -> Vec<String> {
    if matches!(mode, Trade | Mining) && gs.inventory.cargo.transfer_pending() {
        return vec!["Cargo transfer recorded · awaiting updated manifest".into()];
    }
    let mut rows = Vec::new();
    match mode {
        Docked => {
            if options.is_empty() {
                rows.push("No ranked opportunities".into());
                rows.push("Review an objective to compare supported options.".into());
                if let Some(st) = gs.location.station.as_ref().filter(|s| crate::station::station_time(gs, s).is_some()) {
                    for (service, label) in [
                        ("market", "Compare local demand in Market"),
                        ("exploration", "Review recorded cartography"),
                        ("vistagenomics", "Check held biological records"),
                    ] {
                        if st.has_service(service) {
                            rows.push(label.into());
                        }
                    }
                }
            } else {
                rows.extend(options.iter().cloned());
            }
        }
        Travel => {
            if let Some((system, class, phase)) = gs.approaching() {
                rows.push(format!("{phase} · {system}"));
                rows.push(if class.is_empty() { "Star class unknown".into() } else { star(class) });
                rows.push(
                    match class_fuel_evidence(class) {
                        Some(true) => "Check scoop equipment and fuel on arrival",
                        Some(false) => "No scooping here · check the next fuel stop",
                        None => "Verify refuelling before relying on this star",
                    }
                    .into(),
                );
                rows.push("Station services unverified before arrival".into());
            } else if let Some(system) = crate::station::departure(gs) {
                rows.push(format!("Local flight · {system}"));
            } else {
                rows.push(if gs.location.hyperspace { "In transit · destination unknown" } else { "Location unconfirmed" }.into());
            }
            if !gs.session.start.is_zero() {
                rows.push(format!(
                    "Session · {} jumps · {:.1} ly",
                    gs.session.jumps, gs.session.distance_ly
                ));
            }
        }
        Survey => {
            if let Some(sys) = matching_scan(gs) {
                let (total, gain) = mapping_estimate(sys);
                rows.push(format!(
                    "{} of {} scanned",
                    sys.scanned_bodies(),
                    sys.fss_body_count
                        .map_or("unknown".into(), |n| n.to_string())
                ));
                rows.push(format!(
                    "{} bio signals · mapping potential +{}",
                    sys.bio_signal_total(),
                    short_credits(gain)
                ));
                rows.push(format!("Mapped total estimate · {}", short_credits(total)));
                for (b, increase) in mapping_targets(sys) {
                    rows.push(format!(
                        "{} · est. +{}",
                        b.short_name(&sys.name),
                        credits(increase)
                    ));
                }
            } else {
                rows.push("No local scan coverage".into());
            }
        }
        Sampling => {
            if let Some(s) = &gs.exobio.current {
                rows.push(format!("{} · {}/3 samples", s.species, s.stage));
                rows.push(format!("{} · system {} / body {} · {} · {}", s.body_name, s.system_address,
                    s.body_id, stamp(s.observed_at), if sampling_here(gs) { "Matched body" } else { "Recorded body · current location unverified" }));
                if let Some(range) = s.colony_range_m {
                    rows.push(format!("Required separation · {range} m"));
                }
                for point in &s.points {
                    rows.push(format!(
                        "{:.4}°, {:.4}° · {}",
                        point.lat,
                        point.lon,
                        stamp(point.ts)
                    ));
                }
            } else {
                rows.push("No collection in progress".into());
            }
            rows.push(format!(
                "{} held records · {}",
                gs.exobio.unsold.len(),
                gs.objective_sample_estimate()
                    .map_or("estimate unverified".into(), |n| format!("est. {}", credits(n)))
            ));
            for r in gs.exobio.unsold.iter().rev() {
                rows.push(format!(
                    "{} · {} · system {} / body {} · base {}",
                    r.species,
                    r.body_name,
                    r.system_address,
                    r.body_id,
                    credits(r.value)
                ));
            }
        }
        Trade => {
            let m = local_market(gs);
            rows.push(m.map_or("Local demand unverified".into(), |m| {
                format!("{} · {}", m.station_name, stamp(m.timestamp))
            }));
            let cargo = &gs.inventory.cargo;
            rows.push(format!("Cargo record · {}", stamp(cargo.updated)));
            for c in &cargo.items {
                let offer = m.and_then(|m| {
                    crate::station::offer(m, &c.symbol)
                });
                let demand = offer
                    .and_then(|i| i.demand).filter(|n| *n >= 0)
                    .map_or("unreported".into(), |n| format!("{n} t"));
                rows.push(format!("{} · {} t · demand {demand}", c.name, c.count));
                if let Some(item) = offer.filter(|i| i.sell_price > 0) {
                    rows.push(format!("Recorded price · {} / t", credits(item.sell_price)));
                }
            }
            rows.push("Recorded demand can change. Check eligibility before selling.".into());
        }
        Mining => {
            if let Some(m) = gs
                .mining
                .session
                .as_ref()
                .or_else(|| gs.mining.history.last())
            {
                rows.push(format!("{} · {}", m.system, stamp(m.last_activity)));
                rows.push(format!(
                    "{} prospected · {} t refined",
                    m.prospected,
                    m.total_refined()
                ));
                for (name, n) in &m.refined {
                    rows.push(format!("{name} · {n} t refined"));
                }
            } else {
                rows.push("No extraction record".into());
            }
            for c in &gs.inventory.cargo.items {
                rows.push(format!("Hold · {} · {} t", c.name, c.count));
            }
        }
        Combat => {
            let (alerts, at, _) = monitor::watch(source);
            rows.push(at);
            rows.extend(alerts.into_iter().map(String::from));
            if !gs.session.start.is_zero() {
                rows.push(format!("Session · {} kills recorded", gs.session.kills));
            }
            for e in gs.feed.iter().rev().filter(|e| {
                matches!(
                    e.event.as_str(),
                    "Bounty" | "Died" | "Interdicted" | "FactionKillBond"
                )
            }) {
                rows.push(format!("{} · {}", stamp(e.ts), e.text));
            }
        }
        Redemption => {
            rows.push(format!(
                "Cartography held · est. {}",
                credits(gs.exploration.unsold_value())
            ));
            rows.push(
                gs.objective_sample_estimate()
                    .map_or("Biological sales uncertain".into(), |n| {
                        format!("Biology held · est. {}", credits(n))
                    }),
            );
            rows.extend(receipts(gs).map(|(_, row, ..)| row));
            rows.push("Sales do not establish mission attribution.".into());
        }
        Degraded => {
            rows.push(
                if crate::launch::isolated() {
                    "Isolated replay"
                } else {
                    "Live journal unverified"
                }
                .into(),
            );
            rows.push(format!("Last event · {}", stamp(gs.last_event)));
            rows.push(monitor::watch(source).1);
            rows.push("Check the journal folder and game session in Settings.".into());
            rows.push(links.request.into());
            rows.push("Verify service permissions in Accounts & sync.".into());
        }
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dashboard_remaining_route_does_not_imply_deviation() {
        let mut gs = GameState::default();
        gs.location.system_address = 1;
        gs.location.star_pos = Some([0.; 3]);
        for (address, x, class) in [(2, 15., "K"), (3, 30., "")] {
            gs.nav_route.push(nexus_journal::companion::RouteHop {
                system_address: address,
                star_system: format!("System {address}"),
                star_pos: [x, 0., 0.],
                star_class: class.into(),
            });
        }
        let view = records::route::View::new(&gs, None, &Source::Offline, false, false, false, None);
        assert_eq!(view.next_name(), "System 2");
        assert_eq!(view.distance(), None); // no matched route origin
        assert_eq!(view.counts(), (1, 1));
        gs.nav_route.insert(0, nexus_journal::companion::RouteHop {
            system_address: 1, star_system: "Here".into(), ..Default::default()
        });
        gs.location.system = "Here".into();
        let view = records::route::View::new(&gs, None, &Source::Offline, false, false, false, None);
        assert_eq!(view.distance(), Some(30.));
    }

    #[test]
    fn dashboard_context_evidence() {
        let mut gs = GameState::default();
        let classify = |g: &GameState| activity(g, true, &[]);
        assert_eq!(activity(&gs, false, &[]), Degraded);
        assert_eq!(activity(&gs, true, &["Danger"]), Combat);
        gs.location.hyperspace = true;
        assert_eq!(classify(&gs), Travel);
        gs.location.hyperspace = false;
        gs.location.landed = true;
        assert_eq!(classify(&gs), Survey);
        gs.location.landed = false;
        gs.location.system = "Survey".into();
        gs.mining.session = Some(nexus_model::mining::MiningSession {
            system: "Survey".into(),
            last_activity: Timestamp(20),
            ..Default::default()
        });
        assert_eq!(classify(&gs), Mining);
        let event = |name: &str| nexus_model::FeedItem {
            event: name.into(),
            ts: Timestamp(30),
            text: String::new(),
        };
        gs.feed.push_back(event("ScanOrganic"));
        assert_eq!(classify(&gs), Sampling);
        gs.location.docked = true;
        gs.feed.push_back(event("Docked"));
        assert_eq!(classify(&gs), Docked);
        let mut station = nexus_model::location::StationInfo::default();
        gs.location.system_address = 42;
        station.market_id = 123;
        station.system = gs.location.system.clone();
        station.system_address = gs.location.system_address;
        station.name = "Port".into();
        gs.location.station = Some(station);
        gs.market = Some(std::sync::Arc::new(nexus_journal::companion::MarketFile {
            star_system: "Survey".into(),
            market_id: 123,
            timestamp: Timestamp(30),
            ..Default::default()
        }));
        gs.inventory.cargo.items.push(Default::default());
        assert_eq!(classify(&gs), Trade);
        gs.feed.push_back(event("SellOrganicData"));
        assert_eq!(classify(&gs), Redemption);
        gs.market = None;
        gs.feed.push_back(event("MarketSell"));
        assert_eq!(classify(&gs), Trade);
        gs.feed.push_back(event("RedeemVoucher"));
        assert_eq!(classify(&gs), Redemption);
        gs.feed.push_back(event("MarketBuy"));
        assert_eq!(classify(&gs), Trade);
        for mode in Activity::ALL {
            assert!(
                !intelligence(&gs, mode, &[], &Source::Offline, &Connections::default()).is_empty()
            );
        }
    }
}
