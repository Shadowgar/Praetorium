//! Shared commercial predicates using journal transactions and exact market identities.
use super::{Accepted, Step, Activity, Choice, Evidence, Kind, Observed, Provenance, Target, Task};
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
    #[serde(default)]
    pub travel_to_pickup: bool,
    #[serde(default)]
    pub mining: bool,
    #[serde(default)]
    pub reserved: u64,
    #[serde(default)]
    pub carrier: bool,
    #[serde(default)]
    pub limpets: Option<u64>,
    #[serde(default)]
    pub method: Method,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Receipt {
    pub market: u64,
    pub total: u64,
    pub tonnes: u64,
}

#[derive(Default,Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub(crate) enum Method {
    #[default]
    Laser,
    Core,
    Subsurface,
    Surface,
}

impl Trade {
    pub fn current_quote(&self, now: Timestamp) -> bool {
        let lifetime=if self.carrier {3600} else {72*3600};
        (0..lifetime).contains(&now.0.saturating_sub(self.oldest_quote_at.0))
    }

    pub fn preparation(&self) -> String {
        let tools=match self.method {
            Method::Laser=>"Check laser and refinery",
            Method::Core=>"Check seismic charges, abrasion blaster, pulse wave analyser, prospector and refinery",
            Method::Subsurface=>"Check displacement missiles, prospector and refinery",
            Method::Surface=>"Check surface deposits, abrasion blaster, prospector and refinery",
        };
        let supplies=self.limpets.map_or_else(||"limpet requirement unknown".into(),
            |n|format!("allow {n} limpets from recorded usage"));
        let buyer=if self.carrier {" Confirm carrier location and public docking."} else {""};
        format!("{tools} · {supplies}.{buyer}")
    }

