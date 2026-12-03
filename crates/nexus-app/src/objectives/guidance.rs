use super::assessment::AssessmentEvidence;
use super::goal::{Domain, domain, named_area};
use super::{Criterion, Draft, MAX_TEXT};
use nexus_journal::Timestamp;
use nexus_model::exploration::DataStatus;

const MAX_BODY_ORGANICS: usize = 64;

/// Evidence used by an advance step. Only reads scoped observations and indexes
/// in the existing model. Candidate discovery remains in the specialist pages.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Guidance {
    action: Action,
    samples: Option<SampleListEvidence>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct SampleListEvidence {
    listed: Option<usize>,
    last_analysis: Option<(Timestamp, u64, u32)>,
    last_unlisted_sale: Option<Timestamp>,
    cleared: Option<Timestamp>,
    current_session: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Action {
    ReviewConditions,
    FinishSample {
        system: u64,
        body: u32,
        species: String,
        stage: u8,
        started: Timestamp,
    },
    ReviewBioData,
    ReviewCartographicData {
        system: u64,
        body: u32,
        scanned: Timestamp,
        mapped: bool,
    },
    ReviewBiology {
        system: u64,
        body: u32,
        scanned: Timestamp,
        signals: u32,
    },
    ReviewSurvey {
        system: u64,
        observed: Timestamp,
        bodies: u32,
        fraction_bits: u64,
    },
    FindBiology,
    FindExploration,
}

impl Guidance {
    pub(super) fn capture(goal: &Draft, evidence: AssessmentEvidence<'_>) -> Option<Self> {
        let domain = domain(&goal.description)?;
        let (exploration, biology) = match (&goal.criterion, domain) {
            (Criterion::CreditBalance(_), Domain::Both) => (true, true),
            (
                Criterion::CreditBalance(_) | Criterion::ScannedSystems(_),
                Domain::Exploration | Domain::Both,
            ) => (true, false),
            (
                Criterion::CreditBalance(_) | Criterion::ExobiologyEarnings(_),
                Domain::Exobiology | Domain::Both,
            ) => (false, true),
            _ => return None,
        };
        let game = evidence.game()?;
        let samples = biology.then(|| {
            let records = game.objective_sample_records();
            let last = records.and_then(|records| records.last());
            SampleListEvidence {
                listed: records.map(|records| records.len()),
                last_analysis: last.map(|r| (r.ts, r.system_address, r.body_id)),
                last_unlisted_sale: game.exobio.unlisted_sales.last().copied(),
                cleared: game.exobio.cleared,
                current_session: last.is_some_and(|record| evidence.current(record.ts)),
            }
        });
        let action = Action::select(goal, evidence, game, exploration, samples.as_ref());
        Some(Self { action, samples })
    }

    pub(crate) fn text(&self, goal: &Draft) -> String {
        self.action.text(goal)
    }

    pub(crate) fn evidence_notice(&self) -> Option<&'static str> {
        let samples = self.samples.as_ref()?;
        if samples.listed.is_none()
            || samples.last_unlisted_sale.is_some()
            || samples.cleared.is_some()
        {
            Some("The available sample list may be incomplete.")
        } else if samples.last_analysis.is_some() && !samples.current_session {
            Some("The sample list is based on last recorded journal activity.")
        } else {
            None
        }
    }
}

impl Action {
    fn select(
        goal: &Draft,
        evidence: AssessmentEvidence<'_>,
        game: &nexus_model::GameState,
        exploration: bool,
        samples: Option<&SampleListEvidence>,
    ) -> Self {
        if !understood_conditions(&goal.constraints) {
            return Self::ReviewConditions;
        }
        let location = &game.location;
        let here = game.journal_arrival_in_session
            && location.system_address != 0
            && evidence.current(location.last_arrival);
        let for_credits = matches!(goal.criterion, Criterion::CreditBalance(_));
        let system = game.exploration.current_system().filter(|system| {
            here && !location.hyperspace && system.address == location.system_address
        });
        let body = system
            .and_then(|system| system.bodies.get(&location.body_id?))
            .filter(|body| evidence.current(body.scanned));

        if let Some(samples) = samples {
            let bio = &game.exobio;
            if let Some(sample) = bio.current.as_ref().filter(|sample| {
                here && !location.hyperspace
                    && evidence.current(sample.observed_at)
                    && sample.system_address == location.system_address
                    && Some(sample.body_id) == location.body_id
                    && (1..=2).contains(&sample.stage)
                    && sample.species_symbol.len() <= MAX_TEXT
            }) {
                return Self::FinishSample {
                    system: sample.system_address,
                    body: sample.body_id,
                    species: sample.species_symbol.clone(),
                    stage: sample.stage,
                    started: sample.started,
                };
            }
            if samples.last_analysis.is_some() {
                return Self::ReviewBioData;
            }
            if let Some(body) = body.filter(|body| {
                body.landable
                    && body.bio_signals > 0
                    && body.organics.len() <= MAX_BODY_ORGANICS
                    && !body.bio_done()
            }) {
                return Self::ReviewBiology {
                    system: location.system_address,
                    body: body.id,
                    scanned: body.scanned,
                    signals: body.bio_signals,
                };
            }
        }
        if exploration && let Some(system) = system {
            // Use a single indexed observation when the journal has no nearby body.
            let scan = body.filter(|body| body.has_scan).or_else(|| {
                system
                    .bodies
                    .first_key_value()
                    .map(|(_, body)| body)
                    .filter(|body| body.has_scan && evidence.current(body.scanned))
            });
            if for_credits
                && let Some(body) = scan.filter(|body| body.unsold)
                && matches!(
                    system.status(),
                    DataStatus::Unsold | DataStatus::SoldThenUnsold(_)
                )
            {
                return Self::ReviewCartographicData {
                    system: system.address,
                    body: body.id,
                    scanned: body.scanned,
                    mapped: body.mapped,
                };
            }
            if let Some(bodies) = system.fss_body_count.filter(|&count| count > 0)
                && !system.all_bodies_found
                && system.fss_progress < 1.0
                && let Some(body) = scan
            {
                return Self::ReviewSurvey {
                    system: system.address,
                    observed: body.scanned,
                    bodies,
                    fraction_bits: system.fss_progress.to_bits(),
                };
            }
        }
        if samples.is_some() {
            Self::FindBiology
        } else {
            Self::FindExploration
        }
    }

