//! Local receipts only. Never serialize a wire payload, name, provider text or credential.
use crate::{
    config::fingerprint, edastro::EdastroItem, edsm::EdsmItem, inara::InaraItem, service::EddnItem,
};
use nexus_journal::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{collections::VecDeque, io::Write, path::PathBuf};

pub(crate) enum Disposition {
    Accepted,
    Rejected,
    Unknown,
    Other(&'static str),
}

const LIMIT: usize = 2048;
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub(crate) struct Key {
    owner: u64,
    at: i64,
    event: String,
    system: Option<u64>,
    body: Option<u64>,
    test: bool,
    id: u64,
}
impl Key {
    pub(crate) fn summary(&self, owner: &str) -> Option<String> {
        if owner.is_empty() || self.owner != fingerprint(&[owner]) { return None; }
        Some(format!("{} · {}{} · reference {}", Timestamp(self.at).to_iso(), self.event, if self.test {" TEST"} else {""}, self.id))
    }
    pub fn new(owner: &str, at: Timestamp, v: &Value, test: bool) -> Self {
        let event = v["event"].as_str().unwrap_or("Unknown");
        let event = if event.len() <= 64
            && event
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'_')
        {
            event
        } else {
            "Unknown"
        };
        Self {
            owner: fingerprint(&[owner]),
            at: at.0,
            event: event.into(),
            system: v["SystemAddress"].as_u64(),
            body: v["BodyID"].as_u64().or_else(|| v["Body"].as_u64()),
            test,
            id: fingerprint(&[&v.to_string()]),
        }
    }
}
pub(crate) trait Evidence {
    fn key(&self) -> Key;
    fn deduplicate(&self) -> bool {
        true
    }
}
impl Evidence for EddnItem {
    fn deduplicate(&self) -> bool {
        true
    }
    fn key(&self) -> Key {
        let v: Value = serde_json::from_str(&self.json).unwrap_or_default();
        let mut key = Key::new(
            v["header"]["uploaderID"].as_str().unwrap_or(""),
            self.event_time,
            &v["message"],
            v["$schemaRef"].as_str().unwrap_or("").ends_with("/test"),
        );
        // Preserve the original journal receipt identity across upgrades.
        if self.schema != crate::eddn::Schema::Journal {
            key.id = fingerprint(&[self.schema.path(), &key.id.to_string()]);
        }
        key
    }
}
impl Evidence for EdsmItem {
    fn key(&self) -> Key {
        Key::new(
            &self.cmdr,
            self.event_time,
            &serde_json::from_str(&self.json).unwrap_or_default(),
            false,
        )
    }
}
impl Evidence for EdastroItem {
    fn deduplicate(&self) -> bool {
        true
    }
    fn key(&self) -> Key {
        Key::new(&self.cmdr, self.event_time, &self.event, false)
    }
}
impl Evidence for InaraItem {
    fn key(&self) -> Key {
        Key::new(
            &self.cmdr,
            self.event_time,
            &serde_json::json!({"event":self.event.name,"data":self.event.data}),
            false,
        )
    }
}
#[derive(Serialize, Deserialize)]
struct Receipt {
    key: Key,
    recorded: i64,
    state: String,
    code: Option<u16>,
}
pub(crate) struct Ledger {
    pub(crate) path: Option<PathBuf>,
    rows: VecDeque<Receipt>,
    pub degraded: bool,
    count: usize,
}
impl Ledger {
    pub fn open(path: Option<PathBuf>) -> Self {
        let mut rows = VecDeque::new();
        let mut degraded = path.is_none();
        let mut count = 0;
        if let Some(p) = &path
            && p.exists()
        {
            match std::fs::metadata(p)
                .ok()
                .filter(|m| m.len() < 4 * 1024 * 1024)
                .and_then(|_| std::fs::read_to_string(p).ok())
            {
                Some(s) => {
                    for line in s.lines() {
                        count += 1;
                        if let Ok(r) = serde_json::from_str(line) {
                            rows.push_back(r);
                            if rows.len() > LIMIT {
                                rows.pop_front();
                            }
                        } else {
                            degraded = true;
                        }
                    }
                }
                None => degraded = true,
            }
        }
        Self {
            path,
            rows,
            degraded,
            count,
        }
    }
    // SQLite is authoritative. The old bounded file is a compatible display cache.
    pub fn restore(&mut self, key: Key, state: String, code: Option<u16>, recorded: i64) {
        if self
            .rows
            .iter()
            .any(|r| r.key == key && r.state == state && r.code == code)
        {
            return;
        }
        let pos = self.rows.partition_point(|r| r.recorded <= recorded);
        self.rows.insert(
            pos,
            Receipt {
                key,
                state,
                code,
                recorded,
            },
        );
        if self.rows.len() > LIMIT {
            self.rows.pop_front();
        }
    }
    pub fn last_success(&self) -> Option<Timestamp> {
        self.rows.iter().rev().find(|r| matches!(r.state.as_str(),
            "accepted" | "gateway accepted" | "batch accepted / individual unknown"))
            .map(|r| Timestamp(r.recorded))
    }

