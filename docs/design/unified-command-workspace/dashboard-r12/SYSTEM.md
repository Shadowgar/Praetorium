# Dashboard R12 · Current System review

[Phase 03 preflight](https://github.com/Shadowgar/Praetorium/blob/aa664b8c53fb90001c9becd35dc1d9a7be306d16/docs/design/unified-command-workspace/dashboard-r12/STAGE03_PREFLIGHT.md) governs this checkpoint. [Approved public HTML](praetorium_dashboard_review12.html) is blob 7e32be619902f010f3cd668867c633325d8f56a2 at a93087595bd087e4220e8ffebb94e9acebbc1fc0. The candidate is the commit adding this report on draft PR #69, directly following accepted Phase 02 f32c6265e61d98f5116bbd04f853e70b26ddf0e4 and preserving Phase 01 c0d90ec1d5a2e2ab583812eba0c13eafc564ef57. The [dual-parity standard](../../../DUAL_PARITY_STANDARD.md) applies.

## Evidence

Dark theme, expanded sidebar, 125% Windows display scale, 100% app and browser zoom. The [three card pairs](system-evidence/compare-cards.png) show HTML on the left and the Windows binary on the right. The first two rows are 1440 × 760 inhabited and survey clients. The last is a constrained 1040 × 680 retained journal. Cards are cropped at their native size within the existing board allocation. The browser review strip is excluded from client measurements.

Inspector pairs show HTML above native at the same scale. Browser dialogs use the viewport directly. The surrounding instruments are outside Phase 03. Populated and closed synthetic journals run in isolated mode. Native values, warning state, counts and names come from those files. The debug screenshot selector only opens the specified inspector state and scroll position. Interaction tests use the normal controls.

| ID | HTML lines | Implementation and visual evidence |
|---|---|---|
| S03-01 | 21, 99, 101 | [Card](system-evidence/compare-cards.png) · View::card and Symbol::paint. Class tint, radial glow, dashed ring and ticks, scoped identity, facts, situation and coverage. |
| S03-02 | 51, 283, 290, 324, 331 | Same sheet and system_card_densities_and_keyboard. Existing board layout supplies the rectangle. Header Explore when space allows, full workspace links in details. |
| S03-03 | 21, 102, 212 | [Shared frame](system-evidence/compare-tab0.png) · records.rs and View::summary, inspect. 76-point symbol, identity, four coverage tiles, selected tab, terminology, Watch, expand and close. |
| S03-04 | 103 | [Overview](system-evidence/compare-tab0.png) · local, politics, directory and activity. One column at 800 points and below. |
| S03-05 | 21, 103–104, 232 | [Stars & bodies](system-evidence/compare-tab1.png) · [selected record and table](system-evidence/compare-selection.png) · [constrained](system-evidence/compare-tab1-small.png) · [scrolled](system-evidence/compare-selection-small.png). Catalog, selector and body_details use every recorded entry. |
| S03-06 | 103 | [Stations](system-evidence/compare-tab2.png) · directory and services. Partial directory, pads and verification. |
| S03-07 | 103 | [Factions & conflicts](system-evidence/compare-tab3.png) · factions. Journal participants, state and Powerplay. |
| S03-08 | 103 | [Signals & opportunities](system-evidence/compare-tab4.png) · activity and signals. The existing Current action opens Activity intelligence without accepting an objective. |
| S03-09 | 103, 232 | [Evidence](system-evidence/compare-tab5.png) · evidence, Selection and board.rs. Coverage, interpretation, keyboard, close and Watch return. |

## Functional inventory

Source paths refer to crates/nexus-app/src/pages/dashboard. The new view is records/system.rs. The parent dashboard.rs retains mapping_estimate and the separate Environment path.

| ID | Binding and verification |
|---|---|
| F03-01 | View::new checks live state, session, arrival, game closure, hyperspace, replay and nonzero system identity. system_scope_and_selection exercises mismatches and transitions. |
| F03-02 | Existing navigation::class_fuel_evidence with matched route entry or scanned primary. Tests distinguish the next hop from a current non-scoopable class and check a scoopable primary. |
| F03-03 | local, politics and factions retain positive population, secondary economy, Sol distance, controlling faction and power, influence, active, pending and recovering records and conflicts. |
| F03-04 | StationInfo matched by address and compatible system name. One station is a partial record. Pads and listed services remain separate from compatibility and availability. |
| F03-05 | Selection binds a system address and body ID. Selection persists across updates and expansion. Missing bodies rebind inside that catalog only. Conditions, scans, mappings, signals, genera, organic samples and rings stay attached to the selected body. |
| F03-06 | SystemScan::scanned_bodies and fss_body_count remain separate from catalog length. SystemScan::value, mapping_estimate, interesting and the highest supported positive increment retain existing calculations. The earned-bonus test covers mapping arithmetic. |
| F03-07 | Retained activity is qualified, FSS records keep names and timestamps, and community goals remain unqueried. No provider or mission permission changes. |
| F03-08 | fixed_dashboard_routes exercises Exploration, Exobiology, BGS, Market and Navigation dispatch. Recorded targets and route summaries remain separate from system class. No workspace identity, global layout or Environment renderer change. |
| F03-09 | system_inspector_actions, system_card_densities_and_keyboard, system_scope_and_selection and dashboard_warning_while_inspecting cover all six tabs, selected body, keyboard opening, expansion, disappearance, identity replacement and urgent Watch return. |
| F03-10 | fixed_dashboard_rendered_g1, fixed_dashboard_keyboard_details and toolbar_record_transitions cover constrained board bounds, keyboard navigation and the reused Phase 02 frame. Existing sidebar and toolbar evidence remains applicable. F13 screen-reader acceptance is deferred. |


## Candidate verification

| Inventory | Verified in scope | Missing | Unverified rows | Data-limited rows | Known material deviations |
|---|---:|---:|---:|---:|---:|
| Visual and interaction | 9 / 9 | 0 | 0 | 0 | 0 |
| Existing functionality | 10 / 10 | 0 | 0 | 7 | 0 |

These are implementation checks against the preflight, including source preservation, focused input tests and isolated rendering. Independent review and owner acceptance remain open. Data limits overlap the verified count. Verification covers the required fallback behavior where the model has partial data. They do not establish all possible journal combinations or live game operation.

- The existing board allocates different card widths by activity, especially the narrower recovery column. The constrained summary uses shorter labels to keep unknown scoopability visible. The reference and native survey card have different widths. The native full tile follows the specified 52-point symbol size, while the reference capture shows a smaller responsive graphic. Direct Explore remains in the header where space permits. Native Watch and destinations replace the prototype transition controls.
- The HTML selects its second example, 3 B. The native fixture selects its second entry, 2 A, because the scanned primary also appears. Five entries require a second selector row. The two constrained captures show actual overflow with the header and footer fixed. Additional native checks cover [680 × 600 light](system-evidence/native-tab0-light-narrow.png) and [1040 × 680 contrast](system-evidence/native-tab1-contrast-small.png).
- F03-01 through F03-07 have source limits. Replay uses an amber recorded qualifier. Closed replay with no class has a neutral star and unknown scoopability. Unconfirmed zero population, distance, biological or geological counts and landing status remain unverified. Station records cannot establish a census, actual pad compatibility or present service availability. Conflicts may be partial. Estimates do not establish payout. No gameplay, provider requests or uploads were used. F13 remains a separate integrated accessibility hold.
- The same nine focused tests passed before and after correcting the constrained card. The initial capture showed truncation of the unknown scoop status. The corrected card also uses the secondary economy and makes the summary Details action fit. Both locked development builds completed with existing manifest warnings. The final binary is the one used for review. No version change, merge, release or playable replacement.

```powershell
cargo +1.100.0 test --locked -p nexus-app -j 4 --bin Praetorium -- dashboard::records::system::tests fixed_dashboard_routes fixed_dashboard_mapping_preserves fixed_dashboard_keyboard_details fixed_dashboard_rendered_g1 dashboard_warning_while_inspecting toolbar_record_transitions
cargo +1.100.0 build --locked -p nexus-app -j 4
```

Local isolated review starts with `D:/PraetoriumTest/R12-03/candidate/Review.cmd`. Survey.cmd and Retained.cmd use the alternate journals. The candidate directory contains the executable, raw screenshots, build and test logs and the implementation commit receipt.

Windows alpha.16 development executable SHA-256 is `BB6AFF930730FE2E9E5EA9239A3DBF245D01D47EC1EB1336E4D271481D0F1FF2`.
