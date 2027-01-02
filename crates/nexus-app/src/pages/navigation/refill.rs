//! Local, unboosted comparisons. Only the normal Plot route button submits a request.
use super::{
    GalaxyDb, GameState, NavUi, PlannedRoute, Services, ShipProfile, Slot, StationQuery, Timestamp, Ui, Waypoint,
    distance, journal_waypoints, note, pal,
};

type Pos = [f64; 3];

#[derive(Default)]
pub(crate) struct Comparison {
    pub(crate) sample: Option<(f64, Timestamp)>,
    pub(super) retired: Option<PlannedRoute>,
    pub(super) resume: Option<PlannedRoute>,
    pub(super) preparing: Option<(u64, String)>,
    pub(crate) overheating: Option<bool>,
    origin: Option<(Pos, char)>,
    stations: Slot<Result<Vec<Stop>, String>>,
}

struct Stop {
    system: String,
    detail: String,
    pos: Pos,
}

struct Flight {
    ship: ShipProfile,
    fuel: f64,
    cargo: f64,
    reserve: f64,
    scoop: bool,
    origin: Pos,
    observed: Timestamp,
}

impl Flight {
    fn read(gs: &GameState, sample: Option<(f64, Timestamp)>, requested: f64) -> Result<Self, &'static str> {
        let l = &gs.location;
        if !gs.in_own_main_ship() || l.hyperspace || !gs.journal_arrival_in_session || l.system_address == 0 {
            return Err("Wait for a confirmed arrival in your own ship.");
        }
        let origin = l
            .star_pos
            .filter(|p| p.iter().all(|x| x.is_finite()))
            .ok_or("Current coordinates unavailable.")?;
        let (fuel, observed) = sample
            .ok_or("Current main tank unverified. Check fuel in the cockpit.")?;
        let current = gs.fleet.current().ok_or("No active ship.")?;
        if gs.awaiting_loadout || current.loadout_ts.is_zero()
            || current.loadout_ts < gs.cmdr.last_login
            || !current
                .module_in("FrameShiftDrive")
                .is_some_and(|m| m.recorded_on == Some(true) && m.recorded_health.is_some_and(|h| h > 0.))
        {
            return Err("Current powered FSD and loadout required.");
        }
        let ship = current
            .loadout_json
            .as_deref()
            .and_then(|s| ShipProfile::from_loadout_json(s).ok())
            .ok_or("No supported FSD profile for this loadout.")?;
        let hold = &gs.inventory.cargo;
        let cargo = hold.total();
        if hold.updated.is_zero()
            || hold.updated < gs.cmdr.last_login.max(gs.fleet.measurements.since)
            || cargo < 0
            || cargo > i64::from(ship.cargo_capacity)
        {
            return Err("Refresh current ship cargo before comparing jumps.");
        }
        if !fuel.is_finite() || fuel <= 0. || fuel > ship.tank_size || ship.tank_size != current.fuel_main_capacity {
            return Err("Main tank empty or incompatible with the loadout.");
        }
        let reserve = requested.max(ship.tank_size * 0.1);
        let scoop = current
            .modules
            .iter()
            .any(|m| m.recorded_on == Some(true) && m.recorded_health.is_some_and(|h| h > 0.) && m.item.to_ascii_lowercase().starts_with("int_fuelscoop"));
        Ok(Self {
            ship,
            cargo: cargo as f64,
            fuel,
            origin,
            reserve,
            scoop,
            observed,
        })
    }

    // Invert ShipProfile::jump_range using departure mass. Ignore Guardian
    // range extension, boosts and injections rather than relying on their availability.
    fn leg(&self, start: Pos, end: Pos, fuel: f64) -> Result<f64, &'static str> {
        let d = distance(start, end);
        let fsd = &self.ship.fsd;
        let mass = self.ship.base_mass() + self.cargo + fuel;
        let burn = fsd.fuel_multiplier * (d * mass / fsd.optimal_mass).powf(fsd.fuel_power);
        if !burn.is_finite() || burn < 0. || mass <= 0. || fsd.fuel_multiplier <= 0. || fsd.fuel_power <= 0. {
            return Err("incomplete jump inputs");
        }
        if burn > fsd.max_fuel_per_jump {
            return Err("outside unboosted range");
        }
        if fuel < burn + self.reserve {
            return Err("insufficient fuel with reserve");
        }
        Ok(fuel - burn)
    }

    fn projection(&self, route: &[Waypoint]) -> String {
        let (mut pos, mut fuel) = (self.origin, self.fuel);
        for (i, w) in route.iter().enumerate() {
            let Some(target) = w.pos else {
                return format!("{} · coordinates unavailable", w.system);
            };
            if w.jumps != 1 {
                return format!("{} · intermediate jumps unknown. Replot from here.", w.system);
            }
            match self.leg(pos, target, fuel) {
                Ok(after) => {
                    pos = target;
                    fuel = after;
                }
                Err(reason) => {
                    return format!("Leg {} to {} · {reason} · {fuel:.2} t before this leg", i + 1, w.system);
                }
            }
        }
        format!(
            "{} legs · {:.2} t burn · {fuel:.2} t remaining without refilling",
            route.len(),
            self.fuel - fuel
        )
    }

    fn compare(&self, stop: &Stop, next: Pos) -> Option<(f64, f64, f64)> {
        let arrival = self.leg(self.origin, stop.pos, self.fuel).ok()?;
        let rejoin = self.leg(stop.pos, next, self.ship.tank_size).ok()?;
        let extra = distance(self.origin, stop.pos) + distance(stop.pos, next) - distance(self.origin, next);
        Some((extra.max(0.), arrival, rejoin))
    }
}

