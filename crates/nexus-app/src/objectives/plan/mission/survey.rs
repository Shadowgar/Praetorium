use super::{Action, Completion, Fact, MAX_SHOWN, PlanStep, nondominated};
use crate::pages::exobio::evidence::{Kind, Lead, Search};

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
}

impl Survey {
    pub(super) fn compare<'a>(searches: impl Iterator<Item = &'a Search>) -> Self {
        let mut options = Self {
            leads: Vec::new(),
            omitted: 0,
            limited: false,
        };
        let mut frontiers = Vec::new();
        for search in searches {
            options.limited |= search.limited;
            let mut leads: Vec<_> = search.leads.iter().collect();
            leads.sort_by(|a, b| (&a.system, &a.body).cmp(&(&b.system, &b.body)));
            // Conflicting rows for the same body cannot establish a trustworthy estimate.
            let groups = leads.chunk_by(|a, b| a.system == b.system && a.body == b.body);
            let leads: Vec<_> = groups
                .filter(|group| group.iter().all(|lead| *lead == group[0]))
                .map(|group| group[0])
                .collect();
            let mut frontier = nondominated(&leads, |other, lead| {
                Some([
                    other.base.cmp(&lead.base),
                    lead.distance?.cmp(&other.distance?),
                ])
            });
            // Put options with both measurements first for display; keep ties in body order.
            frontier.sort_by_key(|&index| {
                let lead = leads[index];
                (
                    lead.distance.is_none(),
                    std::cmp::Reverse(lead.base),
                    lead.distance,
                    index,
                )
            });
            options.omitted += leads.len() - frontier.len();
            frontiers.push(
                frontier
                    .into_iter()
                    .map(move |index| (search, leads[index])),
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
    pub(super) fn destination(&self) -> String {
        format!("{} · {}", self.lead.system, self.lead.body)
    }

    pub(super) fn action(&self) -> String {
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
        };
        let distance = lead.distance.map_or_else(
            || "distance unknown".into(),
            |ly| {
                format!(
                    "{:.1} ly straight-line from search origin",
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
        format!(
            "{} · Survey candidate
{species} ? {} · Estimated base value {} Cr{conditional} · {distance}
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
