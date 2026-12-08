//! Disposable experiment for the Elite Nexus `market_means` index and deal routing.

use super::*;
use crate::deals::{self, AVERAGE_SAMPLES, global_average};
use crossbeam_channel::{RecvTimeoutError, bounded};
use rusqlite::{TransactionBehavior, params};
use rustc_hash::FxHashMap;
use std::collections::HashMap;
use std::hint::black_box;

const MEANS_INDEX: &str = "CREATE INDEX IF NOT EXISTS market_means
    ON market(commodity_id, updated, mean) WHERE mean > 0";
// Reverse index order, including the implicit market_id from the WITHOUT ROWID primary key.
const NEWEST: &str = "SELECT mean FROM market INDEXED BY market_means
    WHERE commodity_id = ?1 AND mean > 0 ORDER BY updated DESC, mean DESC, market_id DESC LIMIT 64";
const FIRST_CID: i64 = 10_002;
const IDS: std::ops::Range<i64> = FIRST_CID..FIRST_CID + 48;
const ROW_COUNT: i64 = 1024 * 48;

fn seed(db: &Path) {
    drop(GalaxyDb::open(db).unwrap());
    let mut conn = Connection::open(db).unwrap();
    let now = util::now_unix();
    let tx = conn.transaction().unwrap();
    tx.execute(
        "WITH RECURSIVE n(id) AS (VALUES(1) UNION ALL SELECT id+1 FROM n WHERE id<1024)
         INSERT INTO stations (market_id, system_name, system_name_lower, name, x, y, z, max_pad,
                               is_carrier, is_planetary, carrier_access, market_updated, n_commodities)
         SELECT id, 'Synthetic', 'synthetic', 'Station '||id, id + 500*(id>16), 0, 0,
                CASE WHEN id%11=0 THEN 2 ELSE 3 END, id%16=1, id%17=0,
                CASE WHEN id%16=1 THEN CASE WHEN id%32=1 THEN 'none' ELSE 'all' END END,
                CASE WHEN id%23=0 OR id=10 THEN ?1-864000 ELSE ?1-(1024-id)/32 END, 48
         FROM n",
        [now],
    ).unwrap();
    for cid in IDS {
        let symbol = format!("m02c{cid}");
        tx.execute(
            "INSERT INTO commodities (id, symbol, name, category, is_rare) VALUES (?1, ?2, ?2, 'Synthetic', ?1%6=0)",
            params![cid, symbol],
        ).unwrap();
    }
    tx.execute(
        "WITH quotes AS (
             SELECT market_id AS id, commodity_id, market_updated AS updated, CASE
                 WHEN market_id%8<>0 OR commodity_id%6=2 THEN 0
                 WHEN commodity_id=10002 AND market_id IN (8,16) THEN 1300 + market_id*25
                 WHEN commodity_id%3=0 OR market_id<=384 THEN 1000
                 ELSE 2000 END AS mean
             FROM stations CROSS JOIN (SELECT id AS commodity_id FROM commodities WHERE id>=?1)
         )
         INSERT INTO market (market_id, commodity_id, buy, sell, mean, stock, demand, updated)
         SELECT id, commodity_id, CASE WHEN id IN (2,10,11) OR id%73=0 THEN 400 ELSE max(mean,1000)-100 END,
                CASE WHEN id IN (1,10,11) OR id%73=0 THEN 3000 ELSE max(mean,1000)+100 END, mean,
                CASE WHEN id%9=0 OR commodity_id%6=5 THEN 0 ELSE 20 END,
                CASE WHEN id%7=0 OR commodity_id%6=5 THEN 0 ELSE 30 END, updated FROM quotes",
        [FIRST_CID],
    ).unwrap();
    tx.commit().unwrap();
}

fn scalar(conn: &Connection, sql: &str) -> i64 {
    conn.query_row(sql, [], |row| row.get(0)).unwrap()
}

fn has_index(conn: &Connection) -> bool {
    conn.prepare_cached("SELECT 1 FROM sqlite_schema WHERE type='index' AND name='market_means'")
        .unwrap()
        .exists([])
        .unwrap()
}

