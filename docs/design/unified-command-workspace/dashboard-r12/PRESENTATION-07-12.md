# R12 · Consolidated visual review · 07–12

Draft PR #69 · Native Rust/egui · Development only · Owner visual disposition pending

**Current scope** · [10R approved](PHASE-10.md) · [11 composition approved](PHASE-11.md) · [12 refinements awaiting independent review and explicit owner approval](PHASE-12.md). Earlier consolidated evidence follows. Phase 06 gameplay remains open.

## Visual evidence

The comparisons use the approved HTML captures from 05 on the left and the native application on the right. Both use isolated examples. Compare composition, controls and reading order. Fixture values differ. The review-only HTML selector is cropped out. Each board is shown at half scale.

[Planning, travel and survey](completion-evidence/group-0.jpg) · [Sampling, trade and mining](completion-evidence/group-1.jpg) · [Combat, redemption and recovery](completion-evidence/group-2.jpg) · [Constrained conversation and warning](completion-evidence/conversation.png)

## Scope and boundaries

| Phase | Presentation delivered | Limits |
|---|---|---|
| 07 | Context-specific activity headings, evidence rows, arrival sequence, coverage and sample segments, demand and hold graphics, recorded encounters, receipts and recovery. Inspect rows and follow the workspace links. | Keeps existing order. Rate intervals require evidence unavailable from the current projection. Estimates and receipts remain distinct. |
| 08 | Condition, flight systems, loadout and evidence tabs. Vehicle context, retained readings, shield activation, half-pips and instrument labels. | No percentage for heat or shield strength. No readiness inference. Fleet and Engineering remain authoritative. |
| 09 | Anchored Watch, severity, next response, queue, evidence and priority policy. Acknowledged immediate conditions stay visible. | Existing source eligibility and actions only. Neutron delivery remains open under R4. |
| 10 | Multiline composer, scope, shortcuts and integrated shared thread. Full Ask, voice limits and cancellation retain existing paths. | No live provider calls, new attachment path or dictation. |
| 11 | Nine arrangements, central combat ship and conversation column, compact cards and bounded scrolling. | Layout follows the original activity model. Instrument review remains separate from integrated acceptance. |
| 12 | Preferences and pin explanations, terminology search, workspace icons, focus and constrained controls. | Existing preference schema and interaction deferral. Accessibility, DPI, motion and full navigation acceptance remain open. |

The shared shell, toolbar, system, route and environment reuse their approved renderers. Placement and available space change. The objective title now measures available width before showing its details link. The whole tile remains actionable. Phase 06 functionality remains deferred. Preserve CORE-REGRESSION-01/03, scoped 01–05 decisions and the [single defect register](RECOVERY.md#one-defect-register).

## Verification

The cumulative comparison starts at `1f263de` and includes governance through `dd3af80`. Implementation changes are confined to Dashboard presentation and its tests. Function comparisons preserved queue eligibility, primary priority, active objective and proposal selection, activity inference and retention, cockpit admission and condition values, guidance, IME handling and send validation. Existing acceptance, cancellation, acknowledgement and navigation actions remain in place.

Focused locked Windows tests used Rust 1.100.0, package `nexus-app`, binary `Praetorium`. Of 17 selected tests, 12 passed initially. Corrected the short quick-question menu, Watch selector ambiguity, objective header fit and persistence of tab selection in the keyboard harness. All five failures and two related layout checks passed on recheck. Geometry and native egui frames exercise the nine contexts with conversation open and closed. Reopen, consent presentation, Watch return and retained warning tests use existing fixtures. No broad matrix or live owner testing.

Visual inspection exposed a compact Watch limitation with simultaneous warnings. The final presentation lists each immediate condition and qualifies retained heat, power and shield readings. The final focused checks for warning access during inspection, multiline layouts and rendered boundaries passed, including all four cockpit warnings. Existing manifest warnings remain.

### Capture identity and outstanding differences

Both locked development builds used clean worktrees and isolated synthetic profiles. Full-size frames and logs are local under `D:/PraetoriumTest/R12-0712`. Reference frames came from `R12-05/candidate/screenshots`. The comparisons fit each capture to 900 × 450 after removing the HTML review strip. Native clients were 1440 × 760 at 125% and 1040 × 680 for the conversation. The smaller conversation is native-only.

| Revision | Evidence | Windows executable SHA-256 |
|---|---|---|
| `87e4f3edacdbe40d021f3507356933345311cfa0` | Initial visual review. Travel frame reused. | `775B3798B783EE23411C3B451FD1848A1D35C3F79479E649E10BF00292B4144B` |
| `a21f4ce9c8f26dd4cd6e9f38663cd594ec4a225b` | Other eight contexts and constrained combat conversation | `FD6C2C771379587E61AA71CFE5B21353F339E301184D434A6AC37EA0500A2EE9` |

Native rows, control placement, ship gauges, line wrapping and card heights differ from the simulated reference. Some summary text shortens to fit. Details retain the evidence. The travel fixture has no plotted itinerary. The docked example has no ranked opportunities. Review these as limited data states. The nine-context thread checks are rendered tests, not nine pairs of conversation screenshots. No claim of exact visual parity, live alert delivery, full accessibility, gameplay acceptance or stabilization. Stop for consolidated visual review.
