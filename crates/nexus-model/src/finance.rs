//! Read-only session and holdings projections. The journal ledger remains the cash authority.
use crate::{
    GameState,
    history::{Deed, LedgerCategory as C, LedgerEntry},
};
use nexus_journal::{EventCtx, Timestamp};
use std::collections::HashSet;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Purpose {
    #[default]
    Standard,
    DeliveryFee,
    CarrierTransfer,
}

#[derive(Debug, Default, Clone)]
pub struct Claims {
    pub awarded: i64,
    pub uncertain: bool,
    pub redeemed: i64,
    pub last_settlement: Timestamp,
}
impl Claims {
    pub(crate) fn earn(&mut self, ts: Timestamp, amount: i64) {
        if amount <= 0 || ts < self.last_settlement {
            self.uncertain = true;
            return;
        }
        self.awarded = self.awarded.saturating_add(amount);
    }
    pub(crate) fn settle(&mut self, ts: Timestamp, amount: i64) {
        // Aggregate vouchers may include older or different factions' claims.
        // Do not invent a residual or attribute the receipt to individual kills.
        self.uncertain |= self.awarded > 0 || amount <= 0;
        self.awarded = 0;
        self.redeemed = self.redeemed.saturating_add(amount.max(0));
        self.last_settlement = self.last_settlement.max(ts);
    }
}
#[derive(Debug, Default, Clone)]
pub struct ConflictAward {
    pub at: Timestamp,
    pub address: u64,
    pub system: String,
    pub issuer: String,
    pub victim: String,
    pub reward: i64,
}

#[derive(Debug, Default, Clone)]
pub struct CarrierMovement {
    pub at: Timestamp,
    pub market_id: u64,
    pub symbol: String,
    /// Positive into carrier storage, negative back into the ship.
    pub tonnes: i64,
    /// Allocated purchase receipt, never proceeds or a second expense.
    pub purchase_cost: Option<i64>,
}

/// Session receipt totals per commodity. Sale basis comes from the sold lot,
/// never from assuming that purchases and transfers belong to the same stock.
#[derive(Debug, Default, Clone)]
pub struct CommodityFlow {
    pub bought: i64,
    pub spent: i64,
    pub sold: i64,
    pub gross: i64,
    pub costed: i64,
    pub basis: i64,
    pub margin: i64,
    pub unpriced: i64,
    pub mined: i64,
    pub matched_purchase: i64,
}

