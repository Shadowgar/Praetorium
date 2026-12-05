use std::cell::RefCell;
use std::time::Duration;
use crate::ai_tools::NexusTools;
use crate::pages::exobio::evidence::{Request, Search, regional_search};

use nexus_ai::{ToolHost, ToolSpec};
use serde_json::{Value, json};

use crate::objectives::opportunities::Activity;
use crate::objectives::executive::DecisionContext;
use crate::objectives::goal::{IncomeDomain, IncomeIntent};

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Report {
    lines: Vec<String>,
    pub(crate) regional: Vec<Search>,
    pub(crate) trades: Vec<TradeOpportunity>,
}

impl Report {
    #[cfg(test)]
    pub(crate) fn trade_fixture(value: &Value) -> Self {
        Self { lines: Vec::new(), regional: Vec::new(),
            trades: vec![TradeOpportunity::read(value, 20, Some(20_000)).unwrap()] }
    }

    pub(crate) fn summary(&self) -> String {
        self.lines.join("\n")
    }
}

pub(super) struct Research<'a> {
    tools: &'a dyn ToolHost,
    intent: &'a IncomeIntent,
    context: &'a DecisionContext,
    system: &'a str,
    journal_position: bool,
    results: RefCell<Vec<(IncomeDomain, String)>>,
    regional: Option<(&'a NexusTools, &'a Request, f64)>,
    surveys: RefCell<Vec<Search>>,
    trades: RefCell<Vec<TradeOpportunity>>,
    readiness: Option<Value>,
}

impl<'a> Research<'a> {
    pub(super) fn new(tools: &'a dyn ToolHost, context: &'a DecisionContext, journal_position: bool) -> Option<Self> {
        Some(Self {
            tools, context, intent: context.income.as_ref()?, system: context.system_name(),
            journal_position, results: RefCell::new(Vec::new()), regional: None, surveys: RefCell::new(Vec::new()), trades: RefCell::new(Vec::new()), readiness: None,
        })
    }

    pub(super) fn with_readiness(mut self, tools: &NexusTools) -> Self {
        if [IncomeDomain::Exploration, IncomeDomain::Mining].into_iter().any(|domain| self.permitted(domain)) {
            self.readiness = tools.income_readiness();
        }
        self
    }

    pub(super) fn with_regional(mut self, tools: &'a NexusTools, request: &'a Request, jump: f64) -> Self {
        self.regional = Some((tools, request, jump));
        self
    }

    fn survey(&self, cartography: bool) -> String {
        let Some((tools, request, jump)) = self.regional else {
            return "Regional survey requires scoped Spansh permission and verified coordinates.".into();
        };
        let radii = survey_radii(self.intent, jump);
        if self.intent.stay_in.is_some() {
            return "Regional Spansh search skipped under the single-system restriction.".into();
        }
        match tools.run_online(Duration::from_secs(16), regional_search(request, &tools.spansh, jump, radii, cartography)) {
            Ok(Ok(search)) => {
                let summary = format!("{} validated leads within {} ly. {}", search.leads.len(), search.radius, search.provenance());
                self.surveys.borrow_mut().push(search);
                summary
            }
            _ => "Regional source unavailable or timed out. Local evidence is still available.".into(),
        }
    }

    fn permitted(&self, domain: IncomeDomain) -> bool {
        self.intent.allows(domain) && self.intent.unresolved.is_empty()
    }

    // The caller controls geography. The agent can choose the order of the read-only queries.
    fn investigate(&self, domain: IncomeDomain) -> String {
        if let Some((_, line)) = self.results.borrow().iter().find(|(key, _)| *key == domain) {
            return line.clone();
        }
        let result = if !self.permitted(domain) {
            "Skipped under the saved conditions.".into()
        } else if self.intent.stay_in.as_ref().is_some_and(|system| !system.eq_ignore_ascii_case(self.system)) {
            "The verified journal location is outside the required system.".into()
        } else if self.intent.radius.as_ref().and_then(|(_, anchor)| anchor.as_ref())
            .is_some_and(|anchor| !anchor.eq_ignore_ascii_case(self.system))
        {
            "The stated radius has a different center. Travel and scope need verification.".into()
        } else {
            self.read_domain(domain)
        };
        self.results.borrow_mut().push((domain, result.clone()));
        result
    }

