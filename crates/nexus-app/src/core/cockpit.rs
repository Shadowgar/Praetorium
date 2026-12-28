//! A read-only projection of the existing watcher. No I/O, commands or UI.
//! Update while holding the model write lock. Project under the model read lock.
use super::{Model, SnapshotStatus, Timestamp};
use nexus_journal::companion::Status;
use nexus_model::GameState;
use std::sync::Arc;

pub(crate) const RECENT_SECONDS: i64 = 30;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Scope {
    source: u64,
    generation: u64,
    session: Timestamp,
    commander: String,
    ship: u64,
    since: Timestamp,
}

impl Scope {
    fn read(model: &Model) -> Option<Self> {
        let gs = model.active()?;
        Some(Self {
            source: model.source_generation(),
            generation: model.active_generation(),
            session: model.journal_session_start(),
            commander: model.verified_fid()?.to_owned(),
            ship: gs.fleet.current_ship_id?,
            since: gs.fleet.measurements.since,
        })
    }
}

#[derive(Clone, Debug)]
struct Sample {
    scope: Scope,
    status: Arc<Status>,
    received: Timestamp,
}

#[derive(Default, Debug, Clone)]
pub(crate) struct Tracker {
    sample: Option<Sample>,
    boundary: Timestamp,
    retired: Option<(u64, u64)>,
    interrupted: Option<&'static str>,
}

/// A retained observation is useful for inspection but cannot assert a current warning.
pub(crate) enum Source {
    Offline,
    Unavailable(&'static str),
    Reading {
        data: Arc<Status>,
        received: Timestamp,
        process: Option<bool>,
        retained: Option<&'static str>,
    },
    #[cfg(debug_assertions)]
    Fixture(Box<Status>),
}

fn vehicle(gs: &GameState) -> Option<&'static str> {
    let loc = &gs.location;
    if gs.at_main_menu || gs.game_stopped() {
        Some("Game closed or in menu")
    } else if loc.on_foot {
        Some("On foot")
    } else if loc.in_taxi {
        Some("Taxi passenger")
    } else if loc.multicrew {
        Some("Multicrew")
    } else if loc.in_srv {
        Some("In SRV")
    } else if loc.in_fighter {
        Some("In fighter")
    } else if !gs.in_own_main_ship() || gs.aboard().is_none() || gs.fleet.current().is_none() {
        Some("Main ship unverified")
    } else if !gs.journal_login_in_session || gs.cmdr.fid.is_empty() {
        Some("Session unverified")
    } else {
        None
    }
}

pub(crate) fn other_vehicle(st: &Status) -> Option<&'static str> {
    use nexus_journal::companion::ReportedVehicle::*;
    match st.reported_vehicle() {
        MainShip => None,
        OnFoot => Some("On foot"),
        Taxi => Some("Taxi passenger"),
        Multicrew => Some("Multicrew"),
        Srv => Some("In SRV"),
        Fighter => Some("In fighter"),
        Unknown => Some("Vehicle unverified"),
    }
}

fn eligible(gs: &GameState, st: &Status, start: Timestamp, now: Timestamp) -> bool {
    vehicle(gs).is_none()
        && other_vehicle(st).is_none()
        && !start.is_zero()
        && st.timestamp > start
        && st.timestamp > gs.fleet.measurements.since
        && st.timestamp > gs.last_event
        && st.timestamp <= now
}

impl Tracker {
    fn invalidate(&mut self, at: Timestamp, reason: &'static str) {
        if let Some(previous) = self.sample.take() {
            self.boundary = self.boundary.max(previous.status.timestamp);
        }
        self.boundary = self.boundary.max(at);
        self.interrupted = Some(reason);
    }

    pub(crate) fn process_ended(&mut self, model: &Model) {
        crate::cockpit_trace::record(|| "invalidate process ended".into());
        self.retired = Some((model.source_generation(), model.active_generation()));
        self.invalidate(Timestamp::default(), "Waiting for new login");
    }

