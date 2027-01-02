//! System colonisation: construction depots and claims.
//!
//! The game writes a depot's snapshot (`ColonisationConstructionDepot`) only while you're docked there, so every
//! figure here is from your last visit. The journal doesn't say whose project a depot is: a depot counts as yours
//! when you claimed its system or delivered to it (see [`Involvement`]).

use crate::location::StationInfo;
use nexus_journal::events as ev;
use nexus_journal::Timestamp;
use std::collections::BTreeMap;

/// A depot not updated for this long is out of date: a colonisation ship has four weeks to be finished, so one
/// last seen this long ago has been finished or has expired by now.
pub const STALE_AFTER_SECS: i64 = 28 * 86_400;

#[derive(Debug, Clone, Default)]
pub struct DepotResource {
    pub symbol: String,
    pub name: String,
    pub required: i64,
    pub provided: i64,
    pub payment: i64,
}

impl DepotResource {
    pub fn remaining(&self) -> i64 {
        (self.required - self.provided).max(0)
    }
}

#[derive(Debug, Clone, Default)]
pub struct Depot {
    pub market_id: u64,
    pub system: String,
    pub system_address: u64,
    /// Coordinates from a journal location matching this depot's system address.
    pub star_pos: Option<[f64; 3]>,
    pub station: Option<String>,
    /// A System Colonisation Ship: the primary port of a newly claimed system.
    pub colonisation_ship: bool,
    pub progress: f64,
    pub complete: bool,
    pub failed: bool,
    pub resources: Vec<DepotResource>,
    pub updated: Timestamp,
    /// What this commander contributed (by commodity display name).
    pub my_contributions: BTreeMap<String, i64>,
}

impl Depot {
    pub fn remaining_tons(&self) -> i64 {
        self.resources.iter().map(DepotResource::remaining).sum()
    }

    pub fn required_tons(&self) -> i64 {
        self.resources.iter().map(|r| r.required).sum()
    }

    pub fn finished(&self) -> bool {
        self.complete || self.failed
    }

    /// Unfinished, and not updated for [`STALE_AFTER_SECS`] or more.
    pub fn is_stale(&self, now: Timestamp) -> bool {
        !self.finished() && now.secs_since(self.updated) >= STALE_AFTER_SECS
    }

    pub fn delivered_tons(&self) -> i64 {
        self.my_contributions.values().sum()
    }
}

/// How the commander is involved with a depot, as far as the journal shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Involvement {
    /// In a system you claimed (and haven't released).
    Claimed,
    /// You delivered to it.
    Contributed,
    /// You only docked there: most likely someone else's project.
    Visited,
}

impl Involvement {
    pub fn is_yours(self) -> bool {
        self != Involvement::Visited
    }
}

#[derive(Debug, Clone, Default)]
pub struct Claim {
    pub system: String,
    pub system_address: u64,
    pub ts: Timestamp,
    pub beacon_deployed: bool,
    pub released: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Colonisation {
    pub depots: BTreeMap<u64, Depot>,
    pub claims: Vec<Claim>,
    pending_contributions: BTreeMap<u64, BTreeMap<String, i64>>,
    // A replay may contain a release before its claim or omit the original claim altogether.
    last_release: BTreeMap<u64, Timestamp>,
}

impl Colonisation {
    /// A depot snapshot. `docked_at` is the station you're docked at, if any: a depot is placed only by the station
    /// with its MarketID, since the snapshot itself names no system or station.
    pub fn on_depot(&mut self, d: &ev::ColonisationConstructionDepot, ts: Timestamp, docked_at: Option<&StationInfo>, location: &crate::location::Location) {
        if d.market_id == 0 {
            return;
        }
        let depot = self.depots.entry(d.market_id).or_insert_with(|| Depot { market_id: d.market_id, ..Default::default() });
        if ts < depot.updated {
            return;
        }
        if let Some(st) = docked_at.filter(|st| st.market_id == d.market_id) {
            if st.system_address != 0 {
                if depot.system_address != st.system_address {
                    depot.star_pos = None;
                }
                depot.system.clone_from(&st.system);
                depot.system_address = st.system_address;
                if st.system_address == location.system_address {
                    depot.star_pos = location.star_pos.or(depot.star_pos);
                }
            }
            depot.station = Some(st.name.clone()).filter(|n| !n.is_empty());
            depot.colonisation_ship = st.is_colonisation_ship();
        }
        depot.progress = d.construction_progress;
        depot.complete = d.construction_complete;
        depot.failed = d.construction_failed;
        depot.resources = d
            .resources_required
            .iter()
            .map(|r| DepotResource {
                symbol: nexus_journal::companion::commodity_symbol(&r.name),
                name: r.name_localised.clone().unwrap_or_else(|| nexus_data::names::humanize_symbol(&r.name)),
                required: r.required_amount,
                provided: r.provided_amount,
                payment: r.payment,
            })
            .collect();
        depot.updated = ts;
        if let Some(contributions) = self.pending_contributions.remove(&d.market_id) {
            depot.my_contributions = contributions;
        }
    }

