# Phase 11 · Adaptive Dashboard composition

[Draft PR #69](https://github.com/Shadowgar/Praetorium/pull/69) · Phase 11 received scoped independent technical acceptance and explicit owner approval at `efcb7c713a27b1621b693821324cc85c5cb03d2f`. [Phase 10R owner approval](PHASE-10.md) applies at 851d80885f7f33229b7a0c2f8f3c64e9406b2fb2.

**Implementation** `27b2501f2eded95e4cfe8335102ab130a70e9427`

**Praetorium.exe SHA-256** `1757282badbf44626e5287de03c5fddb921b39a9723df5ecac030cdd9d69a5c6`

## Reproduce the review

Open `D:\PraetoriumTest\Parity11\Candidate\index.html` on Windows. Select a comparison for the original resolution. Run the corresponding numbered CMD to interact with the isolated, muted development build. The HTML selector is available in the linked original file. Compare Watch, the three stacks and the composer. Open a card, return, open and hide Conversation, then resize with a draft. The scripted exchange does not require a provider.

The left side is the approved HTML. The right side is the native client. At 125% Windows scaling, 1440 × 900 HTML gives a 1440 × 860 client after excluding the 40 px prototype selector. Pair 07 uses the owner's 1920 × 1080 physical display, a 1536 × 864 logical client with a 1536 × 904 reference. Pairs 11–13 use 1280 × 800 HTML and a 1280 × 760 client. Both sides have equal pixel dimensions in every pair.

## Composition and evidence

I inspected `layout11Plans`, `layout11Apply`, `r12Card`, the grid and conversation media rules and the rendered card sizes. The reference fits content by compacting and promoting summaries within each column. Its desktop tracks use 1 / 1.55 / 1.05, Combat uses 1 / 1.42 / 1.18, and the short layout uses 1 / 1.43 / 1.03 or 1 / 1.48 / 1 for conversation. At 850 px including the selector it changes several stacks. Below desktop widths it switches to two columns and then one.

Native layout now subtracts gutters before sizing the tracks, uses 8 or 6 point gaps and 5 point short conversation row gaps, and chooses the desktop height tier independently of draft growth. The toolbar and Watch share a fixed top reservation. Cards use bounded heights, measured objective text and the existing activity record count. Shorter static ship rows reserve room for Evidence and prioritize drive and mass lock. The compact and expanded readings use the same existing sources.

| Pair | Matched composition | Remaining visual deviation or data limit |
|---|---|---|
| [01 Planning](phase-11/01.jpg) | Facilities between System and Navigation, objective above comparison | Two recorded alternatives and retained ship make shorter stacks. Native progress expands the objective. |
| [02 Travel](phase-11/02.jpg) | Route over arrival checklist, objective left, ship over flight environment | Replay has two jumps and retained fuel. The checklist and route use less text than the example. |
| [03 Survey](phase-11/03.jpg) | Survey priorities above objective and environment above ship | Three candidate bodies. No plotted route in this journal. |
| [04 Sampling](phase-11/04.jpg) | Biological collection with sample markers and retained ship | No active goal or route. The left and middle stacks finish earlier. |
| [05 Trade](phase-11/05.jpg) | Cargo and market decision with station access on the right | One local market snapshot. No multi-buyer research, plotted route or accepted goal. |
| [06 Mining](phase-11/06.jpg) | Cargo segments and inventory above objective, ring above ship | Recorded refinery limits and absent objective make the center shorter. |
| [07 Combat](phase-11/07.jpg) | Center ship, fractional pips, flags, warning band and right combat records | Short create-objective card. Native shows two urgent entries and more encounter records. |
| [08 Redemption](phase-11/08.jpg) | Settlement above objective, facilities below route, full docked ship | Different receipt and holdings. Empty objective leaves space below. |
| [09 Recovery](phase-11/09.jpg) | Objective above research coverage, retained ship, no environment | No blocked objective in replay. Unknown coverage and a shorter center stack. |
| [10 Conversation](phase-11/10.jpg) | Center transcript, contextual side stacks, accessible Watch and Ask | Scripted reply and evidence actions differ. |
| [11 Short Survey](phase-11/11.jpg) | Environment below activity and objective above ship | More retained evidence, abbreviated objective and shorter Navigation. |
| [12 Multiline](phase-11/12.jpg) | Composer grows upward with local overflow, route stays centered | No accepted goal in this isolated draft example. |
| [13 Short conversation](phase-11/13.jpg) | Center conversation and six contextual cards | Native preserves more System fields and uses different side-card heights than HTML mini cards. |

## Remaining findings

- **Remaining visual deviation** · Native typography, separators, button treatment, Watch labels, activity actions and evidence footers differ. Native uses measured limits and the approved instrument tiers instead of the browser's repeated DOM fitting passes. Some short headings truncate with ellipses. Empty goal and navigation states leave visible space above Ask.
- **Blocked by unavailable structured data** · Absent routes, goals, remote buyers, coverage, current ship signals and heat or shield percentages cannot be filled from demonstration text. The existing 07R2 journals, route and market files, objective previews, R4 ship examples and Phase 10 scripted Ask states are isolated. Pair 12 uses the review commander ID on a copy of Travel to activate the existing draft and cruise fixtures.
- **Deferred functional dependency** · Phase 06 gameplay acceptance and R1–R9 remain open, including [R4 neutron warning admission](PHASE-09.md#r4--deferred-functional-defect). No changes to alerts, provider paths, telemetry, navigation, gameplay or persistence.
- **Unverified** · Other DPI settings, live gameplay, arbitrary long records, every resize transition, and visual equivalence below the desktop breakpoint. The narrow native fallback keeps a bounded board. The HTML permits taller reflow below 1101 px. No claim of complete parity.

### Shared shell

The shared header retains native account, balance and service wording and an overflow menu. The rail has different row spacing and a scrollable lower destination list. At constrained height the last destinations require rail scrolling. These are separate from Dashboard page scrolling. The shell, 22 destinations, Galaxy Map, HUD & Cockpit and other pages were left intact. Recent journal remains outside the primary board.

### Scope and checks

`board.rs` also binds objective data, pin state and application actions. Edits are confined to layout, the toolbar reservation, card bounds and tests. `monitor/presentation.rs` still consumes existing switch and readiness data. Only the compact summary rendering changed. No release, merge, production profile use or Phase 12 work.

Rust 1.100.0, locked incremental Windows dev build of nexus-app, Praetorium binary, review-only isolation enabled. Nine focused tests passed on the implementation revision. The filters were dashboard_composition_tracks, dashboard_workspaces_and_all_layouts, dashboard_native_variants_and_multiline, fixed_dashboard_g1_boundaries, fixed_dashboard_rendered_g1, ask10_shared_interactions, watch_queue_interactions, ship_review_interactions and activity_review_interactions. These cover geometry, 22 distinct workspace IDs, overlapping rectangles, multiline input, conversation restoration, Watch actions and detail navigation. The rendered test checks text bounds at six sizes. No broader acceptance matrix was repeated.

The first rendered check exposed missing compact ship readings at 705 × 409. A two-row fallback now carries shield state, fuel, hull and cargo. The test recognizes the approved full and compact Watch and shield labels. A second run found a hard-clipped Combat annotation at 920 × 514. The pair renderer in records/instruments.rs now measures the right label, ellipsizes it when necessary and offers its full text on hover. The regression passed after both changes. The changes to dashboard.rs are confined to the test.

I inspected all 13 matched pairs. The launchers were checked for fixture paths, isolation and sizing. Native screenshots used the corresponding command arguments plus the screenshot driver. No visible whole-board scrolling or overlapping controls in those captures. Windows window decorations can reduce the available area when launching interactively. The subsequent scoped approval is recorded above. The placement correction belongs to Phase 12.
