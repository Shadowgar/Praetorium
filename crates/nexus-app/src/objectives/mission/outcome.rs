use super::{
    Accepted, Activity, Choice, Cursor, Evidence, Kind, Lifecycle, Provenance, Step,
    journal::Observation,
};
use crate::objectives::{MAX_TEXT, validate_text};
use nexus_data::names::group_unsigned;
use nexus_journal::{Event, Timestamp};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub(in crate::objectives) enum Estimate {
    MappingAdded(u64),
    SurveyMapping(u64),
    BodyBiology(u64),
    Species {
        name: String,
        base: u64,
        conditional: Option<u64>,
    },
}

impl Estimate {
    pub(super) fn valid(&self, choice: &Choice) -> bool {
        match self {
            Self::SurveyMapping(_) => choice.activity == Activity::Survey && matches!(choice.provenance, Provenance::Search { .. }),
            Self::MappingAdded(_) => choice.activity == Activity::Mapping,
            Self::BodyBiology(_) => matches!(choice.provenance, Provenance::Search { .. }),
            Self::Species {
                name,
                base,
                conditional,
            } => {
                matches!(choice.provenance, Provenance::Search { .. })
                    && validate_text(name, MAX_TEXT, true).is_ok()
                    && conditional.is_none_or(|amount| amount > *base)
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
enum ResultKind {
    UnattributedSale,
    UnverifiedMappingLoss,
    Lost,
    Redeemed { base: u64, bonus: u64 },
}

/// Even an explicit system list does not identify individual body proceeds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum CartographyReceipt {
    System(u64),
    Batch(u64),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Settlement {
    at: Timestamp,
    event: Cursor,
    result: ResultKind,
    no_spend: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SampleSettlement {
    analysis: u8,
    // The verified journal cursor is already tracked by the mission checkpoint.
    // Keep the relative journal position for each receipt within the V3 blob limit.
    event: (Timestamp, u32, u64),
    at: Timestamp,
    result: ResultKind,
    no_spend: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::objectives) struct Track {
    pub estimate: Option<Estimate>,
    accepted_at: Timestamp,
    closed_at: Option<Timestamp>,
    pub replaced: bool,
    // A verified inventory excludes competing specimens from before acceptance.
    // Later competing analyses or incomplete coverage can defeat that proof.
    clean_biology: bool,
    no_spend: bool,
    gap: bool,
    mapping: Option<Settlement>,
    organic: Option<Settlement>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    samples: Vec<SampleSettlement>,
    #[serde(default)]
    fuel: u64,
    #[serde(default)]
    services: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) landed: Option<Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    cartography: Option<CartographyReceipt>,
}

impl Track {
    pub fn new(choice: &Choice, at: Timestamp, clean_biology: bool) -> Self {
        Self {
            estimate: choice.estimate.clone(),
            accepted_at: at,
            closed_at: None,
            replaced: false,
            clean_biology,
            no_spend: true,
            gap: false,
            mapping: None,
            organic: None,
            samples: Vec::new(),
            fuel: 0,
            services: 0,
            landed: None,
            cartography: None,
        }
    }

    pub fn close(&mut self, at: Timestamp, replaced: bool) {
        self.closed_at = Some(at);
        self.replaced = replaced;
    }

    pub fn interrupt(&mut self) {
        self.gap = true;
        self.clean_biology = false;
        self.no_spend = false;
    }

    pub(super) fn valid(&self, plan: &Accepted) -> bool {
        self.estimate == plan.choice.estimate
            && self.cartography.is_none_or(|receipt| {
                let (CartographyReceipt::System(amount) | CartographyReceipt::Batch(amount)) = receipt;
                amount > 0 && self.mapping.as_ref().is_some_and(|s| s.result == ResultKind::UnattributedSale)
            })
            && self.landed.is_none_or(|at| !at.is_zero() && plan.body_id().is_some() && plan.choice.activity == Activity::SurveyAndSample)
            && (!self.replaced || self.closed_at.is_some() && plan.state == Lifecycle::Abandoned)
            && (self.closed_at.is_none()
                || matches!(plan.state, Lifecycle::Abandoned | Lifecycle::Retired))
            && (!self.gap || !self.no_spend)
            && (self.samples.is_empty() || plan.choice.collection().is_some() && self.organic.is_none())
            && self.samples.iter().enumerate().all(|(index, record)| {
                !self.samples[..index].iter().any(|prior| prior.analysis == record.analysis)
                    && plan.analyses().nth(usize::from(record.analysis))
                        .is_some_and(|event| event.locator.order() < Some(record.event))
                    && Some(record.event) <= plan.cursor.order()
                    && match record.result {
                        ResultKind::Redeemed { base, bonus } => base.checked_add(bonus).is_some(),
                        ResultKind::UnattributedSale | ResultKind::Lost => true,
                        ResultKind::UnverifiedMappingLoss => false,
                    }
            })
            && [
                (Kind::Mapping, self.mapping.as_ref()),
                (Kind::Analyse, self.organic.as_ref()),
            ]
            .into_iter()
            .all(|(kind, settlement)| {
                settlement.is_none_or(|record| {
                    record.event.valid()
                        && record.event.order() <= plan.cursor.order()
                        && acquired(&plan.steps, kind)
                            .is_some_and(|evidence| evidence.locator.order() < record.event.order())
                        && match record.result {
                            ResultKind::Redeemed { base, bonus } => {
                                kind == Kind::Analyse && base.checked_add(bonus).is_some()
                            }
                            ResultKind::Lost => kind == Kind::Analyse,
                            ResultKind::UnverifiedMappingLoss => kind == Kind::Mapping,
                            ResultKind::UnattributedSale => true,
                        }
                })
            })
    }

    pub(super) fn predates_approval(&self, at: Timestamp) -> bool {
        at < self.accepted_at
    }

    pub(super) fn recorded_trade_costs(&self) -> Option<u64> {
        if self.gap {
            return None;
        }
        self.fuel.checked_add(self.services)
    }

    pub(super) fn trade_expenses(&self) -> Option<String> {
        let total = self.recorded_trade_costs()?;
        if total == 0 && !self.no_spend {
            return None;
        }
        let coverage = if self.no_spend {
            "recorded"
        } else {
            "recorded · additional costs unknown"
        };
        Some(format!(
            "{} Cr {coverage} (fuel {} · services {})",
            group_unsigned(total),
            group_unsigned(self.fuel),
            group_unsigned(self.services)
        ))
    }

    pub fn observe(plan: &mut Accepted, event: &Observation) {
        let landing = matches!(&event.event, Event::Touchdown(l)
            if plan.choice.activity == Activity::SurveyAndSample
            && plan.system_id() == Some(l.system_address) && event.system() == l.system_address
            && plan.body_id() == Some(l.body_id) && plan.choice.target.named(&l.star_system, &l.body)
            && l.on_station != Some(true) && l.on_planet != Some(false)
            && l.taxi != Some(true) && l.multicrew != Some(true)
            && l.player_controlled != Some(false) && !event.at.is_zero());
        let mapped = acquired(&plan.steps, Kind::Mapping).is_some();
        let sample = acquired(&plan.steps, Kind::Analyse);
        let scoped_collection = plan.choice.collection().is_some();
        let analyses: Vec<_> = plan.steps.iter().flat_map(Step::analyses).collect();
        let Some(track) = plan.outcome.as_mut() else {
            return;
        };
        use super::journal::Financial;
        if !event.scoped {
            if event.unowned {
                if !matches!(event.financial, Financial::Neutral | Financial::Receipt) || event.may_remove_organic_reward() {
                    track.interrupt();
                } else if event.may_add_organic_reward() {
                    // Another possible specimen defeats uniqueness. The
                    // mission's own analysis remains held until a sale or loss.
                    track.clean_biology = false;
                }
            }
            return;
        }
        if plan.choice.activity == Activity::Trade
            && matches!(event.event, Event::MarketBuy(_) | Event::MarketSell(_))
            && (track.predates_approval(event.at) || plan.steps.iter().any(|s| s.evidence.iter().any(|e| e.locator.digest == event.cursor.digest || e.observation.folded.contains(&event.cursor.digest)))) {
            // Matched commodity flows have their own cost basis and proceeds.
            return;
        }
        if landing && !track.gap && plan.state == Lifecycle::Running {
            track.landed.get_or_insert(event.at);
        }
        // Include outbound fuel before collection as well as the return to Vista.
        if !track.gap && track.organic.is_none() && (plan.state == Lifecycle::Running || analyses.len() > track.samples.len())
            && let Financial::Fuel(cost) | Financial::Service(cost) = event.financial
        {
            let account = if matches!(event.financial, Financial::Service(_)) { &mut track.services } else { &mut track.fuel };
            if let Some(total) = account.checked_add(cost) {
                *account = total;
            } else {
                track.no_spend = false;
            }
        } else {
            track.no_spend &= matches!(event.financial, Financial::Neutral | Financial::Receipt);
        }
        let settlement = |result| Settlement {
            at: event.at,
            event: event.cursor.clone(),
            result,
            no_spend: track.no_spend,
        };
        if mapped && track.mapping.is_none() && !track.gap && event.cartographic_sale {
            // Systems is explicit on SellExplorationData. MultiSell's Discovered
            // list alone cannot identify every sold item or apportion the batch.
            let target = &plan.choice.target.system;
            let (relevant, receipt) = match &event.event {
                Event::SellExplorationData(sale) => {
                    let named = sale.systems.iter().any(|name| name.eq_ignore_ascii_case(target));
                    let amount = u64::try_from(sale.total_earnings).ok().filter(|v| named && *v > 0);
                    (named || sale.systems.is_empty(), amount.map(|n| {
                        if sale.systems.len() == 1 { CartographyReceipt::System(n) }
                        else { CartographyReceipt::Batch(n) }
                    }))
                }
                Event::MultiSellExplorationData(sale) => {
                    let named = sale.discovered.iter().any(|s| s.system_name.eq_ignore_ascii_case(target));
                    let amount = u64::try_from(sale.total_earnings).ok().filter(|v| named && *v > 0);
                    (named || sale.discovered.is_empty(), amount.map(CartographyReceipt::Batch))
                }
                _ => (true, None),
            };
            if relevant {
                track.cartography = receipt;
                track.mapping = Some(settlement(ResultKind::UnattributedSale));
            }
        }
        if scoped_collection {
            if track.gap {
                return;
            }
            for (index, analysis) in analyses.iter().enumerate() {
                if track.sample_settlement(index).is_some() {
                    continue;
                }
                let result = if event.organic_sale {
                    organic_sale(event, &analysis.observation, track.clean_biology)
                } else if matches!(event.event, Event::Died(_)) {
                    Some(ResultKind::Lost)
                } else {
                    None
                };
                if let Some(result) = result && let Some(position) = event.cursor.order() {
                    track.samples.push(SampleSettlement {
                        analysis: index as u8,
                        event: position,
                        at: event.at,
                        result,
                        no_spend: track.no_spend,
                    });
                }
            }
            if matches!(event.event, Event::Died(_)) {
                if mapped && track.mapping.is_none() {
                    track.mapping = Some(settlement(ResultKind::UnverifiedMappingLoss));
                }
                track.clean_biology = true;
            } else if let Event::ScanOrganic(scan) = &event.event
                && scan.scan_type == "Analyse"
                && !analyses.iter().any(|analysis| analysis.locator == event.cursor)
                && plan.choice.collection().is_some_and(|scope| {
                    scope.species.iter().any(|species| super::Collection::matches(species, &scan.species))
                })
            {
                track.clean_biology = false;
            }
            return;
        }
        if let Some(sample) = sample
            && track.organic.is_none()
            && !track.gap
            && event.organic_sale
            && let Some(result) = organic_sale(event, &sample.observation, track.clean_biology)
        {
            track.organic = Some(settlement(result));
        }
        match &event.event {
            Event::Died(_) => {
                if mapped && track.mapping.is_none() && !track.gap {
                    // A map event alone does not establish it generated new unsold data.
                    track.mapping = Some(settlement(ResultKind::UnverifiedMappingLoss));
                }
                if sample.is_some() && track.organic.is_none() && !track.gap {
                    track.organic = Some(settlement(ResultKind::Lost));
                }
                track.clean_biology = true;
            }
            Event::ScanOrganic(scan) if scan.scan_type == "Analyse" => {
                // The step has already consumed this line if it completed
                // the mission analysis. Any competing specimen removes uniqueness.
                if !sample.is_some_and(|observed| {
                    observed.locator == event.cursor
                        || !scan.species.is_empty()
                            && observed.observation.species.as_deref() != Some(&scan.species)
                }) {
                    track.clean_biology = false;
                }
            }
            _ => {}
        }
    }

    pub(super) fn pending_sale(plan: &Accepted) -> Option<&'static str> {
        let track = plan.outcome.as_ref().filter(|track| !track.gap && !track.replaced)?;
        let biology = if plan.choice.collection().is_some() {
            Self::has_held_samples(plan)
        } else {
            track.organic.is_none() && acquired(&plan.steps, Kind::Analyse).is_some()
        };
        if biology {
            Some("Analysis recorded. Check Vista Genomics for unsold samples. Earnings require a sale receipt.")
        } else if track.mapping.is_none() && acquired(&plan.steps, Kind::Mapping).is_some() {
            Some("Mapping recorded. Check Universal Cartographics for eligible data and sell it. No sale confirmed yet.")
        } else {
            None
        }
    }

    pub fn follows_rewards(plan: &Accepted) -> bool {
        plan.outcome.as_ref().is_some_and(|track| {
            !track.gap
                && (track.mapping.is_none() && acquired(&plan.steps, Kind::Mapping).is_some()
                    || if plan.choice.collection().is_some() {
                        Self::has_held_samples(plan)
                    } else {
                        track.organic.is_none() && acquired(&plan.steps, Kind::Analyse).is_some()
                    })
        })
    }

    pub(super) fn has_held_samples(plan: &Accepted) -> bool {
        plan.outcome.as_ref().is_some_and(|track| {
            !track.gap && plan.analyses().count() > track.samples.len()
        })
    }

    fn sample_settlement(&self, analysis: usize) -> Option<&SampleSettlement> {
        self.samples.iter().find(|record| usize::from(record.analysis) == analysis)
    }
}

fn acquired(steps: &[Step], kind: Kind) -> Option<&Evidence> {
    steps.iter().flat_map(|step| &step.evidence).find(|event| event.kind == kind)
}

fn organic_sale(event: &Observation, sample: &super::Observed, unique: bool) -> Option<ResultKind> {
    let Event::SellOrganicData(sale) = &event.event else {
        return Some(ResultKind::UnattributedSale);
    };
    if !event.itemized_sale {
        return Some(ResultKind::UnattributedSale);
    }
    let mut rows = sale
        .bio_data
        .iter()
        .filter(|row| Some(row.species.as_str()) == sample.species.as_deref());
    let row = rows.next()?;
    if !unique
        || rows.next().is_some()
        || row
            .variant
            .as_ref()
            .is_some_and(|variant| sample.variant.as_ref() != Some(variant))
    {
        return Some(ResultKind::UnattributedSale);
    }
    Some(ResultKind::Redeemed {
        base: u64::try_from(row.value).ok()?,
        bonus: u64::try_from(row.bonus).ok()?,
    })
}

pub(in crate::objectives) fn estimate_line(estimate: Option<&Estimate>, accepted: bool) -> String {
    let prefix = if accepted { "Accepted estimate" } else { "Replacement estimate" };
    match estimate {
        Some(Estimate::SurveyMapping(amount)) => format!(
            "{prefix} - {} provider mapping estimate before fees", credits(*amount)
        ),
        Some(Estimate::MappingAdded(amount)) => format!(
            "{prefix} · {} added mapping value",
            credits(*amount)
        ),
        Some(Estimate::BodyBiology(amount)) => format!(
            "Search estimate · {} base for recorded biology on the body",
            credits(*amount)
        ),
        Some(Estimate::Species {
            name,
            base,
            conditional,
        }) => {
            let conditional = conditional.map_or_else(String::new, |amount| {
                format!(" · {} if first logged", credits(amount))
            });
            format!(
                "Search estimate · {name} · {} base{conditional}",
                credits(*base)
            )
        }
        None if accepted => "Accepted reward estimate · unknown".into(),
        None => "Replacement reward estimate · unknown".into(),
    }
}

// The Dashboard and the existing receipt narrative share the exact same coverage checks.
pub(super) fn statement(plan: &Accepted) -> (Vec<String>, super::Settlement) {
    let track = plan.outcome.as_ref();
    let map = acquired(&plan.steps, Kind::Mapping);
    let bio = acquired(&plan.steps, Kind::Analyse);
    let mapping = track.and_then(|track| track.mapping.as_ref());
    let organic = track.and_then(|track| track.organic.as_ref());
    let mapped = mapping.map(|record| record.result);
    let analysed = organic.map(|record| record.result);
    let current = track.is_some_and(|track| !track.gap) && plan.state != Lifecycle::Suspended;
    let species = bio
        .and_then(|evidence| evidence.observation.species.as_deref())
        .and_then(nexus_data::exobio::species);
    let mut lines = Vec::new();
    lines.push(estimate_line(plan.choice.estimate.as_ref(), true));
    if let Some(scan) = acquired(&plan.steps, Kind::Scan) {
        lines.push(format!("Body scan confirmed {}. First discovery remains unverified.", scan.at.to_iso()));
    }
    if let Some(CartographyReceipt::System(receipt)) = track.and_then(|t| t.cartography) {
        lines.push(format!("Universal Cartographics system receipt {} for {}. May include other bodies. Excluded from mission net and body estimate variance.",
            credits(receipt), plan.choice.target.system));
    }
    if plan.choice.collection().is_some() {
        lines.extend(collection_lines(plan));
    }
    lines.push(if map.is_some() && mapping.is_none() {
        "Mapping reward · unknown · map verified, sellable value unverified".into()
    } else {
        reward_line("Mapping", map, mapping, current)
    });
    if plan.choice.activity == Activity::SurveyAndSample && plan.choice.collection().is_none() {
        lines.push(reward_line("Biology", bio, organic, current));
    }
    if plan.choice.collection().is_some() {
        let mut settlement = super::Settlement::default();
        if let Some((fuel, seconds, rate)) = settled_collection(plan) {
            let duration = duration_text(Some(seconds));
            lines.push(format!("Acceptance through Vista sale in {duration}. Net after recorded expenses {rate} Cr/h."));
            let services = track.map_or(0, |t| t.services);
            settlement.recorded_expenses = Some(format!("{fuel} Cr fuel + {services} Cr services through Vista sale"));
            settlement.work_time = Some(duration);
            settlement.net_rate = Some(rate.to_string());
        }
        return (lines, settlement);
    }
    if let Some(Estimate::Species { name, base, .. }) = &plan.choice.estimate
        && let Some(ResultKind::Redeemed { base: actual, .. }) = analysed
    {
        if species
            .zip(nexus_data::exobio::species(name))
            .is_some_and(|(observed, predicted)| observed.codex == predicted.codex)
        {
            let difference = if actual >= *base {
                format!("+{}", credits(actual - base))
            } else {
                format!("−{}", credits(base - actual))
            };
            lines.push(format!("Vista base versus estimated base · {difference}"));
        } else {
            lines.push(
                "Vista base comparison unavailable · the predicted species match is unverified."
                    .into(),
            );
        }
    }

    let ended = plan
        .steps
        .last()
        .and_then(|step| step.completed_at)
        .or_else(|| track.and_then(|track| track.closed_at));
    let work_elapsed = ended
        .zip(track)
        .and_then(|(end, track)| elapsed(track.accepted_at, end));
    lines.push(format!(
        "Wall time to finish or close · {}",
        duration_text(work_elapsed)
    ));

    let gross = match analysed {
        Some(ResultKind::Redeemed { base, bonus }) => base.checked_add(bonus),
        Some(ResultKind::Lost) => Some(0),
        _ => None,
    };
    let covered_costs = organic.is_some_and(|record| {
        record.no_spend && matches!(record.result, ResultKind::Redeemed { .. })
    });
    let expenses = track.and_then(|t|t.fuel.checked_add(t.services)).filter(|_|covered_costs);
    let verified_net = organic.zip(track).and_then(|(record, track)| {
        Some((i128::from(gross?)-i128::from(expenses?),elapsed(track.accepted_at, record.at)?))
    });
    if mapping.is_some(){
        lines.push("Vista only. UC receipts are excluded because mapping attribution is unverified.".into());
    }
    let settlement = super::Settlement {
        work_time: work_elapsed.map(|s| duration_text(Some(s))),
        recorded_expenses: expenses.map(|n|format!("{} recorded through Vista sale",credits(n))),
        net_rate: verified_net.filter(|(_, seconds)| *seconds > 0)
            .map(|(amount, seconds)| format!("{:.0}", amount as f64 * 3600.0 / seconds as f64)),
    };
    lines.push(format!(
        "Confirmed Vista receipts {} · Expenses {} · Net {} · Net Cr/h {}",
        gross.map_or_else(|| "unknown".into(), credits),
        settlement.recorded_expenses.as_deref().unwrap_or("unknown"),
        verified_net.map_or_else(|| "unknown".into(), |(amount, _)| format!("{}{}",if amount<0{"-"}else{""},credits(amount.unsigned_abs() as u64))),
        settlement.net_rate.as_deref().unwrap_or("unknown")
    ));
    if let Some((_, seconds)) = verified_net {
        lines.push(format!(
            "Vista cash result over {} from acceptance, including return time.",
            duration_text(Some(seconds))
        ));
    }
    let guidance = if matches!(plan.state, Lifecycle::Abandoned | Lifecycle::Retired) {
        "Review this attempt alongside the next mission. Each attempt keeps its own estimate and journal evidence."
    } else if analysed == Some(ResultKind::Lost) {
        "Review the lost data before choosing another trip. Only a confirmed sale contributes receipts."
    } else if current && bio.is_some() && organic.is_none() {
        "Check the sample at Vista Genomics. A unique itemized sale can verify the payout."
    } else if mapped == Some(ResultKind::UnattributedSale)
        || analysed == Some(ResultKind::UnattributedSale)
    {
        "The sale could not be linked to this mission. Check the specialist sale history for commander totals."
    } else if mapped == Some(ResultKind::UnverifiedMappingLoss) {
        "Check Exploration → Unsold data after the recorded death. Attributable mapping loss is unknown."
    } else if current && map.is_some() && mapping.is_none() {
        "Check Exploration → Unsold data. Cartographic sale totals may cover several bodies."
    } else if track.is_none_or(|track| track.gap) {
        "Journal coverage is incomplete for this attempt. Use verified steps and treat remaining rewards as unknown."
    } else {
        "Compare missions using confirmed receipts and covered costs. Check return distance before committing to a destination."
    };
    lines.push(guidance.into());
    (lines, settlement)
}

struct CollectionSummary<'a> {
    held: usize,
    held_base: Option<u64>,
    unknown: usize,
    lost: usize,
    redeemed: usize,
    gross: Option<u64>,
    latest: Option<&'a SampleSettlement>,
}

fn collection_summary<'a>(plan: &Accepted, track: &'a Track) -> CollectionSummary<'a> {
    let mut held = 0;
    let mut held_base = Some(0_u64);
    let mut unknown = 0;
    let mut lost = 0;
    let mut redeemed = 0;
    let mut gross = Some(0_u64);
    let mut latest = None::<&SampleSettlement>;
    for (index, analysis) in plan.analyses().enumerate() {
        let species = analysis.observation.species.as_deref().unwrap_or_default();
        match track.sample_settlement(index) {
            Some(record @ SampleSettlement { result: ResultKind::Redeemed { base, bonus }, .. }) => {
                redeemed += 1;
                gross = gross.and_then(|total| total.checked_add(*base)?.checked_add(*bonus));
                if latest.is_none_or(|prior| prior.event < record.event) {
                    latest = Some(record);
                }
            }
            Some(SampleSettlement { result: ResultKind::Lost, .. }) => lost += 1,
            Some(_) => unknown += 1,
            None if !track.gap && plan.state != Lifecycle::Suspended => {
                held += 1;
                held_base = held_base.and_then(|amount| {
                    amount.checked_add(estimated_species_base(species)?)
                });
            }
            None => unknown += 1,
        }
    }
    CollectionSummary { held, held_base, unknown, lost, redeemed, gross, latest }
}

