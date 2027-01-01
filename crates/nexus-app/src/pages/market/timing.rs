//! Optional route comparison using explicit pilot estimates, separate from the market quote.
use super::{
    GameState, MarketPrefs, RunPlan, TradeRoute, Ui, pin_route, route_pins_full, route_unpinned,
};
use crate::widgets::credits;
use nexus_model::location::distance;

#[derive(Default)]
pub(super) struct Timing {
    empty: f64,
    loaded: f64,
    jump_secs: u32,
    cruise_secs: u32,
    dock_secs: u32,
    handling_secs: u32,
    return_home: bool,
    budget: u32,
    jump_cost: i64,
    other: i64,
    by_total: bool,
}

#[derive(Default, Debug)]
struct Trip {
    empty: u32,
    loaded: u32,
    stops: u32,
}

#[derive(Debug)]
struct Score {
    seconds: u64,
    net: i64,
    rate: f64,
    within: bool,
}

impl Trip {
    fn leg(&mut self, ly: f64, carrying: bool, t: &Timing) -> Option<()> {
        let range = if carrying { t.loaded } else { t.empty };
        if !(ly >= 0. && ly.is_finite() && range > 0. && range.is_finite()) {
            return None;
        }
        let n = (ly / range).ceil();
        if n > f64::from(u32::MAX) {
            return None;
        }
        let total = if carrying {
            &mut self.loaded
        } else {
            &mut self.empty
        };
        *total = total.checked_add(n as u32)?;
        Some(())
    }

    fn score(&self, margin: i64, t: &Timing) -> Option<Score> {
        if t.jump_secs == 0 || t.cruise_secs == 0 || t.dock_secs == 0 || t.handling_secs == 0 {
            return None;
        }
        let jumps = u64::from(self.empty) + u64::from(self.loaded);
        let seconds = jumps * u64::from(t.jump_secs)
            + u64::from(self.stops) * u64::from(t.cruise_secs + t.dock_secs + t.handling_secs);
        if seconds == 0 {
            return None;
        }
        let net = margin
            .checked_sub(t.other)?
            .checked_sub(t.jump_cost.checked_mul(jumps as i64)?)?;
        Some(Score {
            seconds,
            net,
            rate: net as f64 * 3600. / seconds as f64,
            within: t.budget == 0 || seconds <= 60 * u64::from(t.budget),
        })
    }
}

fn input(ui: &mut Ui, label: &str, value: &mut u32) {
    ui.horizontal_wrapped(|ui| {
        ui.label(label);
        ui.add(egui::DragValue::new(value).range(0..=86400));
    });
}

impl Timing {
    fn controls(&mut self, ui: &mut Ui) -> bool {
        ui.small("Manual assumptions · straight-line jump estimates exclude detours, fuel stops and queue delays. Enter seconds per stop for cruise, docking and handling.");
        for (label, range) in [
            ("Empty range", &mut self.empty),
            ("Loaded range", &mut self.loaded),
        ] {
            ui.horizontal_wrapped(|ui| {
                ui.label(label);
                ui.add(
                    egui::DragValue::new(range)
                        .range(0.0..=500.)
                        .speed(0.1)
                        .suffix(" ly"),
                );
            });
        }
        input(ui, "Seconds per jump", &mut self.jump_secs);
        input(ui, "Approach / supercruise", &mut self.cruise_secs);
        input(ui, "Dock and launch", &mut self.dock_secs);
        input(ui, "Load or sell", &mut self.handling_secs);
        input(ui, "Available minutes · 0 unlimited", &mut self.budget);
        for (label, value) in [
            ("Cost per jump", &mut self.jump_cost),
            ("Other trip costs", &mut self.other),
        ] {
            ui.horizontal_wrapped(|ui| {
                ui.label(label);
                ui.add(
                    egui::DragValue::new(value)
                        .range(0..=1_000_000_000)
                        .suffix(" Cr"),
                );
            });
        }
        ui.checkbox(&mut self.return_home, "Include return to starting system");
        if self.empty <= 0.
            || self.loaded <= 0.
            || [
                self.jump_secs,
                self.cruise_secs,
                self.dock_secs,
                self.handling_secs,
            ]
            .contains(&0)
        {
            ui.small("Set both ranges and all four times to compare. Zero costs are excluded.");
            return false;
        }
        true
    }

    fn route(&self, r: &TradeRoute, origin: [f64; 3]) -> Option<(Trip, Score)> {
        let mut trip = Trip {
            stops: 2,
            ..Default::default()
        };
        trip.leg(distance(origin, r.from.pos), false, self)?;
        trip.leg(r.hop_ly, true, self)?;
        if self.return_home {
            trip.leg(distance(r.to.pos, origin), false, self)?;
        }
        let score = trip.score(r.total_profit, self)?;
        Some((trip, score))
    }