    fn radius(&self) -> u32 {
        self.intent.radius.as_ref().map_or(40, |(ly, _)| (*ly).min(100))
    }

    fn read_domain(&self, domain: IncomeDomain) -> String {
        let radius = self.radius();
        let same_system = self.intent.stay_in.is_some();
        let near = if same_system { 1 } else { radius };
        let (tool, args) = match domain {
            IncomeDomain::Trading => ("trade_routes", json!({"radius_ly": near, "max_hop_ly": near, "limit": 5, "fit_current_ship": true})),
            IncomeDomain::Mining => return self.mining(near, same_system),
            IncomeDomain::Exploration => {
                let local = self.context.offers.iter().find(|offer| offer.activity == Activity::Map)
                    .map_or_else(
                        || "No feasible local mapping candidate.".into(),
                        |offer| format!("{} · {}. {}", offer.destination, offer.outcome, offer.requires),
                    );
                return format!("{local} {}", self.survey(true));
            }
            IncomeDomain::Exobiology => ("exobiology_here", json!({})),
            IncomeDomain::Combat => ("conflicts_near", json!({"max_distance_ly": near, "limit": 4})),
        };

        if !self.journal_position && domain != IncomeDomain::Exobiology {
            return "Verified coordinates are unavailable for a regional lookup.".into();
        }
        let Ok(data) = self.tools.call(tool, &args) else {
            return "The local query was unavailable or exceeded its work budget.".into();
        };
        let rows = |key: &str| data[key].as_array().into_iter().flatten();
        let in_system = |row: &Value| {
            row["system"].as_str().is_some_and(|name| name.eq_ignore_ascii_case(self.system))
        };
        match domain {
            IncomeDomain::Trading => {
                let capacity = data["free_cargo_t"].as_i64().unwrap_or_default();
                let capital = data["capital_cr"].as_i64();
                let mut ranked = rows("routes").filter(|row| !same_system || in_system(&row["buy_at"]) && in_system(&row["sell_at"]))
                    .filter(|row| [ &row["buy_at"], &row["sell_at"] ].into_iter()
                        .all(|stop| stop["distance_ly"].as_f64().is_some_and(|distance| distance <= f64::from(near))))
                    .filter_map(|row| TradeOpportunity::read(row, capacity, capital))
                    .collect::<Vec<_>>();
                ranked.sort_by(|a, b| {
                    b.load_covered.cmp(&a.load_covered)
                        .then_with(|| b.margin.cmp(&a.margin))
                        .then_with(|| a.distance().total_cmp(&b.distance()))
                });
                let summary = ranked.iter().take(2).map(TradeOpportunity::line).collect::<Vec<_>>().join("\n");
                *self.trades.borrow_mut() = ranked;
                if summary.is_empty() {
                    format!("No usable local market pair in the {near} ly query with quotes up to 48 hours old.")
                } else {
                    summary
                }
            }
            IncomeDomain::Mining => unreachable!(),
            IncomeDomain::Exobiology => {
                let count = rows("bio_bodies").count();
                format!("{count} current-system bodies with recorded biological signals. {}", self.survey(false))
            }
            IncomeDomain::Combat => {
                let count = rows("conflicts").filter(|row| !same_system || in_system(row)).count();
                format!("{count} local conflict reports within {near} ly. No comparable payout or readiness estimate.")
            }
            IncomeDomain::Exploration => unreachable!(),
        }
    }

    fn mining(&self, radius: u32, same_system: bool) -> String {
        if !self.journal_position {
            return "Verified coordinates are unavailable for mining research.".into();
        }
        let mut results = Vec::new();
        // Bounded sample across laser and core commodities. A hotspot remains a lead.
        for commodity in ["Platinum", "Painite", "Low Temperature Diamonds", "Monazite"] {
            let Ok(data) = self.tools.call("mining_hotspots", &json!({
                "commodity": commodity, "max_distance_ly": radius, "limit": 4,
            })) else { continue };
            let eligible = |row: &&Value| {
                if same_system {
                    row["system"].as_str().is_some_and(|system| system.eq_ignore_ascii_case(self.system))
                } else {
                    row["distance_ly"].as_f64().is_some_and(|ly| ly <= f64::from(radius))
                }
            };
            let count = |key: &str| data[key].as_array().into_iter().flatten().filter(eligible).count();
            results.push(format!("{commodity} ({}/{} rings/buyers)", count("hotspots"), count("best_sell_prices")));
        }
        if results.is_empty() {
            "Mining data is unavailable.".into()
        } else {
            format!("Within {radius} ly: {}. Buyers use quotes up to 72 hours old. Yield, equipment readiness and time are unverified.", results.join(", "))
        }
    }

