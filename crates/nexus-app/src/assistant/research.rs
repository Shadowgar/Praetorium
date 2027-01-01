mod fleet;
pub(super) use fleet::roles as fitted_roles;
use std::cell::RefCell;
use std::time::Duration;
use crate::ai_tools::NexusTools;
use crate::pages::exobio::evidence::{Request, Search, regional_search};

use nexus_ai::{ToolHost, ToolSpec};
use serde_json::{Value, json};

use crate::objectives::opportunities::{Activity, Opportunity};
use crate::objectives::valuation;
use crate::objectives::executive::DecisionContext;
use crate::objectives::goal::{IncomeDomain, IncomeIntent};

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Report {
    pub(super) fleet: Vec<fleet::Alternative>,
    lines: Vec<String>,
    frontier_readiness_at: Option<String>,
    pub(super) regional_status: Vec<String>,
    pub(crate) regional: Vec<Search>,
    pub(crate) trades: Vec<TradeOpportunity>,
    pub(crate) mining: Vec<MiningLead>,
}

impl Report {
    #[cfg(test)]
    pub(crate) fn trade_fixture(value: &Value) -> Self {
        Self { fleet: Vec::new(), lines: Vec::new(), frontier_readiness_at: None, regional_status: Vec::new(), regional: Vec::new(),
            trades: vec![TradeOpportunity::read(value, 20, Some(20_000)).unwrap()], mining: Vec::new() }
    }

    #[cfg(test)]
    pub(crate) fn mining_fixture(data: &Value) -> Self {
        Self { fleet: Vec::new(), lines: Vec::new(), frontier_readiness_at: None, regional_status: Vec::new(), regional: Vec::new(), trades: Vec::new(),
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

    pub(super) fn log_coverage(&self) {
        use crate::pages::exobio::evidence::Kind;
        tracing::info!(
            trade_candidates = self.trades.len(),
            mining_leads = self.mining.len(),
            exploration_leads = self.regional.iter().filter(|search| search.kind == Kind::Cartography)
                .map(|search| search.leads.len()).sum::<usize>(),
            exobiology_leads = self.regional.iter().filter(|search| search.kind != Kind::Cartography)
                .map(|search| search.leads.len()).sum::<usize>(),
            "Income research coverage"
        );
    }

    pub(crate) fn public_summary(&self) -> String {
        self.lines.iter().chain(&self.regional_status).cloned().collect::<Vec<_>>().join("\n")
    }
}

/// Read-only evidence for a decision. The worker records the exact native steps
/// returned to the model, which can then propose a conditional sequence of those steps.
pub(super) struct DecisionEvidence<'a> {
    tools: &'a dyn ToolHost,
    context: &'a DecisionContext,
    report: &'a Report,
    allow_frontier: bool,
    candidates: RefCell<Vec<Opportunity>>,
    regional: Option<(&'a NexusTools, &'a Request, f64)>,
    jump: Option<f64>,
    fuel: Option<valuation::Fuel>,
    mining_equipment: Option<MiningEquipment>,
    owned: RefCell<Vec<u64>>,
}

pub(super) fn personalize(tools: &NexusTools, search: &mut Search) {
    let Ok(model) = tools.model_in_scope() else {
        search.leads.clear();
        return;
    };
    let Some(game) = model.active().filter(|_| model.verified_fid().is_some()) else {
        search.leads.clear();
        return;
    };
    let personal = crate::objectives::evidence::PersonalSurvey::new(game);
    search.leads.retain_mut(|lead| personal.remaining(search.kind, lead));
}

impl<'a> DecisionEvidence<'a> {
    pub(super) fn new(tools: &'a dyn ToolHost, context: &'a DecisionContext, report: &'a Report, allow_frontier: bool) -> Self {
        Self { tools, context, report, allow_frontier, candidates: RefCell::default(), regional: None, jump: None, fuel: None,
            mining_equipment: None, owned: RefCell::default() }
    }

    pub(super) fn with_regional(mut self, tools: &'a NexusTools, request: &'a Request, jump: f64) -> Self {
        self.regional = Some((tools, request, jump));
        self
    }

    pub(super) fn with_fuel(mut self, fuel: Option<valuation::Fuel>) -> Self {
        self.fuel = fuel;
        self
    }

    pub(super) fn with_jump(mut self, jump: Option<f64>) -> Self {
        self.jump = jump;
        self
    }

    pub(super) fn with_mining_equipment(mut self, equipment: Option<MiningEquipment>) -> Self {
        self.mining_equipment = equipment;
        self
    }

    pub(super) fn candidates(&self) -> std::cell::Ref<'_, Vec<Opportunity>> {
        self.candidates.borrow()
    }

    fn register(&self, cards: Vec<Opportunity>) -> Value {
        let mut candidates = self.candidates.borrow_mut();
        for card in &cards {
            if !candidates.iter().any(|known| known.id == card.id) {
                candidates.push(card.clone());
            }
        }
        json!(cards)
    }

    fn publish(&self, check: &str, activity: Activity, rows: Vec<(String, String)>) -> Value {
        let start = self.candidates.borrow().len();
        self.register(rows.into_iter().take(6).enumerate().map(|(index, (destination, detail))| Opportunity {
            target: None,
            activity, id: format!("{check}/{}", start + index), destination,
            action: detail, evidence: String::new(), outcome: String::new(), requires: String::new(),
        }).collect())
    }

    pub(super) fn packet(&self, mut packet: Value) -> Value {
        let choices = packet["choices"].as_array_mut().map(std::mem::take).unwrap_or_default();
        let mut baseline = self.baseline();
        // Keep coverage for every allowed domain even when observations contain long labels.
        for detail in baseline.as_object_mut().into_iter().flatten().map(|(_, value)| value) {
            if let Some(text) = detail.as_str() {
                *detail = json!(&text[..text.floor_char_boundary(text.len().min(430))]);
            }
        }
        if let Some(best) = self.report.fleet.first() {
            baseline["stored_ship_check"] = json!(best.summary());
        }
        packet["research"] = baseline;
        let maximum = nexus_ai::agent::MAX_QUESTION_BYTES;
        for optional in ["mission", "shared_preferences"] {
            if packet.to_string().len() <= maximum { break; }
            packet[optional] = json!([]);
        }
        for mut choice in choices {
            for (key, limit) in [("action", 80), ("observed", 90), ("estimate", 165), ("requires", 110)] {
                if let Some(text) = choice[key].as_str() {
                    choice[key] = json!(&text[..text.floor_char_boundary(text.len().min(limit))]);
                }
            }
            packet["choices"].as_array_mut().unwrap().push(choice);
            if packet.to_string().len() > maximum {
                packet["choices"].as_array_mut().unwrap().pop();
                break;
            }
        }
        packet
    }

    fn baseline(&self) -> Value {
        use crate::pages::exobio::evidence::Kind;
        let Some(intent) = self.context.income.as_ref() else { return json!({}) };
        let summary = |domain: IncomeDomain| {
            let prefix = format!("{} · ", domain.label());
            self.report.lines.iter().find_map(|line| line.strip_prefix(&prefix)).unwrap_or("No evidence recorded.")
        };
        let survey = |domain: IncomeDomain| {
            let mapping = domain == IncomeDomain::Exploration;
            let pick = self.report.regional.iter().filter(|search| (search.kind == Kind::Cartography) == mapping)
                .flat_map(|search| search.leads.iter().map(move |lead| (search, lead)))
                .filter(|(_, lead)| self.context.survey_available(&lead.system, &lead.body, !mapping))
                .filter_map(|(search, lead)| Some((search, lead, f64::from_bits(lead.distance?))))
                .max_by_key(|(search, lead, _)| valuation::survey_rank(lead,search.kind,self.jump,self.fuel,None));
            let Some((search, lead, distance)) = pick else {
                let status = self.report.regional_status.iter()
                    .find(|line| line.starts_with(domain.label()))
                    .map(String::as_str)
                    .or_else(|| self.report.regional_status.first().map(String::as_str))
                    .unwrap_or("No regional lead published.");
                return format!("{} {}", summary(domain), status);
            };
            let duration = valuation::survey(lead,search.kind,self.jump,None).map(|s|s.total)
                .map_or_else(|| "Duration unverified".into(), |[low, high]| format!("{low}–{high} min illustrative round trip"));
            let (equipment, outlet) = if mapping {
                ("Detailed Surface Scanner", "Universal Cartographics")
            } else {
                ("Artemis suit and Genetic Sampler", "Vista Genomics")
            };
            format!("{} / {}, {distance:.1} ly. {} Cr estimated before costs; {duration}. Verify {equipment}, access and {outlet}. {} ly Spansh search on {}. {}",
                lead.system, lead.body, valuation::remaining(lead,search.kind).map_or_else(|| "unknown".into(),|v|v.to_string()), search.radius, search.requested_at().to_iso(),
                if mapping { "Payout depends on mapping." } else { "First-logged bonus unverified." })
        };
        let trade = || self.report.trades.first().map_or_else(|| summary(IncomeDomain::Trading).to_owned(), |route| {
            let timing = route.cycle_estimate(self.jump).map_or_else(|| "Duration unknown".into(),
                |([low, high], _, _)| format!("{low}–{high} min estimated through sale"));
            format!("{} t {} from {} to {}. {} Cr margin before costs. Needs {} Cr and free hold. {:.1} ly to pickup, {:.1} ly to buyer; {timing}. Local market quotes up to {:.1} h old. Verify prices and stock.",
                route.tonnes, route.commodity, route.pickup, route.delivery, route.margin, route.capital,
                route.pickup_ly, route.delivery_leg_ly, route.oldest_quote_hours)
        });
        let mut result = json!({});
        for (key, domain) in [
            ("trading", IncomeDomain::Trading), ("mining", IncomeDomain::Mining),
            ("exploration", IncomeDomain::Exploration), ("exobiology", IncomeDomain::Exobiology),
        ] {
            if !intent.allows(domain) { continue; }
            // Timed decisions can only cite projected, feasible trips.
            if intent.minutes.is_some() {
                result[key] = json!(self.context.offers.iter().find(|o| self.context.can_accept(&o.id)
                    && o.outcome.starts_with(domain.label())).map_or("No verified complete trip in this window.", |o| o.outcome.as_str()));
                continue;
            }
            let line = match domain {
                IncomeDomain::Trading => trade(),
                IncomeDomain::Mining => self.report.mining.first().map_or_else(
                    || summary(domain).to_owned(), |lead| lead.line(self.mining_equipment)),
                _ => survey(domain),
            };
            result[key] = json!(line);
        }
        result
    }

