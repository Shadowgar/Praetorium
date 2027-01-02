use super::{Action, Completion, Fact, MAX_SHOWN, PlanStep};
use crate::pages::exobio::evidence::{Kind, Lead, Search};
use crate::objectives::mission::{Activity, Choice, Collection, Provenance, Target, outcome::Estimate};

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Survey {
    pub(super) leads: Vec<SurveyLead>,
    omitted: usize,
    limited: bool,
    pub(super) itinerary: Option<String>,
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
        jump: Option<f64>,
        limit: Option<u64>,
        fuel: Option<crate::objectives::valuation::Fuel>,
        observed: impl Fn(usize) -> Option<u64>,
        eligible: impl Fn(Kind, &mut Lead) -> bool,
    ) -> Self {
        let mut options = Self {
            leads: Vec::new(),
            omitted: 0,
            limited: false,
            itinerary: None,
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
                    if !eligible(search.kind, &mut lead) { return None; }
                    if let Some(limit) = limit {
                        let scenario = crate::objectives::valuation::survey(&lead, search.kind, jump,
                            observed(lead.species_names().len()))?;
                        if scenario.total[1].saturating_add(if search.kind == Kind::Cartography { 6 } else { 10 }) > limit { return None; }
                    }
                    Some(lead)
                })
                .collect();
            // Without verified jump performance no hourly comparison is supported.
            // Preserve the existing distance/value frontier and incomparable unknowns.
            if jump.is_none(){
                let keep=super::nondominated(&leads,|a,b|Some([a.remaining?.cmp(&b.remaining?),b.distance?.cmp(&a.distance?)]));
                options.omitted+=leads.len()-keep.len();
                frontiers.extend(keep.into_iter().map(|i|(search,leads[i].clone())));
            }else{
                frontiers.extend(leads.into_iter().map(|lead|(search,lead)));
            }
        }
        // Compare all searches on the same basis before imposing the display limit.
        // A missing cost is never ranked as a known zero expense.
        frontiers.sort_by_cached_key(|(search,lead)|{
            let score=crate::objectives::valuation::survey_rank(lead,search.kind,jump,fuel,observed(lead.species_names().len()));
            (std::cmp::Reverse(score),
             search.kind==Kind::Predicted,std::cmp::Reverse(search.requested_at()),lead.system.clone(),lead.body.clone())
        });
        for (search,lead) in frontiers{
            if options.leads.iter().any(|o|o.lead.system==lead.system && o.lead.body==lead.body){
                options.omitted+=1;
                continue;
            }
            options.leads.push(SurveyLead{lead,kind:search.kind,provenance:search.provenance(),
                origin:search.origin().to_owned(),radius:search.radius,requested_radius:search.asked,requested_at:search.requested_at()});
        }
        if let (Some(origin), Some(range)) = (current, jump) {
            options.itinerary = options.circuit(origin, range, limit.map(|m| m.saturating_sub(10)), fuel, observed);
        }
        // Keep the best mapping and biology leads visible when one category
        // would otherwise consume the entire shortlist.
        if let Some(first) = options.leads.first() {
            let mapping = first.kind == Kind::Cartography;
            if let Some(i) = options.leads.iter().position(|l| (l.kind == Kind::Cartography) != mapping)
                && i >= MAX_SHOWN {
                options.leads.swap(MAX_SHOWN - 1, i);
            }
        }
        options.omitted+=options.leads.len().saturating_sub(MAX_SHOWN);
        options.leads.truncate(MAX_SHOWN);
        options
    }

    fn circuit(&self, origin: [f64; 3], range: f64, limit: Option<u64>,
        fuel: Option<crate::objectives::valuation::Fuel>, observed: impl Fn(usize) -> Option<u64>) -> Option<String> {
        use crate::objectives::valuation::{Circuit, cost_line};
        let mut trip = Circuit::new(origin);
        let mut stops = Vec::new();
        let mut pending: Vec<_> = self.leads.iter().filter(|l| l.kind != Kind::Cartography && l.species_count() > 0).collect();
        // Every feasible extension participates, even if its single-body
        // estimate missed the display cut. Keep the suggested circuit short.
        while stops.len()<MAX_SHOWN && let Some((index, next)) = pending.iter().enumerate().filter_map(|(i, l)| {
            let activity = l.scenario(Some(range), observed(l.species_count()))?.activity;
            let proposal = trip.extend(l.lead.position()?, range, activity, l.estimate_before_costs()?, limit)?;
            Some((i, proposal))
        }).max_by_key(|(_, next)| next.rate(fuel)) {
            let lead = pending.remove(index);
            stops.push(format!("{} ({})", lead.lead.body, if lead.kind == Kind::Predicted { "prediction" } else { "record" }));
            trip = next;
        }
        if stops.len() < 2 { return None; }
        let [quick, slow] = trip.scenario.total;
        let costs = cost_line(trip.scenario.budget(Some(trip.base), fuel, None));
        Some(format!("Suggested sequence {} then return to origin for a possible Vista sale. {quick}-{slow} min including field work and redemption, {} Cr base if collected, {} Cr/h before expenses at slow pace. {costs} Verify outlet and route. Approve each body separately.",
            stops.join(" -> "), trip.base, trip.rate(None)))
    }

    pub(super) fn lines(&self) -> impl Iterator<Item = String> + '_ {
        self.itinerary.iter().cloned().chain(self.leads.iter().map(SurveyLead::text))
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
                (Kind::Cartography, Activity::Survey) => Some(Estimate::SurveyMapping(self.lead.base)),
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

    pub(super) fn source_time(&self) -> nexus_journal::Timestamp {
        self.requested_at
    }

    pub(super) fn travel_distance_bits(&self) -> Option<u64> {
        self.lead.distance
    }

    pub(super) fn species_count(&self) -> usize {
        self.lead.species_names().len()
    }

    pub(super) fn scenario(&self, jump: Option<f64>, observed: Option<u64>) -> Option<crate::objectives::valuation::Scenario> {
        crate::objectives::valuation::survey(&self.lead, self.kind, jump, observed)
    }

    pub(super) fn estimate_before_costs(&self) -> Option<u64> {
        crate::objectives::valuation::remaining(&self.lead, self.kind)
    }

    pub(super) fn opportunity(&self) -> crate::objectives::opportunities::Opportunity {
        let lead = &self.lead;
        let amount = self.estimate_before_costs();
        let estimate = amount.map_or_else(|| "Remaining base value unknown".into(), |v| format!("{} Cr estimated base", nexus_data::names::group_unsigned(v)));
        let bonus = lead.conditional.map_or_else(String::new, |v| format!("; {} Cr only if first logged", nexus_data::names::group_unsigned(v)));
        let basis = match self.kind {
            Kind::Cartography => "Provider mapping estimate before fees",
            Kind::Recorded => "Community record",
            Kind::Predicted => "Prediction, zero if absent",
        };
        crate::objectives::opportunities::Opportunity {
            target: Some(crate::objectives::opportunities::ReviewTarget::System(lead.system.clone())),
            activity: crate::objectives::opportunities::Activity::Travel,
            id: crate::objectives::opportunities::survey_id(&lead.system, &lead.body, self.kind != Kind::Cartography),
            destination: self.destination(),
            action: if self.kind == Kind::Cartography {
                "Travel to survey and map the candidate body"
            } else {
                "Travel to survey, map and collect the listed species"
            }.into(),
            evidence: crate::objectives::valuation::source(lead, &self.provenance),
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
{species} - {} · Full catalog base estimate {} Cr{conditional}{remaining} · {distance}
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

#[test]
fn compare_across_searches_before_display_limit() {
    use crate::pages::exobio::evidence::{colonia_fixture,colonia_income_searches};
    let (model,_,_)=colonia_fixture(false);
    let mut first=colonia_income_searches(&model,None).pop().unwrap();
    let mut fourth=first.clone();
    fourth.leads=vec![first.leads[1].clone()];
    fourth.leads[0].remaining=Some(19_000_000);
    let name=fourth.leads[0].body.clone();
    first.leads=first.leads[60..63].to_vec();
    for lead in &mut first.leads {lead.remaining=Some(20_000_000);}
    let result=Survey::compare([&first,&fourth,&fourth].into_iter(),Some([0.;3]),Some(4.),None,None,|_|None,|_,_|true);
    assert_eq!(result.leads.len(),3);
    assert_eq!(result.leads[0].lead.body,name);
    assert_eq!(result.omitted,2);
}