/// Comparable observations require a complete chain from acceptance through
/// itemized redemption. UC receipts are excluded from this Vista-only rate.
pub(in crate::objectives) fn settled_collection(plan: &Accepted) -> Option<(u64, u64, i128)> {
    let count = plan.choice.collection()?.species.len();
    let track = plan.outcome.as_ref()?;
    let summary = collection_summary(plan, track);
    let sale = summary.latest?;
    if plan.state != Lifecycle::Completed || track.gap || summary.redeemed != count
        || !sale.no_spend
    {
        return None;
    }
    let seconds = elapsed(track.accepted_at, sale.at)?;
    let net = i128::from(summary.gross?) - i128::from(track.fuel) - i128::from(track.services);
    (seconds > 0).then_some((track.fuel, seconds, net * 3600 / i128::from(seconds)))
}

fn collection_lines(plan: &Accepted) -> Vec<String> {
    let Some(track) = &plan.outcome else { return Vec::new() };
    let mut lines = Vec::new();
    let CollectionSummary { held, held_base, unknown, lost, redeemed, gross, latest } =
        collection_summary(plan, track);
    if !track.clean_biology && held > 0 {
        lines.push("Earlier or competing inventory cannot be ruled out. A matching species alone cannot verify payment.".into());
    }
    if held > 0 {
        lines.push(format!("Biology reward · held {held} · {} estimated base",
            held_base.map_or_else(|| "unknown".into(), credits)));
    }
    if redeemed > 0 {
        lines.push(format!("Biology reward · redeemed {} across {redeemed} species",
            gross.map_or_else(|| "unknown".into(), credits)));
    }
    if let Some(scope) = plan.choice.collection()
        && redeemed == scope.species.len() && plan.state == Lifecycle::Completed
        && let Some(Estimate::BodyBiology(expected) | Estimate::Species { base: expected, .. }) = &track.estimate
        && let Some(actual) = track.samples.iter().try_fold(0u64, |sum, record| match record.result {
            ResultKind::Redeemed { base, .. } => sum.checked_add(base),
            _ => None,
        })
    {
        lines.push(format!("Vista base versus accepted estimate {:+} Cr. Bonuses excluded from variance.",
            i128::from(actual) - i128::from(*expected)));
    }
    if unknown > 0 || lost > 0 {
        lines.push(format!("Biology reward · {unknown} unknown · {lost} lost"));
    }
    let start = acquired(&plan.steps, Kind::Arrival).map(|event| event.at);
    let activity_end = plan.steps.last().and_then(|step| step.completed_at).or(track.closed_at);
    if let Some(start) = start {
        if let Some(end) = activity_end {
            lines.push(format!("Elapsed activity from arrival · {}", duration_text(elapsed(start, end))));
        }
        if let Some(sale) = latest {
            lines.push(format!("Arrival through latest confirmed Vista redemption · {}",
                duration_text(elapsed(start, sale.at))));
        }
    }
    if let (Some(CartographyReceipt::System(uc)), Some(vista), Some(_)) = (track.cartography, gross, latest)
        && let Some(receipts) = uc.checked_add(vista)
    {
        lines.push(format!("Vista plus target-system UC receipts {}. Includes possible other bodies. Expedition profit unverified.", credits(receipts)));
    }
    if latest.is_some() || track.fuel > 0 || track.services > 0 {
        lines.push(format!("Other recorded services {}. Expedition profit unverified.", credits(track.services)));
        if track.gap {
            lines.push("Journal coverage gap. Expense coverage unknown.".into());
        } else if !track.no_spend {
            lines.push("Unresolved financial evidence. Additional expenses possible.".into());
        }
        lines.push(format!("Fuel purchases since approval · {}", credits(track.fuel)));
        let verified_net = latest.filter(|record| record.no_spend && !track.gap && held == 0 && unknown == 0)
            .zip(gross).map(|(_, gross)| i128::from(gross) - i128::from(track.fuel) - i128::from(track.services));
        lines.push(verified_net.map_or_else(
            || "Additional expenses and net proceeds · unknown".into(),
            |net| format!("Vista proceeds less recorded expenses · {net} Cr"),
        ));
    }
    lines
}

