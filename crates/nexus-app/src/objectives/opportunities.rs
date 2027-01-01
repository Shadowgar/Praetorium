//! Bounded, read-only alternatives. A provider may order these observations but cannot edit them.
use crate::jobs::Job;
use crate::pages::exobio::evidence::Scope;
use nexus_galaxy::{GalaxyDb, Services, StationInfo};
use nexus_journal::Timestamp;
use nexus_model::GameState;
use serde::Serialize;
use std::cmp::Reverse;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Activity {
    Map,
    Survey,
    Sample,
    Redeem,
    Travel,
    Trade,
    Mining,
    Prepare,
    Replace,
    Service,
}

/// Native review destination. Never derive identifiers from localized presentation text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ReviewTarget {
    Body(u64, u32),
    System(String),
    Good(u64, String),
    Outlet { market: u64, vista: bool, cartography: bool },
    Ring { address: u64, system: String, ring: String, commodity: String },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct Opportunity {
    #[serde(skip)]
    pub target: Option<ReviewTarget>,
    pub activity: Activity,
    pub id: String,
    pub destination: String,
    pub action: String,
    pub evidence: String,
    pub outcome: String,
    pub requires: String,
}

impl Opportunity {
    pub fn short_action(&self) -> &'static str {
        match self.activity {
            Activity::Map => "Map",
            Activity::Survey => "Survey",
            Activity::Sample => "Sample",
            Activity::Redeem => "Redeem",
            Activity::Travel => "Travel",
            Activity::Trade => "Trade cargo",
            Activity::Mining => "Mine cargo",
            Activity::Replace => "Review replacement",
            Activity::Service => "Ship services",
            Activity::Prepare => "Prepare expedition",
        }
    }

    pub fn line(&self) -> String {
        [
            format!("{} · {}", self.destination, self.action),
            self.outcome.clone(),
            self.requires.clone(),
        ]
        .into_iter()
        .filter(|s| !s.is_empty())
        .map(|s| s.trim_end_matches('.').to_owned())
        .collect::<Vec<_>>()
        .join(". ")
    }
}

pub(crate) fn survey_id(system: &str, body: &str, biological: bool) -> String {
    let activity = if biological { "sample-travel" } else { "travel" };
    format!("{activity}/{system}/{body}")
}

#[derive(Clone, PartialEq, Eq)]
struct CatalogRequest {
    scope: Scope,
    system: u64,
    arrival: Timestamp,
    origin: Option<[u64; 3]>,
}

impl CatalogRequest {
    fn read(&self, db: &GalaxyDb) -> Vec<StationInfo> {
        let mut rows = db.stations_in_system(self.system).unwrap_or_default();
        let Some(origin) = self.origin.map(|p| p.map(f64::from_bits)) else {
            return rows;
        };
        for services in [Services::VISTA_GENOMICS, Services::UNIVERSAL_CARTOGRAPHICS] {
            let query = nexus_galaxy::StationQuery {
                origin,
                services,
                max_distance_ly: Some(50.0),
                limit: 24,
                ..Default::default()
            };
            for hit in db
                .stations_near(&query)
                .unwrap_or_default()
                .into_iter()
                .filter(|h| h.station.system_id64 != Some(self.system))
                .take(8)
            {
                if !rows.iter().any(|s| s.market_id == hit.station.market_id) {
                    rows.push(hit.station);
                }
            }
        }
        rows
    }
}

#[derive(Default)]
pub(crate) struct Outlets {
    key: Option<CatalogRequest>,
    pending: Option<(CatalogRequest, Job<Vec<StationInfo>>)>,
    rows: Vec<StationInfo>,
}