    fn radius(&self, default: u32) -> Result<u32, String> {
        let intent = self.context.income.as_ref().ok_or("No income scope.")?;
        let here = self.context.system_name();
        if intent.stay_in.as_ref().is_some_and(|name| !name.eq_ignore_ascii_case(here))
            || intent.radius.as_ref().and_then(|(_, anchor)| anchor.as_deref()).is_some_and(|name| !name.eq_ignore_ascii_case(here))
        {
            return Err("The current system is outside the saved search scope.".into());
        }
        Ok(if intent.stay_in.is_some() { 0 } else { intent.radius.as_ref().map_or(default, |(ly, _)| (*ly).min(default)) })
    }

    fn survey_steps(&self, domain: IncomeDomain, expand: bool) -> Result<Value, String> {
        use crate::pages::exobio::evidence::Kind;
        let cartography = domain == IncomeDomain::Exploration;
        let max = self.radius(160)?;
        let mut searches: Vec<_> = self.report.regional.iter().filter(|search| {
            (search.kind == Kind::Cartography) == cartography && search.radius <= max
        }).cloned().collect();
        let mut expansion_issue = None;
        if expand && let Some((tools, request, jump)) = self.regional
            && max > searches.iter().map(|search| search.radius).max().unwrap_or(0)
        {
            match tools.run_provider_lookup(Duration::from_secs(22),
                regional_search(request, &tools.spansh, jump, [max; 2], cartography)) {
                Ok(Ok(mut search)) => { personalize(tools, &mut search); searches.push(search); },
                _ => expansion_issue = Some("The wider Spansh search failed or timed out. Showing available evidence."),
            }
        } else if expand && self.regional.is_none() {
            expansion_issue = Some("Wider Spansh research needs verified coordinates in a live game session.");
        }
        let mut leads = searches.iter().flat_map(|search| search.leads.iter().map(move |lead| (search, lead)))
            .filter(|(search,lead)| self.context.income.as_ref().is_some_and(|i| i.permits_target(&lead.system)
                && i.minutes.is_none_or(|limit| valuation::survey(lead,search.kind,self.jump,None)
                    .is_some_and(|s| s.total[1] + if cartography {6} else {10} <= u64::from(limit)))))
            .filter(|(_, lead)| lead.distance.is_some()
                && self.context.survey_available(&lead.system, &lead.body, !cartography)).collect::<Vec<_>>();
        leads.sort_by_cached_key(|(search,lead)|std::cmp::Reverse(
            valuation::survey_rank(lead,search.kind,self.jump,self.fuel,None)));
        let mut seen = Vec::new();
        let rows = leads.into_iter().filter(|(_, lead)| {
            let key = (&lead.system, &lead.body);
            if seen.contains(&key) { false } else { seen.push(key); true }
        }).take(6).map(|(search, lead)| {
            let distance = lead.distance.map(f64::from_bits).unwrap_or_default();
            let estimated = valuation::remaining(lead,search.kind);
            let units = nexus_data::names::group_unsigned;
            let equipment = if cartography { "Detailed Surface Scanner" } else { "Artemis suit, Genetic Sampler and landing access" };
            let basis = if cartography { "estimated mapping payout" } else { "base reward, first-logged bonus unverified" };
            let scenario = self.jump.and_then(|jump| {
                let scenario = valuation::survey(lead,search.kind,Some(jump),None)?;
                let [fast, slow] = scenario.total;
                let cap = self.context.income.as_ref()?.minutes;
                if cap.is_some_and(|cap| slow > u64::from(cap)) {
                    return Some("The illustrative duration can exceed the saved time limit.".into());
                }
                let rate = scenario.gross_hourly.map_or_else(|| "gross rate unknown".into(),
                    |[lo,hi]| format!("{}-{} gross Cr/hour before operating costs",units(lo),units(hi)));
                let costs = valuation::cost_line(scenario.budget(estimated,self.fuel,None));
                Some(format!("{fast}-{slow} min and {rate}. {} {costs}",scenario.assumptions()))
            }).unwrap_or_else(|| "Full duration and hourly return are unverified.".into());
            Opportunity {
                target: Some(crate::objectives::opportunities::ReviewTarget::System(lead.system.clone())),
                activity: Activity::Travel,
                id: crate::objectives::opportunities::survey_id(&lead.system, &lead.body, !cartography),
                destination: format!("{} · {}", lead.system, lead.body),
                action: format!("Travel {distance:.1} ly to survey the body."),
                evidence: valuation::source(lead, &search.provenance()),
                outcome: format!("{} Cr {basis}. {scenario}", estimated.map_or_else(|| "unknown".into(),units)),
                requires: format!("Verify {equipment}, the route and the redemption outlet before leaving."),
            }
        }).collect();
        Ok(json!({"candidates": self.register(rows),
            "requires_verification": true, "expansion_issue": expansion_issue, "operating_costs": "Only after-fuel rates deduct estimated fuel. Refit, transfers and other costs remain unknown."}))
    }

    fn intent_fits_trade(&self, route: &TradeOpportunity, jump: Option<f64>) -> bool {
        self.context.income.as_ref().is_some_and(|intent| {
            intent.minutes.is_none_or(|limit| route.cycle_estimate(jump)
                .is_some_and(|([_,slow],_,_)| slow + 6 <= u64::from(limit)))
                && route.delivery_market.as_ref().is_some_and(|m| intent.permits_target(&m.system))
        })
    }

    fn expanded_trade(&self, ship: Option<u64>) -> Result<Value, String> {
        if ship.is_some() && self.context.income.as_ref().is_some_and(|i| i.ship.is_some()) {
            return Err("The commander restricted the ship.".into());
        }
        if ship.is_some_and(|id| !self.owned.borrow().contains(&id)) {
            return Err("Read the fleet first and use a reported owned ship with a recorded cargo loadout.".into());
        }
        let radius = self.radius(100)?;
        if radius == 0 { return Err("A wider trade search conflicts with the saved system restriction.".into()); }
        let mut args = json!({"radius_ly": radius, "max_hop_ly": radius, "fit_current_ship": ship.is_none(), "limit": 6});
        if let Some(id) = ship { args["scenario_owned_ship"] = json!(id); }
        let answer = self.tools.call("trade_routes", &args)?;
        let jump = if ship.is_some() { answer["scenario_jump_ly"].as_f64() } else { self.jump };
        let condition = if ship.is_some() {
            "Conditional on transferring or reaching and switching ships, after transferring current cargo. Transfer, preparation and operating costs are unverified."
        } else {
            "Check both quotes before buying."
        };
        let mut routes = answer["routes"].as_array().into_iter().flatten()
            .filter(|row| [&row["buy_at"], &row["sell_at"]].iter().all(|stop| {
                stop["distance_ly"].as_f64().is_some_and(|ly| (0.0..=f64::from(radius)).contains(&ly))
            })).filter_map(|row| TradeOpportunity::read(row, answer["free_cargo_t"].as_i64().unwrap_or(0), answer["capital_cr"].as_i64()))
            .collect::<Vec<_>>();
        routes.retain(|route| route.load_covered && self.intent_fits_trade(route, jump));
        routes.sort_by_key(|route| std::cmp::Reverse(route.margin));
        let rows = routes.iter().filter(|route| route.pickup_market.as_ref().zip(route.delivery_market.as_ref())
            .is_some_and(|(pickup, destination)| pickup.id != 0 && destination.id != 0
                && pickup.address != 0 && destination.address != 0)).map(|route| {
                let pickup = route.pickup_market.as_ref().unwrap();
                let delivery = route.delivery_market.as_ref().unwrap();
                (format!("Trade {} to {}", route.commodity, delivery.system), format!("{} Pickup system {}. Sale system {}. {condition}",
                    format_args!("{} {}", route.line(), route.cycle_estimate(jump).map_or_else(String::new, |(_, _, line)| line)),
                    pickup.system, delivery.system))
            }).collect();
        let category = ship.map_or_else(|| "expanded_trade".to_owned(), |id| format!("owned_trade_{id}"));
        Ok(json!({"candidates": self.publish(&category, Activity::Trade, rows),
            "radius_ly": radius, "source": "Local galaxy market database"}))
    }