    pub(super) fn journal(&mut self, model: &Model, name: &str, at: Timestamp) -> bool {
        // Even an out-and-back transition in one watcher batch must break continuity.
        if matches!(
            name,
            "LoadGame"
                | "Shutdown"
                | "Died"
                | "Resurrect"
                | "Embark"
                | "Disembark"
                | "Location"
                | "ShipyardNew"
                | "ShipyardSwap"
                | "ShipyardBuy"
                | "LaunchSRV"
                | "DockSRV"
                | "SRVDestroyed"
                | "LaunchFighter"
                | "DockFighter"
                | "FighterDestroyed"
                | "JoinACrew"
                | "QuitACrew"
                | "EndCrewSession"
                | "CrewMemberJoins"
                | "CrewMemberQuits"
                | "ChangeCrewRole"
                | "VehicleSwitch"
        ) || self.sample.as_ref().is_some_and(|s| {
            Scope::read(model).as_ref() != Some(&s.scope)
                || model.active().is_none_or(|gs| vehicle(gs).is_some())
        }) {
            self.invalidate(at, "Awaiting cockpit update");
            return true;
        } else if self
            .sample
            .as_ref()
            .is_some_and(|s| at >= s.status.timestamp)
        {
            self.interrupted = Some("Newer journal activity");
        }
        false
    }

    pub(super) fn unavailable(&mut self, feed: SnapshotStatus) {
        self.interrupted = Some(match feed {
            SnapshotStatus::Missing => "Status file missing",
            SnapshotStatus::Incomplete => "Incomplete update",
            SnapshotStatus::Stale => "Earlier update ignored",
            _ => "Unverified update",
        });
    }

    pub(super) fn observe(
        &mut self,
        model: &Model,
        st: &Arc<Status>,
        feed: SnapshotStatus,
        now: Timestamp,
    ) {
        let accepted = self.admit(model, st, feed, now);
        crate::cockpit_trace::status(
            st,
            feed,
            now,
            accepted,
            self.interrupted.unwrap_or("clear"),
            self.sample.is_some(),
            model.last_event,
        );
    }

    fn admit(
        &mut self,
        model: &Model,
        st: &Arc<Status>,
        feed: SnapshotStatus,
        now: Timestamp,
    ) -> bool {
        if st.timestamp > now || st.timestamp.is_zero() {
            self.unavailable(SnapshotStatus::Unknown);
            return false;
        }
        if self
            .sample
            .as_ref()
            .is_some_and(|s| st.timestamp < s.status.timestamp)
        {
            self.unavailable(SnapshotStatus::Stale);
            return false;
        }
        if let Some(reason) = other_vehicle(st) {
            self.invalidate(st.timestamp, reason);
            return false;
        }
        if feed != SnapshotStatus::Current {
            self.unavailable(feed);
            return false;
        }
        let Some(scope) = Scope::read(model) else {
            self.invalidate(st.timestamp, "Session unverified");
            return false;
        };
        // A repeated read after an unrelated journal event cannot verify a new
        // state. Preserve the original sample and receipt for historical display.
        if self.sample.as_ref().is_some_and(|s| s.scope == scope && s.status.timestamp == st.timestamp)
            && model.active().is_some_and(|gs| vehicle(gs).is_none()
                && st.timestamp > gs.fleet.measurements.since && st.timestamp <= gs.last_event)
            && st.timestamp > self.boundary && self.retired != Some((scope.source, scope.generation))
        {
            self.interrupted = Some("Newer journal activity");
            return false;
        }
        if st.timestamp <= self.boundary
            || self.retired == Some((scope.source, scope.generation))
            || model
                .active()
                .is_none_or(|gs| !eligible(gs, st, scope.session, now))
        {
            self.invalidate(st.timestamp, "Awaiting newer cockpit update");
            return false;
        }
        // Same-second rewrites can carry changed flags. Retain the original receipt
        // and any gap until a strictly later timestamp confirms recovery.
        let prior = self
            .sample
            .as_ref()
            .filter(|s| s.scope == scope && s.status.timestamp == st.timestamp);
        let received = prior.map_or(now, |s| s.received);
        if prior.is_none() {
            self.interrupted = None;
        }
        self.sample = Some(Sample {
            scope,
            status: st.clone(),
            received,
        });
        true
    }

