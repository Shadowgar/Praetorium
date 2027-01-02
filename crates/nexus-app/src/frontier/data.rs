use nexus_journal::Timestamp;
use nexus_model::GameState;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::time::Duration;

use super::{Endpoint, Error, Scope};

#[derive(Clone, Deserialize, Serialize)]
pub(super) struct Directory {
    links: Vec<Link>,
}

#[derive(Clone, Deserialize, Serialize)]
struct Link {
    href: String,
    #[serde(rename = "type")]
    method: String,
}

impl Directory {
    pub(super) fn advertises(&self, path: &str) -> bool {
        self.links
            .iter()
            .any(|link| link.method == "GET" && link.href == path)
    }
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Profile {
    last_system: Option<Named>,
    commander: Commander,
    pub(super) ship: Option<Ship>,
    ships: Option<Ships>,
}

#[derive(Clone, Deserialize, Serialize)]
pub(super) struct Commander {
    name: String,
    credits: Option<u64>,
    debt: Option<u64>,
}

#[derive(Clone, Deserialize, Serialize)]
pub(super) struct Ship {
    pub(super) id: Option<u64>,
    name: Option<String>,
    modules: Option<BTreeMap<String, Option<Slot>>>,
}

#[derive(Clone, Deserialize, Serialize)]
struct Slot {
    module: Option<Named>,
}

#[derive(Clone, Deserialize, Serialize)]
struct Named {
    name: Option<String>,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(untagged)]
enum Ships {
    Array(Vec<Option<Ship>>),
    Indexed(BTreeMap<String, Option<Ship>>),
}

impl Profile {
    pub(super) fn system_name(&self) -> Option<&str> {
        self.last_system.as_ref()?.name.as_deref().map(str::trim).filter(|name| !name.is_empty())
    }

    pub(super) fn fleet_size(&self) -> Option<usize> {
        Some(match self.ships.as_ref()? {
            Ships::Array(ships) => ships.iter().flatten().count(),
            Ships::Indexed(ships) => ships.values().flatten().count(),
        })
    }

    pub(super) fn commander_name(&self) -> &str {
        &self.commander.name
    }

    pub(super) fn owned_ships(&self) -> Option<Box<dyn Iterator<Item = &Ship> + '_>> {
        Some(match self.ships.as_ref()? {
            Ships::Array(ships) => Box::new(ships.iter().flatten()),
            Ships::Indexed(ships) => Box::new(ships.values().flatten()),
        })
    }

    pub(super) fn credits(&self) -> Option<u64> {
        self.commander.credits
    }

    pub(super) fn debt(&self) -> Option<u64> {
        self.commander.debt
    }
}

impl Ship {
    pub(super) fn name(&self) -> Option<&str> {
        self.name.as_deref().filter(|s| !s.is_empty())
    }

    pub(super) fn fitted_modules(&self) -> impl Iterator<Item = (&str, &str)> {
        self.modules.iter().flatten().filter_map(|(name, slot)| {
            let module = slot.as_ref()?.module.as_ref()?.name.as_deref()?;
            (!module.is_empty()).then_some((name.as_str(), module))
        })
    }

    pub(super) fn fitted_research_equipment(&self) -> Option<serde_json::Value> {
        let modules = self.modules.as_ref()?;
        let fitted = |prefix: &str| modules.values().flatten().any(|slot| {
            slot.module.as_ref().and_then(|module| module.name.as_deref()).is_some_and(|name| {
                name.trim_start_matches('$').to_ascii_lowercase().starts_with(prefix)
            })
        });
        Some(serde_json::json!({
            "surface_scanner_listed": fitted("int_detailedsurfacescanner_"),
            "mining_laser_listed": fitted("hpt_mininglaser_"),
            "refinery_listed": fitted("int_refinery_"),
        }))
    }

    pub(super) fn module_count(&self) -> Option<usize> {
        Some(
            self.modules
                .as_ref()?
                .values()
                .flatten()
                .filter(|slot| {
                    slot.module
                        .as_ref()
                        .and_then(|module| module.name.as_deref())
                        .is_some_and(|name| !name.is_empty())
                })
                .count(),
        )
    }
}

