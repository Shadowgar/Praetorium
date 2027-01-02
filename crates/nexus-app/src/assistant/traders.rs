//! Bounded local station lookup for a single native engineering exchange.
use super::AssistantService;
use crate::{ai_tools::engineering::pad_fits, objectives::assessment::AssessmentEvidence};
use nexus_galaxy::{GalaxyDb, MaterialTrader, ReadBudget, StationQuery};
use nexus_journal::Timestamp;
use std::{
    sync::mpsc::{Receiver, TryRecvError, channel},
    time::{Duration, Instant},
};

#[derive(PartialEq)]
pub(super) struct Origin {
    address: u64,
    pos: [f64; 3],
    ship: u64,
    pad: char,
    loadout: Timestamp,
}
impl Origin {
    fn capture(ev: AssessmentEvidence<'_>) -> Option<Self> {
        let gs = ev.game()?;
        let ship = ev.mapping_ship()?;
        if !ev.verified_arrival() || gs.fleet.measurements.pending_craft.is_some() {
            return None;
        }
        Some(Self {
            address: gs.location.system_address,
            pos: gs
                .location
                .star_pos
                .filter(|p| p.iter().all(|x| x.is_finite()))?,
            ship: ship.id,
            pad: nexus_data::ships::known_pad_size(&ship.ship_type)?,
            loadout: ship.loadout_ts,
        })
    }
}

pub(super) enum Lookup {
    Start,
    Pending(Origin, Receiver<String>),
}

impl AssistantService {
    pub(crate) fn poll_traders(
        &mut self,
        ev: AssessmentEvidence<'_>,
        db: Option<&GalaxyDb>,
        rt: &tokio::runtime::Handle,
        ctx: &egui::Context,
    ) {
        let Some(task) = self.traders.take() else {
            return;
        };
        let Some(origin) = Origin::capture(ev) else {
            return;
        };
        let result = match task {
            Lookup::Start => {
                let Some(db) = db.cloned() else { return };
                let (tx, rx) = channel();
                let ctx = ctx.clone();
                let (pos, pad) = (origin.pos, origin.pad);
                rt.spawn_blocking(move || {
                    let budget = ReadBudget::new(
                        5000,
                        Default::default(),
                        Instant::now() + Duration::from_secs(3),
                    );
                    let answer = budget.run(|| nearby(&db, pos, pad));
                    let _ = tx.send(answer);
                    ctx.request_repaint();
                });
                self.traders = Some(Lookup::Pending(origin, rx));
                return;
            }
            Lookup::Pending(sent, rx) if sent == origin => match rx.try_recv() {
                Ok(text) => text,
                Err(TryRecvError::Empty) => {
                    self.traders = Some(Lookup::Pending(sent, rx));
                    return;
                }
                Err(TryRecvError::Disconnected) => return,
            },
            _ => return,
        };
        if let Some(exchange) = self.exchanges.last_mut()
            && let Some(Ok(answer)) = &mut exchange.answer
        {
            answer.push_str(&result);
            exchange.presentation = Default::default();
        }
    }
}

fn nearby(db: &GalaxyDb, origin: [f64; 3], pad: char) -> String {
    let mut report = String::from(
        "\nLocal trader candidates within 100 ly, nearest per family. Economy inference only. Check access and services in game.",
    );
    for (family, kind) in [
        ("Manufactured", MaterialTrader::Manufactured),
        ("Raw", MaterialTrader::Raw),
        ("Encoded", MaterialTrader::Encoded),
    ] {
        let query = StationQuery {
            origin,
            material_trader: Some(kind),
            max_distance_ly: Some(100.),
            min_pad: Some(pad),
            include_carriers: false,
            limit: 8,
            ..Default::default()
        };
        let Some(hit) = db.stations_near(&query).ok().and_then(|hits| {
            hits.into_iter().find(|h| {
                !h.station.is_odyssey_settlement
                    && pad_fits(Some(pad), h.station.max_pad) == Some(true)
            })
        }) else {
            report.push_str(&format!(
                "\n{family} - no verified candidate in this lookup."
            ));
            continue;
        };
        let s = hit.station;
        let age = Timestamp::now().0.saturating_sub(s.updated_unix);
        let freshness = if s.updated_unix <= 0 || age < 0 {
            "age unknown".into()
        } else if age > 86400 * 30 {
            "older than 30 days".into()
        } else {
            format!("{} h old", age / 3600)
        };
        let approach = s
            .dist_ls
            .map_or("approach unknown".into(), |d| format!("{d:.0} ls"));
        report.push_str(&format!(
            "\n{family} - {} / {}, {:.1} ly, {approach}, pad {}, {freshness}",
            s.name,
            s.system,
            hit.distance_ly,
            s.max_pad.unwrap_or('?')
        ));
    }
    report
}
