//! Active missions, mission history and the massacre-stack tracker.

use nexus_journal::events as ev;
use nexus_journal::Timestamp;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MissionOutcome {
    Completed,
    Failed,
    Abandoned,
}

#[derive(Debug, Clone, Default)]
pub struct Mission {
    pub id: u64,
    pub name: String,
    pub title: String,
    pub faction: String,
    pub accepted: Timestamp,
    pub expiry: Option<Timestamp>,
    pub reward: Option<i64>,
    pub wing: bool,
    pub influence: Option<String>,
    pub reputation: Option<String>,
    pub source_system: String,
    pub source_station: Option<String>,
    pub destination_system: Option<String>,
    pub destination_station: Option<String>,
    pub destination_settlement: Option<String>,
    pub target_faction: Option<String>,
    pub target_type: Option<String>,
    pub target: Option<String>,
    pub kill_count: Option<i64>,
    pub kills: i64,
    /// The commodity, in the game's language (`Commodity_Localised`; the symbol when there's none): to show.
    pub commodity: Option<String>,
    /// The journal's symbol for it (`$HydrogenFuel_Name;`): what lookups go by, whatever the game's language.
    pub commodity_symbol: Option<String>,
    pub count: Option<i64>,
    pub passenger_count: Option<i64>,
    pub passenger_type: Option<String>,
    pub passenger_vips: Option<bool>,
    pub passenger_wanted: Option<bool>,
    pub redirected: bool,
    /// True if we only know this mission from the `Missions` login snapshot.
    pub details_unknown: bool,
    pub cargo_delivered: i64,
    pub cargo_total: i64,
}

impl Mission {
    pub fn destination_label(&self) -> String {
        let system = self.destination_system.as_deref().map(str::trim).filter(|s| !s.is_empty());
        let station = self.destination_station.as_deref().map(str::trim).filter(|s| !s.is_empty());
        let settlement = self.destination_settlement.as_deref().map(str::trim)
            .filter(|s| !s.is_empty() && !station.is_some_and(|name| name.eq_ignore_ascii_case(s)));
        let places = [station, settlement].into_iter().flatten().collect::<Vec<_>>().join(" · ");
        match (places.is_empty(), system) {
            (false, Some(system)) => format!("{places} ({system})"),
            (false, None) => format!("{places} · system unknown"),
            (true, Some(system)) => system.to_owned(),
            (true, None) => "Destination unknown".into(),
        }
    }

    pub fn passenger_risk(&self) -> String {
        let flag=|v|match v {Some(true)=>"yes",Some(false)=>"no",None=>"unknown"};
        format!("VIP {} · wanted {}",flag(self.passenger_vips),flag(self.passenger_wanted))
    }

    pub fn is_massacre(&self) -> bool {
        self.name.to_ascii_lowercase().contains("massacre") && self.kill_count.is_some()
    }

    pub fn kills_remaining(&self) -> i64 {
        self.kill_count.map(|k| (k - self.kills).max(0)).unwrap_or(0)
    }

    /// A locally estimated count is not a MissionCompleted receipt.
    pub fn target_reached(&self) -> bool {
        self.is_massacre() && self.kill_count.is_some_and(|n| n > 0 && self.kills >= n)
    }

    pub fn seconds_left(&self, now: Timestamp) -> Option<i64> {
        self.expiry.map(|e| e.0 - now.0)
    }
}

#[derive(Debug, Clone)]
pub struct MissionRecord {
    pub id: u64,
    pub title: String,
    pub faction: String,
    pub outcome: MissionOutcome,
    /// Credits a completed mission paid; for a failed or abandoned one, minus the fine it cost (0: no fine).
    pub reward: i64,
    pub ts: Timestamp,
}

/// Per issuing faction view of a massacre stack.
#[derive(Debug, Clone, Default)]
pub struct StackFaction {
    pub faction: String,
    pub missions: usize,
    pub kills_needed: i64,
    pub kills_done: i64,
    pub reward: i64,
}

/// Massacre missions sharing the same faction, destination and named target.
#[derive(Debug, Clone, Default)]
pub struct MassacreStack {
    pub target_faction: String,
    pub target_system: Option<String>,
    pub target_pilot: Option<String>,
    pub missing_rewards: usize,
    pub missing_deadlines: usize,
    pub givers: Vec<StackFaction>,
    pub total_reward: i64,
    pub missions: usize,
    /// Each kill counts once for every issuing faction, so the stack is done after the largest
    /// per-faction requirement.
    pub kills_remaining: i64,
    pub kills_total: i64,
}

