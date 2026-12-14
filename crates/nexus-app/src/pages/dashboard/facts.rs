use super::super::{
    Page,
    navigation::{Waypoint, active_route, class_fuel_evidence, fuel_evidence},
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
    pub(super) fn environment(self) -> &'static str {
        match self {
            Docked => "Station facilities",
            Travel => "Flight environment",
            Survey => "Body environment",
            Sampling => "Surface conditions",
            Trade => "Delivery access",
            Mining => "Mining site",
            Combat => "Local encounter",
            Redemption => "Redemption services",
            Degraded => "Last location",
        }
    }
}

fn sale(event: &str) -> bool {
    matches!(
        event,
        "SellOrganicData"
            | "MultiSellExplorationData"
            | "SellExplorationData"
            | "MarketSell"
            | "RedeemVoucher"
    )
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
        if recent.clone().any(sale) {
            return Redemption;
        }
        if local_market(gs).is_some() && !gs.inventory.cargo.items.is_empty() {
            return Trade;
        }
        return Docked;
    }
    if gs
        .exobio
        .current
        .as_ref()
        .is_some_and(|s| s.system_address == l.system_address && Some(s.body_id) == l.body_id)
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

fn local_market(gs: &GameState) -> Option<&nexus_journal::companion::MarketFile> {
    let l = &gs.location;
    let station = l.station.as_ref()?;
    gs.market.as_deref().filter(|m| {
        l.docked
            && station.market_id != 0
            && m.market_id == station.market_id
            && m.star_system.eq_ignore_ascii_case(&l.system)
    })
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
pub(super) fn system(gs: &GameState) -> Vec<String> {
    let l = &gs.location;
    let info = &l.info;
    let sys = gs.exploration.current_system();
    let mut rows = vec![if l.system.is_empty() {
        "System unknown".into()
    } else {
        l.system.clone()
    }];
    if l.situation() != l.system {
        rows.push(l.situation());
    }
    let class = gs
        .nav_route
        .iter()
        .find(|h| {
            l.system_address != 0
                && h.system_address == l.system_address
                && !h.star_class.is_empty()
        })
        .map(|h| h.star_class.as_str())
        .or_else(|| {
            sys?.bodies
                .values()
                .find(|b| b.has_scan && b.distance_ls == 0. && b.star_type.is_some())?
                .star_type
                .as_deref()
        });
    rows.push(star(class.unwrap_or_default()));
    for (name, v) in [
        ("Security", &info.security),
        ("Government", &info.government),
        ("Economy", &info.economy),
        ("Allegiance", &info.allegiance),
    ] {
        if !v.is_empty() {
            rows.push(format!("{name}   {v}"));
        }
    }
    if let Some(sys) = sys {
        rows.push(format!(
            "{} scanned · {} biological signals",
            sys.scanned_bodies(),
            sys.bio_signal_total()
        ));
    }
    rows.push(format!("Journal arrival · {}", stamp(l.last_arrival)));
    rows
}

pub(super) fn environment(gs: &GameState, mode: Activity) -> Vec<String> {
    let l = &gs.location;
    let mut rows = Vec::new();
    if let Some(station) = l.station.as_ref().filter(|_| l.docked) {
        rows.push(station.display_name().into());
        if !station.station_type.is_empty() {
            rows.push(station.station_type.clone());
        }
        if let Some(p) = &station.pads {
            rows.push(format!(
                "Pads   L {}   M {}   S {}",
                p.large, p.medium, p.small
            ));
        }
        rows.extend(station.services.chunks(3).map(|s| s.join(" · ")));
        if station.services.is_empty() {
            rows.push("Facilities unreported".into());
        }
    } else {
        if l.landed || l.on_foot || l.in_srv {
            rows.push(l.situation());
            if let Some((lat, lon)) = l.lat_lon {
                rows.push(format!("Latitude {lat:.4}° · Longitude {lon:.4}°"));
            }
        }
        if let Some(b) = gs
            .exploration
            .current_system()
            .and_then(|s| s.bodies.get(&l.body_id?))
        {
            rows.push(b.name.clone());
            if b.has_scan {
                rows.extend(b.planet_class.clone());
                if let Some(g) = b.gravity_g() {
                    rows.push(format!("Gravity {g:.2} g"));
                }
                if let Some(k) = b.temperature_k {
                    rows.push(format!("Surface {k:.0} K"));
                }
                rows.extend(b.atmosphere.clone().filter(|s| !s.is_empty()));
                for ring in &b.rings {
                    rows.push(format!("{} · {}", ring.name, ring.class));
                }
            }
        }
        if mode == Travel {
            if let Some((to, class)) = gs.jumping_to() {
                rows.push(format!("In transit · {to} · {}", star(class)));
            } else if let Some(t) = &l.fsd_target {
                rows.push(format!("Target star · {}", star(&t.star_class)));
            }
        }
        if mode == Combat {
            if let Some(state) = &gs.legal_state {
                rows.push(format!("Legal status · {state}"));
            }
            rows.extend(l.info.controlling_faction.clone());
        }
    }
    rows
}
pub(super) fn records(ui: &mut Ui, gs: &GameState, selected: &mut Option<String>) {
    let l = &gs.location;
    ui.heading("Journal records");
    ui.label(format!(
        "System information · {} · partial coverage",
        stamp(l.info.updated)
    ));
    if let Some(st) = &l.station {
        ui.label(format!(
            "{} · {}",
            st.display_name(),
            st.services.join(" · ")
        ));
    }
    ui.columns(2, |col| {
        let ui = &mut col[0];
        ui.strong("Stars, bodies and signals");
        if let Some(s) = gs.exploration.current_system() {
            for b in s.bodies.values() {
                ui.push_id((s.address, b.id), |ui| {
                    let response = ui.collapsing(&b.name, |ui| {
                        ui.label(format!(
                            "{} · {}",
                            if b.has_scan {
                                "Scanned"
                            } else {
                                "Partial record"
                            },
                            stamp(b.scanned)
                        ));
                        if let Some(c) = &b.star_type {
                            ui.label(star(c));
                        }
                        if let Some(c) = &b.planet_class {
                            ui.label(c);
                        }
                        if b.has_scan {
                            ui.label(format!(
                                "{:.1} ls · estimate {}",
                                b.distance_ls,
                                credits(b.value.current)
                            ));
                        }
                        for (name, n) in &b.signals {
                            ui.label(format!("{name} · {n}"));
                        }
                        for o in &b.organics {
                            ui.label(format!("{} · {} samples", o.species, o.samples));
                        }
                        for r in &b.rings {
                            ui.label(format!("{} · {}", r.name, r.class));
                        }
                    });
                    if response.header_response.clicked() {
                        *selected = Some(format!(
                            "{} · {} · {} · {} · {} bio signals",
                            s.name,
                            b.name,
                            stamp(b.scanned),
                            b.star_type
                                .as_ref()
                                .or(b.planet_class.as_ref())
                                .map_or("No class", String::as_str),
                            b.bio_signals
                        ));
                    }
                });
            }
            for signal in &s.signals {
                ui.label(&signal.name);
            }
        } else {
            ui.label("No scan record");
        }
        let ui = &mut col[1];
        ui.strong("Factions and conflicts");
        if l.info.factions.is_empty() {
            ui.label("No faction report");
        }
        for faction in &l.info.factions {
            ui.collapsing(&faction.name, |ui| {
                ui.label(format!(
                    "{} · {} · {} · {:.1}% influence",
                    faction.government,
                    faction.allegiance,
                    faction.state,
                    faction.influence * 100.
                ));
                ui.label(format!(
                    "Active {} · pending {} · recovering {}",
                    faction.active_states.join(", "),
                    faction.pending_states.join(", "),
                    faction.recovering_states.join(", ")
                ));
            });
        }
        for c in &l.info.conflicts {
            ui.label(format!(
                "{} / {} · {} · {}",
                c.faction1.name, c.faction2.name, c.war_type, c.status
            ));
        }
    });
}

fn waypoint(w: &Waypoint) -> String {
    format!(
        "{} · {} · {}{}{}",
        w.system,
        w.star_class.as_deref().unwrap_or("Class unknown"),
        scoop(w.scoopable),
        if w.neutron { " · neutron" } else { "" },
        if w.refuel { " · refuel stop" } else { "" }
    )
}

pub(super) fn route(
    gs: &GameState,
    planned: Option<&super::super::navigation::PlannedRoute>,
    source: &Source,
    details: Option<(&mut Ui, &mut Option<String>)>,
) -> Vec<String> {
    let points = active_route(gs, planned);
    let plan = planned.filter(|p| !p.complete());
    let mut rows = Vec::new();
    let origin = if plan.is_some_and(|p| p.carrier().is_some()) {
        None
    } else {
        gs.location.star_pos
    };
    if let Some(next) = points.first() {
        let leg = origin
            .zip(next.pos)
            .map(|(a, b)| nexus_model::location::distance(a, b));
        let kind = if plan.is_some() { "Plan" } else { "Journal" };
        let distance = leg
            .filter(|d| d.is_finite())
            .map_or(String::new(), |d| format!(" · {d:.1} ly"));
        rows.push(format!("{kind} · {}{distance}", next.system));
        rows.push(format!(
            "{} · {}",
            next.star_class.as_deref().unwrap_or("Class unknown"),
            scoop(next.scoopable)
        ));
        if plan.is_some() && points.iter().all(|w| w.jumps > 0) {
            let jumps: u64 = points.iter().map(|w| u64::from(w.jumps)).sum();
            rows.push(format!("{jumps} planned jumps"));
        }
        let mut prev = origin;
        let total = points.iter().try_fold(0., |sum, w| {
            let d = nexus_model::location::distance(prev?, w.pos?);
            prev = w.pos;
            d.is_finite().then_some(sum + d)
        });
        let unit = if plan.is_some() { "waypoints" } else { "jumps" };
        let remaining = total.map_or("distance unknown".into(), |t| format!("{t:.1} ly"));
        rows.push(format!(
            "To {} · {} {unit} · {remaining}",
            points.last().unwrap_or(next).system,
            points.len()
        ));
        let f = fuel_evidence(&points);
        rows.push(format!("{} scoopable · {} unknown", f.scoopable, f.unknown));
        rows.push(format!(
            "Longest non-scoopable run · {}",
            f.longest_non_scoopable
        ));
        // The model consumes the route origin and each reached hop. A remaining
        // sequence alone cannot tell whether the commander has deviated.
    } else {
        rows.push(
            if planned.is_some_and(|p| p.complete()) {
                "Plan complete"
            } else if gs.nav_route.is_empty() {
                "No recorded route"
            } else {
                "End of recorded route"
            }
            .into(),
        );
        if let Some(t) = &gs.location.fsd_target {
            rows.push(format!("Target · {} · {}", t.name, star(&t.star_class)));
        } else {
            rows.push("Choose a destination in Navigation".into());
        }
    }
    rows.push(monitor::fuel(gs, source));
    if let Some((ui, selected)) = details {
        for row in &rows {
            ui.label(row);
        }
        meta(
            ui,
            "Legs measure straight lines between known coordinates. A plan does not plot the game route. No fuel sufficiency forecast.",
        );
        let prior = gs
            .nav_route
            .len()
            .saturating_sub(gs.route_remaining().len());
        for (i, h) in gs.nav_route.iter().take(prior).enumerate() {
            let phase = if i + 1 == prior {
                "Current"
            } else {
                "Earlier or skipped"
            };
            ui.label(format!(
                "{phase} · {} · {}",
                h.star_system,
                star(&h.star_class)
            ));
        }
        if let Some(p) = planned {
            ui.strong(&p.summary);
            let passed = p.waypoints.len() - p.remaining().len();
            for w in &p.waypoints[..passed] {
                ui.label(format!("Passed or skipped · {}", w.system));
            }
        }
        for (i, w) in points.iter().enumerate() {
            ui.push_id((planned.map(|p| p.id), gs.nav_route_revision, i), |ui| {
                let response = ui.collapsing(format!("{}   {}", i + 1, waypoint(w)), |ui| {
                    if let Some(pos) = w.pos {
                        ui.label(format!(
                            "Coordinates   {:.1}  {:.1}  {:.1}",
                            pos[0], pos[1], pos[2]
                        ));
                    }
                    if w.jumps > 0 {
                        ui.label(format!("{} jumps", w.jumps));
                    }
                    if !w.note.is_empty() {
                        ui.label(&w.note);
                    }
                    super::super::navigation::copy_route_system(ui, &w.system, pal::accent_soft());
                });
                if response.header_response.clicked() {
                    *selected = Some(format!(
                        "From {} · {} · {}",
                        gs.location.system,
                        waypoint(w),
                        w.note
                    ));
                }
            });
        }
    }
    rows
}

pub(super) fn intelligence(
    gs: &GameState,
    mode: Activity,
    options: &[String],
    source: &Source,
    links: &Connections,
) -> Vec<String> {
    let mut rows = Vec::new();
    match mode {
        Docked => {
            if options.is_empty() {
                rows.push("No ranked opportunities".into());
                rows.push("Review an objective to compare supported options.".into());
                if let Some(st) = &gs.location.station {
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
            if let Some(next) = gs.route_remaining().first() {
                rows.push(format!("Arrival · {}", next.star_system));
                rows.push(star(&next.star_class));
                rows.push(
                    match class_fuel_evidence(&next.star_class) {
                        Some(true) => "Check scoop equipment and fuel on arrival",
                        Some(false) => "No scooping here · check the next fuel stop",
                        None => "Verify refuelling before relying on this star",
                    }
                    .into(),
                );
                rows.push("Station services unverified before arrival".into());
            } else {
                rows.push("Arrival target unverified".into());
            }
            if !gs.session.start.is_zero() {
                rows.push(format!(
                    "Session · {} jumps · {:.1} ly",
                    gs.session.jumps, gs.session.distance_ly
                ));
            }
        }
        Survey => {
            if let Some(sys) = gs.exploration.current_system() {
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
                let mut targets: Vec<_> = sys
                    .bodies
                    .values()
                    .filter(|b| b.has_scan && !b.mapped && b.value.mapped > b.value.current)
                    .collect();
                targets.sort_by_key(|b| std::cmp::Reverse(b.value.mapped - b.value.current));
                for b in targets {
                    rows.push(format!(
                        "{} · est. +{}",
                        b.short_name(&sys.name),
                        credits(b.value.mapped - b.value.current)
                    ));
                }
            } else {
                rows.push("No local scan coverage".into());
            }
        }
        Sampling => {
            if let Some(s) = &gs.exobio.current {
                rows.push(format!("{} · {}/3 samples", s.species, s.stage));
                rows.push(format!("{} · {}", s.body_name, stamp(s.observed_at)));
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
                    .map_or("sale uncertain".into(), |n| format!("est. {}", credits(n)))
            ));
            for r in gs.exobio.unsold.iter().rev() {
                rows.push(format!(
                    "{} · {} · base {}",
                    r.species,
                    r.body_name,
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
                    m.items
                        .iter()
                        .find(|i| i.name.eq_ignore_ascii_case(&c.symbol))
                });
                let demand = offer
                    .and_then(|i| i.demand)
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
            for t in gs.exploration.sales.iter().rev().take(5) {
                rows.push(format!(
                    "Cartography sold · {} · {}",
                    credits(t.earnings),
                    stamp(t.ts)
                ));
            }
            for &(ts, n) in gs.exobio.sales.iter().rev().take(5) {
                rows.push(format!("Biology sold · {} · {}", credits(n), stamp(ts)));
            }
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
        let rows = route(&gs, None, &Source::Offline, None);
        assert_eq!(rows[0], "Journal · System 2 · 15.0 ly");
        assert!(rows.iter().any(|r| r.contains("2 jumps · 30.0 ly")));
        assert!(rows.iter().any(|r| r.contains("1 scoopable · 1 unknown")));
        assert!(!rows.iter().any(|r| r.contains("outside recorded route")));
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
        station.market_id = 123;
        gs.location.station = Some(station);
        gs.market = Some(std::sync::Arc::new(nexus_journal::companion::MarketFile {
            star_system: "Survey".into(),
            market_id: 123,
            ..Default::default()
        }));
        gs.inventory.cargo.items.push(Default::default());
        assert_eq!(classify(&gs), Trade);
        gs.feed.push_back(event("SellOrganicData"));
        assert_eq!(classify(&gs), Redemption);
        for mode in Activity::ALL {
            assert!(
                !intelligence(&gs, mode, &[], &Source::Offline, &Connections::default()).is_empty()
            );
        }
    }
}
