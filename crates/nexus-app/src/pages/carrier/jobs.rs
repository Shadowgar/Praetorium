//! Commander-entered hauler offers. Nothing here contacts a provider or changes an order.
use super::{CarrierAction, GameState, Timestamp, Ui};
use crate::widgets::credits;
use std::cmp::Reverse;

#[derive(Clone, Default)]
struct Job {
    carrier: String,
    system: String,
    station: String,
    good: String,
    unload: bool,
    tonnes: i64,
    hold: i64,
    incentive: i64,
    minutes: i64,
    distance: i64,
    known_distance: bool,
    pads: bool,
    access: bool,
    reported: Timestamp,
    lifetime: i64,
    closed: bool,
}

impl Job {
    fn complete(&self) -> bool {
        [&self.carrier, &self.system, &self.station, &self.good]
            .iter()
            .all(|s| !s.trim().is_empty())
            && [
                self.tonnes,
                self.hold,
                self.incentive,
                self.minutes,
                self.lifetime,
            ]
            .into_iter()
            .all(|n| n > 0)
    }

    fn status(&self, now: Timestamp) -> &'static str {
        if self.closed {
            return "Closed";
        }
        let age = now.secs_since(self.reported);
        if age < 0 || age >= self.lifetime * 60 {
            return "Stale";
        }
        if !self.pads || !self.access || !self.known_distance {
            return "Checks pending";
        }
        "Within review window"
    }

    fn trips(&self) -> i64 {
        (self.tonnes + self.hold - 1) / self.hold
    }
    fn gross(&self) -> i64 {
        self.tonnes * self.incentive
    }
    fn rate(&self) -> i64 {
        self.gross() * 60 / (self.trips() * self.minutes)
    }

    fn rank(&self, now: Timestamp) -> (u8, Reverse<i64>, i64, Reverse<Timestamp>) {
        let group = match self.status(now) {
            "Closed" => 3,
            "Stale" => 2,
            "Checks pending" => 1,
            _ => 0,
        };
        (
            group,
            Reverse(self.rate()),
            if self.known_distance {
                self.distance
            } else {
                i64::MAX
            },
            Reverse(self.reported),
        )
    }
}

#[derive(Clone, Default)]
struct Campaign {
    name: String,
    role: String,
    good: String,
    fallback: String,
    delay: i64,
    duration: i64,
    target: i64,
    delivered: i64,
    starts: Option<Timestamp>,
    paused: bool,
    closed: Option<Timestamp>,
    reviewed: Option<Timestamp>,
}

impl Campaign {
    fn status(&self, now: Timestamp) -> &'static str {
        let Some(start) = self.starts else {
            return "Draft";
        };
        if self.closed.is_some() {
            return "Closed";
        }
        if self.delivered >= self.target {
            return "Target reached";
        }
        if self.paused {
            return "On hold";
        }
        if now < start {
            return "Planned";
        }
        if now.0 >= start.0 + 60 * self.duration {
            return "Window elapsed";
        }
        "Inside planned window"
    }

    fn panel(&mut self, ui: &mut Ui, now: Timestamp) {
        use super::bulk::number;
        ui.collapsing("Community campaign · personal milestones", |ui| {
            ui.small("Session only. This tracks your own plan. Confirm event status with the organizer. No registration or shared progress.");
            if self.starts.is_none() {
                entry(ui, "Event", &mut self.name);
                entry(ui, "Your role", &mut self.role);
                entry(ui, "Commodity", &mut self.good);
                entry(ui, "Fallback if delayed or closed", &mut self.fallback);
                number(ui, "Start in minutes", &mut self.delay, 43200);
                number(ui, "Window in minutes", &mut self.duration, 43200);
                number(ui, "Personal goal in tonnes", &mut self.target, 1_000_000);
                let ready = self.target > 0 && self.duration > 0
                    && [&self.name,&self.role,&self.good,&self.fallback].iter().all(|s| !s.trim().is_empty());
                if ui.add_enabled(ready,egui::Button::new("Start local plan")).clicked() {
                    self.starts = Some(Timestamp(now.0 + 60 * self.delay));
                }
                return;
            }
            let start = self.starts.unwrap();
            let end = Timestamp(start.0 + 60 * self.duration);
            ui.strong(format!("{} · {} · {}", self.name,self.role,self.status(now)));
            ui.label(format!("{} to {}",start.to_iso(),end.to_iso()));
            ui.label(format!("Fallback · {}",self.fallback));
            if let Some(t) = self.reviewed {
                ui.label(format!("Organizer status last checked manually {}",t.to_iso()));
            } else { ui.label("Organizer status unchecked"); }
            if let Some(t) = self.closed {
                ui.label(format!("Closed locally {}",t.to_iso()));
                if ui.button("Clear closed plan").clicked() { *self = Self::default(); return; }
            } else {
                number(ui, "Delivered tonnes so far", &mut self.delivered, self.target);
                ui.horizontal_wrapped(|ui| {
                    if ui.button("I checked event status").clicked() { self.reviewed = Some(now); }
                    if ui.button(if self.paused { "Resume plan" } else { "Put on hold" }).clicked() {
                        self.paused = !self.paused;
                    }
                    if ui.button("Close plan").clicked() { self.closed = Some(now); }
                });
            }
            ui.label(format!("{} · {} of {} t reported · {} t left",self.good,self.delivered,self.target,self.target-self.delivered));
        });
    }
}