    pub fn acknowledged(&self, key: &Key) -> bool {
        self.rows.iter().rev().any(|r| {
            &r.key == key
                && matches!(
                    r.state.as_str(),
                    "gateway accepted"
                        | "accepted"
                        | "rejected"
                        | "rejected batch"
                        | "outcome unknown"
                        | "batch accepted / individual unknown"
                )
        })
    }

    pub fn record(&mut self, key: Key, state: &'static str, code: Option<u16>) {
        self.rows.push_back(Receipt {
            key,
            recorded: Timestamp::now().0,
            state: state.into(),
            code,
        });
        if self.rows.len() > LIMIT {
            self.rows.pop_front();
        }
        if let Some(p) = &self.path {
            let save = || -> std::io::Result<()> {
                if self.degraded || self.count >= LIMIT * 2 {
                    let tmp = p.with_extension("new");
                    let mut f = std::io::BufWriter::new(std::fs::File::create(&tmp)?);
                    for row in &self.rows {
                        serde_json::to_writer(&mut f, row)?;
                        writeln!(f)?;
                    }
                    f.flush()?;
                    f.get_ref().sync_all()?;
                    drop(f);
                    std::fs::rename(tmp, p)?;
                } else if let Some(last) = self.rows.back() {
                    let mut f = std::fs::OpenOptions::new()
                        .create(true)
                        .append(true)
                        .open(p)?;
                    writeln!(f, "{}", serde_json::to_string(last)?)?;
                    f.sync_all()?;
                }
                Ok(())
            };
            if save().is_err() {
                self.degraded = true;
            } else if self.degraded || self.count >= LIMIT * 2 {
                self.degraded = false;
                self.count = self.rows.len();
            } else {
                self.count += 1;
            }
        }
    }
    pub fn lines(&self, owner: &str, at: Option<i64>) -> Vec<String> {
        let scope = fingerprint(&[owner]);
        self.rows
            .iter()
            .rev()
            .filter(|r| {
                !owner.is_empty() && r.key.owner == scope && at.is_none_or(|t| t == r.key.at)
            })
            .take(12)
            .map(|r| {
                let k = &r.key;
                format!(
                    "{} {} {}{}{} | {} {}{} at {}",
                    Timestamp(k.at).to_iso(),
                    k.event,
                    k.system.map(|v| v.to_string()).unwrap_or_default(),
                    k.body.map(|v| format!("/{v}")).unwrap_or_default(),
                    if k.test { " TEST" } else { "" },
                    k.id,
                    r.state,
                    r.code.map(|v| format!(" ({v})")).unwrap_or_default(),
                    Timestamp(r.recorded).to_iso()
                )
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_receipts_never_promote_attempts() {
        let mut log = Ledger::open(None);
        for i in 0..=LIMIT {
            log.record(
                Key::new(
                    "Fixture",
                    Timestamp(i as i64),
                    &serde_json::json!({"event":"Scan","secret":"private"}),
                    true,
                ),
                "attempt",
                None,
            );
        }
        assert!(log.lines("Fixture", Some(0)).is_empty());
        let latest = log.lines("Fixture", Some(LIMIT as i64)).join("");
        assert!(latest.contains("TEST") && latest.contains("attempt"));
        assert!(!latest.contains("private") && !latest.contains("accepted"));
    }
}