#[derive(Clone, Deserialize, Serialize)]
pub(super) struct Market {
    pub(super) id: u64,
    pub(super) name: Option<String>,
    pub(super) commodities: Option<Vec<Commodity>>,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Commodity {
    pub(super) name: Option<String>,
    pub(super) buy_price: Option<u64>,
    pub(super) sell_price: Option<u64>,
    pub(super) stock: Option<u64>,
    pub(super) demand: Option<u64>,
}

#[derive(Clone, Deserialize, Serialize)]
pub(super) struct Shipyard {
    pub(super) id: u64,
    pub(super) name: Option<String>,
    ships: Option<ShipyardList>,
    modules: Option<Outfitting>,
    #[serde(default)]
    pub(super) ships_invalid: bool,
    #[serde(default)]
    pub(super) modules_invalid: bool,
}

#[derive(Clone, Deserialize, Serialize)]
struct ShipyardList {
    shipyard_list: Option<BTreeMap<String, Listing>>,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(untagged)]
enum Outfitting {
    Indexed(BTreeMap<String, Listing>),
    Array(Vec<Listing>),
}

#[derive(Clone, Deserialize, Serialize)]
struct Listing {
    name: Option<String>,
}

impl Shipyard {
    fn decode(bytes: &[u8]) -> Result<Self, Error> {
        #[derive(Deserialize)]
        struct Envelope {
            id: u64,
            name: Option<String>,
            ships: Option<serde_json::Value>,
            modules: Option<serde_json::Value>,
        }
        let raw: Envelope = serde_json::from_slice(bytes).map_err(|_| Error::Malformed)?;
        if raw.id == 0 { return Err(Error::NoData); }
        // One malformed inventory must not erase a usable sibling or become zero stock.
        let decode = |value: serde_json::Value| -> Option<Outfitting> {
            let listings = serde_json::from_value::<Outfitting>(value).ok()?;
            let named = |item: &Listing| item.name.as_ref().is_some_and(|n| !n.trim().is_empty());
            let valid = match &listings {
                Outfitting::Array(items) => items.iter().all(named),
                Outfitting::Indexed(items) => items.values().all(named),
            };
            valid.then_some(listings)
        };
        let ships = raw.ships.as_ref().and_then(|s| s.get("shipyard_list")).cloned().and_then(decode)
            .map(|list| ShipyardList { shipyard_list: Some(match list {
                Outfitting::Indexed(items) => items,
                Outfitting::Array(items) => items.into_iter().enumerate().map(|(i,item)| (i.to_string(),item)).collect(),
            }) });
        let ships_invalid = raw.ships.as_ref().is_some_and(|s| s.get("shipyard_list").is_some_and(|v| !v.is_null()) || !s.is_object()) && ships.is_none();
        let has_modules = raw.modules.is_some();
        let modules = raw.modules.and_then(decode);
        let modules_invalid = has_modules && modules.is_none();
        if ships.is_none() && modules.is_none() {
            return Err(if ships_invalid || modules_invalid { Error::Malformed } else { Error::Incomplete });
        }
        Ok(Self { id: raw.id, name: raw.name, ships, modules, ships_invalid, modules_invalid })
    }

    pub(super) fn ships_for_sale(&self) -> impl Iterator<Item = &str> {
        self.ships.iter().filter_map(|ships| ships.shipyard_list.as_ref())
            .flat_map(|ships| ships.values()).filter_map(|item| item.name.as_deref())
    }

    pub(super) fn modules_for_sale(&self) -> impl Iterator<Item = &str> {
        let (indexed, array) = match &self.modules {
            Some(Outfitting::Indexed(items)) => (Some(items.values()), None),
            Some(Outfitting::Array(items)) => (None, Some(items.iter())),
            None => (None, None),
        };
        indexed.into_iter().flatten().chain(array.into_iter().flatten())
            .filter_map(|item| item.name.as_deref())
    }

    pub(super) fn ship_count(&self) -> Option<usize> {
        Some(
            self.ships
                .as_ref()?
                .shipyard_list
                .as_ref()?
                .values()
                .filter(|item| item.name.is_some())
                .count(),
        )
    }

