# Phase 06 · Active Objective

## Permanent behavioral requirement · CORE-REGRESSION-03

An active objective, an accepted mission, a historical mission and an observed journal activity have separate lifecycles. For F06-01 through F06-05, F06-07 and F06-09, apply the following rules to the Dashboard, its details and accessibility descriptions.

- A running objective with no nonterminal mission stays **Active**. Research and proposals are reviewable context. Neither constitutes acceptance.
- Keep accepted, executing, blocked and suspended plans linked to their actual destination even when the commander travels elsewhere. Commander and objective binding determine ownership. Location alone cannot create, replace or finish a plan.
- Identify completed work as history with its destination. When a card cannot fit the destination, defer the completion to the wrapping detail view and expose its full identity through the accessible name. Historical evidence and receipts remain available in objective records. Exclude them from current instructions, session mission accounting and observed gameplay progress.
- Distinguish observed or recorded activity from Praetorium acceptance. Mapping and landing do not satisfy a sampling step. A mapping-only plan may legitimately finish at mapping. Collection, analysis and settlement remain distinct.
- Retain guided creation, explicit approval and separate mission consent. Preserve this distinction after restart and when a proposal is available.

The previous captures below document earlier review checkpoints. A proposal now appears in the context line while the objective remains active. [CORE-REGRESSION-03 verification and Windows launcher](CORE-REGRESSION-03.md) supersede the earlier gameplay launcher. Owner gameplay verification remains pending.

Phase 06 is provisionally owner-accepted with manual verification deferred. See [CORE-REGRESSION-01](CORE-REGRESSION-01.md) for the subsequent live entry and approval correction. All earlier holds remain. The interactive candidate below remains at `7d2341d`.

