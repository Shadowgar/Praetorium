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
    Map, Survey, Sample, Redeem, Travel, Prepare, Replace,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct Opportunity {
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
            Activity::Map => "Map", Activity::Survey => "Survey", Activity::Sample => "Sample",
            Activity::Redeem => "Redeem", Activity::Travel => "Travel", Activity::Replace => "Review replacement",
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

#[derive(Default)]
pub(crate) struct Outlets {
    key: Option<(Scope, u64, Timestamp)>,
    pending: Option<Job<(Scope, u64, Timestamp, Vec<StationInfo>)>>,
    rows: Vec<StationInfo>,
}

impl Outlets {
    pub fn update(
        &mut self,
        ctx: &egui::Context,
        key: Option<(Scope, u64, Timestamp)>,
        db: Option<&GalaxyDb>,
    ) -> bool {
        let key = key.filter(|_| db.is_some());
        let changed = self.key != key;
        if changed {
            self.rows.clear();
            self.key = key.clone();
        }
        if let Some(result) = self.pending.as_mut().and_then(Job::poll_outcome) {
            self.pending = None;
            if let Ok((scope, system, at, rows)) = result
                && Some((scope, system, at)) == self.key
            {
                self.rows = rows;
                return true;
            }
            // A jump while the previous read ran coalesces into one read at the latest arrival.
            self.key = None;
        }
        if (changed || self.key.is_none())
            && self.pending.is_none()
            && let (Some((scope, system, at)), Some(db)) = (key.clone(), db.cloned())
        {
            self.key = key;
            self.pending = Some(Job::spawn(ctx, move || {
                let rows = db.stations_in_system(system).unwrap_or_default();
                (scope, system, at, rows)
            }));
        }
        changed
    }

    pub fn for_scope(&self, scope: Option<&Scope>, system: u64, at: Timestamp) -> &[StationInfo] {
        if self
            .key
            .as_ref()
            .is_some_and(|(s, id, t)| Some(s) == scope && *id == system && *t == at)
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
                && b.name.len() <= super::MAX_TEXT
                && !b.scanned.is_zero()
                && b.scanned <= game.last_event
        })
        .min_by_key(|b| (Reverse(b.bio_signals), b.id))?;
    Some(Opportunity {
        activity: Activity::Survey,
        id: format!("survey/{}/{}", system.address, body.id),
        destination: body.name.clone(),
        action: format!(
            "Survey {} recorded biological signal(s) and identify an unsampled species",
            body.bio_signals
        ),
        evidence: format!("Journal body {} scan at {}", body.id, body.scanned.0),
        outcome: "Species, base payout and first-logged bonus remain unverified".into(),
        requires: "Check landing access and Genetic Sampler equipment".into(),
    })
}

/// Rank service coverage for the same held inventory. The outlet confirms eligibility and net proceeds.
pub(super) fn redemption(
    game: &GameState,
    stations: &[StationInfo],
    biology: bool,
    cartography: bool,
) -> Vec<Opportunity> {
    let loc = &game.location;
    let held = game.objective_sample_records().filter(|r| {
        !r.is_empty()
            && r.iter().all(|s| {
                !s.ts.is_zero()
                    && s.ts <= game.last_event
                    && game.exobio.cleared.is_none_or(|t| s.ts > t)
                    && game.exobio.unlisted_sales.last().is_none_or(|t| s.ts > *t)
            })
    });
    let bio = biology && held.is_some();
    let mut carto = false;
    let mut carto_estimate = Some(0_i64);
    if cartography {
        for system in game
            .exploration
            .unsold()
            .filter(|s| s.address != loc.system_address && !s.lost)
        {
            let distance = loc
                .star_pos
                .zip(system.star_pos)
                .map(|(a, b)| nexus_model::location::distance(a, b))
                .filter(|d| d.is_finite());
            if distance.is_some_and(|d| d < 20.0) {
                continue;
            }
            carto = true;
            carto_estimate = carto_estimate.and_then(|sum| {
                distance?;
                let amount = system.unsold_value();
                sum.checked_add((amount > 0).then_some(amount)?)
            });
        }
    }
    if !bio && !carto {
        return Vec::new();
    }
    let ship_pad = game
        .fleet
        .current()
        .and_then(|s| nexus_data::ships::known_pad_size(&s.ship_type));
    let pad = |p| match p {
        'L' => Some(3),
        'M' => Some(2),
        'S' => Some(1),
        _ => None,
    };
    let mut options = Vec::new();
    for st in stations {
        if st.system_id64 != Some(loc.system_address)
            || st.market_id == 0
            || !st.system.eq_ignore_ascii_case(&loc.system)
            || st.name.trim().is_empty()
            || st.name.len() > super::MAX_TEXT
            || st.updated_unix <= 0
            || st.is_carrier
                && !st
                    .carrier_docking_access
                    .as_deref()
                    .is_some_and(|a| a.eq_ignore_ascii_case("all"))
        {
            continue;
        }
        let docked = loc.docked
            && loc.station.as_ref().is_some_and(|s| {
                s.market_id == st.market_id && s.system_address == loc.system_address
            });
        let pads = ship_pad.and_then(pad).zip(st.max_pad.and_then(pad));
        if !docked && pads.is_some_and(|(need, have)| have < need) {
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
        let uc = carto && has(Services::UNIVERSAL_CARTOGRAPHICS, "exploration");
        let count = u8::from(vista) + u8::from(uc);
        if count == 0 {
            continue;
        }
        let distance = st.dist_ls.filter(|d| d.is_finite() && *d >= 0.0);
        let rank = (
            Reverse(docked),
            Reverse(count),
            pads.is_none(),
            st.is_carrier,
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
            let base = held.and_then(|r| {
                r.iter().try_fold(0i64, |total, s| {
                    total.checked_add((s.value > 0).then_some(s.value)?)
                })
            });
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
        if vista
            && let Some(expected) = held
                .filter(|r| r.iter().any(|s| s.bonus_expected))
                .and_then(|r| {
                    r.iter().try_fold(0_i64, |total, s| {
                        let base = (s.value > 0).then_some(s.value)?;
                        let payout = if s.bonus_expected {
                            base.checked_mul(1 + nexus_data::exobio::FIRST_LOGGED_BONUS_FACTOR)?
                        } else {
                            base
                        };
                        total.checked_add(payout)
                    })
                })
        {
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
            values.push("Fleet carrier cartographics deducts 25%".into());
        }
        let extras: Vec<_> = [(Services::REPAIR, "repair"), (Services::REFUEL, "refuel")]
            .into_iter()
            .filter_map(|(flag, label)| st.services.contains(flag).then_some(label))
            .collect();
        let travel = if docked {
            "Docked".into()
        } else {
            distance.map_or_else(
                || "Arrival distance unknown".into(),
                |d| format!("{d:.0} ls from arrival"),
            )
        };
        options.insert(
            at,
            (
                rank,
                Opportunity {
                    activity: Activity::Redeem,
                    id: format!("redeem/{}/{}", loc.system_address, st.market_id),
                    destination: st.name.clone(),
                    action: format!(
                        "{} {}",
                        if docked { "Redeem at" } else { "Travel to" },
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
                        "{travel}. Confirm access, fees and final payout at the outlet"
                    ),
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
        searches.outlets.key = Some((scope, 12345, Timestamp(7)));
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
