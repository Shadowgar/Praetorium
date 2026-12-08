# UPSTREAM-M02C database performance

Praetorium base `2cd36a96599b92a711bd984467f271ca398c3ddb`. Source attribution goes to CMDR Alka Uruskan and the Elite Nexus contributors. The audit considered the schema, deals, query, library and writer changes from the [performance merge](https://github.com/uruskan/EliteNexus/commit/cd800b5782e4ebd3d8f5fe515f17e83adf79ca44) at the [pinned upstream revision](https://github.com/uruskan/EliteNexus/tree/b8602ca75f80dc3d19ab66d825e3be59bd771b8d).

## Disposition

- **Adapted for production.** Commodity summaries copy the selected commodity's metadata under a short cache lock. SQL checks the ID and symbol and reads prices in the same read transaction. This protects against an ID cached during a write that later rolls back and frees the ID for reuse. A pending commodity becomes visible to this summary once its identity is committed. Rare summaries need no commodity cache lock. The station-index lock boundaries stay the same.
- **Preserved.** Production reference prices still use the mode of up to 64 positive means from eligible buyers and up to 64 from eligible sellers. A quote eligible on both sides can count twice. Equal frequencies favor the higher mean. The existing SQL and the 1.5× threshold for selecting the anomaly indexes retain their original behavior. No changes to schema 3, `market_observations`, market revision publication, `market_commit`, migration or the writer queue and flush error handling.
- **Adapted for bounded reads.** The existing market-by-market Rayon jobs install the caller's `ReadBudget` before checking out a connection, so the instruction counter, deadline and cancellation flag are shared. An unlimited query still uses the same results path. Deals check the budget at entry and before returning.
- **Test-only.** `market_means`, its build, and missing-index fallback are compiled into the disposable audit only. The candidate mode uses the newest 64 positive means, with timestamp ties ordered by mean and then market ID descending. That order uses the index's reverse order, including the implicit primary-key suffix. The production open path never builds or selects it.
- **Deferred.** Radius-based routing can change references, freshness selection and which tied deals survive a limit. Station-index and other commodity-cache changes, writer startup builds, and upstream schema rebuilding are outside this patch.

## Disposable Windows measurements

Rust 1.100.0, optimized test profile, bundled SQLite 3.53.2. One generated database in `D:\PraetoriumTest` with 1,024 stations, 48 fixture commodities and 49,152 quotes, including 5,120 with positive means, 44,032 without a mean, and 2,160 stale quotes. There were 35,120 eligible buyer quotes and 36,440 eligible seller quotes before freshness filters. The fixture includes one-sided and inactive quotes, timestamp and deal-value ties, medium pads, carriers with differing dock access, and stations inside and outside 16 ly. The writer checks add one station, one listing and its real journal provenance through `GalaxyDb`. Times are per operation or batch, medians of seven warm runs after one warm-up.

| Read | Baseline | Compared | Result |
| --- | ---: | ---: | --- |
| Reference, 48 commodities | 17.159 ms legacy | 0.235 ms newest, 0.375 ms with availability checks | 24 identical. 16 moved from 1,000 to 2,000 Cr. Eight moved from no reference to 2,000 Cr because the positive means had no active order. |
| Full commodity summary, 48 commodities | 24.514 ms, original lock scope | 24.413 ms, metadata snapshot and identity check | All returned fields equal. No demonstrated wall-time improvement. The cache lock now covers metadata lookup and copy. |
| Sell to stations, 16 ly | 24.951 ms indexed, 32 results | 4.112 ms by market, 32 results | One changed record on each side. Its unpriced order uses 1,000 Cr globally and 1,700 Cr locally. |
| Buy from stations, 16 ly | 24.693 ms indexed, 32 results | 3.976 ms by market, 42 results | 1 indexed and 11 by-market records absent or different in the other result. |
| Sell to stations, global | 29.352 ms indexed, 384 results | 11.200 ms by market, 384 results | 176 per side absent or different. |
| Buy from stations, global | 29.305 ms indexed, 416 results | 11.862 ms by market, 500 results | 400 indexed and 484 by-market records absent or different. |

The summary baseline runs the same SQL with the pre-change cache lock scope. Deal comparisons use the exact same query inputs for both scanners. The public threshold route matched the ordered indexed result for each case. Comparisons of absent or different deals use market and commodity as the key and compare all deal fields. For unpriced rows the indexed route looks up the legacy global reference, while the market route first uses the mode from accepted candidate stations. That reference difference alone rules out a transparent route switch.

SQLite used `market_buyers (commodity_id=? AND sell>?)` and `market_sellers (commodity_id=? AND buy>?)` for the legacy samples both before and after building the test index. Legacy values stayed equal for all 48 on this fixture. The candidate used `COVERING INDEX market_means (commodity_id=?)` with no temporary sort. The existing commodity and rare summary plan test confirms covering buyer and seller scans. The per-market route used `PRIMARY KEY (market_id=?)`. Anomaly reads used `market_sell_high`, `market_unpriced_buyers`, `market_buy_low` and `market_unpriced_sellers` with `updated>?`.

## Index lifecycle and writer evidence

An explicit `BEGIN IMMEDIATE` ran on a separate disposable connection. During preparation a WAL reader continued to see the index as absent and returned the legacy reference. A competing zero-timeout writer returned `SQLITE_BUSY`. The progress callback interrupted the build after SQL began and the transaction rolled back. The interrupted statement lasted 52.947 ms including the test's deliberate 50 ms hold. The application's queued ingest and flush completed successfully in 66.242 ms. Reopen found the committed journal listing and the index absent.

The successful preparation took 5.085 ms including commit. A reader that had already pinned a snapshot kept seeing the old schema until its read transaction ended. The index occupied 98,304 bytes of net database pages. File sizes in bytes were measured at three points.

| Stage | Database | WAL | SHM |
| --- | ---: | ---: | ---: |
| Before preparation | 4,595,712 | 0 | 32,768 |
| After commit | 4,595,712 | 107,152 | 32,768 |
| After WAL truncation | 4,694,016 | 0 | 32,768 |

The audit uses `temp_store=MEMORY`, matching the application. SQLite's temp schema grew from zero to one in-memory page. Database, WAL and SHM measurements exclude process memory and do not quantify a peak sorter allocation. An uncontended indexed ingest and flush took 2.878 ms. The app returned the committed market revision, the index reflected the new mean, and the listing retained its journal source and observation time. Reopen found the index, the original quote count plus the added listing, and schema version 3. SQLite `quick_check` passed.

## Verification and limits

Run `tools/dev/Dev.ps1 Test -Package nexus-galaxy -Filter deals::m02c`. For the explicit audit, set `TEMP` and `TMP` to the approved test root and run the test executable printed by Cargo with `--ignored --nocapture disposable_index_and_routing_audit`. The two M02C regressions, the disposable audit and six existing schema, plan, budget and writer-checkpoint tests passed. The worker regression reproduced the pre-fix budget loss before passing with shared budgets.

The data shape is deliberately small and skewed toward unpriced orders. It supports comparing query plans and semantics. It does not establish cold-cache timings, large-store peak memory or storage, crash recovery after an OS kill, real-profile contention, or compatibility with an independently launched alpha.13 executable. DDL was tested against the alpha.13 schema in the disposable checkout. Any future production proposal needs an explicit semantic decision, a larger isolated resource and contention test with cancellation and crash recovery, and separate activation approval. Routing needs equivalent references, freshness and ordering before adoption.