/// The inspector shows the direct leg against the comparison floor. Navigation
/// also applies the selected Exact reserve, which may be higher.
pub(crate) fn next_leg(gs: &GameState, sample: Option<(f64, Timestamp)>, next: &Waypoint)
    -> Result<(f64, f64, f64), &'static str>
{
    if next.jumps != 1 { return Err("Intermediate jumps unverified."); }
    let pos = next.pos.ok_or("Next coordinates unavailable.")?;
    let f = Flight::read(gs, sample, 0.)?;
    let after = f.leg(f.origin, pos, f.fuel)?;
    Ok((f.fuel - after, after, f.reserve))
}

fn stations(db: GalaxyDb, origin: Pos, pad: char, radius: f64) -> Result<Vec<Stop>, String> {
    let q = StationQuery {
        origin,
        max_distance_ly: Some(radius),
        min_pad: Some(pad),
        services: Services::REFUEL,
        include_planetary: false,
        include_carriers: false,
        limit: 64,
        ..Default::default()
    };
    db.stations_near(&q)
        .map_err(|_| "Local station lookup failed. Retry the search.".to_owned())
        .map(|hits| {
            hits.into_iter()
                .filter_map(|hit| {
                    let s = hit.station;
                    if s.is_carrier
                        || s.is_planetary
                        || s.is_odyssey_settlement
                        || !s.services.contains(Services::REFUEL)
                        || s.updated_unix <= 0
                        || s.system.trim().is_empty()
                    {
                        return None;
                    }
                    let ls = s.dist_ls.filter(|v| v.is_finite() && *v >= 0.)?;
                    Some(Stop {
                        pos: s.pos?,
                        system: s.system,
                        detail: format!(
                            "{} · {} pad · {ls:.0} ls · recorded {}",
                            s.name,
                            s.max_pad?,
                            Timestamp(s.updated_unix).to_local_string("%Y-%m-%d")
                        ),
                    })
                })
                .collect()
        })
}

pub(super) fn prepare(nav: &mut NavUi, from: &str, target: &str, reserve: f64) {
    nav.prepare_destination(target);
    nav.refill.preparing = nav
        .planned
        .as_ref()
        .filter(|p| !p.complete() && (p.required_stops() || nav.refill.resume.is_some()))
        .map(|p| (p.id, target.to_owned()));
    nav.from = from.to_owned();
    nav.exact.already_supercharged = false;
    nav.exact.use_supercharge = false;
    nav.exact.use_injections = false;
    nav.exact.reserve = reserve;
}

