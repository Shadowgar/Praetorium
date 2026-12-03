use super::{ExobioUi, Filters, ROWS, Tour};
use crate::objectives::MAX_TEXT;
use crate::objectives::assessment::AssessmentEvidence;
use crate::untouched::{Candidate, Evidence};
use nexus_journal::Timestamp;
use nexus_model::{GameState, Model};
use std::time::{Duration, Instant};

const MAX_LEADS: usize = 200;
const MAX_SPECIES: usize = 8;
const MAX_SYSTEMS: usize = *crate::tours::limits::SYSTEMS.end() as usize;
const MAX_AGE: Duration = Duration::from_secs(30 * 60);

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Scope {
    source: u64,
    commander: u64,
    fid: String,
    session: Timestamp,
    login: Timestamp,
}

impl Scope {
    pub(crate) fn capture(model: &Model, gameplay: AssessmentEvidence<'_>) -> Option<Self> {
        let game = gameplay.game()?;
        gameplay.current(game.last_event).then_some(())?;
        Some(Self {
            source: model.source_generation(),
            commander: model.active_generation(),
            fid: model.verified_fid()?.to_owned(),
            session: model.journal_session_start(),
            login: game.cmdr.last_login,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Request {
    scope: Scope,
    origin: String,
    address: u64,
    position: Option<[f64; 3]>,
    started: Instant,
    at: Timestamp,
}

impl Request {
    fn at_origin(&self, game: &GameState) -> bool {
        let loc = &game.location;
        self.address == loc.system_address
            && self.origin == loc.system
            && self.position == finite_position(game)
    }

    pub(super) fn fresh(&self, now: Instant) -> bool {
        now.checked_duration_since(self.started)
            .is_some_and(|age| age < MAX_AGE)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Recorded,
    Predicted,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Lead {
    pub(crate) system: String,
    pub(crate) body: String,
    pub(crate) species: String,
    pub(crate) base: u64,
    pub(crate) conditional: Option<u64>,
    pub(crate) distance: Option<u64>,
    pub(crate) observed_at: Option<Timestamp>,
    pub(crate) detail: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Search {
    request: Request,
    pub(crate) kind: Kind,
    pub(crate) asked: u32,
    pub(crate) radius: u32,
    pub(crate) leads: Vec<Lead>,
    pub(crate) limited: bool,
    parameters: String,
}

impl Search {
    pub(crate) fn requested_at(&self) -> Timestamp {
        self.request.at
    }

    pub(crate) fn origin(&self) -> &str {
        &self.request.origin
    }

    pub(crate) fn provenance(&self) -> String {
        let source = match self.kind {
            Kind::Recorded => "Sure Value (Spansh)",
            Kind::Predicted => "Bonus Hunt (Spansh and local footfall records)",
        };
        format!(
            "{source} · From {}, {} ly{} · {} · Requested {} local time",
            self.origin(),
            self.radius,
            if self.radius > self.asked {
                format!(" (widened from {} ly)", self.asked)
            } else {
                String::new()
            },
            self.parameters,
            self.request.at.to_local_string("%d %b %Y, %H:%M:%S"),
        )
    }
}

#[derive(Default)]
pub(crate) struct SearchEvidence {
    pub(super) known: Option<Search>,
    pub(super) bonus: Option<Search>,
    revision: u64,
}

impl SearchEvidence {
    pub(crate) fn revision(&self) -> u64 {
        self.revision
    }

    pub(super) fn set(&mut self, kind: Kind, search: Option<Search>) {
        let slot = match kind {
            Kind::Recorded => &mut self.known,
            Kind::Predicted => &mut self.bonus,
        };
        if *slot != search {
            *slot = search;
            self.revision = self.revision.wrapping_add(1);
        }
    }

    pub(crate) fn searches<'a>(
        &'a self,
        scope: Option<&'a Scope>,
        game: &'a GameState,
        now: Instant,
    ) -> impl Iterator<Item = &'a Search> {
        [&self.known, &self.bonus]
            .into_iter()
            .flatten()
            .filter(move |search| {
                scope == Some(&search.request.scope)
                    && search.request.fresh(now)
                    && search.request.at_origin(game)
            })
    }
}

impl ExobioUi {
    pub(crate) fn update_search_evidence(
        &mut self,
        model: &Model,
        gameplay: AssessmentEvidence<'_>,
    ) {
        let now = Instant::now();
        self.search_context = Scope::capture(model, gameplay)
            .zip(gameplay.game())
            .and_then(|(scope, game)| {
                let loc = &game.location;
                (game.journal_arrival_in_session
                    && !loc.hyperspace
                    && loc.system_address != 0
                    && loc.last_arrival <= game.last_event
                    && gameplay.current(loc.last_arrival)
                    && valid_name(&loc.system))
                .then(|| Request {
                    scope,
                    origin: loc.system.clone(),
                    address: loc.system_address,
                    position: finite_position(game),
                    started: now,
                    at: Timestamp::now(),
                })
            });
        if let Some(game) = gameplay.game()
            && self.known.request.is_some()
            && self
                .known
                .searched
                .as_ref()
                .is_some_and(|key| key.1 != crate::tours::jump_range(game))
        {
            self.known.request = None;
            self.known.searched = None;
            self.known.job = Default::default();
            self.search_evidence.set(Kind::Recorded, None);
        }
        self.refresh_search_evidence(now);
    }

    fn refresh_search_evidence(&mut self, now: Instant) {
        let current = |request: &Request| {
            request.fresh(now)
                && self.search_context.as_ref().is_some_and(|context| {
                    request.scope == context.scope
                        && request.address == context.address
                        && request.origin == context.origin
                        && request.position == context.position
                })
        };
        if self
            .known
            .request
            .as_ref()
            .is_some_and(|request| !current(request))
        {
            self.known.request = None;
            self.known.searched = None;
            self.known.job = Default::default();
            self.search_evidence.set(Kind::Recorded, None);
        }
        if self
            .bonus_request
            .as_ref()
            .is_some_and(|request| !current(request))
        {
            self.bonus_request = None;
            self.searched = None;
            self.job = Default::default();
            self.search_evidence.set(Kind::Predicted, None);
        }

        if self.known.job.tick_result()
            && let (Some(request), Some((_, jump, asked, stops, minimum)), Some(Ok(tour))) = (
                &self.known.request,
                &self.known.searched,
                &self.known.job.last,
            )
        {
            self.search_evidence.set(
                Kind::Recorded,
                Some(recorded(request, tour, *asked, *jump, *stops, *minimum)),
            );
        }
        let completed = self.job.tick_result();
        if completed {
            self.shown = ROWS;
        }
        if (completed || self.evidence_filters != self.filters)
            && let (Some(request), Some((species, radius, _)), Some(Ok((list, _)))) =
                (&self.bonus_request, self.searched, &self.job.last)
        {
            self.search_evidence.set(
                Kind::Predicted,
                Some(predicted(request, species, radius, self.filters, list)),
            );
        }
        self.evidence_filters = self.filters;
    }
}

fn finite_position(game: &GameState) -> Option<[f64; 3]> {
    game.location
        .star_pos
        .filter(|pos| pos.iter().all(|axis| axis.is_finite()))
}

fn valid_name(name: &str) -> bool {
    !name.trim().is_empty() && name.len() <= MAX_TEXT && !name.chars().any(char::is_control)
}

fn distance(origin: Option<[f64; 3]>, target: Option<[f64; 3]>, radius: u32) -> Option<u64> {
    let [x, y, z] = target?;
    let [a, b, c] = origin?;
    let ly = (x - a).hypot(y - b).hypot(z - c);
    (ly.is_finite() && ly <= f64::from(radius)).then(|| ly.to_bits())
}

fn recorded(
    request: &Request,
    tour: &Tour,
    asked: u32,
    jump: f64,
    stops: u32,
    minimum: u64,
) -> Search {
    let mut leads = Vec::new();
    let rows = tour
        .route
        .systems
        .iter()
        .take(MAX_SYSTEMS)
        .flat_map(|system| system.bodies.iter().map(move |body| (system, body)));
    let mut rows = rows.take(MAX_LEADS + 1);
    for (system, body) in rows.by_ref().take(MAX_LEADS) {
        if !valid_name(&system.name)
            || !valid_name(&body.name)
            || body.landmark_value == 0
            || body.landmark_value < minimum
        {
            continue;
        }
        let target = system
            .x
            .zip(system.y)
            .zip(system.z)
            .map(|((x, y), z)| [x, y, z]);
        let ly = distance(request.position, target, tour.radius);
        if request.position.is_some() && target.is_some() && ly.is_none() {
            continue;
        }
        let mut species: Vec<_> = body
            .landmarks
            .iter()
            .take(64)
            .map(|record| record.subtype.as_str())
            .filter(|name| valid_name(name))
            .collect();
        species.sort_unstable();
        species.dedup();
        if species.is_empty() {
            continue;
        }
        let more = species.len() > MAX_SPECIES || body.landmarks.len() > 64;
        species.truncate(MAX_SPECIES);
        leads.push(Lead {
            system: system.name.clone(),
            body: body.name.clone(),
            species: species.join(", "),
            base: body.landmark_value,
            conditional: None,
            distance: ly,
            observed_at: None,
            detail: if more {
                "Recorded species list shortened. First-logged eligibility unknown."
            } else {
                "First-logged eligibility unknown."
            },
        });
    }
    Search {
        request: request.clone(),
        kind: Kind::Recorded,
        asked,
        radius: tour.radius,
        leads,
        limited: rows.next().is_some() || tour.route.systems.len() > MAX_SYSTEMS,
        parameters: format!(
            "{stops} requested stops · {minimum} Cr minimum per planet · {jump:.1} ly jump range"
        ),
    }
}

fn predicted(
    request: &Request,
    species: &str,
    radius: u32,
    filters: Filters,
    candidates: &[Candidate],
) -> Search {
    let leads = candidates.iter().take(MAX_LEADS).filter_map(|candidate| {
        let ly = distance(request.position, candidate.system_pos, radius);
        if !filters.keep(candidate) || !valid_name(&candidate.system) || !valid_name(&candidate.body)
            || !valid_name(species) || candidate.value_base <= 0
            || !candidate.chance.is_finite() || !(0.0..=1.0).contains(&candidate.chance)
            || (candidate.system_pos.is_some() && ly.is_none())
            || (filters.max_ls > 0 && !candidate.distance_ls.is_some_and(|ls| ls.is_finite() && ls >= 0.0))
            || (filters.max_g > 0.0 && !candidate.gravity_g.is_some_and(|g| g.is_finite() && g >= 0.0))
        {
            return None;
        }
        Some(Lead {
            system: candidate.system.clone(),
            body: candidate.body.clone(),
            species: species.to_owned(),
            base: candidate.value_base as u64,
            conditional: u64::try_from(candidate.value_first_logged).ok().filter(|value| *value > candidate.value_base as u64),
            distance: ly,
            observed_at: candidate.last_data.filter(|at| *at > 0 && *at <= request.at.0).map(Timestamp),
            detail: match candidate.evidence {
                Evidence::NoTrace => "No mapping or sampling report was available. First-logged eligibility unknown.",
                Evidence::GenusConfirmed => "Genus reported by a mapping record. First-logged eligibility unknown.",
            },
        })
    }).collect();
    Search {
        request: request.clone(),
        kind: Kind::Predicted,
        asked: radius,
        radius,
        leads,
        limited: candidates.len() > MAX_LEADS,
        parameters: format!(
            "{} · {} · Species score at least {:.0}% · Arrival distance {} · Gravity {}",
            species,
            match (filters.no_record, filters.mapped) {
                (true, true) => "Missing reports and mapped genus",
                (true, false) => "Missing reports",
                (false, true) => "Mapped genus",
                (false, false) => "All report types hidden",
            },
            filters.min_chance * 100.0,
            if filters.max_ls == 0 {
                "any".into()
            } else {
                format!("up to {} ls", filters.max_ls)
            },
            if filters.max_g <= 0.0 {
                "any".into()
            } else {
                format!("up to {} g", filters.max_g)
            },
        ),
    }
}

pub(super) const BONUS_LIMIT: usize = MAX_LEADS;

#[cfg(test)]
#[path = "evidence_tests.rs"]
mod tests;
#[cfg(test)]
pub(crate) use tests::colonia_fixture;