    pub(super) fn module_count(&self) -> Option<usize> {
        Some(match self.modules.as_ref()? {
            Outfitting::Indexed(items) => items.values().filter(|item| item.name.is_some()).count(),
            Outfitting::Array(items) => items.iter().filter(|item| item.name.is_some()).count(),
        })
    }
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Carrier {
    name: Option<CarrierName>,
    pub(super) current_star_system: Option<String>,
    pub(super) balance: Option<u64>,
    pub(super) fuel: Option<u64>,
}

#[derive(Clone, Deserialize, Serialize)]
struct CarrierName {
    callsign: Option<String>,
}

impl Carrier {
    pub(super) fn callsign(&self) -> Option<&str> {
        self.name.as_ref()?.callsign.as_deref()
    }
}

#[derive(Clone, Deserialize, Serialize)]
pub(super) enum Payload {
    Directory(Directory),
    Profile(Profile),
    Market(Market),
    Shipyard(Shipyard),
    Carrier(Carrier),
}

// Only fixed shape labels reach diagnostics. Never log field values or arbitrary keys.
fn shape(value: Option<&serde_json::Value>) -> &'static str {
    use serde_json::Value::*;
    match value {
        None => "missing",
        Some(Null) => "null",
        Some(Array(a)) if a.is_empty() => "empty-array",
        Some(Array(_)) => "array",
        Some(Object(_)) => "object",
        Some(String(_)) => "string",
        Some(Number(_)) => "number",
        Some(Bool(_)) => "boolean",
    }
}

fn carrier_response(bytes: &[u8]) -> Result<Carrier, Error> {
    use serde_json::Value;
    let mut value: Value = serde_json::from_slice(bytes).map_err(|e| {
        tracing::warn!(class = ?e.classify(), "Frontier carrier JSON");
        if bytes.iter().all(u8::is_ascii_whitespace) { Error::Incomplete } else { Error::Malformed }
    })?;
    let root = shape(Some(&value));
    let name = shape(value.get("name"));
    let callsign = shape(value.pointer("/name/callsign"));
    let balance = shape(value.get("balance"));
    let fuel = shape(value.get("fuel"));
    let system = shape(value.get("currentStarSystem"));
    let result = if value.is_null() || value.as_array().is_some_and(Vec::is_empty) {
        Err(Error::Incomplete)
    } else {
        for field in ["balance", "fuel"] {
            if let Some(slot) = value.get_mut(field)
                && let Some(s) = slot.as_str()
                && s.bytes().all(|b| b.is_ascii_digit())
                && let Ok(n) = s.parse::<u64>()
            {
                *slot = n.into();
            }
        }
        serde_json::from_value::<Carrier>(value).map_err(|_| Error::Malformed).and_then(|carrier| {
            if carrier.callsign().is_none_or(|s| s.trim().is_empty()) {
                Err(Error::Incomplete)
            } else {
                Ok(carrier)
            }
        })
    };
    if let Err(issue) = &result {
        tracing::warn!(root, name, callsign, balance, fuel, system, ?issue, "Frontier carrier shape");
    }
    result
}

impl Payload {
    pub(super) fn parse(endpoint: Endpoint, bytes: &[u8], scope: &Scope) -> Result<Self, Error> {
        let malformed = |_| Error::Malformed;
        Ok(match endpoint {
            Endpoint::Directory => {
                Self::Directory(serde_json::from_slice(bytes).map_err(malformed)?)
            }
            Endpoint::Profile => {
                let profile: Profile = serde_json::from_slice(bytes).map_err(malformed)?;
                if !profile
                    .commander
                    .name
                    .eq_ignore_ascii_case(&scope.commander)
                {
                    return Err(Error::Identity);
                }
                Self::Profile(profile)
            }
            Endpoint::Market => {
                let market: Market = serde_json::from_slice(bytes).map_err(malformed)?;
                if market.id == 0 {
                    return Err(Error::NoData);
                }
                Self::Market(market)
            }
            Endpoint::Shipyard => {
                Self::Shipyard(Shipyard::decode(bytes)?)
            }
            Endpoint::Carrier => Self::Carrier(carrier_response(bytes)?),
        })
    }
}

#[derive(Clone, Deserialize, Serialize)]
pub(super) struct Observation {
    pub(super) received: Timestamp,
    pub(super) source_time: Option<Timestamp>,
    pub(super) payload: Payload,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Evidence {
    Confirmed,
    Supplemental,
    UnknownAge,
    Stale,
    Conflict,
}

impl Evidence {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Confirmed => "Agrees with the local journal",
            Self::Supplemental => "Supplemental snapshot",
            Self::UnknownAge => "Gameplay observation time unknown",
            Self::Stale => "Stale",
            Self::Conflict => "Conflicts with the local journal",
        }
    }
}

impl Observation {
    pub(super) fn assess(&self, endpoint: Endpoint, local: &GameState, now: Timestamp) -> Evidence {
        if elapsed(self.received, now) >= endpoint.freshness()
            || self
                .source_time
                .is_some_and(|ts| elapsed(ts, now) >= endpoint.freshness())
        {
            return Evidence::Stale;
        }
        let station_match = |remote| {
            local
                .location
                .station
                .as_ref()
                .filter(|station| local.location.docked && station.market_id != 0)
                .map(|station| station.market_id == remote)
        };
        let (comparison, local_time) = match &self.payload {
            Payload::Profile(profile) => {
                let credit = local.history.credit_samples.last().zip(profile.credits());
                (
                    credit
                        .map(|((_, balance), remote)| u64::try_from(*balance).ok() == Some(remote)),
                    // The chart suppresses equal samples. Their newer observation
                    // time still supersedes a conflicting provider balance.
                    credit.map(|((at, _), _)| local.history.credit_observed_at.max(*at)),
                )
            }
            Payload::Market(market) => {
                (station_match(market.id), Some(local.location.last_arrival))
            }
            Payload::Shipyard(yard) => (station_match(yard.id), Some(local.location.last_arrival)),
            Payload::Carrier(carrier) => {
                let local_name =
                    (!local.carrier.callsign.is_empty()).then_some(local.carrier.callsign.as_str());
                (
                    local_name
                        .zip(carrier.callsign())
                        .map(|(a, b)| a.eq_ignore_ascii_case(b)),
                    Some(local.carrier.located),
                )
            }
            Payload::Directory(_) => return Evidence::Supplemental,
        };
        match (comparison, self.source_time) {
            (Some(false), Some(at)) if local_time.is_some_and(|ts| ts > at) => Evidence::Stale,
            (Some(false), _) => Evidence::Conflict,
            (Some(true), _) => Evidence::Confirmed,
            (None, Some(_)) => Evidence::Supplemental,
            (None, None) => Evidence::UnknownAge,
        }
    }
}

fn elapsed(from: Timestamp, to: Timestamp) -> Duration {
    Duration::from_secs(to.0.saturating_sub(from.0).max(0) as u64)
}