    fn queries(&self) -> Vec<&'static str> {
        let Some(intent) = &self.context.income else { return Vec::new() };
        if !intent.unresolved.is_empty() {
            return Vec::new();
        }
        let mut queries = vec!["comparison", "capital"];
        if intent.ship.is_none() { queries.push("fleet"); }
        queries.extend(["outfitting", "shipyard"]);
        if intent.allows(IncomeDomain::Exploration) {
            queries.extend(["cartographics", "exploration", "expanded_exploration"]);
            if self.regional.is_some() { queries.push("refit_mapping"); }
        }
        if intent.allows(IncomeDomain::Exobiology) {
            queries.extend(["vista", "exobiology", "expanded_exobiology"]);
        }
        if intent.allows(IncomeDomain::Trading) {
            queries.push("expanded_trade");
        }
        if intent.allows(IncomeDomain::Mining) {
            queries.push("mining");
            if self.regional.is_some() { queries.push("refit_mining"); }
        }
        queries
    }

    fn fleet(&self) -> Result<Value, String> {
        let summary = self.tools.call("fleet", &json!({}))?;
        let mut alternatives = Vec::new();
        self.radius(100)?;
        for ship in summary["ships"].as_array().into_iter().flatten() {
            if ship["current"].as_bool() != Some(false) { continue; }
            let Some(id) = ship["id"].as_u64() else { continue };
            let (Some(hull), Some(system), Some(station)) = (ship["type"].as_str(), ship["where"]["system"].as_str(), ship["where"]["station"].as_str()) else { continue; };
            if ship["cargo_capacity_t"].as_u64().is_some_and(|t| t > 0) {
                self.owned.borrow_mut().push(id);
            }
            let at_origin = system.eq_ignore_ascii_case(self.context.system_name());
            let switch = match (at_origin, ship["where"]["in_transit"].as_bool(), ship["where"]["arrives_in_min"].as_u64()) {
                (_, Some(true), Some(minutes)) => format!("Journal estimates {minutes} min remaining on the reported transfer; confirm arrival."),
                (true, _, _) => "Travel to the listed station if needed and verify docking, ship access and cost before switching.".into(),
                _ => "Check whether the ship can be transferred to a station within your allowed area. Transfer time and price are unverified.".into(),
            };
            alternatives.push((format!("Prepare owned {hull}"), format!("Journal lists {station} in {system}. {switch} Verify the fitted equipment and cargo capacity before departing.")));
        }
        Ok(json!({
            "candidates": self.publish("fleet", Activity::Prepare, alternatives),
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

    fn refit(&self, check: &str, modules: &[&str]) -> Result<Value, String> {
        if self.regional.is_none() { return Err("Automatic Spansh research is unavailable.".into()); }
        let radius = self.radius(100)?;
        let result = self.tools.call("where_to_buy", &json!({
            "items": modules, "carriers": false, "max_age_days": 7
        }))?;
        let credits = self.tools.call("commander", &json!({})).ok().and_then(|row| row["credits"].as_u64());
        let rows = result["sell_everything"].as_array().into_iter().flatten().filter_map(|row| {
            let station = row["station"].as_str()?;
            let system = row["system"].as_str()?;
            let distance = row["distance_ly"].as_f64().filter(|ly| (0.0..=f64::from(radius)).contains(ly))?;
            if radius == 0 && !system.eq_ignore_ascii_case(self.context.system_name()) { return None; }
            let cost = (row["items_without_price"].as_u64().unwrap_or(0) == 0).then(|| row["cost_cr"].as_u64()).flatten();
            let cost_note = cost.map_or_else(|| "Complete preparation cost unavailable.".into(), |cost| {
                let affordable = credits.map_or("Available balance is unverified.", |balance| if balance >= cost {
                    "Recorded credits cover the listed module price."
                } else {
                    "Listed module price exceeds recorded credits."
                });
                format!("{} Cr listed module cost. {affordable}", nexus_data::names::group_unsigned(cost))
            });
            let age = row["data_age_days"].as_u64().map_or_else(|| "age unavailable".into(), |days| format!("{days} d old"));
            Some((format!("Check outfitting at {station}"), format!(
                "{} in {system}, {distance:.1} ly. Spansh lists {} ({age}). {cost_note} Verify fit, stock and other equipment before purchase.",
                station, modules.join(", "))))
        }).collect();
        Ok(json!({"candidates": self.publish(check, Activity::Prepare, rows), "source": "Spansh outfitting listings"}))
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
        let domain = match service {
            "vista_genomics" => Some(IncomeDomain::Exobiology),
            "universal_cartographics" => Some(IncomeDomain::Exploration),
            _ => None,
        };
        let rows = stations.iter().filter_map(|station| {
            let name = station["station"].as_str()?;
            let system = station["system"].as_str()?;
            let purpose = if domain.is_some() { "Redeem at" } else { "Check preparation at" };
            let limits = if domain.is_some() { "Confirm service access and the in-system journey." } else {
                "Service listed. Verify ship or module availability, fitted equipment and price in game."
            };
            Some((format!("{purpose} {name}"), format!("{name} in {system}. {limits} Source: local station catalog.")))
        }).collect();
        let activity = if domain.is_some() { Activity::Redeem } else { Activity::Prepare };
        Ok(json!({"service": service, "stations": stations,
            "candidates": self.publish(service, activity, rows), "source": "Local station catalog", "radius_ly": radius,
            "caveat": "Catalog evidence only. Verify station access and redemption in game."}))
    }
}

impl ToolHost for DecisionEvidence<'_> {
    fn tools(&self) -> Vec<ToolSpec> {
        let queries = self.queries();
        if queries.is_empty() { return Vec::new(); }
        vec![ToolSpec {
            name: "investigate_income".into(),
            description: "Investigate income strategy using market routes (expanded_trade), mining leads, regional destination evidence (exploration/exobiology or expanded variants), alternative owned ships (fleet), capital, preparation services or redemption outlets. Returns evidence and native candidate IDs for conditional opportunities. Use only returned IDs.".into(),
            parameters: json!({"type":"object","properties":{"check":{"type":"string","enum":queries},
                "ship_id":{"type":"integer","description":"Only for expanded_trade. First look up the owned ship with fleet."}},
                "required":["check"],"additionalProperties":false}),
        }]
    }

    fn call(&self, name: &str, args: &Value) -> Result<Value, String> {
        let check = self.queries().into_iter().find(|check| Some(*check) == args["check"].as_str());
        let ship = args.get("ship_id").and_then(Value::as_u64);
        if name != "investigate_income" || args.as_object().is_none_or(|args| args.len() != if ship.is_some() { 2 } else { 1 })
            || (ship.is_some() && check != Some("expanded_trade")) {
            return Err("Use a single permitted evidence check.".into());
        }
        let before = self.candidates.borrow().len();
        let mut result = match check {
            Some("comparison") => {
                let choices = &self.context.offers[..self.context.offers.len().min(6)];
                let mut candidates = self.candidates.borrow_mut();
                for choice in choices {
                    if !candidates.iter().any(|known| known.id == choice.id) {
                        candidates.push(choice.clone());
                    }
                }
                Ok(json!({
                    "findings": self.baseline(),
                    "candidates": choices.iter().map(|candidate| json!({
                        "id": candidate.id, "destination": candidate.destination,
                        "activity": candidate.activity, "actionable": self.context.can_accept(&candidate.id),
                        "estimate": candidate.outcome, "requires": candidate.requires,
                    })).collect::<Vec<_>>(),
                    "local_readiness": self.allow_frontier.then(|| self.report.summary()),
                }))
            }
            Some("fleet") => self.fleet(),
            Some("capital") => self.capital(),
            Some("vista") => self.outlet("vista_genomics"),
            Some("cartographics") => self.outlet("universal_cartographics"),
            Some("outfitting") => self.outlet("outfitting"),
            Some("refit_mapping") => self.refit("refit_mapping", &["Detailed Surface Scanner"]),
            Some("refit_mining") => self.refit("refit_mining", &["1D Mining Laser", "2A Refinery"]),
            Some("shipyard") => self.outlet("shipyard"),
            Some("exploration") => self.survey_steps(IncomeDomain::Exploration, false),
            Some("exobiology") => self.survey_steps(IncomeDomain::Exobiology, false),
            Some("expanded_exploration") => self.survey_steps(IncomeDomain::Exploration, true),
            Some("expanded_exobiology") => self.survey_steps(IncomeDomain::Exobiology, true),
            Some("expanded_trade") => self.expanded_trade(ship),
            Some("mining") => {
                let rows = self.report.mining.iter().map(|lead| {
                    (format!("Check {} mining", lead.commodity), lead.line(self.mining_equipment))
                }).collect();
                Ok(json!({"candidates": self.publish("mining", Activity::Mining, rows),
                    "caveat": "One-tonne sale value only. Extraction rate and full operating costs are unknown."}))
            }
            _ => Err("That check is outside the authorized scope.".into()),
        };
        if result.as_ref().is_ok_and(|value| value.to_string().len() > nexus_ai::agent::MAX_RESULT_CHARS) {
            self.candidates.borrow_mut().truncate(before);
            result = Err("Evidence exceeded the response limit. Choose a narrower check.".into());
        }
        tracing::info!(check = check.unwrap_or("unavailable"), success = result.is_ok(), "Income tool check");
        result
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
    fleet: Vec<fleet::Alternative>,
    readiness: Option<Value>,
}

impl<'a> Research<'a> {
    pub(super) fn new(tools: &'a dyn ToolHost, context: &'a DecisionContext, journal_position: bool) -> Option<Self> {
        Some(Self {
            tools, context, intent: context.income.as_ref()?, system: context.system_name(),
            journal_position, results: RefCell::new(Vec::new()), trades: RefCell::new(Vec::new()), mining: RefCell::new(Vec::new()), fleet: Vec::new(), readiness: None,
        })
    }

    pub(super) fn with_readiness(mut self, tools: &NexusTools) -> Self {
        if self.intent.unresolved.is_empty() && self.journal_position {
            self.fleet = fleet::compare(tools, self.tools, self.intent, self.radius());
        }
        if [IncomeDomain::Exploration, IncomeDomain::Mining].into_iter().any(|domain| self.permitted(domain)) {
            self.readiness = tools.income_readiness();
        }
        self
    }

    pub(super) fn regional(
        &self,
        tools: &NexusTools,
        request: Option<&Request>,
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
        let Some(request) = request else {
            report.regional_status.push("Spansh needs a verified journal location with coordinates. Local results are available.".into());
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
                    Ok(Ok(mut search)) => {
                        personalize(tools, &mut search);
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
        let mut args = args;
        if domain == IncomeDomain::Trading {
            if let Some(limit) = self.intent.budget { args["capital_cr"] = json!(limit); }
            args["limit"] = json!(3);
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
        let requested;
        let sample = if let Some(item) = self.intent.commodity.as_deref() {
            requested = [item];
            requested.as_slice()
        } else {
            &["Platinum", "Painite", "Low Temperature Diamonds", "Tritium", "Monazite"][..]
        };
        for &commodity in sample {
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
            for ring in data["hotspots"].as_array().into_iter().flatten().filter(eligible).take(4) {
                for buyer in data["best_sell_prices"].as_array().into_iter().flatten().filter(eligible).take(8) {
                    if let Some(lead) = MiningLead::read(&data, std::iter::once(ring), std::iter::once(buyer))
                        && !self.mining.borrow().contains(&lead) {
                        self.mining.borrow_mut().push(lead);
                    }
                }
            }
        }
        if results.is_empty() {
            "Mining data is unavailable.".into()
        } else {
            format!("Within {radius} ly: {}. Buyers use quotes up to 72 hours old. Yield, equipment readiness and time are unverified.", results.join(", "))
        }
    }

    pub(super) fn finish(&self) -> Report {
        let scope = if let Some(system) = &self.intent.stay_in {
            format!("Search limited to {system}.")
        } else if let Some((ly, anchor)) = &self.intent.radius {
            format!("Local database radius up to {} ly. Your maximum is {ly} ly from {}. Regional providers report their radius separately.", self.radius(), anchor.as_deref().unwrap_or(self.system))
        } else {
            format!("Local database radius {} ly from the verified location. Regional providers report their radius separately.", self.radius())
        };
        let mut lines = vec![scope];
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
        lines.extend(self.fleet.iter().map(|a| a.summary()));
        Report { fleet: self.fleet.clone(), lines, frontier_readiness_at, regional_status: Vec::new(), regional: Vec::new(),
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
    buyer_ly: Option<f64>,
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
    #[serde(skip)]
    pads: [Option<char>; 2],
    pickup_market: Option<crate::objectives::mission::commerce::Market>,
    delivery_market: Option<crate::objectives::mission::commerce::Market>,
    oldest_quote_unix: Option<i64>,
}

impl TradeOpportunity {
    pub(super) fn verified_line(row:&Value, data:&Value) -> Option<String> {
        let t = Self::read(row,data["free_cargo_t"].as_i64()?,data["capital_cr"].as_i64())?;
        let pad = |v:&Value| v.as_str()?.chars().next();
        if !t.load_covered || !crate::ai_tools::route_pads_fit(pad(&data["station_search_pad"]),pad(&row["buy_at"]["max_pad"]),pad(&row["sell_at"]["max_pad"])) {return None;}
        let number = nexus_data::names::group_unsigned;
        Some(format!("{} t {} · {} in {} to {} in {}. Buy for {} Cr, sell for {} Cr. Commodity margin {} Cr before expenses. Verify both quotes and access.",
            t.tonnes,t.commodity,t.pickup,t.pickup_market?.system,t.delivery,t.delivery_market?.system,number(t.capital),number(t.gross),number(t.margin)))
    }

    fn read(row: &Value, capacity: i64, credits: Option<i64>) -> Option<Self> {
        let tonnes = row["tonnes"].as_u64().filter(|value| *value > 0)?;
        let buy = &row["buy_at"];
        let sell = &row["sell_at"];
        // Ordinary trade research excludes mobile carriers. Recheck supplied
        // records at ingestion as well as the local search boundary.
        if [buy, sell].iter().any(|s| s["fleet_carrier"] == true
            || s["docking_access"]["status"] == "restricted") {
            return None;
        }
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
            buyer_ly: distance(&sell["distance_ly"]),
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
            pads: [buy,sell].map(|stop| stop["max_pad"].as_str().and_then(|pad| pad.parse().ok())),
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
        {
            return None;
        }
        let pickup = self.pickup_market.as_ref()?;
        let delivery = self.delivery_market.as_ref()?;
        if !intent.permits_target(&delivery.system) || !intent.matches_ship(game.fleet.current()) {
            return None;
        }
        let oldest = self.oldest_quote_unix?;
        let symbol = self.commodity_symbol.as_ref()?;
        let ship = game.fleet.current()?;
        let required = crate::finder::ship_pad(game);
        if self.pads.iter().any(Option::is_some)
            && !crate::ai_tools::route_pads_fit(required, self.pads[0], self.pads[1])
        {
            return None;
        }
        let cargo = &game.inventory.cargo;
        let session = game.cmdr.last_login;
        if game.awaiting_loadout || ship.loadout_ts>game.last_event || cargo.updated>game.last_event
            || !(0..48 * 3600).contains(&now.0.checked_sub(oldest)?)
            || ship.loadout_ts.is_zero() || ship.loadout_ts < session
            || cargo.updated.is_zero() || cargo.updated < session
            || game.location.on_foot || game.location.in_taxi || game.location.in_srv || game.location.multicrew
            || game.fleet.left_at.is_some()
            || cargo.count(symbol) != 0
            || u64::try_from(i64::from(ship.cargo_capacity).checked_sub(cargo.total())?).ok()? < self.tonnes
        {
            return None;
        }
        if intent.stay_in.is_some() && (pickup.address!=game.location.system_address || delivery.address!=game.location.system_address)
            || intent.radius.as_ref().is_some_and(|(ly,anchor)| {
                anchor.as_ref().is_some_and(|name|!game.location.system.eq_ignore_ascii_case(name))
                    || self.pickup_ly>f64::from(*ly)
                    || (delivery.address!=game.location.system_address && self.buyer_ly.unwrap_or_else(||self.distance())>f64::from(*ly))
            }) {return None;}
        let at_pickup = game.location.docked && game.location.system_address == pickup.address
            && game.location.station.as_ref().is_some_and(|station| station.market_id == pickup.id);
        if at_pickup {
            let station = game.location.station.as_ref()?;
            if crate::station::station_time(game,station).is_none()
                || !game.location.system.eq_ignore_ascii_case(&pickup.system)
                || !station.name.eq_ignore_ascii_case(&pickup.station) {
                return None;
            }
        }
        // A fresh matching journal market is authoritative. Frontier can flag a risk only when
        // the game has no matching current quote.
        let mut cost = self.capital;
        if at_pickup {
            let journal_market = crate::station::local_market(game)
                .filter(|market| market.timestamp <= game.last_event);
            if journal_market.is_some_and(|market| !(0..48*3600).contains(&now.0.saturating_sub(market.timestamp.0))) {
                return None;
            }
            let quote = journal_market
                .and_then(|market| crate::station::offer(market, symbol));
            let purchase = |stock: Option<u64>, price: Option<u64>| {
                stock.filter(|s| *s >= self.tonnes)?;
                price.filter(|v| *v > 0)?.checked_mul(self.tonnes)
            };
            if let Some(item) = quote {
                cost = purchase(
                    item.stock.and_then(|stock| stock.try_into().ok()),
                    item.buy_price.try_into().ok(),
                )?;
            } else if journal_market.is_some() {
                return None;
            } else if allow_frontier && let Some(quote) = self.matched_dock_quote.as_ref()
                .filter(|quote| {
                    quote["market_id"].as_u64() == Some(pickup.id)
                        && quote["observed_at"].as_str().and_then(nexus_journal::Timestamp::parse)
                            .is_some_and(|at| now.0.checked_sub(at.0).is_some_and(|age| (0..900).contains(&age)))
                        && quote["stock"].as_u64().is_some() && quote["buy_price"].as_u64().is_some()
                })
            {
                cost = purchase(quote["stock"].as_u64(), quote["buy_price"].as_u64())?;
            }
        }
        if cost >= self.gross
            || u64::try_from(game.trade_capital()?.checked_sub(ship.rebuy.max(0))?).ok()? < cost
        {
            return None;
        }
        let route = Trade {
            pickup: pickup.clone(),
            delivery: delivery.clone(),
            symbol: symbol.clone(),
            commodity: self.commodity.clone(),
            tonnes: self.tonnes,
            ship_id: ship.id,
            quoted_cost: cost,
            quoted_gross: self.gross,
            oldest_quote_at: nexus_journal::Timestamp(oldest),
            travel_to_pickup: !at_pickup,
            mining: false, reserved: 0, carrier:false, limpets:None, method:Default::default(),
        };
        route.valid().then_some(route)
    }

    pub(crate) fn repriced(&self, cost: u64) -> Self {
        let mut updated = self.clone();
        if cost != self.capital {
            updated.capital = cost;
            updated.margin = self.gross.saturating_sub(cost);
            let rate =
                |s: u64| u64::try_from(u128::from(updated.margin) * 3600 / u128::from(s)).ok();
            updated.margin_per_observed_hour = self.observed_delivery_seconds.and_then(rate);
            updated.margin_per_hour_range = self
                .delivery_time_range
                .and_then(|[lo, hi]| Some([rate(hi)?, rate(lo)?]));
        }
        updated
    }

    fn distance(&self) -> f64 {
        self.pickup_ly + self.delivery_leg_ly
    }

    pub(crate) fn comparable_margin_rate(&self) -> Option<[u64; 2]> {
        self.margin_per_hour_range
    }

    pub(crate) fn cycle_estimate(&self, jump: Option<f64>) -> Option<([u64; 2], [u64; 2], String)> {
        let jump = jump.filter(|jump| (1.0..=1_000.0).contains(jump))?;
        if !(0.0..=1_000.0).contains(&self.pickup_ly) || !(0.0..=1_000.0).contains(&self.delivery_leg_ly) {
            return None;
        }
        let leg = |ly: f64, range: f64| (ly / range).ceil() as u64;
        let pickup = |range| leg(self.pickup_ly, range);
        let delivery = |range| leg(self.delivery_leg_ly, range);
        let slower = jump * 0.65;
        // Include both dockings and transactions when estimating without paired journal timings.
        let (fast, slow, basis) = if let Some([fast, slow]) = self.delivery_time_range {
            (fast / 60 + pickup(jump) * 2, slow.div_ceil(60) + pickup(slower) * 3, "observed delivery intervals plus estimated pickup travel")
        } else {
            ((pickup(jump) + delivery(jump)) * 2 + 8, (pickup(slower) + delivery(slower)) * 3 + 24,
                "2-3 min per jump and 8-24 min total for station approaches, docking and transactions")
        };
        let rate = |minutes: u64| u64::try_from(u128::from(self.margin) * 60 / u128::from(minutes.max(1))).ok();
        let bounds = [rate(slow)?, rate(fast)?];
        let number = nexus_data::names::group_unsigned;
        Some(([fast, slow], bounds, format!(
            "Travel to pickup through sale scenario: {fast}-{slow} min, {}-{} Cr/hour commodity margin before operating costs ({basis}). Actual route and costs are unverified.",
            number(bounds[0]), number(bounds[1]),
        )))
    }

    pub(crate) fn trade_legs(&self)->[f64;2]{[self.pickup_ly,self.delivery_leg_ly]}

    pub(crate) fn pickup_distance_ly(&self) -> f64 { self.pickup_ly }

    pub(crate) fn line(&self) -> String {
        let number = nexus_data::names::group_unsigned;
        let readiness = if self.load_covered {
            "Recorded free hold space and capital cover this load."
        } else {
            "Free hold space or available capital is unverified or insufficient."
        };
        let timing = self.delivery_time_range.zip(self.margin_per_hour_range)
            .map_or_else(|| "No comparable recorded delivery intervals. Any modelled timing is conditional.".into(), |([fast, slow], [low, high])| {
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

#[derive(Clone, Copy)]
pub(super) struct MiningEquipment {
    observed_at: nexus_journal::Timestamp,
    laser: bool,
    refinery: bool,
    abrasion: bool,
    subsurface: bool,
    seismic: bool,
    pulse: bool,
    prospector: bool,
    collector: bool,
}

/// Recheck volatile launch conditions when a preview is accepted or replaced.
pub(crate) fn can_start_mining(
    route: &crate::objectives::mission::commerce::Trade,
    game: &nexus_model::GameState,
    now: nexus_journal::Timestamp,
) -> bool {
    use crate::objectives::mission::commerce::Method;
    let Some(ship) = game.fleet.current() else {
        return false;
    };
    let Some(fit) = MiningEquipment::observed(game) else {
        return false;
    };
    let cargo = &game.inventory.cargo;
    let tools = match route.method {
        Method::Laser => fit.laser,
        Method::Core => fit.seismic && fit.abrasion && fit.pulse && fit.prospector,
        Method::Subsurface => fit.subsurface && fit.prospector,
        Method::Surface => fit.abrasion && fit.prospector,
    };
    let Ok(drones) = u64::try_from(cargo.count("drones")) else {
        return false;
    };
    let extra = route.limpets.unwrap_or_default().saturating_sub(drones);
    route.current_quote(now)
        && tools
        && fit.refinery
        && game.aboard() == Some(route.ship_id)
        && ship.id == route.ship_id
        && !game.location.in_fighter
        && !cargo.updated.is_zero()
        && cargo.updated >= game.cmdr.last_login
        && cargo.updated <= game.last_event
        && u64::try_from(cargo.count(&route.symbol)) == Ok(route.reserved)
        && u64::try_from(i64::from(ship.cargo_capacity) - cargo.total())
            .is_ok_and(|free| free >= route.tonnes.saturating_add(extra))
}

impl MiningEquipment {
    pub(super) fn observed(game: &nexus_model::GameState) -> Option<Self> {
        let ship = game.fleet.current()?;
        if game.awaiting_loadout
            || ship.loadout_ts.is_zero()
            || ship.loadout_ts < game.cmdr.last_login
            || ship.loadout_ts < game.fleet.measurements.since
            || ship.loadout_ts > game.last_event
            || ship.modules.is_empty()
            || game.location.on_foot
            || game.location.in_taxi
            || game.location.in_srv
            || game.location.multicrew
            || game.fleet.left_at.is_some()
        {
            return None;
        }
        Some(Self::for_ship(ship))
    }

    pub(in crate::assistant) fn for_ship(ship: &nexus_model::fleet::Ship) -> Self {
        let fitted = |prefix: &str| {
            ship.modules.iter().any(|module| {
                module.on
                    && module.health.is_finite()
                    && module.health > 0.0
                    && module.item.to_ascii_lowercase().starts_with(prefix)
            })
        };
        let multi = fitted("int_multidronecontrol_mining") || fitted("int_multidronecontrol_universal");
        Self {
            observed_at: ship.loadout_ts,
            laser: fitted("hpt_mininglaser_") || fitted("hpt_miningtoolv2_"),
            refinery: fitted("int_refinery_"),
            abrasion: fitted("hpt_mining_abrblstr"),
            subsurface: fitted("hpt_mining_subsurfdispmisle"),
            seismic: fitted("hpt_mining_seismchrg"),
            pulse: fitted("hpt_mrascanner_"),
            prospector: multi || fitted("int_dronecontrol_prospector"),
            collector: multi || fitted("int_dronecontrol_collection"),
        }
    }

    pub(in crate::assistant) fn methods(self) -> String {
        let mut methods = Vec::new();
        if self.laser {
            methods.push("laser");
        }
        if self.abrasion {
            methods.push("surface abrasion");
        }
        if self.subsurface {
            methods.push("subsurface displacement");
        }
        if self.seismic && self.abrasion {
            methods.push("core cracking and abrasion");
        } else if self.seismic {
            methods.push("seismic charges without abrasion");
        }
        if self.pulse {
            methods.push("pulse wave analyser");
        }
        if self.prospector {
            methods.push("prospector");
        }
        if self.collector {
            methods.push("collector");
        }
        if self.refinery {
            methods.push("refinery");
        }
        if methods.is_empty() {
            return "no verified active mining equipment".into();
        }
        methods.join(", ")
    }

    pub(in crate::assistant) fn gaps(self) -> impl Iterator<Item = &'static str> {
        [
            (self.laser, "mining laser"),
            (self.refinery, "refinery"),
            (self.prospector, "prospector"),
            (self.collector, "collector"),
        ]
        .into_iter()
        .filter_map(|(present, name)| (!present).then_some(name))
    }

    pub(in crate::assistant) fn laser_score(self) -> (bool, u8) {
        (self.ready(), u8::from(self.prospector) + u8::from(self.collector))
    }

    fn ready(self) -> bool {
        self.laser && self.refinery
    }

    fn describe(self) -> String {
        if self.ready() {
            return format!(
                "The journal loadout at {} records an enabled, functional mining laser and refinery. Verify both before departure.",
                self.observed_at.to_iso(),
            );
        }
        let equipment = match (self.laser, self.refinery) {
            (false, true) => "a mining laser",
            (true, false) => "a refinery",
            _ => "a mining laser or refinery",
        };
        format!(
            "The current journal loadout does not verify {equipment} as enabled and functional. Check the fit and module status before departure."
        )
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct MiningLead {
    source: crate::objectives::mission::commerce::Market,
    buyer: crate::objectives::mission::commerce::Market,
    symbol: String,
    commodity: String,
    quote_at: nexus_journal::Timestamp,
    demand: u64,
    gross: u64,
    ring_from_origin_ly: f64,
    buyer_from_origin_ly: f64,
    core: bool,
    carrier: bool,
    ring_at: Option<nexus_journal::Timestamp>,
    dock_quote: Option<Value>,
}

impl MiningLead {
    fn read<'a>(
        data: &Value, rings: impl Iterator<Item = &'a Value>, buyers: impl Iterator<Item = &'a Value>,
    ) -> Option<Self> {
        use crate::objectives::mission::commerce::Market;
        let symbol = data["commodity_symbol"].as_str()?;
        // Keep core recommendations separate from laser extraction histories.
        let core = symbol == "monazite";
        let suitable_ring = match symbol {
            "monazite" => "Rocky",
            "platinum" | "painite" => "Metallic",
            "tritium" | "lowtemperaturediamond" | "lowtemperaturediamonds" => "Icy",
            _ => return None,
        };
        let (source, ring_from_origin_ly, ring_at) = rings.filter(|ring| {
            ring["ring_type"].as_str().is_some_and(|kind| kind.eq_ignore_ascii_case(suitable_ring))
        }).filter_map(|ring| {
            let station = ring["ring"].as_str()?;
            Some((Market {
                system: ring["system"].as_str()?.into(), station: station.into(),
                address: ring["system_address"].as_u64().filter(|id| *id > 0)?, id: 0,
            }, ring["distance_ly"].as_f64().filter(|v| *v>=0.)?,
                ring["observed_unix"].as_i64().filter(|t|*t>0).map(nexus_journal::Timestamp)))
        }).next()?;
        let (buyer, buyer_from_origin_ly, gross, demand, quote_at, carrier, dock_quote) = buyers.filter(|buyer| {
            (buyer["fleet_carrier"].as_bool() == Some(false) ||
                buyer["fleet_carrier"] == true && buyer["docking_access"]["status"] == "open") && buyer["demand"].as_u64().is_some_and(|demand| demand >= 1)
        }).filter_map(|buyer| {
            let market = Market {
                system: buyer["system"].as_str()?.into(), station: buyer["station"].as_str()?.into(),
                address: buyer["system_address"].as_u64()?, id: buyer["market_id"].as_u64()?,
            };
            market.valid().then_some((market, buyer["distance_ly"].as_f64()?,
                buyer["price"].as_u64().filter(|price| *price > 0)?,
                buyer["demand"].as_u64()?, nexus_journal::Timestamp(buyer["observed_unix"].as_i64()?),
                buyer["fleet_carrier"].as_bool()?,buyer.get("frontier_quote").filter(|q|q.is_object()).cloned()))
        }).next()?;
        Some(Self { source, buyer, symbol: symbol.into(), commodity: data["commodity"].as_str()?.into(),
            quote_at, gross, demand, ring_from_origin_ly, buyer_from_origin_ly, core, carrier, ring_at, dock_quote })
    }

    // A conflicting current observation invalidates the whole estimate,
    // including its hourly rate. Never substitute a price only in the preview.
    pub(crate) fn buyer_matches(&self,game:&nexus_model::GameState,now:nexus_journal::Timestamp,allow_frontier:bool,tonnes:u64) -> bool {
        if !game.location.docked || !game.location.station.as_ref().is_some_and(|s|s.market_id==self.buyer.id) {return true}
        if let Some(m)=game.market.as_ref().filter(|m|m.market_id==self.buyer.id
            && m.timestamp>=game.location.last_arrival && m.timestamp>=self.quote_at && m.timestamp<=now) {
            return m.items.iter().any(|i|i.symbol()==self.symbol && u64::try_from(i.sell_price)==Ok(self.gross)
                && i.demand.is_some_and(|d|d>=tonnes as i64))
        }
        !allow_frontier || self.dock_quote.as_ref().is_none_or(|q| {
            if q["market_id"].as_u64()!=Some(self.buyer.id) || !q["observed_at"].as_str().and_then(nexus_journal::Timestamp::parse)
                .is_some_and(|at|at>=self.quote_at && at>=game.location.last_arrival && (0..900).contains(&now.0.saturating_sub(at.0))) {return true}
            q["sell_price"].as_u64()==Some(self.gross) && q["demand"].as_u64().is_some_and(|d|d>=tonnes)
        })
    }

    fn method(&self, fit: MiningEquipment) -> Option<crate::objectives::mission::commerce::Method> {
        use crate::objectives::mission::commerce::Method;
        if !fit.refinery {return None}
        if self.core {
            return (fit.seismic && fit.abrasion && fit.pulse && fit.prospector).then_some(Method::Core);
        }
        if fit.laser {return Some(Method::Laser)}
        // A hotspot cannot establish which individual rock has an accessible deposit.
        if self.symbol=="tritium" && fit.prospector {
            if fit.subsurface {return Some(Method::Subsurface)}
            if fit.abrasion {return Some(Method::Surface)}
        }
        None
    }

    fn supply_rate(&self, game:&nexus_model::GameState) -> Option<(u64,u64)> {
        let id=game.fleet.current_ship_id?;
        let mut samples=0;
        let mut rate=(0u64,1u64);
        for run in game.mining.history.iter().rev().filter(|s| s.ship_id==Some(id) && !s.surface
            && (s.cracked>0)==self.core && s.system.eq_ignore_ascii_case(&self.source.system)
            && s.body.as_deref().is_some_and(|b|b.eq_ignore_ascii_case(&self.source.station))).take(12) {
            let tonnes=u64::from(run.by_symbol.get(&self.symbol).copied().unwrap_or(0));
            let used=run.limpets.values().map(|&n|u64::from(n)).sum::<u64>();
            if tonnes==0 || used==0 {continue}
            if u128::from(used)*u128::from(rate.1)>u128::from(rate.0)*u128::from(tonnes) {
                rate=(used,tonnes);
            }
            samples+=1;
        }
        (samples>=2).then_some(rate)
    }

    pub(crate) fn route(
        &self, game: &nexus_model::GameState, intent: &IncomeIntent, now: nexus_journal::Timestamp,
    ) -> Option<crate::objectives::mission::commerce::Trade> {
        use crate::objectives::mission::commerce::Trade;
        let ship = game.fleet.current()?;
        let cargo = &game.inventory.cargo;
        if game.awaiting_loadout || ship.loadout_ts>game.last_event
            || intent.stay_in.is_some() && (self.source.address!=game.location.system_address || self.buyer.address!=game.location.system_address)
            || intent.radius.as_ref().is_some_and(|(ly,anchor)|anchor.as_ref().is_some_and(|name|!game.location.system.eq_ignore_ascii_case(name))
                || self.ring_from_origin_ly>f64::from(*ly) || self.buyer_from_origin_ly>f64::from(*ly))
            || intent.commodity.as_ref().is_some_and(|name| !self.commodity.eq_ignore_ascii_case(name))
            || !intent.allows(IncomeDomain::Mining) || !intent.unresolved.is_empty()
            || !intent.permits_target(&self.buyer.system) || !intent.matches_ship(Some(ship))
            || game.aboard()!=Some(ship.id) || game.location.in_srv || game.location.in_fighter || game.fleet.left_at.is_some()
            || intent.budget.is_some() // limpet spend unknown
            || !(0..72 * 3600).contains(&now.0.checked_sub(self.quote_at.0)?)
            || self.carrier && now.0.checked_sub(self.quote_at.0)? >= 3600
            || cargo.updated.is_zero() || cargo.updated > game.last_event || cargo.updated < game.cmdr.last_login
            || cargo.count(&self.symbol) < 0 || i64::from(ship.cargo_capacity) <= cargo.total()
        {
            return None;
        }
        let method=self.method(MiningEquipment::observed(game)?)?;
        let rate=self.supply_rate(game);
        let aboard=u64::try_from(cargo.count("drones")).ok()?;
        let free=u64::try_from(i64::from(ship.cargo_capacity)-cargo.total()).ok()?;
        let allowance=|n:u64| rate.and_then(|(used,output)|used.checked_mul(n).map(|k| k.div_ceil(output)));
        let mut limit = self.demand.min(5000).min(u64::try_from(i64::from(ship.cargo_capacity).checked_sub(cargo.total())?).ok()?);
        if rate.is_some() {
            // Reserve only additional launch stock. Never assume drones are expended.
            while limit>0 && allowance(limit)?.saturating_sub(aboard)>free-limit {limit-=1;}
        }
        if let Some(minutes) = intent.minutes {
            if method != crate::objectives::mission::commerce::Method::Laser {return None;}
            let slow = self.overhead(game, ship.max_jump_range)?[1];
            let ([_, hi], _) = game.mining.ring_minutes(ship.id, &self.source.system, &self.source.station, &self.symbol)?;
            limit = limit.min(u64::from(minutes).saturating_sub(slow + 15).checked_div(hi)?);
        }
        let tonnes = intent.mining_tonnes.unwrap_or(limit);
        if tonnes == 0 || tonnes > limit || !self.buyer_matches(game,now,false,tonnes) { return None; }
        let route = Trade {
            pickup: self.source.clone(), delivery: self.buyer.clone(), symbol: self.symbol.clone(),
            method, carrier:self.carrier, limpets:allowance(tonnes),
            commodity: self.commodity.clone(), tonnes, ship_id: ship.id, quoted_cost: 0,
            quoted_gross: self.gross.checked_mul(tonnes)?, oldest_quote_at: self.quote_at, travel_to_pickup: true, mining: true, reserved: u64::try_from(cargo.count(&self.symbol)).ok()?,
        };
        route.valid().then_some(route)
    }

    pub(super) fn window(
        &self, game: &nexus_model::GameState, intent: &IncomeIntent, minutes: u64, benchmark: Option<i128>, biology: Option<(u64,bool)>,
    ) -> Option<String> {
        let mut scenario = intent.clone();
        scenario.minutes = None;
        let now = nexus_journal::Timestamp::now();
        let approved=self.route(game, &scenario, now)?;
        if !self.buyer_matches(game,now,true,approved.tonnes) {return None}
        let ship = game.fleet.current()?;
        let limit = approved.tonnes;
        let [fast, slow] = self.overhead(game, ship.max_jump_range)?;
        let work = minutes.saturating_sub(fast + 5);
        let safe = minutes.saturating_sub(slow + 15);
        let mut line = format!("Conditional mining · {} in {} to {} · {} at {} Cr/t observed {} min ago. After preparation, travel and sale, {safe}–{work} min for collection. Planned limit {limit} t. ",
            self.source.station, self.source.system, self.buyer.station, self.commodity, nexus_data::names::group_unsigned(self.gross), (now.0-self.quote_at.0)/60);
        line.push_str(&format!("{} ", approved.preparation()));
        if work > 0 {
            let number = nexus_data::names::group_unsigned;
            if approved.method==crate::objectives::mission::commerce::Method::Laser && let Some(([lo,hi], count)) = game.mining.ring_minutes(ship.id,&self.source.system,&self.source.station,&self.symbol)
                && lo > 0 && hi >= lo {
                let low = limit.min(safe / hi);
                let high = limit.min(work / lo);
                line.push_str(&format!("Based on {count} recorded sessions, {low}–{high} t would gross {}–{} Cr before costs. ",
                    number(self.gross.checked_mul(low)?),number(self.gross.checked_mul(high)?)));
            } else {
                let target = limit.min(10);
                line.push_str(&format!("For example, {target} t would gross {} Cr before costs, requiring at least {:.1} t/h at the faster pace. ",
                    number(self.gross.checked_mul(target)?), target as f64 * 60. / work as f64));
            }
            if safe == 0 { line.push_str("No collection time at the slower pace. Scenario only. "); }
        }
        if work == 0 {
            line.push_str("No collection time remains.");
        } else if let Some(net) = benchmark {
            let tonnes = net / i128::from(self.gross) + 1;
            if tonnes > i128::from(limit) {
                line.push_str("Even gross proceeds cannot beat the leading high estimate at this volume.");
            } else {
                let gross = tonnes * i128::from(self.gross);
                line.push_str(&format!("To beat {net} Cr requires at least {tonnes} t ({gross} Cr gross), {:.1} t/h even with fast travel, and total costs below {} Cr at that quantity. Yield, access and final demand unverified.",
                    tonnes as f64 * 60.0 / work as f64, gross-net));
            }
        } else {
            line.push_str("No supported positive net benchmark. Yield and net unknown.");
        }
        if let Some((base, fits)) = biology {
            if fits && work > 0 {
                let required = u128::from(base) / u128::from(self.gross) + 1;
                line.push_str(&format!(" Matching the biology scenario on gross proceeds takes over {} t, so {} t would exceed it before differential costs. {}",
                    required - 1, required, if required > u128::from(limit) { "That exceeds available capacity or demand." } else { "Actual collection rates decide whether this is achievable." }));
            } else if !fits {
                line.push_str(" The full biology sale falls outside this window. Partial samples need separate payout evidence.");
            }
        }
        Some(line)
    }

    fn buyer_leg(&self, game: &nexus_model::GameState) -> Option<[f64; 2]> {
        let a = self.ring_from_origin_ly;
        let b = self.buyer_from_origin_ly;
        if !a.is_finite() || !b.is_finite() || a < 0. || b < 0. { return None; }
        if self.source.address != 0 && self.source.address == self.buyer.address {
            return Some([0.; 2]);
        }
        let observed = |market: &crate::objectives::mission::commerce::Market| {
            let visit = game.history.visited.get(&market.address)?;
            let pos = visit.pos?;
            (visit.name.eq_ignore_ascii_case(&market.system)
                && nexus_uplink::geo::star_pos_matches_address(market.address, pos)).then_some(pos)
        };
        let low = (a - b).abs();
        let high = a + b;
        if let (Some(from), Some(to)) = (observed(&self.source), observed(&self.buyer)) {
            let distance = nexus_model::location::distance(from, to);
            if distance > 0. && (low..=high).contains(&distance) { return Some([distance; 2]); }
        }
        Some([low, high])
    }

    fn overhead(&self, game: &nexus_model::GameState, jump:f64) -> Option<[u64;2]> {
        let [near, far] = self.buyer_leg(game)?;
        let travel = valuation::travel_minutes(self.ring_from_origin_ly, jump)?;
        let min = valuation::travel_minutes(near, jump)?[0] / 2;
        let max = valuation::travel_minutes(far, jump)?[1] / 2;
        Some([travel[0] / 2 + min + 8, travel[1] / 2 + max + 24])
    }

    pub(crate) fn cycle(
        &self,
        game: &nexus_model::GameState, tonnes: u64,
    ) -> Option<([u64; 2], [u64; 2], Option<valuation::Budget>, String)> {
        let ship = game.fleet.current()?;
        if self.method(MiningEquipment::observed(game)?)? != crate::objectives::mission::commerce::Method::Laser { return None; }
        let ([lo, hi], count) = game.mining.ring_minutes(
            ship.id,
            &self.source.system,
            &self.source.station,
            &self.symbol,
        )?;
        let jump = ship.max_jump_range;
        let a = self.ring_from_origin_ly;
        let [near_ly, far_ly] = self.buyer_leg(game)?;
        let [fast, slow] = self.overhead(game, jump)?;
        let outbound=valuation::travel_minutes(a,jump)?;
        let t = [lo.checked_mul(tonnes)?.checked_add(fast)?, hi.checked_mul(tonnes)?.checked_add(slow)?];
        let proceeds = self.gross.checked_mul(tonnes)?;
        let gross = proceeds.checked_mul(60)?;
        let fuel = valuation::Fuel::capture(game).and_then(|f| {
            let near = f.trade(proceeds, t, [a, near_ly], jump)?;
            let far = f.trade(proceeds, t, [a, far_ly], jump)?;
            Some(valuation::Budget {
                fuel: [near.fuel[0], far.fuel[1]],
                net: [far.net[0], near.net[1]],
                hourly: [far.hourly[0], near.hourly[1]],
                ..far
            })
        });
        Some((
            t,
            [gross / t[1], gross / t[0]],
            fuel,
            format!(
                "{count} prior same-ship ring sessions · outbound {}–{} min, extraction {}–{} min at {lo}–{hi} min/t, buyer leg {near_ly:.1}–{far_ly:.1} ly in {}–{} min, approaches and sale 8–24 min. Verify hotspot, limpets and route. Future yield unverified.",
                outbound[0]/2,outbound[1]/2,lo*tonnes,hi*tonnes,fast-outbound[0]/2-8,slow-outbound[1]/2-24
            ),
        ))
    }

    pub(crate) fn ring_distance_ly(&self) -> f64 { self.ring_from_origin_ly }

    pub(crate) fn line_for(&self, game: &nexus_model::GameState) -> String {
        self.line(MiningEquipment::observed(game))
    }

    fn line(&self, equipment: Option<MiningEquipment>) -> String {
        let readiness = if self.core {
            format!("Core target. Verify fissures, seismic ammunition, abrasion blaster, pulse wave analyser, prospector and refinery. Recorded fit · {}.",
                equipment.map_or_else(|| "unknown".into(), MiningEquipment::methods))
        } else if let Some(fit)=equipment && !fit.laser && self.method(fit).is_some() {
            format!("{} · verify a matching deposit in the ring before extraction. Laser history excluded.",fit.methods())
        } else { equipment.map_or_else(
            || "Mining equipment is unverified. Check for an enabled, functional mining laser and refinery.".into(),
            MiningEquipment::describe,
        ) };
        let access=if self.carrier { "Mobile carrier · verify current location and public docking before departure." } else { "Verify docking and live demand." };
        let scan=self.ring_at.map_or_else(|| "date unknown".into(),|t| t.to_iso());
        format!("{} in {}, {} ({:.1} ly). Buyer {} in {} ({:.1} ly). {} Cr quoted gross per tonne at {}. Yield, costs and duration unknown. Demand {} t. Ring report {scan}. {access} {readiness}",
            self.commodity, self.source.station, self.source.system, self.ring_from_origin_ly, self.buyer.station,
            self.buyer.system, self.buyer_from_origin_ly, nexus_data::names::group_unsigned(self.gross),
            self.quote_at.to_iso(), self.demand)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mining_methods_supplies_and_carrier_access() {
        use crate::objectives::mission::commerce::Method;
        use nexus_journal::Timestamp;
        let (mut model,_,_)=crate::pages::exobio::evidence::colonia_fixture(false);
        let ts=model.active().unwrap().location.last_arrival.0+1;
        let modules=["Hpt_Mining_SeismChrgWarhd_Fixed_Medium","Hpt_Mining_AbrBlstr_Fixed_Small",
            "Hpt_Mining_SubSurfDispMisle_Fixed_Medium","Int_Refinery_Size2_Class1","Int_MultiDroneControl_Mining_Size3_Class1",
            "Hpt_MRAScanner_Size0_Class1"].iter().enumerate().map(|(i,name)|
                json!({"Slot":format!("Slot{i}"),"Item":name,"On":true,"Health":1.0})).collect::<Vec<_>>();
        let line=json!({"Ship":"sidewinder","ShipID":7,"CargoCapacity":20,"Modules":modules}).to_string();
        model.apply(&nexus_journal::EventCtx{ts:Timestamp(ts),name:"Loadout",line:&line,live:false},
            &nexus_journal::Event::parse("Loadout",&line).unwrap(),&mut nexus_model::Alerts::disabled());
        let g=model.active_mut().unwrap();
        g.inventory.cargo.updated=Timestamp(ts);
        let fit=MiningEquipment::observed(g).unwrap();
        assert!(fit.methods().contains("subsurface") && fit.methods().contains("core cracking"));
        let now=Timestamp::now();
        let data=json!({"commodity_symbol":"monazite","commodity":"Monazite"});
        let ring=json!({"ring":"A Ring","system":"Origin","system_address":10,"ring_type":"Rocky","distance_ly":1.});
        let mut buyer=json!({"station":"Carrier","system":"Buyer","system_address":2,"market_id":42,
            "fleet_carrier":true,"price":12000,"observed_unix":now.0-60,"distance_ly":4.,"demand":50});
        let read=|b:&Value| MiningLead::read(&data,std::iter::once(&ring),std::iter::once(b));
        assert!(read(&buyer).is_none());
        buyer["docking_access"]=json!({"status":"open"});
        let lead=read(&buyer).unwrap();
        assert_eq!(lead.method(fit),Some(Method::Core));
        assert_eq!(lead.buyer_leg(g), Some([3., 5.]));
        let mut local = lead.clone();
        local.buyer.address = local.source.address;
        local.buyer.system = local.source.system.clone();
        local.buyer_from_origin_ly = local.ring_from_origin_ly;
        assert_eq!(local.buyer_leg(g), Some([0., 0.]));
        assert_eq!(local.overhead(g, 20.), Some([10, 27]));
        assert_eq!(lead.overhead(g, 20.), Some([12, 30]));
        let mut icy=lead.clone();
        icy.core=false;
        icy.symbol="tritium".into();
        assert_eq!(icy.method(fit),Some(Method::Subsurface));
        assert_eq!(icy.method(MiningEquipment{subsurface:false,..fit}),Some(Method::Surface));
        assert!(lead.method(MiningEquipment{pulse:false,..fit}).is_none());
        for _ in 0..2 {
            let mut run=nexus_model::mining::MiningSession{system:"Origin".into(),body:Some("A Ring".into()),ship_id:Some(7),cracked:1,..Default::default()};
            run.by_symbol.insert("monazite".into(),10);
            run.limpets.insert("prospector".into(),5);
            g.mining.history.push(run);
        }
        let intent=IncomeIntent::default();
        let route=lead.route(g,&intent,now).unwrap();
        assert_eq!((route.tonnes,route.limpets),(13,Some(7)));
        assert!(lead.route(g,&intent,Timestamp(now.0+3600)).is_none());
        assert!(lead.cycle(g,13).is_none());
        g.location.docked=true;
        g.location.station.get_or_insert_default().market_id=42;
        let mut conflicting=lead.clone();
        conflicting.dock_quote=Some(json!({"observed_at":now.to_iso(),"market_id":42,"demand":1,"sell_price":12000}));
        assert!(!conflicting.buyer_matches(g,now,true,13));
        assert!(conflicting.buyer_matches(g,now,false,13));
    }

    #[test]
    fn mining_strategy_evidence_requires_current_enabled_equipment() {
        use crate::objectives::assessment::{AssessmentEvidence, AssessmentResult, Selection, assess};
        use crate::objectives::executive::Decision;
        use nexus_journal::{Event, EventCtx, Timestamp};

        struct NoTools;
        impl ToolHost for NoTools {
            fn tools(&self) -> Vec<ToolSpec> { Vec::new() }
            fn call(&self, name: &str, _: &Value) -> Result<Value, String> {
                panic!("unexpected lookup {name}");
            }
        }

        let (mut model, mut memory, _) = crate::pages::exobio::evidence::colonia_fixture(false);
        memory.objectives[0].draft = crate::objectives::goal::interpret("Maximize income. Only mining.").unwrap();
        let now = Timestamp::now();
        let report = Report::mining_fixture(&json!({
            "commodity": "Platinum", "commodity_symbol": "platinum",
            "hotspots": [{"ring":"Fixture Ring A", "system":"Fixture Ring", "system_address":10,
                "ring_type":"Metallic", "distance_ly":4.0}],
            "best_sell_prices": [{"station":"Buyer Port", "system":"Fixture Buyer", "system_address":2,
                "market_id":70, "observed_unix":now.0 - 60, "demand":20, "price":200000,
                "distance_ly":5.0, "fleet_carrier":false}]
        }));
        let laser = json!({"Slot":"SmallHardpoint1", "Item":"Hpt_MiningLaser_Fixed_Small", "On":true, "Health":1.0});
        let refinery = json!({"Slot":"Slot01", "Item":"Int_Refinery_Size2_Class1", "On":true, "Health":1.0});
        let mut refinery_off = refinery.clone();
        refinery_off["On"] = json!(false);
        let mut laser_unknown = laser.clone();
        laser_unknown.as_object_mut().unwrap().remove("On");
        let arrival = model.active().unwrap().location.last_arrival.0;
        for (index, (modules, stale, expected, ready)) in [
            (vec![], false, "Mining equipment is unverified", false),
            (vec![refinery.clone()], false, "does not verify a mining laser", false),
            (vec![laser.clone(), refinery_off], false, "does not verify a refinery", false),
            (vec![laser_unknown, refinery.clone()], false, "does not verify a mining laser", false),
            (vec![laser.clone(), refinery.clone()], true, "Mining equipment is unverified", false),
            (vec![laser, refinery], false, "records an enabled, functional mining laser and refinery", true),
        ].into_iter().enumerate() {
            let ts = Timestamp(arrival + index as i64 + 1);
            let line = json!({"Ship":"sidewinder", "ShipID":7, "CargoCapacity":20, "Modules":modules}).to_string();
            model.apply(&EventCtx { ts, name: "Loadout", line: &line, live: false },
                &Event::parse("Loadout", &line).unwrap(), &mut nexus_model::Alerts::disabled());
            model.active_mut().unwrap().inventory.cargo.updated = ts;
            let evidence = AssessmentEvidence::capture(&model, true);
            let AssessmentResult::Assessed(assessment) = assess(Some((&memory, 1)), Selection::Active, evidence)
                else { panic!("active fixture") };
            let context = DecisionContext::income(&assessment, evidence).unwrap();
            let game = model.active_mut().unwrap();
            if stale { game.fleet.measurements.since = Timestamp(ts.0 + 1); }
            let host = DecisionEvidence::new(&NoTools, &context, &report, false)
                .with_mining_equipment(MiningEquipment::observed(game));
            let response = host.call("investigate_income", &json!({"check":"mining"})).unwrap();
            let detail = response["candidates"][0]["action"].as_str().unwrap();
            assert!(detail.contains(expected), "{detail}");
            assert_eq!(detail.contains("records an enabled"), ready, "{detail}");
            let decision = Decision::validate(context.clone(),
                r#"{"outcome":"conditional","candidate":"mining/0"}"#, 0, &host.candidates()).unwrap();
            let Decision::Conditional { candidate, .. } = decision else { panic!("expected mining lead") };
            assert_eq!(candidate.action, detail);
            assert_eq!(report.mining[0].route(game, context.income.as_ref().unwrap(), now).is_some(), ready);
        }
    }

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
        route["sell_at"]["docking_access"] = json!({"status":"restricted"});
        assert!(TradeOpportunity::read(&route, 15, Some(2000)).is_none());
        route["sell_at"]["docking_access"] = Value::Null;
        assert!(TradeOpportunity::read(&route, 15, Some(2000)).unwrap().line().contains("2,000 Cr commodity margin"));
        assert!(!TradeOpportunity::read(&route, 9, Some(2000)).unwrap().load_covered);
        assert!(TradeOpportunity::read(&route, 10, Some(2000)).unwrap().load_covered);
        route["observed_delivery_times_s"] = json!([600, 750, 900]);
        let measured = TradeOpportunity::read(&route, 15, Some(2000)).unwrap();
        assert_eq!(measured.comparable_margin_rate(), Some([8_000, 12_000]));
        assert!(measured.line().contains("10.0–15.0 min"));
    }
}
