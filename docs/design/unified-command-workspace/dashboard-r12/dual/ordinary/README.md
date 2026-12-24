# Dashboard R12 · ordinary Windows application

For the 21 December correction see [PROD-RECOVERY-01 and Windows build identity](../../RECOVERY.md). The evidence and receipt below remain tied to the preceding candidate.

**Incomplete.** PR #69 remains draft. Phase 12 approval at `15c6985da412c98e94551741dfb8abef598e07d3` remains scoped. Neither integrated technical acceptance nor owner gameplay acceptance is recorded. No version change, release publication, deployment or migration.

## Identity and reproduction

- Implementation `c85b1f624ff5070db518f93d38bb2f8b9e391cb6`, native Rust/egui, 0.1.0-alpha.16. The [release receipt](release.json) identifies the clean source, Rust toolchain, product version, file size and SHA-256. The documentation commit above the implementation changes no application files.
- Build with `tools/build-release.ps1` in a clean checkout. The standard Windows build runs Cargo with the locked release profile and packages the resulting executable. This checkout uses the existing Cargo cache without a machine-specific installation destination. Run the packaged Praetorium.exe normally without arguments. Configuration, journal discovery, authentication, integrations, uploads, AI budget and consent follow the existing application settings.
- The earlier preflight [blocker report](../BLOCKERS.md) describes the baseline, before repair authorization. Historical images and isolated test results remain historical. No owner verification path requires a special profile or executable.
- [Final test selection](tests.txt) covers 146 distinct passing tests, zero failures and 517 filtered tests. The child navigation run counts once. The initial broader run exposed an outdated constrained route test. It now keeps the actual board state across frames, checks the no-ship state, opens the existing controls and verifies destination identities. The earlier compile mismatch in the Ask test was corrected to supply an objective ID with its title. The final selection contains both regressions. Cargo warned about the workspace smallvec entry, workspace authors and the unused LayoutPlan.watch field in Release.

## Registers

[Visual and interaction](visual.csv) · [Functional capabilities](functional.csv) · [Reproduction script](reconcile.py) · [Historical census](../README.md)

| Inventory | Point | Total | Verified | Missing | Unverified | Data-limited | Deviating |
|---|---|---:|---:|---:|---:|---:|---:|
| Visual and interaction | Start | 318 | 46 | 3 | 243 | 6 | 20 |
| Visual and interaction | Current | 318 | 63 | 0 | 233 | 6 | 16 |
| Functional by surface | Start | 1192 | 83 | 3 | 1087 | 17 | 2 |
| Functional by surface | Current | 1192 | 90 | 0 | 1085 | 17 | 0 |
| Functional shared bindings | Start | 1124 | 83 | 3 | 1019 | 17 | 2 |
| Functional shared bindings | Current | 1124 | 89 | 0 | 1018 | 17 | 0 |

These are counts of indexed obligations. No claim of a complete product denominator. Compare against the previous report's final column. Every original ID remains present. The canonical binding column groups 68 overlapping references only where the historic file, revision, line, description and enclosing operation agree. A shared binding passes only if both surface checks pass. The 956 source entries were traced to nonempty lines in ten original Rust files using Git. An unchanged block supplies a current locator, never an automatic pass. Undecomposed compound entries, conditional branches and broad native mappings still require review. The original 181 specialist requirements remain separate and unchanged.

Run `python dual/check.py` and `python dual/ordinary/reconcile.py` from dashboard-r12 with the application history available. The latter regenerates both CSVs and prints both counts. Filter final values other than verified to obtain the outstanding IDs. Scope text preserves baseline observations, including defects since touched. Source and native columns give the reference or relevant function. Paths for records, monitor, facts and board are relative to crates/nexus-app/src/pages/dashboard. Test names and direct observations appear under evidence or gap. A lead on an open row is partial evidence.

Nineteen new visual/interaction passes concern behavior such as actual selection, navigation or composer input. S04-01 and S06-03 were reopened because transit content and the alternatives dialog changed. Eight new functional passes include two shell paths, retry, four integration checks and the build receipt. HOP-4 was reopened because the Watch queue changed. Newly implemented paths formerly classified as missing still require validation. Zero rows classified missing does not establish completeness.

## Functional evidence and limits

