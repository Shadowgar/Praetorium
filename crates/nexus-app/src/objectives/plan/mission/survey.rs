use super::{Action, Completion, Fact, MAX_SHOWN, PlanStep, nondominated};
use crate::pages::exobio::evidence::{Kind, Lead, Search};
use crate::objectives::mission::{Activity, Choice, Collection, Provenance, Target, outcome::Estimate};

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Survey {
    pub(super) leads: Vec<SurveyLead>,
    omitted: usize,
    limited: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct SurveyLead {
    lead: Lead,
    kind: Kind,
    provenance: String,
    origin: String,
    radius: u32,
    requested_radius: u32,
    requested_at: nexus_journal::Timestamp,
}

impl Survey {
    pub(super) fn compare<'a>(
        searches: impl Iterator<Item = &'a Search>,
        current: Option<[f64; 3]>,
        eligible: impl Fn(Kind, &mut Lead) -> bool,
    ) -> Self {
        let mut options = Self {
            leads: Vec::new(),
            omitted: 0,
            limited: false,
        };
        let mut frontiers = Vec::new();
        for search in searches {
            options.limited |= search.limited;
            let mut leads: Vec<_> = search.leads.iter().filter(|lead| lead.distance.is_some())
                .filter_map(|lead| {
                    let mut lead = lead.clone();
                    let [x, y, z] = lead.position()?;
                    let [a, b, c] = current?;
                    let ly = (x-a).hypot(y-b).hypot(z-c);
                    lead.distance = ly.is_finite().then(|| ly.to_bits());
                    lead.distance.map(|_| lead)
                }).collect();
            leads.sort_by(|a, b| (&a.system, &a.body).cmp(&(&b.system, &b.body)));
            // Conflicting rows for the same body cannot establish a trustworthy estimate.
            let groups = leads.chunk_by(|a, b| a.system == b.system && a.body == b.body);
            let leads: Vec<_> = groups
                .filter(|group| group.iter().all(|lead| *lead == group[0]))
                .filter_map(|group| {
                    let mut lead = group[0].clone();
                    eligible(search.kind, &mut lead).then_some(lead)
                })
                .collect();
            let mut frontier = nondominated(&leads, |other, lead| {
                Some([
                    other.remaining?.cmp(&lead.remaining?),
                    lead.distance?.cmp(&other.distance?),
                ])
            });
            // Put options with both measurements first for display; keep ties in body order.
            frontier.sort_by_key(|&index| {
                let lead = &leads[index];
                (
                    lead.remaining.is_none(),
                    std::cmp::Reverse(lead.remaining),
                    lead.distance,
                    index,
                )
            });
            options.omitted += leads.len() - frontier.len();
            frontiers.push(
                frontier
                    .into_iter()
                    .map(move |index| (search, leads[index].clone())),
            );
        }
        // Give each search a turn. Recorded and predicted values have different evidence bases.
        loop {
            let mut any = false;
            for frontier in &mut frontiers {
                let Some((search, lead)) = frontier.next() else {
                    continue;
                };
                any = true;
                if options.leads.len() == MAX_SHOWN
                    || options.leads.iter().any(|option| {
                        option.lead.system == lead.system && option.lead.body == lead.body
                    })
                {
                    options.omitted += 1;
                } else {
                    options.leads.push(SurveyLead {
                        lead: lead.clone(),
                        kind: search.kind,
                        provenance: search.provenance(),
                        origin: search.origin().to_owned(),
                        radius: search.radius,
                        requested_radius: search.asked,
                        requested_at: search.requested_at(),
                    });
                }
            }
            if !any {
                break;
            }
        }
        options
    }

    pub(super) fn lines(&self) -> impl Iterator<Item = String> + '_ {
        self.leads
            .iter()
            .map(SurveyLead::text)
            .chain((self.omitted > 0 || self.limited).then(|| {
                format!(
                    "{} other survey results omitted.{}",
                    self.omitted,
                    if self.limited {
                        " Only the first 200 returned rows per search are reviewed."
                    } else {
                        ""
                    },
                )
            }))
    }
}