    pub fn valid(&self) -> bool {
        self.delivery.valid() && self.ship_id != 0
            && (if self.mining {
                self.pickup.id == 0 && self.pickup.address != 0 && self.travel_to_pickup
                    && validate_text(&self.pickup.system, MAX_TEXT, true).is_ok()
                    && validate_text(&self.pickup.station, MAX_TEXT, true).is_ok()
                    && (1..=5_000).contains(&self.tonnes) && self.quoted_cost == 0
            } else {
                self.pickup.valid() && self.pickup.id != self.delivery.id
                    && (1..=5_000).contains(&self.tonnes) && self.quoted_cost > 0
            })
            && self.quoted_gross > self.quoted_cost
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
            activity: if self.mining { Activity::Mining } else { Activity::Trade },
            estimate: None,
        }
    }

    pub fn key(&self) -> String {
        if self.mining {
            let key = format!("mine/{}/{}/{}/{}", self.pickup.address, self.pickup.station, self.delivery.id, self.symbol);
            return if self.tonnes == 1 { key } else { format!("{key}/{}", self.tonnes) };
        }
        format!("trade/{}/{}/{}/{}", self.pickup.id, self.delivery.id, self.symbol, self.tonnes)
    }

    pub fn instructions(&self) -> String {
        if self.mining {
            let reserve = if self.reserved == 0 { String::new() } else {
                format!(" Keep {} t of existing {} separate.", self.reserved, self.commodity)
            };
            return format!("Enter {} in {}, refine {} t {}, then dock and sell at {} in {}.{reserve}",
                self.pickup.station, self.pickup.system, self.tonnes, self.commodity, self.delivery.station, self.delivery.system);
        }
        let first = if self.travel_to_pickup { "Dock at the pickup station and check its live market. " } else { "" };
        format!("{first}Buy {} t {} at {} in {}, then dock and sell at {} in {}.",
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
            (Task::Pickup, Event::SupercruiseExit(exit))
                if self.mining && self.pickup.address == event_system && exit.system_address == event_system
                    && exit.taxi != Some(true) && exit.multicrew != Some(true)
                    && exit.body.as_ref().is_some_and(|body| body.eq_ignore_ascii_case(&self.pickup.station)) =>
            {
                (Kind::Delivered, Receipt { market: 0, total: 0, tonnes: 0 })
            }
            (Task::Acquire, Event::MiningRefined(refined))
                if self.mining && self.pickup.address == event_system && matches_commodity(&refined.kind) =>
            {
                (Kind::Acquired, Receipt { market: 0, total: 0, tonnes: 1 })
            }
            (Task::Pickup, Event::Docked(dock))
                if !self.mining && self.pickup.matches(event_system, dock.market_id)
                    && dock.system_address == event_system =>
            {
                (Kind::Delivered, Receipt { market: dock.market_id, total: 0, tonnes: 0 })
            }
            (Task::Acquire, Event::MarketBuy(buy))
                if !self.mining && self.pickup.matches(event_system, buy.market_id) && matches_commodity(&buy.kind) =>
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
                system: event_system, body: None, species: None, variant: None, folded: vec![], commerce: Some(receipt),
            },
        })
    }

    fn quantity(&self, tonnes: u64) -> bool {
        (1..=self.tonnes).contains(&tonnes)
    }

    fn transaction(&self, market: u64, count: i64, price: i64, total: i64) -> Option<Receipt> {
        let tonnes = u64::try_from(count).ok().filter(|count| self.quantity(*count))?;
        let total = u64::try_from(total).ok().filter(|total| *total > 0)?;
        (i64::try_from(tonnes).ok()?.checked_mul(price)? == i64::try_from(total).ok()?)
            .then_some(Receipt { market, total, tonnes })
    }

    pub(super) fn matches_observation(&self, task: Task, observed: &Observed) -> bool {
        let Some(receipt) = observed.commerce else { return false };
        match task {
            Task::Pickup => self.pickup.matches(observed.system, receipt.market) && receipt.tonnes == 0 && receipt.total == 0,
            Task::Acquire => self.pickup.matches(observed.system, receipt.market)
                && self.quantity(receipt.tonnes) && if self.mining { receipt.total == 0 } else { receipt.total > 0 },
            Task::Deliver => self.delivery.matches(observed.system, receipt.market) && receipt.tonnes == 0 && receipt.total == 0,
            Task::Sell => self.delivery.matches(observed.system, receipt.market) && self.quantity(receipt.tonnes) && receipt.total > 0,
            _ => false,
        }
    }

    pub(super) fn disrupts(&self, event: &super::journal::Observation, task: Task) -> bool {
        let matching = |kind: &str| nexus_galaxy::normalize_symbol(kind) == self.symbol;
        event.cargo_uncertainty || match &event.event {
            Event::CargoDepot(c) => c.cargo_type.as_deref().is_none_or(matching),
            Event::CargoTransfer(c) => c.transfers.is_empty()
                || c.transfers.iter().any(|item| item.kind.is_empty() || matching(&item.kind)),
            Event::MarketBuy(buy) => matching(&buy.kind),
            Event::MarketSell(sell) => matching(&sell.kind),
            Event::MiningRefined(refined) => matching(&refined.kind),
            Event::CollectCargo(cargo) | Event::EjectCargo(cargo) => matching(&cargo.kind) || cargo.kind.is_empty(),
            Event::LoadGame(login) => login.ship_id != Some(self.ship_id),
            Event::SupercruiseExit(exit) if self.mining && task == Task::Acquire =>
                exit.system_address != self.pickup.address || !exit.body.as_ref().is_some_and(|b| b.eq_ignore_ascii_case(&self.pickup.station)),
            Event::FSDJump(_)
            | Event::Docked(_) | Event::CarrierJump(_) => self.mining && task == Task::Acquire,
            Event::Loadout(loadout) => loadout.ship_id != self.ship_id,
            _ => false,
        }
    }
}

impl Step {
    // Only after validating the incoming transaction. Keep the newest locator
    // of each group, every replay key and the exact sum, within V3 row limits.
    pub(super) fn compact_receipts(&mut self) -> super::Outcome<()> {
        let i = self.evidence.windows(2).position(|pair| {
            pair[0].observation.folded.len() + pair[1].observation.folded.len() + 2 <= super::MAX_EVIDENCE
        }).ok_or("Market receipt groups full. Reconcile against the journal before continuing.")?;
        let old = &self.evidence[i];
        let next = &self.evidence[i + 1];
        let a = old.observation.commerce.ok_or("Missing receipt")?;
        let b = next.observation.commerce.ok_or("Missing receipt")?;
        if a.market != b.market || old.kind != next.kind {
            return Err("Different market receipts".into());
        }
        let subtotal = Receipt {
            market: a.market,
            total: a.total.checked_add(b.total).ok_or("Receipt amount overflow")?,
            tonnes: a.tonnes.checked_add(b.tonnes).ok_or("Receipt quantity overflow")?,
        };
        let old = self.evidence.remove(i);
        let row = &mut self.evidence[i].observation;
        row.commerce = Some(subtotal);
        row.folded.push(old.locator.digest);
        row.folded.extend(old.observation.folded);
        Ok(())
    }

