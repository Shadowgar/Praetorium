# Dashboard R12 · independent oversight requested

**Blocked on protected dependencies and open presentation checks.** No integrated acceptance. [Functional authorization requests and replay](BLOCKERS.md) · [Visual and interaction register](visual.csv) · [Functional register](functional.csv) · [Matched preferences comparison](preferences.jpg) · [Focused test output](routes.txt)

## Review identity

- Approved HTML and contract at a93087595bd087e4220e8ffebb94e9acebbc1fc0. The HTML is unchanged, SHA-256 75E32EA2E2EE6424AC35253554F2A382AABB2657D79DD87C79C51816FFCBE06C. Native source obligations include the fe76f6e source indexes, DESIGN-02A deltas and bf0ec42 inventory in [NATIVE](../NATIVE.md). The freeze comparison starts at 1f263de9a85aca74b8fe0d528a3c61366ef83de3.
- Prior scoped approval and remote draft PR #69 head checked 20 December 2026 at 15c6985da412c98e94551741dfb8abef598e07d3. Keep all earlier scoped decisions. No acceptance inferred for Phase 06 gameplay, integration or this subsequent change.
- Local review implementation **9c3f5e1bf86d657c9c15e6f3c66a108234fc736d**. Clean Windows Rust 1.100.0 optimized development build, review-only isolation, alpha.16. D:/PraetoriumTest/DualReview/Praetorium.exe SHA-256 **3DB187C5B14F9004A323F3A58F21C378B85FEC08C59FDEA68AAE8474E274C884**. No publication, replacement or version change. R7 remains open for consistent identification across other builds.
- Relative to the approved head, app.rs exchanges only the current appearance preference with the board. dashboard.rs provides an isolated debug capture opener. dashboard/board.rs changes display, guide return, reset and its tests. shell_tests.rs changes test fixtures and assertions only. No service, model, storage schema, provider, permissions, version or game action edits. The 14 historical Rust files since the freeze include earlier Core corrections and Ask integration. This change does not independently recertify those historical hunks.

## Counts and limits

These are exact counts of **indexed checks**, including historical source entries and separate cross-component tests. They are provisional as a product denominator. Consolidating equivalent obligations and tracing every conditional branch of the HTML and retained source spans to current native fields and actions remains outstanding. A line entry may contain several states, and a field can be subject to more than one contract. Do not report a percentage of unique product requirements from these totals.

| Register | Point | Total | Verified | Missing | Unverified | Data-limited | Deviating |
|---|---|---:|---:|---:|---:|---:|---:|
| Visual and interaction | Initial | 318 | 42 | 6 | 243 | 6 | 21 |
| Visual and interaction | Review | 318 | 46 | 3 | 243 | 6 | 20 |
| Functionality | Initial | 1192 | 54 | 5 | 1114 | 17 | 2 |
| Functionality | Review | 1192 | 83 | 3 | 1087 | 17 | 2 |

Run `python check.py` from this folder to validate IDs, source references, the four complete sets of literal source-index entries, gate and mode coverage, replay inputs, route identities and counts. This checks the records only. Each row has one status at each checkpoint. Missing means an absent path, deviating a demonstrated difference, data-limited insufficient authoritative inputs and unverified insufficient current evidence. Verified applies only to the bounded observation in that row. Prior stage totals are not additive. For example, System F03-01 through F03-07 retain their source limits even though the earlier sampled tests passed.

Reference paths start in [dashboard-r12](../). HTML numbers refer to the [approved reference](../praetorium_dashboard_review12.html). Evidence in this folder takes precedence for changed checks. Native paths start in crates/nexus-app/src, with board, records, monitor and facts below pages/dashboard. On unverified entries, native symbols and phase documents are investigation leads. The four alpha.14 indexes contribute 956 entries including 256 shell, 98 Dashboard, 187 Ask and 415 Objectives. Enclosing functions, formatter branches and dynamic actions remain binding even where the literal excerpt is short. The original 181 product requirements are a separate retained baseline. No item is closed or removed from it here.

