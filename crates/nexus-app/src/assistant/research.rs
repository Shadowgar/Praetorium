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
    frontier_readiness_at: Option<String>,
    regional_status: Vec<String>,
    pub(crate) regional: Vec<Search>,
    pub(crate) trades: Vec<TradeOpportunity>,
    pub(crate) mining: Vec<MiningLead>,
}

impl Report {
    #[cfg(test)]
    pub(crate) fn trade_fixture(value: &Value) -> Self {
        Self { lines: Vec::new(), frontier_readiness_at: None, regional_status: Vec::new(), regional: Vec::new(),
            trades: vec![TradeOpportunity::read(value, 20, Some(20_000)).unwrap()], mining: Vec::new() }
    }

    #[cfg(test)]
    pub(crate) fn mining_fixture(data: &Value) -> Self {
        Self { lines: Vec::new(), frontier_readiness_at: None, regional_status: Vec::new(), regional: Vec::new(), trades: Vec::new(),
            mining: vec![MiningLead::read(data, data["hotspots"].as_array().unwrap().iter(),
                data["best_sell_prices"].as_array().unwrap().iter()).unwrap()] }
    }

    pub(crate) fn summary(&self) -> String {
        let mut summary = self.public_summary();
        for quote in self.trades.iter().take(2).filter_map(TradeOpportunity::frontier_line) {
            summary.push('\n');
            summary.push_str(&quote);
        }
        if let Some(at) = &self.frontier_readiness_at {
            summary.push_str(&format!("\nMatched Frontier fleet and equipment snapshot at {at}. Listed equipment is supplemental. Mission readiness depends on journal evidence."));
        }
        summary
    }

    pub(crate) fn disable_regional(&mut self) {
        self.regional.clear();
        self.regional_status = vec!["Automatic Spansh research is off in Accounts & Sync.".into()];
    }

    pub(crate) fn public_summary(&self) -> String {
        self.lines.iter().chain(&self.regional_status).cloned().collect::<Vec<_>>().join("\n")
    }
}

/// A decision may fill specific evidence gaps after native discovery. Its tools
/// cannot change the planner's validated choices or choose a different region.
pub(super) struct DecisionEvidence<'a> {
    tools: &'a dyn ToolHost,
    context: &'a DecisionContext,
    report: &'a Report,
    allow_frontier: bool,
}

impl<'a> DecisionEvidence<'a> {
    pub(super) fn new(tools: &'a dyn ToolHost, context: &'a DecisionContext, report: &'a Report, allow_frontier: bool) -> Self {
        Self { tools, context, report, allow_frontier }
    }

    fn queries(&self) -> Vec<&'static str> {
        let Some(intent) = &self.context.income else { return Vec::new() };
        if !intent.unresolved.is_empty() {
            return Vec::new();
        }
        let mut queries = vec!["comparison", "fleet", "capital"];
        let survey = self.context.offers.iter().any(|offer| matches!(
            offer.activity, Activity::Map | Activity::Sample | Activity::Survey | Activity::Travel
        ));
        if survey && intent.allows(IncomeDomain::Exploration) {
            queries.push("cartographics");
        }
        if survey && intent.allows(IncomeDomain::Exobiology) {
            queries.push("vista");
        }
        queries
    }

    fn fleet(&self) -> Result<Value, String> {
        let summary = self.tools.call("fleet", &json!({}))?;
        Ok(json!({
            "ships": summary["ships"], "ships_known": summary["ships_known"],
            "ships_omitted": summary["ships_omitted"], "source": "Local journal",
            "caveat": "Ship capabilities depend on observed loadouts. Check ship location, transfer time and fitted equipment before committing."
        }))
    }

    fn capital(&self) -> Result<Value, String> {
        let status = self.tools.call("commander", &json!({}))?;
        Ok(json!({
            "credits": status["credits"], "ship": status["ship"],
            "cargo_snapshot_at": status["cargo_snapshot_at"], "source": "Local journal",
            "caveat": "Verify up-to-date balance and cargo before committing capital."
        }))
    }

    fn outlet(&self, service: &str) -> Result<Value, String> {
        let intent = self.context.income.as_ref().ok_or("No income scope.")?;
        let system = self.context.system_name();
        let same = intent.stay_in.as_deref();
        if same.is_some_and(|name| !system.eq_ignore_ascii_case(name))
            || intent.radius.as_ref().and_then(|(_, anchor)| anchor.as_ref())
                .is_some_and(|anchor| !system.eq_ignore_ascii_case(anchor))
        {
            return Err("An outlet lookup from the current location would be outside the saved area.".into());
        }
        let radius = same.map_or_else(|| intent.radius.as_ref().map_or(40, |(ly, _)| (*ly).min(100)), |_| 0);
        let answer = self.tools.call("nearest_service", &json!({
            "service": service, "max_distance_ly": radius, "exclude_carriers": true, "limit": 3,
        }))?;
        let stations: Vec<_> = answer["stations"].as_array().into_iter().flatten().filter(|row| {
            same.is_none_or(|system| row["system"].as_str().is_some_and(|name| name.eq_ignore_ascii_case(system)))
        }).take(3).collect();
        Ok(json!({"service": service, "stations": stations,
            "source": "Local station catalog", "radius_ly": radius,
            "caveat": "Catalog evidence only. Verify station access and redemption in game."}))
    }
}

