# DESIGN-02A page parity reconciliation

[R6 changed-item evidence and exceptions](design-02a-r6/README.md) extends the existing inventory. The earlier alpha.15 technical decision stands. Responsive visual approval remains open.

Pinned alpha.14 source inventory: fe76f6efac9a2bb06d1cc9a853518498a0929fdc. Integrated implementation base: 8e5433a09ef8f7217aff6ab4ef0889ed898bc5ae. Each linked inventory item supplies its baseline trigger and visibility. The source comparison covers the implementation and the alpha.14 inventories. Runtime outcomes below identify the rendered state or tested effect.

See the [DESIGN-02A-R2 review](design-02a-recovery-r2/README.md) for the latest Dashboard and Shell reconciliation and native evidence. The [DESIGN-02A-R review](design-02a-recovery/README.md) records the preceding visual checkpoint.

## Alpha.15 technical closure evidence

The owner approved Dashboard, provisionally locked Sidebar, Ask and Objectives, and accepted Settings, Accounts & Sync and the shared presentation foundation for this checkpoint. The historical sections below record their original findings. The 6,249-entry inventory and prior captures remain the baseline.

| Check | Evidence and current disposition |
| --- | --- |
| Navigation and focus | Reused the 22-destination render smoke and the two short-viewport search checks for wrap, reveal and Enter activation. The overseer resolved the keyboard-search P2. At the R5 Windows Debug build, typing Accounts and using Down and Enter opened Accounts & Sync from Settings. Full keyboard traversal and assistive technology remain open. |
| Appearance and existing actions | Reused the 11 passed R5 checks for theme preferences, Settings section focus and jumps, credential persistence and mocked Frontier actions. A disposable-profile restart restored the Light theme chosen in the native UI. The Accounts route displayed the isolated Frontier guard. Provider requests, live synchronization and service-permission effects remain open. |
| Ask and Objectives | A native Shift+Enter created a two-line draft. The same draft appeared from Ask in the compact Objectives Conversation tab and survived resizing to the wide split view. Reused the scope/Stop harness and the saved mission-scroll regression. IME, live cancellation, prolonged sessions and full independent scroll interaction remain open. |
| Evidence, information and rewards | Reused the 21 passed R4 checks for native presentation, recommendations, observed and attributed rewards and preservation of the original controls and evidence. The accepted, blocked and settled cases below exercise the actual renderer with synthetic journal and objective data. Conditional Dashboard and specialist branches remain subject to their original acceptance gates. |
| Local media staging | The playable staging path installs both approved PNGs and their unchanged attribution and provenance notice alongside the executable. A disposable fixture verified fresh install, identical repeat, and replacement of a stale file, with both catalogue SHA-256 values and the notice matching the source. Standalone Release execution remains a build acceptance check. |

### Journal mission captures

| State | Observable result |
| --- | --- |
| [Accepted and in progress](design-02a-closure/mission-accepted.png) | The existing collecting fixture binds to Replay Pilot and the original journal directory. Travel, scan and mapping are verified. Sampling is current. |
| [Blocked by journal coverage](design-02a-closure/mission-blocked.png) | The copied collecting fixture binds to the copied journal directory. The replacement file identity breaks recorded coverage. The timeline marks sampling as blocked and advises checking coverage and recovery choices. |
| [Settled and attributed](design-02a-closure/mission-settled.png) | The existing redeemed fixture binds to its original journal directory. The observed Vista receipt attributes 67,709,100 Cr to the objective. The observed cartographic batch has unknown objective attribution, and held value is unavailable. |

The fixture uses the saved V3 objective store and its state marker, the corresponding commander FID and the correct canonical journal source. Captures use an isolated synthetic profile. The settled view uses reduced UI zoom to fit the reward table and reconciliation together. Broader accessibility, mixed-DPI, protected live service behavior and ordinary gameplay acceptance remain open.

## Shell

[Baseline item inventory](parity/SHELL.md). All 6 indexed source files match the integrated base byte for byte.

Registry and shortcuts remain in the sidebar and existing route handlers. Application status, commands and popovers remain in the toolbar. Compare reachability, current route, keyboard and actual command effects at expanded and rail widths.