#[derive(Debug, Clone, Default)]
pub struct Missions {
    pub active: BTreeMap<u64, Mission>,
    pub history: Vec<MissionRecord>,
    last_bounty: Option<(Timestamp,String,String,String,i64)>,
}

impl Missions {
    pub fn on_snapshot(&mut self, m: &ev::Missions, ts: Timestamp) {
        let active_ids: Vec<u64> = m.active.iter().map(|x| x.mission_id).collect();
        self.active.retain(|id, _| active_ids.contains(id));
        for s in &m.active {
            let e = self.active.entry(s.mission_id).or_insert_with(|| Mission {
                id: s.mission_id,
                name: s.name.clone(),
                title: nexus_data::names::humanize_symbol(&s.name),
                details_unknown: true,
                ..Default::default()
            });
            if s.expires > 0 {
                e.expiry = Some(Timestamp(ts.0 + s.expires));
            } else if e.redirected {
                // A redirect plus an explicit zero expiry retires the displayed timer, even after the
                // original deadline too. (On-foot missions keep a deadline after their redirect, and are listed with it.)
                e.expiry = None;
            }
        }
    }

    pub fn on_accepted(&mut self, a: &ev::MissionAccepted, ts: Timestamp, system: &str, station: Option<&str>) {
        self.active.insert(
            a.mission_id,
            Mission {
                id: a.mission_id,
                name: a.name.clone(),
                title: a.localised_name.clone().unwrap_or_else(|| nexus_data::names::humanize_symbol(&a.name)),
                faction: a.faction.clone(),
                accepted: ts,
                expiry: a.expiry.as_deref().and_then(Timestamp::parse),
                reward: a.reward,
                wing: a.wing.unwrap_or(false),
                influence: a.influence.clone(),
                reputation: a.reputation.clone(),
                source_system: system.to_string(),
                source_station: station.map(str::to_string),
                destination_system: a.destination_system.clone(),
                destination_station: a.destination_station.clone(),
                destination_settlement: a.destination_settlement.clone(),
                target_faction: a.target_faction.clone(),
                target_type: a.target_type_localised.clone().or_else(|| a.target_type.clone()),
                target: a.target_localised.clone().or_else(|| a.target.clone()),
                kill_count: a.kill_count,
                kills: 0,
                commodity: a.commodity_localised.clone().or_else(|| a.commodity.clone()),
                commodity_symbol: a.commodity.clone(),
                count: a.count,
                passenger_count: a.passenger_count,
                passenger_type: a.passenger_type.clone(),
                passenger_vips: a.passenger_vips,
                passenger_wanted: a.passenger_wanted,
                redirected: false,
                details_unknown: false,
                cargo_delivered: 0,
                cargo_total: a.count.unwrap_or(0),
            },
        );
    }

    pub fn on_completed(&mut self, c: &ev::MissionCompleted, ts: Timestamp) -> Option<i64> {
        let m = self.active.remove(&c.mission_id);
        let reward = c.reward.unwrap_or(0);
        self.history.push(MissionRecord {
            id: c.mission_id,
            title: c.localised_name.clone().or_else(|| m.as_ref().map(|m| m.title.clone())).unwrap_or_default(),
            faction: c.faction.clone(),
            outcome: MissionOutcome::Completed,
            reward,
            ts,
        });
        Some(reward)
    }

    pub fn on_ended(&mut self, e: &ev::MissionEnded, outcome: MissionOutcome, ts: Timestamp) {
        let m = self.active.remove(&e.mission_id);
        self.history.push(MissionRecord {
            id: e.mission_id,
            title: e.localised_name.clone().or_else(|| m.as_ref().map(|m| m.title.clone())).unwrap_or_default(),
            faction: m.map(|m| m.faction).unwrap_or_default(),
            outcome,
            reward: -e.fine.unwrap_or(0),
            ts,
        });
    }

    pub fn on_redirected(&mut self, r: &ev::MissionRedirected) -> Option<&Mission> {
        let m = self.active.get_mut(&r.mission_id)?;
        m.redirected = true;
        // The redirect describes the next leg. Never pair its system with an
        // earlier station or settlement, even if the system name repeats.
        m.destination_system = r.new_destination_system.clone().filter(|s| !s.trim().is_empty());
        m.destination_station = r.new_destination_station.clone().filter(|s| !s.trim().is_empty());
        m.destination_settlement = None;
        // A diversion or a return instruction does not attest a kill or a payout.
        Some(m)
    }