The [REC register](../README.md#6-recommendation-register-all-earlier-review-findings-carried-forward) retains all 22 items. Visual rows cover the Dashboard portions of 01–03, 05, 11, 14, 15, 19 and 20. The remaining 04, 06–10, 12–13, 16–18 and 21–22 retain their explicit roadmap or feasibility status. Their existing supported actions still fall under functional retention. OBJ-UX-01–18 remain separate from the Dashboard summary. No P01–P12 or comparative-intent work advanced.

## Changed evidence

- **PREF-1/2/4/6 visual and PREF-1/2/3 functional.** [Reference left and native right](preferences.jpg), each 1800 × 950 pixels, 1440 × 760 usable points, 125%, dark, expanded, Travel, no favorites, automatic layout. The browser's 40-point selector allowance is split above and below the centered dialog. Browser and native both use about 1200 logical points of dialog width. The native header puts actions on the right, groups preferences in two columns and reports real activity and pending layout instead of simulation controls. A first capture showed the full favorites list overflowing the default view. Manage favorites now opens that list on demand. The header, Watch access and controls fit in the final default view. Hints enabled, reset, sidebar collapse, favorite mutation and guide return use native display state. PREF-3 and PREF-5 visual remain open for selector ordering, dialog height, spacing and control styling. The native replay has no active goal and reports offline coverage. It retains Watch. No browser storage or simulation switches were introduced.
- **RETURN rows.** The first empty-journal run reached setup on most routes and failed the later Preferences click. That result is excluded. The corrected child test applies Commander, LoadGame and Location to an isolated model and verifies the active system. At 1152 × 520 the actual shell searches, activates, draws, reopens search and returns for every distinct Page, checking a multiline unsent draft in both directions. It also exercises the 1440 × 760 preferences flow, reads the saved Appearance through eframe storage and restores the empty fixture for existing setup checks. This does not prove every specialist action, screen-reader output or physical input.
- **HOP-1–4.** See [journal results](BLOCKERS.md#isolated-replay-evidence). A [final candidate transit capture](final-transit.png) reproduces the unavailable arrival target and absent Watch warning at 1280 × 760. The preferences capture with a different viewport and screenshot opener shows different background arrival content. Do not treat it as evidence of route admission or use it to dismiss R5.
- **Verification.** On the exact implementation, `cargo test --locked --offline -j 6 -p nexus-app --bin Praetorium -- design07_navigation dashboard_preferences_reopen phase12_help_search_and_destination phase12_lock_live_transition_and_restore dashboard_warning_while_inspecting --nocapture` passed 5, failed 0, filtered 656. The child result is included once. The locked offline dev build succeeded with PRAETORIUM_REVIEW_ONLY=1 and profile debug info disabled. Existing warnings cover smallvec, workspace authors and LayoutPlan.watch. Historical [Phase 12 results](../phase-12/tests.txt) remain separate.

## Open decisions and acceptance gates

| Gate | Evidence still required |
|---|---|
| A1 | Complete item-by-item bindings and branch tests beyond 22 route returns. R6 still needs visual inspection of common headers, setup exceptions and long labels. |
| A2 | Integrated nine-context comparison including conversation, constrained DPI/theme, density and overflow. Review S02/S06 emblem, typography and footer, T01 extra controls, S04-04 spare space, S05-01 compact facts, S06-01 ledger placement, P08.01 ship density, P09.01/05 strip heights, P10.04/06/10/14 dialogs and toolbar, P12.05 guide and PREF-3/5. Preserve scoped approvals pending disposition. |
| A3 | One coherent replay through restart, pending activity, incoming warnings, focus, pin, lock and conversation. Check native assistive output, announcements, contrast and reduced motion. The individual tests do not establish the combined sequence. |
| A4 | Resolve [R1–R5, R8–R9 and missing Ask scope](BLOCKERS.md), distinguish remote failure from local loss and verify reward attribution, skipped legs, vehicle and stale-source transitions. |
| A5 | Separately authorized comparative intent, explicit creation, adequate local answer, bounded fallback, blocked consent and goal preservation. |
| A6 | Exact build available. Representative simultaneous game workload, CPU, GPU, memory and frame impact unmeasured. |
| A7 | Explicit owner session on the exact build through acceptance, two-hop warning, landing, sampling, restart, redemption and follow-on with degraded recovery. No automated substitute. |

All rows whose final status is other than verified remain open. Independent technical review and explicit owner acceptance are required. Do not merge, release or replace the protected playable.


The [ordinary application follow-up](ordinary/README.md) supersedes this checkpoint for launch instructions, repair authorization and current counts.