    pub(crate) fn text(&self, goal: &Draft) -> String {
        let text = match self {
            Self::ReviewConditions => return "Review your saved conditions before choosing an exploration or exobiology activity. They could change which options fit.".into(),
            Self::FinishSample { stage, .. } => format!(
                "Exobiology → This system shows a sample in progress at {stage} of 3. If you can still sample there, check the required colony separation and finish the analysis."
            ),
            Self::ReviewBioData => "In Exobiology → This system, compare Unsold Vista Genomics data with your in-game inventory. If you have samples and can reach Vista Genomics, consider redeeming them. For new samples, use Find planets.".into(),
            Self::ReviewCartographicData { .. } => "A scan in this system is listed as unsold. Check Exploration → Unsold data, then consider redeeming the data if you can reach Universal Cartographics.".into(),
            Self::ReviewBiology { signals, .. } => format!(
                "The journal shows {signals} biological signals on the body you are near. Use Exobiology → This system to review the signals and check whether you can land and sample."
            ),
            Self::ReviewSurvey { .. } => "Exploration → Current system has a survey that is still in progress. Check what remains in the Full Spectrum System Scanner before moving on.".into(),
            Self::FindBiology if domain(&goal.description) == Some(Domain::Both)
                && matches!(goal.criterion, Criterion::CreditBalance(_)) =>
                "Use Exobiology → Find planets to review predicted species and estimated values, or check Exploration → Unsold data for scans you could redeem.".into(),
            Self::FindBiology => "Use Exobiology → Find planets to review biological candidates for your goal. Check the predicted species and estimated values before choosing where to sample.".into(),
            Self::FindExploration if matches!(goal.criterion, Criterion::ScannedSystems(_)) =>
                "Open Exploration → Current system to check survey coverage, then use the Full Spectrum System Scanner to resolve remaining bodies or start a new survey.".into(),
            Self::FindExploration => "Review Exploration → Unsold data for scans you could redeem, or use Find valuable bodies to review mapping candidates.".into(),
        };
        if goal.constraints.trim().is_empty() {
            text
        } else {
            format!("{text} Check your saved conditions before acting.")
        }
    }
}

/// Free text remains a player reminder. Only recognize reminders that do not
/// alter the kind of in-tool inspection being suggested.
fn understood_conditions(conditions: &str) -> bool {
    let lower = conditions.to_ascii_lowercase();
    lower
        .split([',', ';', '.', '\n'])
        .flat_map(|clause| clause.split(" and "))
        .all(|clause| {
            let clause = clause.trim();
            matches!(
                clause,
                "" | "avoid combat"
                    | "prioritize high-value biology"
                    | "prioritize high-value biological discoveries"
                    | "prioritize high-value exobiology"
                    | "sell regularly"
                    | "sell data regularly"
                    | "sell biological data regularly"
            ) || ["stay near ", "stay around "]
                .iter()
                .any(|prefix| clause.strip_prefix(prefix).is_some_and(named_area))
        })
}

#[cfg(test)]
#[test]
fn objective_conditions_accept_supported_reminders_only() {
    use super::goal::exploration_fortune_fixture;
    assert!(understood_conditions(
        &exploration_fortune_fixture().constraints
    ));
    assert!(understood_conditions(
        "Stay near Colonia. Avoid combat and sell data regularly."
    ));
    for conditions in [
        "Avoid combat. Do not sell biological data regularly.",
        "Avoid combat. Seek out combat.",
        "Avoid combat or sell biological data regularly.",
        "Avoid combat. Sell biological data only if prices are high.",
    ] {
        assert!(!understood_conditions(conditions), "{conditions}");
    }
}