impl Outlets {
    pub fn update(
        &mut self,
        ctx: &egui::Context,
        key: Option<(Scope, u64, Timestamp)>,
        origin: Option<[f64; 3]>,
        db: Option<&GalaxyDb>,
    ) -> bool {
        let key = key
            .filter(|_| db.is_some())
            .map(|(scope, system, arrival)| CatalogRequest {
                scope,
                system,
                arrival,
                origin: origin
                    .filter(|p| p.iter().all(|v| v.is_finite()))
                    .map(|p| p.map(f64::to_bits)),
            });
        let changed = self.key != key;
        if changed {
            self.rows.clear();
            self.key = key.clone();
        }
        let completed = self
            .pending
            .as_mut()
            .and_then(|(key, job)| job.poll_outcome().map(|result| (key.clone(), result)));
        let mut read_needed = changed;
        if let Some((original, result)) = completed {
            self.pending = None;
            if key.as_ref() == Some(&original) {
                self.rows = result.unwrap_or_default();
                return true;
            }
            read_needed = true;
        }
        if read_needed
            && self.pending.is_none()
            && let (Some(request), Some(db)) = (key, db.cloned())
        {
            let query = request.clone();
            let job = Job::spawn(ctx, move || query.read(&db));
            self.pending = Some((request, job));
        }
        changed
    }

    pub fn for_scope(&self, scope: Option<&Scope>, system: u64, at: Timestamp) -> &[StationInfo] {
        if self
            .key
            .as_ref()
            .is_some_and(|r| Some(&r.scope) == scope && r.system == system && r.arrival == at)
        {
            &self.rows
        } else {
            &[]
        }
    }
}

pub(super) fn biology(game: &GameState) -> Option<Opportunity> {
    let system = game
        .exploration
        .current_system()
        .filter(|s| s.address == game.location.system_address)?;
    let body = system
        .bodies
        .values()
        .filter(|b| {
            b.landable
                && b.has_scan
                && b.bio_signals > 0
                && !b.bio_done()
                && !b.name.trim().is_empty()
                && !b.name.chars().any(char::is_control)
                && b.name.len() <= super::MAX_TEXT
                && !b.scanned.is_zero()
                && b.scanned <= game.last_event
        })
        .map(|body| {
            let prediction = body
                .predictions
                .iter()
                .filter(|p| {
                    p.value > 0
                        && p.likelihood.is_finite()
                        && p.likelihood > 0.0
                        && !body
                            .organics
                            .iter()
                            .any(|o| o.analysed && o.genus_key().eq_ignore_ascii_case(&p.genus))
                })
                .max_by_key(|p| p.value);
            (body, prediction)
        })
        .min_by_key(|(b, p)| (Reverse(p.map(|p| p.value)), Reverse(b.bio_signals), b.id))?;
    let (body, prediction) = body;
    Some(Opportunity {
        target: Some(ReviewTarget::Body(system.address, body.id)),
        activity: Activity::Survey,
        id: format!("survey/{}/{}", system.address, body.id),
        destination: body.name.clone(),
        action: format!(
            "Survey {} recorded biological signal(s) and identify an unsampled species",
            body.bio_signals
        ),
        evidence: format!("Journal body {} scan at {}", body.id, body.scanned.0),
        outcome: prediction.map_or_else(|| "Species, base payout and first-logged bonus remain unverified".into(), |p| {
            format!("Predicted {} · {} Cr base if found, analysed and sold. First-logged bonus unverified", p.species, nexus_data::names::group_digits(p.value))
        }),
        requires: if game.exobio.latest_analysis.is_empty() {
            "Check landing access and Genetic Sampler equipment"
        } else {
            "The Genetic Sampler was used successfully. Check the equipped suit and landing access"
        }.into(),
    })
}

pub(crate) fn biological_records(game: &GameState) -> Option<&[nexus_model::exobio::BioRecord]> {
    game.objective_sample_records().filter(|r| {
        r.iter().all(|s| {
            !s.ts.is_zero()
                && s.ts <= game.last_event
                && game.exobio.cleared.is_none_or(|t| s.ts > t)
                && game.exobio.unlisted_sales.last().is_none_or(|t| s.ts > *t)
        })
    })
}

/// Base and conditional total for the same verified inventory. An empty list has a known zero value.
pub(crate) fn biological_value(
    records: Option<&[nexus_model::exobio::BioRecord]>,
) -> Option<(i64, i64)> {
    records?
        .iter()
        .try_fold((0_i64, 0_i64), |(base, conditional), sample| {
            let amount = (sample.value > 0).then_some(sample.value)?;
            let multiplier = if sample.bonus_expected {
                1 + nexus_data::exobio::FIRST_LOGGED_BONUS_FACTOR
            } else {
                1
            };
            Some((
                base.checked_add(amount)?,
                conditional.checked_add(amount.checked_mul(multiplier)?)?,
            ))
        })
}

