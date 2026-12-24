# Dashboard dual-parity oversight · blocked

The owner accepted Phase 12 in scope at `15c6985da412c98e94551741dfb8abef598e07d3`. The gameplay and integrated gates are open. Preserve alpha.16, protected playable and storage, all 181 original requirements, prior scoped decisions, STR-14, DIFF, OBJ-UX and all REC obligations. PR #69 stays draft. No stabilization, roadmap advancement or release is authorized by this record.

## Separate authorization requested

The following changes cross the [functional freeze](../RECOVERY.md#functional-freeze). Approve or decline each scope independently. Under crates/nexus-app/src, paths starting with dashboard/ mean pages/dashboard/. No implementation of these repairs is included.

| Hold and affected checks | Mechanism and observed limit | Minimum correction and exit evidence |
|---|---|---|
| R1 · DASH-06/07, F06-04, D06.1.02, A4/A7 | app.rs reads ObjectiveUi::cached_guidance. pages/objectives.rs keys the preview by revision. The fixed_dashboard_editor_and_recommendation test demonstrates the empty and invalidated cache cases. The precise live invalidator remains unknown. | Trace revision changes first. Move refresh of the existing assessment to the shared objective service, independent of page visits. Prove cold startup, travel invalidation and recovery without repeated requests. |
| R2 · DASH-06/07, F06-06, D06.2.03, A1/A7 | dashboard/records/objective.rs Selection::inspect_candidate retains a key locally. review returns Review(objective ID) and app.rs calls select_for_review with only that ID. The candidate identity cannot survive this handoff. | Pass the existing candidate key plus scoped revision to validated preview. Require explicit acceptance and reject stale or substituted choices. Replay two similar candidates including a stale one. |
| R3 · F06-02/05/07, A4/A7 | CORE-REGRESSION-03 corrected Dashboard history. Cross-page reuse of prior completion has no confirmed remaining cause. | Inspect mission attribution across Objectives and Ask before authorizing any code change. Test unrelated goals, wrong targets, duplicates, partial settlement and restart. |
| R4 · DASH-09, P09.02, REC-14, A3/A4/A7 | nexus-model/src/state.rs 488–493 and star_class_alert produce a Normal Navigation event for class N. dashboard/board.rs queue reads monitor warnings and local conditions, with no navigation event input. Speech and history have separate consumers. See [09 trace](../PHASE-09.md#r4--deferred-functional-defect). | Authorize one scoped warning identity feeding Watch from the existing event. Define priority, cancellation, arrival expiry, deduplication and acknowledgement. Verify a single warning with detail open, one history entry and one speech event, including interruption and replay. |
| R5 · DASH-04/05/07, D07.1.02, F04-07, A4/A7 | dashboard/facts.rs intelligence Travel uses only route_remaining().first(). The distinct jumping_to() and FSDTarget facts in nexus-model/src/state.rs are absent from this arrival branch. Route exhaustion does not prove arrival. Live clearing sequence remains unconfirmed. | Expose separate route, target, in-transit and confirmed-arrival facts with source and freshness, retaining mission identity through transit. Replay final leg, reroute, wrong arrival, cancellation and duplicate arrival. |
| R8 · P07.01, D07.1.01, ACT-1, A4 | objectives/plan.rs PlanProposal and dashboard/records/instruments.rs Instrument::populate expose selected estimates and mapping gains without like-for-like lower and upper net hourly rates. | Validate authoritative bounds, costs, time basis, units and eligibility before comparative ranking. Verify mixed and absent evidence remains unranked. |
| R9 · P07.05, ACT-5, A4 | dashboard/facts.rs local_market admits a matched local file. No equivalent comparable remote buyer set with time, access and journey inputs reaches the instrument. | Establish authorized quote coverage and freshness before a multi-buyer comparison. Test stale, inaccessible and missing quotes. No provider expansion implied. |
| ASK-SNAPSHOT · P10.05, D10.2.02, R12-4, A1/A3/A5 | pages/dashboard.rs context_records is read-only. Action::Ask carries text. app.rs resolves active objective or General at submission. Full Ask has no selected record payload either. | Authorize a typed, consent-checked immutable selection attached to the draft and turn. Revalidate scope on send, retry and commander change. Test cancellation, revoked access, no disclosure and budget preservation. No dictation or new provider permission. |

**Other evidence limits.** Preserve the [nine activity constraints](../PHASE-07R.md) including absent survey tasks, species identification from signals, refinery bins, combat linkage, conditional bonuses and service coverage. The existing ship monitor exposes overheat and shield activation flags. They cannot establish heat percentage, shield strength, capacitor charge or module integrity. Keep these unknown. Additional telemetry requires an authorized source and scope review. A5 comparative intent and answer adequacy remain with the separately held Core milestone. No new root cause inferred from a UI symptom.

## Isolated replay evidence

The clean Phase 12 development executable at `91d8d42bba8736b94565edda3ae3cf99d2c447fb` was rehashed as `b5c3cdb65dc47bd1124fa25e3969d7f6634eb82940d649f0f29383c04151a0b8`. The approval commit changed no crates. This replay precedes the preferences correction and tests unaffected journal and board paths.

Use [synthetic journal](replay.jsonl) as Journal.2026-12-10T180000.01.log and [companion](NavRoute.json) in disposable fixture directories. Replay prefixes through each event below in separate processes with fresh welcomed homes, UI scale 1, isolated, muted, Dashboard, 1280 × 760 logical, 125% DPI, dark expanded rail. No warning or Ask overrides. Route remained unknown on replay. This does not establish live companion admission, mission retention, speech, history delivery or timing.

| Check | Last event | Observed native result |
|---|---|---|
| HOP-1 | [FSDTarget](hop1.png) | Survey Waypoint, 1 jump, 15 ly, 16 t. Target recorded without a plotted route. |
| HOP-2 | [StartJump N](hop2.png) | Hyperspace, last observed Survey Waypoint. No increment. Arrival target unverified. No neutron warning on Watch. |
| HOP-3 | [FSDJump](hop3.png) | Final Survey System, 2 jumps, 30 ly, 15 t, supercruise. |
| HOP-4 | All three | Journal not live remains the sole Watch entry. No false all-clear. |

R4 and R5 remain open. The offline trace demonstrates the displayed conditions. The source paths above explain why the missing information cannot be restored by rearranging the cards.


The [ordinary application follow-up](ordinary/README.md) supersedes this checkpoint for launch instructions, repair authorization and current counts.