    pub(super) fn totals(&self) -> Option<(u64, u64)> {
        self.evidence
            .iter()
            .try_fold((0u64, 0u64), |(qty, total), e| {
                let r = e.observation.commerce?;
                Some((qty.checked_add(r.tonnes)?, total.checked_add(r.total)?))
            })
    }
}

impl Accepted {
    pub(super) fn trade_rows(&self, route: &Trade) -> Vec<super::RewardRow> {
        let mut rows = vec![super::RewardRow {
            label: "Projected commodity margin",
            value: format!(
                "{} Cr",
                nexus_data::names::group_unsigned(route.quoted_gross - route.quoted_cost)
            ),
            basis: format!(
                "Research · {} t {} · not earnings",
                route.tonnes, route.commodity
            ),
        }];
        for step in &self.steps {
            for e in &step.evidence {
                if let Some(r) = e.observation.commerce
                    && r.tonnes > 0
                {
                    rows.push(super::RewardRow {
                        label: if step.task == Task::Acquire {
                            "Purchase"
                        } else {
                            "Sale proceeds"
                        },
                        value: format!("{} Cr", nexus_data::names::group_unsigned(r.total)),
                        basis: format!(
                            "{} t {} · market {} · {}{}",
                            r.tonnes,
                            route.commodity,
                            r.market,
                            if e.observation.folded.is_empty() { String::new() } else {
                                format!("{} receipts through ", e.observation.folded.len() + 1)
                            },
                            e.at.to_iso()
                        ),
                    });
                }
            }
        }
        rows
    }

    fn quantities(&self, task: Task) -> (u64, u64) {
        self.steps
            .iter()
            .find(|s| s.task == task)
            .and_then(Step::totals)
            .unwrap_or_default()
    }

    pub(super) fn check_hold(&self, event: &super::journal::Observation, route: &Trade) -> bool {
        let Event::Cargo(c) = &event.event else {
            return true;
        };
        if !event.scoped || !c.vessel.eq_ignore_ascii_case("ship") {
            return true;
        }
        // The approval gate requires zero existing units of the chosen symbol.
        // A manifest can contradict receipts but never supply a missing receipt.
        let held = i128::from(self.quantities(Task::Acquire).0)
            - i128::from(self.quantities(Task::Sell).0);
        match &c.inventory {
            Some(items) => {
                items
                    .iter()
                    .filter(|i| {
                        i.mission_id.is_none()
                            && nexus_galaxy::normalize_symbol(&i.name) == route.symbol
                    })
                    .map(|i| i128::from(i.count) - i128::from(i.stolen))
                    .sum::<i128>()
                    == held
            }
            None => i128::from(c.count) >= held,
        }
    }

    // Older readers only understand a single full receipt per trade step.
    // Only project on an unpublished fallback copy. Never let a legacy reader
    // resume a partially filled order without its attribution evidence.
    pub(in crate::objectives) fn project_trade(&mut self) -> Option<()> {
        if self.choice.activity != Activity::Trade {
            return Some(());
        }
        for step in &mut self.steps {
            if !matches!(step.task, Task::Acquire | Task::Sell) || step.evidence.is_empty() {
                continue;
            }
            if step.completed_at.is_none() {
                step.evidence.clear();
                if !self.state.terminal() {
                    self.state = super::Lifecycle::Blocked;
                }
            } else if step.evidence.len() > 1 {
                let (tonnes, total) = step.totals()?;
                let mut last = step.evidence.pop()?;
                last.observation.folded.clear();
                let receipt = last.observation.commerce.as_mut()?;
                receipt.tonnes = tonnes;
                receipt.total = total;
                step.evidence = vec![last];
            }
        }
        Some(())
    }
}