    /// A kill counts once per issuing faction: for every faction with an unfinished massacre
    /// mission against the victim's faction, the oldest such mission gets the kill.
    /// Returns the missions that just reached their kill count.
    pub fn on_bounty(&mut self, b: &ev::Bounty, system:&str, ts:Timestamp) -> Vec<u64> {
        let Some(victim) = b.victim_faction.as_deref() else { return Vec::new() };
        if system.trim().is_empty() || victim.trim().is_empty(){return vec![];}
        let stamp=(ts,system.to_owned(),victim.to_owned(),b.target.clone().unwrap_or_default(),b.total_reward.or(b.reward).unwrap_or(0));
        if self.last_bounty.as_ref().is_some_and(|prev|prev==&stamp || prev.0>ts){return vec![];}
        self.last_bounty=Some(stamp);
        let mut credited_factions: Vec<String> = Vec::new();
        let mut finished = Vec::new();
        let mut ids: Vec<(Timestamp, u64)> = self
            .active
            .values()
            .filter(|m| m.is_massacre() && !m.redirected && m.kills_remaining() > 0 && m.target_faction.as_deref() == Some(victim)
                && !m.details_unknown && !m.faction.trim().is_empty() && m.accepted<=ts
                && m.expiry.is_some_and(|expiry|ts<expiry)
                && m.destination_system.as_deref()==Some(system)
                && m.target.as_ref().is_none_or(|t|b.pilot_name.as_ref()==Some(t)))
            .map(|m| (m.accepted, m.id))
            .collect();
        ids.sort();
        for (_, id) in ids {
            let Some(m) = self.active.get_mut(&id) else { continue };
            if credited_factions.contains(&m.faction) {
                continue;
            }
            credited_factions.push(m.faction.clone());
            m.kills += 1;
            if m.kills_remaining() == 0 {
                finished.push(id);
            }
        }
        finished
    }

    pub fn on_cargo_depot(&mut self, d: &ev::CargoDepot) {
        if let Some(m) = self.active.get_mut(&d.mission_id) {
            m.cargo_delivered = d.items_delivered;
            m.cargo_total = d.total_items_to_deliver;
        }
    }

    pub fn massacre_stacks(&self) -> Vec<MassacreStack> {
        self.massacre_stacks_at(Timestamp::default())
    }

