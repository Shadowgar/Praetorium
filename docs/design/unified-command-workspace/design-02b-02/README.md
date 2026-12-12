# DESIGN-02B-02 · Independent oversight checkpoint

## Bounded technical closure · 12 December 2026

[Independent review](https://github.com/Shadowgar/Praetorium/pull/62#issuecomment-7657711008) covered a9a019a1fd524be531a9f3ae5539c0a132ba2894. This section supersedes the earlier allowance checkpoint for the items below. The [PR](https://github.com/Shadowgar/Praetorium/pull/62) identifies the exact source and evidence revision. Base cbdd099c3440ab6ae6a819a68b5f59224731c6a2 and alpha.15 remain unchanged.

### Reproducing the checks

Run `tools/dev/Dev.ps1 Test -Filter design_02b_closure` from the package revision. The interaction tests use the app fonts and egui input events, wait for the local jobs, and locate controls in rendered text, excluding elided labels. They test copied strings in egui output, selected state, database contents and returned route objects. They leave the OS clipboard and game alone. Test widths are logical workspace points with shell space already removed. Where a result is injected, no live service is contacted.

### [Market inventory](../parity/MARKET.md)

- **show, commodity_tab, hits_table and latest_table.** At 688 × 320, Tab and Enter changed Sell to Find commodity. Pointer activation traversed all eleven options and persisted each tab in the in-memory preferences. The short table initially had only 36 points of visible height for a 40-point row. The two commodity lists now reserve 144 points inside a scrolling page that accommodates the expanding inspector. The wheel exposed all 36 distinct station labels. Clicking the row beside Port 36 selected market 536. The test reached the last result with details open, returned to Port 01 and Search, changed to Latest prices and scrolled that list. Clicking directly on the selectable station text did not select the row. That label and the separate system copy target retain their inherited behavior. No baseline label-click result was available.
- **sell_tab and full_quantity_message.** The [accepted base](base-dense-Market--720x600-sell.png) and [reviewed implementation](revised-dense-Market--720x600-sell.png) both put results below the initial fold. Wheel events reached both stops and their exact proceeds. Opening the demand warning showed the shortfall and full buyer. Escape dismissed it. Alpha and Beta copy commands, Summit Exchange to Station 501, then Gold to Find commodity on Sell all passed. At 1380 × 900 the Distance heading cycled ascending, descending and default, Demand selected sort column 6, and menu actions copied Beta and opened Station 502.
- **Gold.** With 32 t aboard, fresh 12 t at 60,000 Cr/t and only Silver as another commodity, no full buyer qualified. A Gold quote at 73 h also failed the 72 h filter. Only 720,000 Cr was feasible at the primary. Refreshing Beta to 71 h at 55,000 Cr/t for 64 t yielded 1,760,000 Cr. Two hours later the primary remained fresh while the cached full buyer returned Stale. No changes to planner logic.
- **Rendering.** The production comparison elided Henderson Interstellar Prospecting Cooperative. The reviewed native view split 64 from t demand. Sell links now wrap, monetary and quantity columns use rendered widths, and the inline evidence keeps each value with its qualifier. Tests check that long name and whole 6,790,123,395,000 Cr, 123,456,789 t, 123,456,777 t above demand, 12 t warning and 246,913,578 t demand through ±1 at 548, 688, 698, 838, 930, 1018, 1100 and 1440.
- **trip_tab and plan_tab.** The shopping list and a pinned buyer using aboard cargo each emitted Beta on Copy. Follow returned the expected first waypoint, including the run note to sell 32 t Gold.
- **database_tab and import_progress.** Import file read a disposable Spansh-format record and finished Done with system 551 present. A missing file surfaced its path and OS error. The Cancel control on a local multi-batch job led to Cancelled and retained system 552. The tests use new temporary directories and real local workers. Network downloads, live EDDN, production writes and permissions were untouched.

### [Mining inventory](../parity/MINING.md)

- **near_you, bodies_table, along_route and stops_table.** Injected two local results with known positions and rocky magma. Most locations placed Beta first. Copy and Plot returned Beta and Tour produced two waypoints. Along a route showed the off-line distance and 14 locations. Copy and Plot returned Synuefe AB-C d1234-56789. Follow produced that stop, Beta and Finish in order. With the actual result components, 1,234,567 ls, 1.25 g, 58% and 75 ly remained whole at ±1 around 548, 698, 838, 930, 1018, 1100 and 1440. The route row retained Monazite 58%.
- **surface_radar and radar_list.** A numbered Gold deposit at 125 m, bearing 042°, exercised the radar, north-up map and rig guide. Clicking the note and typing Three rigs changed the corresponding preference. The note remained visible after widening from 548 to 1040. No changes to Mining behavior.

### Native and resource evidence

Windows 1920 × 1080, work area 1920 × 1020, windowed 900 × 750 client, 120 DPI (125%), Windows text 100%, app zoom 100%, logical 720 × 600. Automatic sidebar, orange dark, synthetic Gold fixture. Windows wheel messages targeted the isolated screenshot window. Both captures are at the bottom of the Sell body. The earlier base first view and pinned source are the baseline comparison. No rebuild of the original base.

| [Before correction](sell-end-reviewed.png) | [After correction](sell-end-fixed.png) |
| --- | --- |
| ![Gold demand split across lines](sell-end-reviewed.png) | ![Complete demand and age above the feed footer](sell-end-fixed.png) |

Reviewed Debug SHA-256 `35410f77f9825491c2fa753c61a480428a09ed91246e89ef44c8132ee4058e2b` was verified and preserved on D before the required build. Corrected Debug SHA-256 `0252709ff2089b5b226e97a027b16050ba499bd7b034ecbef88d50faee128329`. The Windows click replay produced no open-menu capture. The menu results above are from egui input tests. Native Windows 100% and 150% remain outstanding.

Locked Dev.ps1 Debug passed. Thirteen distinct focused passes across targeted runs include nine Market tests, three Mining tests and the mixed-freshness planner test. The harness was corrected to clear unused texture updates, hit actual glyph or row coordinates and claim temporary directories atomically after a simultaneous fixture collision. The final Market filter passed 9/9. Existing unrelated suites were not repeated. Free space C/D in GiB was 60.63/199.96 initially and 60.61/199.74 after verification. Test preflight required 50/65 and build required 55/60 including reserves. Five-hour usage was 0% on the first live closure sample and 37% through evidence preparation. The previous assignment ended at 98% at PR creation. No manual reset.

C01, C02 and G1 remain partial. No claim of every conditional result, OS clipboard delivery, native keyboard traversal, network service behavior, monitor transitions, real commander data, in-game navigation, gameplay or owner acceptance. Independent technical review remains required.

## Original implementation checkpoint

Base cbdd099c3440ab6ae6a819a68b5f59224731c6a2. Source and captures travel in the same commit. See draft PR for exact head. Alpha.15 unchanged.

### Affected parity

Apply [Market](../parity/MARKET.md) and [Mining](../parity/MINING.md) from fe76f6e with integrated theme calls. All source spans retain their original page, triggers and conditions unless the presentation delta below applies. This is source mapping with partial runtime evidence.

- Market show keeps the eleven choices and feed footer. Short bodies below 480 points gain vertical overflow for table workflows. Sell, alerts and database retain page scrolling. Search, trip, abnormal, run, routes, services, hotspots, sell and alerts use tighter framed fields where settings bars occur. Follow/copy, service summary, hotspot and database action groups wrap. Station retains tiles and search. No planner, pin, history, ingest or permission changes.
- Sell keeps six stop and seven item sort choices, station, commodity and system actions, access and demand menu. Exact stop credits replace abbreviated totals. Compare 32 t Gold at Summit Exchange (60,000 Cr/t, 12 t demand, 720,000 Cr) against Meridian Terminal (55,000 Cr/t, 64 t demand, 1,760,000 Cr). Shortfall 20 t and ages now inline. Fixture inserts synthetic quotes directly, so aggregate feed counts do not measure those quotes.
- Mining keeps five measured run metrics and separates refinery and prospect evidence. Sites and history use section headings. Radar, markers and guide conditions remain. Where to mine places local evidence alongside search when 620 and 308 points plus gutter fit. Nearby and route comparisons reflow with repeated labels, retaining optional material odds, report time, gravity, distances, worked state, copy and plot. Search and follow logic unchanged.

### C01, C02 and G1 at the original checkpoint

Dev.ps1 Build passed twice. Test -Filter design_02b passed 2/2 after correcting a delimiter. The same binary passed 44 related Market, Mining, Where to mine, sell plan, trip waypoint, alert, EDDN and shared layout checks. New tests cover Gold including Silver-only alternative and aged evidence, plus comparison geometry at 19 widths with Violet palettes. Synthetic results do not establish gameplay or native alternate accent.

Outstanding at allowance checkpoint: actual keyboard and pointer selection, sort cycles, clipboard and handoffs, menu and tooltip reach, populated search and radar, protected import/cancel/error transitions, long values and scrolling across nested tables, full per-item reconciliation, remaining G1 matrix including 100/150% native DPI, zoom, sidebar and monitor changes. No acceptance claimed.

### Native first views

Windows 1920 × 1080, work area 1920 × 1020, 120 DPI (125%), default text and app zoom 100%, automatic sidebar, top of page. Max is 1920 × 991 client (1536 × 792.8 points), windowed 900 × 750 (720 × 600). Orange dark unless marked light. Dense synthetic mining replay with final Gold manifest, short synthetic journal for secondary states. Captures establish launch coverage only.

Debug SHA-256 base 6e1acb07d237a81b35a8124fa384c3d9625b8ca785d5e43549cc6f71d21a825c and revised 35410f77f9825491c2fa753c61a480428a09ed91246e89ef44c8132ee4058e2b. Preflight C/D free 60.66/199.96 GiB initially and 60.64/199.96 after captures. Build required 55/60 including reserves, tests 50/65. Five-hour usage 82% to 97% through capture review.

- [base dense-Market--720x600-sell](base-dense-Market--720x600-sell.png)
- [base dense-Market--max-commodity--light](base-dense-Market--max-commodity--light.png)
- [base dense-Market--max-sell](base-dense-Market--max-sell.png)
- [base dense-Mining--720x600](base-dense-Mining--720x600.png)
- [revised dense-Market--720x600-abnormal](revised-dense-Market--720x600-abnormal.png)
- [revised dense-Market--720x600-alerts](revised-dense-Market--720x600-alerts.png)
- [revised dense-Market--720x600-hotspots](revised-dense-Market--720x600-hotspots.png)
- [revised dense-Market--720x600-plan](revised-dense-Market--720x600-plan.png)
- [revised dense-Market--720x600-routes](revised-dense-Market--720x600-routes.png)
- [revised dense-Market--720x600-sell](revised-dense-Market--720x600-sell.png)
- [revised dense-Market--720x600-services](revised-dense-Market--720x600-services.png)
- [revised dense-Market--720x600-station](revised-dense-Market--720x600-station.png)
- [revised dense-Market--720x600-trip](revised-dense-Market--720x600-trip.png)
- [revised dense-Market--max-commodity--light](revised-dense-Market--max-commodity--light.png)
- [revised dense-Market--max-sell](revised-dense-Market--max-sell.png)
- [revised dense-Mining--720x600](revised-dense-Mining--720x600.png)
- [revised short-Market--720x600-database](revised-short-Market--720x600-database.png)
- [revised short-Mining--720x600-where--light](revised-short-Mining--720x600-where--light.png)
- [revised short-Mining--720x600-where-route](revised-short-Mining--720x600-where-route.png)