Draft PR [#69](https://github.com/Shadowgar/Praetorium/pull/69) · alpha.16 · independent review pending. The interactive review correction starts at `2662e9f23119f8551f7bc1c3c847b8fa0b3ee4ee`. The containing commit identifies the corrected candidate. See the [seven interactive launchers and review steps](objective-review/README.md).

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
| S06-06 | Selection checked | The mixed-list interaction test checked the detail text for both ranked offers, an additional unranked evaluation and a rejected candidate. Conditional, unranked and rejected records keep the planner's reasons. Comparison adds no ranking. |
| S06-07 | Fixture and interaction checked | Accounting keeps receipts, goal progress, estimates and costs separate. The financial details action opens Session finances. |
| S06-08 | Bounded check | Lifecycle shows real tracking, changes, saved records and mission status. No simulated state controls. The interactive Paused and Completed fixtures open the saved record on the Dashboard while the active objective ID stays empty. |
| S06-09 | Bounded check | [Constrained comparison](objective-evidence/compact.png) and [light appearance](objective-evidence/native-decision-light.png). No new outer scroll. The empty card reserves its action separately at eight short heights. A 365 × 114 trade fixture wraps the stop and withholds handoff during journal processing. Compact buttons and fields depend on space. Board allocation and shared detail density remain open. |

## Functional parity

Local disposition — 9/11 verified in focused fixtures, 0 missing, 1 unverified (F06-08, full supporting destination coverage), 1 data-limited (F06-09, real lifecycle and offline recovery), 0 known functional deviations. [Dashboard dispatch](../../../../crates/nexus-app/src/app.rs), [ObjectiveUi](../../../../crates/nexus-app/src/pages/objectives.rs), [MissionView](../../../../crates/nexus-app/src/objectives/mission.rs) and the [outcome statement](../../../../crates/nexus-app/src/objectives/mission/outcome.rs) retain authority over identity, explicit review and attributed evidence.

| ID | Local result | Binding and limits |
|---|---|---|
| F06-01 | Tested | ObjectiveService supplies bound memory and access. The active ID resolves in that snapshot. Empty, stored and inaccessible records have separate actions. Create opens the existing editor. |
| F06-02 | Tested | Accepted guidance takes precedence. Blocked, suspended, historical and checklist paths remain distinct. A cached recommendation must match the display revision, active ID and draft. Pending or unavailable storage suppresses cached advice. |
| F06-03 | Tested | Native current_progress, source, observation time, estimate and criterion rules. Running arrival requires current coverage. Paused progress remains frozen. Unsupported values stay unknown. |
| F06-04 | Tested | The exact cached proposal is read under the current commander, evidence and snapshot revision. Review(id) selects the objective in Objectives. Only that workspace can revalidate the current proposal and obtain acceptance. |
| F06-05 | Tested with fixtures | Mission ID, revision, destination, timeline, evidence, collection and status come from Memory. Pending descriptions never count as verified milestones. Completion alone does not establish settlement. |
| F06-06 | Tested | The identity check found no mismatch. Selection compares existing ranked opportunities and bounded native candidate records identified by their original keys. Readiness and available timing, costs and limitations come from native evidence. No new planner, ranking or comparative-intent logic. |
| F06-07 | Tested with fixtures | Existing Vista and cartographic reward rows, attribution basis and commercial journal amounts retained. Trade purchase and gross sale stay separate. The existing outcome statement supplies covered expenses, time to finish or close and supported net rate. A verified 150 Cr sale over 30 minutes yields 300 Cr/h. Ambiguous attribution keeps the rate unknown. Collection-specific times and fuel remain in their original evidence lines. |
| F06-08 | Partial interaction coverage | Separate journal contract and Missions route retained. Review, Objectives, Watch and Finances exercised. The other supporting links and live game contracts were not each exercised end to end. |
| F06-09 | Source and fixture check | No new write, acceptance, provider request or activation action. Pin and layout selection do not select the objective. Replay records are isolated from owner storage. |
| F06-10 | Interaction checked | Enter, Escape, modal expansion and restore, tab changes, candidate selection, Watch round trip, focus restoration and financial dispatch exercised. The interactive replay retains the same proposal across frames. Revision and commander changes reset selection. |
| F06-11 | Focused regressions | Layout assertions count exactly one Objective across activity modes and existing thread and size fixtures. [Trade comparison](objective-evidence/states.png) records the short layout. Existing toolbar, System, Navigation and Environment checks included. |

## Original verification at `2662e9f`

The focused group passed 20 tests with Rust 1.100.0. Inspection after the first build exposed a summary that always marked duration, costs and net rate unavailable even when the receipt narrative could verify them. The correction shares those verified values. All nine affected and related checks passed before the corrective build. These groups overlap. Initial failures exposed pending milestone text being treated as execution and a ranked list omitting an evaluated mapping option. Both were corrected. The compact regression now matches the existing uppercase Navigation heading instead of a wrapped body sentence. Navigation rendering was unchanged.

```powershell
cargo +1.100.0 test --locked -p nexus-app -j 4 --bin Praetorium -- dashboard::records::objective::tests fixed_dashboard_editor_and_recommendation fixed_dashboard_mission_evidence fixed_dashboard_create_and_access fixed_dashboard_decision_sources fixed_dashboard_routes fixed_dashboard_keyboard_details fixed_dashboard_rendered_g1 dashboard_workspaces_and_all_layouts dashboard_native_variants_and_multiline environment_actual_activity track_and_table_select_the_same_record toolbar_record_transitions system_inspector_actions objective_mission_maps_without_checklist core0609_reconciles_only_covered_mission_rewards researched_trade_mission_verifies_markets objective_mission_compares_ties_tradeoffs
cargo +1.100.0 test --locked -p nexus-app -j 4 --bin Praetorium -- dashboard::records::objective::tests fixed_dashboard_routes dashboard_native_variants_and_multiline fixed_dashboard_create_and_access core0609_reconciles_only_covered_mission_rewards researched_trade_mission_verifies_markets researched_income_mission_reopens_and_reconciles_scoped_sale
cargo +1.100.0 build --locked -p nexus-app -j 4
```

The original alpha.16 Windows executable SHA-256 was `16CA82D6209857B9C8A36A4D4E03C9E39477DA4DCE0B2750173ED886D689E2E8`. The matched captures above document that revision. Its populated fixtures were screenshot-only. The correction reuses that visual evidence.

## Interactive review correction

Use [the seven launcher instructions](objective-review/README.md) in `D:/PraetoriumTest/R12-06/candidate/`. Each launcher opens the native Dashboard with a new test profile. The populated fixtures require a debug build, isolation, a journal override and the dedicated synthetic commander. The None case uses normal empty isolated storage. Populated Objectives views are read-only. The app never submits a fixture acceptance or saves the in-memory mission.

An interactive session must retain its proposal across frames. Regenerating a screenshot proposal every frame would cause the normal identity check to clear the selection. The [review fixture](../../../../crates/nexus-app/src/pages/dashboard/objective_review.rs) now caches the native proposal by display revision. The candidate comparison itself passed without changes. The test selects a rejected evaluation, a matched ranked offer, an unranked evaluation and a ranked offer without an evaluation. It verifies the right-hand detail text after every click.

Seven directly affected tests passed with Rust 1.100.0. The command below is the only development build for this correction. No screenshot matrix or unrelated suites were repeated.

```powershell
cargo +1.100.0 test --locked -p nexus-app -j 4 --bin Praetorium -- dashboard::records::objective::tests dashboard::objective_review::tests fixed_dashboard_create_and_access objective_checklist_click_is_targeted_and_read_only_disables_it
cargo +1.100.0 build --locked -p nexus-app -j 4
```

All seven Windows launchers passed. Each started the candidate executable in its own profile, opened a responsive native window, reported the expected state from the Dashboard card and closed cleanly. The states were No active objective, Active, Proposed, Accepted, Blocked, Paused and Completed. The check enabled info logging in the verification process. See `launcher-verification.txt` beside the installed executable. Interaction coverage comes from focused UI tests. Manual inspection of each window remains with the owner.

Candidate SHA-256 is `029B26BFB6B022B7DA81E28523DAD3DA36C571A96235EA91C03674FA163F9BAC`.

Interactive review of conditional states is required for subsequent phases. No new phase is authorized by this correction.

## Outstanding review

No live gameplay, real provider, full accessibility or exhaustive display matrix verification. Exact visual parity and acceptance remain for independent review and the owner. Phase 05 individual instruments are accepted. Overall composition remains explicitly unaccepted until Phase 11. Keep the compact coordinate source correction before integrated gameplay acceptance, evidence visibility in Phases 11–12, the unexplained Dashboard scrollbar, Navigation spare space and owner verification of waypoint selection and expansion, shared detail density, summary space, terminology and disappearing tabs. All prior S04/F04, F02/F03/F13 and other recorded holds in [Environment](ENVIRONMENT.md) and earlier inventories continue. Global toolbar and scenario selector proposals remain outside this change. No Phase 07, protected executable replacement, version change, merge or release.
