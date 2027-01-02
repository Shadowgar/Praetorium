# DASH-R12-PARITY-07 · Activity review

Draft [PR #69](https://github.com/Shadowgar/Praetorium/pull/69) · base `397037dfc7057065c24b357e9d71e120e2f28bcf` · implementation `00a95c6dee95051561710bc46f936c6d41138f91`

**Open for independent review.** Only 07 is in scope. Earlier combined acceptance is superseded. Phase 06 remains open. No owner approval, stabilization, release or merge.

## Visual and interaction inventory

Each link pairs the [approved reference](praetorium_dashboard_review12.html) on the left with the isolated Windows development build on the right. Cards are above expanded details. Open the original image at full size. Both use a 1440 × 760 logical review area at 125% in dark mode. HTML includes 40 extra logical pixels for review controls, cropped from the top for the board and evenly for the centered modal. Native sources are synthetic journal and cockpit fixtures. Values differ.

| ID and evidence | Visually checked | Differences and coverage limits |
|---|---|---|
| [07.1 Planning](phase-07/docked.jpg) | Two exploration candidates, gain bars on one credits scale, distance, readiness and scan evidence | R8 blocks net hourly ranges. Only mapping candidates were supplied. Exact gain labels are read from formatted candidate records. Other formats omit the bar. |
| [07.2 Travel](phase-07/travel.jpg) | Destination below route, numbered arrival checks, fuel class and services | Preparation uses recorded route evidence. No destination survey task sequence is supplied. |
| [07.3 Survey](phase-07/survey.jpg) | FSS progress, three planet indicators, atmosphere, biological counts and mapping gains | Only existing mapping targets are listed. Planet shading is generic. Summary totals precede targets. |
| [07.4 Biology](phase-07/sample.jpg) | Partial and complete three-stage collection, names, separation, DSS genera | A detected genus alone gives no verified pending chain. Unmatched genera are listed without a sample count. |
| [07.5 Trade](phase-07/trade.jpg) | Station, timestamp, demand axis, carried marker, price | R9 blocks multiple verified remote quotes, access, travel time and freshness comparisons. |
| [07.6 Mining](phase-07/mining.jpg) | Three cargo segments, legend, free capacity, hold and refining evidence | No per-bin contents or fill levels in the supplied record. |
| [07.7 Combat](phase-07/combat.jpg) | Separate reported warnings and session evidence | No verified contract attribution or outstanding voucher balance in the encounter rows. More warnings than the illustration. |
| [07.8 Settlement](phase-07/redeem.jpg) | Held biology, held cartography, recorded cartographic sale and attribution stages | No supported conditional bonus or receipt-to-mission reconciliation. The replay includes an additional synthetic scan after sale to exercise both segments. |
| [07.9 Recovery](phase-07/degraded.jpg) | Journal age, stale cockpit, route request, Frontier, NavRoute, feed and recovery guidance | Source snapshots do not establish research availability by profession. |

Shared differences include native icon shapes, text metrics, button styling, card height, footer grouping and modal chrome. The inspector retains Watch controls, workspace shortcuts and the journal below the underlying records. Narrow, locked and retained layouts can omit graphics or truncate text. Exact visual parity remains open.

## Functional inventory and freeze

- F07.1 preserves candidate order and the existing Alternatives destination. The full view also supports local selection. Ranked actions, retained records and changes during inspection have less coverage than the pictured fixtures.
- F07.2 keeps toolbar pin, current view, workspace links, glossary, Logbook and Watch. The activity header adds local controls where space permits. No recent journal appears on the primary card.
- F07.3 uses existing records and measurements. No change to facts, Core, objectives, ranking, navigation, alerts, providers, data storage, audio, controls or version. No HTML runtime or new application dependency.
- Source review covered `crates/nexus-app/src/pages/dashboard.rs` (`preview_panel`, isolated debug detail capture), `dashboard/board.rs` (mixed `render`, isolated debug fixture selection, display rows, card controls and local inspection routing), and `dashboard/records/instruments.rs` (drawing and display formatting). The three synthetic cockpit overrides require an isolated debug run, the named fixture identity and an explicit fixture environment setting.
- Exercised reference state selection, row opening, full view, detail selection and Escape. Native detail captures use the debug inspector opener. End-to-end native row, pin, keyboard, workspace, warning-transition and live gameplay interactions remain unverified by these captures.
- Locked Windows development build and all nine launcher window checks passed. Four focused tests passed (dashboard_native_variants_and_multiline, environment_actual_activity_watch_and_loss_of_coverage, dashboard_warning_while_inspecting, mixed_candidate_identity_matches_selected_detail). The initial Watch-return failure exposed a missing pinned snapshot label. It was restored before the rerun.

Windows development SHA-256 `567B97E551730E3F1BD07D65C4C5A9CFE0B55E83B9BB56B47DC70827A069AE75`. Executable, launchers and synthetic profiles remain local.