fn newest(conn: &Connection, cid: i64) -> Option<i64> {
    let mut counts = FxHashMap::<i64, u32>::default();
    let mut stmt = conn.prepare_cached(NEWEST).unwrap();
    let mut rows = stmt.query([cid]).unwrap();
    while let Some(row) = rows.next().unwrap() {
        *counts.entry(row.get(0).unwrap()).or_default() += 1;
    }
    counts
        .into_iter()
        .max_by_key(|&(mean, count)| (count, mean))
        .map(|(mean, _)| mean)
}

fn fallback(conn: &Connection, cid: i64) -> Option<i64> {
    if has_index(conn) {
        newest(conn, cid)
    } else {
        global_average(conn, cid).unwrap()
    }
}

fn plan(conn: &Connection, sql: &str, parameters: impl rusqlite::Params) -> String {
    conn.prepare(&format!("EXPLAIN QUERY PLAN {sql}"))
        .unwrap()
        .query_map(parameters, |row| row.get(3))
        .unwrap()
        .collect::<rusqlite::Result<Vec<String>>>()
        .unwrap()
        .join("; ")
}

fn median_us<T>(mut run: impl FnMut() -> T) -> f64 {
    black_box(run());
    let mut times = [Duration::ZERO; 7];
    for elapsed in &mut times {
        let started = Instant::now();
        black_box(run());
        *elapsed = started.elapsed();
    }
    times.sort_unstable();
    times[3].as_secs_f64() * 1e6
}

fn sizes(fixture: &Fixture) -> [u64; 3] {
    ["galaxy.db", "galaxy.db-wal", "galaxy.db-shm"]
        .map(|name| std::fs::metadata(fixture.0.join(name)).map_or(0, |metadata| metadata.len()))
}

fn journal_write(timestamp: i64, mean: i64) -> Ingest {
    Ingest::Market(MarketSnapshot {
        market_id: 20_001,
        system_name: "Writer Fixture".into(),
        station_name: "Writer Port".into(),
        station_type: Some("Coriolis".into()),
        timestamp,
        source: Source::Journal,
        items: vec![MarketItem {
            symbol: "gold".into(),
            buy: 900,
            sell: 1100,
            mean,
            stock: 10,
            demand: 20,
            ..Default::default()
        }],
        ..Default::default()
    })
}

fn interrupt_while_writer_waits(fixture: &Fixture, db: &GalaxyDb, timestamp: i64) {
    let (started, inside_sql) = bounded(1);
    let (cancel, cancelled) = bounded(1);
    std::thread::scope(|scope| {
        let build = scope.spawn(move || {
            let mut conn = Connection::open(fixture.path()).unwrap();
            conn.execute_batch("PRAGMA temp_store=MEMORY").unwrap();
            let tx = conn
                .transaction_with_behavior(TransactionBehavior::Immediate)
                .unwrap();
            tx.progress_handler(
                1000,
                Some(move || {
                    started.send(()).unwrap();
                    let _ = cancelled.recv_timeout(Duration::from_secs(5));
                    true
                }),
            )
            .unwrap();
            let at = Instant::now();
            let error = GalaxyError::from(tx.execute_batch(MEANS_INDEX).unwrap_err());
            assert!(error.read_interrupted(), "{error}");
            drop(tx);
            at.elapsed()
        });
        inside_sql.recv_timeout(Duration::from_secs(5)).unwrap();
        let mut contender = Connection::open(fixture.path()).unwrap();
        contender.busy_timeout(Duration::ZERO).unwrap();
        let error = contender
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .unwrap_err();
        assert_eq!(
            error.sqlite_error_code(),
            Some(rusqlite::ErrorCode::DatabaseBusy)
        );
        let reader = db.inner.pool.get().unwrap();
        assert!(!has_index(&reader));
        assert_eq!(fallback(&reader, FIRST_CID), Some(1000));

        let at = Instant::now();
        db.ingest(journal_write(timestamp, 1000));
        let (reply, flushed) = bounded(1);
        db.send(WriterMsg::Flush(reply)).unwrap();
        assert!(matches!(
            flushed.recv_timeout(Duration::from_millis(50)),
            Err(RecvTimeoutError::Timeout)
        ));
        cancel.send(()).unwrap();
        let interrupted = build.join().unwrap();
        flushed
            .recv_timeout(Duration::from_secs(5))
            .unwrap()
            .unwrap();
        println!(
            "interrupted DDL with deliberate hold: {interrupted:?}; queued ingest+flush: {:?}",
            at.elapsed()
        );
        assert!(!has_index(&reader));
        assert_eq!(
            scalar(&reader, "SELECT count(*) FROM market"),
            ROW_COUNT + 1
        );
    });
}

