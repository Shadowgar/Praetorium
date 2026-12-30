# Stage 05 · Contextual Environment

Draft PR [#69](https://github.com/Shadowgar/Praetorium/pull/69) · alpha.16 · independent review and owner acceptance pending. Implementation parent `e4d25eb4e96d4f05953759efa5e223b3974ff964`. The containing commit identifies the candidate. See the [pinned preflight](https://github.com/Shadowgar/Praetorium/blob/42957bd0c614531143b8cc1ac84283a6d3142906/docs/design/unified-command-workspace/dashboard-r12/STAGE05_PREFLIGHT.md) and [approved design](praetorium_dashboard_review12.html#L114-L127), HTML blob `7e32be619902f010f3cd668867c633325d8f56a2`.

## Visual and interaction parity

All eight activities have native and HTML captures. These compare hierarchy and behavior using different records. They do not establish pixel identity or live coverage. Native layout uses the existing Dashboard rectangles.

| ID | Local result | Evidence and limits |
|---|---|---|
| S05-01 | Implemented with compact variation | Icon, heading, subject, tag, fact pairs and source. Narrow cards shorten Environment details to Details. At very low heights the instrument prioritizes the first pair and moves remaining information to details. |
| S05-02 | Fixture checked | [Docked, redemption and trade](environment-evidence/facilities.png) distinguish reported services, market file and unverified destination. |
| S05-03 | Fixture checked | [Flight, survey and sampling](environment-evidence/local.png) separate target, candidate and surface. The additional sampling pair appears when height permits. |
| S05-04 | Fixture checked | [Mining and combat](environment-evidence/local.png) show ring evidence and local encounter limits. Combat uses the existing synthetic warning preview. |
| S05-05 | Fixture checked | [Degraded](environment-evidence/degraded.png) drops the support card and releases its allocation. An open record loses its local facts when coverage ends. |
| S05-06 | Fixture and interaction checked | [Standard and constrained windows](environment-evidence/details.png) use the shared frame with summary, local records, relevance and evidence. Two columns stack when narrow. Additional records and links can require internal scrolling. See F05-09. |
| S05-07 | Interaction checked | Full system overview and Activity intelligence change record sections. Workspace buttons emit native page actions. Exploration exercised directly. |
| S05-08 | Bounded check | Windows egui fixtures cover replay at 230 × 82 in all seven light accents, including separate prior and undated scan cases.  [Light detail](environment-evidence/native-detail-light.png) and dark captures checked visually. No new outer scroll container. Full size, DPI, theme and contrast coverage remains open. |

## Functional parity

| ID | Local result | Evidence and limits |
|---|---|---|
| F05-01 | Scope tests and replay | Actual activity drives the view under pin and layout lock. Session, arrival, system and coverage gate local facts. Degraded overrides stale danger. Selection and scroll scope include the visit and subject. Live transitions unverified. |
| F05-02 | Fixture and scope tests | Dock, station, market identity and timestamps checked. Type, reported services and pad counts retained. The native pad model cannot separate omitted counts from zero, so zero displays as ? and fit stays unverified. |
| F05-03 | Fixture and scope tests | Local target distance requires a matching destination. Signal records remain accessible. Recorded FSD target and jump destination are separate. No traffic or hazard inference. |
| F05-04 | Fixture and scope tests | Body identity, class, atmosphere, gravity, temperature, scan time and rings retained. Earlier scans qualified. Coordinates come from matching Status, touchdown or sample evidence. Unbound location coordinates are withheld. Suit and terrain remain unverified. |
| F05-05 | Fixture and scope tests | Mining requires a matching site and visit. Composition, reserves, mapped signals and prospect contents remain distinct. No yield prediction. |
| F05-06 | Synthetic only | Scoped Status legal evidence, matching site and dated faction evidence. Target and authority presence remain unknown without supporting records. Watch retains urgent warnings. No live encounter tested. |
| F05-07 | Fixture and scope tests | Service access is separate from proceeds, cargo and prices. No destination pad guarantee or inferred sale. |
| F05-08 | Interaction and source check | Location & survey records preserves supporting readings. System links open overview, bodies, factions and signals with scoped body selection. Existing faction and signal tables retain their native interaction model. Exploration, Exobiology, BGS, Market, Navigation and applicable activity destinations use real pages. Individual workspace destinations beyond Exploration were not all clicked. |
| F05-09 | Interaction tests | Rendered controls exercised for open, expand, restore, close, System tabs, intelligence and Exploration dispatch. Board tests cover keyboard, focus, Watch return and loss of coverage. No user data or provider policy changes. |
| F05-10 | Focused regressions | Existing context, board, route selection, toolbar and System tests passed. No new provider requests or global classifier changes. Reuse [Shell](SHELL.md), [Toolbar](TOOLBAR.md), [System](SYSTEM.md) and [Navigation](NAVIGATION.md) evidence for unchanged scopes. |

## Reproduction

Windows development build with Rust 1.100.0, existing target cache, locked dependencies. Fourteen focused tests passed. The first capture exposed clipped longitude and journal tokens in mining. After correcting those and tightening sampling scope, six affected tests passed again and one corrective development build produced the review executable. Existing workspace manifest warnings remain.

```powershell
cargo +1.100.0 test --locked -p nexus-app -j 4 --bin Praetorium -- dashboard::records::environment::tests environment_actual_activity dashboard_context_evidence fixed_dashboard_routes fixed_dashboard_keyboard_details dashboard_warning_while_inspecting dashboard_native_variants_and_multiline system_inspector_actions toolbar_record_transitions track_and_table_select_the_same_record
cargo +1.100.0 build --locked -p nexus-app -j 4
```

Run `D:/PraetoriumTest/R12-05/candidate/Review.cmd` for isolated docked replay. Sibling launchers cover Trade, Redeem, Travel, Survey, Sample, Mining and Degraded. Combat is a screenshot fixture. Raw captures in `screenshots` use 1440×760 and 1040×680 logical sizes, expanded sidebar, 125% display scale. The HTML comparison uses its own approved scenario values.

`Praetorium.exe` SHA-256 · `0BA12D4E3E53CFAB04941586E3172090B9ADAA6B6D8565CA32EE84E834EEE551`

## Carried review holds

Keep all prior independent S04/F04 and F02/F03/F13 holds. Navigation waypoint selection and expand/restore still await owner verification. The observed nonfunctional Dashboard scrollbar remains an integration issue with cause undetermined. Navigation spare space (S04-04) stays with Phase 11. Density, summary space, terminology placement and disappearing tabs during detail scrolling stay with integration and Phase 12. Retain the three Navigation layouts and previously observed detail scrolling with fixed header and footer. No changes to the protected playable, version or release state. Stop here for independent review and owner acceptance.
