# DESIGN-02A page parity reconciliation

Pinned alpha.14 source inventory: fe76f6efac9a2bb06d1cc9a853518498a0929fdc. Integrated implementation base: 8e5433a09ef8f7217aff6ab4ef0889ed898bc5ae. Each linked inventory item supplies its baseline trigger and visibility. The source disposition records the comparison to this draft. Runtime outcomes require separate evidence.

## Shell

[Baseline item inventory](parity/SHELL.md). All 6 indexed source files match the integrated base byte for byte.

Registry and shortcuts remain in the sidebar and existing route handlers. Application status, commands and popovers remain in the toolbar. Compare reachability, current route, keyboard and actual command effects at expanded and rail widths.

| Baseline span | Draft placement and visibility | Before implementation | After implementation |
| --- | --- | --- | --- |
| Page registry ? [pages/mod.rs, lines 1–123](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/mod.rs#L1-L123) | Existing grouped sidebar and route registry | Source matched | Registry unchanged, including 22 routes |
| Sidebar, contextual toolbar, notices, dispatch, toasts, header/account shortcuts and application frame ? [app.rs, lines 493–1315](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/app.rs#L493-L1315) | Sidebar plus wrapped status toolbar | Source matched | Route dispatch and action branches retained. Responsive access unverified |
| Toolbar and commander widget, heading subtitles and application frame ? [app.rs, lines 1360–1835](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/app.rs#L1360-L1835) | Toolbar and sidebar commander footer | Source matched | Original action targets retained. Keyboard and short-window behavior unverified |
| Startup and no-journal Welcome ? [pages/welcome.rs, lines 1–72](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/welcome.rs#L1-L72) | Existing Welcome and journal setup | Source matched | Only palette calls changed in Welcome |
| Application notices and actions ? [notices.rs, lines 1–159](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/notices.rs#L1-L159) | Existing inline alerts and popovers | Source matched | Only palette calls changed in notices |
| Support reminder and existing update paths ? [support.rs, lines 1–404](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/support.rs#L1-L404) | Existing startup and About controls | Source matched | Only palette calls changed in support renderer |
| Update banner, release notes/window, sidebar indicator and About controls ? [update.rs, lines 462–723](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/update.rs#L462-L723) | Existing banner, sidebar status and About | Source matched | Only palette calls changed in updater |

## Dashboard

[Baseline item inventory](parity/DASHBOARD.md). All 1 indexed source files match the integrated base byte for byte.

Keep all seven section renderers and their conditional fields in the Dashboard content area. Compare identical journal fixtures for the seven sections, chart, tooltips, and missing or stale values. Verify new links by their resulting destination.

| Baseline span | Draft placement and visibility | Before implementation | After implementation |
| --- | --- | --- | --- |
| Current dashboard, all seven baseline sections and conditional fields ? [pages/dashboard.rs, lines 1–328](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/dashboard.rs#L1-L328) | Objective/session and ship/location columns, then commander, system, holdings and recent activity | Source matched | Seven renderers retained. Comparative field visibility and session chart unverified |

## Settings

[Baseline item inventory](parity/SETTINGS.md). All 5 indexed source files match the integrated base byte for byte.

Keep every existing group, control and conditional on Settings with same-page section jumps. Test each persistence/effect handler and protected guard with disposable data. Compare control visibility before and after.

| Baseline span | Draft placement and visibility | Before implementation | After implementation |
| --- | --- | --- | --- |
| Application settings, About, Core, voice, screenshot, folder and overlay controls ? [pages/settings.rs, lines 1–735](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/settings.rs#L1-L735) | Appearance/index above all existing Settings groups | Source matched | Control handlers retained. Section jumps and dependent switches unverified |
| Journal/setup and Settings wrapper, save or reinitialize effective behavior ? [app.rs, lines 1128–1233](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/app.rs#L1128-L1233) | Existing journal setup card and Settings scroll area | Source matched | Existing Settings effect and restart branches retained |
| Existing embedded provider setup and usage settings ? [pages/ask.rs, lines 86–342](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/ask.rs#L86-L342) | Original Ask setup and application usage surfaces with additional Settings shortcut | Source matched | Provider readiness, budget and usage logic retained. Interaction unverified |
| Local folder fields and picker ? [folders.rs, lines 1–218](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/folders.rs#L1-L218) | Existing folder fields and dialogs | Source matched | Only palette calls changed in folder helpers |
| Update controls retained on About ? [update.rs, lines 671–736](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/update.rs#L671-L736) | Existing Settings About | Source matched | Only palette calls changed in updater |

## Accounts

[Baseline item inventory](parity/ACCOUNTS.md). All 3 indexed source files match the integrated base byte for byte.

Keep Frontier and service sections in the existing dedicated scrollable page, with each handler and disclosure retained. Verify synthetic connected, signed-out and stale records, consent boundaries and effective action states.

| Baseline span | Draft placement and visibility | Before implementation | After implementation |
| --- | --- | --- | --- |
| EDDN, EDAstro, EDGalaxyData, EDSM, Inara, consent, keys and status ? [pages/accounts.rs, lines 1–338](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/accounts.rs#L1-L338) | Existing service disclosures below Frontier card | Source matched | Disclosure state, consent, and status handlers retained. Runtime effects unverified |
| Dedicated Frontier account and record renderers ? [frontier/ui.rs, lines 1–273](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/frontier/ui.rs#L1-L273) | Frontier card on Accounts & Sync | Source matched | Only palette calls changed in Frontier renderer |
| Accounts wrapper and effective service actions ? [app.rs, lines 1091–1127](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/app.rs#L1091-L1127) | Existing dedicated route and in-page service application | Source matched | Service application, receive and check conditions retained |

## Ask

[Baseline item inventory](parity/ASK.md). All 3 indexed source files match the integrated base byte for byte.

Keep setup, capabilities, proposals, shared conversation view and usage on their current routes. Verify native request, provider readiness, history for the current session, scoped evidence, compose/send/retry and protected operations.

| Baseline span | Draft placement and visibility | Before implementation | After implementation |
| --- | --- | --- | --- |
| Setup, chat, usage, capabilities, route and response widgets ? [pages/ask.rs, lines 1–731](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/ask.rs#L1-L731) | Existing Ask setup and transcript, plus bordered composer | Source matched | Existing request, Stop, retry, usage and proposal controls retained. Interaction unverified |
| Setup/chat results, objective offer and route actions ? [app.rs, lines 901–952](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/app.rs#L901-L952) | Existing route review and Ask action handling | Source matched | Existing submission and decision paths retained |
| Offer review shared with Objectives ? [pages/objectives.rs, lines 1404–1451](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/objectives.rs#L1404-L1451) | Existing offer card above Ask | Source matched | Only palette calls changed in Objectives renderer |

## Objectives

[Baseline item inventory](parity/OBJECTIVES.md). All 4 indexed source files match the integrated base byte for byte.

Keep each mission, memory and review renderer and its original conditions in the Mission content. Map the existing shared conversation to the resizable pane or responsive Conversation view. Check selection, lifecycle, independent scroll, scoped evidence, and attribution.

| Baseline span | Draft placement and visibility | Before implementation | After implementation |
| --- | --- | --- | --- |
| Criteria, editor, store/memory, active objective, mission guidance, rewards, previews and confirmations ? [pages/objectives.rs, lines 1–2067](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/objectives.rs#L1-L2067) | Existing Mission content and all current disclosures | Source matched | Only palette calls changed in Objectives renderer. Narrow presentation unverified |
| Mission conversation pane sizing, scope, setup and context ? [app.rs, lines 826–876](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/app.rs#L826-L876) | Existing right pane when wide and Conversation view when narrow | Source matched | Scope and submit target retained. Resize, scroll and focus unverified |
| Reward visibility and partial or unmatched sale evidence ? [objectives/mission/outcome.rs, lines 341–578](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/objectives/mission/outcome.rs#L341-L578) | Existing mission outcomes and evidence | Source matched | Outcome source byte-identical |
| Shared mission conversation renderer ? [pages/ask.rs, lines 343–599](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/ask.rs#L343-L599) | Existing shared transcript and composer renderer | Source matched | Stop, retry, evidence and usage retained. Runtime effects unverified |

## Dispositions

- Verified from source: all indexed files match on the integrated base. The draft retains the 22-route registry, the seven existing Dashboard renderers, and the existing storage, service, provider and objective outcome handlers. The placement table records source-level continuity.
- Missing from this draft: expanded navigation group disclosures and rail flyouts, an account popup, a narrow drawer, a Dashboard conversation composer, and the full approved visual treatment for evidence, comparisons and Settings. The existing route list, account destination, and Ask and Objectives composers remain accessible.
- Unverified: item-level runtime visibility and action effects, native dark/light and responsive captures, keyboard and assistive technology, Windows live System-theme switching and restart persistence, Frontier/hosted Ask, and live mission and payout states.
- Owner-approved exceptions: none recorded.
