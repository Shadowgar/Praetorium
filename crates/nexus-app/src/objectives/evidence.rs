//! Local evidence for the verified commander. No shared galaxy row is a personal completion.
use super::{
    assessment::{AssessmentEvidence, BalanceEvidence},
    opportunities,
};
use crate::pages::exobio::evidence::{Kind, Lead};
use nexus_model::GameState;
use std::collections::HashMap;

/// Build once per set of survey candidates, never once per catalog row.
#[derive(Default)]
pub(crate) struct PersonalSurvey<'a> {
    systems: HashMap<String, Option<&'a nexus_model::exploration::SystemScan>>,
    analysed: HashMap<(u64, u32), Vec<&'a str>>,
}

impl<'a> PersonalSurvey<'a> {
    pub(crate) fn new(game: &'a GameState) -> Self {
        let mut result = Self::default();
        for system in game.exploration.systems.values() {
            result
                .systems
                .entry(system.name.to_lowercase())
                .and_modify(|s| *s = None)
                .or_insert(Some(system));
        }
        for (address, body, species, _) in game.exobio.latest_analysis.keys() {
            result
                .analysed
                .entry((*address, *body))
                .or_default()
                .push(species);
        }
        result
    }

    pub(crate) fn remaining(&self, kind: Kind, lead: &mut Lead) -> bool {
        let system = self.systems.get(&lead.system.to_lowercase());
        let body = match system {
            Some(None) => return false,
            Some(Some(s)) => {
                if s.star_pos.zip(lead.position()).is_some_and(|(a, b)| a != b) {
                    return false;
                }
                let mut matches = s
                    .bodies
                    .iter()
                    .filter(|(_, b)| b.name.eq_ignore_ascii_case(&lead.body));
                let found = matches.next();
                if matches.next().is_some() {
                    return false;
                }
                found.map(|(&id, b)| ((s.address, id), b))
            }
            None => None,
        };
        if body.is_some_and(|(_, b)| b.has_scan && b.star_type.is_some()) {
            return false;
        }
        if kind == Kind::Cartography {
            return body.is_none_or(|(_, b)| !b.mapped && !b.map_sold);
        }
        let known = body.and_then(|(key, _)| self.analysed.get(&key));
        lead.exclude_collected(|name| {
            known.is_some_and(|items| {
                items.iter().any(|species| {
                    name.eq_ignore_ascii_case(species)
                        || nexus_data::exobio::species(name)
                            .zip(nexus_data::exobio::species(species))
                            .is_some_and(|(a, b)| a.codex == b.codex)
                })
            })
        })
    }
}

impl AssessmentEvidence<'_> {
    /// Local-only summary. Missing measurement and measured zero have different meanings.
    pub(crate) fn resources(self) -> Option<String> {
        let game = self.game()?;
        let fleet = &game.fleet;
        let measurements = &fleet.measurements;
        let cargo = &game.inventory.cargo;
        let current = |at| self.current(at) && at >= measurements.since && at <= game.last_event;
        let unknown = || "unknown".to_owned();
        let hold = self
            .mapping_ship()
            .and(measurements.cargo_capacity)
            .filter(|_| current(cargo.updated) && cargo.total() >= 0)
            .map_or_else(unknown, |capacity| {
                format!("{} of {capacity} t used", cargo.total())
            });
        let fuel = (current(measurements.fuel_observed_at)
            && fleet.fuel_main.is_finite()
            && fleet.fuel_main >= 0.)
            .then(|| format!("{:.1} t", fleet.fuel_main))
            .unwrap_or_else(unknown);
        let balance = BalanceEvidence::capture(self).map_or_else(unknown, |v| {
            format!(
                "{} Cr confirmed at {}{}",
                v.confirmed,
                v.confirmed_at.to_iso(),
                if v.fresh { "" } else { " (historical)" }
            )
        });
        let records = opportunities::biological_records(game);
        let held =
            opportunities::biological_value(records).map_or_else(unknown, |(base, conditional)| {
                format!(
                    "{base} Cr base estimate{}",
                    if conditional > base {
                        " plus a conditional bonus"
                    } else {
                        ""
                    }
                )
            });
        let maps = self
            .verified_arrival()
            .then(|| opportunities::cartographic_value(game))
            .flatten()
            .map_or_else(unknown, |n| format!("{n} Cr estimated"));
        Some(format!(
            "Commander journal - {} ships recorded, cargo {hold}, main fuel {fuel}, balance {balance}.\nHeld data - Vista {held}, eligible cartography {maps}. First discovery and footfall remain uncertain without evidence. Only attributed sales count as realized income.",
            fleet.ships.len()
        ))
    }
}