/// Straight-line eligibility from the current system. A missing position or estimate leaves the quote unknown.
pub(crate) fn cartographic_value(game: &GameState) -> Option<i64> {
    cartographic_value_at(game, game.location.system_address, game.location.star_pos)
}

fn cartographic_value_at(
    game: &GameState,
    system_id: u64,
    position: Option<[f64; 3]>,
) -> Option<i64> {
    let mut estimate = 0_i64;
    for system in game
        .exploration
        .unsold()
        .filter(|s| s.address != system_id && !s.lost)
    {
        let (a, b) = position.zip(system.star_pos)?;
        let distance = nexus_model::location::distance(a, b);
        if !distance.is_finite() {
            return None;
        }
        if distance >= 20.0 {
            let amount = system.unsold_value();
            estimate = estimate.checked_add((amount > 0).then_some(amount)?)?;
        }
    }
    Some(estimate)
}

/// Universal Cartographics retains one quarter on fleet carriers. Compute an integral estimate without overflow.
pub(crate) fn station_carto(gross: i64, carrier: bool) -> i64 {
    if carrier {
        gross / 4 * 3 + (gross % 4) * 3 / 4
    } else {
        gross
    }
}

pub(crate) fn needed_services(evidence: super::assessment::AssessmentEvidence<'_>) -> Services {
    let Some(game) = evidence.game() else {
        return Services::NONE;
    };
    let loc = &game.location;
    if !evidence.verified_arrival()
        || loc.in_taxi
        || loc.multicrew
        || loc.on_foot
        || loc.in_srv
        || loc.in_fighter
    {
        return Services::NONE;
    }
    let mut needed = Services::NONE;
    if game.status.as_ref().is_some_and(|s| {
        evidence.current(s.timestamp) && s.flags & nexus_journal::companion::flags::LOW_FUEL != 0
    }) {
        needed |= Services::REFUEL;
    }
    if evidence.mapping_ship().is_some()
        && game
            .fleet
            .measurements
            .hull_health
            .is_some_and(|v| (0.0..1.0).contains(&v))
    {
        needed |= Services::REPAIR;
    }
    needed
}

pub(crate) fn vista_options(evidence: super::assessment::AssessmentEvidence<'_>, radius: f64, nearest: bool) -> Vec<String> {
    let (Some(game), Some(scope), Some(searches)) = (evidence.game(), evidence.search_scope(), evidence.searches) else {
        return Vec::new();
    };
    let loc = &game.location;
    let stations = searches.outlets.for_scope(Some(&scope), loc.system_address, loc.last_arrival);
    ranked_outlets(game, stations, true, false, |_, _| true, Services::NONE, (radius, nearest))
        .into_iter().map(|outlet| format!("{} ({}).", outlet.offer.line(), outlet.offer.evidence)).collect()
}

pub(super) struct Outlet {
    pub offer: Opportunity,
    pub estimated: Option<i64>,
    pub distance: f64,
    pub docked: bool,
    pub refuel: bool,
}

/// Rank service coverage for the same held inventory. The outlet confirms eligibility and net proceeds.
pub(super) fn redemption(
    game: &GameState,
    stations: &[StationInfo],
    biology: bool,
    cartography: bool,
    in_area: impl Fn(&str, Option<[f64; 3]>) -> bool,
    needed: Services,
) -> Vec<Outlet> {
    ranked_outlets(game, stations, biology, cartography, in_area, needed, (50., false))
}

