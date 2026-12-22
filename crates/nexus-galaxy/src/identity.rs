//! Provenance of identity, independent of changing population and signal clocks.
use crate::{GalaxyDb, Source, error::Result, util::now_unix};
use rusqlite::{Connection, OptionalExtension, params};

#[derive(Debug, Clone, Copy, serde::Serialize)]
pub struct IdentityObservation {
    pub source: Source,
    pub observed: i64,
    pub retrieved: i64,
    pub conflict: bool,
}

impl GalaxyDb {
    /// A journal row in the shared galaxy is historical evidence, never commander attribution.
    pub fn identity(&self, address: u64, body: Option<u32>) -> Result<Option<IdentityObservation>> {
        load(
            &*self.inner.pool.get()?,
            address as i64,
            body.map_or(-1, i64::from),
        )
    }
}

fn load(db: &Connection, address: i64, body: i64) -> Result<Option<IdentityObservation>> {
    Ok(db.prepare_cached("SELECT source, observed, retrieved, conflict FROM identity_observations WHERE address=? AND body=?")?
        .query_row(params![address, body], |r| Ok(IdentityObservation {
            source: Source::from_code(r.get(0)?), observed: r.get(1)?, retrieved: r.get(2)?, conflict: r.get(3)?,
        })).optional()?)
}

/// Reject conflicting associations before merging any dependent facts. A journal correction
/// can displace a third-party identity. Replay must not renew the retrieval clock.
pub(crate) fn accept(
    db: &Connection,
    address: i64,
    body: i64,
    source: Source,
    observed: i64,
    conflict: bool,
) -> Result<bool> {
    let old = load(db, address, body)?;
    let wins = old.is_none_or(|o| {
        (source == Source::Journal, observed) > (o.source == Source::Journal, o.observed)
    });
    if conflict && !(wins && source == Source::Journal) {
        db.prepare_cached(
            "UPDATE identity_observations SET conflict=1 WHERE address=? AND body=? AND conflict=0",
        )?
        .execute(params![address, body])?;
        return Ok(false);
    }
    if wins {
        db.prepare_cached("INSERT OR REPLACE INTO identity_observations VALUES(?,?,?,?,?,?)")?
            .execute(params![
                address,
                body,
                source.code(),
                observed,
                now_unix(),
                conflict || old.is_some_and(|o| o.conflict)
            ])?;
    }
    Ok(true)
}
