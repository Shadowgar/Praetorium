# DESIGN-02A page parity reconciliation

Pinned alpha.14 source inventory: fe76f6efac9a2bb06d1cc9a853518498a0929fdc. Integrated implementation base: 8e5433a09ef8f7217aff6ab4ef0889ed898bc5ae. Each linked inventory item supplies its baseline trigger and visibility. The source comparison covers the implementation and the alpha.14 inventories. Runtime outcomes below identify the rendered state or tested effect.

See the [DESIGN-02A-R2 review](design-02a-recovery-r2/README.md) for the latest Dashboard and Shell reconciliation and native evidence. The [DESIGN-02A-R review](design-02a-recovery/README.md) records the preceding visual checkpoint.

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