    pub(crate) fn view(
        &self,
        model: &Model,
        live: bool,
        process: Option<bool>,
        now: Timestamp,
    ) -> Source {
        if !live {
            return Source::Offline;
        }
        let Some(gs) = model.active() else {
            return Source::Unavailable("No commander");
        };
        if let Some(reason) = vehicle(gs) {
            return Source::Unavailable(reason);
        }
        let Some(sample) = &self.sample else {
            return Source::Unavailable(self.interrupted.unwrap_or("No verified cockpit update"));
        };
        let st = &sample.status;
        if Scope::read(model).as_ref() != Some(&sample.scope)
            || st.timestamp > now
            || sample.received > now
        {
            return Source::Unavailable("Awaiting verified cockpit update");
        }
        let retained = self.interrupted.or_else(|| {
            if process == Some(false) {
                Some("Game process not detected")
            } else if now.0.saturating_sub(st.timestamp.0) > RECENT_SECONDS {
                Some("No recent update")
            } else {
                None
            }
        });
        Source::Reading {
            data: st.clone(),
            received: sample.received,
            process,
            retained,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nexus_journal::companion::{flags as f, flags2 as g};

    fn sample() -> GameState {
        let mut gs = GameState::default();
        gs.cmdr.fid = "synthetic".into();
        gs.journal_login_in_session = true;
        gs.fleet.current_ship_id = Some(7);
        gs.fleet
            .ships
            .insert(7, nexus_model::fleet::Ship::new(7, "krait_light"));
        gs.fleet.measurements.since = Timestamp(80);
        gs.last_event = Timestamp(90);
        gs.status = Some(Arc::new(Status {
            timestamp: Timestamp(100),
            flags: f::IN_MAIN_SHIP,
            flags2_reported: true,
            ..Default::default()
        }));
        gs
    }

    fn visible(gs: &GameState) -> bool {
        gs.status
            .as_ref()
            .is_some_and(|st| eligible(gs, st, Timestamp(70), Timestamp(100)))
    }

    #[test]
    fn fixed_dashboard_ownership() {
        let mut gs = sample();
        assert!(visible(&gs));
        for bit in [
            g::ON_FOOT,
            g::IN_TAXI,
            g::IN_MULTICREW,
            g::TELEPRESENCE_MULTICREW,
            g::PHYSICAL_MULTICREW,
            g::ON_FOOT_IN_STATION,
        ] {
            Arc::make_mut(gs.status.as_mut().unwrap()).flags2 = bit;
            assert!(!visible(&gs));
        }
        for flag in [
            0,
            f::IN_MAIN_SHIP | f::IN_SRV,
            f::IN_MAIN_SHIP | f::IN_FIGHTER,
        ] {
            let mut other = sample();
            Arc::make_mut(other.status.as_mut().unwrap()).flags = flag;
            assert!(!visible(&other));
        }
        let cases: &[fn(&mut GameState)] = &[
            |g| Arc::make_mut(g.status.as_mut().unwrap()).flags2_reported = false,
            |g| g.status = None,
            |g| g.cmdr.fid.clear(),
            |g| g.journal_login_in_session = false,
            |g| g.game_closed = true,
            |g| g.at_main_menu = true,
            |g| g.location.in_srv = true,
            |g| g.location.in_fighter = true,
            |g| g.location.on_foot = true,
            |g| g.location.in_taxi = true,
            |g| g.location.multicrew = true,
            |g| g.fleet.left_at = Some(Default::default()),
            |g| g.fleet.current_ship_id = None,
            |g| g.fleet.measurements.since = Timestamp(100),
            |g| g.last_event = Timestamp(100),
            |g| g.last_event = Timestamp(101),
        ];
        for change in cases {
            let mut other = sample();
            change(&mut other);
            assert!(!visible(&other));
        }
    }

    fn setup() -> (Model, Tracker, Arc<Status>) {
        let mut model = Model::default();
        model.set_source_generation(1);
        model.begin_journal_session(Timestamp(70));
        let gs = sample();
        let st = gs.status.clone().unwrap();
        model.commanders.insert("synthetic".into(), gs);
        model.active = Some("synthetic".into());
        let mut tracker = Tracker::default();
        tracker.observe(&model, &st, SnapshotStatus::Current, Timestamp(101));
        (model, tracker, st)
    }

    fn view(t: &Tracker, m: &Model, now: i64) -> Source {
        t.view(m, true, Some(true), Timestamp(now))
    }

    #[test]
    fn fixed_dashboard_snapshot_age() {
        let (model, mut t, st) = setup();
        assert!(matches!(view(&t, &model, 99), Source::Unavailable(_)));
        assert!(matches!(
            view(&t, &model, 130),
            Source::Reading { retained: None, .. }
        ));
        assert!(matches!(
            view(&t, &model, 131),
            Source::Reading {
                retained: Some(_),
                ..
            }
        ));
        t.observe(&model, &st, SnapshotStatus::Current, Timestamp(170));
        assert!(matches!(
            view(&t, &model, 170),
            Source::Reading {
                retained: Some(_),
                received: Timestamp(101),
                ..
            }
        ));
        assert!(matches!(
            t.view(&model, false, None, Timestamp(110)),
            Source::Offline
        ));
        assert!(matches!(
            t.view(&model, true, Some(false), Timestamp(110)),
            Source::Reading {
                retained: Some(_),
                ..
            }
        ));
        for start in [0, 100, 101] {
            assert!(!eligible(
                model.active().unwrap(),
                &st,
                Timestamp(start),
                Timestamp(110)
            ));
        }
    }

    #[test]
    fn fixed_dashboard_continuity() {
        let (mut m, mut t, mut st) = setup();
        m.active_mut().unwrap().last_event = Timestamp(104);
        t.journal(&m, "ReceiveText", Timestamp(104));
        t.observe(&m, &st, SnapshotStatus::Current, Timestamp(105));
        assert!(matches!(
            view(&t, &m, 105),
            Source::Reading {
                retained: Some(_),
                ..
            }
        ));
        t.observe(&m, &st, SnapshotStatus::Stale, Timestamp(105));
        assert!(matches!(
            view(&t, &m, 105),
            Source::Reading {
                retained: Some(_),
                ..
            }
        ));
        Arc::make_mut(&mut st).timestamp = Timestamp(106);
        t.observe(&m, &st, SnapshotStatus::Current, Timestamp(106));
        assert!(matches!(
            view(&t, &m, 106),
            Source::Reading { retained: None, .. }
        ));
        for event in [
            "Shutdown",
            "LaunchSRV",
            "DockSRV",
            "ShipyardSwap",
            "Embark",
            "QuitACrew",
            "Died",
            "LaunchFighter",
            "Location",
        ] {
            let mut tracker = t.clone();
            tracker.journal(&m, event, Timestamp(107));
            assert!(matches!(view(&tracker, &m, 108), Source::Unavailable(_)));
            tracker.observe(&m, &st, SnapshotStatus::Current, Timestamp(108));
            assert!(matches!(view(&tracker, &m, 108), Source::Unavailable(_)));
        }
        t.process_ended(&m);
        t.observe(&m, &st, SnapshotStatus::Current, Timestamp(108));
        assert!(matches!(view(&t, &m, 108), Source::Unavailable(_)));
    }

    #[test]
    fn fixed_dashboard_rejects_rebound_scope() {
        let (m, t, _) = setup();
        let cases: &[fn(&mut Model)] = &[
            |m| m.set_source_generation(2),
            |m| m.active_mut().unwrap().cmdr.fid = "other".into(),
            |m| m.begin_journal_session(Timestamp(75)),
            |m| m.active_mut().unwrap().fleet.current_ship_id = Some(11),
            |m| m.active_mut().unwrap().fleet.measurements.since = Timestamp(101),
            |m| m.active_mut().unwrap().game_closed = true,
            |m| m.active_mut().unwrap().at_main_menu = true,
            |m| m.active_mut().unwrap().location.in_fighter = true,
        ];
        for change in cases {
            let mut other = m.clone();
            change(&mut other);
            assert!(matches!(view(&t, &other, 120), Source::Unavailable(_)));
        }
    }

    #[test]
    fn fixed_dashboard_feed_recovery() {
        let (m, mut t, mut st) = setup();
        for problem in [
            SnapshotStatus::Missing,
            SnapshotStatus::Incomplete,
            SnapshotStatus::Unknown,
            SnapshotStatus::Stale,
        ] {
            t.unavailable(problem);
            t.observe(&m, &st, SnapshotStatus::Current, Timestamp(102));
            assert!(matches!(
                view(&t, &m, 103),
                Source::Reading {
                    retained: Some(_),
                    ..
                }
            ));
        }
        for ts in [0, 98, 199] {
            Arc::make_mut(&mut st).timestamp = Timestamp(ts);
            t.observe(&m, &st, SnapshotStatus::Current, Timestamp(105));
            assert!(
                matches!(view(&t,&m,105),Source::Reading{data,retained:Some(_),..} if data.timestamp==Timestamp(100))
            );
        }
        Arc::make_mut(&mut st).timestamp = Timestamp(106);
        t.observe(&m, &st, SnapshotStatus::Current, Timestamp(106));
        assert!(matches!(
            view(&t, &m, 106),
            Source::Reading { retained: None, .. }
        ));
        Arc::make_mut(&mut st).flags2 = g::IN_TAXI;
        t.observe(&m, &st, SnapshotStatus::Current, Timestamp(106));
        assert!(matches!(view(&t, &m, 106), Source::Unavailable(_)));
        Arc::make_mut(&mut st).flags2 = 0;
        t.observe(&m, &st, SnapshotStatus::Current, Timestamp(107));
        assert!(matches!(view(&t, &m, 107), Source::Unavailable(_)));
    }
}
