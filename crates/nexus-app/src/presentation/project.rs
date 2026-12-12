//! Shared projections of already-verified mission and journal evidence.

use super::{Block, Evidence, Table};
use crate::objectives::mission::RewardRow;
use crate::objectives::opportunities::Opportunity;
use nexus_journal::Timestamp;

pub(crate) fn recorded(source: impl Into<String>, at: Timestamp) -> Block {
    Block::Evidence(Evidence { source: source.into(), observed_at: Some(at) })
}

pub(crate) fn rewards(rows: &[RewardRow]) -> Table {
    Table {
        headings: ["State", "Credits", "Basis"],
        rows: rows.iter().map(|row| [row.label.into(), row.value.clone(), row.basis.clone()]).collect(),
    }
}

pub(crate) fn comparison<'a>(options: impl IntoIterator<Item = &'a Opportunity>) -> Table {
    Table {
        headings: ["Destination", "Next action", "Outcome"],
        rows: options.into_iter().map(|row| [
            row.destination.clone(),
            row.action.clone(),
            if row.outcome.is_empty() { "Outcome unknown".into() } else { row.outcome.clone() },
        ]).collect(),
    }
}
