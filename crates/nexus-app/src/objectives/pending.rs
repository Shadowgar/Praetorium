use super::{ObjectiveOffer, Outcome};
use nexus_model::Model;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

// A local change detector only. Never serialize commander observations into model prompts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct PlanEvidence([u8; 32]);

impl PlanEvidence {
    pub(crate) fn capture(model: &Model) -> Option<Self> {
        let owner = model.verified_fid()?;
        let game = model.active()?;
        let stock = &game.inventory.materials;
        let access = game
            .cmdr
            .engineers
            .iter()
            .map(|(id, e)| (id, &e.progress, e.rank, e.rank_progress))
            .collect::<Vec<_>>();
        // Total tonnage alone cannot distinguish trade stock from mission or stolen cargo.
        let mut cargo = game.inventory.cargo.items.iter()
            .map(|item| (&item.symbol, item.count, item.stolen, item.mission_id))
            .collect::<Vec<_>>();
        cargo.sort_unstable();
        let station = game.location.station.as_ref().and_then(|s| {
            crate::station::station_time(game, s).map(|at| (s.market_id, &s.name, at.0))
        });
        let facts = serde_json::to_vec(&(
            game.fleet.current_ship_id,
            game.fleet.current().map(|s| s.loadout_ts.0),
            game.awaiting_loadout,
            game.fitting_changed.0,
            game.trade_capital(),
            (owner, game.location.system_address, &game.location.system, game.location.hyperspace),
            game.location.docked,
            station,
            cargo,
            &stock.raw,
            &stock.manufactured,
            &stock.encoded,
            access,
            game.fleet.measurements.pending_craft.is_some(),
        ))
        .ok()?;
        Some(Self(Sha256::digest(facts).into()))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct PendingPlan {
    pub(crate) offer: ObjectiveOffer,
    pub(crate) native: bool,
    pub(crate) trip: Option<super::mission::Choice>,
    pub(crate) explanation: String,
    pub(crate) evidence: Option<PlanEvidence>,
}

impl PendingPlan {
    pub(super) fn validate(&self) -> Outcome<()> {
        self.offer.draft.validate()?;
        if self
            .trip
            .as_ref()
            .is_some_and(|c| !self.native || !c.matches_income_draft(&self.offer.draft))
        {
            return Err("The proposed mission no longer matches the income objective.".into());
        }
        if self.evidence.is_none() || serde_json::to_vec(self).map_or(true, |v| v.len() > 131072) {
            return Err("Proposal cannot be saved. Request a shorter plan with verified commander evidence.".into());
        }
        Ok(())
    }

    pub(crate) fn current(&self, model: &Model) -> bool {
        self.evidence.is_some()
            && self.evidence == PlanEvidence::capture(model)
            && self.offer.draft.fitting.as_ref().is_none_or(|order| {
                model
                    .active()
                    .is_some_and(|game| order.still_applicable(game))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nexus_model::inventory::CargoEntry;

    #[test]
    fn proposal_checks_owner_and_cargo_identity_without_relying_on_row_order() {
        let mut model = crate::assistant::type11_model();
        let entry = |symbol: &str| CargoEntry {
            symbol: symbol.into(), name: symbol.into(), count: 2, stolen: 0, mission_id: None,
        };
        model.active_mut().unwrap().inventory.cargo.items = vec![entry("gold"), entry("silver")];
        let original = PlanEvidence::capture(&model).unwrap();
        model.active_mut().unwrap().inventory.cargo.items.reverse();
        assert_eq!(PlanEvidence::capture(&model).unwrap(), original);
        for (symbol, stolen, mission) in [("tea", 0, None), ("silver", 1, None), ("silver", 0, Some(7))] {
            model.active_mut().unwrap().inventory.cargo.items[0] = CargoEntry {
                stolen, mission_id: mission, ..entry(symbol)
            };
            assert_ne!(PlanEvidence::capture(&model).unwrap(), original);
        }
        let game = model.active_mut().unwrap();
        game.inventory.cargo.items[0] = entry("silver");
        game.cmdr.fid.push('2');
        assert_ne!(PlanEvidence::capture(&model).unwrap(), original);
    }
}
