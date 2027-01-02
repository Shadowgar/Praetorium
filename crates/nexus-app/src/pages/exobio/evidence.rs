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
pub(crate) struct Request {
    scope: Scope,
    origin: String,
    position: Option<[f64; 3]>,
    started: Instant,
    at: Timestamp,
}

impl Request {
    pub(crate) fn valid_for(&self, scope: &Scope, origin: &str) -> bool {
        &self.scope == scope && self.origin == origin && self.fresh(Instant::now())
    }

    pub(super) fn scope(&self) -> &Scope { &self.scope }

    pub(super) fn fresh(&self, now: Instant) -> bool {
        now.checked_duration_since(self.started)
            .is_some_and(|age| age < MAX_AGE)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Recorded,
    Predicted,
    Cartography,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Lead {
    pub(crate) system: String,
    pub(crate) body: String,
    pub(crate) species: String,
    pub(crate) base: u64,
    pub(crate) remaining: Option<u64>,
    pub(crate) partly_collected: bool,
    species_names: Vec<String>,
    complete_species_list: bool,
    pub(crate) conditional: Option<u64>,
    pub(crate) distance: Option<u64>,
    position: Option<[u64; 3]>,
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

impl Lead {
    pub(crate) fn species_names(&self) -> &[String] {
        &self.species_names
    }

    pub(crate) fn complete_species_list(&self) -> bool {
        self.complete_species_list
    }

    pub(crate) fn exclude_collected(&mut self, collected: impl Fn(&str) -> bool) -> bool {
        let original = self.species_names.len();
        self.species_names.retain(|name| !collected(name));
        self.partly_collected |= original != self.species_names.len();
        if self.partly_collected {
            self.remaining = None;
        }
        self.species = self.species_names.join(", ");
        if self.complete_species_list && self.conditional.is_none() {
            self.remaining = self.species_names.iter().try_fold(0_u64, |sum, name| {
                sum.checked_add(u64::try_from(nexus_data::exobio::species(name)?.value).ok()?)
            });
        }
        !self.species_names.is_empty()
    }

    pub(crate) fn position(&self) -> Option<[f64; 3]> {
        self.position.map(|axes| axes.map(f64::from_bits))
    }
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
            Kind::Recorded => "Recorded species (Spansh)",
            Kind::Predicted => "Bonus Hunt (Spansh and local footfall records)",
            Kind::Cartography => "Road to Riches (Spansh)",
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
    pub(crate) outlets: crate::objectives::opportunities::Outlets,
    decision: Option<(crate::objectives::executive::DecisionContext, crate::objectives::executive::Decision)>,
    income_pending: Option<crate::objectives::executive::DecisionContext>,
    income_report: Option<(crate::objectives::executive::DecisionContext, crate::assistant::research::Report, Instant)>,
    regional: Option<(crate::objectives::executive::DecisionContext, Vec<Search>)>,
    pub(super) known: Option<Search>,
    pub(super) bonus: Option<Search>,
    revision: u64,
}

pub(crate) const INCOME_TTL: Duration = Duration::from_secs(900);

impl SearchEvidence {
    pub(crate) fn update_outlets(&mut self, ctx: &egui::Context, key: Option<(Scope, u64, Timestamp)>, origin: Option<[f64;3]>, db: Option<&nexus_galaxy::GalaxyDb>) -> bool {
        let changed = self.outlets.update(ctx, key, origin, db);
        if changed { self.revision = self.revision.wrapping_add(1); }
        changed
    }

    pub(crate) fn income_fresh(&self) -> bool {
        self.income_report.as_ref().is_some_and(|(_, _, created)| created.elapsed() < INCOME_TTL)
    }

    pub(crate) fn revision(&self) -> u64 {
        self.revision
    }

    pub(crate) fn set_income_pending(&mut self, context: crate::objectives::executive::DecisionContext) {
        self.income_pending = Some(context);
        self.revision = self.revision.wrapping_add(1);
    }

    pub(crate) fn clear_income_pending(&mut self, context: &crate::objectives::executive::DecisionContext) {
        if self.income_pending.as_ref().is_some_and(|key| key.same_research(context)) {
            self.income_pending = None;
            self.revision = self.revision.wrapping_add(1);
        }
    }

    pub(crate) fn income_report(&self, context: &crate::objectives::executive::DecisionContext) -> Option<String> {
        let refreshing = self.income_pending.as_ref().is_some_and(|key| key.same_research(context));
        let report = self.income_report.as_ref().filter(|(key, _, _)| context.same_research(key));
        match (report, refreshing) {
            (Some((_, report, created)), _) if created.elapsed() >= INCOME_TTL => {
                let status = if refreshing { "Refreshing previous research." } else { "Previous research." };
                Some(format!("{status} Recheck time-sensitive evidence before travelling.\n{}", report.summary()))
            }
            (Some((_, report, _)), true) => Some(format!("Research in progress. Showing available results.\n{}", report.summary())),
            (Some((_, report, _)), false) => Some(report.summary()),
            (None, true) => Some("Researching permitted income opportunities.".into()),
            (None, false) => None,
        }
    }

    pub(crate) fn income_expires(
        &self,
        context: &crate::objectives::executive::DecisionContext,
    ) -> Option<Instant> {
        let (key, _, created) = self.income_report.as_ref()?;
        context.same_research(key).then_some(*created + INCOME_TTL)
    }

    pub(crate) fn fresh_income_report(
        &self,
        context: &crate::objectives::executive::DecisionContext,
    ) -> Option<&crate::assistant::research::Report> {
        let (key, report, created) = self.income_report.as_ref()?;
        (context.same_research(key) && created.elapsed() < INCOME_TTL).then_some(report)
    }

    pub(crate) fn decision_for(
        &self,
        context: &crate::objectives::executive::DecisionContext,
    ) -> Option<crate::objectives::executive::Decision> {
        let (key, decision) = self.decision.as_ref()?;
        if context.income.is_some() && self.fresh_income_report(context).is_none() {
            return None;
        }
        if let Some(ranking) = decision.ranking() {
            return ranking.still_applicable(context).then(|| decision.clone())?.for_native(context);
        }
        key.same_planning_inputs(context).then(|| decision.clone())
    }

    pub(crate) fn set_decision(
        &mut self,
        decision: Option<(crate::objectives::executive::DecisionContext, crate::objectives::executive::Decision)>,
    ) {
        if self.decision != decision {
            self.decision = decision;
            self.revision = self.revision.wrapping_add(1);
        }
    }

    pub(crate) fn trades(
        &self,
        context: &crate::objectives::executive::DecisionContext,
    ) -> &[crate::assistant::research::TradeOpportunity] {
        self.fresh_income_report(context).map_or(&[], |report| &report.trades)
    }

    pub(crate) fn set_income_report(
        &mut self,
        context: crate::objectives::executive::DecisionContext,
        report: crate::assistant::research::Report,
    ) {
        self.income_report = Some((context, report, Instant::now()));
        self.revision = self.revision.wrapping_add(1);
    }

    pub(crate) fn set_regional(
        &mut self,
        regional: Option<(crate::objectives::executive::DecisionContext, Vec<Search>)>,
    ) {
        if self.regional != regional {
            self.regional = regional;
            self.revision = self.revision.wrapping_add(1);
        }
    }

    pub(crate) fn regional<'a>(
        &'a self,
        context: Option<&'a crate::objectives::executive::DecisionContext>,
        now: Instant,
    ) -> impl Iterator<Item = &'a Search> {
        self.regional.as_ref().into_iter()
            .filter(move |(key, _)| context.is_some_and(|context| {
                context.same_research(key) && self.income_expires(context).is_none_or(|expires| now < expires)
            }))
            .flat_map(|(_, searches)| searches)
            .filter(move |search| search.request.fresh(now))
    }

    pub(super) fn set(&mut self, kind: Kind, search: Option<Search>) {
        let slot = match kind {
            Kind::Recorded => &mut self.known,
            Kind::Predicted => &mut self.bonus,
            Kind::Cartography => return,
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
                    && !game.location.hyperspace
            })
    }
}