    pub(super) fn finish(&self, model_failed: bool) -> Report {
        let scope = if let Some(system) = &self.intent.stay_in {
            format!("Search limited to {system}.")
        } else if let Some((ly, anchor)) = &self.intent.radius {
            format!("Local database radius up to {} ly. Your maximum is {ly} ly from {}. Regional providers report their radius separately.", self.radius(), anchor.as_deref().unwrap_or(self.system))
        } else {
            format!("Local database radius {} ly from the verified location. Regional providers report their radius separately.", self.radius())
        };
        let mut lines = vec![scope];
        if model_failed {
            lines.push("Model advice unavailable. Showing the scoped native research.".into());
        }
        if let Some(minutes) = self.intent.minutes {
            lines.push(format!("Time limit: {minutes} min. Treat results without an estimated duration as leads."));
        }
        if !self.intent.unresolved.is_empty() {
            lines.push(format!("Conditions to clarify: {}.", self.intent.unresolved.join(", ")));
        }
        for domain in IncomeDomain::ALL {
            lines.push(format!("{} · {}", domain.label(), self.investigate(domain)));
        }
        if let Some(at) = self.readiness.as_ref().and_then(|evidence| evidence["frontier_observed_at"].as_str()) {
            lines.push(format!("Matched Frontier fleet and equipment snapshot at {at}. Listed equipment is supplemental. Mission readiness depends on journal evidence."));
        }
        Report { lines, regional: self.surveys.borrow().clone(), trades: self.trades.borrow().clone() }
    }
}

fn survey_radii(intent: &IncomeIntent, jump: f64) -> [u32; 2] {
    if let Some((ly, _)) = intent.radius {
        return [ly.min(160); 2];
    }
    let initial = (jump * 2.0).round().clamp(20.0, 80.0) as u32;
    [initial, initial * 2]
}

#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub(crate) struct TradeOpportunity {
    commodity: String,
    pickup: String,
    delivery: String,
    tonnes: u64,
    pickup_ly: f64,
    delivery_leg_ly: f64,
    gross: u64,
    capital: u64,
    margin: u64,
    oldest_quote_hours: f64,
    load_covered: bool,
    observed_delivery_seconds: Option<u64>,
    margin_per_observed_hour: Option<u64>,
    matched_dock_quote: Option<Value>,
    commodity_symbol: Option<String>,
    pickup_market: Option<crate::objectives::mission::commerce::Market>,
    delivery_market: Option<crate::objectives::mission::commerce::Market>,
    oldest_quote_unix: Option<i64>,
}