#[derive(Debug, Default, Clone)]
pub struct FinancialScope {
    pub commodities: std::collections::BTreeMap<String, CommodityFlow>,
    // Session-only purchase evidence. Never count a price observation as another expense.
    pub(crate) limpet_receipt: Option<(Timestamp, u64, Option<u64>)>,
    pub carrier_movements: Vec<CarrierMovement>,
    pub session_bounties: Claims,
    pub session_bonds: Claims,
    pub conflict_awards: Vec<ConflictAward>,
    pub opening: Option<i64>,
    pub bounties: Claims,
    pub bonds: Claims,
    ledger_start: usize,
    deed_start: usize,
    seen: HashSet<(i64, String)>,
}
impl FinancialScope {
    pub(crate) fn start(&mut self, opening: Option<i64>, ledger: usize, deeds: usize) {
        self.opening = opening.filter(|v| *v >= 0);
        self.session_bounties = Claims::default();
        self.session_bonds = Claims::default();
        self.conflict_awards.clear();
        self.carrier_movements.clear();
        self.commodities.clear();
        self.limpet_receipt = None;
        self.ledger_start = ledger;
        self.deed_start = deeds;
    }
    // EventCtx has no file offset. Collapse equivalent recorded lines within one
    // commander and source. Amount alone is never a receipt identity.
    pub(crate) fn duplicate(&mut self, ctx: &EventCtx<'_>) -> bool {
        if ctx.ts.is_zero()
            || ctx.line.is_empty()
            || !matches!(
                ctx.name,
                "CargoTransfer"
                    | "MarketBuy"
                    | "MarketSell"
                    | "RefuelAll"
                    | "RefuelPartial"
                    | "Resurrect"
                    | "BookTaxi"
                    | "BookDropship"
                    | "ShipyardBuy"
                    | "ShipyardSell"
                    | "ShipyardTransfer"
                    | "FetchRemoteModule"
                    | "ModuleBuy"
                    | "ModuleBuyAndStore"
                    | "ModuleSell"
                    | "ModuleSellRemote"
                    | "ModuleStore"
                    | "ModuleRetrieve"
                    | "ModuleSwap"
                    | "Repair"
                    | "RepairAll"
                    | "BuyAmmo"
                    | "RestockVehicle"
                    | "BuyDrones"
                    | "SellDrones"
                    | "PayFines"
                    | "PayBounties"
                    | "PayLegacyFines"
                    | "SellOrganicData"
                    | "MultiSellExplorationData"
                    | "SellExplorationData"
                    | "BuyMicroResources"
                    | "SellMicroResources"
                    | "UpgradeSuit"
                    | "UpgradeWeapon"
                    | "BuySuit"
                    | "BuyWeapon"
                    | "SellSuit"
                    | "SellWeapon"
                    | "MissionCompleted"
                    | "Bounty"
                    | "FactionKillBond"
                    | "CapShipBond"
                    | "RedeemVoucher"
                    | "CarrierBuy"
                    | "CarrierBankTransfer"
            )
        {
            return false;
        }
        let Ok(serde_json::Value::Object(mut fields)) = serde_json::from_str(ctx.line) else {
            return false;
        };
        fields.remove("timestamp");
        fields.remove("event");
        let key = if ctx.name == "MissionCompleted"
            && let Some(id) = fields
                .get("MissionID")
                .and_then(|v| v.as_u64())
                .filter(|id| *id > 0)
        {
            (0, format!("mission {id}"))
        } else {
            (
                ctx.ts.0,
                format!("{} {}", ctx.name, serde_json::Value::Object(fields)),
            )
        };
        !self.seen.insert(key)
    }
}
#[derive(Debug, Default)]
pub struct CashFlow {
    pub opening: Option<i64>,
    pub confirmed: Option<i64>,
    pub tracked: Option<i64>,
    pub receipts: i64,
    pub purchases: i64,
    pub sales: i64,
    pub unpriced_sales: i64,
    pub cost_sold: i64,
    pub margin: i64,
    pub priced_tonnes: i64,
    pub fuel: i64,
    pub repairs: i64,
    pub restock: i64,
    pub fees: i64,
    pub fines: i64,
    pub other_operating: i64,
    pub assets_bought: i64,
    pub assets_sold: i64,
    pub transfers: i64,
    pub other: i64,
    pub movement: i64,
    pub unexplained: Option<i64>,
    pub independently_checked: bool,
}
impl CashFlow {
    pub fn operating(&self) -> i64 {
        self.fuel + self.repairs + self.restock + self.fees + self.fines + self.other_operating
    }
    pub fn current(&self) -> Option<i64> {
        self.tracked.or(self.confirmed)
    }
    fn record(&mut self, e: &LedgerEntry) {
        let a = e.amount;
        self.movement = self.movement.saturating_add(a);
        match e.category {
            C::Trade if a < 0 => self.purchases -= a,
            C::Trade | C::Mining | C::CargoSales => {
                self.sales += a;
                if e.category == C::CargoSales {
                    self.unpriced_sales += a
                }
            }
            C::Transfer => self.transfers += a,
            C::Fuel => self.fuel -= a,
            C::Repairs => self.repairs -= a,
            C::Ammo if a < 0 => self.restock -= a,
            C::Fines => self.fines -= a,
            C::Taxi | C::Rebuy => self.other_operating -= a,
            _ if e.purpose == Purpose::DeliveryFee => self.fees -= a,
            _ if e.purpose == Purpose::CarrierTransfer => self.transfers += a,
            C::Ships | C::Outfitting | C::Materials | C::Carrier => {
                if a < 0 {
                    self.assets_bought -= a
                } else {
                    self.assets_sold += a
                }
            }
            C::Missions | C::Exploration | C::Exobiology | C::Bounties | C::CombatBonds
                if a > 0 =>
            {
                self.receipts += a
            }
            _ => self.other += a,
        }
    }
}
impl GameState {
    pub fn session_deeds(&self) -> impl DoubleEndedIterator<Item = &crate::history::DeedRecord> {
        self.history.deeds.iter().skip(self.financial.deed_start).filter(|entry| {
            !self.session.start.is_zero() && entry.ts >= self.session.start
                && self.session.end.is_none_or(|end| entry.ts <= end)
        })
    }

    pub fn session_ledger(&self) -> impl DoubleEndedIterator<Item = &LedgerEntry> {
        self.history
            .ledger
            .iter()
            .skip(self.financial.ledger_start)
            .filter(|e| {
                !self.session.start.is_zero()
                    && e.ts >= self.session.start
                    && self.session.end.is_none_or(|end| e.ts <= end)
            })
    }
    pub fn limpet_unit_cost(&self) -> Option<(Timestamp, u64)> {
        let (at, ship, price) = self.financial.limpet_receipt?;
        (self.aboard() == Some(ship) && !self.awaiting_loadout && self.session.end.is_none()
            && !self.session.start.is_zero() && at >= self.session.start.max(self.fleet.measurements.since)
            && at <= self.last_event).then_some((at, price?))
    }

    pub fn cash_flow(&self) -> CashFlow {
        let mut f = CashFlow::default();
        if self.session.start.is_zero() {
            return f;
        }
        f.opening = self.financial.opening;
        let h = &self.history;
        let in_scope = |ts: Timestamp| {
            ts >= self.session.start && self.session.end.is_none_or(|end| ts <= end)
        };
        if in_scope(h.credit_observed_at) {
            f.confirmed = h.credit_samples.last().map(|(_, n)| *n);
            if f.confirmed.is_some() && h.credit_adjusted_at.is_some_and(in_scope) {
                f.tracked = Some(self.cmdr.credits);
            }
        }
        for e in self.session_ledger() {
            f.record(e)
        }
        for d in h
            .deeds
            .iter()
            .skip(self.financial.deed_start)
            .filter(|d| in_scope(d.ts))
        {
            if let Deed::Sale {
                tonnes,
                cost,
                profit,
                ..
            } = d.deed
            {
                f.cost_sold += cost;
                f.margin += profit;
                f.priced_tonnes += tonnes;
            }
        }
        f.independently_checked =
            h.credit_observed_at > self.session.start && f.confirmed.is_some();
        f.unexplained = f
            .current()
            .zip(f.opening)
            .and_then(|(end, start)| end.checked_sub(start)?.checked_sub(f.movement));
        f
    }
}