pub(super) fn show(ui: &mut Ui, gs: &GameState, nav: &mut NavUi, db: Option<&GalaxyDb>, reveal: bool) {
    if nav
        .planned
        .as_ref()
        .is_some_and(|p| !p.complete() && p.carrier().is_some())
    {
        if reveal {
            ui.scroll_to_cursor(Some(egui::Align::TOP));
        }
        ui.label("Ship fuel · Check the cockpit gauge. Ship refill detours are unavailable while following a carrier itinerary.");
        return;
    }
    if let Some((kind, count)) = nav.refill.resume.as_ref().map(|p| (p.kind, p.remaining().len())) {
        ui.horizontal_wrapped(|ui| {
            ui.label(format!(
                "{} · {} stops retained during detour",
                kind, count
            ));
            if ui.button("Resume itinerary").clicked() {
                let original = nav.refill.resume.take();
                nav.set_planned(original);
            }
        });
    }
    let mut request = None;
    if reveal {
        ui.scroll_to_cursor(Some(egui::Align::TOP));
    }
    egui::CollapsingHeader::new("Compare route and refill detours").open(reveal.then_some(true)).show(ui, |ui| {
        let retired = nav.refill.retired.as_ref().filter(|_| nav.planned.is_none());
        let journal = journal_waypoints(gs.route_remaining());
        let plan = retired.or(nav.planned.as_ref().filter(|p| !p.complete()));
        let route = plan.map_or(journal.as_slice(), PlannedRoute::remaining);
        let Some(next) = route.first() else { ui.label("Select a route to compare."); return };
        let end = route.last().unwrap();
        if retired.is_some() { ui.colored_label(pal::warn(), "Previous ship plot · comparison only"); }
        ui.strong(format!("{} → {} · {} remaining stops to {}", gs.location.system, next.system, route.len(), end.system));
        let flight = Flight::read(gs, nav.refill.sample, nav.exact.reserve);
        let reserve = flight.as_ref().map_or(nav.exact.reserve, |f| f.reserve);
        if !gs.location.hyperspace && !gs.location.system.is_empty() && nav.refill.overheating != Some(true) {
            ui.horizontal_wrapped(|ui| {
                if ui.button("Prepare unboosted replot to next stop").clicked() { request = Some((next.system.clone(), reserve)); }
                if route.len() > 1 && !plan.is_some_and(PlannedRoute::required_stops)
                    && ui.button("Prepare replot to destination").clicked() { request = Some((end.system.clone(), reserve)); }
            });
        }
        note(ui, if plan.is_some_and(PlannedRoute::required_stops) || nav.refill.resume.is_some() {
            "Preparation fills Exact only. Plot route starts a temporary leg. The original itinerary resumes on arrival."
        } else {
            "Preparation fills Exact only. Review before selecting Plot route. A successful plot replaces the active route."
        });
        if let Some((ts, value)) = gs.jet_cone_observation.filter(|_| gs.in_own_main_ship() && nav.refill.sample.is_some()) {
            ui.label(format!("JetConeBoost recorded {} · value {value:.2} · confirm charge in cockpit", ts.to_local_string("%H:%M:%S")));
        } else if next.neutron || plan.is_some_and(|p| p.kind == "Neutron") {
            ui.colored_label(pal::warn(), "No current jet-cone evidence. Comparison assumes no boost.");
        }
        match nav.refill.overheating {
            Some(true) => { ui.colored_label(pal::bad(), "Overheating reported · cool down before jumping or scooping."); }
            Some(false) => { ui.label("No overheat warning in current Status. Temperature and heat margin unknown."); }
            None => { ui.colored_label(pal::warn(), "Heat status unknown. Check the cockpit before scooping."); }
        }
        if let Some(ship) = gs.fleet.current()
            && let Some(drive) = ship.module_in("FrameShiftDrive")
            && let Some(health) = drive.recorded_health
            && !ship.loadout_ts.is_zero()
        {
            let text = format!("FSD {:.1}% at loadout {} · current integrity unverified", health * 100.,
                ship.loadout_ts.to_local_string("%Y-%m-%d %H:%M"));
            ui.colored_label(if health < 1. { pal::warn() } else { pal::text() }, text);
        } else {
            ui.colored_label(pal::warn(), "FSD integrity unknown.");
        }
        let f = match flight { Ok(f) => f, Err(reason) => { ui.colored_label(pal::warn(), reason); return; } };
        ui.label(format!("{} · {:.2} t main · {:.0} t cargo · {:.2} t reserve (at least 10% of tank)",
            f.observed.to_local_string("%H:%M:%S"), f.fuel, f.cargo, f.reserve));
        ui.label(f.projection(route));
        note(ui, "FSD estimates exclude boosts and injections. Check local fuel use, permits, hazards, docking access and service availability in game.");
        let Some(target) = next.pos else { return };
        let pad = nexus_data::ships::known_pad_size(&f.ship.ship);
        if let (Some(db), Some(pad)) = (db, pad) {
            let key = (f.origin, pad);
            if nav.refill.origin != Some(key) {
                nav.refill.stations = Slot::default();
                nav.refill.origin = Some(key);
            }
            let job = &mut nav.refill.stations;
            job.tick_result();
            if job.busy() { ui.spinner(); }
            else if ui.button("Find local refuel stations").clicked() {
                let db = db.clone();
                let origin = f.origin;
                let radius = f.ship.jump_range(f.fuel, f.cargo);
                job.run(ui.ctx(), move || stations(db, origin, pad, radius));
            }
            if let Some(Err(message)) = &job.last { ui.colored_label(pal::warn(), message); }
        } else {
            note(ui, "Local station data or required pad size unavailable.");
        }
        if nav.refill.overheating == Some(true) {
            note(ui, "Refill suggestions paused while overheating.");
            return;
        }
        let mut options = Vec::new();
        if f.scoop {
            for w in journal.iter().chain(route) {
                if w.scoopable == Some(true) && let Some(pos) = w.pos {
                    options.push(Stop { system: w.system.clone(), pos, detail: "Potential scoop star · verify class and approach".into() });
                }
            }
        } else { note(ui, "No confirmed powered fuel scoop. Stellar refills excluded."); }
        let cached = nav.refill.stations.last.as_ref().and_then(|r| r.as_ref().ok())
            .filter(|_| db.is_some() && nav.refill.origin == pad.map(|p| (f.origin, p)));
        let mut ranked: Vec<_> = options.iter().chain(cached.into_iter().flatten())
            .filter_map(|stop| Some((stop, f.compare(stop, target)?))).collect();
        ranked.sort_by(|a,b| a.1.0.total_cmp(&b.1.0).then_with(|| b.1.1.total_cmp(&a.1.1)));
        ranked.dedup_by(|a,b| a.0.system == b.0.system && a.0.detail == b.0.detail);
        if ranked.is_empty() {
            ui.colored_label(pal::warn(), "No refill and return to the next stop verified within the unboosted fuel budget. Check the galaxy map before jumping.");
        }
        for (stop, (extra, arrival, rejoin)) in ranked.into_iter().take(4) {
            ui.group(|ui| {
                ui.strong(format!("{} · +{extra:.1} ly", stop.system));
                ui.label(&stop.detail);
                ui.label(format!("Arrival {arrival:.2} t · after full refill and direct jump to {} {rejoin:.2} t", next.system));
                if !stop.system.eq_ignore_ascii_case(&gs.location.system) && ui.button("Prepare refill detour").clicked() {
                    request = Some((stop.system.clone(), reserve));
                }
            });
        }
    });
    if let Some((target, reserve)) = request {
        prepare(nav, &gs.location.system, &target, reserve);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn flight() -> Flight {
        let ship = ShipProfile::from_loadout_json(
            r#"{"event":"Loadout","Ship":"krait_light","ShipID":7,
            "UnladenMass":400,"CargoCapacity":16,"FuelCapacity":{"Main":32,"Reserve":0.5},
            "Modules":[{"Slot":"FrameShiftDrive","Item":"int_hyperdrive_size5_class5","On":true}]}"#,
        )
        .unwrap();
        Flight {
            ship,
            fuel: 10.,
            cargo: 8.,
            reserve: 3.2,
            scoop: true,
            origin: [0.; 3],
            observed: Timestamp(1),
        }
    }
    fn waypoint(x: f64) -> Waypoint {
        Waypoint {
            system: format!("S{x}"),
            pos: Some([x, 0., 0.]),
            star_class: None,
            jumps: 1,
            neutron: false,
            refuel: false,
            scoopable: None,
            value: None,
            note: String::new(),
        }
    }

    #[test]
    fn burns_follow_laden_fsd_and_both_refill_legs_must_clear_reserve() {
        let mut f = flight();
        let range = f.ship.jump_range(f.fuel, f.cargo);
        let after = f.leg(f.origin, [range * 0.999, 0., 0.], f.fuel).unwrap();
        assert!((f.fuel - after - f.ship.fsd.max_fuel_per_jump).abs() < 0.05);
        assert!(f.leg(f.origin, [range * 1.001, 0., 0.], f.fuel).is_err());
        let stop = Stop {
            system: "B".into(),
            detail: String::new(),
            pos: [range * 0.75, 0., 0.],
        };
        let next = [range * 1.5, 0., 0.];
        assert!(f.leg(f.origin, next, f.fuel).is_err());
        let (extra, a, b) = f.compare(&stop, next).unwrap();
        assert!(extra < 0.001 && a > f.reserve && b > f.reserve);
        assert!(f.compare(&stop, [range * 3., 0., 0.]).is_none());
        assert!(f.compare(&stop, [f64::NAN, 0., 0.]).is_none());
        f.fuel = f.reserve;
        assert!(f.compare(&stop, next).is_none());
    }

    #[test]
    fn projection_rechecks_detour_fuel_unknown_hops_and_missed_boost() {
        let mut f = flight();
        let mut route = [waypoint(10.), waypoint(20.)];
        assert!(f.projection(&route).contains("2 legs"));
        f.fuel = f.reserve;
        assert!(f.projection(&route).contains("insufficient"));
        f.fuel = 10.;
        f.origin = [-200., 0., 0.];
        route[0].neutron = true;
        assert!(f.projection(&route).contains("outside unboosted"));
        route[0].jumps = 3;
        assert!(f.projection(&route).contains("intermediate jumps unknown"));
        route[0].pos = None;
        assert!(f.projection(&route).contains("coordinates unavailable"));
    }

    #[test]
    fn live_loadout_comparison_rechecks_vehicle_heat_and_click_only_prefills() {
        let mut gs = GameState::default();
        let raw = r#"{"event":"Loadout","Ship":"krait_light","ShipID":7,"UnladenMass":400,
            "CargoCapacity":16,"FuelCapacity":{"Main":32,"Reserve":0.5},
            "Modules":[{"Slot":"FrameShiftDrive","Item":"int_hyperdrive_size5_class5","On":true,"Health":0.9},
            {"Slot":"Slot01","Item":"int_fuelscoop_size4_class5","On":true,"Health":1.0}]}"#;
        gs.fleet.on_loadout(&serde_json::from_str(raw).unwrap(), raw, Timestamp(20));
        gs.inventory.cargo.updated = Timestamp(21);
        gs.location.system_address = 1;
        gs.location.system = "Here".into();
        gs.location.star_pos = Some([0.; 3]);
        gs.journal_arrival_in_session = true;
        let sample = Some((10., Timestamp(22)));
        let mut target = waypoint(10.);
        target.scoopable = Some(true);
        let (burn, arrival, floor) = next_leg(&gs, sample, &target).unwrap();
        assert!(burn > 0. && (burn + arrival - 10.).abs() < 0.001 && floor == 3.2);
        gs.location.in_srv = true;
        assert!(next_leg(&gs, sample, &target).is_err());
        gs.location.in_srv = false;
        assert!(next_leg(&gs, None, &target).is_err());
        gs.inventory.cargo.updated = Timestamp(2);
        assert!(next_leg(&gs, sample, &target).is_err());
        gs.inventory.cargo.updated = Timestamp(21);
        let mut nav = NavUi::default();
        nav.set_planned(Some(PlannedRoute::new("Tour", String::new(), String::new(), vec![target])));
        nav.refill.sample = sample;
        nav.refill.overheating = Some(true);
        let mut screen = crate::interaction::Screen::new(680., 590.);
        let mut draw = |ui: &mut Ui| show(ui, &gs, &mut nav, None, false);
        screen.settle(&mut draw);
        screen.click("Compare route and refill detours", &mut draw);
        for _ in 0..10 { screen.frame(vec![], &mut draw); }
        screen.rect("Overheating reported");
        assert!(screen.find("Prepare refill detour").is_none());
        nav.refill.overheating = Some(false);
        let mut draw = |ui: &mut Ui| show(ui, &gs, &mut nav, None, false);
        screen.settle(&mut draw);
        screen.rect("Potential scoop star");
        screen.click("Prepare refill detour", &mut draw);
        assert_eq!(nav.to, "S10");
        assert!(nav.refill.preparing.is_some() && nav.autoplot.is_none() && !nav.job.busy());
        for replacement in ["", r#","Health":0"#, r#","Health":1.2"#] {
            let changed = raw.replace(r#","Health":0.9"#, replacement);
            gs.fleet.on_loadout(&serde_json::from_str(&changed).unwrap(), &changed, Timestamp(21));
            assert!(Flight::read(&gs, sample, 0.).is_err());
            let drive = gs.fleet.current().unwrap().module_in("FrameShiftDrive").unwrap();
            assert_eq!(drive.recorded_health, (replacement == r#","Health":0"#).then_some(0.));
        }
    }

    #[test]
    fn preparation_never_submits_or_replaces_an_itinerary() {
        let mut nav = NavUi::default();
        nav.set_planned(Some(PlannedRoute::new(
            "Exobiology",
            String::new(),
            String::new(),
            vec![waypoint(8.)],
        )));
        nav.exact.already_supercharged = true;
        nav.exact.use_injections = true;
        prepare(&mut nav, "Detour", "Refill", 3.2);
        assert_eq!(nav.from, "Detour");
        assert_eq!(nav.to, "Refill");
        assert_eq!(nav.exact.reserve, 3.2);
        assert!(!nav.exact.already_supercharged && !nav.exact.use_injections && !nav.exact.use_supercharge);
        assert!(nav.autoplot.is_none() && !nav.job.busy());
        assert_eq!(nav.planned.as_ref().unwrap().remaining()[0].system, "S8");
    }
}