pub(super) fn reward_rows(plan: &Accepted) -> Vec<super::RewardRow> {
    use super::RewardRow;
    let Some(track) = &plan.outcome else { return Vec::new() };
    let mut rows = Vec::new();
    if matches!(plan.choice.activity, Activity::Mapping | Activity::Survey | Activity::SurveyAndSample) {
        if let Some(Estimate::SurveyMapping(value)) = plan.choice.estimate.as_ref() {
            rows.push(RewardRow {
                label: "Accepted cartographic estimate",
                value: credits(*value),
                basis: "Provider estimate before fees".into(),
            });
        }
        if let Some(Estimate::MappingAdded(value)) = plan.choice.estimate.as_ref() {
            rows.push(RewardRow {
                label: "Accepted cartographic estimate",
                value: credits(*value),
                basis: "Estimated value added by mapping".into(),
            });
        }
        let sale = track.mapping.as_ref().filter(|record| record.result == ResultKind::UnattributedSale);
        rows.push(observed_sale("Observed cartographic sale", "Universal Cartographics", sale.map(|record| record.at)));
        if let Some(receipt) = track.cartography {
            let (label, amount) = match receipt {
                CartographyReceipt::System(n) => ("System receipt only", n),
                CartographyReceipt::Batch(n) => ("Unallocated batch including target system", n),
            };
            rows.push(RewardRow {
                label,
                value: credits(amount),
                basis: "Universal Cartographics. Includes unallocated proceeds, excluded from mission totals".into(),
            });
        }
        rows.push(RewardRow {
            label: "Objective-attributed cartographic payout",
            value: "Unknown".into(),
            basis: if sale.is_some() { "Batch sale cannot be attributed to this objective" }
                else { "No verified attributed amount" }.into(),
        });
    }
    if plan.choice.activity == Activity::SurveyAndSample {
        let (held, attributed) = if plan.choice.collection().is_some() {
            let summary = collection_summary(plan, track);
            ((summary.held > 0).then_some(summary.held_base).flatten(),
                (summary.redeemed > 0).then_some(summary.gross).flatten())
        } else {
            let held = if track.organic.is_none() && !track.gap && plan.state != Lifecycle::Suspended {
                acquired(&plan.steps, Kind::Analyse)
                    .and_then(|event| event.observation.species.as_deref())
                    .and_then(estimated_species_base)
            } else {
                None
            };
            let attributed = track.organic.as_ref().and_then(|receipt| match receipt.result {
                ResultKind::Redeemed { base, bonus } => base.checked_add(bonus),
                _ => None,
            });
            (held, attributed)
        };
        let is_sale = |result| matches!(result, ResultKind::Redeemed { .. } | ResultKind::UnattributedSale);
        let last_sale = track.organic.iter().filter(|record| is_sale(record.result)).map(|record| record.at)
            .chain(track.samples.iter().filter(|record| is_sale(record.result)).map(|record| record.at))
            .max();
        rows.push(RewardRow {
            label: "Held biological data estimate",
            value: held.map_or_else(|| "Unknown".into(), credits),
            basis: if held.is_some() { "Estimated base for verified held specimens" }
                else { "Held value unavailable" }.into(),
        });
        rows.push(observed_sale("Observed Vista sale", "Vista Genomics", last_sale));
        rows.push(RewardRow {
            label: "Objective-attributed Vista payout",
            value: attributed.map_or_else(|| "Unknown".into(), credits),
            basis: if attributed.is_some() { "Matched Vista journal receipts" }
                else { "No verified attributed amount" }.into(),
        });
    }
    rows
}