#[test]
#[ignore = "explicit disposable performance experiment"]
fn disposable_index_and_routing_audit() {
    let fixture = Fixture::new();
    seed(&fixture.path());
    let db = GalaxyDb::open(fixture.path()).unwrap();
    let mut indexer = Connection::open(fixture.path()).unwrap();
    indexer
        .execute_batch("PRAGMA temp_store=MEMORY; PRAGMA wal_autocheckpoint=0;")
        .unwrap();
    println!(
        "SQLite {}; stations={}, quotes={} (positive means={}, unpriced={}, stale={}); side quotes: buyers={}, sellers={}",
        rusqlite::version(),
        scalar(&indexer, "SELECT count(*) FROM stations"),
        scalar(&indexer, "SELECT count(*) FROM market"),
        scalar(&indexer, "SELECT count(*) FROM market WHERE mean>0"),
        scalar(&indexer, "SELECT count(*) FROM market WHERE mean<=0"),
        scalar(
            &indexer,
            "SELECT count(*) FROM market WHERE updated < (SELECT max(updated)-86400 FROM market)"
        ),
        scalar(
            &indexer,
            "SELECT count(*) FROM market WHERE sell>0 AND demand>0"
        ),
        scalar(
            &indexer,
            "SELECT count(*) FROM market WHERE buy>0 AND stock>0"
        )
    );
    for sql in AVERAGE_SAMPLES {
        println!("legacy average plan: {}", plan(&indexer, sql, [FIRST_CID]));
    }
    let legacy = |conn: &Connection| {
        IDS.map(|cid| global_average(conn, cid).unwrap())
            .collect::<Vec<_>>()
    };
    let expected = legacy(&indexer);
    assert_eq!(fallback(&indexer, FIRST_CID), expected[0]);
    println!(
        "legacy average / 48: {:.1} us",
        median_us(|| legacy(&indexer))
    );

    let hourly_cutoff = Some(24.0);
    let symbols: Vec<_> = IDS.map(|cid| format!("m02c{cid}")).collect();
    let summary = || {
        symbols
            .iter()
            .map(|symbol| db.commodity_summary(symbol, hourly_cutoff).unwrap())
            .collect::<Vec<_>>()
    };
    let old_lock = || {
        symbols
            .iter()
            .map(|symbol| {
                let conn = db.inner.pool.get().unwrap();
                let shared = &db.inner.shared;
                let cache = shared.commodities.read();
                let cid = cache.resolve(symbol).unwrap();
                query::commodity_summary(
                    &conn,
                    &shared.stations,
                    cache.meta(cid).cloned(),
                    query::Goods::One(cid),
                    hourly_cutoff,
                )
                .unwrap()
            })
            .collect::<Vec<_>>()
    };
    let summaries = summary();
    assert_eq!(summaries, old_lock());
    assert_eq!(
        summaries
            .iter()
            .map(|summary| summary.as_ref().unwrap().average)
            .collect::<Vec<_>>(),
        expected
    );
    assert!(summaries[0].as_ref().unwrap().carrier_buyers > 0);
    assert!(
        db.rare_goods_summary(Some("Synthetic"), hourly_cutoff)
            .unwrap()
            .unwrap()
            .average
            .is_some()
    );
    assert!(
        db.commodity_summary("m02c-unknown", hourly_cutoff)
            .unwrap()
            .is_none()
    );
    println!(
        "summary / 48: old lock {:.1} us; short lock {:.1} us",
        median_us(old_lock),
        median_us(summary)
    );

    compare_routes(&db, &indexer);
    let timestamp = util::now_unix();
    interrupt_while_writer_waits(&fixture, &db, timestamp);
    drop(db);
    let db = GalaxyDb::open(fixture.path()).unwrap();
    let original = db.station_market(20_001).unwrap().unwrap();
    assert!(original.items.iter().any(|item| item.symbol == "gold"));
    assert!(!has_index(&indexer));
    assert_eq!(fallback(&indexer, FIRST_CID), expected[0]);
    indexer
        .execute_batch("PRAGMA wal_checkpoint(TRUNCATE)")
        .unwrap();
    let before = sizes(&fixture);
    let disk_pages = scalar(&indexer, "PRAGMA page_count");
    let temp_pages = scalar(&indexer, "PRAGMA temp.page_count");
    let mut reader = schema::open_reader(&fixture.path()).unwrap();
    let snapshot = reader.transaction().unwrap();
    assert!(!has_index(&snapshot));
    let started = Instant::now();
    let deadline = started + Duration::from_secs(5);
    let tx = indexer
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .unwrap();
    tx.progress_handler(1000, Some(move || Instant::now() >= deadline))
        .unwrap();
    tx.execute_batch(MEANS_INDEX).unwrap();
    assert!(has_index(&tx));
    assert!(!has_index(&snapshot));
    tx.commit().unwrap();
    let elapsed = started.elapsed();
    indexer.progress_handler(0, None::<fn() -> bool>).unwrap();
    assert!(!has_index(&snapshot));
    snapshot.commit().unwrap();
    assert!(has_index(&reader));
    let built = sizes(&fixture);
    indexer
        .execute_batch("PRAGMA wal_checkpoint(TRUNCATE)")
        .unwrap();
    let index_bytes =
        (scalar(&indexer, "PRAGMA page_count") - disk_pages) * scalar(&indexer, "PRAGMA page_size");
    println!(
        "index commit {elapsed:?}, net page allocation {index_bytes} B; DB/WAL/SHM B: {before:?} -> {built:?} -> {:?}; temp pages {} -> {}",
        sizes(&fixture),
        temp_pages,
        scalar(&indexer, "PRAGMA temp.page_count")
    );

    let newest_plan = plan(&indexer, NEWEST, [FIRST_CID]);
    assert!(
        newest_plan.contains("COVERING INDEX market_means") && !newest_plan.contains("TEMP B-TREE"),
        "{newest_plan}"
    );
    println!("newest plan: {newest_plan}");
    for sql in AVERAGE_SAMPLES {
        println!(
            "legacy average with index present: {}",
            plan(&indexer, sql, [FIRST_CID])
        );
    }
    let newest_all = || IDS.map(|cid| newest(&indexer, cid)).collect::<Vec<_>>();
    let candidates = newest_all();
    let changed = expected
        .iter()
        .zip(&candidates)
        .filter(|(a, b)| a != b)
        .count();
    println!(
        "newest / 48: {:.1} us; with availability checks: {:.1} us; changed references: {changed}/48; legacy sample changes with index present: {}",
        median_us(newest_all),
        median_us(|| IDS.map(|cid| fallback(&indexer, cid)).collect::<Vec<_>>()),
        legacy(&indexer)
            .iter()
            .zip(&expected)
            .filter(|(a, b)| a != b)
            .count()
    );
    assert_eq!(changed, 24);
    for (cid, (old, new)) in IDS.zip(expected.into_iter().zip(candidates)) {
        assert_eq!(
            (old, new),
            match cid % 6 {
                1 | 4 => (Some(1000), Some(2000)),
                2 => (None, None),
                5 => (None, Some(2000)),
                _ => (Some(1000), Some(1000)),
            },
            "commodity {cid}"
        );
    }
    assert_eq!(scalar(&reader, "PRAGMA user_version"), 3);
    let updates = db.subscribe_updates();
    let flushed_at = Instant::now();
    db.ingest(journal_write(timestamp + 1, 1234));
    db.flush().unwrap();
    println!(
        "uncontended ingest+flush with index: {:?}",
        flushed_at.elapsed()
    );
    let update = updates.recv_timeout(Duration::from_secs(5)).unwrap();
    assert!(db.station_market_for_update(&update).unwrap().is_some());
    let gold = scalar(&reader, "SELECT id FROM commodities WHERE symbol='gold'");
    assert_eq!(newest(&reader, gold), Some(1234));
    let observation: (i64, i64) = reader.query_row(
        "SELECT source, observed FROM market_observations WHERE market_id=20001 AND field='listings'",
        [], |row| Ok((row.get(0)?, row.get(1)?)),
    ).unwrap();
    assert_eq!(observation, (Source::Journal.code(), timestamp + 1));
    drop(reader);
    drop(indexer);
    drop(db);
    let reopened = GalaxyDb::open(fixture.path()).unwrap();
    let reader = reopened.inner.pool.get().unwrap();
    assert!(has_index(&reader));
    assert_eq!(newest(&reader, gold), Some(1234));
    assert_eq!(
        scalar(&reader, "SELECT count(*) FROM market"),
        ROW_COUNT + 1
    );
    assert_eq!(scalar(&reader, "PRAGMA user_version"), 3);
    assert_eq!(
        reader
            .pragma_query_value(None, "quick_check", |row| row.get::<_, String>(0))
            .unwrap(),
        "ok"
    );
}