    pub fn on_contribution(&mut self, c: &ev::ColonisationContribution) {
        if c.market_id == 0 {
            return;
        }
        let contributions = match self.depots.get_mut(&c.market_id) {
            Some(depot) => &mut depot.my_contributions,
            None => self.pending_contributions.entry(c.market_id).or_default(),
        };
        for item in &c.contributions {
            let name = item.name_localised.clone().unwrap_or_else(|| nexus_data::names::humanize_symbol(&item.name));
            *contributions.entry(name).or_default() += item.amount;
        }
    }

    pub fn on_claim(&mut self, c: &ev::ColonisationSystem, ts: Timestamp) -> bool {
        if c.system_address == 0 || ts.is_zero()
            || self.last_release.get(&c.system_address).is_some_and(|at| ts <= *at)
            || self.claims.iter().rev().any(|cl| cl.system_address == c.system_address && (!cl.released || cl.ts == ts))
        {
            return false;
        }
        self.claims.push(Claim {
            system: c.star_system.clone(),
            system_address: c.system_address,
            ts,
            beacon_deployed: false,
            released: false,
        });
        true
    }

    pub fn on_claim_release(&mut self, c: &ev::ColonisationSystem, ts: Timestamp) {
        if c.system_address == 0 || ts.is_zero() {
            return;
        }
        let latest = self.last_release.entry(c.system_address).or_insert(ts);
        *latest = (*latest).max(ts);
        if let Some(claim) = self.claims.iter_mut().rev().find(|cl| cl.system_address == c.system_address && !cl.released && cl.ts <= ts) {
            claim.released = true;
        }
    }

    pub fn on_beacon(&mut self, c: &ev::ColonisationSystem, ts: Timestamp) {
        if c.system_address == 0 || ts.is_zero()
            || self.last_release.get(&c.system_address).is_some_and(|at| ts <= *at)
        {
            return;
        }
        match self.claims.iter_mut().rev().find(|cl| cl.system_address == c.system_address) {
            Some(claim) if claim.ts > ts => {}
            Some(claim) if !claim.released => claim.beacon_deployed = true,
            _ => self.claims.push(Claim {
                system: c.star_system.clone(),
                system_address: c.system_address,
                ts,
                beacon_deployed: true,
                released: false,
            }),
        }
    }

    pub fn involvement(&self, d: &Depot) -> Involvement {
        if d.system_address != 0 && self.claims.iter().any(|c| c.system_address == d.system_address && !c.released) {
            Involvement::Claimed
        } else if d.delivered_tons() > 0 {
            Involvement::Contributed
        } else {
            Involvement::Visited
        }
    }

    /// Your unfinished, up-to-date constructions (claimed or delivered to), most recently updated first.
    pub fn active_depots(&self, now: Timestamp) -> impl Iterator<Item = &Depot> {
        let mut v: Vec<&Depot> = self.depots.values().filter(|d| !d.updated.is_zero() && d.updated <= now && !d.finished() && !d.is_stale(now) && self.involvement(d).is_yours()).collect();
        v.sort_by_key(|d| std::cmp::Reverse(d.updated));
        v.into_iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_survives_reordered_claims_and_beacons_without_hiding_later_involvement() {
        let mut col = Colonisation::default();
        let system = ev::ColonisationSystem { system_address: 45, ..Default::default() };
        let mut depot = Depot { system_address: 45, colonisation_ship: true, ..Default::default() };
        col.on_claim_release(&system, Timestamp(30));
        col.on_claim_release(&system, Timestamp(20));
        assert!(!col.on_claim(&system, Timestamp(25)));
        col.on_beacon(&system, Timestamp(30));
        assert_eq!(col.involvement(&depot), Involvement::Visited);
        assert!(col.on_claim(&system, Timestamp(40)));
        col.on_claim_release(&system, Timestamp(35));
        assert_eq!(col.involvement(&depot), Involvement::Claimed);
        col.on_claim_release(&system, Timestamp(50));
        assert!(!col.on_claim(&system, Timestamp(45)));
        assert_eq!(col.involvement(&depot), Involvement::Visited);
        depot.my_contributions.insert("Steel".into(), 4);
        assert_eq!(col.involvement(&depot), Involvement::Contributed);
        depot.updated = Timestamp(60);
        col.depots.insert(1, depot);
        assert_eq!(col.active_depots(Timestamp(59)).count(), 0);
        assert_eq!(col.active_depots(Timestamp(60)).count(), 1);
    }
}
