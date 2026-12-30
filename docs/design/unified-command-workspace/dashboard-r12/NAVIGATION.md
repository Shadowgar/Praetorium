# Dashboard R12 · Navigation review

Draft PR [#69](https://github.com/Shadowgar/Praetorium/pull/69) · alpha.16 · Windows development candidate. Parent `df88aaf4f7f6dd1f1e083bc1cab158e48e57dbf1`. The candidate is the commit introducing this report. The isolated package records its exact Git ID and executable digest.

The [pinned preflight](https://github.com/Shadowgar/Praetorium/blob/15bc2f3f621b02156b98b8b97488e4da921e16b5/docs/design/unified-command-workspace/dashboard-r12/STAGE04_PREFLIGHT.md) supplies the inventory and the native baseline. The [approved HTML](praetorium_dashboard_review12.html) matches blob `7e32be619902f010f3cd668867c633325d8f56a2`. The [dual-parity standard](../../../DUAL_PARITY_STANDARD.md) applies. Independent review and owner acceptance remain open.

## Matched evidence

Left is the approved HTML. Right is a native Windows screenshot of a disposable commander. Both use dark theme, expanded sidebar and 125% scaling. Each standard image is 1800 × 950 physical pixels, each constrained image 1300 × 850. The design review controls remain in the reference. The comparison concerns Navigation only.

- [Travel and selected itinerary](navigation-evidence/route.png) at 1440 × 760. Three remaining jumps span 128.8 ly. The second arrival is selected at 39.4 ly. The native plot uses synthetic names, a T star and an intentionally unknown last star. Its recorded origin and retained tank are qualified as replay. The reference uses a G star at the end.
- [Fuel and evidence](navigation-evidence/records.png) at 1440 × 760. The synthetic ship has 20.8 of 32 t recorded and a 61.4 ly recorded maximum. One unknown arrival, one non-scoopable arrival and one scoopable arrival exclude the origin. Range and scoop evidence do not establish fuel sufficiency.
- [Constrained Travel and itinerary](navigation-evidence/constrained.png) at 1040 × 680. The inspector scrolls inside the frame. Watch, workspace links and Close stay in its footer. [Light theme](navigation-evidence/native-fuel-light.png) is supplemental native evidence.
- [No route, arrival and paused](navigation-evidence/states.png) at 1440 × 760, reduced equally to 75% for this sheet. The HTML uses Combat, Redeem and Sampling. Native isolates the corresponding route conditions with no plot, a destination address match and a touchdown. No synthetic combat, redemption or biological progress is claimed.

## Visual and interaction review

The source paths below are relative to `crates/nexus-app/src/pages/dashboard`. The route module is `records/route.rs`.

| ID | HTML lines | Binding and review result |
| --- | --- | --- |
| S04-01 | 24, 105–110 | Card, state and note. Travel and states sheets show title, action, eyebrow, next star, destination, metrics, risk and short empty guidance. |
| S04-02 | 24, 106–108, 232 | Graph and sequence. Class hue and semantic ring are independent. 10 pt mono class, 23 pt ring, 12 pt core, 2 pt connector. Contiguous window at 49 pt minimum pitch with omitted count. Selection tested in both directions. |
| S04-03 | 24, 109–110 | Fuel bar and risk. Five-point retained bar, no ratio without compatible capacity. Observed blue branch depends on live Status. |
| S04-04 | 284, 325, 331 | Local density uses the allocated rectangle. Phase 11 discrepancy remains. Native Travel has Navigation below System, while the HTML places it in the center. Native Travel fits the full card. The shorter paused card prioritizes metrics, fuel and risk over the graph. Empty states retain spare vertical space. No change to System height, board allocation or outer scrolling. |
| S04-05 | 113, 212, 232 | Shared records.rs frame, tabs, summary, terminology, Watch and native footer. Shared expand and restore preserve the same selection. |
| S04-06 | 24, 108, 111–112 | Itinerary, sequence, selected, progress and travel watch. 1.3 to 1 columns stack at 850 logical pixels or below. Long tables scroll within the itinerary. Native coordinates and system copy access add height. |
| S04-07 | 109, 112 | Fuel groups use the shared fact grid and classification table. Neutron and white dwarf cautions remain separate. |
| S04-08 | 112, 232 | Evidence, named controls and links. Admission, timestamps, location, ship and lookup scope remain separate. Native workspace links are available alongside Watch. |

## Functional review

| ID | Source and evidence |
| --- | --- |
| F04-01 | View construction, state and progress reuse Navigation planner precedence. Journal, mission or suggestion, current session, replay, paused, completed and cleared states are distinct. See route sources and session tests. |
| F04-02 | Model state retains the admitted NavRoute by shared reference. Existing route progression still drains the working list. Only a matching nonzero address and system name identify an origin. The loop and model scenario tests cover consumed records and skips. |
| F04-03 | Selected waypoint and progress retain plan kind, summary, jump count when known, coordinates, flags, note and value. Missing positions and nonfinite legs invalidate totals. Carrier plans never start from commander coordinates. |
| F04-04 | Navigation class and fuel evidence operate on remaining arrivals. Unknown interrupts a known run. The card and Fuel tab share the counts. |
| F04-05 | monitor.rs shares Status admission and main-tank extraction. The fleet observation time belongs to the last valid reading. Tests cover zero, absent capacity, another vehicle and retained ship data. |
| F04-06 | Selection uses commander, session, source, revision or plan ID, occurrence and address. Card, table, graph, loop, replot, Watch return and scope reset tests exercise the binding. |
| F04-07 | Progress and Travel watch retain session jumps, distance, systems visited, accepted versus suggested target and separate plan and journal. The selected system uses the existing explicit copy helper. Isolation disables OS clipboard access. |
| F04-08 | Dashboard route tests exercise both real workspace actions. Page registry, full pages, planner, permission gates and provider behavior are unchanged. No automated plotting or mission action. |
| F04-09 | Source and freshness shows local observation times or unknown, snapshot admission and independent current verification. The Fuel inspector estimates one unboosted jump from current admitted inputs using a 10% tank comparison floor. Navigation applies a higher selected reserve and compares direct refill detours. Live burn, service access and boost readiness remain unverified. P02 remains separate. |
| F04-10 | Shared frame, keyboard, toolbar and System regressions plus constrained captures. Reuse [shell](SHELL.md), [toolbar](TOOLBAR.md) and [System](SYSTEM.md) evidence for unchanged components. All prior deferrals stand, including S03-02 for Phase 11, F03-01–07 residual data and live checks at integration, and F13 integrated screen-reader verification. |

## Verification and limits

These are local development dispositions. Each row counts once. Independent review has not accepted either inventory.

| Inventory | Verified | Missing | Unverified | Data-limited | Deviation |
| --- | --- | --- | --- | --- | --- |
| S04 | 6/8 | 0 | 0 | 1 (03) | 1 (04) |
| F04 | 7/10 | 0 | 1 (07) | 2 (01, 05) | 0 |

S04-03 and F04-05 include tested synthetic Status and captured retained ship data. Live telemetry color, freshness and vehicle transitions still need gameplay evidence. F04-01 has scenario and replay coverage, with live replot, commander and mission transitions outstanding. F04-07 retains the original copy helper and tests selection without copying. An ordinary OS clipboard write was deliberately excluded from isolated review. S04-04 remains open for Phase 11 allocation review, including conversation and smallest densities. The shared frame's expand and restore behavior was inspected in source. A separate Route expand/restore input run, high-contrast capture and a sub-850 single-column capture were not performed. No broad performance, gameplay or hosted Windows qualification is claimed.

Rust 1.100.0 on Windows, locked dependencies, existing D: target. Four model scenarios and 17 app tests passed. Earlier compile diagnostics in the shared dialog and a plan predicate were fixed. A repeated label made an initial graph interaction assertion ambiguous. The final check distinguishes card and detail control IDs and clicks the detail orb at its rendered position. The first Windows capture exposed the summary spacing, missing terminology action and abbreviated paused warning. The final incremental development build includes their corrections. Existing manifest warnings remain. No network lookups from the instrument, production profiles, protected playable changes, merge, release or Phase 05 work.

```powershell
cargo +1.100.0 test --locked -p nexus-model -j 4 --test scenarios -- plotted_route_drops route_read_again jump_off_the_route route_missing_positions
cargo +1.100.0 test --locked -p nexus-app -j 4 --bin Praetorium -- dashboard::records::route::tests fixed_dashboard_route fixed_dashboard_keyboard_details dashboard_warning_while_inspecting dashboard_remaining_route fixed_dashboard_partial_readings fixed_dashboard_conditions system_inspector_actions toolbar_record_transitions phase02_fuel_counts
cargo +1.100.0 build --locked -p nexus-app -j 4
```

Isolated launcher `D:/PraetoriumTest/R12-04/candidate/Review.cmd`. Paused.cmd, Empty.cmd and Arrival.cmd use separate synthetic journals. The package includes raw screenshots and focused logs. The executable and build output have matching SHA-256 and Windows file and product version 0.1.0-alpha.16.

`F444ACD252F58D9FF017E49EB802E2351A80E14554EEF69996EEFD0105A5CD8B`