fn compare_routes(db: &GalaxyDb, conn: &Connection) {
    let pool = &db.inner.pool;
    let shared = &db.inner.shared;
    println!("market plan: {}", plan(conn, deals::MARKET_ROWS, [8]));
    for mode in [TradeMode::SellToStation, TradeMode::BuyFromStation] {
        for sql in deals::anomaly_rows(mode) {
            println!("anomaly plan: {}", plan(conn, sql, [1]));
        }
        let query = DealQuery {
            mode,
            origin: Some([0.0; 3]),
            min_ratio: 1.5,
            min_pad: Some('L'),
            max_age_hours: Some(24.0),
            limit: 500,
            ..Default::default()
        };
        for radius in [Some(16.0), None] {
            let query = DealQuery {
                max_distance_ly: radius,
                ..query.clone()
            };
            let indexed = || deals::abnormal_prices(pool, shared, &query).unwrap();
            let local = || deals::by_market(pool, shared, &query).unwrap();
            let left = indexed();
            let right = local();
            assert_eq!(db.price_deals(&query).unwrap(), left);
            assert!(left.iter().all(|deal| deal.max_pad == Some('L')));
            let mismatched = |from: &[Deal], to: &[Deal]| {
                let by_id: HashMap<_, _> = to
                    .iter()
                    .map(|deal| ((deal.market_id, &deal.commodity), deal))
                    .collect();
                from.iter()
                    .filter(|deal| {
                        by_id.get(&(deal.market_id, &deal.commodity)).copied() != Some(deal)
                    })
                    .count()
            };
            println!(
                "{mode:?}, radius {radius:?}: anomaly {:.1} us ({} rows) vs market {:.1} us ({} rows); absent/different {} / {}; ordered equal {}",
                median_us(indexed),
                left.len(),
                median_us(local),
                right.len(),
                mismatched(&left, &right),
                mismatched(&right, &left),
                left == right
            );
            if radius.is_some() {
                let target = if mode == TradeMode::SellToStation {
                    1
                } else {
                    2
                };
                let average = |deals: &[Deal]| {
                    deals
                        .iter()
                        .find(|d| d.market_id == target && d.commodity == "m02c10002")
                        .unwrap()
                        .average
                };
                assert_eq!(average(&left), 1000);
                assert_eq!(average(&right), 1700);
                assert!(
                    left.iter()
                        .chain(&right)
                        .all(|d| ![10, 11].contains(&d.market_id))
                );
            }
        }
    }
}