impl TradeOpportunity {
    fn read(row: &Value, capacity: i64, credits: Option<i64>) -> Option<Self> {
        let tonnes = row["tonnes"].as_u64().filter(|value| *value > 0)?;
        let buy = &row["buy_at"];
        let sell = &row["sell_at"];
        if buy["stock"].as_u64()? < tonnes || sell["demand"].as_u64()? < tonnes {
            return None;
        }
        let age = |stop: &Value| stop["age_hours"].as_f64().filter(|age| (0.0..=48.0).contains(age));
        let distance = |value: &Value| value.as_f64().filter(|distance| distance.is_finite() && *distance >= 0.0);
        let capital = tonnes.checked_mul(buy["price"].as_u64().filter(|value| *value > 0)?)?;
        let gross = tonnes.checked_mul(sell["price"].as_u64().filter(|value| *value > 0)?)?;
        let margin = gross.checked_sub(capital).filter(|value| *value > 0)?;
        let observed_delivery_seconds = row["observed_delivery_seconds"].as_u64()
            .filter(|seconds| (60..=3_600).contains(seconds));
        let market = |stop: &Value| Some(crate::objectives::mission::commerce::Market {
            system: stop["system"].as_str()?.into(), station: stop["station"].as_str()?.into(),
            address: stop["system_address"].as_u64()?, id: stop["market_id"].as_u64()?,
        });
        Some(Self {
            commodity: row["commodity"].as_str()?.into(),
            pickup: buy["station"].as_str()?.into(),
            delivery: sell["station"].as_str()?.into(),
            tonnes,
            pickup_ly: distance(&buy["distance_ly"])?,
            delivery_leg_ly: distance(&row["hop_ly"])?,
            gross,
            capital,
            margin,
            observed_delivery_seconds,
            margin_per_observed_hour: observed_delivery_seconds
                .and_then(|seconds| u64::try_from(u128::from(margin) * 3600 / u128::from(seconds)).ok()),
            oldest_quote_hours: age(buy)?.max(age(sell)?),
            load_covered: u64::try_from(capacity).is_ok_and(|available| available >= tonnes)
                && credits.and_then(|credits| u64::try_from(credits).ok()).is_some_and(|credits| credits >= capital),
            matched_dock_quote: row.get("frontier_quote").filter(|quote| quote["observed_at"].is_string()).cloned(),
            commodity_symbol: row["commodity_symbol"].as_str().map(nexus_galaxy::normalize_symbol),
            pickup_market: market(buy),
            delivery_market: market(sell),
            oldest_quote_unix: buy["observed_unix"].as_i64().zip(sell["observed_unix"].as_i64())
                .map(|(a, b)| a.min(b)).filter(|at| *at > 0),
        })
    }

    pub(crate) fn route(
        &self, game: &nexus_model::GameState, intent: &IncomeIntent, now: nexus_journal::Timestamp,
    ) -> Option<crate::objectives::mission::commerce::Trade> {
        use crate::objectives::mission::commerce::Trade;
        if !self.load_covered || !intent.allows(IncomeDomain::Trading) || !intent.unresolved.is_empty()
            || intent.minutes.is_some_and(|minutes| self.observed_delivery_seconds.is_none_or(|seconds| seconds > u64::from(minutes) * 60))
        {
            return None;
        }
        let pickup = self.pickup_market.as_ref()?;
        let delivery = self.delivery_market.as_ref()?;
        let oldest = self.oldest_quote_unix?;
        let symbol = self.commodity_symbol.as_ref()?;
        let ship = game.fleet.current()?;
        let cargo = &game.inventory.cargo;
        let session = game.cmdr.last_login;
        if !(0..48 * 3600).contains(&now.0.checked_sub(oldest)?)
            || ship.loadout_ts.is_zero() || ship.loadout_ts < session
            || cargo.updated.is_zero() || cargo.updated < session
            || game.location.on_foot || game.location.in_taxi || game.location.in_srv || game.location.multicrew
            || game.fleet.left_at.is_some()
            || game.location.system_address != pickup.address
            || !game.location.docked || game.location.station.as_ref()?.market_id != pickup.id
            || cargo.count(symbol) != 0
            || u64::try_from(i64::from(ship.cargo_capacity).checked_sub(cargo.total())?).ok()? < self.tonnes
            || u64::try_from(game.trade_capital()?).ok()? < self.capital
        {
            return None;
        }
        let route = Trade {
            pickup: pickup.clone(), delivery: delivery.clone(), symbol: symbol.clone(), commodity: self.commodity.clone(),
            tonnes: self.tonnes, ship_id: ship.id, quoted_cost: self.capital, quoted_gross: self.gross,
            oldest_quote_at: nexus_journal::Timestamp(oldest),
        };
        route.valid().then_some(route)
    }

    fn distance(&self) -> f64 {
        self.pickup_ly + self.delivery_leg_ly
    }