| Baseline span | Native placement and visibility | Before implementation | After implementation |
| --- | --- | --- | --- |
| Page registry — [pages/mod.rs, lines 1–123](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/mod.rs#L1-L123) | Expanded groups, rail shortcuts and flyouts, and narrow Navigation drawer | Source matched | Registry unchanged, including 22 routes |
| Sidebar, contextual toolbar, notices, dispatch, toasts, header/account shortcuts and application frame — [app.rs, lines 493–1315](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/app.rs#L493-L1315) | Sidebar plus wrapped status toolbar | Source matched | Route dispatch and action branches retained. Responsive access unverified |
| Toolbar and commander widget, heading subtitles and application frame — [app.rs, lines 1360–1835](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/app.rs#L1360-L1835) | Toolbar and sidebar commander footer with account popup | Source matched | Original action targets retained. Keyboard and short-window behavior unverified |
| Startup and no-journal Welcome — [pages/welcome.rs, lines 1–72](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/welcome.rs#L1-L72) | Existing Welcome and journal setup | Source matched | Only palette calls changed in Welcome |
| Application notices and actions — [notices.rs, lines 1–159](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/notices.rs#L1-L159) | Existing inline alerts and popovers | Source matched | Only palette calls changed in notices |
| Support reminder and existing update paths — [support.rs, lines 1–404](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/support.rs#L1-L404) | Existing startup and About controls | Source matched | Only palette calls changed in support renderer |
| Update banner, release notes/window, sidebar indicator and About controls — [update.rs, lines 462–723](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/update.rs#L462-L723) | Existing banner, sidebar status and About | Source matched | Only palette calls changed in updater |

## Dashboard

[Baseline item inventory](parity/DASHBOARD.md). All 1 indexed source files match the integrated base byte for byte.

Keep all seven section renderers and their conditional fields in the Dashboard content area. Compare identical journal fixtures for the seven sections, chart, tooltips, and missing or stale values. Verify new links by their resulting destination.

| Baseline span | Native placement and visibility | Before implementation | After implementation |
| --- | --- | --- | --- |
| Current dashboard, all seven baseline sections and conditional fields — [pages/dashboard.rs, lines 1–328](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/dashboard.rs#L1-L328) | Objective and ship first, contextual Ask, session and location, then commander, system, holdings and activity | Source matched | All seven renderers remain on Dashboard. The initial native captures show objective, ship, Ask, and the start of session and location. Lower sections need item-by-item runtime review. |

## Settings

[Baseline item inventory](parity/SETTINGS.md). All 5 indexed source files match the integrated base byte for byte.

Keep every existing group, control and conditional on Settings with same-page section jumps. Test each persistence/effect handler and protected guard with disposable data. Compare control visibility before and after.

| Baseline span | Native placement and visibility | Before implementation | After implementation |
| --- | --- | --- | --- |
| Application settings, About, Core, voice, screenshot, folder and overlay controls — [pages/settings.rs, lines 1–735](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/settings.rs#L1-L735) | Wide side index or compact section picker, appearance controls and preview above existing Settings groups | Source matched | Control handlers retained. Section jumps and dependent switches unverified |
| Journal/setup and Settings wrapper, save or reinitialize effective behavior — [app.rs, lines 1128–1233](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/app.rs#L1128-L1233) | Existing journal setup card and Settings scroll area | Source matched | Existing Settings effect and restart branches retained |
| Existing embedded provider setup and usage settings — [pages/ask.rs, lines 86–342](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/ask.rs#L86-L342) | Original Ask setup and application usage surfaces with additional Settings shortcut | Source matched | Provider readiness, budget and usage logic retained. Interaction unverified |
| Local folder fields and picker — [folders.rs, lines 1–218](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/folders.rs#L1-L218) | Existing folder fields and dialogs | Source matched | Only palette calls changed in folder helpers |
| Update controls retained on About — [update.rs, lines 671–736](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/update.rs#L671-L736) | Existing Settings About | Source matched | Only palette calls changed in updater |

## Accounts

[Baseline item inventory](parity/ACCOUNTS.md). All 3 indexed source files match the integrated base byte for byte.

Keep Frontier and service sections in the existing dedicated scrollable page, with each handler and disclosure retained. Verify synthetic connected, signed-out and stale records, consent boundaries and effective action states.

| Baseline span | Native placement and visibility | Before implementation | After implementation |
| --- | --- | --- | --- |
| EDDN, EDAstro, EDGalaxyData, EDSM, Inara, consent, keys and status — [pages/accounts.rs, lines 1–338](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/accounts.rs#L1-L338) | Profile and sharing summary, Frontier card, and existing service disclosures | Source matched | Disclosure state, consent, and status handlers retained. Runtime effects unverified |
| Dedicated Frontier account and record renderers — [frontier/ui.rs, lines 1–273](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/frontier/ui.rs#L1-L273) | Frontier card on Accounts & Sync | Source matched | Only palette calls changed in Frontier renderer |
| Accounts wrapper and effective service actions — [app.rs, lines 1091–1127](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/app.rs#L1091-L1127) | Existing dedicated route and in-page service application | Source matched | Service application, receive and check conditions retained |

## DESIGN-02A-R5 Settings and Accounts & Sync

The owner accepted the R4 intelligent presentation foundation at `9ad8cd1ad9413797338edb90a124489842c72345` and provisionally locked Ask and Objectives. The [Settings inventory](parity/SETTINGS.md) and [Accounts inventory](parity/ACCOUNTS.md) remain the source baselines. This reconciliation covers the affected presentation and entry points.

| Existing surface | R5 location and behavior |
| --- | --- |
| Theme, accent, navigation, window preferences | Appearance keeps System, Dark, Light, all seven accents with Orange as default, and Automatic, Expanded and Collapsed sidebar choices. The adjacent preview uses effective theme tokens. Application-settings save status and retry use the existing save path. Appearance uses the existing window-preference store. |
| AI config and session usage | Settings adds an in-page entry to the provider form used by Ask. It keeps model and endpoint validation, saved/readable/missing key state, masked input, removal and rebinding, function-calling and OpenAI consent, budgets, token rates and the existing busy-state gates. Session usage and source sharing are labeled with their effective scope. Ask retains its original setup and controls. |
| Cognitive Core, voice, accessibility, HUD and overlay | The scope checks for memory sharing and proactive advice are unchanged. Speech engine, voice, priority, rate, volume, preview and banner duration keep their handlers. Text and control scale, keyboard shortcuts and overlay controls stay in Settings. Bindings and HUD shortcuts still open their original workspaces. |
| Exploration, journal, game, support and diagnostics | Existing thresholds and Follow my flight, journal phases/errors/path/stats, folders, screenshots, local agents, version, attribution, updates, data folder and support controls are retained. Existing isolated, platform and save guards still apply. |
| Frontier account and records | The current authentication or operation appears beside automatic sync status and scoped retrieval times. Endpoint disclosures retain directory availability, profile/fleet, market, shipyard and carrier fields. Stale, incomplete, unavailable, empty and failed observations have distinct text. Journal endpoint advertising remains in the directory. |
| Frontier protected operations and services | Connect, Cancel, Reconnect, Disconnect and optional Sync now retain their current gates and handlers. EDDN, EDAstro, EDGalaxyData, EDSM and Inara retain reception, preferences, pause, consent, masked credentials, status, warnings and Inara check/snapshot controls on Accounts & Sync. |

### Native evidence and mockup comparison

| View | Native evidence |
| --- | --- |
| Approved Appearance target | [Light mockup](design-01s/previews/settings.png) · [SVG source](design-01s/mockups/settings.svg) |
| Appearance in light and dark | [Light Settings](design-02a-recovery-r5/settings-light.png) · [Dark Settings](design-02a-recovery-r5/settings-dark.png) |
| Provider, model and permissions | [Settings provider form](design-02a-recovery-r5/settings-provider.png) |
| Compact section selection | [Narrow Settings](design-02a-recovery-r5/settings-narrow.png) |
| Frontier connection and endpoint availability | [Synthetic connected preview](design-02a-recovery-r5/accounts-frontier.png) · [Unavailable in isolation](design-02a-recovery-r5/accounts-unavailable.png) |

The light native screenshot matches the target’s three-column order, title hierarchy and appearance preview. It fits the seven swatches in one row at the captured width and retains Automatic sidebar mode. The shorter preview shows an illustrative progress state, and the application save line appears directly below the panel. The index includes the existing journal, game and workspace shortcuts. At 900 × 930 the section picker precedes a vertical flow. The Frontier captures show an isolated unavailable state and a labeled synthetic connected state with available, stale and incomplete endpoint records. Provider and account traffic was disabled.

The locked Windows Debug build passed with Rust `1.100.0`. All 11 selected tests passed. They cover keyboard activation and the section anchor, system theme and preference round-trip, protected credential persistence, support reminder controls, endpoint state classification, Frontier snapshot scope and identity, mocked automatic retrieval, cancellation and disconnection. Wider live interaction and OS accessibility checks remain open.

### Product quality and acceptance

| Dimension | Evidence and remaining work |
| --- | --- |
| Visual quality | Compare both native appearances and the narrow view with the approved composition. Independent visual review and owner disposition remain open. |
| Intelligence | Profile, connection, record availability, retrieval and freshness use the existing journal and Frontier status. The connected screenshot uses labeled synthetic observations with the real record renderer. |
| Functionality | In-page section jumps, existing Settings effects and credential/consent handlers are retained. Live account operations and provider use remain subject to existing acceptance. |
| Accuracy | Retrieval and successful checks have separate labels. Each endpoint keeps its evidence and source-time qualifiers. |
| Performance | UI uses existing snapshots and widgets without adding a sync job or a request. No sustained-session benchmark was run. |
| Usability | Narrow picker, keyboard focus, effective statuses and save feedback have representative evidence. Screen reader, mixed-DPI and full pointer/keyboard coverage remain open. |

The checkpoint is for independent oversight and owner visual acceptance. Hosted exact-head Windows verification, owner gameplay and public-release gates remain open.

## DESIGN-02A-R3 changed-item reconciliation

Apply this section to the Ask and Objectives entries below, which record the
earlier checkpoint. The [Ask](parity/ASK.md) and [Objectives](parity/OBJECTIVES.md)
inventories remain the baseline.

| Affected baseline items | Current placement and behavior |
| --- | --- |
| Ask empty session and all eight suggested questions | The original four local prompts and four conditional model prompts remain in Ask. The existing readiness and text-only predicates control the model prompts. |
| Ask provider, model, settings, capabilities, route and objective offers | The top toolbar identifies the current session and provider mode. Model tooltip, new session, capabilities, setup, usage, route confirmation and objective approval keep their existing entry points. |
| Both transcripts and composers | Both pages render the shared session, with per-pane transcript scroll, one in-memory draft, and visible scope. Multiline input, Jump to latest, copy feedback and follow-ups supplement the existing Send, Stop, edit-and-retry, expanded budget, sources and usage details. |
| Objectives selection, status, author, numeric progress and next action | The selector and creation action remain above the content. Status, author and assessed progress share the heading with next action at wide widths. The original Progress disclosure retains criteria, conditions, detailed evidence, freshness and refresh guidance. |
| Objectives mission and checklist | Typed accepted mission steps show verified, current, pending or blocked status. Activities and evidence retains the original journal detail. The commander checklist retains targeted checkboxes and read-only behavior. |
| Objectives rewards, alternatives and prerequisites | Rewards keep the original outcome and cost detail alongside the available typed Vista evidence. Commander inventory estimates and observed sales carry explicit scope. Alternatives retain evidence, prerequisites, and the original preview and acceptance controls. |
| Objectives editor, lifecycle and journal mission | The original editor, offer receipts, notes, history, storage notices and lifecycle actions remain in the Mission content. The tracked game mission comes from the journal and can open Missions. |
| Objectives conversation | Wide mode opens the existing resizable conversation by default and retains Hide/Show. Narrow mode uses Mission and Conversation with the selected objective in the heading. Each pane keeps its existing scope and service submission path. |

The screenshots use isolated synthetic input. Check live provider response variants,
long transcripts, Windows accessibility, panel resize and ordinary gameplay during
their existing acceptance gates.

## DESIGN-02A-R4 presentation and parity

R4 starts from `13d5796dd9003938558317d60a76cbee013c94db`. The permanent standards are recorded in [AGENTS.md](../../../AGENTS.md#mandatory-design-and-visual-acceptance) and the [intelligent presentation contract](DESIGN_SYSTEM.md#intelligent-presentation).

| R3 finding | R4 behavior and preserved information |
| --- | --- |
| Cartographic and biological rewards shared a sale row | Universal Cartographics and Vista Genomics show distinct observed receipts and attribution. A cartographic batch leaves the objective's attributed payout unknown. The existing outcome lines still show the original estimates, costs, elapsed time, receipts and evidence. |
| The reward table omitted the single-species held estimate | The table uses the verified analysis and catalogue base value while the sample is verifiably held. Collection totals still use tracked specimens. Missing coverage or a settlement cannot establish a held amount. The existing payout and lifecycle rules continue to drive mission decisions. |
| Rich alternatives generated a second plan | The mission answer builds prose and the ordered comparison from one generated proposal. Objectives uses the same comparison projection on its displayed proposal. Outcomes, prerequisites and underlying research evidence stay accessible. |
| Balance chart lacked numeric and temporal labels | The supported series shows exact credit bounds and its first and last local timestamps. **Balance samples** lists every plotted value and timestamp, with UTC in the tooltip. The balance statement, evidence, freshness and Copy reply remain available. |
| Composer started at two rows with a fixed scroll height | Ask and embedded conversation open at one line, expand with line breaks or wrapping and scroll at five lines. Both keep the existing focus, Shift+Enter, IME, Send, Stop, retry and expanded-budget paths. |
| Repeated Objectives progress and headings | The selected objective shows exact progress, percentage and basis together once. **Objective details** keeps purpose, conditions, criterion and evidence disclosures at the prior placement and default disclosure state. Manual checklists stay visible. Journal missions show the recorded timeline and current next action without repeating the current mission headline. |

The Ask conversation keeps the provider and setup controls, suggestions, model source and usage details, and the route and objective confirmation flows. The mission view keeps the selector, create/edit/report, checklist, preview/accept, replacement and lifecycle handlers, history, notes and tracked game mission shortcut. **Open objective** continues through the current scoped Objectives handler. Suggestions submit as ordinary questions. No widget can issue a mission command based on a reply.

### Native captures and verification

Windows Debug, Rust `1.100.0`, locked dependencies and isolated synthetic profiles. The native captures use the existing Colonia balance and commander checklist fixture. The researched-income test exercises an accepted journal mission and reconciled receipts in the test harness. The standalone screenshot run did not bind the copied accepted-mission fixture to the displayed commander. Native captures of accepted, blocked and settled journal missions remain open.

| Changed state | Capture |
| --- | --- |
| Ask with recorded balance, labeled chart, location reply and compact composer | [Ask balance and location](design-02a-recovery-r4/ask-balance.png) |
| Objectives with commander-reported progress, checklist and contextual conversation | [Objectives checklist](design-02a-recovery-r4/objectives-checklist.png) |
| Objectives with detail disclosure, editor and lifecycle controls | [Objectives details and controls](design-02a-recovery-r4/objectives-rewards.png) |
| Compact Objectives with Mission and Conversation tabs | [Objectives at narrow width](design-02a-recovery-r4/objectives-narrow.png) |

All 21 focused tests passed using `cargo +1.100.0 test --locked --offline -p nexus-app --bin Praetorium` with filters `design_02a native_dispatch mission_conversation core0609 researched_income_mission core03d_matching core0307 collection_can_finish`. The fixtures exercise factual dispatch, exact chart samples, one-result balance and location composition, recommendation evidence, comparison, journal advancement, the blocked timeline and replacement, distinct held/observed/attributed rewards, and hosted prose plus sources.

### Quality and acceptance

| Dimension | Evidence and outstanding work |
| --- | --- |
| Visual quality | Native captures cover changed layouts at standard and compact widths. Independent visual and owner disposition remain open. |
| Intelligence | Native narrative and blocks share the same journal or plan data. Hosted structured output, interactive maps, calculators, selectors and richer charts remain future capabilities. |
| Functionality | Source parity and focused fixture tests cover the preserved workflows. Live provider and interactive pointer/keyboard checks remain open. |
| Accuracy | Journal fixtures verify biological held, observed and attributed outcomes and uncertain cartographic attribution. Representative live gameplay remains open. |
| Performance | Comparison projects an existing plan, and mission views reuse the same timeline for evidence. No performance benchmark or sustained-session measurement was run. |
| Usability | Captures show the compact composer and responsive Objective controls. Multiline input, screen-reader behavior, scaling, pane resizing and long sessions need interactive checks. |

Development evidence is available for independent oversight. The visual gate, exact-head hosted Windows compile and technical review, owner gameplay and existing public release gates remain open. This is an alpha.15 source correction. A distinct playable checkpoint and its version remain a separate owner decision.


## Ask

[Baseline item inventory](parity/ASK.md). All 3 indexed source files match the integrated base byte for byte.

Keep setup, capabilities, proposals, shared conversation view and usage on their current routes. Verify native request, provider readiness, history for the current session, scoped evidence, compose/send/retry and protected operations.

| Baseline span | Native placement and visibility | Before implementation | After implementation |
| --- | --- | --- | --- |
| Setup, chat, usage, capabilities, route and response widgets — [pages/ask.rs, lines 1–731](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/ask.rs#L1-L731) | Existing Ask setup, centered transcript with reply attribution and evidence disclosure, and shared bordered composer | Source matched | Existing request, Stop, retry, usage and proposal controls retained. Interaction unverified |
| Setup/chat results, objective offer and route actions — [app.rs, lines 901–952](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/app.rs#L901-L952) | Existing route review and Ask action handling | Source matched | Existing submission and decision paths retained |
| Offer review shared with Objectives — [pages/objectives.rs, lines 1404–1451](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/objectives.rs#L1404-L1451) | Existing offer card above Ask | Source matched | Only palette calls changed in Objectives renderer |

## Objectives

[Baseline item inventory](parity/OBJECTIVES.md). All 4 indexed source files match the integrated base byte for byte.

Keep each mission, memory and review renderer and its original conditions in the Mission content. Map the existing shared conversation to the resizable pane or responsive Conversation view. Check selection, lifecycle, independent scroll, scoped evidence, and attribution.

| Baseline span | Native placement and visibility | Before implementation | After implementation |
| --- | --- | --- | --- |
| Criteria, editor, store/memory, active objective, mission guidance, rewards, previews and confirmations — [pages/objectives.rs, lines 1–2067](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/objectives.rs#L1-L2067) | Mission content with objective heading, next-action, progress, comparisons and existing disclosures | Source matched | Existing workflow, evidence and controls remain in place. The native capture shows a selected objective, checklist, progress and the conversation pane. |
| Mission conversation pane sizing, scope, setup and context — [app.rs, lines 826–876](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/app.rs#L826-L876) | Existing right pane when wide and Conversation view when narrow | Source matched | Scope and submit target retained. The capture shows wide and narrow presentations. Resize, scroll and focus interactions remain unverified. |
| Reward visibility and partial or unmatched sale evidence — [objectives/mission/outcome.rs, lines 341–578](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/objectives/mission/outcome.rs#L341-L578) | Existing mission outcomes and evidence | Source matched | Outcome source byte-identical |
| Shared mission conversation renderer — [pages/ask.rs, lines 343–599](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/ask.rs#L343-L599) | Existing shared transcript and composer renderer | Source matched | Stop, retry, evidence and usage retained. Runtime effects unverified |

## Item-level dispositions

The 22 destination inventories record 6,249 labeled rows. A line comparison after normalizing palette calls matched 6,187 rows. The 62 changed rows include repeated items shared by Shell, Settings, Ask and Objectives. The owner-local `item-reconciliation.tsv` lists every row, its pinned source location and source comparison. Use these dispositions for its changed rows.

| Baseline items | Source reconciliation | Runtime evidence |
| --- | --- | --- |
| Shell navigation rows and selected semantics | Same 22-entry registry. `nav_row` keeps a named selectable response and tooltips. Specialist entries in the rail open labeled flyouts. Expanded groups and drawer expose the same routes. | All 22 launched and rendered in the isolated fixture. Each navigation path, disclosure state, focus restoration, and keyboard search need interaction checks. |
| Shell commander avatar, full name, location, ship/situation, fuel and Dashboard action | Commander identity, system and fuel remain visible in wide mode. The profile button opens Dashboard. Ship detail and situation remain in the profile tooltip and account menu. The avatar now uses a commander icon. In rail mode the identity details are in the popup. | Expanded and rail captured. Account selection and popup dismissal behavior need interaction checks. |
| Shell headings, breadcrumb, native labels and isolation notice | Page headings use the approved type scale and wrap. Settings and Accounts have subtitles. The isolated notice and the existing status and protected handlers remain. | Both themes, isolated notice and status rendered. |
| Dashboard Ship, readiness labels, Location and This session | Active ship shows the same measurements, stacked or in three columns. Current location retains all rows and conditional state. Finances & session retains all details and adds the credit balance, held estimates and recorded balance plot. Commander, system, holdings and activity stay in the same scroll. | Dark and light captures show the first sections and active-objective composer. Tooltip and data-conditional visibility need item-level runtime checks. |
| Ask and mission conversation assistant marker, text label, composer ID/hint, Stop, expanded submission and usage | Assistant attribution precedes the original selectable response. The same scoped dispatch, pending, cancellation, retry, expanded-budget permission and usage items remain. The contextual Dashboard composer uses the active objective when available. | Demo transcript shows copy, usage and Stop; native scope, late results and protected provider gates pass focused tests. Native pointer submission, cancellation and the expanded-budget control need dedicated runtime fixtures. |
| Objectives title, status and author, activities/evidence, progress evidence and alternatives | The selected-goal card shows all three heading values. Existing evidence and comparison disclosures retain titles and default behavior. Alternatives also show evidence and prerequisites when supplied. Mission states and outcome attribution use the original service. | Existing checklist/editor, plan/offer, scoped outcome, and scroll-position regression tests pass. Live accepted mission and all reward states need runtime or owner gameplay evidence. |
| Objectives conversation scope, no-selection message and pane | Conversation heading and scope stay visible in the pane. Narrow mode offers Mission and Conversation. The Dashboard objective-conversation button selects the active context. Existing shared draft storage remains in memory. | Wide and 720-point captures show the pane and narrow selector. Resizing, transitions, independent scroll and draft preservation need interaction checks. |
| Accounts five service disclosures and heading | Same labels, handlers, conditional key rows, consent and state beneath Frontier and the profile summary. | Frontier unavailable branch and five provider disclosures rendered. Live connect/cancel/disconnect, cached/stale data and traffic-bound actions need authorized evidence. |
| Settings and Overlay section headings, and Settings page heading | Same groups and controls in the main Settings scroll. Explicit wide index or compact section menu can jump to a section. | Light appearance, Orange default, preferences and preview rendered. Test covers OS theme signals, explicit override and saved appearance round-trip. Interactive theme selection, Windows live System changes, and section jumping remain open. |
| Combat threat tint | Function pointer resolves the same semantic palette role at draw time. Threat rows and conditions remain. Remaining specialist page modules differ only in palette calls. | Rendered default state of every destination. Per-tab and conditional behavior under shared widget geometry remains open. |

## Native evidence and remaining visual work

- The isolated Windows fixture used a synthetic commander, ship, Colonia journal and one active survey objective. The requested captures are in the owner-local `D:/PraetoriumTest/design-02a-native/verified-debug/` directory. The baseline Dashboard and all 22 default destination captures are alongside it. Ask uses the built-in simulated transcript. No external model was called.
- Native comparison found the composer below the initial viewport. The tested Dashboard puts it after the objective/ship row and keeps the original detailed sections beneath. The native shot set precedes the small final Objectives pane spacing and breakpoint adjustment, which passed the focused source build and tests. Refresh the Objectives and narrow Objectives captures at the final head.
- Source review and render smoke establish entry points and representative states. They leave the collapsed flyout/drawer/account input matrix, long labels, scaling, keyboard access, alternate-accent restart, and Dashboard lower detail checks open. The conversation composer remains single-line. Structured Ask recommendations/comparisons and Jump to latest remain incomplete. The current mockup comparison does not establish full visual acceptance.
- Focused Windows harness: 34 passed, including appearance, scope and stop handling, objective editing/progression, two sale attribution fixtures, Objective scroll preservation, isolation and protected controls. The first appearance test dropped unapplied egui textures; the corrected harness clears its synthetic rendering output.
- PR #60 retains the technical acceptance gate. Hosted Windows CI and Codex review apply to the exact PR head. The consolidated local alpha.15 Release requires closure of the remaining material visual and parity checks. The verified alpha.14 fallback remains available.
- Owner exceptions: none. Owner gameplay acceptance, DESIGN-02B, targeted Core routing correction, P01–P12, STR-14 deferral and all release gates remain as recorded in the governing sequence.

## Ordinary gameplay acceptance

Once technical oversight clears the candidate, open the normal build and play a representative mission from Dashboard and Objectives. Confirm the next step, recorded progress, and held versus observed versus attributed credits across a journal update or restart. Use one factual Ask question and compare the response with the current journal. Resize Objectives while keeping a draft, inspect Settings preferences after restart, and confirm Accounts & Sync shows existing permissions and connection state.
