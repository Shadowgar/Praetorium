use super::{ObjectiveOffer, Outcome};
use nexus_model::Model;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

// A local change detector only. Never serialize commander observations into model prompts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct PlanEvidence([u8; 32]);

impl PlanEvidence {
    pub(crate) fn capture(model: &Model) -> Option<Self> {
        model.verified_fid()?;
        let game = model.active()?;
        let stock = &game.inventory.materials;
        let access = game
            .cmdr
            .engineers
            .iter()
            .map(|(id, e)| (id, &e.progress, e.rank, e.rank_progress))
            .collect::<Vec<_>>();
        let facts = serde_json::to_vec(&(
            game.fleet.current_ship_id,
            game.fleet.current().map(|s| s.loadout_ts.0),
            game.awaiting_loadout,
            game.fitting_changed.0,
            game.trade_capital(),
            &game.location.system,
            game.location.docked,
            game.location.station.as_ref().map(|s| s.market_id),
            game.inventory.cargo.total(),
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