    pub(crate) fn line(&self) -> String {
        let number = nexus_data::names::group_unsigned;
        let readiness = if self.load_covered {
            "Recorded free hold space and capital cover this load."
        } else {
            "Free hold space or available capital is unverified or insufficient."
        };
        let quote = self.matched_dock_quote.as_ref().map_or_else(String::new, |quote| {
            let at = quote["observed_at"].as_str().unwrap_or_default();
            let field = |key: &str| quote[key].as_u64().map_or_else(|| "unknown".to_owned(), number);
            format!(" Matched Frontier dock quote at {at}: buy {} Cr, sell {} Cr, stock {}, demand {}.",
                field("buy_price"), field("sell_price"), field("stock"), field("demand"))
        });
        let timing = self.observed_delivery_seconds.zip(self.margin_per_observed_hour)
            .map_or_else(|| "Journey duration and Cr/hour are unavailable.".into(), |(seconds, rate)| {
                format!("Typical recorded dock-to-dock interval {:.1} min, implying {} Cr/hour commodity margin before travel costs.",
                    seconds as f64 / 60.0, number(rate))
            });
        format!(
            "Trade lead · {} t {} from {} to {} ({:.1} ly to pickup, {:.1} ly delivery leg). Estimated {} Cr gross, {} Cr commodity margin before travel and risk, {} Cr required. Oldest quote {:.1} h. {readiness} {timing} Full net is unknown.{quote}",
            self.tonnes, self.commodity, self.pickup, self.delivery, self.pickup_ly, self.delivery_leg_ly,
            number(self.gross), number(self.margin), number(self.capital), self.oldest_quote_hours,
        )
    }
}

impl ToolHost for Research<'_> {
    fn tools(&self) -> Vec<ToolSpec> {
        let domains: Vec<_> = IncomeDomain::ALL.into_iter().filter(|domain| self.permitted(*domain))
            .map(IncomeDomain::label).collect();
        if domains.is_empty() {
            return Vec::new();
        }
        vec![ToolSpec {
            name: "investigate_income".into(),
            description: "Investigate one permitted income domain using scoped, read-only specialist evidence. The tool fixes geography and restrictions locally. Treat leads and conditional estimates as such.".into(),
            parameters: json!({
                "type": "object",
                "properties": {"domain": {"type": "string", "enum": domains}},
                "required": ["domain"],
                "additionalProperties": false
            }),
        }]
    }

    fn call(&self, name: &str, args: &Value) -> Result<Value, String> {
        if name != "investigate_income" || args.as_object().is_none_or(|args| args.len() != 1) {
            return Err("Use investigate_income with a single domain argument.".into());
        }
        let domain = args["domain"].as_str().and_then(|name| {
            IncomeDomain::ALL.into_iter().find(|domain| domain.label() == name && self.permitted(*domain))
        }).ok_or("The domain is outside the authorized research scope.")?;
        let summary = self.investigate(domain);
        if domain == IncomeDomain::Trading {
            let trades = self.trades.borrow();
            return Ok(json!({"domain": domain.label(), "evidence": summary,
                "trade_leads": &trades[..trades.len().min(2)]}));
        }
        let readiness = matches!(domain, IncomeDomain::Exploration | IncomeDomain::Mining)
            .then_some(self.readiness.as_ref()).flatten();
        Ok(json!({"domain": domain.label(), "evidence": summary, "supplemental_readiness": readiness}))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trade_income_evidence_rejects_stale_or_insufficient_quotes() {
        let mut route = json!({
            "commodity": "Gold", "tonnes": 10, "hop_ly": 6.0,
            "buy_at": {"station":"A", "price":100, "distance_ly":2.0, "stock":10, "age_hours":1.0},
            "sell_at": {"station":"B", "price":300, "demand":10, "age_hours":48.1}
        });
        assert!(TradeOpportunity::read(&route, 15, Some(2000)).is_none());
        route["sell_at"]["age_hours"] = json!(1.0);
        route["sell_at"]["demand"] = json!(9);
        assert!(TradeOpportunity::read(&route, 15, Some(2000)).is_none());
        route["sell_at"]["demand"] = json!(10);
        assert!(TradeOpportunity::read(&route, 15, Some(2000)).unwrap().line().contains("2,000 Cr commodity margin"));
        route["observed_delivery_seconds"] = json!(600);
        let measured = TradeOpportunity::read(&route, 15, Some(2000)).unwrap();
        assert_eq!(measured.margin_per_observed_hour, Some(12_000));
        assert!(measured.line().contains("10.0 min"));
    }
}
