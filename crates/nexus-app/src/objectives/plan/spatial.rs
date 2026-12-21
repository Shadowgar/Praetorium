//! Current-system review evidence. An approach or mapping fixes a reference
//! body, never a ship coordinate. Arrival radii cannot measure a flight leg.
use super::mapping_gain;
use nexus_model::{
    GameState,
    exploration::{Body, SystemScan},
};

pub(crate) struct LocalSurvey<'a> {
    system: &'a SystemScan,
    pub(crate) reference: Option<&'a Body>,
}

fn group<'a>(system: &str, body: &'a Body) -> Option<&'a str> {
    let mut words = body
        .name
        .strip_prefix(system)?
        .strip_prefix(' ')?
        .split_whitespace();
    let label = words.next()?;
    (label.len() == 1
        && label.as_bytes()[0].is_ascii_uppercase()
        && words.next()?.parse::<u32>().is_ok())
    .then_some(label)
}

fn star(body: &Body) -> Option<u32> {
    body.parents
        .iter()
        .find(|(kind, _)| kind == "Star")
        .map(|p| p.1)
}

impl<'a> LocalSurvey<'a> {
    pub(crate) fn new(game: &'a GameState, system: &'a SystemScan) -> Self {
        let reference = game
            .survey_reference
            .filter(|&(address, _, at)| {
                address == system.address
                    && address == game.location.system_address
                    && at >= game.location.last_arrival
                    && at <= game.last_event
                    && !game.location.docked
                    && !game.location.hyperspace
            })
            .and_then(|(_, id, _)| system.bodies.get(&id));
        Self { system, reference }
    }

    pub(crate) fn cluster(&self, body: &Body) -> Option<&'static str> {
        let origin = self.reference?;
        if origin.id == body.id {
            return Some("reference body");
        }
        if let (Some(a), Some(b)) = (star(origin), star(body)) {
            return (a == b).then_some("shared stellar parent");
        }
        (group(&self.system.name, origin)? == group(&self.system.name, body)?)
            .then_some("same group by name only")
    }

    /// Equal-cost gross comparison only. The ratio is a threshold for
    /// total extra time including approach, work and any change in return.
    pub(crate) fn break_even_percent(gain: u64, benchmark: u64) -> Option<u64> {
        if gain == 0 || benchmark <= gain {
            return None;
        }
        u64::try_from(u128::from(gain) * 100 / u128::from(benchmark))
            .ok()
            .filter(|p| *p > 0)
    }

    pub(crate) fn rank(&self, body: &Body) -> (bool, bool, std::cmp::Reverse<Option<u64>>, u32) {
        let gain = mapping_gain(body);
        (
            gain.is_none(),
            self.cluster(body).is_none(),
            std::cmp::Reverse(gain),
            body.id,
        )
    }
}
