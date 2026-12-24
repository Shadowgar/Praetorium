# Phase 12 · Dashboard presentation review

[Draft PR #69](https://github.com/Shadowgar/Praetorium/pull/69) · alpha.16 · Native Rust/egui · Scoped independent technical acceptance and explicit owner approval at `15c6985da412c98e94551741dfb8abef598e07d3`. [Integrated review remains blocked](dual/README.md).

[Phase 11](PHASE-11.md) received scoped independent technical acceptance and explicit owner approval at `efcb7c713a27b1621b693821324cc85c5cb03d2f`. Earlier scoped decisions stand. [Recovery register](RECOVERY.md#one-defect-register) remains authoritative. Phase 06 gameplay, R1–R9 including R4 neutron warning admission, and integrated acceptance remain open. All 181 requirements, deferrals and roadmap holds remain in force.

**Implementation** `91d8d42bba8736b94565edda3ae3cf99d2c447fb` · clean working tree at build

**Praetorium.exe SHA-256** `b5c3cdb65dc47bd1124fa25e3969d7f6634eb82940d649f0f29383c04151a0b8`

## Eight refinements

The audit uses [Section 4](README.md), the approved HTML, [consolidated review](PRESENTATION-07-12.md), [source inventory](NATIVE.md), [Dashboard](../parity/DASHBOARD.md), [shell](../parity/SHELL.md), [Ask](../parity/ASK.md) and [Objectives](../parity/OBJECTIVES.md). Results below cover the scoped checks only.

| Refinement | Native path, change and evidence |
|---|---|
| 1 · Personalization | `board::Preferences` stores optional placement measurements alongside the existing lock and independent pin. The app still detects changed preferences and uses `Settings::save` and `read_display`. Old lock-only profiles seed measurements on first display. The child-process reopen check covers the lock, pin, favorites, About, hints and contrast. Missing and malformed display preferences default safely. Reset clears display state, retained presentation and the rail override request while preserving the tested unrelated speech setting. Rail collapse uses the separate Appearance store and its serialization test. |
| 2 · Independent pin | `board::render` retains the selected instrument with the recorded journal time and system. Compact cards now signal retained content even if the normal source row cannot fit. Current opens current evidence. Unpin follows the activity again. After restart only the choice persists, with recorded data when a previous snapshot is unavailable. No stored observation is restored as a new live sample. |
| 3 · Space and placement | Previously only the mode survived locking and the fit pass was bypassed. `Placement::compose` now uses the same fit before and after lock. It keeps the stack order, environment slot and sizing inputs for system, objective, activity, route and ship. Viewport, Watch, composer and thread geometry remain responsive. Narrow fallbacks and all four detail levels remain available. Unlock recomputes from the current frame. |
| 4 · Conversation | The existing bounded thread and shared Ask history remain. The multiline editor now retains both selection endpoints when other Dashboard controls take focus. The regression first reproduced the selection collapsing from 2–9 to 9–9. It checks both endpoints and draft after conversation, resize and return in degraded context. Compact combat, pending conversation, paste, IME and duplicate Enter use existing fixtures. |
| 5 · Beginner assistance | `glossary` covers the reference topics including FSS/DSS, boost, first footfall, proceeds, heat and acknowledgement. Search includes workspace names. Activity help opens a relevant query and lets the reader return to the inspected record. General help clears the filter and focuses search. Optional hints remain local. No P12 learning system. |
| 6 · Navigation | All 22 labels and icons checked for uniqueness, Page IDs round-tripped. Favorites, directory aliases, saved shell preferences and representative Fleet, Engineering, Objectives, guide and Ask paths exercised. Shared directory owns Ctrl+K. Full destination-by-destination return, screen reader names and all shell exceptions remain unverified. |
| 7 · Transitions | A noncritical activity change during interaction now defers the sizing inputs along with the arrangement. Inspection retains the selected instrument. Watch still reads the current frame before composition. Tests change coverage during inspection and inject low fuel while inspecting. R4 admission is outside these tests. |
| 8 · Accessibility | Stable activity focus ID across title changes and compact/full variants. Keyboard tests cover Tab, Enter, Page Up/Down, Escape, focus return and AccessKit labels. The ship test now uses Condition Monitor and Open Fleet after the Phase 08 redesign. Alt+H and Alt+D bindings inspected. Contrast uses existing shell colors, focus outlines and textual warning labels. No new movement. No verified Windows reduced-motion or high-contrast synchronization, Narrator/UI Automation traversal, live announcements, exhaustive contrast ratios or multi-DPI certification. |

For the default dark shell on panel #151A20, calculated sRGB contrast is 14.19:1 for text and 12.54:1 for focus. Enhanced contrast raises muted text from 7.74:1 to 10.84:1 and control outlines from 1.68:1 to 3.60:1. The ordinary outline falls below 3:1 when used alone. These token samples do not certify every rendered control or theme.

## Verification and freeze

Rust 1.100.0 on Windows, incremental locked offline dev build of `nexus-app`, binary `Praetorium`, with `PRAETORIUM_REVIEW_ONLY` set. Existing manifest warnings for smallvec and authors. The dev build also reports an unused LayoutPlan.watch field. Geometry tests read that field. The renderer uses the same watch_bounds function before fitting the cards. See [focused results](phase-12/tests.txt). No release build or profile migration.

The lock regression clicks the actual controls, compares the ordered section and rectangle vector consumed by rendering, changes system and objective availability, loses environment coverage, pins and unpins, inspects Current, opens conversation, resizes, restores and unlocks. Watch and draft anchors, six-size rendering and nine-mode geometry have separate checks. The initial test needed the existing arrival fixture to admit Environment. The keyboard test had obsolete ship labels.

Relative to Phase 11 the only Rust edits under `crates/nexus-app/src/pages/` are `dashboard/board.rs` (placement, help, retained wording, display reset, interaction and tests), `dashboard.rs` (card ID, composer selection and keyboard test) and `dashboard/records/instruments.rs` (focus ID). Reviewed the mixed-file hunks against the [freeze](RECOVERY.md#functional-freeze). The cumulative comparison against `1f263de9a85aca74b8fe0d528a3c61366ef83de3` includes preceding Ask, shell integration, review guard and instrument work. Phase 12 leaves those earlier paths intact. No changes to Core, planning, recommendations, telemetry interpretation, inference, Watch eligibility, provider calls, game controls, journal processing, workspace IDs, manifests or version.

## Review package

Open `D:\PraetoriumTest\Parity12\Candidate\index.html` and use the numbered CMD launchers. They set isolated homes and fixture journals and start muted. The HTML is comparison material only. The left half of each pair shows the approved example with its 40-point selector removed. The right half shows the native client at 125% Windows scaling. All five interactive argument sets started and closed cleanly on a private Windows desktop with disposable copies of the fixture homes. The executable and build output hashes match. Content, identities and observations differ. Review the images at full size.

| Matched pair | Review findings |
|---|---|
| [01 Adaptive Combat](phase-12/01.jpg) and [02 Locked Combat](phase-12/02.jpg) | 1536 × 864 logical. Native 02 reopens an older Combat lock without measurements. The saved result seeded 03 and 05. Compare the edges of all six cards with 01. The prototype has a populated objective. Native reports no active objective and provides more space for encounter evidence. The control switches to Unlock. |
| [03 Degraded, Combat locked and pinned](phase-12/03.jpg) | Same client size. Current and Unpin remain available. The reference removes Environment and refits the columns. To honor the explicit lock correction, native keeps that slot and shows unverified local conditions. The locked layout can leave unused space with sparse records. Recovery uses a new process, so it shows recorded evidence rather than an in-memory encounter. |
| [04 Shield help](phase-12/04.jpg) | Run 04 and click Explain terms on the Combat card. HTML matches “Shield” and native preselects “Shields”. The native modal keeps the urgent Watch link and offers Fleet navigation. It has different geometry and shortcut text. |
| [05 Compact locked conversation](phase-12/05.jpg) | 1280 × 760 logical. The independently scrolling center thread and bottom composer remain separate from ship, Environment and Watch. The fixture answer is scripted. The column heights and number of alerts differ. Hide the conversation to restore the board. |

## Limits

The fixture journals, simulated cockpit readings and in-process state changes do not establish real-time gameplay behavior. The locked board preserves placement at fixed available space. Draft growth, conversation and viewport breakpoints may still resize or omit cards. A lock taken without Environment does not add that card when coverage returns. Unlock to refit. Prior native shell spacing, narrow fallback and scrolling differences remain. The glossary is concise and English-only. No claim of complete parity, OS assistive technology certification or integrated acceptance.

Unverified cases include live commander changes, physical-device input, monitor changes, arbitrary long translations and records, attachment continuity, exhaustive workspace return paths and real alert timing. Shield strength, heat percentage, unsupported net-rate ranges and comparable remote buyer evidence remain unavailable. No new sources or inferred readings. Stabilization, EDMC_BOXSEARCH, roadmap work, release and merge remain outside this review.
