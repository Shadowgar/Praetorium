# DESIGN-02B-03 · Independent oversight checkpoint

[Draft pull request and exact revisions](https://github.com/Shadowgar/Praetorium/pulls?q=is%3Apr+head%3Afeature%2Fdesign-02b-03) · `feature/design-02b-03` · base `137b82c637a9e15102951a72078e43579635fc49` · 0.1.0-alpha.15. The PR description pins the complete package commit. No merge, acceptance, playable build or publication. The #62 review exception has expired.

## Native first viewports

These are full Windows client captures from isolated Debug sessions at the top of each page. Monitor 1920 × 1080, work area (0, 0)–(1920, 1020), default Windows text 100%, **120 DPI / Windows 125%**, app **100%**, automatic navigation, orange. Maximized means 1920 × 991 pixels (1536 × 792.8 logical points). Windowed means 900 × 750 pixels (720 × 600 points). Dark unless indicated. No owner display changes or simulated native densities. The fixtures use a synthetic journal and fresh temporary home per launch. Relative ages advance between captures.

| State | Integrated base | Revised | First viewport observation |
| --- | --- | --- | --- |
| Fleet · Krait Phantom · maximized | [Before](phantom-before.png) | [After](phantom-after.png) | Selected ship, actions, values, recorded date, pad and modules with representative model and credit. |
| Fleet · Diamondback Explorer · maximized | [Before](ships-before.png) | [After](ships-after.png) | Same controls and figures without an image. |
| Fleet · Plan a loadout · windowed | [Before](plan-before.png) | [After](plan-after.png) | Price and fitting actions above bulkheads. Compare selected below the fold in both. |
| Engineering · Blueprint planner · windowed | [Before](blueprint-before.png) | [After](blueprint-after.png) | Module, three FSD choices and selection prompt. |
| Engineering · four modules, rolls open · maximized | [Before](rolls-before.png) | [After](rolls-after.png) | Heavy Duty Hull Reinforcement effects, G5, four modules, editable rolls and empty wishlist. [Materials](materials-after.png) shows the revised inventory at windowed size. |
| Fleet carrier · personal, squadron available · maximized | [Before](carrier-before.png) | [After](carrier-after.png) | Gamma, access, age, both route actions, idle jump, tritium and exact balance with zero reserve. |
| Colonisation · two claimed sites · maximized | [Before](sites-before.png) | [After](sites-after.png) | First depot, four commodity requirements and procurement action, then the second site. |
| Colonisation · windowed light | [Before](depot-before.png) | [After](depot-after.png) | First site, age, progress, totals and column headings. Both need vertical scrolling for the goods. |

The journal replay includes three synthetic loadouts, two management snapshots, a personal carrier location, 32 t of Gold and two Sol depots with 5,000 t supplied per resource. The matched variant substitutes the final hull ID `krait_light` for `diamondbackxl`. Screen evidence concerns layout and data binding, not whether these artificial fits could fly. The [existing catalogue](../../../../assets/game-media/README.md) supplies identity, provenance, rights and hashes for `krait_light` and `explorer_nx`. The app reuses the cached texture only on a journal-key match with a verified checksum. The image is representative and credited to Frontier Developments plc under its separate noncommercial media terms. No new artwork.

### First-view measurements and binary identity

Sampled vertical bands of high-contrast content in client pixels, from the top edge. A scan for at least three bright samples per row (dark samples for the light theme) was checked against the captures. These ranges locate visible ink, not complete hit targets or proof of every edge.

| Region | Before y | After y |
| --- | --- | --- |
| Fitting actions / second row of bulkheads | 519–561 / 733–745 | 494–536 / 709–721 |
| Carrier route actions / lower card titles | 549–591 / 930–943 | 547–589 / 934–947 |
| First depot supplier action / second site title | 668–683 / 781–794 | 675–690 / 782–795 |
| Windowed depot headings | 616–632 | 604–615 |
| Ships, text-only module headings | 669–686 | 657–677 |

The first narrow fitting revision moved the last bulkheads below the viewport. Moving price onto the action line restored both rows. In the wide depot, placing the quantity beside the bar when measured space permits retained the second summary. The first lines of capacity and services sit at the lower edge on Carrier. Scroll to inspect them fully. These are samples of first-view visibility, with the remaining G1 matrix open.

Debug executable SHA-256, captured from the same target before launching each isolated batch.

* Base `0252709ff2089b5b226e97a027b16050ba499bd7b034ecbef88d50faee128329`
* Fleet, Carrier and Colonisation `d307e3c3d496bec80607e975ca831cb9e906c9e678e84ed1ead3a9c42402bdd7`. Same page sources as this package, before the isolated Engineering material-row correction.
* Engineering `c7a9f8c2e1dacbad0410ba5b40f27e1af7bdd915bedfc773df79709d1e86919f` on final code. The failed intermediate Materials capture is excluded.

## Affected inventory and focused evidence

Apply these deltas to the [same-page register](../UI_PARITY_REGISTER.md) and the linked item inventories. Other items inherit their original location, visibility, trigger, formatting and handler. This is a source reconciliation with sampled runtime evidence. It does not close untested items. `app.rs` passes the existing catalogue into Fleet. `widgets.rs` measures caption and value pairs before allocation. The four workspaces reuse measured rows, comparisons, cards and theme colors. No new disclosures, retrieval commands, service requests or model changes.

### [Fleet](../parity/FLEET.md)

* **Ships** keeps the current/stored roster, selection and location evidence. Loadout separates range (two decimals in ly), cargo, fuel, mass, hull, values and rebuy from seen date and optional pad. Module rows wrap names and move engineering effects with their modifiers tooltip. The narrow roster remains above the detail. The test selects Far Horizon, verifies range, blueprint and experimental badges across widths including 1049/1050/1051, then checks the copied loadout.
* **Plan a loadout** keeps Overview, Defence, Weapons, Power & heat, Travel and Compare. Header cost stays with the actions. Compare measures all 14 rows and retains units, precision, unavailable conditions, direction, signed changes and tips. A pointer edit from stock Python to Reinforced Alloy changes the plan. Opening the saved representation, obtaining the Buy request, reimporting its loadout and rendering against stock at 360, 548 and 720 points exercise the underlying handoff and positive credit delta. A disposable builds file covers save, rename, reopen and remove.
* **Where to buy** retains one-item and build modes, pad/access/age filtering, partial results, ARX and missing-price hints, copy, external link and route. Offer totals show full grouped credits, including a reported zero when priced. An entirely unpriced row keeps the dash. A synthetic damaged station with older data checks a long name, 41.2 ly, 123,456,789,012 Cr, Gamma copy and PlotTo(Gamma). No live query.

### [Engineering](../parity/ENGINEERING.md)

* **Blueprint planner** distinguishes planned rolls from inventory. Shortfalls keep held/needed counts together with the amount missing and pin. The existing enough-materials, recipes, options and engineer disclosures stay in place. The test chooses Increased FSD Range, G3 and two modules, adds a wishlist entry and opens Materials. A separate supplied count of 17 against 123456 checks 123439 more, the pin and the raw-trader Market request at 330 points.
* **Materials** retains search and the raw, manufactured and encoded categories. Names wrap, with grade, count/cap and bar retained. A 238-point row tests Guardian Sentinel Wreckage Components and a synthetic oversized count. Engineers, Suits & weapons and Synthesis retain the existing rank, referral, filter, recipe and grade logic. Inventory defaults and the journal’s evidence limits are inherited.

### [Fleet carrier](../parity/CARRIER.md)

* Same selector, identity, last confirmed system, jump states, data age, decommission qualifiers and navigation. The existing management gate precedes the fuel, finance, capacity, service, order and jump-history cards. Current and maximum range retain whole ly. Full credits replace compact balances, optional reserve percentage stays conditional, capacity tonnes sit outside the bars and absent order prices say unknown.
* At 510 points a stale fixture exposes 123,456,789,012 Cr, zero reserve and cargo. The route returns Gamma. Switching to Vanguard yields unknown location and no management data. Tab and Enter exercise the selector separately. The base supplies no separate upkeep field in this view. No inferred expenditure, synchronization or missing per-field evidence was introduced.

### [Colonisation](../parity/COLONISATION.md)

* Same active, visited, hidden and claims sections. Depot identity leaves space for Hide. Progress retains one decimal, with exact outstanding and required tonnes. The existing outstanding-only rows show supplied/required tonnes alongside the bar, hold and full rate. Procurement keeps its depot origin, pad, hold, stock, source age, cancellation, errors, alternatives tooltip and system copy. Missing seller distances no longer read as zero in the tooltip. The base seller link copies a system, with Market guidance in the empty case. There is no direct supplier route action in this source.
* At 480 points the test verifies 12,345 / 1,234,567 t and 1,222,222 remaining, a stale second site, an actual local database result, copied Remote, a switch to depot 2, hiding the selected depot, cancellation, Hidden → Show again, and suppressed search on completed or fully supplied sites.

## Verification and resources

* Locked incremental Debug via `tools/dev/Dev.ps1 Build` passed. `tools/dev/Dev.ps1 Test -Filter design_02b_03` passed 7/7. The expanded test initially saw only the count at 238 points. After allocating measured cells for the name, grade and bar, it sees all three with 12345/250 on one line.
* Eleven additional targeted tests passed in the compiled Debug test binary. They cover roll limits, wishlist compatibility and edge cases, engineer text and standing, Fleet wording, saved-build round trip, failed import, short-window module selection, shopping query invalidation and superseded depot workers. No broad suite. Existing manifest warnings include unused smallvec, authors and anyhow.
* Dev.ps1 preflights required C 55 / D 60 GiB for Build and C 50 / D 65 GiB for Test with reserves included. C and D started at 60.63 / 199.74 GiB free and measured 60.61 / 199.68 GiB at packaging. Existing target and test roots retained. No Release, cleanup, profile changes or rollback replacement.
* Session allowance snapshots at start and report preparation show 41% → 74% used in five hours (+33 percentage points) and 6% → 11% weekly (+5). Rounded account meters include concurrent usage. The handoff records the reading after PR creation.

## Remaining gates

C01, C02, G1 and S21 remain partial. Screen tests use the existing test-only `interaction.rs` and inspect rendered egui labels, output commands and returned actions. They cannot establish OS clipboard delivery, native focus traversal, successful plotting, external links or live service behavior. Outstanding work includes per-item geometry and triggers, all ±1 boundaries and popup states, native 100% and 150%, alternate accents, increased zoom, all sidebar preferences, monitor transitions, restart, scroll/focus restoration, mixed scripts, accessibility, contrast and performance.

Still open are live fitting and imported-build variants, power/pip and experimental combinations, engineer rank and recipe restrictions, on-foot and synthesis states, management and order updates, timer and decommission transitions, unreported fields, claims and supplier errors, real-commander replay and gameplay. Independent technical oversight, hosted Windows and exact-head automated review, owner visual judgment and release gates remain outstanding. All 181 requirements, P01–P12 order, STR-14 deferral, DIFF-01–07 and existing finding placements stand. No increment is due for this Debug checkpoint. A later distinct playable milestone would require separate authorization and a version decision (proposed alpha.16).

## PR #63 · Fleet P1 correction

Code 6d29040520312f1a832ccac7b2b810209beb15b7 supersedes 02feba8 for Ships. The [PR](https://github.com/Shadowgar/Praetorium/pull/63) records the evidence commit. Narrow rosters and details share one vertical scroll. Wide details scroll independently beside the existing roster. Plan and Buy are unchanged.

Dev.ps1 locked Debug passed. Only fleet_ships_bounded_scroll ran (1/1 after correcting the wide layout and targeting open tile space). At 490 × 310 and 1350 × 555 workspace points, egui input selected ship 2 of 26, wheeled to module 24 with G5 and Deep Plating, returned to Copy build and checked its output and selection. Wide roster stayed at the first ship. No earlier suite repeated.

[Native bottom view](ships-bottom.png) shows optional slots 22–24 of a synthetic journal loadout after scripted Win32 wheel messages. Windows 120 DPI, app 100%, 900 × 750 client pixels, 720 × 600 points, dark automatic navigation. Debug SHA-256 98fe1248160b0c80920c0d72d960991db3c5165318f9a65f4270b2549cd52c97. Wide and return paths are harness evidence only. No OS clipboard, manual tooltip, gameplay or additional DPI verification. Prior limitations and independent oversight remain open. Preflight passed. Five-hour meter 78% to 86% at capture review, above target after correction and retries.