impl SurveyLead {
    pub(super) fn choices(&self) -> impl Iterator<Item = Choice> + '_ {
        [Activity::Survey, Activity::SurveyAndSample].into_iter()
            .filter(|activity| self.kind != Kind::Cartography || *activity == Activity::Survey)
            .map(|activity| Choice {
            target: Target {
                system: self.lead.system.clone(),
                body: self.lead.body.clone(),
                system_id: None,
                body_id: None,
            },
            activity,
            estimate: match (self.kind, activity) {
                (Kind::Predicted, Activity::SurveyAndSample) => Some(Estimate::Species {
                    name: self.lead.species.clone(),
                    base: self.lead.base,
                    conditional: self.lead.conditional,
                }),
                (Kind::Recorded, Activity::SurveyAndSample) =>
                    self.estimate_before_costs().map(Estimate::BodyBiology),
                _ => None,
            },
            provenance: Provenance::Search {
                origin: self.origin.clone(),
                requested_radius: self.requested_radius,
                radius: self.radius,
                summary: if self.kind == Kind::Cartography {
                    format!("{} · {} Cr provider mapping estimate before fees. Verify on arrival.",
                        self.provenance, nexus_data::names::group_unsigned(self.lead.base))
                } else {
                    self.provenance.clone()
                },
                requested_at: self.requested_at,
                observed_at: self.lead.observed_at,
                collection: (activity == Activity::SurveyAndSample).then(|| Collection {
                    species: self.lead.species_names().to_vec(),
                    predicted: self.kind == Kind::Predicted,
                }),
            },
        })
    }

    pub(super) fn travel_distance_bits(&self) -> Option<u64> {
        self.lead.distance
    }

    pub(super) fn species_count(&self) -> usize {
        self.lead.species_names().len()
    }

    pub(super) fn duration(&self, jump_range: Option<f64>, observed_minutes: Option<u64>) -> Option<[u64; 2]> {
        let [mut fast, mut slow] = crate::objectives::opportunities::survey_time_range(
            f64::from_bits(self.travel_distance_bits()?), jump_range?, self.kind == Kind::Cartography,
        )?;
        if self.kind != Kind::Cartography {
            let extra = self.species_count().saturating_sub(1) as u64;
            fast += 4 * extra;
            let on_site = (35 + 10 * extra).max(observed_minutes.unwrap_or_default());
            slow = (slow - 35).saturating_add(on_site);
        }
        Some([fast, slow])
    }

    pub(super) fn estimate_before_costs(&self) -> Option<u64> {
        match self.kind {
            Kind::Recorded => self.lead.remaining.or_else(|| {
                (self.lead.complete_species_list() && !self.lead.partly_collected).then_some(self.lead.base)
            }),
            Kind::Predicted | Kind::Cartography => Some(self.lead.base),
        }
    }

    pub(super) fn opportunity(&self) -> crate::objectives::opportunities::Opportunity {
        let lead = &self.lead;
        let amount = self.estimate_before_costs();
        let estimate = amount.map_or_else(|| "Remaining base value unknown".into(), |v| format!("{} Cr estimated base", nexus_data::names::group_unsigned(v)));
        let bonus = lead.conditional.map_or_else(String::new, |v| format!("; {} Cr only if first logged", nexus_data::names::group_unsigned(v)));
        let basis = match self.kind {
            Kind::Cartography => "Provider mapping estimate before fees",
            Kind::Recorded => "Community record",
            Kind::Predicted => "Prediction",
        };
        crate::objectives::opportunities::Opportunity {
            activity: crate::objectives::opportunities::Activity::Travel,
            id: crate::objectives::opportunities::survey_id(&lead.system, &lead.body, self.kind != Kind::Cartography),
            destination: self.destination(),
            action: if self.kind == Kind::Cartography {
                "Travel to survey and map the candidate body"
            } else {
                "Travel to survey, map and collect the listed species"
            }.into(),
            evidence: self.provenance.clone(),
            outcome: if self.kind == Kind::Cartography {
                format!("{basis} · {estimate}")
            } else {
                format!("{basis} · {} · {estimate}{bonus}", lead.species)
            },
            requires: if self.kind == Kind::Cartography {
                "Verify route, arrive, scan and map with the Detailed Surface Scanner"
            } else {
                "Verify route, Artemis suit, Genetic Sampler, landing access and uncollected species"
            }.into(),
        }
    }

    pub(super) fn destination(&self) -> String {
        format!("{} · {}", self.lead.system, self.lead.body)
    }

    pub(super) fn action(&self) -> String {
        if self.kind == Kind::Cartography {
            return format!("Travel to {}. Verify the body in the journal and map with the Detailed Surface Scanner.", self.destination());
        }
        format!(
            "In Exobiology → Find planets, review {}. Check the route and your saved conditions before travelling. Survey the body in game and verify access and species before sampling.",
            self.destination(),
        )
    }

    pub(super) fn step(&self) -> PlanStep {
        PlanStep {
            id: 1,
            action: Action::MissionActivity,
            after: vec![],
            requires: vec![Fact::SurveyAccess],
            completion: Some(Completion::SurveyBody {
                system: self.lead.system.clone(),
                body: self.lead.body.clone(),
            }),
        }
    }

    fn text(&self) -> String {
        let lead = &self.lead;
        let credits = nexus_data::names::group_unsigned;
        let species = match self.kind {
            Kind::Recorded => "Community-recorded species",
            Kind::Predicted => "Predicted species",
            Kind::Cartography => "Estimated mapping payout before fees",
        };
        let remaining = if self.kind == Kind::Recorded {
            lead.remaining.map_or_else(|| " · remaining collectible value unknown".into(), |amount| {
                format!(" · {} Cr estimated base for species still listed as opportunities", credits(amount))
            })
        } else {
            String::new()
        };
        let distance = lead.distance.map_or_else(
            || "distance unknown".into(),
            |ly| {
                format!(
                    "{:.1} ly straight-line from current system",
                    f64::from_bits(ly)
                )
            },
        );
        let conditional = lead.conditional.map_or_else(String::new, |value| {
            format!(" · {} Cr only if first logged", credits(value))
        });
        let time = lead.observed_at.map_or_else(
            || "Record observation time unavailable".into(),
            |at| {
                format!(
                    "Latest body data {} local time",
                    at.to_local_string("%d %b %Y, %H:%M:%S")
                )
            },
        );
        if self.kind == Kind::Cartography {
            return format!("{} · {species} {} Cr · {distance}\n{} · {time}\n{}",
                self.destination(), credits(lead.base), self.provenance, self.action());
        }
        format!(
            "{} · Survey candidate
{species} ? {} · Estimated base value {} Cr{conditional}{remaining} · {distance}
{}
{} · {time}
{}",
            self.destination(),
            lead.species,
            credits(lead.base),
            lead.detail,
            self.provenance,
            self.action(),
        )
    }
}