| Scope | What changed and what the tests exercised | Still open |
|---|---|---|
| R1 | ObjectiveService owns the revision-bound assessment. fixed_dashboard_editor_and_recommendation exercises reuse, invalidation, refresh and exact choice recovery. | Cold start and changing gameplay evidence without visiting a specialist workspace, refresh timing and workload. |
| R2 | Alternatives forwards the unique choice into a validated preview. Existing confirmation remains explicit. Mixed candidate, reorder/removal, stale key and mission boundary tests exercise the individual steps. | End-to-end native selection and acceptance with two similar opportunities and intervening evidence changes. |
| R3 | Destination evidence excludes transit. Inactive or replayed observations cannot advance a step. Historical mission status is identified separately. Tests cover wrong evidence, pause, restart, replacement, distinct reward cases and settlement. | Live cross-workspace attribution through the entire new goal and follow-on. |
| R4 | StartJump supplies the neutron condition and a high-priority speech event. The board tracks the commander, session and leg. Duplicate start, route clear, shutdown, duplicate arrival and stale start were exercised. Watch interactions also verify unresolved acknowledgement and detail return. | Actual audible delivery, one history entry, visual timing and interruption with a running game. A speech payload does not prove playback. |
| R5 | The pending jump survives route exhaustion, with no arrival credit until FSDJump. The test confirms zero then one jump. | Live reroute, wrong arrival and retained mission destination across both instruments. |
| R6 | The directory test enters and returns from all 22 workspaces with a multiline draft. | Header and sidebar consistency, long labels and setup exceptions. |
| R7 | Standard package receipt, source identity and file hash. | Delivery identity only. |
| R8 | The planner exposes supported hourly bounds. Gross estimates and trade margins have different bases. Mixed rates do not drive comparative ranking. The settlement test separately verifies 150 Cr and 300 Cr/h when evidence covers costs, plus unknown rates when it does not. | Prospective net hourly bounds require comparable elapsed time and operating costs. Neither gross receipts nor margins satisfy that requirement. |
| R9 | Existing market search supplies current reported buyers. Checked gross uses the lesser of held and demanded tonnes. The two-market case covers 80 of 100 tonnes at the higher price and all 100 at the other buyer. Stale and future evidence are excluded. Combined-scale tests retain local rows. | Reported access is conditional. Confirm live freshness, pad and access changes, journey time, costs and unpriced goods. |
| ASK-SNAPSHOT | Both composers attach copied journal records. Tests cover attach/remove, frozen system answer, stale objective refusal, retry with an occupied draft and clearing. A selected record cannot enter ordinary remote model history. | Verify compound and ambiguous questions, immutable scope after transitions, selected-context fallback, consent and provider behavior. |
| A5 | Comparative income questions bypass draft creation. The reported contraction and variants keep the active goal in both entry points with one fallback callback when estimates are insufficient. Proposal permission is withheld for comparisons. Explicit income creation still produces a reviewable offer. | One callback is not a completed provider request. Check eligible local comparison, real consent, budget refusal and bounded provider results. |

## Visual evidence and acceptance gates

The approved HTML remains the design reference. [Preferences](../preferences.jpg), [Watch](../../PHASE-09.md), [Ask](../../PHASE-10.md) and [layout evidence](../../PHASE-11.md) are prior comparisons. No matched native captures were acquired on this revision. Desktop control could not connect and no running Elite Dangerous process was observed. The prior approval does not dispose of these visual differences.

- A1 remains open for individual source branches and unverified workspace actions.
- A2 requires matched Windows captures for all nine contexts, conversation variants, DPI, themes and constraints. The 16 known differences concern S02/S06/T01 shell controls and branding, S04-04 route space, S05-01 environment density, S06-01 ledger placement, P08.01 ship density, P09.01/05 strip height, P10.04/06/10/14 Ask dialogs and controls, P12.05 guide, PREF-5 spacing and GLOBAL-11 styling. PREF-3 label ordering was changed and awaits comparison.
- A3 requires continuous interaction through restart, lock, pin, focus, interrupted details and conversation, plus physical assistive output, contrast and motion checks.
- A4 and A5 have the open functional checks in the table. Degraded local data and authorized remote failures need separate observations.
- A6 lacks simultaneous game CPU, GPU, memory and frame impact measurements.
- A7 requires the owner session. Start the ordinary application and game, check alternatives before visiting Objectives, compare and explicitly accept one mission. Travel two legs including a neutron jump where appropriate, inspect Watch and arrival, then land, sample, restart, redeem and check follow-on guidance. Check an unsent multiline draft across workspace returns. Record any unavailable evidence without changing permissions to manufacture a pass.

Keep the draft open for independent technical review and explicit owner acceptance.
