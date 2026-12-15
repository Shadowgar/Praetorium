# Phase 06 · Active Objective

Draft PR [#69](https://github.com/Shadowgar/Praetorium/pull/69) · alpha.16 · independent review pending. The containing commit is the review head. Its parent is `6e9243f22b200af6b798f7084f57286549a31a6a`.

[Phase 06 preflight](https://github.com/Shadowgar/Praetorium/blob/b97ed6ec6bad3056c3b5a4e9b74b35cc3db138fa/docs/design/unified-command-workspace/dashboard-r12/STAGE06_PREFLIGHT.md) · [Approved R12 HTML](praetorium_dashboard_review12.html#L129-L149) · HTML blob `7e32be619902f010f3cd668867c633325d8f56a2`.

## Visual and interaction parity

Local disposition against HTML lines 138–149 and the pinned inventory — 7/9 verified in the sampled scope, 0 missing, 1 unverified (S06-09, broader sizing and accessibility), 0 data-limited, 1 deviation (S06-01, condensed layout and spacing). This is a review submission. The whole-board layout remains outside acceptance. Native bindings are in [objective.rs](../../../../crates/nexus-app/src/pages/dashboard/records/objective.rs) under card, inspect, plan, alternatives, results and lifecycle. [Board](../../../../crates/nexus-app/src/pages/dashboard/board.rs) owns the single tile, opener and Watch return.

The left side of each pair shows the R12 demonstration. The right side shows Windows replay. The reference and native records differ. Geometry follows each implementation's existing board. Captures use 125% display scale, expanded sidebar and 100% app scale. Card pairs use 1440×960 logical windows and 1440×760 for Trade. Detail pairs use 1440×760 and 1040×680.

| ID | Local result | Evidence and limits |
|---|---|---|
| S06-01 | Implemented, sampled | [Proposed, accepted, blocked and Trade](objective-evidence/states.png). Goal, criterion, state, context, next action, reasons, buttons, progress, ledger and source. Short tiles prioritize the decision and move secondary readings to details. Long targets can ellipsize. The taller native Trade card shows the ledger where the HTML reduces the card to a summary. Native desired height for a populated goal increased within the existing allocation limits. |
| S06-02 | Fixture and access tests | [Running goal and no goal](objective-evidence/access.png). Create and Choose depend on editable storage. Loading, unbound, unavailable and read-only access have distinct explanations. One Objective tile in each tested layout. The reported duplicate did not reproduce. The Ask context toggle is separate from the Objective tile. Its original cause remains unconfirmed. |
| S06-03 | Interaction checked | [Decision, plan and comparison](objective-evidence/decisions.png) and [results and lifecycle](objective-evidence/results.png). Shared header, summary, five tabs, wrapping controls, internal overflow, Watch and focus return. With no selection, access and lifecycle replace inactive tabs. |
| S06-04 | Fixture checked | Decision shows source, supporting reason, target, goal constraints and commander. Activity, Navigation, Ship and Connections links use existing sections. |
| S06-05 | Fixture and interaction checked | Plan distinguishes a proposal awaiting consent, accepted steps, retained history, the saved checklist and recovery. Milestone evidence stays with each step. |
| S06-06 | Selection checked | Candidate details follow the selected native offer or evaluation. Conditional, unranked and rejected records keep the planner's reasons. Comparison adds no ranking. |
| S06-07 | Fixture and interaction checked | Accounting keeps receipts, goal progress, estimates and costs separate. The financial details action opens Session finances. |
| S06-08 | Bounded check | Lifecycle shows real tracking, changes, saved records and mission status. No simulated state controls. Paused or completed records can be reviewed without selecting them as active. |
| S06-09 | Bounded check | [Constrained comparison](objective-evidence/compact.png) and [light appearance](objective-evidence/native-decision-light.png). No new outer scroll. Compact buttons and fields depend on space. Board allocation and shared detail density remain open. |

## Functional parity

Local disposition — 9/11 verified in focused fixtures, 0 missing, 1 unverified (F06-08, full supporting destination coverage), 1 data-limited (F06-09, real lifecycle and offline recovery), 0 known functional deviations. [Dashboard dispatch](../../../../crates/nexus-app/src/app.rs), [ObjectiveUi](../../../../crates/nexus-app/src/pages/objectives.rs), [MissionView](../../../../crates/nexus-app/src/objectives/mission.rs) and the [outcome statement](../../../../crates/nexus-app/src/objectives/mission/outcome.rs) retain authority over identity, explicit review and attributed evidence.

| ID | Local result | Binding and limits |
|---|---|---|
| F06-01 | Tested | ObjectiveService supplies bound memory and access. The active ID resolves in that snapshot. Empty, stored and inaccessible records have separate actions. Create opens the existing editor. |
| F06-02 | Tested | Accepted guidance takes precedence. Blocked, suspended, historical and checklist paths remain distinct. A cached recommendation must match the display revision, active ID and draft. Pending or unavailable storage suppresses cached advice. |
| F06-03 | Tested | Native current_progress, source, observation time, estimate and criterion rules. Running arrival requires current coverage. Paused progress remains frozen. Unsupported values stay unknown. |
| F06-04 | Tested | The exact cached proposal is read under the current commander, evidence and snapshot revision. Review(id) selects the objective in Objectives. Only that workspace can revalidate the current proposal and obtain acceptance. |
| F06-05 | Tested with fixtures | Mission ID, revision, destination, timeline, evidence, collection and status come from Memory. Pending descriptions never count as verified milestones. Completion alone does not establish settlement. |
| F06-06 | Tested | Selection compares existing ranked opportunities and bounded native candidate records identified by their original keys. Readiness and available timing, costs and limitations come from native evidence. No new planner, ranking or comparative-intent logic. |
| F06-07 | Tested with fixtures | Existing Vista and cartographic reward rows, attribution basis and commercial journal amounts retained. Trade purchase and gross sale stay separate. The existing outcome statement supplies covered expenses, time to finish or close and supported net rate. A verified 150 Cr sale over 30 minutes yields 300 Cr/h. Ambiguous attribution keeps the rate unknown. Collection-specific times and fuel remain in their original evidence lines. |
| F06-08 | Partial interaction coverage | Separate journal contract and Missions route retained. Review, Objectives, Watch and Finances exercised. The other supporting links and live game contracts were not each exercised end to end. |
| F06-09 | Source and fixture check | No new write, acceptance, provider request or activation action. Pin and layout selection do not select the objective. Replay records are isolated from owner storage. |
| F06-10 | Interaction checked | Enter, Escape, modal expansion and restore, tab changes, candidate selection, Watch round trip, focus restoration and financial dispatch exercised. Revision and commander changes reset selection. |
| F06-11 | Focused regressions | Layout assertions count exactly one Objective across activity modes and existing thread and size fixtures. [Trade comparison](objective-evidence/states.png) records the short layout. Existing toolbar, System, Navigation and Environment checks included. |

## Verification and review

The focused group passed 20 tests with Rust 1.100.0. Inspection after the first build exposed a summary that always marked duration, costs and net rate unavailable even when the receipt narrative could verify them. The correction shares those verified values. All nine affected and related checks passed before the corrective build. These groups overlap. Initial failures exposed pending milestone text being treated as execution and a ranked list omitting an evaluated mapping option. Both were corrected. The compact regression now matches the existing uppercase Navigation heading instead of a wrapped body sentence. Navigation rendering was unchanged.

```powershell
cargo +1.100.0 test --locked -p nexus-app -j 4 --bin Praetorium -- dashboard::records::objective::tests fixed_dashboard_editor_and_recommendation fixed_dashboard_mission_evidence fixed_dashboard_create_and_access fixed_dashboard_decision_sources fixed_dashboard_routes fixed_dashboard_keyboard_details fixed_dashboard_rendered_g1 dashboard_workspaces_and_all_layouts dashboard_native_variants_and_multiline environment_actual_activity track_and_table_select_the_same_record toolbar_record_transitions system_inspector_actions objective_mission_maps_without_checklist core0609_reconciles_only_covered_mission_rewards researched_trade_mission_verifies_markets objective_mission_compares_ties_tradeoffs
cargo +1.100.0 test --locked -p nexus-app -j 4 --bin Praetorium -- dashboard::records::objective::tests fixed_dashboard_routes dashboard_native_variants_and_multiline fixed_dashboard_create_and_access core0609_reconciles_only_covered_mission_rewards researched_trade_mission_verifies_markets researched_income_mission_reopens_and_reconciles_scoped_sale
cargo +1.100.0 build --locked -p nexus-app -j 4
```

Windows development build · `0.1.0-alpha.16`. Existing manifest warnings remain. Run `D:/PraetoriumTest/R12-06/candidate/Review.cmd` for interactive isolated replay. Trade and Travel launchers use separate synthetic journal folders. The review profile starts without a preactivated mission. The proposed, active, accepted and blocked captures use debug-only in-memory records during isolated screenshots. The proposal uses the existing planner over synthetic journal observations for an undocked ship with a scanner. The first mismatched commander fixture produced no proposal. The matching synthetic FID restored research without relaxing that guard. Docked coverage alone required verification. Accepted and blocked states reuse the native mission test fixture. No acceptance request was submitted. The 13 native captures, HTML comparisons, executable and verification logs are in the review installation.

Executable SHA-256 · `16CA82D6209857B9C8A36A4D4E03C9E39477DA4DCE0B2750173ED886D689E2E8`

## Outstanding review

No live gameplay, real provider, full accessibility or exhaustive display matrix verification. Exact visual parity and acceptance remain for independent review and the owner. Phase 05 individual instruments are accepted. Overall composition remains explicitly unaccepted until Phase 11. Keep the compact coordinate source correction before integrated gameplay acceptance, evidence visibility in Phases 11–12, the unexplained Dashboard scrollbar, Navigation spare space and owner verification of waypoint selection and expansion, shared detail density, summary space, terminology and disappearing tabs. All prior S04/F04, F02/F03/F13 and other recorded holds in [Environment](ENVIRONMENT.md) and earlier inventories continue. Global toolbar and scenario selector proposals remain outside this change. No Phase 07, protected executable replacement, version change, merge or release.
