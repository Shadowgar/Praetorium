//! Mining lots are fungible. Protect the starting inventory and count only
//! post-approval refinery events. Inventory snapshots never mint progress.
use super::{
    Accepted, Evidence, Lifecycle, Outcome, Provenance, Task, commerce::Trade, journal::Observation,
};
use nexus_journal::{Event, Timestamp};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::objectives) struct Progress {
    pub(super) held: u64,
    pub(super) sold: u64,
    pub(super) gross: u64,
    pub(super) in_ring: bool,
    at_buyer: bool,
    lost: u64,
    latest: Timestamp,
    // Identical journal lines can recur at a new offset on replay.
    seen: Vec<[u8; 32]>,
}

const GAP: &str = "Check the hold and transaction history before resuming mining.";

impl Progress {
    fn resume(plan: &Accepted) -> Self {
        let receipt = |i: usize| plan.steps[i].evidence.last()?.observation.commerce;
        let sold = receipt(3).map_or(0, |r| r.tonnes);
        Self {
            held: receipt(1).map_or(0, |r| r.tonnes).saturating_sub(sold),
            sold,
            gross: receipt(3).map_or(0, |r| r.total),
            in_ring: receipt(0).is_some()
                && receipt(1).is_none_or(|_| plan.steps[1].completed_at.is_none()),
            at_buyer: receipt(2).is_some(),
            ..Default::default()
        }
    }

    pub(super) fn valid(&self, plan: &Accepted) -> bool {
        let Provenance::Trade { route } = &plan.choice.provenance else {
            return false;
        };
        if !route.mining
            || plan.steps.len() != 4
            || self.seen.len() > 64
            || self.sold > route.tonnes
            || self.held.checked_add(self.sold).is_none()
            || (self.gross == 0) != (self.sold == 0)
            || self.at_buyer && self.in_ring
        {
            return false;
        }
        let credit = (self.held + self.sold).min(route.tonnes);
        let saved = Self::resume(plan);
        saved.held.checked_add(saved.sold) == Some(credit)
            && (saved.sold == 0 || (saved.sold, saved.gross) == (self.sold, self.gross))
            && (self.sold == route.tonnes) == (plan.state == Lifecycle::Completed)
    }

    pub(super) fn line(&self) -> String {
        format!(
            "New extraction · {} t aboard · {} t lost or removed · {} t sold at buyer",
            self.held, self.lost, self.sold
        )
    }

    fn unique(&mut self, event: &Observation) -> Outcome<bool> {
        if event.at < self.latest {
            return Err(GAP.into());
        }
        if event.at != self.latest {
            self.latest = event.at;
            self.seen.clear();
        }
        if self.seen.contains(&event.cursor.digest) {
            return Ok(false);
        }
        if self.seen.len() >= 64 {
            return Err(GAP.into());
        }
        self.seen.push(event.cursor.digest);
        Ok(true)
    }
}