#[test]
fn manual_campaign_retains_progress_through_pause_expiry_and_closure() {
    let mut c = Campaign {
        starts: Some(Timestamp(100)),
        duration: 10,
        delivered: 4,
        target: 5,
        ..Default::default()
    };
    assert_eq!(c.status(Timestamp(99)), "Planned");
    assert_eq!(c.status(Timestamp(100)), "Inside planned window");
    c.paused = true;
    assert_eq!(c.status(Timestamp(200)), "On hold");
    c.paused = false;
    assert_eq!(c.status(Timestamp(700)), "Window elapsed");
    c.delivered = 5;
    assert_eq!(c.status(Timestamp(710)), "Target reached");
    c.closed = Some(Timestamp(715));
    assert_eq!(c.status(Timestamp(720)), "Closed");
    assert_eq!(c.delivered, 5);
}

#[derive(Clone, Default)]
struct Board {
    draft: Job,
    age: i64,
    offers: Vec<Job>,
    editing: Option<usize>,
    saved: Option<(Job, i64)>,
    campaign: Campaign,
}

fn entry(ui: &mut Ui, label: &str, value: &mut String) {
    ui.horizontal_wrapped(|ui| {
        ui.label(label);
        ui.add(
            egui::TextEdit::singleline(value)
                .desired_width(190.)
                .char_limit(96),
        );
    });
}