impl ToolHost for DecisionEvidence<'_> {
    fn tools(&self) -> Vec<ToolSpec> {
        let queries = self.queries();
        if queries.is_empty() { return Vec::new(); }
        vec![ToolSpec {
            name: "investigate_income".into(),
            description: "Read the completed native comparison, journal fleet (owned alternatives, location and observed loadout), available capital, or nearby scoped redemption services. Use the evidence to evaluate preparation and longer-term alternatives. Tool results do not authorize a mission or a purchase.".into(),
            parameters: json!({"type":"object","properties":{"check":{"type":"string","enum":queries}},
                "required":["check"],"additionalProperties":false}),
        }]
    }

    fn call(&self, name: &str, args: &Value) -> Result<Value, String> {
        let check = args["check"].as_str().filter(|check| self.queries().contains(check));
        if name != "investigate_income" || args.as_object().is_none_or(|args| args.len() != 1) {
            return Err("Use a single permitted evidence check.".into());
        }
        match check {
            Some("comparison") => Ok(json!({"scope": self.context.system_name(), "findings": if self.allow_frontier { self.report.summary() } else { self.report.public_summary() }})),
            Some("fleet") => self.fleet(),
            Some("capital") => self.capital(),
            Some("vista") => self.outlet("vista_genomics"),
            Some("cartographics") => self.outlet("universal_cartographics"),
            _ => Err("That check is outside the authorized scope.".into()),
        }
    }
}

pub(super) struct Research<'a> {
    tools: &'a dyn ToolHost,
    intent: &'a IncomeIntent,
    context: &'a DecisionContext,
    system: &'a str,
    journal_position: bool,
    results: RefCell<Vec<(IncomeDomain, String)>>,
    trades: RefCell<Vec<TradeOpportunity>>,
    mining: RefCell<Vec<MiningLead>>,
    readiness: Option<Value>,
}

impl<'a> Research<'a> {
    pub(super) fn new(tools: &'a dyn ToolHost, context: &'a DecisionContext, journal_position: bool) -> Option<Self> {
        Some(Self {
            tools, context, intent: context.income.as_ref()?, system: context.system_name(),
            journal_position, results: RefCell::new(Vec::new()), trades: RefCell::new(Vec::new()), mining: RefCell::new(Vec::new()), readiness: None,
        })
    }

    pub(super) fn with_readiness(mut self, tools: &NexusTools) -> Self {
        if [IncomeDomain::Exploration, IncomeDomain::Mining].into_iter().any(|domain| self.permitted(domain)) {
            self.readiness = tools.income_readiness();
        }
        self
    }