fn opportunity_due(last: Option<(Instant, Timestamp)>, now: Instant, arrival: Timestamp) -> bool {
    last.is_none_or(|(started, previous)| {
        arrival != previous && now.checked_duration_since(started)
            .is_some_and(|elapsed| elapsed >= Duration::from_secs(300))
    })
}

impl ExobioUi {
    pub(crate) fn regional_request(&self) -> Option<Request> {
        self.search_context.as_ref().filter(|request| request.position.is_some()).cloned()
    }

    pub(crate) fn discover_opportunity(
        &mut self,
        ctx: &egui::Context,
        rt: &tokio::runtime::Handle,
        spansh: &nexus_spansh::Spansh,
        game: &GameState,
        model: &Model,
        snapshot: (&crate::objectives::Memory, i64),
    ) {
        if snapshot.0.active.and_then(|id| snapshot.0.objective(id))
            .is_some_and(|goal| crate::objectives::goal::researches_income(&goal.draft))
        {
            return; // The executive owns the ongoing income cycle.
        }
        let now = Instant::now();
        let Some(request) = self.search_context.as_ref() else { return };
        if request.position.is_none()
            || self.known.job.busy() || self.job.busy()
            || !opportunity_due(self.opportunity_attempt, now, game.location.last_arrival)
            || self.opportunity_checked.is_some_and(|checked| now.duration_since(checked) < Duration::from_secs(1))
        {
            return;
        }
        self.opportunity_checked = Some(now);
        if !crate::objectives::plan::opportunity_needed(model, snapshot, &self.search_evidence) {
            return;
        }
        let radius = self.known.radius.min(50);
        let stops = self.known.systems.min(25);
        let minimum = self.known.min_value;
        let jump = crate::tours::jump_range(game);
        let req = nexus_spansh::ExobiologyRouteRequest::new(request.origin.clone(), jump)
            .radius(radius).max_results(stops).min_value(minimum);
        let sp = spansh.clone();
        self.opportunity_attempt = Some((now, game.location.last_arrival));
        self.automatic_known = true;
        self.known.searched = Some((request.origin.clone(), jump, radius, stops, minimum));
        self.known.request = Some(request.clone());
        self.known.job.run_async(ctx, rt, async move {
            let plotted = sp.exobiology_route(&req).await.map_err(|e| e.to_string())?;
            Ok(Tour { route: plotted.route, web_url: plotted.web_url, radius, widened_from: None })
        });
    }