impl Accepted {
    pub(super) fn apply_extraction(&mut self, event: &Observation, route: &Trade) -> Outcome<()> {
        if !event.scoped {
            if event.unowned
                && (route.disrupts(event, Task::Acquire)
                    || matches!(event.event, Event::Docked(_) | Event::SupercruiseEntry(_)))
            {
                return Err(GAP.into());
            }
            return Ok(());
        }
        if event.cargo_uncertainty {
            return Err(GAP.into());
        }
        let mut p = self
            .extraction
            .clone()
            .unwrap_or_else(|| Progress::resume(self));
        let matches = |s: &str| nexus_galaxy::normalize_symbol(s) == route.symbol;
        let record = |plan: &mut Self, i: usize, evidence: Evidence, done: bool| {
            plan.steps[i].completed_at = done.then_some(evidence.at);
            plan.steps[i].evidence = vec![evidence];
        };
        let mut removed = 0;
        match &event.event {
            Event::SupercruiseExit(_) => {
                let arrival = route.evidence(event, Task::Pickup);
                p.in_ring = arrival.is_some();
                p.at_buyer = false;
                if let Some(arrival) = arrival
                    && self.steps[0].completed_at.is_none()
                {
                    record(self, 0, arrival, true);
                }
            }
            Event::FSDJump(_)
            | Event::CarrierJump(_)
            | Event::SupercruiseEntry(_)
            | Event::Undocked(_) => {
                p.in_ring = false;
                p.at_buyer = false;
            }
            Event::Docked(_) => {
                p.in_ring = false;
                let dock = route.evidence(event, Task::Deliver);
                p.at_buyer = dock.is_some();
                if let Some(dock) = dock
                    && self.steps[1].completed_at.is_some()
                    && self.steps[2].completed_at.is_none()
                {
                    record(self, 2, dock, true);
                }
            }
            Event::MiningRefined(item) if matches(&item.kind) => {
                if !p.unique(event)? {
                    return Ok(());
                }
                if !p.in_ring || self.steps[0].completed_at.is_none() {
                    return Err(GAP.into());
                }
                let mut e = route.evidence(event, Task::Acquire).ok_or(GAP)?;
                p.held = p.held.checked_add(1).ok_or(GAP)?;
                let credit = p.held.checked_add(p.sold).ok_or(GAP)?;
                if credit <= route.tonnes {
                    e.observation.commerce.as_mut().ok_or(GAP)?.tonnes = credit;
                    record(self, 1, e, credit == route.tonnes);
                }
            }
            Event::MarketSell(sale) if matches(&sale.kind) => {
                if !p.unique(event)? {
                    return Ok(());
                }
                let mut e = route.evidence(event, Task::Sell).ok_or(GAP)?;
                let r = e.observation.commerce.as_mut().ok_or(GAP)?;
                if !p.at_buyer || r.tonnes > p.held || r.tonnes > route.tonnes - p.sold {
                    return Err(GAP.into());
                }
                p.held -= r.tonnes;
                p.sold += r.tonnes;
                p.gross = p.gross.checked_add(r.total).ok_or(GAP)?;
                r.total = p.gross;
                r.tonnes = p.sold;
                if self.steps[2].completed_at.is_some() {
                    record(self, 3, e, p.sold == route.tonnes);
                    if p.sold == route.tonnes {
                        self.state = Lifecycle::Completed;
                    }
                }
            }
            Event::EjectCargo(item) if matches(&item.kind) && item.mission_id.is_none() => {
                if !p.unique(event)? {
                    return Ok(());
                }
                removed = item.count.filter(|n| *n > 0).ok_or(GAP)? as u64;
            }
            Event::Cargo(c) if c.vessel.eq_ignore_ascii_case("ship") => {
                let expected = i128::from(route.reserved) + i128::from(p.held);
                if let Some(items) = &c.inventory {
                    let actual = items
                        .iter()
                        .filter(|item| matches(&item.name))
                        .map(|item| i128::from(item.count))
                        .sum::<i128>();
                    if actual != expected {
                        return Err(GAP.into());
                    }
                } else if i128::from(c.count) < expected {
                    return Err(GAP.into());
                }
            }
            Event::CargoTransfer(c) if !c.transfers.is_empty() => {
                if !p.unique(event)? {
                    return Ok(());
                }
                for item in &c.transfers {
                    if item.kind.is_empty() {
                        return Err(GAP.into());
                    }
                    if !matches(&item.kind) {
                        continue;
                    }
                    if !item.direction.eq_ignore_ascii_case("ToCarrier") || item.count <= 0 {
                        return Err(GAP.into());
                    }
                    removed = removed.checked_add(item.count as u64).ok_or(GAP)?;
                }
            }
            _ if route.disrupts(event, Task::Acquire) => return Err(GAP.into()),
            _ => return Ok(()),
        }
        if removed > 0 {
            p.held = p.held.checked_sub(removed).ok_or(GAP)?;
            p.lost = p.lost.checked_add(removed).ok_or(GAP)?;
            let credit = p.held + p.sold;
            if credit < route.tonnes {
                for step in &mut self.steps[1..] {
                    step.completed_at = None;
                    if step.task == Task::Acquire && credit > 0 {
                        step.evidence
                            .last_mut()
                            .and_then(|e| e.observation.commerce.as_mut())
                            .ok_or(GAP)?
                            .tonnes = credit;
                    } else {
                        step.evidence.clear();
                    }
                }
            }
        }
        self.extraction = Some(p);
        Ok(())
    }
}