    pub(super) fn regional(
        &self,
        tools: &NexusTools,
        request: Option<&Request>,
        allowed: bool,
        jump: f64,
        report: &mut Report,
    ) {
        let domains: Vec<_> = [IncomeDomain::Exploration, IncomeDomain::Exobiology]
            .into_iter().filter(|domain| self.permitted(*domain)).collect();
        if domains.is_empty() {
            return;
        }
        let scope_matches = self.intent.stay_in.is_none()
            && self.intent.radius.as_ref().and_then(|(_, anchor)| anchor.as_ref())
                .is_none_or(|name| self.system.eq_ignore_ascii_case(name));
        if !scope_matches {
            report.regional_status.push("Regional Spansh research skipped under the saved area restriction.".into());
            return;
        }
        let Some(request) = request.filter(|_| allowed) else {
            report.regional_status.push(if allowed {
                "Spansh needs a verified journal location with coordinates. Local results are available.".into()
            } else {
                "Automatic Spansh research is off in Accounts & Sync.".into()
            });
            return;
        };
        let radii = survey_radii(self.intent, jump);
        let lookup = |domain| async move {
            let result = tokio::time::timeout(Duration::from_secs(45),
                regional_search(request, &tools.spansh, jump, radii, domain == IncomeDomain::Exploration)).await;
            (domain, result)
        };
        let result = tools.run_provider_lookup(Duration::from_secs(50), async {
            match domains.as_slice() {
                [first, second] => {
                    let (first, second) = tokio::join!(lookup(*first), lookup(*second));
                    vec![first, second]
                }
                [only] => vec![lookup(*only).await],
                _ => Vec::new(),
            }
        });
        match result {
            Ok(results) => for (domain, result) in results {
                let status = match result {
                    Ok(Ok(search)) => {
                        let status = format!("{} validated leads within {} ly. {}", search.leads.len(), search.radius, search.provenance());
                        report.regional.push(search);
                        status
                    }
                    Ok(Err(error)) => {
                        tracing::warn!(activity = domain.label(), reason = %error, "Income research: Spansh provider error");
                        "Provider lookup failed. Local results are available.".into()
                    }
                    Err(_) => {
                        tracing::warn!(activity = domain.label(), "Income research: Spansh lookup timed out");
                        "Spansh did not complete the lookup within 45 seconds. Local results are available.".into()
                    }
                };
                report.regional_status.push(format!("{} / Spansh: {status}", domain.label()));
            },
            Err(reason) => report.regional_status.push(format!("Regional Spansh research: {reason}")),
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
                return local;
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
                format!("{count} current-system bodies with recorded biological signals.")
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
            if let Some(lead) = MiningLead::read(
                &data,
                data["hotspots"].as_array().into_iter().flatten().filter(eligible),
                data["best_sell_prices"].as_array().into_iter().flatten().filter(eligible),
            ) {
                self.mining.borrow_mut().push(lead);
            }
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
        let frontier_readiness_at = self.readiness.as_ref()
            .and_then(|evidence| evidence["frontier_observed_at"].as_str()).map(str::to_owned);
        Report { lines, frontier_readiness_at, regional_status: Vec::new(), regional: Vec::new(),
            trades: self.trades.borrow().clone(), mining: self.mining.borrow().clone() }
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
    margin_per_hour_range: Option<[u64; 2]>,
    delivery_time_range: Option<[u64; 2]>,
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
        let times = serde_json::from_value::<[u64; 3]>(row["observed_delivery_times_s"].clone()).ok()
            .filter(|[low, middle, high]| (60..=3_600).contains(low) && *low <= *middle && *middle <= *high && *high <= 3_600);
        let observed_delivery_seconds = times.map(|times| times[1]);
        let rate = |seconds: u64| u64::try_from(u128::from(margin) * 3600 / u128::from(seconds)).ok();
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
            margin_per_observed_hour: observed_delivery_seconds.and_then(rate),
            margin_per_hour_range: times.and_then(|[low, _, high]| Some([rate(high)?, rate(low)?])),
            delivery_time_range: times.map(|[low, _, high]| [low, high]),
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
        allow_frontier: bool,
    ) -> Option<crate::objectives::mission::commerce::Trade> {
        use crate::objectives::mission::commerce::Trade;
        if !self.load_covered || !intent.allows(IncomeDomain::Trading) || !intent.unresolved.is_empty()
            || intent.minutes.is_some_and(|minutes| self.delivery_time_range.is_none_or(|[_, slow]| slow > u64::from(minutes) * 60))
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
            || cargo.count(symbol) != 0
            || u64::try_from(i64::from(ship.cargo_capacity).checked_sub(cargo.total())?).ok()? < self.tonnes
            || u64::try_from(game.trade_capital()?).ok()? < self.capital
        {
            return None;
        }
        let at_pickup = game.location.docked && game.location.system_address == pickup.address
            && game.location.station.as_ref().is_some_and(|station| station.market_id == pickup.id);
        // A fresh matching journal market is authoritative. Frontier can flag a risk only when
        // the game has no matching current quote.
        if at_pickup {
            let journal_market = game.market.as_ref().filter(|market| {
                market.market_id == pickup.id && market.timestamp >= game.location.last_arrival
                    && market.timestamp <= game.last_event
            });
            let quote = journal_market.and_then(|market| market.items.iter().find(|item| item.symbol() == *symbol));
            let capital = u64::try_from(game.trade_capital()?).ok()?;
            let covers = |stock: Option<u64>, price: Option<u64>| {
                stock.is_some_and(|stock| stock >= self.tonnes)
                    && price.filter(|price| *price > 0).and_then(|price| price.checked_mul(self.tonnes))
                        .is_some_and(|cost| cost <= capital && cost < self.gross)
            };
            if let Some(item) = quote {
                if !covers(item.stock.and_then(|stock| stock.try_into().ok()), item.buy_price.try_into().ok()) {
                    return None;
                }
            } else if journal_market.is_some() {
                return None;
            } else if allow_frontier && let Some(quote) = self.matched_dock_quote.as_ref()
                .filter(|quote| {
                    quote["market_id"].as_u64() == Some(pickup.id)
                        && quote["observed_at"].as_str().and_then(nexus_journal::Timestamp::parse)
                            .is_some_and(|at| now.0.checked_sub(at.0).is_some_and(|age| (0..900).contains(&age)))
                        && quote["stock"].as_u64().is_some() && quote["buy_price"].as_u64().is_some()
                })
                && !covers(quote["stock"].as_u64(), quote["buy_price"].as_u64())
            {
                return None;
            }
        }
        let route = Trade {
            pickup: pickup.clone(), delivery: delivery.clone(), symbol: symbol.clone(), commodity: self.commodity.clone(),
            tonnes: self.tonnes, ship_id: ship.id, quoted_cost: self.capital, quoted_gross: self.gross,
            oldest_quote_at: nexus_journal::Timestamp(oldest),
            travel_to_pickup: !at_pickup,
            mining: false,
        };
        route.valid().then_some(route)
    }

    fn distance(&self) -> f64 {
        self.pickup_ly + self.delivery_leg_ly
    }

    pub(crate) fn comparable_margin_rate(&self) -> Option<[u64; 2]> {
        self.margin_per_hour_range
    }

    pub(crate) fn pickup_distance_ly(&self) -> f64 { self.pickup_ly }

    pub(crate) fn line(&self) -> String {
        let number = nexus_data::names::group_unsigned;
        let readiness = if self.load_covered {
            "Recorded free hold space and capital cover this load."
        } else {
            "Free hold space or available capital is unverified or insufficient."
        };
        let timing = self.delivery_time_range.zip(self.margin_per_hour_range)
            .map_or_else(|| "Journey duration and Cr/hour are unavailable.".into(), |([fast, slow], [low, high])| {
                format!("Recorded delivery intervals {:.1}–{:.1} min imply {}–{} Cr/hour commodity margin before operating costs.",
                    fast as f64 / 60.0, slow as f64 / 60.0, number(low), number(high))
            });
        format!(
            "Trade lead · {} t {} from {} to {} ({:.1} ly to pickup, {:.1} ly delivery leg). Estimated {} Cr gross, {} Cr commodity margin before travel and risk, {} Cr required. Oldest quote {:.1} h. {readiness} {timing} Full net is unknown.",
            self.tonnes, self.commodity, self.pickup, self.delivery, self.pickup_ly, self.delivery_leg_ly,
            number(self.gross), number(self.margin), number(self.capital), self.oldest_quote_hours,
        )
    }
    pub(crate) fn frontier_line(&self) -> Option<String> {
        let quote = self.matched_dock_quote.as_ref()?;
        let at = quote["observed_at"].as_str()?;
        let field = |key: &str| quote[key].as_u64().map_or_else(|| "unknown".to_owned(), nexus_data::names::group_unsigned);
        Some(format!("Matched Frontier dock quote at {at}: buy {} Cr, sell {} Cr, stock {}, demand {}.",
            field("buy_price"), field("sell_price"), field("stock"), field("demand")))
    }

}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct MiningLead {
    source: crate::objectives::mission::commerce::Market,
    buyer: crate::objectives::mission::commerce::Market,
    symbol: String,
    commodity: String,
    quote_at: nexus_journal::Timestamp,
    gross: u64,
    ring_from_origin_ly: f64,
    buyer_from_origin_ly: f64,
}

impl MiningLead {
    fn read<'a>(
        data: &Value, rings: impl Iterator<Item = &'a Value>, buyers: impl Iterator<Item = &'a Value>,
    ) -> Option<Self> {
        use crate::objectives::mission::commerce::Market;
        let symbol = data["commodity_symbol"].as_str()?;
        // This is a one-tonne laser-mining proof. Core-only deposits remain research leads.
        let suitable_ring = match symbol {
            "platinum" | "painite" => "Metallic",
            "lowtemperaturediamond" | "lowtemperaturediamonds" => "Icy",
            _ => return None,
        };
        let (source, ring_from_origin_ly) = rings.filter(|ring| {
            ring["ring_type"].as_str().is_some_and(|kind| kind.eq_ignore_ascii_case(suitable_ring))
        }).filter_map(|ring| {
            let station = ring["ring"].as_str()?;
            Some((Market {
                system: ring["system"].as_str()?.into(), station: station.into(),
                address: ring["system_address"].as_u64().filter(|id| *id > 0)?, id: 0,
            }, ring["distance_ly"].as_f64()?))
        }).next()?;
        let (buyer, buyer_from_origin_ly, gross, quote_at) = buyers.filter(|buyer| {
            buyer["fleet_carrier"].as_bool() == Some(false) && buyer["demand"].as_u64().is_some_and(|demand| demand >= 1)
        }).filter_map(|buyer| {
            let market = Market {
                system: buyer["system"].as_str()?.into(), station: buyer["station"].as_str()?.into(),
                address: buyer["system_address"].as_u64()?, id: buyer["market_id"].as_u64()?,
            };
            market.valid().then_some((market, buyer["distance_ly"].as_f64()?,
                buyer["price"].as_u64().filter(|price| *price > 0)?,
                nexus_journal::Timestamp(buyer["observed_unix"].as_i64()?)))
        }).next()?;
        Some(Self { source, buyer, symbol: symbol.into(), commodity: data["commodity"].as_str()?.into(),
            quote_at, gross, ring_from_origin_ly, buyer_from_origin_ly })
    }