    pub fn massacre_stacks_at(&self, now: Timestamp) -> Vec<MassacreStack> {
        let mut by_target = BTreeMap::new();
        for m in self.active.values().filter(|m| m.is_massacre() && !m.redirected
            && m.expiry.is_none_or(|expiry| expiry > now)) {
            let target = m.target_faction.clone().unwrap_or_else(|| "Unknown".into());
            let stack = by_target.entry((target.clone(), m.destination_system.clone(), m.target.clone())).or_insert_with(|| MassacreStack {
                target_faction: target,
                target_system: m.destination_system.clone(),
                target_pilot: m.target.clone(),
                ..Default::default()
            });
            stack.missions += 1;
            stack.missing_rewards += usize::from(m.reward.is_none());
            stack.missing_deadlines += usize::from(m.expiry.is_none());
            stack.total_reward += m.reward.unwrap_or(0);
            let giver = match stack.givers.iter_mut().position(|g| g.faction == m.faction) {
                Some(i) => &mut stack.givers[i],
                None => {
                    stack.givers.push(StackFaction { faction: m.faction.clone(), ..Default::default() });
                    stack.givers.last_mut().expect("just pushed")
                }
            };
            giver.missions += 1;
            giver.kills_needed += m.kill_count.unwrap_or(0);
            giver.kills_done += m.kills.min(m.kill_count.unwrap_or(0));
            giver.reward += m.reward.unwrap_or(0);
        }
        let mut out: Vec<MassacreStack> = by_target
            .into_values()
            .map(|mut s| {
                s.givers.sort_by_key(|g| std::cmp::Reverse(g.kills_needed));
                s.kills_total = s.givers.iter().map(|g| g.kills_needed).max().unwrap_or(0);
                s.kills_remaining = s.givers.iter().map(|g| g.kills_needed - g.kills_done).max().unwrap_or(0);
                s
            })
            .collect();
        out.sort_by_key(|s| std::cmp::Reverse(s.total_reward));
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn accept(ms: &mut Missions, id: u64, faction: &str, kills: i64, ts: i64) {
        let a = ev::MissionAccepted {
            faction: faction.into(),
            name: "Mission_MassacreWing".into(),
            mission_id: id,
            target_faction: Some("Pirates".into()),
            expiry: Some("2026-11-01T12:00:00Z".into()),
            destination_system:Some("Sys".into()),
            kill_count: Some(kills),
            reward: Some(10_000_000),
            ..Default::default()
        };
        ms.on_accepted(&a, Timestamp(ts), "Sys", None);
    }

    #[test]
    fn current_stacks_separate_pilots_deadlines_and_unknown_rewards() {
        let mut ms = Missions::default();
        for id in 1..=4 { accept(&mut ms, id, "Union", 3, 1); }
        ms.active.get_mut(&1).unwrap().expiry = Some(Timestamp(10));
        ms.active.get_mut(&2).unwrap().redirected = true;
        let third = ms.active.get_mut(&3).unwrap();
        third.target = Some("Pilot".into());
        third.reward = None;
        third.expiry = None;
        let current = ms.massacre_stacks_at(Timestamp(10));
        assert_eq!(current.len(), 2);
        assert_eq!(current[0].missing_rewards, 0);
        assert_eq!(current[0].kills_remaining, 3);
        assert_eq!(current[1].target_pilot.as_deref(), Some("Pilot"));
        assert_eq!((current[1].missing_rewards, current[1].missing_deadlines), (1, 1));
        assert_eq!(ms.active.len(), 4);
    }

    #[test]
    fn ambiguous_expired_and_duplicate_bounties_do_not_complete(){
        let mut ms=Missions::default();
        accept(&mut ms,1,"A",2,1);
        accept(&mut ms,2,"B",1,2);
        ms.active.get_mut(&2).unwrap().destination_system=Some("Other".into());
        let b=ev::Bounty{victim_faction:Some("Pirates".into()),..Default::default()};
        assert_eq!(ms.massacre_stacks().len(),2);
        for system in ["","Sys","Sys"]{assert!(ms.on_bounty(&b,system,Timestamp(3)).is_empty());}
        assert_eq!(ms.active[&1].kills,1);
        assert_eq!(ms.active[&2].kills,0);
        ms.active.get_mut(&1).unwrap().expiry=Some(Timestamp(4));
        assert!(ms.on_bounty(&b,"Sys",Timestamp(4)).is_empty());
        assert_eq!(ms.active[&1].passenger_risk(),"VIP unknown · wanted unknown");
    }

    #[test]
    fn redirect_keeps_only_the_reported_destination_and_passenger_risk() {
        let mut ms = Missions::default();
        let mission = Mission {
            id: 9, destination_system: Some("Sol".into()), destination_settlement: Some("First".into()),
            passenger_wanted: Some(true), passenger_count: Some(4), ..Default::default()
        };
        assert_eq!(mission.destination_label(), "First (Sol)");
        ms.active.insert(9, mission);
        for (system, station, expected) in [
            (Some("Sol"), None, "Sol"),
            (Some("Colonia"), Some("Port"), "Port (Colonia)"),
            (None, Some("Next"), "Next · system unknown"),
            (Some(" "), None, "Destination unknown"),
        ] {
            let current = ms.on_redirected(&ev::MissionRedirected {
                mission_id: 9, new_destination_system: system.map(str::to_owned),
                new_destination_station: station.map(str::to_owned), ..Default::default()
            }).unwrap();
            assert_eq!(current.destination_label(), expected);
            assert!(current.passenger_risk().contains("wanted yes"));
        }
    }

    #[test]
    fn a_redirect_never_manufactures_missing_kills() {
        let mut ms = Missions::default();
        accept(&mut ms, 7, "A", 3, 1);
        ms.active.get_mut(&7).unwrap().destination_station = Some("Old".into());
        ms.on_redirected(&ev::MissionRedirected {
            mission_id: 7, new_destination_system: Some("Elsewhere".into()), ..Default::default()
        });
        let b = ev::Bounty { victim_faction: Some("Pirates".into()), ..Default::default() };
        for system in ["Sys", "Elsewhere"] {
            assert!(ms.on_bounty(&b, system, Timestamp(2)).is_empty());
        }
        let m = &ms.active[&7];
        assert_eq!(m.kills, 0);
        assert!(!m.target_reached() && m.destination_station.is_none());
        assert!(ms.massacre_stacks().is_empty());
    }

    #[test]
    fn passenger_disclosures_survive_login_without_defaulting_missing_evidence() {
        for (vip, wanted, expected) in [
            (None, None, "VIP unknown · wanted unknown"),
            (Some(false), Some(true), "VIP no · wanted yes"),
            (Some(true), Some(false), "VIP yes · wanted no"),
        ] {
            let mut ms = Missions::default();
            let acceptance = ev::MissionAccepted {
                mission_id: 7, name: "Mission_Passenger".into(), passenger_count: Some(2),
                passenger_vips: vip, passenger_wanted: wanted, ..Default::default()
            };
            ms.on_accepted(&acceptance, Timestamp(1), "Sys", None);
            let active = vec![ev::MissionSummary { mission_id: 7, expires: 60, ..Default::default() }];
            ms.on_snapshot(&ev::Missions { active, ..Default::default() }, Timestamp(2));
            assert_eq!(ms.active[&7].passenger_risk(), expected);
        }
    }

    #[test]
    fn kills_count_once_per_issuing_faction() {
        let mut ms = Missions::default();
        accept(&mut ms, 1, "A", 2, 1);
        accept(&mut ms, 2, "A", 3, 2);
        accept(&mut ms, 3, "B", 4, 3);
        let bounty = ev::Bounty { victim_faction: Some("Pirates".into()), ..Default::default() };
        ms.on_bounty(&bounty,"Sys",Timestamp(5));
        assert_eq!(ms.active[&1].kills, 1);
        assert_eq!(ms.active[&2].kills, 0, "same faction's second mission waits");
        assert_eq!(ms.active[&3].kills, 1);
        let done = ms.on_bounty(&bounty,"Sys",Timestamp(6));
        assert_eq!(done, vec![1]);
        ms.on_bounty(&bounty,"Sys",Timestamp(7));
        assert_eq!(ms.active[&2].kills, 1, "faction A moves to its next mission");
        let stacks = ms.massacre_stacks();
        assert_eq!(stacks.len(), 1);
        assert_eq!(stacks[0].kills_total, 5);
        assert_eq!(stacks[0].kills_remaining, 2);
        assert_eq!(stacks[0].total_reward, 30_000_000);
    }

    /// The login snapshot says which deadlines still run. A redirected mission it lists with `Expires` 0 has none any
    /// more; one it lists with time left keeps that (on-foot missions keep theirs after a redirect); a mission not
    /// redirected keeps its own, so past it, it has expired.
    #[test]
    fn the_login_snapshot_says_which_deadlines_still_run() {
        let deadline = Timestamp::parse("2026-11-01T12:00:00Z").expect("time");
        let mut ms = Missions::default();
        for (id, name) in [(1, "Mission_Massacre"), (2, "Mission_OnFoot_Heist_POI_002"), (3, "Mission_Courier")] {
            let a = ev::MissionAccepted { name: name.into(), mission_id: id, expiry: Some("2026-11-01T12:00:00Z".into()), ..Default::default() };
            ms.on_accepted(&a, Timestamp(deadline.0 - 3600), "Sys", None);
        }
        for id in [1, 2] {
            ms.on_redirected(&ev::MissionRedirected { mission_id: id, ..Default::default() });
        }
        let login = Timestamp(deadline.0 + 1800);
        let listed = |id, expires| ev::MissionSummary { mission_id: id, expires, ..Default::default() };
        ms.on_snapshot(&ev::Missions { active: vec![listed(1, 0), listed(2, 5000), listed(3, 0)], ..Default::default() }, login);
        assert_eq!(ms.active[&1].seconds_left(login), None, "done, and the game dropped its deadline");
        assert_eq!(ms.active[&2].seconds_left(login), Some(5000), "the game still runs its deadline");
        assert_eq!(ms.active[&3].seconds_left(login), Some(-1800), "not done: past its deadline");
    }

    /// A German client's mission: the commodity shows in German, lookups go by the journal's symbol.
    #[test]
    fn commodity_name_and_symbol() {
        let mut ms = Missions::default();
        let a = ev::MissionAccepted {
            name: "Mission_Collect_Industry".into(),
            mission_id: 7,
            commodity: Some("$HydrogenFuel_Name;".into()),
            commodity_localised: Some("Wasserstoff-Treibstoff".into()),
            count: Some(12),
            ..Default::default()
        };
        ms.on_accepted(&a, Timestamp(1), "Sys", None);
        let m = &ms.active[&7];
        assert_eq!((m.commodity.as_deref(), m.commodity_symbol.as_deref()), (Some("Wasserstoff-Treibstoff"), Some("$HydrogenFuel_Name;")));
    }
}
