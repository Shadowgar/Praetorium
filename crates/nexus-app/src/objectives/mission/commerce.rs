//! Shared commercial predicates using journal transactions and exact market identities.
use super::{Activity, Choice, Evidence, Kind, Observed, Provenance, Target, Task};
use crate::objectives::{MAX_TEXT, validate_text};
use nexus_journal::{Event, Timestamp};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Market {
    pub system: String,
    pub station: String,
    pub address: u64,
    pub id: u64,
}

impl Market {
    pub fn valid(&self) -> bool {
        self.address != 0 && self.id != 0
            && validate_text(&self.system, MAX_TEXT, true).is_ok()
            && validate_text(&self.station, MAX_TEXT, true).is_ok()
    }

    fn matches(&self, address: u64, market: u64) -> bool {
        self.address == address && self.id == market
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Trade {
    pub pickup: Market,
    pub delivery: Market,
    pub symbol: String,
    pub commodity: String,
    pub tonnes: u64,
    pub ship_id: u64,
    pub quoted_cost: u64,
    pub quoted_gross: u64,
    pub oldest_quote_at: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Receipt {
    pub market: u64,
    pub total: u64,
    pub tonnes: u64,
}

impl Trade {
    pub fn valid(&self) -> bool {
        self.pickup.valid() && self.delivery.valid()
            && self.pickup.id != self.delivery.id && self.ship_id != 0
            && (1..=5_000).contains(&self.tonnes)
            && self.quoted_cost > 0 && self.quoted_gross > self.quoted_cost
            && !self.oldest_quote_at.is_zero()
            && self.symbol.len() <= 100 && !self.symbol.is_empty()
            && self.symbol.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
            && validate_text(&self.commodity, MAX_TEXT, true).is_ok()
    }

    pub fn choice(&self) -> Choice {
        Choice {
            target: Target {
                system: self.delivery.system.clone(), body: self.delivery.station.clone(),
                system_id: None, body_id: None,
            },
            provenance: Provenance::Trade { route: self.clone() },
            activity: Activity::Trade,
            estimate: None,
        }
    }

    pub fn key(&self) -> String {
        format!("trade/{}/{}/{}/{}", self.pickup.id, self.delivery.id, self.symbol, self.tonnes)
    }

    pub fn instructions(&self) -> String {
        format!("Buy {} t {} at {} in {}, then dock and sell at {} in {}.",
            self.tonnes, self.commodity, self.pickup.station, self.pickup.system,
            self.delivery.station, self.delivery.system)
    }

    pub(super) fn evidence(&self, event: &super::journal::Observation, task: Task) -> Option<Evidence> {
        let event_system = event.system();
        let matches_commodity = |symbol: &str| nexus_galaxy::normalize_symbol(symbol) == self.symbol;
        if !event.scoped || event_system == 0 {
            return None;
        }
        let (kind, receipt) = match (task, &event.event) {
            (Task::Acquire, Event::MarketBuy(buy))
                if self.pickup.matches(event_system, buy.market_id) && matches_commodity(&buy.kind) =>
            {
                (Kind::Acquired, self.transaction(buy.market_id, buy.count, buy.buy_price, buy.total_cost)?)
            }
            (Task::Deliver, Event::Docked(dock))
                if self.delivery.matches(event_system, dock.market_id)
                    && dock.system_address == event_system =>
            {
                (Kind::Delivered, Receipt { market: dock.market_id, total: 0, tonnes: 0 })
            }
            (Task::Sell, Event::MarketSell(sell))
                if self.delivery.matches(event_system, sell.market_id) && matches_commodity(&sell.kind)
                    && sell.illegal_goods != Some(true) && sell.stolen_goods != Some(true)
                    && sell.black_market != Some(true) =>
            {
                (Kind::Sold, self.transaction(sell.market_id, sell.count, sell.sell_price, sell.total_sale)?)
            }
            _ => return None,
        };
        Some(Evidence {
            locator: event.cursor.clone(), at: event.at, kind,
            observation: Observed {
                system: event_system, body: None, species: None, variant: None, commerce: Some(receipt),
            },
        })
    }

    fn transaction(&self, market: u64, count: i64, price: i64, total: i64) -> Option<Receipt> {
        let tonnes = u64::try_from(count).ok().filter(|count| *count == self.tonnes)?;
        let total = u64::try_from(total).ok().filter(|total| *total > 0)?;
        (i64::try_from(tonnes).ok()?.checked_mul(price)? == i64::try_from(total).ok()?)
            .then_some(Receipt { market, total, tonnes })
    }

    pub(super) fn matches_observation(&self, task: Task, observed: &Observed) -> bool {
        let Some(receipt) = observed.commerce else { return false };
        match task {
            Task::Acquire => self.pickup.matches(observed.system, receipt.market) && receipt.tonnes == self.tonnes && receipt.total > 0,
            Task::Deliver => self.delivery.matches(observed.system, receipt.market) && receipt.tonnes == 0 && receipt.total == 0,
            Task::Sell => self.delivery.matches(observed.system, receipt.market) && receipt.tonnes == self.tonnes && receipt.total > 0,
            _ => false,
        }
    }

    pub(super) fn disrupts(&self, event: &super::journal::Observation) -> bool {
        let matching = |kind: &str| nexus_galaxy::normalize_symbol(kind) == self.symbol;
        event.cargo_uncertainty || match &event.event {
            Event::MarketBuy(buy) => matching(&buy.kind),
            Event::MarketSell(sell) => matching(&sell.kind),
            Event::MiningRefined(refined) => matching(&refined.kind),
            Event::LoadGame(login) => login.ship_id != Some(self.ship_id),
            Event::Loadout(loadout) => loadout.ship_id != self.ship_id,
            _ => false,
        }
    }
}
