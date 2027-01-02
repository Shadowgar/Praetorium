use crate::objectives::goal::{IncomeDomain, IncomeIntent};
mod survey;
mod prospect;

use super::{Action, Fact, PlanStep, PrerequisiteState};
use crate::objectives::assessment::{
    Assessment, AssessmentEvidence, EvidenceState, REFRESH_BALANCE,
};
use crate::objectives::goal::{Domain, domain};
use crate::objectives::{Criterion, MAX_TEXT, Status};
use crate::objectives::mission::{Accepted, Activity, Choice, Provenance, Target, outcome::Estimate};
use nexus_journal::Timestamp;
use survey::Survey;
use crate::objectives::opportunities::{self, Activity as OpportunityActivity, Opportunity};
use crate::objectives::executive::{Decision as ExecutiveDecision, DecisionContext, Ranking};

pub(in crate::objectives) const MAX_MAPPING_BODIES: usize = 16;
const MAX_HELD_SAMPLES: usize = 32;
const MAX_SHOWN: usize = 3;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum CandidateId {
    Vista {
        system: u64,
        market: u64,
    },
    Map {
        system: u64,
        body: u32,
    },
    Sample {
        system: u64,
        body: u32,
        species: String,
        started: Timestamp,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct HeldSample {
    pub(crate) system: u64,
    pub(crate) body: u32,
    pub(crate) species: String,
    pub(crate) variant: Option<String>,
    pub(crate) analysed_at: Timestamp,
}

/// Evaluators must attribute the recorded event to this scope and to the
/// preceding step. Unlisted or ambiguous sales provide no completion evidence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Completion {
    /// A matching journal body scan after the scoped survey starts.
    SurveyBody {
        system: String,
        body: String,
    },
    SurfaceMapped {
        system: u64,
        body: u32,
    },
    OrganicAnalysed {
        system: u64,
        body: u32,
        species: String,
        started: Timestamp,
    },
    CartographicsSale {
        system: u64,
        body: u32,
    },
    OrganicSale {
        system: u64,
        body: u32,
        species: String,
    },
    ItemizedVistaSale {
        market: u64,
        samples: Vec<HeldSample>,
    },
    BalanceObservedAfterSale,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Requirement {
    Observation,
    Equipment,
    Position,
    Conditions,
    Area,
    Inventory,
    Balance,
}

impl Requirement {
    fn reason(self, state: PrerequisiteState) -> &'static str {
        match (self, state) {
            (Self::Observation, _) => {
                "Observation is from an earlier session. Rescan the body or resume sampling in the current journal session."
            }
            (Self::Equipment, PrerequisiteState::Unmet) => {
                "The current ship has no enabled Detailed Surface Scanner. Fit or enable one and refresh the journal loadout."
            }
            (Self::Equipment, _) => {
                "No current ship loadout is verified. Board your ship and refresh its Loadout journal event."
            }
            (Self::Position, _) => {
                "Return to your own ship in this system to map, or disembark on the sample body to continue sampling."
            }
            (Self::Conditions, _) => {
                "The journal cannot verify one or more of the saved conditions. Review them against these options before choosing an activity in the specialist page."
            }
            (Self::Area, _) => {
                "The journal does not establish that this activity is in the saved area. Use the specialist page to choose an activity within your intended area."
            }
            (Self::Inventory, _) => {
                "The held sample list is old, incomplete or too large to verify here. Compare Exobiology → This system with the in-game Vista Genomics inventory."
            }
            (Self::Balance, _) => REFRESH_BALANCE,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Metrics {
    Vista {
        base_credits: Option<u64>,
        listed_samples: Option<usize>,
    },
    // Smaller arrival distance is preferable. Store the bits of a finite positive f64
    // so exact comparisons and proposal revisions never depend on display rounding.
    Mapping {
        added_credits: Option<u64>,
        arrival_ls: Option<u64>,
    },
    Sampling {
        base_credits: Option<u64>,
        remaining: u8,
    },
}

impl Metrics {
    fn compare(self, other: Self) -> Option<[std::cmp::Ordering; 2]> {
        match (self, other) {
            (
                Self::Mapping {
                    added_credits,
                    arrival_ls,
                },
                Self::Mapping {
                    added_credits: other_credits,
                    arrival_ls: other_ls,
                },
            ) => Some([
                added_credits?.cmp(&other_credits?),
                other_ls?.cmp(&arrival_ls?),
            ]),
            // The only sampling candidate is the active chain. Mapping and sampling
            // have different payout bases and different work measurements.
            _ => None,
        }
    }

    fn text(self) -> String {
        let credits = |amount: Option<u64>| {
            amount.map_or_else(
                || "unknown".into(),
                |value| format!("{} Cr", nexus_data::names::group_unsigned(value)),
            )
        };
        match self {
            Self::Vista {
                base_credits,
                listed_samples,
            } => {
                let listed =
                    listed_samples.map_or_else(|| "unknown".into(), |count| count.to_string());
                format!(
                    "Estimated base value {} · Listed samples {listed}",
                    credits(base_credits)
                )
            }
            Self::Mapping {
                added_credits,
                arrival_ls,
            } => {
                let distance = arrival_ls.map_or_else(
                    || "unknown".into(),
                    |bits| format!("{:.2} ls", f64::from_bits(bits)),
                );
                format!(
                    "Estimated added mapping value {} · Distance from system arrival {distance}",
                    credits(added_credits)
                )
            }
            Self::Sampling {
                base_credits,
                remaining,
            } => {
                format!(
                    "Estimated base sample value {} · {remaining} of 3 samples remaining",
                    credits(base_credits)
                )
            }
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Candidate {
    id: CandidateId,
    name: String,
    observed_at: Timestamp,
    equipment_at: Option<Timestamp>,
    metrics: Metrics,
    requirements: Vec<(Requirement, PrerequisiteState)>,
    held_samples: Vec<HeldSample>,
}

impl Candidate {
    fn key(&self) -> String {
        match &self.id {
            CandidateId::Map { system, body } => format!("map/{system}/{body}"),
            CandidateId::Vista { system, market } => format!("redeem/{system}/{market}"),
            CandidateId::Sample { system, body, started, .. } => format!("sample/{system}/{body}/{}", started.0),
        }
    }

    fn feasible(&self) -> bool {
        self.requirements
            .iter()
            .all(|(_, state)| *state == PrerequisiteState::Satisfied)
    }

    fn action(&self) -> String {
        match &self.id {
            CandidateId::Vista { .. } => format!(
                "Visit Vista Genomics at {}. Compare the in-game inventory with Exobiology → This system, then redeem the listed samples.",
                self.name
            ),
            CandidateId::Map { .. } => format!(
                "In Exploration → Current system, locate {}. In game, fly to the body and complete its Detailed Surface Scanner map.",
                self.name
            ),
            CandidateId::Sample { .. } => format!(
                "Continue {}. In Exobiology → This system, check colony separation and take the remaining samples until the game logs the analysis.",
                self.name
            ),
        }
    }

    fn sale_action(&self) -> &'static str {
        match self.id {
            CandidateId::Vista { .. } => "",
            CandidateId::Map { .. } => {
                "In Exploration → Unsold data, check the new map. Use the game's Universal Cartographics service when it shows the data is eligible for redemption."
            }
            CandidateId::Sample { .. } => {
                "In Exobiology → This system, check the new sample in Unsold Vista Genomics data. Redeem it when you reach a Vista Genomics outlet that lists the sample."
            }
        }
    }

    fn completions(&self) -> (Completion, Option<Completion>) {
        match &self.id {
            CandidateId::Vista { market, .. } => (
                Completion::ItemizedVistaSale {
                    market: *market,
                    samples: self.held_samples.clone(),
                },
                None,
            ),
            CandidateId::Map { system, body } => (
                Completion::SurfaceMapped {
                    system: *system,
                    body: *body,
                },
                Some(Completion::CartographicsSale {
                    system: *system,
                    body: *body,
                }),
            ),
            CandidateId::Sample {
                system,
                body,
                species,
                started,
            } => (
                Completion::OrganicAnalysed {
                    system: *system,
                    body: *body,
                    species: species.clone(),
                    started: *started,
                },
                Some(Completion::OrganicSale {
                    system: *system,
                    body: *body,
                    species: species.clone(),
                }),
            ),
        }
    }

    fn evidence_text(&self) -> String {
        let source = match self.id {
            CandidateId::Vista { .. } => "Journal docking and station services",
            CandidateId::Map { .. } => "Journal body scan",
            CandidateId::Sample { .. } => "Latest journal sampling event",
        };
        let freshness = if self
            .requirements
            .contains(&(Requirement::Observation, PrerequisiteState::Satisfied))
        {
            "current session"
        } else {
            "last recorded"
        };
        let mut text = format!(
            "{source} · {} ({freshness})",
            self.observed_at.to_local_string("%d %b %Y, %H:%M:%S")
        );
        if let Some(at) = self.equipment_at {
            text.push_str(&format!(
                " · Ship loadout {}",
                at.to_local_string("%d %b %Y, %H:%M:%S")
            ));
        }
        if let Some(newest) = self.held_samples.iter().map(|r| r.analysed_at).max() {
            text.push_str(&format!(
                " · Latest journal organic analysis {}",
                newest.to_local_string("%d %b %Y, %H:%M:%S")
            ));
        }
        text
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Decision {
    Blocked,
    OnlyFeasible,
    Preferred,
    Tied,
    Tradeoff,
    Incomparable,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Mission {
    candidates: Vec<Candidate>,
    frontier: Vec<usize>,
    selected: Option<usize>,
    decision: Decision,
    refresh: &'static str,
    limited: bool,
    follow_balance: bool,
    survey: Option<Survey>,
    survey_notice: Option<&'static str>,
    activity: Option<String>,
    can_discover: bool,
    pub(crate) decision_context: Option<DecisionContext>,
    executive: Option<ExecutiveDecision>,
    recent_sale: Option<Timestamp>,
    income_report: Option<String>,
    projections: Vec<prospect::Trip>,
    trades: Vec<(super::super::mission::commerce::Trade, String)>,
    income_economics: Vec<(String, IncomeEconomics)>,
    pub(crate) exclusions: Vec<String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct IncomeEconomics {
    // Float bits preserve positive straight-line distances in numerical order.
    travel: Option<u64>,
    rate: Option<[u64; 2]>,
    immediate: bool,
    minutes: Option<[u64; 2]>,
    budget: Option<Budget>,
    // A reason to inspect an in-system detour before a departure, never a measured rate.
    cluster_review: bool,
    held_inventory: bool,
    redemption: Option<i64>,
}

use crate::objectives::valuation::{Budget, Fuel, cost_line};
#[cfg(test)]
use crate::objectives::valuation::after_fuel;

fn spend_block(
    game: &nexus_model::GameState,
    intent: &IncomeIntent,
    cost: u64,
    budget: Option<Budget>,
) -> Option<&'static str> {
    let spend = budget.and_then(|b| cost.checked_add(b.fuel[1]));
    if let Some(cap) = intent.budget {
        if cost > cap {
            return Some("purchase alone exceeds the specified budget");
        }
        if spend.is_none() {
            return Some("fuel spending unverified under the budget");
        }
        if spend.is_some_and(|n| n > cap) {
            return Some("purchases and jump fuel exceed budget");
        }
        if game.fleet.current().is_none_or(|s| s.rebuy <= 0)
            || game.trade_capital().is_none()
            || game.history.credit_observed_at.is_zero()
            || game.history.credit_observed_at < game.cmdr.last_login
            || game.history.credit_observed_at > game.last_event
        {
            return Some("current rebuy or balance unverified");
        }
    }
    if let (Some(s), Some(c)) = (game.fleet.current(), game.trade_capital())
        && s.rebuy > 0
        && i128::from(c) - i128::from(s.rebuy) < i128::from(spend.unwrap_or(cost))
    {
        return Some("insufficient funds after rebuy");
    }
    None
}

// A high floor on one competitor does not make its ceiling the highest.
// Only compare visible choices. Missing intervals prevent a winning claim.
fn rate_gap([low, high]: [i128; 2], others: impl Iterator<Item = Option<[i128; 2]>>) -> String {
    let mut bounds: Option<(i128, i128)> = None;
    for other in others {
        let Some([lo, hi]) = other.filter(|[a, b]| a <= b) else {
            return " Incomplete alternative. No comparable winner.".into();
        };
        bounds = Some(bounds.map_or((lo, hi), |(a, b)| (a.max(lo), b.max(hi))));
    }
    let Some((floor, ceiling)) = bounds else { return String::new() };
    if floor > high {
        format!(" Another after-fuel scenario is at least {} Cr/h higher.", floor.abs_diff(high))
    } else if low > ceiling {
        format!(" After-fuel scenario is at least {} Cr/h above the other estimates. Verify remaining costs.", low.abs_diff(ceiling))
    } else {
        " After-fuel ranges overlap. No clear advantage.".into()
    }
}

#[test]
fn gap_requires_all_visible_alternatives_and_the_highest_ceiling() {
    let ours = [120, 150];
    assert!(rate_gap(ours, [Some([90, 95]), Some([55, 130])].into_iter()).contains("overlap"));
    assert!(rate_gap(ours, [Some([70, 80]), None].into_iter()).contains("Incomplete"));
    assert!(rate_gap(ours, [Some([90, 95]), Some([55, 110])].into_iter()).contains("10 Cr/h"));
    assert!(rate_gap([-90, -40], [Some([-30, 0])].into_iter()).contains("10 Cr/h higher"));
}

fn income_order(group: u8, economics: IncomeEconomics) -> (u8, std::cmp::Reverse<Option<u64>>, u64) {
    (group, std::cmp::Reverse(economics.rate.map(|[lower, _]| lower)), economics.travel.unwrap_or(u64::MAX))
}

impl Mission {
    pub(crate) fn commerce_exclusion(&self, id: &str, intent: &IncomeIntent) -> Option<&'static str> {
        let (route, _) = self.trades.iter().find(|(trade, _)| trade.key() == id)?;
        let domain = if route.mining { IncomeDomain::Mining } else { IncomeDomain::Trading };
        if !intent.allows(domain) {
            return Some("activity excluded");
        }
        if !intent.permits_target(&route.delivery.system) {
            return Some("buyer system differs from the requested destination");
        }
        if let Some(cap) = intent.budget {
            if route.mining {
                return Some("limpet cost unknown under the spending limit");
            }
            if route.quoted_cost > cap {
                return Some("purchase alone exceeds the specified budget");
            }
            let fuel = self.income_economics.iter().find(|(key, _)| key == id)
                .and_then(|(_, e)| e.budget).map(|b| b.fuel[1]);
            if fuel.is_none() {
                return Some("fuel spending unverified under the budget");
            }
            if fuel.is_some_and(|v| v > cap - route.quoted_cost) {
                return Some("purchases and jump fuel exceed budget");
            }
        }
        None
    }

    pub(crate) fn cargo_title(&self, id: &str) -> Option<String> {
        let (route, _) = self.trades.iter().find(|(route, _)| route.key() == id)?;
        Some(format!("{} · {} t · {}", route.commodity, route.tonnes, if route.mining { "Mine" } else { "Trade" }))
    }

    pub(crate) fn duration(&self, id: &str) -> Option<[u64; 2]> {
        if let Some(t) = self.projections.iter().find(|t| t.choice.opportunity_id() == id) { return Some(t.minutes); }
        self.income_economics
            .iter()
            .find(|(key, _)| key == id)?
            .1
            .minutes
    }

    pub(crate) fn hourly(&self, id: &str) -> Option<(&'static str, [u64; 2])> {
        let economics = &self.income_economics.iter().find(|(key, _)| key == id)?.1;
        // Travel to sell existing inventory omits the work required to acquire it.
        if economics.held_inventory { return None; }
        let [low, high] = economics.rate?;
        let basis = if self
            .trades
            .iter()
            .any(|(route, _)| !route.mining && route.key() == id)
        {
            "Margin"
        } else { "Gross" };
        (low <= high).then_some((basis, [low, high]))
    }

    pub(crate) fn net_hourly(&self, id: &str) -> Option<[i128; 2]> {
        if let Some(t) = self.projections.iter().find(|t| t.choice.opportunity_id() == id) { return t.hourly; }
        let e = &self.income_economics.iter().find(|(key, _)| key == id)?.1;
        if e.held_inventory || e.minutes.is_none() || e.rate.is_none() {
            return None;
        }
        let [lo, hi] = e.budget?.hourly;
        (lo <= hi).then_some([lo, hi])
    }

    pub(crate) fn comparison_line(&self, offer: &Opportunity) -> String {
        if let Some(t) = self.projections.iter().find(|t| t.choice.opportunity_id() == offer.id) {
            return format!("{}–{} min including preparation and sale. {}",t.minutes[0],t.minutes[1],
                if t.net.is_some() {"Estimated net includes fuel and operating allowances."} else {"Running costs remain unverified."});
        }
        let economics = self.income_economics.iter().find(|(key, _)| key == &offer.id).map(|(_, e)| e);
        let duration = economics.and_then(|e| e.minutes)
            .map_or_else(|| "duration unknown".into(), |[fast, slow]| format!("{fast}-{slow} min"));
        if economics.is_some_and(|e| e.held_inventory) {
            let value = economics.and_then(|e| e.redemption).map_or_else(|| "value unknown".to_owned(),
                |cr| format!("{cr} Cr estimated"));
            return format!("Held data ({value}). {duration} for redemption alone. Acquisition time and net rate unknown.");
        }
        let rate = self.hourly(&offer.id).map_or_else(|| "rate unknown".into(), |(basis, [lo, hi])| {
            format!("{basis} {lo}-{hi} Cr/h before operating costs")
        });
        let costs = if matches!(offer.activity,OpportunityActivity::Travel|OpportunityActivity::Trade|OpportunityActivity::Mining) {
            cost_line(economics.and_then(|e|e.budget))
        } else { "Operating costs unknown.".into() };
        let gap = self.net_hourly(&offer.id).map_or_else(String::new, |ours| {
            let choices = self.ranked_opportunities();
            rate_gap(ours, choices.iter().filter(|o| o.id != offer.id).map(|o| self.net_hourly(&o.id)))
        });
        format!("{duration}, {rate}. {costs}{gap}")
    }

    pub(crate) fn compare_income(&self) -> Option<String> {
        let offers = self.ranked_opportunities();
        if offers.len() < 2 { return None; }
        let mut rates = offers.iter().filter_map(|o| self.hourly(&o.id));
        let (basis, _) = rates.next()?;
        let comparable = rates.all(|r| r.0 == basis) && offers.iter().all(|o| self.net_hourly(&o.id).is_some());
        let mut answer = vec![if comparable {
            "Estimated ranges. Check the route and equipment before committing."
        } else {
            "These options have different or incomplete estimates. A net winner is unverified."
        }.to_owned()];
        for offer in offers.iter().take(3) {
            answer.push(format!("{} at {}. {} {} {}", offer.short_action(), offer.destination,
                offer.outcome, self.comparison_line(offer), offer.requires));
        }
        Some(answer.join("\n"))
    }

    pub(super) fn choices(&self, system_name: &str) -> Vec<Choice> {
        let mut choices: Vec<_> = self.trades.iter().map(|(route, _)| route.choice()).collect();
        let mut frontier = self.frontier.clone();
        if let Some(context) = &self.decision_context {
            frontier.sort_by_key(|&i| context.offers.iter().position(|o| o.id == self.candidates[i].key()).unwrap_or(usize::MAX));
        }
        for &index in frontier.iter().take(MAX_SHOWN) {
            let candidate = &self.candidates[index];
            if let CandidateId::Map { system, body } = candidate.id {
                choices.push(Choice {
                    target: Target {
                        system: system_name.to_owned(),
                        body: candidate.name.clone(),
                        system_id: Some(system),
                        body_id: Some(body),
                    },
                    activity: Activity::Mapping,
                    estimate: match candidate.metrics {
                        Metrics::Mapping { added_credits, .. } => added_credits.map(Estimate::MappingAdded),
                        _ => None,
                    },
                    provenance: Provenance::Local { observed_at: candidate.observed_at },
                });
            }
        }
        if let Some(survey) = &self.survey {
            for lead in &survey.leads {
                let offer = lead.opportunity();
                for mut choice in lead.choices() {
                    // Retain the reviewed scenario with its original search provenance, including on restart.
                    if choice.opportunity_id() == offer.id
                        && let Provenance::Search { summary, .. } = &mut choice.provenance
                        && let Some((_, economics)) = self.income_economics.iter().find(|(id, _)| id == &offer.id)
                        && let Some([fast, slow]) = economics.minutes
                    {
                        let line = format!(" Scenario {fast}-{slow} min. {}", cost_line(economics.budget));
                        if summary.len() + line.len() <= 1024 { summary.push_str(&line); }
                    }
                    choices.push(choice);
                }
            }
        }
        if let Some(context) = &self.decision_context
            && context.income.is_some()
        {
            if context.income.as_ref().is_some_and(|i| i.minutes.is_some()) {
                choices.retain(|c| context.can_accept(&c.opportunity_id()));
            }
            let primary = self.strategic_advice().map(|advice| advice.primary);
            choices.sort_by_key(|choice| {
                let key = choice.opportunity_id();
                let index = context.offers.iter().position(|offer| offer.id == key);
                (primary.is_some() && index != primary, index.unwrap_or(usize::MAX))
            });
        }
        choices
    }

    pub(super) fn generate(
        assessment: &Assessment<'_>,
        evidence: AssessmentEvidence<'_>,
    ) -> Option<Self> {
        Self::generate_excluding(assessment, evidence, None)
    }

    pub(super) fn generate_excluding(
        assessment: &Assessment<'_>,
        evidence: AssessmentEvidence<'_>,
        previous: Option<&Accepted>,
    ) -> Option<Self> {
        let goal = &assessment.objective.draft;
        let income = IncomeIntent::from_draft(goal);
        let follow_balance = matches!(goal.criterion, Criterion::CreditBalance(_));
        let target = match goal.criterion {
            Criterion::CreditBalance(target) | Criterion::ExobiologyEarnings(target) => Some(target),
            Criterion::OngoingIncome => None,
            _ => return None,
        };
        let domain = match (&goal.criterion, domain(&goal.description), &income) {
            (Criterion::ExobiologyEarnings(_), Some(Domain::Exobiology | Domain::Both), _) => {
                Some(Domain::Exobiology)
            }
            (Criterion::CreditBalance(_), Some(domain), _) => Some(domain),
            (Criterion::OngoingIncome | Criterion::CreditBalance(_), _, Some(intent)) => {
                match (intent.allows(IncomeDomain::Exploration), intent.allows(IncomeDomain::Exobiology)) {
                    (true, true) => Some(Domain::Both),
                    (true, false) => Some(Domain::Exploration),
                    (false, true) => Some(Domain::Exobiology),
                    (false, false) => None,
                }
            }
            _ => return None,
        };
        if assessment.objective.status != Status::Running
            || target.is_some_and(|target| assessment.progress.as_ref().is_some_and(|progress| {
                (!follow_balance || progress.state == EvidenceState::CurrentJournal)
                    && progress.recorded.confirmed >= target
            }))
        {
            return None;
        }
        let balance = !follow_balance
            || assessment
                .progress
                .as_ref()
                .is_some_and(|p| p.state == EvidenceState::CurrentJournal);
        let mut mission = Self {
            candidates: Vec::new(),
            frontier: Vec::new(),
            selected: None,
            decision: Decision::Blocked,
            refresh: "Mission blocked. No current journal location is verified. Log into Elite Dangerous with Praetorium reading this commander's journal and wait for a system location event.",
            limited: false,
            follow_balance,
            survey: None,
            survey_notice: None,
            activity: None,
            can_discover: false,
            decision_context: None,
            executive: DecisionContext::income(assessment, evidence)
                .and_then(|context| evidence.searches?.decision_for(&context)),
            recent_sale: None,
            trades: Vec::new(),
            income_economics: Vec::new(),
            projections: Vec::new(),
            exclusions: Vec::new(),
            income_report: DecisionContext::income(assessment, evidence)
                .and_then(|context| evidence.searches?.income_report(&context)),
        };
        let Some(game) = evidence.game() else {
            return Some(mission);
        };
        let loc = &game.location;
        if !evidence.verified_arrival() {
            return Some(mission);
        }

        if income
            .as_ref()
            .is_some_and(|i| !i.matches_ship(evidence.mapping_ship()))
        {
            mission.refresh = "Requested ship does not match the current verified loadout.";
            return Some(mission);
        }
        let region = income.as_ref().map_or_else(
            || Region::capture(&goal.description, &goal.constraints, game),
            |intent| Region::for_income(intent, game),
        );
        let area = region.contains(&loc.system, loc.star_pos);
        let restrictions = income.as_ref().map_or_else(
            || Restrictions::capture(&goal.constraints, area, balance),
            |intent| Restrictions {
                area,
                conditions: intent.unresolved.is_empty()
                    && intent.minutes.is_none()
                    && intent.destination.is_none()
                    && intent.budget.is_none(),
                biology_priority: intent
                    .preferences
                    .iter()
                    .any(|text| text.contains("biology") || text.contains("sampling")),
                balance,
            },
        );
        mission.can_discover = previous.is_none() && restrictions.area && restrictions.conditions
            && matches!(domain, Some(Domain::Both | Domain::Exobiology));
        if previous.is_none()
            && restrictions.area
            && let Some(intent) = income.as_ref()
            && let Some(key) = DecisionContext::income(assessment, evidence)
            && let Some(searches) = evidence.searches
        {
            let now = nexus_journal::Timestamp::now();
            let key = evidence.preview_key.unwrap_or(&key);
            for candidate in searches.trades(key) {
                if let Some(route) = candidate.route(game, intent, now, evidence.allow_frontier)
                    && !mission.trades.iter().any(|(existing, _)| existing.key() == route.key())
                {
                    let jump = game.fleet.current().map(|ship| ship.max_jump_range);
                    let candidate = candidate.repriced(route.quoted_cost);
                    let cycle = candidate.cycle_estimate(jump);
                    if let Some(limit) = intent.minutes
                        && cycle
                            .as_ref()
                            .is_none_or(|([_, slow], _, _)| slow.saturating_add(6) > u64::from(limit))
                    {
                        let why = cycle.as_ref().map_or_else(
                            || "travel time unknown".into(),
                            |([_, slow], _, _)| format!("up to {slow} min plus 6 min preparation exceeds {limit} min"),
                        );
                        mission.exclusions.push(format!(
                            "{} to {} · {why}",
                            route.commodity, route.delivery.system
                        ));
                        continue;
                    }
                    let budget = cycle.as_ref().and_then(|(minutes, _, _)| {
                        Fuel::capture(game)?.trade(
                            route.quoted_gross.checked_sub(route.quoted_cost)?,
                            *minutes,
                            candidate.trade_legs(),
                            jump?,
                        )
                    });
                    if let Some(reason) = spend_block(game, intent, route.quoted_cost, budget) {
                        mission.exclusions.push(format!(
                            "{} to {} · {reason}",
                            route.commodity, route.delivery.system
                        ));
                        continue;
                    }
                    mission.income_economics.push((route.key(), IncomeEconomics {
                        budget,
                        travel: Some(candidate.pickup_distance_ly().to_bits()),
                        rate: cycle.as_ref().map(|(_, rate, _)| *rate)
                            .or_else(|| (!route.travel_to_pickup).then(|| candidate.comparable_margin_rate()).flatten()),
                        minutes: cycle.as_ref().map(|(minutes, _, _)| *minutes),
                        ..Default::default()
                    }));
                    let mut summary = candidate.line();
                    if budget.is_some(){summary.push_str(&format!(" {}",cost_line(budget)));}
                    if let Some((_, _, explanation)) = cycle {
                        summary.push(' ');
                        summary.push_str(&explanation);
                    }
                    if evidence.allow_frontier && let Some(quote) = candidate.frontier_line() {
                        summary.push(' ');
                        summary.push_str(&quote);
                    }
                    mission.trades.push((route, summary));
                }
            }
            if let Some(report) = searches.fresh_income_report(key) {
                for candidate in &report.mining {
                    if let Some(route) = candidate.route(game, intent, now)
                        && candidate.buyer_matches(game,now,evidence.allow_frontier,route.tonnes)
                        && !mission.trades.iter().any(|(existing, _)| existing.key() == route.key())
                    {
                        let mut metrics = IncomeEconomics {
                            travel: Some(candidate.ring_distance_ly().to_bits()),
                            ..Default::default()
                        };
                        let mut line = candidate.line_for(game);
                        if let Some((minutes, rate, budget, basis)) = candidate.cycle(game, route.tonnes) {
                            if spend_block(game, intent, 0, budget).is_some() {
                                continue;
                            }
                            metrics.minutes = Some(minutes);
                            metrics.rate = Some(rate);
                            metrics.budget = budget;
                            line = line.replace("Yield, costs and duration unknown.", &basis);
                        }
                        mission.income_economics.push((route.key(), metrics));
                        mission.trades.push((route, line));
                    }
                }
            }
        }
        let Some(domain) = domain else {
            mission.refresh = "No actionable mission is available under the saved conditions and current evidence.";
            mission.build_decision(assessment, evidence, game, None, restrictions, &region);
            return Some(mission);
        };
        if previous.is_none() {
            mission.activity = activity_line(game, domain, restrictions.area && restrictions.conditions);
        }
        if matches!(domain, Domain::Exploration | Domain::Both)
            && previous.is_none_or(|plan| plan.choice.activity == Activity::Mapping)
        {
            mission.mapping(game, evidence, restrictions, previous, income.is_some());
        }
        let biology = matches!(domain, Domain::Exobiology | Domain::Both);
        if biology && previous.is_none() {
            mission.sampling(game, evidence, restrictions);
            mission.vista(game, evidence, restrictions);
        }
        if (biology || income.is_some()) && previous.is_none_or(|plan| plan.choice.activity != Activity::Mapping) {
            if let Some(searches) = evidence.searches {
                use crate::pages::exobio::evidence::Kind;
                let can_map = matches!(domain, Domain::Exploration | Domain::Both)
                    && evidence.mapping_ship().is_some_and(|ship| ship.modules.iter().any(|module| {
                        module.on && module.item.eq_ignore_ascii_case("int_detailedsurfacescanner_tiny")
                    }));
                let scope = evidence.search_scope();
                let now = std::time::Instant::now();
                let research_key = DecisionContext::income(assessment, evidence);
                let mut searches = searches.searches(scope.as_ref(), game, now)
                    .chain(searches.regional(evidence.preview_key.or(research_key.as_ref()), now))
                    .filter(|search| {
                        let cartography = search.kind == Kind::Cartography;
                        let matching = previous.is_none_or(|plan| matches!(
                            &plan.choice.provenance, Provenance::Search { summary, .. }
                                if summary.starts_with("Road to Riches (Spansh)") == cartography
                        ));
                        matching && if cartography { can_map && income.as_ref().is_some_and(|i|i.allows(IncomeDomain::Exploration)) } else { biology }
                    })
                    .peekable();
                let limit = income.as_ref().and_then(|intent| intent.minutes);
                let timed_survey = (limit.is_some()
                    || income
                        .as_ref()
                        .is_some_and(|i| i.destination.is_some() || i.budget.is_some()))
                    && income
                        .as_ref()
                        .is_some_and(|intent| intent.unresolved.is_empty());
                mission.survey_notice = if !restrictions.conditions && !timed_survey {
                    Some(Requirement::Conditions.reason(PrerequisiteState::Unknown))
                } else if matches!(region, Region::Unverified) {
                    Some("Confirm the area in your objective conditions using “within 50 ly of Colonia” with your chosen distance and system. The named system needs verified coordinates.")
                } else if searches.peek().is_none() && income.is_some() {
                    Some("No scoped regional survey evidence is available yet.")
                } else if searches.peek().is_none() {
                    Some(
                        "Run Recorded species or Bonus Hunt in Exobiology → Find planets to get survey destinations for this session and origin.",
                    )
                } else {
                    let personal = crate::objectives::evidence::PersonalSurvey::new(game);
                    let completed = assessment.completed_survey_ids();
                    let mut widened = false;
                    let survey = Survey::compare(
                        searches.filter(|search| {
                            let outside = income.is_none() && search.radius != search.asked;
                            widened |= outside;
                            !outside && previous.is_none_or(|plan| {
                                balance && matches!(&plan.choice.provenance, Provenance::Search { requested_radius, .. }
                                    if search.asked <= *requested_radius)
                            })
                        }),
                        loc.star_pos,
                        evidence.mapping_ship().map(|ship| ship.max_jump_range),
                        limit.map(u64::from),
                        crate::objectives::valuation::Fuel::capture(game),
                        |count| assessment.observed_collection_minutes(count),
                        |kind, lead| region.contains(&lead.system, lead.position())
                            && !completed.iter().any(|id| id.eq_ignore_ascii_case(
                                &opportunities::survey_id(&lead.system, &lead.body, kind != Kind::Cartography)))
                            && previous.is_none_or(|plan| !plan.choice.target.named(&lead.system, &lead.body))
                            && personal.remaining(kind, lead)
                            && income.as_ref().is_none_or(|i|{
                                if !i.permits_target(&lead.system) {return false;}
                                let count=lead.species_names().len();
                                let budget=crate::objectives::valuation::survey(lead,kind,evidence.mapping_ship().map(|s|s.max_jump_range),
                                    assessment.observed_collection_minutes(count)).and_then(|s|s.budget(
                                        crate::objectives::valuation::remaining(lead,kind),Fuel::capture(game),
                                        (count>0).then(||assessment.collection_fuel(count,&loc.system)).flatten()));
                                spend_block(game,i,0,budget).is_none()
                            }),
                    );
                    let mut survey = survey;
                    if income.as_ref().is_some_and(|i| i.budget.is_some()) {
                        survey.itinerary = None;
                    }
                    let empty = survey.leads.is_empty();
                    mission.survey = (!empty).then_some(survey);
                    empty.then_some(if income.as_ref().is_some_and(|i|i.destination.is_some()||i.budget.is_some()){
                        "No survey with verified target and sufficient spending evidence fits all constraints."
                    } else if timed_survey {
                        "No eligible trip fits the time limit at the slower pace. Check ship range and search coverage."
                    } else if widened {
                        "The provider widened the search beyond the requested range. Run a search within the saved area."
                    } else {
                        "No usable survey destinations under the current evidence and restrictions."
                    })
                };
            }
        }
        mission.refresh = match domain {
            Domain::Exploration => {
                "Mission blocked. No unmapped planet with a journal scan is available in this system. Check Exploration → Unsold data for data already held. To find mapping candidates, resolve planets with the Full Spectrum System Scanner and check Current system, or use Find valuable bodies."
            }
            Domain::Exobiology => {
                "Mission blocked. No active journal sampling chain or verified docked redemption is available. Review held samples under Exobiology → This system. For new samples, use Find planets and start a Genetic Sampler chain in game."
            }
            Domain::Both => {
                "Mission blocked. No local mapping, sampling or docked redemption candidate is verified. Check Exploration → Unsold data or the unsold sample list under Exobiology → This system. For a new activity, resolve an unmapped planet with the Full Spectrum System Scanner or start a Genetic Sampler chain on your current body."
            }
        };
        mission.compare(income.is_some());
        if previous.is_none() {
            mission.build_decision(assessment, evidence, game, Some(domain), restrictions, &region);
        }
        Some(mission)
    }

    fn build_decision(
        &mut self,
        assessment: &Assessment<'_>,
        evidence: AssessmentEvidence<'_>,
        game: &nexus_model::GameState,
        domain: Option<Domain>,
        restrictions: Restrictions,
        region: &Region,
    ) {
        let loc = &game.location;
        let sale = game
            .exobio
            .sales
            .last()
            .filter(|(_, value)| *value > 0)
            .map(|(at, _)| *at)
            .into_iter()
            .chain(
                game.exploration
                    .last_sale()
                    .filter(|s| s.earnings > 0)
                    .map(|s| s.ts),
            )
            .filter(|at| evidence.current(*at) && *at >= loc.last_arrival && *at <= game.last_event)
            .max();
        // A sale changes the tracked balance before a fresh absolute balance arrives.
        // Permit conditional expedition planning while retaining the verified-balance gate on mission steps.
        if ((!restrictions.conditions && self.survey.is_none()) || (!restrictions.balance && sale.is_none())) && self.trades.is_empty() {
            return;
        }
        let Some(scope) = evidence.search_scope() else {
            return;
        };
        let bio = restrictions.conditions && matches!(domain, Some(Domain::Both | Domain::Exobiology));
        let carto = restrictions.conditions && matches!(domain, Some(Domain::Both | Domain::Exploration));
        let mut offers: Vec<_> = self.trades.iter().map(|(route, summary)| Opportunity {
            target: Some(if route.mining {
                crate::objectives::opportunities::ReviewTarget::Ring {
                    address: route.pickup.address, system: route.pickup.system.clone(),
                    ring: route.pickup.station.clone(), commodity: route.commodity.clone(),
                }
            } else {
                crate::objectives::opportunities::ReviewTarget::Good(route.delivery.id, route.commodity.clone())
            }),
            activity: if route.mining { OpportunityActivity::Mining } else { OpportunityActivity::Trade },
            id: route.key(),
            destination: format!("{} · {}", route.delivery.system, route.delivery.station),
            action: route.instructions(),
            evidence: summary.replacen("Trade lead · ", "", 1),
            outcome: if route.mining {
                format!("{1} Cr quoted for {0} t. Check acquisition time, limpet costs and actual yield.",
                    route.tonnes, nexus_data::names::group_unsigned(route.quoted_gross))
            } else {
                format!("{} Cr estimated commodity margin. {} Cr needed for {} t.",
                    nexus_data::names::group_unsigned(route.quoted_gross - route.quoted_cost),
                    nexus_data::names::group_unsigned(route.quoted_cost), route.tonnes)
            },
            requires: if route.mining {
                "Verify the ring and the buyer. The quote applies if the full target is refined and sold"
            } else {
                "Check the live pickup quote and hold, then sell the same cargo at the named market"
            }.into(),
        }).collect();
        let stations = evidence.searches.map_or(&[][..], |s| {
            s.outlets
                .for_scope(Some(&scope), loc.system_address, loc.last_arrival)
        });
        let outlets = opportunities::redemption(game, stations, bio, carto,
            |system, position| region.contains(system, position), opportunities::needed_services(evidence));
        let local_bio = (bio && restrictions.area)
            .then(|| opportunities::biology(game))
            .flatten();
        let local = game.exploration.current_system().filter(|s| s.address == loc.system_address)
            .map(|s| (s, super::spatial::LocalSurvey::new(game, s)));
        let held = game.exploration.unsold_value();
        let mut mapping = Vec::new();
        for &index in &self.frontier {
            let c = &self.candidates[index];
            let activity = match c.id {
                CandidateId::Vista { .. } => OpportunityActivity::Redeem,
                CandidateId::Map { .. } => OpportunityActivity::Map,
                CandidateId::Sample { .. } => OpportunityActivity::Sample,
            };
            let offer = Opportunity {
                target: match c.id {
                    CandidateId::Vista { .. } => None,
                    CandidateId::Map { system, body } | CandidateId::Sample { system, body, .. } =>
                        Some(crate::objectives::opportunities::ReviewTarget::Body(system, body)),
                },
                activity,
                id: c.key(),
                destination: c.name.clone(),
                action: c.action(),
                evidence: c.evidence_text(),
                outcome: c.metrics.text(),
                requires: match activity {
                    OpportunityActivity::Map => "Use the verified ship and enabled Detailed Surface Scanner",
                    OpportunityActivity::Sample => "Continue the recorded chain on this body and check colony separation",
                    _ => "Confirm the listed samples at this station before redeeming",
                }.into(),
            };
            if let Metrics::Mapping {
                added_credits,
                arrival_ls,
            } = c.metrics
            {
                let mut offer = offer;
                let cluster = local.as_ref().and_then(|(system, survey)| {
                    let CandidateId::Map { body, .. } = c.id else { return None };
                    survey.cluster(system.bodies.get(&body)?)
                });
                let income = super::super::goal::researches_income(&assessment.objective.draft);
                if income {
                    if let Some(reason) = cluster {
                        offer.outcome.push_str(&format!(". Local review ({reason})."));
                    }
                    self.income_economics.push((offer.id.clone(), IncomeEconomics {
                        cluster_review: cluster.is_some() && added_credits.is_some_and(|gain| gain > 0),
                        ..Default::default()
                    }));
                    offer.outcome.push_str(" Ship distance, ETA and net Cr/h unknown.");
                    if held > 0 {
                        offer.outcome.push_str(&format!(" About {} Cr cartography held. Check detour time and loss risk before delaying sale.",
                            nexus_data::names::group_unsigned(held as u64)));
                    }
                }
                let rank = super::spatial::review_order(added_credits, cluster, income, arrival_ls);
                mapping.push((rank, offer));
            } else {
                offers.push(offer);
            }
        }
        // Preserve a live sampling chain and verified docking. Give each activity room in the packet.
        let jump = game.fleet.current().map(|ship| ship.max_jump_range);
        for outlet in outlets.into_iter().take(2) {
            let immediate = outlet.docked || outlet.refuel;
            let minutes = jump.and_then(|jump| {
                let [fast, slow] = crate::objectives::valuation::travel_minutes(outlet.distance, jump)?;
                Some([fast / 2 + 5, slow / 2 + 15])
            });

            self.income_economics.push((outlet.offer.id.clone(), IncomeEconomics {
                travel: Some(outlet.distance.to_bits()), immediate, minutes,
                held_inventory: outlet.offer.activity == OpportunityActivity::Redeem,
                redemption: outlet.estimated, ..Default::default()
            }));
            if !offers.iter().any(|o| o.id == outlet.offer.id) {
                offers.push(outlet.offer);
            }
        }
        let mut local_bio = local_bio;
        if restrictions.biology_priority {
            offers.extend(local_bio.take());
        }
        mapping.sort_by_key(|(rank, _)| *rank);
        offers.extend(mapping.into_iter().take(MAX_SHOWN).map(|(_, offer)| offer));
        if !restrictions.biology_priority {
            offers.extend(local_bio);
        }
        if let Some(survey) = &self.survey {
            let jump = evidence.mapping_ship().map(|ship| ship.max_jump_range);
            let fuel = Fuel::capture(game);
            let dss = evidence.mapping_ship().map(|ship| ship.modules.iter().any(|m|
                m.on && m.item.eq_ignore_ascii_case("int_detailedsurfacescanner_tiny")));
            let sampler_observed = game.exobio.latest_analysis.values().any(|at| evidence.current(*at));
            for lead in &survey.leads {
                let mut offer = lead.opportunity();
                if sampler_observed && lead.species_count() > 0 {
                    offer.requires = "The Genetic Sampler was used successfully this session. Check the route, suit and landing access".into();
                }
                if lead.species_count() > 0 {
                    offer.requires.push_str(match dss {
                        Some(true) => ". Enabled DSS observed",
                        Some(false) => ". Fit or enable a DSS before mapping",
                        None => ". Verify current DSS loadout",
                    });
                }
                let observed = assessment.observed_collection_minutes(lead.species_count());
                let scenario = lead.scenario(jump, observed);
                let minutes = scenario.as_ref().map(|s| s.total);
                let prior = (lead.species_count() > 0).then(|| assessment.collection_fuel(lead.species_count(), &loc.system)).flatten();
                let budget = scenario.as_ref().and_then(|s| s.budget(lead.estimate_before_costs(), fuel, prior));
                offer.evidence.push_str(&format!(" {}", cost_line(budget)));
                let rate = scenario.and_then(|scenario| {
                    let [fast, slow] = scenario.total;
                    offer.evidence.push_str(&format!(" {}",scenario.assumptions()));
                    offer.outcome.push_str(&format!(". {fast}–{slow} min illustrative round trip through redemption."));
                    if let Some(minutes) = observed {
                        offer.evidence.push_str(&format!(" One prior journal trip with the same species count took {minutes} min from arrival through analysis."));
                    }
                    scenario.gross_hourly
                });
                self.income_economics.push((offer.id.clone(), IncomeEconomics {
                    travel: lead.travel_distance_bits(), rate, minutes, budget, ..Default::default()
                }));
                offers.push(offer);
            }
        }
        self.recent_sale = sale;
        if bio && game.exobio.current.is_some() && offers.iter().any(|offer| offer.activity == OpportunityActivity::Sample) {
            offers.retain(|offer| offer.activity == OpportunityActivity::Sample);
        }
        if offers.is_empty()
            && domain.is_some() && restrictions.conditions
            && sale.is_some()
            && let Some(hop) = game.route_remaining().first().filter(|hop| {
                hop.system_address != 0
                    && hop.system_address != loc.system_address
                    && !hop.star_system.trim().is_empty()
                    && hop.star_system.len() <= MAX_TEXT
                    && hop.star_pos.iter().all(|p| p.is_finite())
                    && region.contains(&hop.star_system, Some(hop.star_pos))
            })
        {
            offers.push(Opportunity {
                    target: Some(crate::objectives::opportunities::ReviewTarget::System(hop.star_system.clone())),
                    activity: OpportunityActivity::Travel,
                    id: format!("route/{}", hop.system_address), destination: hop.star_system.clone(),
                    action: "Start the next expedition along your plotted route and resolve bodies on arrival".into(),
                    evidence: format!("Journal route · system {}", hop.system_address),
                    outcome: "Survey yield and species are unknown until arrival".into(),
                    requires: "Verify fuel, jump range and route in Navigation".into(),
                });
        }
        if offers.is_empty() && domain.is_some() && restrictions.conditions && sale.is_some() && restrictions.area {
            offers.push(Opportunity {
                    target: None,
                    activity: OpportunityActivity::Prepare,
                    id: format!("expedition/{}", loc.system_address), destination: loc.system.clone(),
                    action: "Prepare the next expedition".into(), evidence: "Journal redemption recorded".into(),
                    outcome: "New expedition proceeds are unknown".into(),
                    requires: if bio { "Review Find planets for a survey destination within your saved area; confirm a radius before travelling farther" }
                        else { "Use Find valuable bodies to select a new survey destination within your saved area" }.into(),
                });
        }
        if super::super::goal::researches_income(&assessment.objective.draft) {
            self.rank_income_offers(&mut offers);
        }
        if !offers.is_empty() {
            let mut context = DecisionContext::new(scope, assessment, game, opportunities::needed_services(evidence), sale, offers);
            if let Some(research) = DecisionContext::income(assessment, evidence) {
                context.match_income_scope(&research);
            }
            let mut choices = self.choices(&loc.system);
            choices.retain(Choice::valid);
            context.mission_ids = choices.iter().map(Choice::opportunity_id).collect();
            // Project once against the unranked evidence before accepting a hosted ordering.
            // Reuse the very same duration, readiness and net tests as Ask.
            if let Some(intent) = context.income.clone() {
                self.executive = None;
                self.decision_context = Some(context);
                let mut trips = Vec::new();
                self.project_trips(evidence, &intent, None, None, false, &mut trips, &mut None);
                context = self.decision_context.take().unwrap();
                let rank = |id:&str| trips.iter().position(|t| t.choice.opportunity_id() == id);
                context.offers.sort_by_key(|o| rank(&o.id).unwrap_or(usize::MAX));
                for o in &mut context.offers {
                    if let Some(i) = rank(&o.id) {
                        o.outcome = trips[i].brief();
                    }
                }
                if intent.minutes.is_some() {
                    context.mission_ids.retain(|id| rank(id).is_some());
                    context.offers.retain(|o| rank(&o.id).is_some());
                }
                context.projected_leader = trips.first().map(|t| t.choice.opportunity_id());
                self.projections = trips;
                if intent.minutes.is_some() {
                    self.trades.retain(|(r,_)| context.can_accept(&r.key()));
                    if let Some(survey) = &mut self.survey {
                        survey.leads.retain(|l| context.can_accept(&l.opportunity().id));
                        if survey.leads.is_empty() { self.survey = None; }
                    }
                }
                if context.offers.is_empty() {
                    self.refresh = "No complete trip fits the requested window with the verified equipment.";
                    self.trades.clear();
                    self.frontier.clear();
                    self.selected = None;
                    self.survey = None;
                    return;
                }
            }
            self.executive = evidence.searches.and_then(|searches| searches.decision_for(&context));
            let primary = &context.offers[self.strategic_advice().map_or(0, |advice| advice.primary)];
            if self.strategic_advice().is_some() || primary.activity != OpportunityActivity::Map {
                self.selected = self
                    .frontier
                    .iter()
                    .copied()
                    .find(|&i| self.candidates[i].key() == primary.id);
            }
            self.decision_context = Some(context);
        }
    }

    fn rank_income_offers(&self, offers: &mut [Opportunity]) {
        // Never compare sale receipts directly to margins after commodity purchases.
        let comparable_fuel = offers.iter().filter(|o| self.hourly(&o.id).is_some())
            .all(|o| self.net_hourly(&o.id).is_some());
        let mixed = offers.iter().filter_map(|o| self.hourly(&o.id).map(|r| r.0))
            .try_fold(None, |basis, next| match basis {
                Some(previous) if previous != next => Err(()),
                _ => Ok(Some(next)),
            }).is_err();
        offers.sort_by_cached_key(|offer| {
            let (group, economics) = match offer.activity {
                OpportunityActivity::Service | OpportunityActivity::Sample => (0, IncomeEconomics::default()),
                OpportunityActivity::Survey => (1, IncomeEconomics::default()),
                OpportunityActivity::Redeem => self.income_economics.iter().find(|(key, _)| *key == offer.id)
                    .map_or((0, IncomeEconomics::default()), |(_, economics)| {
                        (if economics.immediate { 0 } else { 1 }, *economics)
                    }),
                OpportunityActivity::Trade | OpportunityActivity::Mining | OpportunityActivity::Travel => {
                    self.income_economics.iter().find(|(key, _)| *key == offer.id)
                        .map_or((4, IncomeEconomics::default()), |(_, economics)| {
                            (if economics.rate.is_some() || offer.activity == OpportunityActivity::Trade { 2 } else { 3 }, *economics)
                        })
                }
                OpportunityActivity::Map => {
                    let local = self.income_economics.iter().any(|(id, e)| id == &offer.id && e.cluster_review);
                    (if local { 1 } else { 2 }, IncomeEconomics::default())
                }
                _ => (4, IncomeEconomics::default()),
            };
            let adjusted = comparable_fuel.then_some(economics.budget).flatten()
                .map(|budget| budget.hourly[0]);
            (group, std::cmp::Reverse(adjusted),
                income_order(group, if mixed { IncomeEconomics { rate: None, ..economics } } else { economics }))
        });
    }

    fn mapping(
        &mut self,
        game: &nexus_model::GameState,
        evidence: AssessmentEvidence<'_>,
        restrictions: Restrictions,
        previous: Option<&Accepted>,
        for_income: bool,
    ) {
        let loc = &game.location;
        let Some(system) = game
            .exploration
            .current_system()
            .filter(|system| system.address == loc.system_address)
        else {
            return;
        };
        let ship = evidence.mapping_ship();
        let equipment = ship.map_or(PrerequisiteState::Unknown, |ship| {
            verified(ship.modules.iter().any(|module| {
                module.on
                    && module
                        .item
                        .eq_ignore_ascii_case("int_detailedsurfacescanner_tiny")
            }))
        });
        let aboard = ship.is_some() && evidence.aboard_mapping_ship();
        // Inspect every body, retaining a bounded shortlist before pairwise comparison.
        let survey = super::spatial::LocalSurvey::new(game, system);
        let mut best = Vec::with_capacity(MAX_MAPPING_BODIES + 1);
        for body in system.bodies.values() {
            if !body.has_scan
                || !body.is_mappable()
                || body.mapped
                || body.map_sold
                || body.name.trim().is_empty()
                || body.name.len() > MAX_TEXT
                || previous.is_some_and(|plan| {
                    plan.choice.target.named(&loc.system, &body.name)
                        || (plan.system_id() == Some(system.address) && plan.body_id() == Some(body.id))
                })
            {
                continue;
            }
            let added_credits = mapping_gain(body);
            // Zero is ambiguous because omitted DistanceFromArrivalLS defaults to zero.
            let arrival_ls = (body.distance_ls.is_finite() && body.distance_ls > 0.0)
                .then(|| body.distance_ls.to_bits());
            let mut requirements = restrictions.requirements();
            requirements.extend([
                (
                    Requirement::Observation,
                    known(evidence.current(body.scanned) && body.scanned <= game.last_event),
                ),
                (Requirement::Position, known(aboard)),
                (Requirement::Equipment, equipment),
            ]);
            let rank = (std::cmp::Reverse(requirements.iter().all(|(_, state)| *state == PrerequisiteState::Satisfied)),
                super::spatial::review_order(added_credits, survey.cluster(body), for_income, arrival_ls), body.id);
            let slot = best.partition_point(|(key, _)| *key < rank);
            if slot == MAX_MAPPING_BODIES {
                self.limited = true;
                continue;
            }
            best.insert(slot, (rank, Candidate {
                id: CandidateId::Map {
                    system: system.address,
                    body: body.id,
                },
                name: body.name.clone(),
                observed_at: body.scanned,
                equipment_at: ship.map(|ship| ship.loadout_ts),
                metrics: Metrics::Mapping {
                    added_credits,
                    arrival_ls,
                },
                requirements,
                held_samples: Vec::new(),
            }));
            if best.len() > MAX_MAPPING_BODIES {
                best.pop();
                self.limited = true;
            }
        }
        self.candidates.extend(best.into_iter().map(|(_, candidate)| candidate));
    }

    fn sampling(
        &mut self,
        game: &nexus_model::GameState,
        evidence: AssessmentEvidence<'_>,
        restrictions: Restrictions,
    ) {
        let loc = &game.location;
        let Some(sample) = game.exobio.current.as_ref().filter(|sample| {
            sample.system_address == loc.system_address
                && Some(sample.body_id) == loc.body_id
                && (1..=2).contains(&sample.stage)
                && [&sample.species_symbol, &sample.species, &sample.body_name]
                    .iter()
                    .all(|name| !name.trim().is_empty() && name.len() <= MAX_TEXT)
        }) else {
            return;
        };
        let mut requirements = restrictions.requirements();
        requirements.extend([
            (
                Requirement::Observation,
                known(
                    evidence.current(sample.observed_at) && sample.observed_at <= game.last_event,
                ),
            ),
            (
                Requirement::Position,
                known(loc.on_foot && !loc.in_taxi && !loc.multicrew),
            ),
        ]);
        self.candidates.push(Candidate {
            id: CandidateId::Sample {
                system: sample.system_address,
                body: sample.body_id,
                species: sample.species_symbol.clone(),
                started: sample.started,
            },
            name: format!("{} on {}", sample.species, sample.body_name),
            observed_at: sample.observed_at,
            equipment_at: None,
            metrics: Metrics::Sampling {
                base_credits: sample.value.and_then(|value| value.try_into().ok()),
                remaining: 3 - sample.stage,
            },
            requirements,
            held_samples: Vec::new(),
        });
    }

    fn vista(
        &mut self,
        game: &nexus_model::GameState,
        evidence: AssessmentEvidence<'_>,
        restrictions: Restrictions,
    ) {
        let loc = &game.location;
        let Some(station) = loc.station.as_ref().filter(|station| {
            crate::station::station_time(game, station).is_some()
                && !loc.in_taxi
                && !loc.multicrew
                && !loc.supercruise
                && station.system_address == loc.system_address
                && station.market_id != 0
                && !station.name.trim().is_empty()
                && station.name.len() <= MAX_TEXT
                && station.services.len() <= 128
                && station.has_service("vistagenomics")
        }) else {
            return;
        };
        let Some(dock) = game.history.docks.last().filter(|dock| {
            dock.market_id == station.market_id
                && dock.station.eq_ignore_ascii_case(&station.name)
                && dock.system.eq_ignore_ascii_case(&loc.system)
                && dock.ts >= loc.last_arrival
                && dock.ts <= game.last_event
                && evidence.current(dock.ts)
        }) else {
            return;
        };
        let records = game.objective_sample_records();
        if records.is_some_and(|records| records.is_empty()) && game.exobio.cleared.is_none() {
            return;
        }
        let verified = opportunities::biological_records(game).filter(|records| {
            (1..=MAX_HELD_SAMPLES).contains(&records.len())
                && records.iter().all(|sample| {
                    sample.system_address != 0
                        && !sample.species_symbol.trim().is_empty()
                        && sample.species_symbol.len() <= MAX_TEXT
                        && sample
                            .variant_symbol
                            .as_ref()
                            .is_none_or(|symbol| symbol.len() <= MAX_TEXT)
                })
        });
        let base_credits = opportunities::biological_value(verified).and_then(|(base, _)| base.try_into().ok());
        let mut requirements = restrictions.requirements();
        requirements.extend([
            (Requirement::Observation, PrerequisiteState::Satisfied),
            (Requirement::Inventory, known(verified.is_some())),
        ]);
        let mut held_samples: Vec<_> = verified
            .into_iter()
            .flatten()
            .map(|r| HeldSample {
                system: r.system_address,
                body: r.body_id,
                species: r.species_symbol.clone(),
                variant: r.variant_symbol.clone(),
                analysed_at: r.ts,
            })
            .collect();
        held_samples.sort();
        self.candidates.push(Candidate {
            id: CandidateId::Vista {
                system: loc.system_address,
                market: station.market_id,
            },
            name: station.name.clone(),
            observed_at: dock.ts,
            equipment_at: None,
            metrics: Metrics::Vista {
                base_credits,
                listed_samples: records.map(<[_]>::len),
            },
            requirements,
            held_samples,
        });
    }

    fn compare(&mut self, for_income: bool) {
        use std::cmp::Ordering::Equal;
        // Inputs come from a per-body map and one active sample. IDs are distinct by construction.
        self.candidates
            .sort_by(|left, right| left.id.cmp(&right.id));
        let feasible: Vec<_> = self
            .candidates
            .iter()
            .enumerate()
            .filter(|(_, candidate)| candidate.feasible())
            .collect();
        // Arrival radius is a catalog property. It cannot establish dominance for income.
        if for_income && feasible.len() > 1 {
            self.frontier = feasible.iter().map(|(index, _)| *index).collect();
            self.decision = Decision::Incomparable;
            self.selected = None;
            return;
        }
        self.frontier = nondominated(&feasible, |(_, other), (_, candidate)| {
            other.metrics.compare(candidate.metrics)
        })
        .into_iter()
        .map(|index| feasible[index].0)
        .collect();
        let winners = &self.frontier;
        (self.decision, self.selected) = match winners.as_slice() {
            [] => (Decision::Blocked, None),
            [index] if feasible.len() == 1 => (Decision::OnlyFeasible, Some(*index)),
            [index] => (Decision::Preferred, Some(*index)),
            [first, ..] => {
                let mut pairs = winners.iter().enumerate().flat_map(|(i, &left)| {
                    winners[i + 1..].iter().map(move |&right| (left, right))
                });
                let metrics = |left: usize, right: usize| {
                    self.candidates[left]
                        .metrics
                        .compare(self.candidates[right].metrics)
                };
                if pairs
                    .clone()
                    .any(|(left, right)| metrics(left, right).is_none())
                {
                    (Decision::Incomparable, None)
                } else if pairs.all(|(left, right)| metrics(left, right) == Some([Equal; 2])) {
                    (Decision::Tied, Some(*first))
                } else {
                    (Decision::Tradeoff, None)
                }
            }
        };
    }

    pub(super) fn needs_opportunity(&self) -> bool {
        self.can_discover && self.frontier.is_empty() && self.survey.is_none() && self.decision_context.as_ref().is_none_or(|c| c.offers.iter().all(|o| o.activity == OpportunityActivity::Prepare))
    }

    pub(crate) fn ai_source_local(&self) -> bool { self.strategic_advice().is_none() }

    pub(crate) fn summary(&self) -> String {
        let summary = match self.executive.as_ref() {
            Some(ExecutiveDecision::Conditional { candidate, preparation }) => {
                let preparation = preparation.as_ref().map_or("", |step| step.action.as_str());
                format!("Preparation or verification required. {} {} {preparation}", candidate.destination, candidate.action)
            }
            Some(ExecutiveDecision::Insufficient(gap)) => format!("{}\n{}", gap.message(), self.opportunity_summary()),
            _ => self.opportunity_summary(),
        };
        summary
    }

    pub(super) fn vista_guidance(&self) -> Option<String> {
        if let Some(offer) = self.ranked_opportunities().into_iter().find(|offer| {
            offer.activity == OpportunityActivity::Redeem && offer.action.contains("Vista Genomics")
        }) {
            return Some(offer.line());
        }
        let candidate = self.selected.map(|index| &self.candidates[index])?;
        matches!(candidate.id, CandidateId::Vista { .. })
            .then(|| format!("{} {}", candidate.action(), candidate.metrics.text()))
    }

    pub(crate) fn opportunity_summary(&self) -> String {
        if let Some(context) = &self.decision_context {
            let primary = self.strategic_advice().map_or(&context.offers[0], |advice| &context.offers[advice.primary]);
            if primary.activity == OpportunityActivity::Map && self.selected.is_none() && self.strategic_advice().is_none() {
                return format!("{} Review {} for its estimated added mapping value. {}", self.local_summary(), primary.destination, primary.outcome);
            }
            if self.projections.iter().any(|t| t.choice.opportunity_id() == primary.id) {
                return primary.outcome.clone();
            }
            if self.strategic_advice().is_some() || self.recent_sale.is_some() || matches!(primary.activity, OpportunityActivity::Service | OpportunityActivity::Survey | OpportunityActivity::Trade | OpportunityActivity::Mining) || primary.activity == OpportunityActivity::Redeem && self.selected.is_none_or(|i| !matches!(self.candidates[i].id, CandidateId::Vista { .. })) {
                let source = if self.strategic_advice().is_some() { "AI-assisted" } else { "Local" };
                let cycle = if self.recent_sale.is_some() { "Redemption recorded. Check the confirmed balance before committing to the next expedition. " } else { "" };
                let mut line = format!("{cycle}{source} · {}", primary.line());
                if let Some(advice) = self.strategic_advice() {
                    if !line.contains(advice.rationale()) { line.push_str(&format!(". Decision basis · {}", advice.rationale())); }
                    if let Some(phase) = advice.next_phase() { line.push_str(&format!(". {phase}")); }
                }
                return line;
            }
        }
        if self.frontier.is_empty() {
            if self.candidates.iter().any(|candidate| candidate.requirements.iter().any(|(req,state)| matches!(req, Requirement::Conditions | Requirement::Area) && *state != PrerequisiteState::Satisfied)) {
                return self.local_summary();
            }
            if let Some(survey) = &self.survey {
                let destinations = survey
                    .leads
                    .iter()
                    .map(|lead| lead.destination())
                    .collect::<Vec<_>>()
                    .join(" / ");
                return format!(
                    "Review {destinations} for your next survey. Check travel and landing access, equipment and your saved conditions. Estimates depend on completing the recorded activity and redeeming the resulting data."
                );
            }
            if let Some(activity) = &self.activity {
                return format!("{activity} {}", self.survey_notice.unwrap_or_default()).trim_end().into();
            }
            if let Some(notice) = self.survey_notice {
                let local = self.local_summary();
                return format!("{local} {notice}");
            }
        }
        self.local_summary()
    }

    fn local_summary(&self) -> String {
        let Some(choice) = self.selected.map(|index| &self.candidates[index]) else {
            return match self.decision {
                Decision::Blocked if self.candidates.is_empty() => self.refresh.into(),
                Decision::Blocked => format!(
                    "Mission blocked. {}",
                    self.candidates.iter().flat_map(|candidate| &candidate.requirements)
                        .find(|(_, state)| *state != PrerequisiteState::Satisfied)
                        .map_or(self.refresh, |(fact, state)| fact.reason(*state))
                ),
                Decision::Tradeoff => "Choose a mapping option below. Higher estimated value comes with a longer distance from system arrival.".into(),
                _ => "No preferred activity can be established. Some measurements are unavailable or use different bases. Review the feasible options below.".into(),
            };
        };
        let reason = match self.decision {
            _ if matches!(choice.id, CandidateId::Vista { .. }) => "The docked station lists Vista Genomics and your journal identifies held samples",
            _ if matches!(choice.id, CandidateId::Sample { .. }) => "The genetic sampler already holds an unfinished chain on this body",
            Decision::OnlyFeasible => "Only feasible activity in the journal evidence reviewed",
            Decision::Tied => "Tied on both measurements. Displayed first by stable body ID",
            _ => "At least as good on both mapping measurements and better on one",
        };
        format!("{reason}. {} {}", choice.action(), choice.metrics.text())
    }

    pub(crate) fn executive_decision(&self) -> Option<&ExecutiveDecision> {
        self.executive.as_ref()
    }

    pub(crate) fn strategic_advice(&self) -> Option<&Ranking> {
        self.executive.as_ref()?.ranking()
    }

    pub(crate) fn research_details(&self) -> Option<&str> {
        self.income_report.as_deref()
    }

    pub(crate) fn ranked_opportunities(&self) -> Vec<&Opportunity> {
        let Some(context) = &self.decision_context else { return Vec::new() };
        let Some(advice) = self.strategic_advice() else { return context.offers.iter().collect() };
        let reviewed: Vec<_> = std::iter::once(advice.primary).chain(advice.alternatives.iter().copied()).collect();
        reviewed.iter().copied().chain((0..context.offers.len()).filter(|i| !reviewed.contains(i)))
            .map(|i| &context.offers[i]).collect()
    }

    #[cfg(test)]
    pub(crate) fn append_rejected_mapping_fixture(&mut self) {
        self.candidates.push(Candidate {
            id: CandidateId::Map { system: 10477373803, body: 3 },
            name: "Sol C".into(),
            observed_at: Timestamp(5),
            equipment_at: None,
            metrics: Metrics::Mapping { added_credits: Some(123), arrival_ls: Some(65_f64.to_bits()) },
            requirements: vec![(Requirement::Equipment, PrerequisiteState::Unmet)],
            held_samples: Vec::new(),
        });
    }

    // Keep the stable candidate key alongside the existing presentation so that
    // unranked and rejected evaluations can also be inspected by the Dashboard.
    pub(crate) fn candidate_records(&self) -> Vec<(String, String, String)> {
        let order = self
            .frontier
            .iter()
            .copied()
            .chain((0..self.candidates.len()).filter(|index| !self.frontier.contains(index)));
        order
            .take(MAX_SHOWN)
            .map(|index| {
                let candidate = &self.candidates[index];
                let state = if Some(index) == self.selected {
                    "Suggested"
                } else if self.frontier.contains(&index) {
                    "Feasible alternative"
                } else if candidate.feasible() {
                    "Outperformed on the mapping measurements"
                } else if candidate
                    .requirements
                    .iter()
                    .any(|(_, state)| *state == PrerequisiteState::Unmet)
                {
                    "Rejected"
                } else {
                    "Verification required"
                };
                let mut line = format!(
                    "{} · {state}\n{}\n{}",
                    candidate.name,
                    candidate.metrics.text(),
                    candidate.evidence_text()
                );
                for (fact, state) in &candidate.requirements {
                    if *state != PrerequisiteState::Satisfied {
                        line.push('\n');
                        line.push_str(fact.reason(*state));
                    }
                }
                if self.frontier.contains(&index) && Some(index) != self.selected {
                    line.push('\n');
                    line.push_str(&candidate.action());
                    if !candidate.sale_action().is_empty() {
                        line.push('\n');
                        line.push_str(candidate.sale_action());
                    }
                    if self.follow_balance {
                        line.push('\n');
                        line.push_str(REFRESH_BALANCE);
                    }
                }
                (candidate.key(), format!("{} · {state}", candidate.name), line)
            })
            .collect()
    }

    pub(crate) fn options(&self) -> Vec<String> {
        let mut lines: Vec<_> = self.candidate_records().into_iter().map(|(_, _, line)| line).collect();
        if self.candidates.len() > MAX_SHOWN {
            lines.push(format!(
                "{} evaluated options omitted here.",
                self.candidates.len() - MAX_SHOWN
            ));
        }
        if self.limited {
            lines.push(format!("All bodies checked. Comparing {MAX_MAPPING_BODIES} mapping options by feasibility, estimated added credits and arrival distance."));
        }
        if let Some(survey) = &self.survey {
            lines.extend(survey.lines());
        }
        if let Some(advice) = self.strategic_advice() {
            for &index in advice.alternatives.iter().rev() {
                let offer = &advice.context.offers[index];
                lines.insert(0, format!("AI-assisted alternative · {} · {}", offer.line(), offer.evidence));
            }
        }
        if let Some(context) = &self.decision_context {
            for offer in &context.offers {
                if matches!(offer.activity, OpportunityActivity::Service | OpportunityActivity::Survey) || offer.activity == OpportunityActivity::Redeem && !self.candidates.iter().any(|c| c.name == offer.destination) {
                    lines.push(format!("{} · {}", offer.line(), offer.evidence));
                }
            }
        }
        lines.extend(self.trades.iter().map(|(route, line)| {
            if route.mining {
                format!("Conditional mining mission · {}\n{line}", route.instructions())
            } else if route.travel_to_pickup {
                line.replacen("Trade lead · ", "Conditional trade mission · ", 1)
            } else {
                line.replacen("Trade lead · ", "Feasible trade mission · ", 1)
            }
        }));
        lines
    }

    pub(super) fn has_survey(&self) -> bool {
        self.survey.is_some()
    }

    fn single_survey(&self) -> Option<&survey::SurveyLead> {
        if let Some(context) = &self.decision_context {
            let primary = &context.offers[self.strategic_advice().map_or(0, |advice| advice.primary)];
            if primary.activity != OpportunityActivity::Travel { return None; }
            if self.strategic_advice().is_some() {
                return self.survey.as_ref()?.leads.iter().find(|lead| lead.opportunity().id == primary.id);
            }
        }
        match self.survey.as_ref()?.leads.as_slice() {
            [lead] if self.frontier.is_empty() => Some(lead),
            _ => None,
        }
    }

    pub(super) fn steps(&self) -> Vec<PlanStep> {
        let Some(candidate) = self.selected.map(|index| &self.candidates[index]) else {
            return self
                .single_survey()
                .map(|lead| lead.step())
                .into_iter()
                .collect();
        };
        self.steps_for(candidate)
    }

    fn steps_for(&self, candidate: &Candidate) -> Vec<PlanStep> {
        let (activity, sale) = candidate.completions();
        let mut steps = vec![PlanStep {
            id: 1,
            action: Action::MissionActivity,
            after: vec![],
            requires: vec![Fact::Baseline],
            completion: Some(activity),
        }];
        let sale_step = if let Some(sale) = sale {
            steps.push(PlanStep {
                id: 2,
                action: Action::MissionSale,
                after: vec![1],
                requires: vec![],
                completion: Some(sale),
            });
            2
        } else {
            1
        };
        if self.follow_balance {
            steps.push(PlanStep {
                id: sale_step + 1,
                action: Action::MissionBalance,
                after: vec![sale_step],
                requires: vec![],
                completion: Some(Completion::BalanceObservedAfterSale),
            });
        }
        steps
    }

    pub(super) fn step_text(&self, action: Action) -> String {
        let Some(candidate) = self.selected.map(|index| &self.candidates[index]) else {
            return self
                .single_survey()
                .map_or_else(String::new, |lead| lead.action());
        };
        match action {
            Action::MissionActivity => candidate.action(),
            Action::MissionSale => candidate.sale_action().into(),
            Action::MissionBalance => REFRESH_BALANCE.into(),
            _ => String::new(),
        }
    }

    pub(crate) fn action_lines(&self) -> impl Iterator<Item = String> + '_ {
        self.activity.iter().filter(|_| !self.frontier.is_empty() || self.survey.is_some()).cloned().chain(
            self.steps().into_iter().skip(1).map(|step| self.step_text(step.action))
        )
    }

    pub(super) fn validate(
        &self,
        prerequisites: &[super::Prerequisite],
    ) -> Result<(), super::PlanError> {
        for &index in self.frontier.iter().take(MAX_SHOWN) {
            super::validate_and_order(prerequisites, &mut self.steps_for(&self.candidates[index]))?;
        }
        if self.frontier.is_empty()
            && let Some(survey) = &self.survey
        {
            for lead in &survey.leads {
                super::validate_and_order(prerequisites, &mut vec![lead.step()])?;
            }
        }
        Ok(())
    }

    pub(super) fn blocked(&self) -> bool {
        self.selected.is_none() && self.trades.is_empty()
    }
}

/// Compare only commensurate, known metrics. An unknown comparison cannot establish dominance.
fn nondominated<T>(
    candidates: &[T],
    compare: impl Fn(&T, &T) -> Option<[std::cmp::Ordering; 2]>,
) -> Vec<usize> {
    use std::cmp::Ordering::{Greater, Less};
    candidates
        .iter()
        .enumerate()
        .filter(|(_, candidate)| {
            !candidates.iter().any(|other| {
                compare(other, candidate)
                    .is_some_and(|order| !order.contains(&Less) && order.contains(&Greater))
            })
        })
        .map(|(index, _)| index)
        .collect()
}

fn known(value: bool) -> PrerequisiteState {
    if value {
        PrerequisiteState::Satisfied
    } else {
        PrerequisiteState::Unknown
    }
}

fn verified(value: bool) -> PrerequisiteState {
    if value {
        PrerequisiteState::Satisfied
    } else {
        PrerequisiteState::Unmet
    }
}

fn activity_line(game: &nexus_model::GameState, domain: Domain, in_area: bool) -> Option<String> {
    let loc = &game.location;
    let mut observations = Vec::new();
    if matches!(domain, Domain::Exobiology | Domain::Both) {
        if let Some(sample) = game.exobio.current.as_ref().filter(|sample| {
            sample.system_address == loc.system_address && Some(sample.body_id) == loc.body_id
        }) {
            observations.push(format!("Sampling {} on {} · {}/3 recorded. Continue the current Genetic Sampler chain if the site meets your conditions.", sample.species, sample.body_name, sample.stage));
        }
        if game.objective_sample_records().is_some_and(|samples| !samples.is_empty()) {
            observations.push("Biological discoveries held. Check Vista Genomics for redemption and confirm the journal sale before counting credits.".into());
        }
    }
    if matches!(domain, Domain::Exploration | Domain::Both) {
        if game.exploration.unsold().next().is_some() {
            observations.push("Cartographic discoveries held. Check Exploration → Unsold data and redeem eligible scans at Universal Cartographics.".into());
        } else if game.exploration.current_system().is_some_and(|system| {
            system.address == loc.system_address && system.bodies.values().any(|body| body.has_scan)
        }) {
            observations.push("Exploration scans are recorded in this system. Review the system for unmapped bodies.".into());
        }
    }
    if observations.is_empty() {
        return None;
    }
    if !in_area {
        observations.push("Confirm whether this activity fits your saved area and conditions. Its proceeds remain unverified.".into());
    }
    Some(observations.join(" "))
}

enum Region {
    Any,
    Exact(String),
    Anchor { name: String, position: [f64; 3] },
    Radius { center: [f64; 3], ly: u32 },
    Unverified,
}

fn radius_clause(clause: &str) -> Option<(u32, &str)> {
    let (ly, name) = clause.strip_prefix("within ")?.split_once(" ly of ")?;
    let ly = ly.parse::<u32>().ok().filter(|ly| (1..=1000).contains(ly))?;
    (!name.trim().is_empty()).then_some((ly, name.trim()))
}

impl Region {
    fn capture(description: &str, constraints: &str, game: &nexus_model::GameState) -> Self {
        let purpose = description.trim().trim_end_matches('.').to_ascii_lowercase();
        let constraints = constraints.to_ascii_lowercase();
        let clauses: Vec<_> = constraints.split([',', ';', '.', '\n']).map(str::trim).collect();
        let named = purpose.split_once(" around ").or_else(|| purpose.split_once(" near "))
            .map(|(_, name)| name.trim());
        let exact: Vec<_> = clauses.iter().filter_map(|clause| clause.strip_prefix("stay in "))
            .chain(purpose.split_once(" in ").map(|(_, name)| name.trim()).filter(|_| named.is_none()))
            .collect();
        let circles: Vec<_> = clauses.iter().filter_map(|clause| radius_clause(clause)).collect();
        let near: Vec<_> = clauses.iter().filter_map(|clause| {
            clause.strip_prefix("stay near ").or_else(|| clause.strip_prefix("stay around "))
        }).collect();
        match (circles.as_slice(), exact.as_slice()) {
            ([(ly, name)], []) if named.is_none_or(|hint| hint == *name)
                && near.iter().all(|hint| hint == name) =>
            {
                let loc = &game.location;
                let center = if loc.system.eq_ignore_ascii_case(name) {
                    loc.star_pos
                } else {
                    let mut matches = game.exploration.systems.values()
                        .filter(|system| system.name.eq_ignore_ascii_case(name));
                    match (matches.next(), matches.next()) {
                        (Some(system), None) => system.star_pos,
                        (None, None) => crate::pages::galaxy_map::LANDMARKS.iter()
                            .find(|(landmark, _)| landmark.eq_ignore_ascii_case(name)).map(|(_, pos)| *pos),
                        _ => None,
                    }
                };
                center.filter(|pos| pos.iter().all(|axis| axis.is_finite()))
                    .map_or(Self::Unverified, |center| Self::Radius { center, ly: *ly })
            }
            ([], [name, ..]) if named.is_none() && near.is_empty() && !name.is_empty()
                && exact.iter().all(|other| other == name) => Self::Exact((*name).into()),
            ([], []) if named.or_else(|| near.first().copied()).is_some_and(|anchor| {
                near.iter().all(|name| *name == anchor)
                    && game.location.system.eq_ignore_ascii_case(anchor)
                    && game.location.star_pos.is_some_and(|p| p.iter().all(|axis| axis.is_finite()))
            }) => game.location.star_pos.map_or(Self::Unverified, |position| Self::Anchor { name: game.location.system.clone(), position }),
            ([], []) if named.is_none() && near.is_empty() => Self::Any,
            _ => Self::Unverified,
        }
    }

    fn for_income(intent: &IncomeIntent, game: &nexus_model::GameState) -> Self {
        if let Some(system) = &intent.stay_in {
            if intent.radius.as_ref().and_then(|(_, anchor)| anchor.as_ref())
                .is_some_and(|anchor| !anchor.eq_ignore_ascii_case(system))
            {
                return Self::Unverified;
            }
            return Self::Exact(system.clone());
        }
        if let Some((ly, anchor)) = &intent.radius {
            let anchor = anchor.as_deref().unwrap_or(&game.location.system);
            return Self::capture("", &format!("within {ly} ly of {anchor}"), game);
        }
        Self::Any
    }

    fn contains(&self, name: &str, position: Option<[f64; 3]>) -> bool {
        match self {
            Self::Any => true,
            Self::Anchor { name: anchor, position: center } => anchor.eq_ignore_ascii_case(name) && position.as_ref() == Some(center),
            Self::Exact(system) => system.eq_ignore_ascii_case(name),
            Self::Radius { center: [a, b, c], ly } => position.is_some_and(|[x,y,z]| {
                (x-a).hypot(y-b).hypot(z-c) <= f64::from(*ly)
            }),
            Self::Unverified => false,
        }
    }
}

#[derive(Clone, Copy)]
struct Restrictions {
    area: bool,
    conditions: bool,
    biology_priority: bool,
    balance: bool,
}

impl Restrictions {
    fn capture(constraints: &str, area: bool, balance: bool) -> Self {
        let mut result = Self { area, conditions: true, biology_priority: false, balance };
        for clause in constraints
            .to_ascii_lowercase()
            .split([',', ';', '.', '\n'])
        {
            match clause.trim() {
                ""
                | "avoid combat"
                | "sell regularly"
                | "sell data regularly"
                | "sell biological data regularly" => {}
                "prioritize high-value biology"
                | "prioritize high-value biological discoveries"
                | "prioritize high-value exobiology" => {
                    result.biology_priority = true;
                }
                other => {
                    if radius_clause(other).is_none()
                        && !["stay in ", "stay near ", "stay around "].iter().any(|prefix| other.starts_with(prefix))
                    {
                        result.conditions = false;
                    }
                }
            }
        }
        result
    }

    fn requirements(self) -> Vec<(Requirement, PrerequisiteState)> {
        vec![
            (Requirement::Area, known(self.area)),
            (Requirement::Conditions, known(self.conditions)),
            (Requirement::Balance, known(self.balance)),
        ]
    }
}

#[cfg(test)]
#[test]
fn income_comparison_prefers_supported_conservative_rate_and_uses_travel_when_rates_are_unknown() {
    let farther = IncomeEconomics { travel: Some(20.0_f64.to_bits()), rate: Some([800, 1_200]), ..Default::default() };
    let nearer = IncomeEconomics { travel: Some(4.0_f64.to_bits()), rate: Some([600, 2_000]), ..Default::default() };
    let unknown_near = IncomeEconomics { travel: nearer.travel, ..Default::default() };
    let unknown_far = IncomeEconomics { travel: farther.travel, ..Default::default() };
    assert!(income_order(2, farther) < income_order(2, nearer));
    assert!(income_order(2, nearer) < income_order(2, unknown_near));
    assert!(income_order(3, unknown_near) < income_order(3, unknown_far));
    assert!(income_order(2, unknown_far) < income_order(3, farther));
}

#[test]
fn income_scenario_preserves_losses_and_rejects_invalid_intervals() {
    assert_eq!(after_fuel(1000, [30, 60], [100, 300]), Some([700, 1800]));
    assert_eq!(after_fuel(100, [30, 60], [200, 400]), Some([-600, -100]));
    assert_eq!(after_fuel(100, [0, 30], [1, 2]), None);
    assert_eq!(after_fuel(100, [30, 20], [1, 2]), None);
}

/// Incremental DSS estimate shared by the planner and the survey tool.
pub(crate) fn mapping_gain(body: &nexus_model::exploration::Body) -> Option<u64> {
    if !body.has_scan || !body.is_mappable() || body.mapped || body.map_sold {
        return None;
    }
    // The specialist model defaults omitted class/mass and discovery flags.
    // Only compare its projection when the underlying scan supplied them.
    (body.unsold
        && body
            .planet_class
            .as_ref()
            .is_some_and(|class| !class.is_empty())
        && body
            .mass_em
            .is_some_and(|mass| mass.is_finite() && mass > 0.0)
        && body.was_discovered.is_some()
        && body.was_mapped.is_some())
    .then(|| {
        body.value
            .mapped
            .checked_sub(body.value.current)
            .and_then(|value| value.try_into().ok())
    })
    .flatten()
}

#[test]
fn recovery03_compares_cycle_rates_and_after_fuel_scenarios() {
    use super::{fixture_input, mapping_fixture};
    let (model, mut memory) = mapping_fixture();
    memory.objectives[0].draft = crate::objectives::goal::interpret("Maximize income").unwrap();
    let mut mission = fixture_input(&memory, 1, &model, true)
        .generate(1)
        .unwrap()
        .mission
        .unwrap();
    let template = mission.decision_context.take().unwrap().offers.remove(0);
    let mut offers = [template.clone(), template];
    mission.income_economics.clear();
    // Higher gross per trip loses to the shorter cycle. Fuel costs can reverse that comparison.
    for (offer, (id, gross, minutes)) in
        offers.iter_mut().zip([("map", 1200, 60), ("bio", 800, 30)])
    {
        offer.id = id.into();
        offer.activity = OpportunityActivity::Travel;
        mission.income_economics.push((
            id.into(),
            IncomeEconomics {
                rate: Some([gross * 60 / minutes; 2]),
                minutes: Some([minutes; 2]),
                ..Default::default()
            },
        ));
    }
    mission.rank_income_offers(&mut offers);
    assert_eq!(offers[0].id, "bio");
    for (index, gross, cost) in [(0, 1200, 100), (1, 800, 300)] {
        let e = &mut mission.income_economics[index].1;
        let scenario = crate::objectives::valuation::Scenario {
            total: e.minutes.unwrap(), travel: [0;2], activity: e.minutes.unwrap(), gross_hourly: e.rate,
        };
        e.budget = scenario.budget(Some(gross), None, Some([cost;2]));
    }
    mission.rank_income_offers(&mut offers);
    assert_eq!(offers[0].id, "map");
}