    pub(super) fn compare(
        &mut self,
        ui: &mut Ui,
        list: &[TradeRoute],
        origin: [f64; 3],
        prefs: &mut MarketPrefs,
    ) {
        if list.is_empty() {
            return;
        }
        ui.collapsing("Compare time and net earnings", |ui| {
            if !self.controls(ui) { return; }
            ui.horizontal_wrapped(|ui| {
                ui.selectable_value(&mut self.by_total,false,"Net per hour");
                ui.selectable_value(&mut self.by_total,true,"Trip net");
            });
            ui.small("Ranks the returned market results only. Assumes an empty approach, one loaded hop and two station stops. Check available space and funds.");
            let mut rows = list.iter().filter_map(|r| self.route(r,origin).map(|(trip,score)| (r,trip,score))).collect::<Vec<_>>();
            let valid = rows.len();
            rows.retain(|(_,_,s)| s.within);
            ui.label(format!("{} within budget · {} over · {} unverified", rows.len(), valid-rows.len(), list.len()-valid));
            rows.sort_by(|a,b| if self.by_total { b.2.net.cmp(&a.2.net) } else { b.2.rate.total_cmp(&a.2.rate) });
            for (i,(r,trip,score)) in rows.iter().take(10).enumerate() {
                ui.push_id(i, |ui| {
                    ui.separator();
                    ui.strong(format!("{} · {} t · {} → {}", r.commodity_name,r.units,r.from.station,r.to.station));
                    ui.label(format!("{} → {}",r.from.system,r.to.system));
                    reading(ui,trip,score);
                    let label = if route_unpinned(prefs,r)==0 { "Unpin both ends" } else { "Pin both ends" };
                    if ui.add_enabled(!route_pins_full(prefs,r),egui::Button::new(label)).clicked() { pin_route(prefs,r); }
                });
            }
        });
    }

    pub(super) fn run(&mut self, ui: &mut Ui, plan: &RunPlan, origin: [f64; 3], gs: &GameState) {
        ui.collapsing("Run time and operating costs", |ui| {
            if !self.controls(ui) { return; }
            let mut cargo = gs.inventory.cargo.total();
            let mut trip = Trip::default();
            for stop in &plan.stops {
                if stop.leg_ly.and_then(|d| trip.leg(d,cargo>0,self)).is_none() {
                    ui.label("Missing leg distance · time and rate unverified"); return;
                }
                trip.stops += 1;
                cargo += stop.buys.iter().map(|a| a.1).sum::<i64>();
                cargo -= stop.sells.iter().map(|a| a.1).sum::<i64>();
                if cargo < 0 { ui.label("Cargo balance unverified"); return; }
            }
            if self.return_home && plan.stops.last().and_then(|s| s.place.pos)
                .and_then(|pos| trip.leg(distance(pos,origin),cargo>0,self)).is_none() {
                ui.label("Return distance unknown"); return;
            }
            if let Some(score) = trip.score(plan.purchase_margin(),self) {
                reading(ui,&trip,&score);
                if !score.within { ui.colored_label(crate::theme::pal::warn(),"Exceeds your time budget"); }
                ui.small("Purchase margin less entered costs. Gross receipts from existing holdings are excluded.");
            }
        });
    }
}

fn reading(ui: &mut Ui, t: &Trip, score: &Score) {
    ui.label(format!(
        "{} empty + {} loaded jumps · {:.1} min · {} net · {:.0} Cr/h",
        t.empty,
        t.loaded,
        score.seconds as f64 / 60.,
        credits(score.net),
        score.rate
    ));
}

#[test]
fn trade_timing_uses_separate_ranges_costs_and_exact_budget() {
    let mut t = Timing {
        empty: 40.,
        loaded: 20.,
        jump_secs: 60,
        cruise_secs: 30,
        dock_secs: 20,
        handling_secs: 10,
        jump_cost: 10,
        other: 20,
        budget: 7,
        ..Default::default()
    };
    let mut trip = Trip {
        stops: 2,
        ..Default::default()
    };
    trip.leg(40., false, &t).unwrap();
    trip.leg(41., true, &t).unwrap();
    trip.leg(10., false, &t).unwrap();
    let s = trip.score(770, &t).unwrap();
    assert_eq!(
        (s.net, s.seconds, s.rate, s.within),
        (700, 420, 6000., true)
    );
    t.budget = 6;
    assert!(!trip.score(770, &t).unwrap().within);
    assert!(trip.leg(f64::NAN, true, &t).is_none());
    t.jump_secs = 0;
    assert!(trip.score(770, &t).is_none());
}
