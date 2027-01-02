//! Per-grant local spool. A committed claim precedes transport. Interrupted
//! claims remain quarantined until an individual outcome is established.
use rusqlite::{Connection, params};
use serde::{Serialize, de::DeserializeOwned};
use std::{collections::VecDeque, path::PathBuf};

#[derive(Debug, Clone)]
pub(crate) struct Entry<T> {
    pub id: u64,
    pub item: T,
    // Compare against the exact stored bytes, even for older payload schemas.
    stamp: [u8; 32],
    attempt: i64,
}

fn stamp(data: &str, token: Option<&str>) -> [u8; 32] {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    h.update((data.len() as u64).to_le_bytes());
    h.update(data);
    if let Some(token) = token {
        h.update([1]);
        h.update(token);
    }
    h.finalize().into()
}

fn check_entry(
    db: &Connection,
    id: u64,
    expected: ([u8; 32], i64),
    claimed: bool,
) -> rusqlite::Result<Option<String>> {
    db.query_row(
        "SELECT payload,token,attempts FROM pending WHERE id=? AND claimed=?
        AND NOT EXISTS (SELECT 1 FROM final WHERE token=pending.token)
        AND NOT EXISTS (SELECT 1 FROM decisions WHERE id=pending.id)",
        params![id as i64, claimed as i64],
        |r| {
            let data: String = r.get(0)?;
            let token: Option<String> = r.get(1)?;
            if expected != (stamp(&data, token.as_deref()), r.get(2)?) {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
            Ok(token)
        },
    )
}

pub(crate) struct Decision {
    pub id: u64,
    pub state: &'static str,
    pub code: Option<u16>,
    pub hold: bool,
}

#[derive(Clone, PartialEq, Eq)]
pub struct HeldReport {
    pub(crate) service: &'static str,
    pub(crate) epoch: u64,
    pub(crate) archived: bool,
    id: i64,
    token: String,
    partition: PathBuf,
    evidence: [u8; 32],
    pub summary: String,
}

pub(crate) struct DiskQueue<T> {
    path: PathBuf,
    db: Option<Connection>,
    items: VecDeque<Entry<T>>,
    max_items: usize,
    pub degraded: bool,
    pub uncertain: usize,
    pub retry_at: i64,
}
// Keep payloads out of the review model. Bind the decision to the exact stored
// evidence, including nullable metadata hidden by the legacy summary defaults.
const REVIEW: &str = "SELECT p.id,p.token,d.state,s.batch,s.position,s.size,s.attempted,d.code,
     p.payload,p.claimed,p.attempts,d.recorded
     FROM pending p LEFT JOIN decisions d USING(id) LEFT JOIN submissions s USING(id)
     WHERE p.claimed IN (1,2) AND (d.id IS NULL OR d.token=p.token)
     AND (p.claimed=1 OR d.id IS NOT NULL)
     AND NOT EXISTS(SELECT 1 FROM final f WHERE f.token=p.token)
     AND (?1 IS NULL OR p.id=?1) ORDER BY p.id";

fn fingerprint(row: &rusqlite::Row<'_>) -> rusqlite::Result<[u8;32]> {
    use rusqlite::types::ValueRef;
    use sha2::{Digest, Sha256};
    let mut hash=Sha256::new();
    for i in 0..row.as_ref().column_count() {
        match row.get_ref(i)? {
            ValueRef::Null => hash.update([0]),
            ValueRef::Integer(n) => {hash.update([1]); hash.update(n.to_le_bytes());}
            ValueRef::Text(t) => {hash.update([2]);hash.update((t.len() as u64).to_le_bytes());hash.update(t);}
            _ => return Err(rusqlite::Error::InvalidQuery),
        }
    }
    Ok(hash.finalize().into())
}

impl<T: Serialize + DeserializeOwned> DiskQueue<T> {
    pub fn open(path: PathBuf, max_items: usize) -> Self {
        let mut q = Self::detached(path, max_items);
        q.recover();
        q
    }
    pub fn detached(path: PathBuf, max_items: usize) -> Self {
        Self {
            path,
            db: None,
            items: VecDeque::new(),
            max_items,
            degraded: false,
            uncertain: 0,
            retry_at: 0,
        }
    }
    fn load(&mut self) -> anyhow::Result<()> {
        std::fs::create_dir_all(self.path.parent().unwrap())?;
        let db = Connection::open(&self.path)?;
        db.execute_batch("PRAGMA synchronous=FULL;
      CREATE TABLE IF NOT EXISTS pending(id INTEGER PRIMARY KEY AUTOINCREMENT, payload TEXT NOT NULL, claimed INTEGER DEFAULT 0, attempts INTEGER DEFAULT 0, token TEXT UNIQUE);
      CREATE TABLE IF NOT EXISTS submissions(id INTEGER PRIMARY KEY, batch TEXT NOT NULL, position INTEGER NOT NULL, size INTEGER NOT NULL, attempted INTEGER NOT NULL);
      CREATE TABLE IF NOT EXISTS decisions(id INTEGER PRIMARY KEY, token TEXT NOT NULL, state TEXT NOT NULL, code INTEGER, recorded INTEGER NOT NULL);
      DELETE FROM decisions WHERE recorded < unixepoch()-90*86400 AND id NOT IN (SELECT id FROM pending);
      DELETE FROM submissions WHERE id NOT IN (SELECT id FROM pending UNION SELECT id FROM decisions);
      CREATE TABLE IF NOT EXISTS final(token TEXT PRIMARY KEY, recorded INTEGER NOT NULL);
      DELETE FROM final WHERE recorded < unixepoch()-90*86400;
      CREATE TABLE IF NOT EXISTS throttle(id INTEGER PRIMARY KEY,deadline INTEGER);
      INSERT OR IGNORE INTO throttle VALUES(1,0);")?;
        let mut items = VecDeque::new();
        let mut uncertain = 0;
        {
            let mut stmt =
                db.prepare("SELECT id,payload,claimed,token,attempts FROM pending ORDER BY id")?;
            let mut rows = stmt.query([])?;
            while let Some(row) = rows.next()? {
                let item = serde_json::from_str(&row.get::<_, String>(1)?);
                match (row.get::<_, i64>(2)?, item) {
                    (0, Ok(item)) => items.push_back(Entry {
                        id: row.get::<_, i64>(0)? as u64,
                        stamp: stamp(
                            &row.get::<_, String>(1)?,
                            row.get::<_, Option<String>>(3)?.as_deref(),
                        ),
                        attempt: row.get(4)?,
                        item,
                    }),
                    _ => uncertain += 1,
                }
            }
        }
        self.retry_at =
            db.query_row("SELECT deadline FROM throttle WHERE id=1", [], |r| r.get(0))?;
        self.db = Some(db);
        self.items = items;
        self.uncertain = uncertain;
        Ok(())
    }
    pub fn recover(&mut self) -> bool {
        if self.degraded || self.db.is_none() {
            self.degraded = self.load().is_err();
        }
        !self.degraded
    }
    fn commit(&mut self, f: impl FnOnce(&mut Connection) -> rusqlite::Result<()>) -> bool {
        if self.degraded || self.db.is_none() {
            return false;
        }
        self.degraded = f(self.db.as_mut().unwrap()).is_err();
        !self.degraded
    }
    pub fn len(&self) -> usize {
        self.items.len()
    }
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
    pub fn iter(&self) -> impl Iterator<Item = &Entry<T>> {
        self.items.iter()
    }
    pub fn front(&self) -> Option<&Entry<T>> {
        self.items.front()
    }
    #[cfg(test)]
    pub fn push(&mut self, item: T) -> bool {
        self.admit(item, None)
    }
    pub fn known(&mut self, token: &str) -> bool {
        if !self.recover() {
            return false;
        }
        self.db.as_ref().unwrap().query_row(
            "SELECT EXISTS(SELECT 1 FROM pending WHERE token=?1 UNION ALL SELECT 1 FROM final WHERE token=?1)",
            [token], |row|row.get(0)).unwrap_or_else(|_|{self.degraded=true; false})
    }
    pub fn exhausted(&mut self, ids: &[u64], limit: u32) -> Vec<u64> {
        let mut exhausted = vec![];
        self.commit(|db| {
            let mut stmt = db.prepare("SELECT attempts FROM pending WHERE id=?")?;
            for &id in ids {
                if stmt.query_row([id as i64], |row| row.get::<_, u32>(0))? >= limit {
                    exhausted.push(id);
                }
            }
            Ok(())
        });
        exhausted
    }
    pub fn admit(&mut self, item: T, token: Option<&str>) -> bool {
        if !self.recover() || self.len() + self.uncertain >= self.max_items {
            return false;
        }
        let Ok(data) = serde_json::to_string(&item) else {
            return false;
        };
        let cap = self.max_items as i64;
        let mut added = false;
        if !self.commit(|db| {
            added = db.execute(
                "INSERT INTO pending(payload,token) SELECT ?1,?2
                 WHERE (SELECT count(*) FROM pending) < ?3
                 AND NOT EXISTS (SELECT 1 FROM final WHERE token=?2)
                 AND NOT EXISTS (SELECT 1 FROM pending WHERE token=?2)",
                params![data, token, cap],
            )? == 1;
            Ok(())
        }) || !added
        {
            return false;
        }
        self.items.push_back(Entry {
            stamp: stamp(&data, token),
            attempt: 0,
            id: self.db.as_ref().unwrap().last_insert_rowid() as u64,
            item,
        });
        true
    }
    /// Coalesce only after an atomic replacement is possible. An older
    /// in-flight or quarantined snapshot always keeps its independent custody.
    pub fn replace_pending(
        &mut self,
        item: T,
        token: &str,
        replace: impl Fn(&T) -> bool,
    ) -> Option<Vec<T>> {
        if !self.recover() {
            return None;
        }
        let data = serde_json::to_string(&item).ok()?;
        let candidates: Vec<_> = self
            .items
            .iter()
            .filter(|e| replace(&e.item))
            .map(|e| e.id)
            .collect();
        if candidates.is_empty() {
            return self.admit(item, Some(token)).then(Vec::new);
        }
        let mut retired = Vec::new();
        let cap = self.max_items as i64;
        let mut admitted = None;
        if !self.commit(|db|{
            let tx=db.transaction()?;
            for id in &candidates {
                let changed=tx.execute("INSERT INTO decisions SELECT id,token,'superseded',NULL,unixepoch() FROM pending WHERE id=? AND claimed=0 AND token IS NOT NULL",[*id as i64])?;
                if changed==1 {
                    tx.execute("DELETE FROM pending WHERE id=? AND claimed=0",[*id as i64])?;
                    retired.push(*id);
                }
            }
            if tx.query_row("SELECT (SELECT count(*) FROM pending)>=? OR EXISTS(SELECT 1 FROM final WHERE token=?)",params![cap,token],|r|r.get::<_,bool>(0))? {return Ok(())}
            tx.execute("INSERT INTO pending(payload,token) VALUES(?,?)",params![data,token])?;
            admitted=Some(tx.last_insert_rowid() as u64);
            tx.commit()
        }){return None;}
        let id = admitted?;
        let removed = retired
            .iter()
            .filter_map(|id| {
                let pos = self.items.iter().position(|e| e.id == *id)?;
                self.items.remove(pos).map(|e| e.item)
            })
            .collect();
        self.items.push_back(Entry {
            id,
            item,
            stamp: stamp(&data, Some(token)),
            attempt: 0,
        });
        Some(removed)
    }
    pub fn cancel_claims(&mut self) {
        if self.db.as_ref().is_some_and(|db| {
            db.query_row(
                "SELECT EXISTS(SELECT 1 FROM pending WHERE claimed=1)",
                [],
                |r| r.get::<_, bool>(0),
            )
            .unwrap_or(true)
        }) {
            self.degraded = true;
            self.recover();
        }
    }
    fn snapshots(
        &self,
        ids: impl Iterator<Item = u64>,
    ) -> std::collections::HashMap<u64, ([u8; 32], i64)> {
        let ids: std::collections::HashSet<_> = ids.collect();
        self.items
            .iter()
            .filter(|e| ids.contains(&e.id))
            .map(|e| (e.id, (e.stamp, e.attempt)))
            .collect()
    }
    pub fn claim(&mut self, ids: &[u64]) -> bool {
        let expected = self.snapshots(ids.iter().copied());
        let ok=self.commit(|db| {
            let tx = db.transaction()?;
            let Some(first) = ids.first() else { return Err(rusqlite::Error::QueryReturnedNoRows) };
            for (position,id) in ids.iter().enumerate() {
                check_entry(&tx,*id,*expected.get(id).ok_or(rusqlite::Error::InvalidQuery)?,false)?;
                if tx.execute(
                    "UPDATE pending SET claimed=1,attempts=attempts+1 WHERE id=? AND claimed=0",
                    [*id as i64],
                )? != 1
                {
                    return Err(rusqlite::Error::QueryReturnedNoRows);
                }
                // AUTOINCREMENT first row plus attempt ordinal identifies a
                // submission within this partition, even across power loss.
                tx.execute("INSERT OR REPLACE INTO submissions SELECT ?1, id || ':' || attempts, ?2, ?3, unixepoch() FROM pending WHERE id=?4",
                    params![*id as i64,position as i64,ids.len() as i64,*first as i64])?;
            }
            tx.commit()
        });
        if ok {
            for e in &mut self.items {
                if expected.contains_key(&e.id) {
                    e.attempt = e.attempt.saturating_add(1);
                }
            }
        }
        ok
    }
    pub fn retry(&mut self, ids: &[u64], deadline: i64) {
        let expected = self.snapshots(ids.iter().copied());
        if self.commit(|db| {
            let tx = db.transaction()?;
            tx.execute("UPDATE throttle SET deadline=? WHERE id=1", [deadline])?;
            for id in ids {
                check_entry(
                    &tx,
                    *id,
                    *expected.get(id).ok_or(rusqlite::Error::InvalidQuery)?,
                    true,
                )?;
                if tx.execute(
                    "UPDATE pending SET claimed=0 WHERE id=? AND claimed=1",
                    [*id as i64],
                )? != 1 {
                    return Err(rusqlite::Error::QueryReturnedNoRows);
                }
            }
            tx.commit()
        }) {
            self.retry_at = deadline;
        }
    }
    /// Claim, outcome, token and payload custody share one database. A failed
    /// commit leaves the existing claimed row out of the retry set on reopen.
    pub fn decide(&mut self, decisions: &[Decision], claimed: bool) -> bool {
        let expected = self.snapshots(decisions.iter().map(|d| d.id));
        if !self.commit(|db| {
            let tx = db.transaction()?;
            for d in decisions {
                let id = d.id as i64;
                check_entry(
                    &tx,
                    d.id,
                    *expected.get(&d.id).ok_or(rusqlite::Error::InvalidQuery)?,
                    claimed,
                )?;
                if tx.execute(
                    "INSERT INTO decisions SELECT id, token, ?, ?, unixepoch()
                    FROM pending WHERE id=? AND claimed=? AND token IS NOT NULL",
                    params![d.state, d.code, id, claimed as i64],
                )? != 1
                {
                    return Err(rusqlite::Error::QueryReturnedNoRows);
                }
                if d.hold {
                    tx.execute("UPDATE pending SET claimed=2 WHERE id=?", [id])?;
                } else {
                    tx.execute(
                        "INSERT INTO final SELECT token,unixepoch() FROM pending WHERE id=?",
                        [id],
                    )?;
                    tx.execute("DELETE FROM pending WHERE id=?", [id])?;
                }
            }
            tx.commit()
        }) {
            return false;
        }
        self.items
            .retain(|e| !decisions.iter().any(|d| d.id == e.id));
        self.uncertain += decisions.iter().filter(|d| d.hold).count();
        true
    }
    pub fn held(&self, service: &'static str, epoch: u64, owner: &str) -> Vec<HeldReport> {
        if self.uncertain == 0 || self.degraded {
            return vec![];
        }
        let Some(db) = &self.db else { return vec![] };
        let Ok(mut stmt) = db.prepare(REVIEW) else {return vec![]};
        let Ok(rows) = stmt.query_map([None::<i64>], |r| {
            let id = r.get::<_, i64>(0)?;
            let token = r.get::<_, String>(1)?;
            let Some(title) = serde_json::from_str::<crate::ledger::Key>(&token)
                .ok()
                .and_then(|k| k.summary(owner))
            else {
                return Ok(None);
            };
            let code = r
                .get::<_, Option<u16>>(7)?
                .map_or(String::new(), |n| format!(" ({n})"));
            let summary = format!(
                "{service} · {title} · {}{code} · batch {} · {}/{} · attempted {}",
                r.get::<_, Option<String>>(2)?.as_deref().unwrap_or("interrupted submission"),
                r.get::<_, Option<String>>(3)?.as_deref().unwrap_or("legacy"),
                r.get::<_, Option<i64>>(4)?.unwrap_or(0).saturating_add(1),
                r.get::<_, Option<i64>>(5)?.unwrap_or(1),
                match r.get::<_, Option<i64>>(6)?.unwrap_or(0) {
                    0 => "unknown".into(),
                    t => nexus_journal::Timestamp(t).to_iso(),
                }
            );
            Ok(Some(HeldReport {
                service,
                archived: false,
                evidence: fingerprint(r)?,
                epoch,
                id,
                token,
                partition: self.path.clone(),
                summary,
            }))
        }) else {
            return vec![];
        };
        rows.filter_map(Result::ok)
            .flatten()
            .filter(|r| !self.items.iter().any(|e| e.id == r.id as u64))
            .collect()
    }

    // Explicit local review of inactive partitions. Never open these via
    // load/recover, deserialize payloads or make them available to a sender.
    fn archive_paths(&self) -> Vec<PathBuf> {
        let Some(parent) = self.path.parent().and_then(|p| p.parent()) else {
            return vec![];
        };
        let Some(file) = self.path.file_name() else {
            return vec![];
        };
        let Ok(entries) = parent.read_dir() else {
            return vec![];
        };
        entries
            .flatten()
            .filter_map(|entry| {
                let name = entry.file_name().into_string().ok()?;
                let bound = name.len() == 64 && name.bytes().all(|b| b.is_ascii_hexdigit());
                let old = name
                    .strip_prefix("unbound-")
                    .is_some_and(|s| s.bytes().all(|b| b.is_ascii_digit() || b == b'-'));
                if !(old || bound) || !entry.file_type().ok()?.is_dir() {
                    return None;
                }
                let path = entry.path().join(file);
                (path != self.path
                    && path.symlink_metadata().ok()?.is_file()
                    && path
                        .canonicalize()
                        .ok()?
                        .starts_with(parent.canonicalize().ok()?))
                .then_some(path)
            })
            .collect()
    }

    fn archived_queue(path: PathBuf, write: bool) -> Option<Self> {
        use rusqlite::OpenFlags;
        let flags = if write {
            OpenFlags::SQLITE_OPEN_READ_WRITE
        } else {
            OpenFlags::SQLITE_OPEN_READ_ONLY
        };
        let db = Connection::open_with_flags(&path, flags).ok()?;
        db.busy_timeout(std::time::Duration::ZERO).ok()?;
        db.execute_batch("PRAGMA trusted_schema=OFF; PRAGMA synchronous=FULL;")
            .ok()?;
        let mut queue = Self::detached(path, 0);
        queue.db = Some(db);
        queue.uncertain = 1;
        Some(queue)
    }

    fn archived_rows(&self, service: &'static str, epoch: u64, owner: &str) -> Vec<HeldReport> {
        self.held(service, epoch, owner)
            .into_iter()
            .map(|mut row| {
                row.archived = true;
                row.summary = format!("Inactive partition · {}", row.summary);
                row
            })
            .collect()
    }

    pub(crate) fn archives(
        &self,
        service: &'static str,
        epoch: u64,
        owner: &str,
    ) -> Vec<HeldReport> {
        self.archive_paths()
            .into_iter()
            .filter_map(|p| Self::archived_queue(p, false))
            .flat_map(|q| q.archived_rows(service, epoch, owner))
            .collect()
    }

    pub(crate) fn close_archive(&self, row: &HeldReport, epoch: u64, owner: &str) -> bool {
        if !row.archived || row.epoch != epoch || !self.archive_paths().contains(&row.partition) {
            return false;
        }
        let Some(mut old) = Self::archived_queue(row.partition.clone(), true) else {
            return false;
        };
        if !old.archived_rows(row.service, epoch, owner).contains(row) {
            return false;
        }
        // Durable receipt only in its original database. Never touch a current receipt cache.
        old.retire(row, epoch, owner, &mut crate::ledger::Ledger::open(None))
    }

    pub fn retire(
        &mut self,
        row: &HeldReport,
        epoch: u64,
        owner: &str,
        ledger: &mut crate::ledger::Ledger,
    ) -> bool {
        if row.epoch != epoch
            || row.partition != self.path
            || self.degraded
            || self.items.iter().any(|e| e.id == row.id as u64)
        {
            return false;
        }
        let Ok(key) = serde_json::from_str::<crate::ledger::Key>(&row.token) else {
            return false;
        };
        if key.summary(owner).is_none() {
            return false;
        }
        const CLOSED: &str = "closed locally / delivery unverified";
        let Some(db) = self.db.as_mut() else {
            return false;
        };
        let result = (|| -> rusqlite::Result<bool> {
            use rusqlite::OptionalExtension;
            let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
            if tx.query_row(REVIEW, [row.id], fingerprint).optional()? != Some(row.evidence) {
                return Ok(false);
            }
            if tx.execute(
                "DELETE FROM pending WHERE id=? AND token=? AND claimed IN (1,2)",
                params![row.id, row.token],
            )? != 1
            {
                return Ok(false);
            }
            tx.execute("INSERT INTO final VALUES(?,unixepoch())", [&row.token])?;
            tx.execute("INSERT INTO decisions VALUES(?,?,?,NULL,unixepoch()) ON CONFLICT(id) DO UPDATE SET state=excluded.state, code=NULL, recorded=excluded.recorded",params![row.id,row.token,CLOSED])?;
            tx.commit()?;
            Ok(true)
        })();
        match result {
            Ok(true) => {
                self.uncertain = self.uncertain.saturating_sub(1);
                ledger.record(key, CLOSED, None);
                true
            }
            Ok(false) => false,
            Err(_) => {
                self.degraded = true;
                false
            }
        }
    }
    pub fn delivery(&self, token: &str) -> rusqlite::Result<String> {
        self.db.as_ref().ok_or(rusqlite::Error::InvalidQuery)?.query_row(
            "SELECT coalesce((SELECT state FROM decisions WHERE token=?1 ORDER BY id DESC LIMIT 1),
                (SELECT CASE WHEN claimed=2 THEN 'held' ELSE 'pending' END FROM pending WHERE token=?1),'unknown')",
            [token], |row| row.get(0))
    }

    pub fn restore_receipts(&mut self, ledger: &mut crate::ledger::Ledger) {
        if self.db.is_none() {
            return;
        }
        self.commit(|db| {
            let mut stmt=db.prepare("SELECT * FROM (
              SELECT token,state,code,recorded,id FROM decisions
              UNION ALL SELECT token,'outcome unknown',NULL,coalesce(attempted,unixepoch()),id FROM pending LEFT JOIN submissions USING(id) WHERE claimed=1 AND token IS NOT NULL
              ORDER BY recorded DESC,id DESC LIMIT 2048) ORDER BY recorded,id")?;
            let mut rows=stmt.query([])?;
            while let Some(r)=rows.next()? {
                if let Ok(key)=serde_json::from_str(&r.get::<_,String>(0)?) {
                    ledger.restore(key,r.get(1)?,r.get(2)?,r.get(3)?);
                }
            }
            Ok(())
        });
    }
    #[cfg(test)]
    pub fn database(&self) -> &Connection {
        self.db.as_ref().unwrap()
    }
    fn remove(&mut self, id: u64, reason: &str) -> Option<T> {
        let pos = self.items.iter().position(|e| e.id == id)?;
        if !self.commit(|db| {
            let tx = db.transaction()?;
            tx.execute("INSERT INTO decisions SELECT id,token,?,NULL,unixepoch() FROM pending WHERE id=? AND claimed=0 AND token IS NOT NULL",params![reason,id as i64])?;
            if tx.execute("DELETE FROM pending WHERE id=? AND claimed=0", [id as i64])? != 1 {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
            tx.commit()
        }) {
            return None;
        }
        self.items.remove(pos).map(|e| e.item)
    }
    pub fn update(&mut self, id: u64, f: impl FnOnce(&mut T)) {
        if let Some(e) = self.items.iter_mut().find(|e| e.id == id) {
            let expected = (e.stamp, e.attempt);
            f(&mut e.item);
            let Ok(data) = serde_json::to_string(&e.item) else {
                self.degraded = true;
                return;
            };
            let mut updated = None;
            if self.commit(|db| {
                let tx = db.transaction()?;
                let token = check_entry(&tx, id, expected, true)?;
                tx.execute(
                    "UPDATE pending SET payload=? WHERE id=?",
                    params![data, id as i64],
                )?;
                updated = Some(stamp(&data, token.as_deref()));
                tx.commit()
            }) && let Some(e) = self.items.iter_mut().find(|e| e.id == id)
                && let Some(value) = updated
            {
                e.stamp = value;
            }
        }
    }
    pub fn retain(&mut self, reason: &str, mut keep: impl FnMut(&T) -> bool) -> Vec<T> {
        let ids = self
            .iter()
            .filter(|e| !keep(&e.item))
            .map(|e| e.id)
            .collect::<Vec<_>>();
        ids.into_iter()
            .filter_map(|id| self.remove(id, reason))
            .collect()
    }
}
#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    /// A unique scratch directory for one test (removed by the guard).
    pub struct TempDir(pub PathBuf);

    impl TempDir {
        pub fn new(tag: &str) -> Self {
            static N: AtomicU32 = AtomicU32::new(0);
            let p = std::env::temp_dir().join(format!(
                "nexus-uplink-test-{}-{}-{}",
                tag,
                std::process::id(),
                N.fetch_add(1, Ordering::Relaxed)
            ));
            let _ = std::fs::remove_dir_all(&p);
            std::fs::create_dir_all(&p).unwrap();
            TempDir(p)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn retry_rolls_back_all_rows_and_deadline_on_changed_claim() {
        let dir=TempDir::new("interrupted-retry");
        let path=dir.0.join("active.db");
        let mut queue=DiskQueue::<String>::open(path.clone(),4);
        for k in ["first","second"] {assert!(queue.admit(k.into(),Some(k)));}
        let ids:Vec<_>=queue.iter().map(|e|e.id).collect();
        assert!(queue.claim(&ids));
        queue.database().execute("UPDATE pending SET claimed=2 WHERE id=?",[ids[1] as i64]).unwrap();
        queue.retry(&ids,300);
        assert!(queue.degraded);
        drop(queue);
        let queue=DiskQueue::<String>::open(path,4);
        assert_eq!((queue.retry_at,queue.uncertain,queue.len()),(0,2,0));
    }

    #[test]
    fn interrupted_close_is_atomic_and_cannot_reuse_a_revised_decision() {
        use crate::ledger::{Key,Ledger};
        let dir=TempDir::new("interrupted-close");
        let path=dir.0.join("active.db");
        let token=serde_json::to_string(&Key::new("A",nexus_journal::Timestamp(100),
            &serde_json::json!({"event":"Location"}),false)).unwrap();
        let mut q=DiskQueue::<String>::open(path.clone(),4);
        assert!(q.admit("sample".into(),Some(&token)));
        let id=q.front().unwrap().id;
        assert!(q.claim(&[id]));
        assert!(q.decide(&[Decision{id,state:"unknown",code:Some(500),hold:true}],true));
        let mut ledger=Ledger::open(None);
        let row=q.held("EDSM",4,"A").remove(0);
        q.database().execute_batch("UPDATE decisions SET recorded=recorded+1").unwrap();
        assert!(!q.retire(&row,4,"A",&mut ledger));
        let revised=q.held("EDSM",4,"A").remove(0);
        q.database().execute_batch("CREATE TEMP TRIGGER fault BEFORE INSERT ON final BEGIN SELECT RAISE(ABORT,'fault'); END;").unwrap();
        assert!(!q.retire(&revised,4,"A",&mut ledger));
        drop(q);
        let mut q=DiskQueue::<String>::open(path,4);
        assert!(q.is_empty() && q.uncertain==1);
        assert!(q.held("EDSM",4,"A").contains(&revised));
        assert!(q.retire(&revised,4,"A",&mut ledger));
        assert!(q.known(&token) && q.uncertain==0);
    }

    #[test]
    fn coalescing_never_steals_a_claim_or_loses_a_failed_replacement() {
        let dir = TempDir::new("coalesce");
        let path = dir.0.join("scope.db");
        let mut q = DiskQueue::<String>::open(path.clone(), 2);
        assert!(q.admit("A".into(), Some("1")));
        let id = q.front().unwrap().id;
        assert!(q.claim(&[id]));
        assert!(
            q.replace_pending("B".into(), "2", |_| true)
                .unwrap()
                .is_empty()
        );
        q.database().execute_batch("CREATE TEMP TRIGGER fail BEFORE INSERT ON pending BEGIN SELECT RAISE(ABORT,'fault'); END;").unwrap();
        assert!(q.replace_pending("C".into(), "3", |_| true).is_none());
        drop(q);
        let mut q = DiskQueue::<String>::open(path, 2);
        assert!(q.known("1") && q.known("2") && !q.known("3"));
        assert_eq!(q.uncertain, 1);
        assert_eq!(
            q.replace_pending("C".into(), "3", |_| true).unwrap(),
            vec!["B"]
        );
        assert!(q.known("1") && !q.known("2") && q.known("3"));
    }

    #[test]
    fn competing_writers_cannot_overfill_or_resubmit_final_tokens() {
        let dir = TempDir::new("competing");
        let path = dir.0.join("q.db");
        let mut a = DiskQueue::<String>::open(path.clone(), 1);
        let mut b = DiskQueue::<String>::open(path.clone(), 1);
        assert!(a.admit("one".into(), Some("key")));
        assert!(!b.admit("two".into(), Some("other")));
        let id = a.front().unwrap().id;
        let mut stale = DiskQueue::<String>::open(path, 1);
        assert!(a.claim(&[id]));
        a.retry(&[id], 0);
        assert!(!stale.claim(&[id]));
        assert!(a.claim(&[id]));
        assert!(a.decide(
            &[Decision {
                id,
                state: "rejected",
                code: Some(400),
                hold: false
            }],
            true
        ));
        assert!(!b.admit("one".into(), Some("key")));
        assert!(b.admit("two".into(), Some("other")));
    }

    #[test]
    fn changed_owner_during_attempt_quarantines_outcome() {
        let dir = TempDir::new("rotation");
        let path = dir.0.join("q.db");
        let mut a = DiskQueue::<String>::open(path.clone(), 4);
        assert!(a.admit("one".into(), Some("owner A")));
        let id = a.front().unwrap().id;
        assert!(a.claim(&[id]));
        Connection::open(&path)
            .unwrap()
            .execute("UPDATE pending SET token='owner B'", [])
            .unwrap();
        assert!(!a.decide(
            &[Decision {
                id,
                state: "accepted",
                code: Some(200),
                hold: false
            }],
            true
        ));
        let b = DiskQueue::<String>::open(path, 4);
        assert_eq!((b.len(), b.uncertain), (0, 1));
        assert_eq!(
            b.database()
                .query_row("SELECT count(*) FROM final", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            0
        );
    }

    #[test]
    fn survives_reopen() {
        let dir = TempDir::new("queue");
        let path = dir.0.join("q.jsonl");
        {
            let mut q: DiskQueue<String> = DiskQueue::open(path.clone(), 100);
            q.push("a".into());
            q.push("b".into());
            q.push("c".into());
            let id_b = q.iter().nth(1).unwrap().id;
            q.remove(id_b, "expired");
            let id_c = q.iter().nth(1).unwrap().id;
            assert!(q.claim(&[id_c]));
            q.update(id_c, |s| s.push('!'));
            q.retry(&[id_c], 0);
        }
        let q: DiskQueue<String> = DiskQueue::open(path.clone(), 100);
        let items: Vec<_> = q.iter().map(|e| e.item.clone()).collect();
        assert_eq!(items, vec!["a".to_string(), "c!".to_string()]);

        assert_eq!(q.len(), 2);
    }

    #[test]
    fn storage_pressure_and_finality_survive_reopen() {
        let dir = TempDir::new("final");
        let path = dir.0.join("q.db");
        let mut q = DiskQueue::<String>::open(path.clone(), 3);
        q.db.as_ref()
            .unwrap()
            .execute_batch("PRAGMA query_only=ON;")
            .unwrap();
        assert!(!q.admit("event".into(), Some("a")));
        assert!(q.degraded && q.is_empty());
        assert!(q.recover());
        let db = q.db.as_ref().unwrap();
        let pages: i64 = db.query_row("PRAGMA page_count", [], |r| r.get(0)).unwrap();
        db.execute_batch(&format!("PRAGMA max_page_count={pages};"))
            .unwrap();
        assert!(!q.admit("x".repeat(100000), Some("a")));
        assert!(q.degraded && !q.known("a"));
        assert!(q.admit("event".into(), Some("a")));
        let id = q.front().unwrap().id;
        assert!(q.claim(&[id]));
        q.retry(&[id], 100);
        drop(q);
        let mut q = DiskQueue::<String>::open(path.clone(), 3);
        assert_eq!(q.retry_at, 100);
        assert!(q.claim(&[id]));
        assert_eq!(q.exhausted(&[id], 2), vec![id]);
        assert!(q.decide(
            &[Decision {
                id,
                state: "accepted",
                code: Some(200),
                hold: false
            }],
            true
        ));
        drop(q);
        let mut q = DiskQueue::<String>::open(path, 3);
        assert!(q.known("a") && q.is_empty());
    }

    #[test]
    fn admission_and_claim_are_transactional() {
        let dir = TempDir::new("fault");
        let path = dir.0.join("archive").join("q.db");
        std::fs::write(dir.0.join("archive"), "blocked").unwrap();
        let mut q = DiskQueue::<String>::open(path.clone(), 1);
        assert!(!q.push("lost".into()));
        assert!(q.degraded);
        std::fs::remove_file(dir.0.join("archive")).unwrap();
        assert!(q.push("first".into()));
        assert!(!q.push("second".into()));
        let id = q.front().unwrap().id;
        assert!(q.claim(&[id]));
        drop(q);
        let q = DiskQueue::<String>::open(path, 1);
        assert!(q.is_empty());
        assert_eq!(q.uncertain, 1);
    }
}