fn ranked_outlets(
    game: &GameState,
    stations: &[StationInfo],
    biology: bool,
    cartography: bool,
    in_area: impl Fn(&str, Option<[f64; 3]>) -> bool,
    needed: Services,
    (radius, nearest): (f64, bool),
) -> Vec<Outlet> {
    let loc = &game.location;
    let held = biological_records(game);
    let bio = biology && held.is_some_and(|r| !r.is_empty());
    let (base, conditional) = biological_value(held).unzip();
    if !bio && !cartography && needed == Services::NONE {
        return Vec::new();
    }
    let mut quotes = std::collections::BTreeMap::new();
    let ship_pad = crate::finder::ship_pad(game);
    let unknown_hull = game.fleet.current().is_some_and(|ship| {
        nexus_data::ships::known_pad_size(&ship.ship_type).is_none()
    });
    let pad = |p| match p {
        'L' => Some(3),
        'M' => Some(2),
        'S' => Some(1),
        _ => None,
    };
    let mut options = Vec::new();
    for st in stations {
        let docked = loc.docked && st.system_id64 == Some(loc.system_address)
            && loc.station.as_ref().is_some_and(|s| {
                s.market_id == st.market_id && crate::station::station_time(game, s).is_some()
                    && s.name.eq_ignore_ascii_case(&st.name)
            });
        let Some(system_id) = st.system_id64.filter(|id| *id != 0) else {
            continue;
        };
        let here = system_id == loc.system_address;
        let position = if here { loc.star_pos } else { st.pos };
        let ly = if here {
            Some(0.0)
        } else {
            loc.star_pos
                .zip(position)
                .map(|(a, b)| nexus_model::location::distance(a, b))
        };
        let Some(ly) = ly.filter(|d| d.is_finite() && *d <= radius && *d <= 50.0) else {
            continue;
        };
        if !in_area(&st.system, position)
            || st.market_id == 0
            || here != st.system.eq_ignore_ascii_case(&loc.system)
            || st.system.trim().is_empty()
            || st.system.len() > super::MAX_TEXT
            || st.name.trim().is_empty()
            || st.name.chars().any(char::is_control)
            || st.name.len() > super::MAX_TEXT
            || st.updated_unix <= 0
            || !docked
                && !nexus_galaxy::CarrierAccess::allows_public_docking(
                    st.is_carrier,
                    st.carrier_docking_access.as_deref(),
                )
        {
            continue;
        }
        let pads = ship_pad.and_then(pad).zip(st.max_pad.and_then(pad));
        if !docked
            && (pads.is_some_and(|(need, have)| have < need)
                || unknown_hull && st.max_pad != Some('L'))
        {
            continue;
        }
        // Docked journal services supersede catalog flags for this station.
        let has = |flag, journal| {
            if docked {
                loc.station.as_ref().is_some_and(|s| s.has_service(journal))
            } else {
                st.services.contains(flag)
            }
        };
        let vista = bio && has(Services::VISTA_GENOMICS, "vistagenomics");
        let carto_estimate = if cartography && has(Services::UNIVERSAL_CARTOGRAPHICS, "exploration")
        {
            *quotes
                .entry(system_id)
                .or_insert_with(|| cartographic_value_at(game, system_id, position))
        } else {
            Some(0)
        };
        let uc = carto_estimate != Some(0);
        let refuel = here && needed.contains(Services::REFUEL) && has(Services::REFUEL, "refuel");
        let repair = here && needed.contains(Services::REPAIR) && has(Services::REPAIR, "repair");
        let count = u8::from(vista) + u8::from(uc);
        if count == 0 && !refuel && !repair {
            continue;
        }
        let distance = st.dist_ls.filter(|d| d.is_finite() && *d >= 0.0);
        let uc_net = carto_estimate.map(|amount| station_carto(amount, st.is_carrier));
        let estimated = (if vista { base } else { Some(0) })
            .zip(if uc { uc_net } else { Some(0) })
            .and_then(|(bio, carto)| bio.checked_add(carto));
        let rank = (
            Reverse(refuel),
            Reverse(docked),
            // Respect an explicit distance priority before retaining the top three.
            nearest.then_some((ly.to_bits(), distance.map(f64::to_bits).unwrap_or(u64::MAX))),
            Reverse(count),
            pads.is_none(),
            Reverse(estimated),
            st.is_carrier,
            ly.to_bits(),
            distance.map(f64::to_bits).unwrap_or(u64::MAX),
            Reverse(st.updated_unix),
            st.market_id,
        );
        let at = options.partition_point(|(key, _)| *key < rank);
        if at >= 3 {
            continue;
        }
        let mut services = Vec::new();
        let mut values = Vec::new();
        if vista {
            services.push("Vista Genomics");
            values.push(base.map_or_else(
                || "Bio base unknown".into(),
                |n| {
                    format!(
                        "Bio base {} Cr, first-logged bonus conditional",
                        nexus_data::names::group_digits(n)
                    )
                },
            ));
        }
        if vista && let Some(expected) = conditional.filter(|v| Some(*v) != base) {
            values.push(format!(
                "{} Cr if expected first-logged bonuses apply",
                nexus_data::names::group_digits(expected)
            ));
        }
        if uc {
            services.push("Universal Cartographics");
            values.push(carto_estimate.map_or_else(
                || "Eligible cartographic proceeds unknown".into(),
                |v| {
                    format!(
                        "Estimated cartographic value {} Cr before fees",
                        nexus_data::names::group_digits(v)
                    )
                },
            ));
        }
        if uc && st.is_carrier {
            values.push(uc_net.map_or_else(
                || "Fleet carrier cartographics deducts 25%".into(),
                |net| {
                    format!(
                        "About {} Cr after the 25% carrier cartographics fee",
                        nexus_data::names::group_digits(net)
                    )
                },
            ));
        }
        let extras: Vec<_> = [(Services::REPAIR, "repair"), (Services::REFUEL, "refuel")]
            .into_iter()
            .filter_map(|(flag, label)| st.services.contains(flag).then_some(label))
            .collect();
        let access = if docked {
            "Docking confirmed"
        } else if unknown_hull {
            "Large pad reported as a conservative bound; ship pad and docking permission unverified"
        } else if pads.is_some() {
            "Catalog pad fits the recorded ship; verify docking permission"
        } else {
            "Pad compatibility and docking permission unverified"
        };
        if refuel {
            services.push("refuel");
        }
        if repair {
            services.push("repair");
        }
        if count == 0 {
            values.push("Service cost unknown".into());
        }
        let travel = if docked {
            "Docked".into()
        } else {
            distance.map_or_else(
                || "Arrival distance unknown".into(),
                |d| format!("{d:.0} ls from arrival"),
            )
        };
        let travel = if here {
            travel
        } else {
            format!("{ly:.1} ly straight-line. {travel}")
        };
        options.insert(
            at,
            (
                rank,
                Outlet {
                    estimated,
                    distance: ly,
                    docked,
                    refuel,
                    offer: Opportunity {
                    target: Some(ReviewTarget::Outlet { market: st.market_id, vista, cartography: uc }),
                    activity: if count == 0 {
                        Activity::Service
                    } else {
                        Activity::Redeem
                    },
                    id: format!(
                        "{}/{}/{}",
                        if count == 0 { "service" } else { "redeem" },
                        system_id,
                        st.market_id
                    ),
                    destination: if here {
                        st.name.clone()
                    } else {
                        format!("{} · {}", st.system, st.name)
                    },
                    action: format!(
                        "{} {}",
                        if docked && count > 0 {
                            "Redeem at"
                        } else if docked {
                            "Use station services:"
                        } else {
                            "Travel to"
                        },
                        services.join(" and ")
                    ),
                    evidence: format!(
                        "Local galaxy station {} updated {}{}",
                        st.market_id,
                        Timestamp(st.updated_unix).to_local_string("%d %b %Y %H:%M"),
                        if extras.is_empty() {
                            String::new()
                        } else {
                            format!(" · {}", extras.join(", "))
                        }
                    ),
                    outcome: values.join(". "),
                    requires: format!(
                        "{travel}. {access}. Confirm fees and final payout at the outlet"
                    ),
                    },
                },
            ),
        );
        options.truncate(3);
    }
    options.into_iter().map(|(_, offer)| offer).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::objectives::assessment::AssessmentEvidence;
    use crate::objectives::{
        Criterion,
        plan::{fixture_input, mapping_fixture},
        tests::{Fixture, event},
    };
    use crate::pages::exobio::evidence::SearchEvidence;

    #[test]
    fn ed_4500_review_unknown_hull_outlets_require_large_pad_unless_docked() {
        let fixture = Fixture::new("ed-4500-outlet-pads");
        let db = GalaxyDb::open(fixture.db()).unwrap();
        let (mut model, _) = mapping_fixture();
        event(&mut model, 7, "FSDJump",
            r#"{"StarSystem":"Colonia","SystemAddress":12345,"StarPos":[100,0,0]}"#);
        event(&mut model, 8, "Docked",
            r#"{"StarSystem":"Colonia","SystemAddress":12345,"MarketID":44,"StationName":"Docked","StationType":"Coriolis","StationServices":["refuel"]}"#);
        for (market, name, pad) in [
            (41, "Unknown", None), (42, "Medium", Some('M')),
            (43, "Large", Some('L')), (44, "Docked", None),
        ] {
            let mut station = serde_json::json!({
                "timestamp": "2026-01-02T00:00:00Z", "event": "Docked", "StarSystem": "Colonia",
                "SystemAddress": 12345, "MarketID": market, "StationName": name,
                "StationServices": ["refuel"],
            });
            // A Coriolis type implies large pads even without counts. Leave the type
            // absent for genuinely unknown pads; use consistent types for known pads.
            if let Some(pad) = pad {
                station["StationType"] = serde_json::json!(if pad == 'L' { "Coriolis" } else { "Outpost" });
                station["LandingPads"] = serde_json::json!({
                    "Small": 1, "Medium": 1, "Large": u8::from(pad == 'L')
                });
            }
            assert!(db.ingest_journal("Docked", &station) > 0);
        }
        db.flush().unwrap();
        let rows = db.stations_in_system(12345).unwrap();
        for (market, expected) in [(41, None), (42, Some('M')), (43, Some('L')), (44, None)] {
            assert_eq!(rows.iter().find(|row| row.market_id == market).unwrap().max_pad, expected,
                "fixture pad for market {market}");
        }
        let game = model.active_mut().unwrap();
        let outlets = |game: &GameState| redemption(game, &rows, false, false, |_, _| true, Services::REFUEL);
        game.fleet.ships.insert(91, nexus_model::fleet::Ship {
            id: 91, ship_type: "future_hull".into(), ..Default::default()
        });
        game.fleet.current_ship_id = Some(91);
        let found = outlets(game);
        assert_eq!(found.iter().map(|o| o.offer.destination.as_str()).collect::<Vec<_>>(), ["Docked", "Large"]);
        assert!(found[0].offer.requires.contains("Docking confirmed"));
        assert!(found[1].offer.requires.contains("conservative bound"));

        let mut moved = rows.iter().find(|row| row.market_id == 44).unwrap().clone();
        moved.system = "Elsewhere".into();
        moved.system_id64 = Some(6789);
        moved.pos = Some([101., 0., 0.]);
        assert!(redemption(game, &[moved], false, false, |_, _| true, Services::REFUEL).is_empty());

        game.location.docked = false;
        let found = outlets(game);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].offer.destination, "Large");
        game.fleet.ships.get_mut(&91).unwrap().ship_type = "python".into();
        assert!(outlets(game).iter().any(|o| o.offer.destination == "Medium"));
        game.fleet.current_ship_id = None;
        let unknown = rows.iter().find(|row| row.market_id == 41).unwrap();
        let unobserved = redemption(game, std::slice::from_ref(unknown), false, false, |_, _| true, Services::REFUEL);
        assert_eq!(unobserved.len(), 1);
        assert!(unobserved[0].offer.requires.contains("Pad compatibility and docking permission unverified"));
    }

    #[test]
    fn core11_station_catalog_recommends_colonia_outlet_before_docking_and_rechecks_on_arrival() {
        let fixture = Fixture::new("core11-outlets");
        let db = GalaxyDb::open(fixture.db()).unwrap();
        let (mut model, mut memory) = mapping_fixture();
        memory.objectives[0].draft.description = "Exploration and exobiology around Colonia".into();
        memory.objectives[0].draft.criterion = Criterion::CreditBalance(300_000_000);
        event(
            &mut model,
            6,
            "ScanOrganic",
            r#"{"ScanType":"Analyse","SystemAddress":10477373803,"Body":1,"Species":"$Codex_Ent_Stratum_07_Name;","Genus":"$Codex_Ent_Stratum_Genus_Name;"}"#,
        );
        event(
            &mut model,
            7,
            "FSDJump",
            r#"{"StarSystem":"Colonia","SystemAddress":12345,"StarPos":[100,0,0]}"#,
        );
        for (market, name, services, distance) in [
            (41, "Only fuel", vec!["refuel"], 5),
            (42, "Fixture Vista", vec!["vistagenomics"], 15),
            (
                43,
                "Jaques Station",
                vec!["vistagenomics", "exploration", "repair", "refuel"],
                30,
            ),
        ] {
            let station = serde_json::json!({"timestamp":"2026-01-02T00:00:00Z","event":"Docked","StarSystem":"Colonia",
                "SystemAddress":12345,"MarketID":market,"StationName":name,"StationType":"Coriolis",
                "DistFromStarLS":distance,"StationServices":services,"LandingPads":{"Small":4,"Medium":4,"Large":4}});
            assert!(db.ingest_journal("Docked", &station) > 0);
        }
        db.flush().unwrap();
        let scope = Scope::capture(&model, AssessmentEvidence::capture(&model, true)).unwrap();
        let mut searches = SearchEvidence::default();
        searches.outlets.key = Some(CatalogRequest {
            scope,
            system: 12345,
            arrival: Timestamp(7),
            origin: Some([100.0, 0.0, 0.0].map(f64::to_bits)),
        });
        searches.outlets.rows = db.stations_in_system(12345).unwrap();
        let mission = fixture_input(&memory, 1, &model, true)
            .with_searches(&searches)
            .generate(1)
            .unwrap()
            .mission
            .unwrap();
        let advice = mission.decision_context.unwrap();
        assert_eq!(advice.offers[0].destination, "Jaques Station");
        assert!(
            advice.offers[0]
                .action
                .contains("Travel to Vista Genomics and Universal Cartographics")
        );
        assert!(
            advice.offers[0].outcome.contains("19,010,800")
                && advice.offers[0].evidence.contains("repair")
        );
        assert!(!advice.offers.iter().any(|o| o.destination == "Only fuel"));
        let mut remote = searches
            .outlets
            .rows
            .iter()
            .find(|st| st.market_id == 43)
            .unwrap()
            .clone();
        remote.market_id = 44;
        remote.system_id64 = Some(6789);
        remote.system = "Nearby".into();
        remote.pos = Some([108.0, 0.0, 0.0]);
        remote.name = "Remote outlet".into();
        let filtered = |rows: &[StationInfo], radius, nearest| ranked_outlets(
            model.active().unwrap(), rows, true, false, |_, _| true, Services::NONE, (radius, nearest)
        );
        assert!(filtered(std::slice::from_ref(&remote), 7.99, true).is_empty());
        assert_eq!(filtered(std::slice::from_ref(&remote), 8., true).len(), 1);
        let mut rows = vec![remote.clone(); 4];
        for (i, row) in rows.iter_mut().enumerate() {
            row.market_id += i as u64;
            row.pos = Some([108. - i as f64, 0., 0.]);
        }
        rows[3].max_pad = None;
        assert_eq!(filtered(&rows, 10., true)[0].distance, 5.);
        let candidates = redemption(
            model.active().unwrap(),
            std::slice::from_ref(&remote),
            true,
            true,
            |_, _| true,
            Services::NONE,
        );
        assert!(candidates[0].offer.line().contains("Nearby") && candidates[0].offer.line().contains("8.0 ly"));
        assert_eq!(candidates[0].offer.id, "redeem/6789/44");
        assert!(
            redemption(
                model.active().unwrap(),
                &[remote],
                true,
                true,
                |name, _| name == "Colonia",
                Services::NONE
            )
            .is_empty()
        );
        let servicing = redemption(
            model.active().unwrap(),
            &searches.outlets.rows,
            false,
            false,
            |_, _| true,
            Services::REFUEL,
        );
        assert!(
            servicing.iter().all(|s| s.offer.activity == Activity::Service)
                && servicing.iter().any(|s| s.offer.destination == "Only fuel")
        );
        event(
            &mut model,
            8,
            "Docked",
            r#"{"StarSystem":"Colonia","SystemAddress":12345,"MarketID":43,"StationName":"Jaques Station","StationType":"Coriolis","StationServices":["vistagenomics","exploration"]}"#,
        );
        let docked = fixture_input(&memory, 1, &model, true)
            .with_searches(&searches)
            .generate(1)
            .unwrap()
            .mission
            .unwrap();
        assert!(
            docked
                .summary()
                .contains("Vista Genomics at Jaques Station")
        );
        assert!(docked.ai_source_local() && !model.active().unwrap().exobio.unsold.is_empty());
        assert!(
            fixture_input(&memory, 1, &model, false)
                .with_searches(&searches)
                .generate(1)
                .unwrap()
                .mission
                .unwrap()
                .decision_context
                .is_none()
        );
    }
}
