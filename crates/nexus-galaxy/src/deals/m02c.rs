use crate::*;
use rusqlite::Connection;
use std::sync::atomic::{AtomicBool, AtomicU64};
use std::time::Instant;

mod audit;

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        static COUNT: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "praetorium-m02c-{}-{}-{}",
            std::process::id(),
            util::now_unix(),
            COUNT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&dir).unwrap();
        Self(dir)
    }

    fn path(&self) -> PathBuf {
        self.0.join("galaxy.db")
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        for name in ["galaxy.db", "galaxy.db-wal", "galaxy.db-shm"] {
            let _ = std::fs::remove_file(self.0.join(name));
        }
        let _ = std::fs::remove_dir(&self.0);
    }
}

#[test]
fn summary_rejects_a_reused_cached_commodity_id() {
    let fixture = Fixture::new();
    let db = GalaxyDb::open(fixture.path()).unwrap();
    let mut cache = db.inner.shared.commodities.write();
    let gold = cache.resolve("gold").unwrap();
    // Simulate a reader with an ID from a rolled-back insertion that SQLite used for a different symbol.
    cache.insert(
        gold,
        commodities::CommodityMeta {
            symbol: "provisional".into(),
            name: "Provisional".into(),
            category: String::new(),
            rare: false,
        },
    );
    drop(cache);
    assert!(db.commodity_summary("provisional", None).unwrap().is_none());
}

#[test]
fn parallel_market_scan_charges_the_callers_read_budget() {
    let fixture = Fixture::new();
    drop(GalaxyDb::open(fixture.path()).unwrap());
    let conn = Connection::open(fixture.path()).unwrap();
    let timestamp = util::now_unix();
    conn.execute(
        "WITH RECURSIVE ids(id) AS (VALUES(1) UNION ALL SELECT id+1 FROM ids WHERE id<193)
         INSERT INTO stations (market_id, system_name, system_name_lower, name, x, y, z, market_updated, n_commodities)
         SELECT id, 'Fixture', 'fixture', 'Fixture Station', 0, 0, 0, ?1, 4000 FROM ids",
        [timestamp],
    ).unwrap();
    conn.execute(
        "WITH RECURSIVE ids(id) AS (VALUES(1) UNION ALL SELECT id+1 FROM ids WHERE id<4000)
         INSERT INTO market (market_id, commodity_id, buy, sell, mean, stock, demand, updated)
         SELECT 1, id, 100, 100, 100, 1, 1, ?1 FROM ids",
        [timestamp],
    )
    .unwrap();
    drop(conn);

    let db = GalaxyDb::open(fixture.path()).unwrap();
    let query = DealQuery {
        origin: Some([0.0; 3]),
        max_distance_ly: Some(5.0),
        ..Default::default()
    };
    let stop = Arc::new(AtomicBool::new(false));
    let budget = ReadBudget::new(1, stop.clone(), Instant::now() + Duration::from_secs(10));
    // Two chunks force the Rayon split from this non-Rayon caller. The large market exceeds one SQL interval.
    assert!(
        budget
            .run(|| db.price_deals(&query))
            .unwrap_err()
            .read_interrupted()
    );
    assert!(budget.exhausted());

    stop.store(true, Ordering::Release);
    let cancelled = ReadBudget::new(10, stop, Instant::now() + Duration::from_secs(10));
    assert!(
        cancelled
            .run(|| db.price_deals(&query))
            .unwrap_err()
            .read_interrupted()
    );
    let expired = ReadBudget::new(10, Arc::new(AtomicBool::new(false)), Instant::now());
    assert!(
        expired
            .run(|| db.price_deals(&query))
            .unwrap_err()
            .read_interrupted()
    );
    assert!(db.price_deals(&query).unwrap().is_empty());
}