fn observed_sale(label: &'static str, outlet: &str, at: Option<Timestamp>) -> super::RewardRow {
    super::RewardRow {
        label,
        value: if at.is_some() { "See journal evidence" } else { "—" }.into(),
        basis: at.map_or_else(|| format!("No {outlet} sale in available mission evidence"),
            |at| format!("{outlet} journal · {}", at.to_local_string("%d %b %Y, %H:%M:%S"))),
    }
}

fn estimated_species_base(species: &str) -> Option<u64> {
    u64::try_from(nexus_data::exobio::species(species)?.value).ok()
}

fn reward_line(
    label: &str,
    earned: Option<&Evidence>,
    settled: Option<&Settlement>,
    current: bool,
) -> String {
    if let Some(record) = settled {
        let at = record.at.to_local_string("%d %b %Y, %H:%M:%S");
        return match record.result {
            ResultKind::UnattributedSale => {
                format!("{label} reward · unknown attribution after sale · {at}")
            }
            ResultKind::UnverifiedMappingLoss => {
                format!("{label} reward · unknown loss after journal death · {at}")
            }
            ResultKind::Lost => format!("{label} reward · lost · journal death {at}"),
            ResultKind::Redeemed { base, bonus } => format!(
                "{label} reward · redeemed {} ({} base, {} bonus) · Vista journal {at}",
                credits(base + bonus),
                credits(base),
                credits(bonus)
            ),
        };
    }
    match (earned, current) {
        (Some(_), true) => {
            format!("{label} reward · held at last verified checkpoint · payout unknown")
        }
        (Some(_), false) => format!("{label} reward · held when recorded · current status unknown"),
        (None, _) => format!("{label} reward · unknown · no verified acquisition"),
    }
}

fn credits(amount: u64) -> String {
    format!("{} Cr", group_unsigned(amount))
}

fn elapsed(start: Timestamp, end: Timestamp) -> Option<u64> {
    u64::try_from(end.0.checked_sub(start.0)?).ok()
}

fn duration_text(seconds: Option<u64>) -> String {
    seconds.map_or_else(
        || "unknown".into(),
        |seconds| {
            format!(
                "{} h {} min {} s",
                seconds / 3600,
                seconds / 60 % 60,
                seconds % 60
            )
        },
    )
}