    pub(crate) fn update_search_evidence(
        &mut self,
        model: &Model,
        gameplay: AssessmentEvidence<'_>,
    ) {
        let now = Instant::now();
        let scope = Scope::capture(model, gameplay);
        self.search_context = scope.clone()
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
        if self.search_context.is_some()
            || [&self.known.request, &self.bonus_request].into_iter().flatten()
                .any(|request| Some(request.scope()) != scope.as_ref())
        {
            self.refresh_search_evidence(now);
        }
    }

    fn refresh_search_evidence(&mut self, now: Instant) {
        let current = |request: &Request| {
            request.fresh(now)
                && self.search_context.as_ref().is_some_and(|context| {
                    request.scope == context.scope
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
        let ly = distance(request.position, target, asked);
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
            remaining: None,
            partly_collected: false,
            species_names: species.into_iter().map(str::to_owned).collect(),
            complete_species_list: !more,
            conditional: None,
            distance: ly,
            position: target.map(|axes| axes.map(f64::to_bits)),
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

/// The same bounded evidence contract is used for automatically researched mapping and biology.
pub(crate) async fn regional_search(
    request: &Request,
    spansh: &nexus_spansh::Spansh,
    jump: f64,
    radii: [u32; 2],
    cartography: bool,
) -> Result<Search, String> {
    const STOPS: u32 = 12;
    let mut latest = None;
    for (attempt, radius) in radii.into_iter().enumerate() {
        if attempt == 1 && radius == radii[0] {
            break;
        }
        let plotted = if cartography {
            spansh.riches_route(&nexus_spansh::RichesRouteRequest::road_to_riches(&request.origin, jump)
                .radius(radius).max_results(STOPS).use_mapping_value(true)).await
        } else {
            spansh.exobiology_route(&nexus_spansh::ExobiologyRouteRequest::new(&request.origin, jump)
                .radius(radius).max_results(STOPS).min_value(0)).await
        }.map_err(|error| error.to_string())?;
        let tour = Tour { route: plotted.route, web_url: plotted.web_url, radius, widened_from: None };
        let mut search = if cartography {
            mapping(request, &tour)
        } else {
            recorded(request, &tour, radius, jump, STOPS, 0)
        };
        search.asked = radii[0];
        if !search.leads.is_empty() {
            return Ok(search);
        }
        latest = Some(search);
    }
    latest.ok_or_else(|| "No regional search was attempted.".into())
}

fn mapping(request: &Request, tour: &Tour) -> Search {
    let mut leads = Vec::new();
    let mut rows = tour.route.systems.iter().take(MAX_SYSTEMS)
        .flat_map(|system| system.bodies.iter().map(move |body| (system, body)))
        .take(MAX_LEADS + 1);
    for (system, body) in rows.by_ref().take(MAX_LEADS) {
        if !valid_name(&system.name) || !valid_name(&body.name) || body.estimated_mapping_value == 0 {
            continue;
        }
        let target = system.x.zip(system.y).zip(system.z).map(|((x, y), z)| [x, y, z]);
        let Some(ly) = distance(request.position, target, tour.radius) else { continue };
        leads.push(Lead {
            system: system.name.clone(), body: body.name.clone(), species: String::new(),
            base: body.estimated_mapping_value, remaining: Some(body.estimated_mapping_value),
            partly_collected: false, species_names: Vec::new(), complete_species_list: false,
            conditional: None, distance: Some(ly), position: target.map(|axes| axes.map(f64::to_bits)),
            observed_at: None, detail: "Provider mapping estimate. Verify equipment, scan and access on arrival.",
        });
    }
    Search {
        request: request.clone(), kind: Kind::Cartography, asked: tour.radius, radius: tour.radius,
        leads, limited: rows.next().is_some(), parameters: "Bounded mapping search".into(),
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
            remaining: Some(candidate.value_base as u64),
            partly_collected: false,
            species_names: vec![species.into()],
            complete_species_list: false,
            conditional: u64::try_from(candidate.value_first_logged).ok().filter(|value| *value > candidate.value_base as u64),
            distance: ly,
            position: candidate.system_pos.map(|axes| axes.map(f64::to_bits)),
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
pub(crate) use tests::{colonia_fixture, colonia_income_searches};

pub(super) fn budget_tour(
    game: &GameState, request: &Request, species: &str, radius: u32, filters: Filters,
    candidates: &[Candidate], minutes: u64, boxel_sweep: bool,
) -> Option<(super::PlannedRoute, String)> {
    use crate::objectives::{evidence::PersonalSurvey, valuation::{Circuit, Fuel, cost_line, field_minutes}};
    let ship = game.fleet.current()?;
    if game.location.hyperspace || ship.loadout_ts < game.cmdr.last_login { return None; }
    let mut trip = Circuit::new(crate::station::departure_pos(game)?);
    let personal = PersonalSurvey::new(game);
    let search = predicted(request, species, radius, filters, candidates);
    let mut pending = search.leads.into_iter().filter_map(|mut lead| {
        if !personal.remaining(Kind::Predicted, &mut lead) { return None; }
        let mut matches = candidates.iter().filter(|c| c.system == lead.system && c.body == lead.body);
        let candidate = matches.next()?;
        if matches.next().is_some() { return None; }
        Some((candidate, lead.position()?))
    }).collect::<Vec<_>>();
    let work = field_minutes(Kind::Predicted, 1, None);
    let mut coverage = String::new();
    if boxel_sweep {
        // Only returned systems with a position consistent with the address.
        // The high system-number bits do not establish the size of a population.
        let mut groups = std::collections::BTreeMap::new();
        for (candidate, pos) in &pending {
            let Some(address) = candidate.address else { continue };
            if !nexus_uplink::geo::star_pos_matches_address(address, *pos) { continue; }
            let SurveyProgress { visited, scanned, .. } = survey_progress(game, address);
            let entry = groups.entry(boxel(address)).or_insert_with(std::collections::BTreeMap::new);
            entry.insert(address, (visited, scanned, *pos));
        }
        let (key, systems) = groups.iter().filter_map(|(key, systems)| {
            let nearest = systems.values().filter(|(v,s,_)| !v && !s)
                .filter_map(|(_,_,pos)| trip.extend(*pos, ship.max_jump_range, work, 1, Some(minutes)))
                .map(|route| route.scenario.total[1]).min()?;
            Some((key, systems, nearest))
        }).min_by_key(|(_, systems, nearest)| (*nearest, std::cmp::Reverse(systems.values().filter(|(v,s,_)| !v && !s).count())))
          .map(|(k,s,_)| (k,s))?;
        let visited = systems.values().filter(|(v,_,_)| *v).count();
        let scanned = systems.values().filter(|(_,s,_)| *s).count();
        coverage = format!("Boxel {key:x}, mass code {}. {} candidate systems, {visited} visited, {scanned} scanned. Counts can overlap. Barren and undiscovered totals unknown. ",
            char::from(b'a' + (key & 7) as u8), systems.len());
        pending.retain(|(c, pos)| c.address.and_then(|id| systems.get(&id))
            .is_some_and(|(v,s,p)| !v && !s && p == pos));
    }
    let allowance = f64::from(filters.quiet_detour_ly);
    let mut scans = std::collections::HashMap::<u64, usize>::new();
    if allowance > 0.0 {
        for system in game.exploration.systems.values().filter(|s| s.address != 0 && s.bodies.values().any(|b| b.has_scan)) {
            *scans.entry(boxel(system.address)).or_default() += 1;
        }
    }
    let mut first_choice = String::new();
    let mut chosen = Vec::new();
    while chosen.len() < super::TOUR_PLANETS {
        let choices: Vec<_> = pending.iter().enumerate().filter_map(|(index, (c, pos))| {
            let next = trip.extend(*pos, ship.max_jump_range, work, c.value_base.try_into().ok()?, Some(minutes))?;
            Some((index, next, nexus_model::location::distance(trip.here, *pos)))
        }).collect();
        let Some(nearest) = choices.iter().map(|x| x.2).reduce(f64::min) else { break };
        let rank = |i: usize| {
            let (c, pos) = pending[i];
            let local = c.address.filter(|a| *a != 0 && nexus_uplink::geo::star_pos_matches_address(*a, pos))
                .map(|a| scans.get(&boxel(a)).copied().unwrap_or(0));
            (local, separation(pos))
        };
        let Some((index, next, distance)) = choices.into_iter()
            .filter(|x| x.2 <= nearest + allowance && (nearest > 0.0 || x.2 == 0.0))
            .min_by(|a,b| {
                if allowance == 0.0 { return a.2.total_cmp(&b.2); }
                let (sa, da) = rank(a.0);
                let (sb, db) = rank(b.0);
                sa.unwrap_or(usize::MAX).cmp(&sb.unwrap_or(usize::MAX))
                    .then_with(|| db.total_cmp(&da)).then_with(|| a.2.total_cmp(&b.2))
            }) else { break };
        if chosen.is_empty() && allowance > 0.0 {
            let (local, gap) = rank(index);
            let scans = local.map_or_else(|| "Boxel history unknown".into(), |n| format!("{n} personally scanned systems in boxel"));
            first_choice = format!("First stop · {scans}, geometry separation {gap:.0} ly, +{:.1} ly over nearest. ", distance-nearest);
        }
        chosen.push(pending.remove(index).0);
        trip = next;
    }
    if chosen.is_empty() { return None; }
    let [fast, slow] = trip.scenario.total;
    let costs = cost_line(trip.scenario.budget(Some(trip.base), Fuel::capture(game), None));
    let order = if allowance > 0.0 { "Quiet-region preference" } else { "Nearest first" };
    let description = format!("{coverage}{first_choice}{order}, {} predicted bodies. {fast}-{slow} min with return to origin and sale. {} Cr base if found, {} gross Cr/h at slow pace. {costs} Check fuel, landing and Vista access. Return leg estimated only.",
        chosen.len(), trip.base, trip.rate(None));
    Some((super::candidate_route(game, species, &chosen, true), description))
}

/// Finite Sol-to-landmark segments include each endpoint. The harmonic mean
/// rewards both vertical offset and corridor separation without estimating traffic.
fn separation(p: [f64; 3]) -> f64 {
    let mut gap = f64::INFINITY;
    for &(name, end) in crate::pages::galaxy_map::LANDMARKS {
        if !matches!(name, "Colonia" | "Sagittarius A*") { continue; }
        let dot = |a: [f64; 3], b: [f64; 3]| a[0]*b[0] + a[1]*b[1] + a[2]*b[2];
        let t = (dot(p, end) / dot(end, end)).clamp(0.0, 1.0);
        gap = gap.min(nexus_model::location::distance(p, end.map(|x| x * t)));
    }
    let height = p[1].abs();
    if gap == 0.0 || height == 0.0 { 0.0 } else { 2.0 / (gap.recip() + height.recip()) }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SurveyProgress {
    visited: bool,
    scanned: bool,
    biological: usize,
    analysed: usize,
    resolved: bool,
}

fn survey_progress(game: &GameState, address: u64) -> SurveyProgress {
    let system = game.exploration.systems.get(&address);
    let mut status = SurveyProgress {
        visited: game.history.visited.contains_key(&address) || address == game.location.system_address,
        scanned: false, biological: 0, analysed: 0, resolved: false,
    };
    if let Some(sys) = system {
        status.resolved = sys.all_bodies_found && sys.fss_body_count.is_some_and(|n| n > 0
            && sys.bodies.values().filter(|b| b.has_scan).count() >= n as usize);
        for body in sys.bodies.values() {
            status.scanned |= body.has_scan || body.mapped || !body.organics.is_empty()
                || !body.genuses.is_empty() || body.bio_signals > 0;
            if body.bio_signals > 0 || !body.organics.is_empty() || !body.genuses.is_empty() {
                status.biological += 1;
            }
            status.analysed += body.organics.iter().filter(|o| o.analysed).count();
        }
    }
    status
}

pub(super) fn boxel_history(ui: &mut egui::Ui, game: &GameState, list: &[&Candidate]) {
    ui.collapsing("Boxel progress · personal records", |ui| {
        ui.small("Only returned systems with matching address and coordinates. Visits and scans come from journal history. No recorded biology does not establish a barren system.");
        let mut groups = std::collections::BTreeMap::new();
        for c in list {
            let (Some(id), Some(pos)) = (c.address, c.system_pos) else { continue };
            if !nexus_uplink::geo::star_pos_matches_address(id, pos) { continue; }
            groups.entry(boxel(id)).or_insert_with(std::collections::BTreeMap::new)
                .entry(id).or_insert_with(|| (&c.system, survey_progress(game,id)));
        }
        if groups.is_empty() { ui.label("No validated boxel positions."); }
        for (key, systems) in groups {
            let pending = systems.values().filter(|(_, s)| !s.visited && !s.scanned).count();
            let mass = char::from(b'a' + (key & 7) as u8);
            ui.collapsing(format!("{key:x} · mass {mass} · {pending} of {} without visits or scans", systems.len()), |ui| {
                for (_, (name, s)) in systems {
                    let visit = if s.visited { "Visited" } else { "No visit recorded" };
                    let scan = if s.resolved { "Full scan recorded" } else if s.scanned { "Partial scan" } else { "Scan unknown" };
                    let bio = if s.biological > 0 {
                        format!("{} bodies with biology · {} analyses",s.biological,s.analysed)
                    } else if s.resolved { "No biology recorded".into() } else { "Biology unknown".into() };
                    ui.label(format!("{name} · {visit} · {scan} · {bio}"));
                }
            });
        }
    });
}

fn boxel(address: u64) -> u64 {
    let mass_code = address & 7;
    address & ((1_u64 << (44 - 3 * mass_code)) - 1)
}

#[test]
fn boxel_progress_distinguishes_unvisited_scan_and_resolved_without_biology() {
    let mut game = GameState::default();
    assert!(!survey_progress(&game, 42).visited);
    let sys = game.exploration.system_mut(42, "Example", Timestamp(10));
    sys.fss_body_count = Some(1);
    sys.all_bodies_found = true;
    sys.body_mut(1, "Example 1").has_scan = true;
    let status = survey_progress(&game, 42);
    assert!(!status.visited && status.scanned && status.resolved && status.biological == 0);
    let b = game.exploration.systems.get_mut(&42).unwrap().body_mut(1, "Example 1");
    b.has_scan = false;
    b.bio_signals = 2;
    let status = survey_progress(&game, 42);
    assert!(status.scanned && !status.resolved && status.biological == 1);
}

#[test]
fn boxel_uses_address_without_system_number() {
    assert_eq!(boxel(6_406_446_944_978), boxel(6_681_324_851_922));
    assert_ne!(boxel(6_406_446_944_978), boxel(10_477_373_803));
}
