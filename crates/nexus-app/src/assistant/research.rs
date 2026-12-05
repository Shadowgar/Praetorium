use std::cell::RefCell;

use nexus_ai::{ToolHost, ToolSpec};
use serde_json::{Value, json};

use crate::objectives::opportunities::Activity;
use crate::objectives::executive::DecisionContext;
use crate::objectives::goal::{IncomeDomain, IncomeIntent};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Report {
    lines: Vec<String>,
}

impl Report {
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
}

impl<'a> Research<'a> {
    pub(super) fn new(tools: &'a dyn ToolHost, context: &'a DecisionContext, journal_position: bool) -> Option<Self> {
        Some(Self {
            tools, context, intent: context.income.as_ref()?, system: context.system_name(),
            journal_position, results: RefCell::new(Vec::new()),
        })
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
            IncomeDomain::Trading => ("trade_routes", json!({"radius_ly": near, "max_hop_ly": near, "limit": 5})),
            IncomeDomain::Mining => ("mining_hotspots", json!({"commodity": "Platinum", "max_distance_ly": near, "limit": 4})),
            IncomeDomain::Exploration => {
                return self.context.offers.iter().find(|offer| offer.activity == Activity::Map)
                    .map_or_else(
                        || "No feasible mapping candidate with verified scan and equipment evidence in the current system.".into(),
                        |offer| format!("{} · {}. {}", offer.destination, offer.outcome, offer.requires),
                    );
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
                let capacity = data["observed_cargo_capacity_t"].as_i64().unwrap_or_default();
                let capital = data["capital_cr"].as_i64();
                rows("routes").filter(|row| !same_system || in_system(&row["buy_at"]) && in_system(&row["sell_at"]))
                    .filter(|row| [ &row["buy_at"], &row["sell_at"] ].into_iter()
                        .all(|stop| stop["distance_ly"].as_f64().is_some_and(|distance| distance <= f64::from(near))))
                    .find_map(|row| trade_line(row, capacity, capital))
                    .unwrap_or_else(|| format!("No usable local market pair in the {near} ly query with quotes up to 48 hours old."))
            }
            IncomeDomain::Mining => {
                let hits = rows("hotspots").filter(|row| !same_system || in_system(row)).count();
                let buyers = rows("best_sell_prices").filter(|row| {
                    if same_system { in_system(row) } else {
                        row["distance_ly"].as_f64().is_some_and(|ly| ly <= f64::from(near))
                    }
                }).count();
                format!("Platinum sample within {near} ly: {hits} recorded rings, {buyers} buyers with quotes up to 72 hours old. Yield, equipment readiness and time are unverified.")
            }
            IncomeDomain::Exobiology => {
                let count = rows("bio_bodies").count();
                format!("{count} current-system bodies with recorded biological signals in the scoped query. Species, collection time and first-discovery bonuses require separate evidence.")
            }
            IncomeDomain::Combat => {
                let count = rows("conflicts").filter(|row| !same_system || in_system(row)).count();
                format!("{count} local conflict reports within {near} ly. No comparable payout or readiness estimate.")
            }
            IncomeDomain::Exploration => unreachable!(),
        }
    }

    pub(super) fn finish(&self, model_failed: bool) -> Report {
        let scope = if let Some(system) = &self.intent.stay_in {
            format!("Search limited to {system}.")
        } else if let Some((ly, anchor)) = &self.intent.radius {
            format!("Search up to {} ly within your {ly} ly limit centered on {}.", self.radius(), anchor.as_deref().unwrap_or(self.system))
        } else {
            format!("Assumption: start within {} ly of the verified location.", self.radius())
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
        Report { lines }
    }
}

fn trade_line(row: &Value, capacity: i64, credits: Option<i64>) -> Option<String> {
    let tonnes = row["tonnes"].as_i64().filter(|value| *value > 0)?;
    let buy = &row["buy_at"];
    let sell = &row["sell_at"];
    let cost = tonnes.checked_mul(buy["price"].as_i64().filter(|value| *value > 0)?)?;
    let gross = tonnes.checked_mul(sell["price"].as_i64().filter(|value| *value > 0)?)?;
    let margin = gross.checked_sub(cost).filter(|value| *value > 0)?;
    let feasibility = if capacity >= tonnes && credits.is_some_and(|balance| balance >= cost) {
        "Recorded capacity and available capital cover the load"
    } else {
        "Capacity or capital is unverified"
    };
    Some(format!(
        "{} t {} from {} to {} ({:.1} ly from origin to pickup, {:.1} ly between systems). Estimated {} Cr gross, {} Cr commodity margin before travel and risk, {} Cr required. Oldest quote {:.1} h. {feasibility}. Journey time unavailable.",
        tonnes, row["commodity"].as_str()?, buy["station"].as_str()?, sell["station"].as_str()?,
        buy["distance_ly"].as_f64()?, row["hop_ly"].as_f64()?,
        nexus_data::names::group_unsigned(gross.try_into().ok()?),
        nexus_data::names::group_unsigned(margin.try_into().ok()?),
        nexus_data::names::group_unsigned(cost.try_into().ok()?),
        buy["age_hours"].as_f64()?.max(sell["age_hours"].as_f64()?),
    ))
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
        Ok(json!({"domain": domain.label(), "evidence": self.investigate(domain)}))
    }
}