pub(super) fn panel(ui: &mut Ui, gs: &GameState, now: Timestamp) -> Option<CarrierAction> {
    let id = ui.id().with((
        "hauler-board",
        &gs.cmdr.fid,
        &gs.cmdr.name,
        gs.session.start.0,
    ));
    let mut board = ui.data(|d| d.get_temp::<Board>(id)).unwrap_or_default();
    let mut action = None;
    ui.push_id(id, |ui| ui.collapsing("Hauler jobs · manual comparison", |ui| {
        ui.hyperlink_to("Pilots Trade Network", "https://pilotstradenetwork.com");
        ui.small("Temporary session notes. Check the original post for changes. No live feed or order confirmation.");
        board.campaign.panel(ui, now);
        ui.collapsing(if board.editing.is_some() { "Update job" } else { "Add job" }, |ui| {
            let d = &mut board.draft;
            ui.horizontal_wrapped(|ui| {
                ui.selectable_value(&mut d.unload, false, "Load carrier");
                ui.selectable_value(&mut d.unload, true, "Unload carrier");
            });
            entry(ui, "Carrier callsign", &mut d.carrier);
            entry(ui, "System", &mut d.system);
            entry(ui, "Station", &mut d.station);
            entry(ui, "Commodity", &mut d.good);
            use super::bulk::number;
            number(ui,"Tonnes available", &mut d.tonnes,1_000_000);
            number(ui,"Payload · t", &mut d.hold,1_000_000);
            number(ui,"Incentive · Cr/t", &mut d.incentive,1_000_000_000);
            number(ui,"Minutes per round trip", &mut d.minutes,10000);
            if board.editing.is_none() {
                number(ui,"Post age · min", &mut board.age,525600);
            } else {
                ui.label(format!("Original report · {}", d.reported.to_local_string("%d %b %H:%M")));
                if ui.button("I rechecked this post now").clicked() { d.reported = now; d.closed = false; }
            }
            number(ui,"Review after post age · min", &mut d.lifetime,525600);
            ui.checkbox(&mut d.known_distance,"Distance checked");
            if d.known_distance { number(ui,"Approach distance · ly", &mut d.distance,200000); }
            ui.checkbox(&mut d.pads,"Pads fit at both ends");
            ui.checkbox(&mut d.access,"Docking access checked");
            if ui.add_enabled(d.complete(), egui::Button::new(if board.editing.is_some() { "Save changes" } else { "Add to comparison" })).clicked() {
                if let Some(i) = board.editing.take() {
                    board.offers[i] = std::mem::take(d);
                    (*d, board.age) = board.saved.take().unwrap_or_default();
                } else {
                    d.reported = Timestamp(now.0 - board.age*60);
                    board.offers.push(std::mem::take(d));
                    board.age = 0;
                }
            }
        });
        if board.editing.is_some() && ui.button("Cancel edit").clicked() {
            board.editing = None;
            (board.draft, board.age) = board.saved.take().unwrap_or_default();
        }
        if board.offers.is_empty() { return; }
        ui.small("Checked jobs first, then gross per hour, distance and freshness. Assumes all listed tonnes remain available. Approach time and costs excluded.");
        let mut order: Vec<_> = (0..board.offers.len()).collect();
        order.sort_by_key(|&i| board.offers[i].rank(now));
        let mut remove = None;
        for i in order {
            let job = &mut board.offers[i];
            ui.push_id(i, |ui| {
                ui.separator();
                let status = job.status(now);
                let direction = if job.unload { "Unload" } else { "Load" };
                ui.strong(format!("{status} · {direction} {} · {}",job.carrier,job.good));
                let dist = if job.known_distance { format!("{} ly",job.distance) } else { "Distance unknown".into() };
                ui.label(format!("{} · {} · {dist} · post {}", job.system,job.station,job.reported.to_local_string("%d %b %H:%M")));
                ui.label(format!("{} t · {} trips × {} min · {}/t",job.tonnes,job.trips(),job.minutes,credits(job.incentive)));
                ui.label(format!("{} gross · {}/h",credits(job.gross()),credits(job.rate())));
                if !job.pads { ui.small("Pad fit unverified"); }
                if !job.access { ui.small("Docking access unverified"); }
                ui.horizontal_wrapped(|ui| {
                    if status == "Within review window" && ui.button("Review destination").clicked() {
                        action = Some(CarrierAction::Review(job.system.trim().to_owned()));
                    }
                    if board.editing.is_none() && !job.closed && ui.button("Mark closed").clicked() { job.closed = true; }
                    if board.editing.is_none() && ui.button("Edit").clicked() {
                        board.saved = Some((std::mem::replace(&mut board.draft, job.clone()), board.age));
                        board.editing = Some(i);
                    }
                    if board.editing.is_none() && ui.button("Remove").clicked() { remove = Some(i); }
                });
            });
        }
        if let Some(i) = remove { board.offers.remove(i); }
    }));
    ui.data_mut(|d| d.insert_temp(id, board));
    action
}

#[test]
fn manual_haul_comparison_counts_partial_trip_and_demotes_stale_jobs() {
    let now = Timestamp(600);
    let mut j = Job {
        tonnes: 201,
        hold: 100,
        minutes: 10,
        incentive: 500,
        reported: Timestamp(60),
        lifetime: 10,
        pads: true,
        access: true,
        known_distance: true,
        ..Default::default()
    };
    assert_eq!((j.trips(), j.gross(), j.rate()), (3, 100500, 201000));
    let checked = j.rank(now);
    j.access = false;
    assert!(j.rank(now) > checked);
    assert_eq!(j.status(Timestamp(660)), "Stale");
    j.closed = true;
    assert_eq!(j.status(now), "Closed");
}
