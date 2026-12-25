//! One survey scenario for native choices and approved research tools.
//! Receipts remain in mission::outcome. Never count inventory or a potential bonus as income.
use crate::pages::exobio::evidence::{Kind, Lead};

pub(crate) fn travel_minutes(distance: f64, jump: f64) -> Option<[u64; 2]> {
    if !distance.is_finite()
        || !(0.0..=160.0).contains(&distance)
        || !jump.is_finite()
        || jump <= 0.0
    {
        return None;
    }
    // Straight-line jump count is a best-case proxy. Use a shorter effective jump for the slower scenario.
    let fast = (distance / jump).ceil() as u64;
    let slow = (distance / (jump * 0.65)).ceil().min(200.0) as u64;
    if fast > slow {
        return None;
    }
    Some([fast * 4, slow * 6])
}

pub(crate) struct Scenario {
    pub travel: [u64; 2],
    pub activity: [u64; 2],
    pub total: [u64; 2],
    pub gross_hourly: Option<[u64; 2]>,
}

pub(crate) fn remaining(lead: &Lead, kind: Kind) -> Option<u64> {
    match kind {
        Kind::Recorded => lead.remaining.or_else(|| {
            (lead.complete_species_list() && !lead.partly_collected).then_some(lead.base)
        }),
        Kind::Predicted | Kind::Cartography => Some(lead.base),
    }
}

pub(crate) fn survey(
    lead: &Lead,
    kind: Kind,
    jump: Option<f64>,
    observed: Option<u64>,
) -> Option<Scenario> {
    let travel = travel_minutes(f64::from_bits(lead.distance?), jump?)?;
    let activity = if kind == Kind::Cartography {
        [5, 12]
    } else {
        let extra = lead.species_names().len().saturating_sub(1) as u64;
        [
            15 + 4 * extra,
            (35 + 10 * extra).max(observed.unwrap_or_default()),
        ]
    };
    let total = [
        travel[0] + activity[0] + 5,
        activity[1].checked_add(travel[1] + 15)?,
    ];
    let gross_hourly = remaining(lead, kind).and_then(|base| {
        let rate = |minutes| u64::try_from(u128::from(base) * 60 / u128::from(minutes)).ok();
        Some([rate(total[1])?, rate(total[0])?])
    });
    Some(Scenario {
        travel,
        activity,
        total,
        gross_hourly,
    })
}

impl Scenario {
    pub fn assumptions(&self) -> String {
        let [near, far] = self.travel;
        let [fast, slow] = self.activity;
        format!(
            "Round-trip travel {near}-{far} min, activity {fast}-{slow} min and redemption 5-15 min. Check route, equipment and outlet."
        )
    }
}

/// Retrieval freshness belongs to the search scope. A recently requested lead
/// may still describe a historical observation, or have no observation time.
pub(crate) fn source(lead: &Lead, provenance: &str) -> String {
    let at = lead.observed_at.map_or(0, |t| t.0);
    let age = crate::inbound::age(at, 86400);
    let stamp = lead
        .observed_at
        .map_or_else(|| "unknown".into(), |t| t.to_iso());
    format!("{provenance}. Observation {stamp} ({age}).")
}