    pub(crate) fn route(
        &self, game: &nexus_model::GameState, intent: &IncomeIntent, now: nexus_journal::Timestamp,
    ) -> Option<crate::objectives::mission::commerce::Trade> {
        use crate::objectives::mission::commerce::Trade;
        let ship = game.fleet.current()?;
        let cargo = &game.inventory.cargo;
        let fitted = |prefix: &str| ship.modules.iter().any(|module| {
            module.on && module.health.is_finite() && module.health > 0.0
                && module.item.to_ascii_lowercase().starts_with(prefix)
        });
        if !intent.allows(IncomeDomain::Mining) || !intent.unresolved.is_empty() || intent.minutes.is_some()
            || !(0..72 * 3600).contains(&now.0.checked_sub(self.quote_at.0)?)
            || ship.loadout_ts.is_zero() || ship.loadout_ts < game.cmdr.last_login
            || !fitted("hpt_mininglaser_") || !fitted("int_refinery_")
            || game.location.on_foot || game.location.in_taxi || game.location.in_srv || game.location.multicrew
            || game.fleet.left_at.is_some()
            || cargo.updated.is_zero() || cargo.updated < game.cmdr.last_login
            || cargo.count(&self.symbol) != 0 || i64::from(ship.cargo_capacity) <= cargo.total()
        {
            return None;
        }
        let route = Trade {
            pickup: self.source.clone(), delivery: self.buyer.clone(), symbol: self.symbol.clone(),
            commodity: self.commodity.clone(), tonnes: 1, ship_id: ship.id, quoted_cost: 0,
            quoted_gross: self.gross, oldest_quote_at: self.quote_at, travel_to_pickup: true, mining: true,
        };
        route.valid().then_some(route)
    }

    pub(crate) fn ring_distance_ly(&self) -> f64 { self.ring_from_origin_ly }

    pub(crate) fn line(&self) -> String {
        format!("{} Cr quoted gross for one tonne. Ring {:.1} ly and buyer {:.1} ly from the current system. The journal records an enabled mining laser and refinery. Yield, operating costs and duration are unknown.",
            nexus_data::names::group_unsigned(self.gross), self.ring_from_origin_ly, self.buyer_from_origin_ly)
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
        route["observed_delivery_times_s"] = json!([600, 750, 900]);
        let measured = TradeOpportunity::read(&route, 15, Some(2000)).unwrap();
        assert_eq!(measured.comparable_margin_rate(), Some([8_000, 12_000]));
        assert!(measured.line().contains("10.0–15.0 min"));
    }
}
