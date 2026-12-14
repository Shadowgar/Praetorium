# DASH-R12-NATIVE · implementation and review record

## Source inventory before edits

Reference tree [bf0ec42](https://github.com/Shadowgar/Praetorium/tree/bf0ec42bce6d9ec933a846aeee702ae2c3105ce3/crates/nexus-app/src). Paths below relative to that tree. Each range includes dynamic values, tooltips, empty, unavailable, stale and action branches. The underlying field lists in [Shell](../parity/SHELL.md), [Dashboard](../parity/DASHBOARD.md), [Ask](../parity/ASK.md) and [Objectives](../parity/OBJECTIVES.md) remain part of this inventory. [Parity rules](../UI_PARITY_REGISTER.md) and [alpha.16 additions](../ALPHA16_DASHBOARD_CORRECTIONS.md) apply together. R12 approves compact summaries, conditional placement, and moving finance and holdings into credit details. No other removal approved.

| Surface and original source | Fields, actions and states to retain | R12 path |
|---|---|---|
| 01 pages/mod.rs 37–123, app.rs 534–864, 2371–2450, 2516–2536 | All 22 Page identities, groups, selection, search aliases, up/down/Enter/Escape, collapse, drawer, focus return, commander/fuel, update, footer/account shortcuts, persisted page | Same native dispatch and footer, searchable favorites and keyboard entry |
| 02 app.rs 864–1140, 1814–1866, 1950–2015 | Confirmed and estimated credit balance and timestamps, Live/Replay/Offline/loading/error, EDDN rate, sent/queued/pause/resume, Market/Accounts, theme/accent, alerts/history, usage, overlay/lock, notices and recovery | Keep shell, add commander, session/credit and service access. Keep Welcome, support, setup and startup exceptions at 1141–1209, 2446 onward |
| 02 pages/dashboard.rs 648–711, 1487–1543, 1730–1793, 1831–1927 | Full commander, ranks, progress, legal, affiliation and engineer rows. Balance delta, session times, activity, income/costs, transfers, graph and exact observations. Cartographic/biological estimates and uncertain sales, materials, locker, missions, fleet, both carriers, depots | Toolbar profile and financial details including holdings, plus activity settlement |
| 03/05 dashboard.rs 368–445, 1599–1710, 1794–1830 | Situation, station type/image/pads/services, body, system facts, faction, power, distance, target, survey coverage, mapping gain, notable bodies, tags, signals, exploration/exobio and navigation links | System, environment and survey details |
| 04 dashboard.rs 294–359, pages/navigation.rs 25–109, 448–510 | Suggested vs mission target, plotted vs proposed, next/end, counts, session travel, no route prompt, advance, completed, unknown fuel evidence | Route summary, selectable itinerary and native Navigation |
| 06 dashboard.rs 35–293, 959–1066, pages/objectives.rs 208–467, 743 onward | Storage/loading/read-only, create, choose, active vs selected, criteria, action, target, rationale, progress, attribution, status, blocked/recovery, history and separate game contracts. Guarded preview/activation/edit/notes/manage/accept remain on Objectives | Decision and evidence details, explicit full page actions, unchanged mission scope |
| 07 dashboard.rs 360–445 and UI parity feed | Survey estimates, highest gain, unknown scans, station services, timestamped recent event/text rows and empty state | Activity details and system survey. Preserve Logbook |
| 08/09 dashboard.rs 1075–1105, 1544–1598, dashboard/monitor.rs 1–775, core/cockpit.rs 21–298 | Ownership, vehicle, process, age, retained and absent observations, ship image/value/rebuy/range/engineering, hull/fuel/reserve/heat/cargo, fractional pips, shields, FSD, flight, legal, switches, warnings and earlier warnings | Shared monitor and inspection, current Watch, Fleet and Engineering |
| 10 dashboard.rs 1277–1478, app.rs 1225–1326, 1420–1444, 1528–1554, pages/ask.rs 16–655 | Separate drafts, IME, keyboard send/newline, plus prompts, active conversation, voice availability, busy/stop, provider setup, budgets, tools, scoped sharing, pending replies, history, copy/usage, follow-ups, offers and route confirmations | Integrated thread and composer with full Ask and Objectives links. Same submit and permission path |
| R11/R12 dashboard.rs 571–915, 1106–1276, app.rs 1100–1120, 2293–2338 | Anchor and focus IDs, whole-card and explicit links, modal Close/Escape/PageUp/Down, scroll destinations, settings errors/save guards, theme and rail persistence | Measure available points and draft, reserve Watch and composer first, preserve detail navigation and scope |

This inventory records intended coverage. Runtime verification and outstanding gaps are separate.

## Native implementation under review

Draft [PR #69](https://github.com/Shadowgar/Praetorium/pull/69), feature/alpha16-dashboard-correction, 0.1.0-alpha.16. Clean starting head bf0ec42 matched the remote. GitHub reported mergeable at preflight. The base was 13 commits ahead and the feature had 17 unique commits. Merge b3eee98 integrated a930875 without conflicts, changing only nine documentation paths. The R12 approval and earlier decisions remain in history.

### Implementation map

- **DASH-01** keeps the registry and native page dispatch. Ctrl+K opens or focuses the workspace search. Preferences controls favorite shortcuts for all pages. Missions has its own icon. The existing rail preference and drawer behavior remain.
- **DASH-02** adds commander, session timer, balance and journal/service actions to the global header. These open Dashboard details. Finance includes a holdings tab and balance history. The service inspector separates journal, telemetry, feed, sharing, last route result, provider setup and local-only mode. Detailed permission and failure controls stay on the provider pages.
- **DASH-03** combines location and recorded system information with star class where supported, survey counts, expandable body records, signals, station services, factions and conflicts. Information is partial and limited to matching local records.
- **DASH-04** uses Navigation's active route, waypoint and fuel evidence functions. Details include selection, guarded clipboard access, plan and journal progress, recorded fuel and straight-line waypoint distances. Prior legs can include skips. The existing model cannot establish a visit for each. A waypoint chord can differ from actual distance flown.
- **DASH-05** shows station services, pads, local body conditions, rings, surface coordinates, destination class or encounter context where reported. Compact layouts return these records through Current system. No mission board or generated local events.
- **DASH-06** retains active goal and journal contract separation, cached revision-matched proposals, milestone evidence and attributed reward rows. The compact Objectives heading and Dashboard paths keep editor, acceptance, replacement and recovery in Objectives. Comparative intent and adequacy remain open. No change to Core decisions.
- **DASH-07** shows existing candidates or an unranked state, arrival tasks, survey mapping gains, sample segments, held cargo against matched station demand, mining composition, reported encounters, settlement rows or recovery actions. Activity details retain a snapshot and recent journal feed. A pin persists its view type only. Prior readings stay in the current session, annotated when retained.
- **DASH-08** reuses the R4 model and detailed cockpit, including fractional distribution, loadout, freshness, FSD, flags and recorded readings. Heat is an overheat flag, shield activation gives no strength percentage. Compact readings have separate evidence in ship details.
- **DASH-09** prioritizes current cockpit flags over pre-action, opportunity and information records. Watch is also reachable inside details. Acknowledgement is local and leaves unresolved immediate warnings visible. Historical observations stay in ship inspection. No predictive alerts.
- **DASH-10** shares the assistant, exchange renderer, scope, evidence and cancellation. Plus offers quick prompts and context choice. Enter sends and Shift+Enter inserts a newline. The separate Dashboard draft survives layout changes. Full Ask retains follow-ups, setup, tool controls, usage and proposal confirmation. The microphone opens spoken alert settings information. Dictation remains unavailable.

### Composition and safeguards

The renderer in pages/dashboard/board.rs reserves Watch and measured draft height, then divides the remaining logical space among activity-specific instrument columns and the optional scrolling thread. It uses content height, width and available evidence to reduce headers, text and controls or fold environment records into system inspection. Lock stores placement separately from the activity pin. Critical evidence updates while placement changes wait for interaction to end. Help includes searchable terms, contextual hints and workspace links. Contrast uses existing theme colors. No additional animation. Escape, paging and focus restoration remain available in detail dialogs.

Preferences use settings.json with safe defaults and duplicate favorite removal. Reset changes only Dashboard display choices and rail preference. Theme, accent, account consent, data and objectives are independent. No new provider, service, dependency, transport, schema migration or executable distribution. Preserve the original 181 IDs and 13 conditional/deferred cases including STR-14, REC-01–22, OBJ-UX-01–18, and their approval gates. The next separate assignment remains the bounded Core and Objectives correction before P01–P12.

### Source reconciliation at the implementation revision

Links below point into [the built tree](https://github.com/Shadowgar/Praetorium/tree/7acc1b8bb0c6eb61736d51718ed369fdf63cd63e/crates/nexus-app/src). The pre-edit inventory above identifies the canonical fields. The following checks distinguish retained access in source from exercised interactions.

| Area | Implementation and review path | Evidence and remaining checks |
|---|---|---|
| 01 | [Rail](https://github.com/Shadowgar/Praetorium/blob/7acc1b8bb0c6eb61736d51718ed369fdf63cd63e/crates/nexus-app/src/app.rs#L683), [favorite control](https://github.com/Shadowgar/Praetorium/blob/7acc1b8bb0c6eb61736d51718ed369fdf63cd63e/crates/nexus-app/src/app.rs#L2177) and original page registry | All 22 search destinations and returns plus separate favorite and ordinary control clicks. Check long translated names and screen reader output. |
| 02 | [Toolbar dispatch](https://github.com/Shadowgar/Praetorium/blob/7acc1b8bb0c6eb61736d51718ed369fdf63cd63e/crates/nexus-app/src/app.rs#L1079), [commander](https://github.com/Shadowgar/Praetorium/blob/7acc1b8bb0c6eb61736d51718ed369fdf63cd63e/crates/nexus-app/src/pages/dashboard.rs#L1109), [session](https://github.com/Shadowgar/Praetorium/blob/7acc1b8bb0c6eb61736d51718ed369fdf63cd63e/crates/nexus-app/src/pages/dashboard.rs#L1352), [holdings and graph](https://github.com/Shadowgar/Praetorium/blob/7acc1b8bb0c6eb61736d51718ed369fdf63cd63e/crates/nexus-app/src/pages/dashboard.rs#L1457) | Native header in captures. The preserved detailed rows need review with populated carriers, depots, authorization and failure states. |
| 03, 05 | [System, environment and individual records](https://github.com/Shadowgar/Praetorium/blob/7acc1b8bb0c6eb61736d51718ed369fdf63cd63e/crates/nexus-app/src/pages/dashboard/facts.rs#L194), [location](https://github.com/Shadowgar/Praetorium/blob/7acc1b8bb0c6eb61736d51718ed369fdf63cd63e/crates/nexus-app/src/pages/dashboard.rs#L1221), [survey](https://github.com/Shadowgar/Praetorium/blob/7acc1b8bb0c6eb61736d51718ed369fdf63cd63e/crates/nexus-app/src/pages/dashboard.rs#L373) | Scenario selection and native dock. Check body and station variants, conflicting evidence and unavailable provider fields. |
| 04 | [Itinerary](https://github.com/Shadowgar/Praetorium/blob/7acc1b8bb0c6eb61736d51718ed369fdf63cd63e/crates/nexus-app/src/pages/dashboard/facts.rs#L421), [existing navigation actions](https://github.com/Shadowgar/Praetorium/blob/7acc1b8bb0c6eb61736d51718ed369fdf63cd63e/crates/nexus-app/src/pages/dashboard.rs#L299) | Route source, remaining hops and fuel checks, plus docked capture. Check skips, long itineraries and completed missions in gameplay. |
| 06 | [Objective summary](https://github.com/Shadowgar/Praetorium/blob/7acc1b8bb0c6eb61736d51718ed369fdf63cd63e/crates/nexus-app/src/pages/dashboard.rs#L113), [decision and contract](https://github.com/Shadowgar/Praetorium/blob/7acc1b8bb0c6eb61736d51718ed369fdf63cd63e/crates/nexus-app/src/pages/dashboard.rs#L630), [management](https://github.com/Shadowgar/Praetorium/blob/7acc1b8bb0c6eb61736d51718ed369fdf63cd63e/crates/nexus-app/src/pages/objectives.rs#L208) | Creation, routing, recommendation, mission evidence and history checks. Full recovery and attributed settlement pending. |
| 07 | [Activity selection](https://github.com/Shadowgar/Praetorium/blob/7acc1b8bb0c6eb61736d51718ed369fdf63cd63e/crates/nexus-app/src/pages/dashboard/facts.rs#L91), [nine presentations](https://github.com/Shadowgar/Praetorium/blob/7acc1b8bb0c6eb61736d51718ed369fdf63cd63e/crates/nexus-app/src/pages/dashboard/facts.rs#L554) | Nine synthetic contexts, pin and independent placement on restart. Validate representative specialist records against play. |
| 08, 09 | [Ship records](https://github.com/Shadowgar/Praetorium/blob/7acc1b8bb0c6eb61736d51718ed369fdf63cd63e/crates/nexus-app/src/pages/dashboard.rs#L1166), [cockpit and status](https://github.com/Shadowgar/Praetorium/blob/7acc1b8bb0c6eb61736d51718ed369fdf63cd63e/crates/nexus-app/src/pages/dashboard/monitor.rs#L951), [priority](https://github.com/Shadowgar/Praetorium/blob/7acc1b8bb0c6eb61736d51718ed369fdf63cd63e/crates/nexus-app/src/pages/dashboard/board.rs#L60), [acknowledgement](https://github.com/Shadowgar/Praetorium/blob/7acc1b8bb0c6eb61736d51718ed369fdf63cd63e/crates/nexus-app/src/pages/dashboard/board.rs#L1077) | Ownership, staleness, recovery, immediate warning while inspecting and simulated readings. Real telemetry transitions pending. |
| 10 | [Composer](https://github.com/Shadowgar/Praetorium/blob/7acc1b8bb0c6eb61736d51718ed369fdf63cd63e/crates/nexus-app/src/pages/dashboard.rs#L920), [thread](https://github.com/Shadowgar/Praetorium/blob/7acc1b8bb0c6eb61736d51718ed369fdf63cd63e/crates/nexus-app/src/pages/dashboard/board.rs#L793), [shared exchanges](https://github.com/Shadowgar/Praetorium/blob/7acc1b8bb0c6eb61736d51718ed369fdf63cd63e/crates/nexus-app/src/pages/ask.rs#L873) | Keyboard, draft and scope checks. Combat capture has an open empty thread. No connected reply, cancellation or paid request exercised. |
| R11, R12 | [Allocation](https://github.com/Shadowgar/Praetorium/blob/7acc1b8bb0c6eb61736d51718ed369fdf63cd63e/crates/nexus-app/src/pages/dashboard/board.rs#L187), [preferences and assistance](https://github.com/Shadowgar/Praetorium/blob/7acc1b8bb0c6eb61736d51718ed369fdf63cd63e/crates/nexus-app/src/pages/dashboard/board.rs#L356), [transitions](https://github.com/Shadowgar/Praetorium/blob/7acc1b8bb0c6eb61736d51718ed369fdf63cd63e/crates/nexus-app/src/pages/dashboard/board.rs#L448), [display loading](https://github.com/Shadowgar/Praetorium/blob/7acc1b8bb0c6eb61736d51718ed369fdf63cd63e/crates/nexus-app/src/settings.rs#L1403) | Geometry, modal, restart and focus checks below. Other native scales and assistive technology remain unverified. |

## Windows evidence · 14 December 2026

Implementation `7acc1b8bb0c6eb61736d51718ed369fdf63cd63e` on feature/alpha16-dashboard-correction. The subsequent evidence commit adds this report and PNGs only. Draft PR #69 remains unmerged. No installer, release, CI trigger request or version increment.

### Focused checks

| Command or method | Observed result |
|---|---|
| Fetch and compare PR head and main, inspect merge diff and run git diff --check | Head and branches matched the supplied revisions. Normal merge, no conflict markers or unrelated application changes. |
| SHA-256 over the private R12 reference and Playwright against the generic local reference | Expected digest matched. Opened each of the nine scenarios and visible instrument details, rail toggle, thread, multiline draft, layout lock/unlock, pin and inspect-current, preferences, help and simulated pending combat. Reference behavior only. |
| `tools/dev/Dev.ps1 Test -Filter dashboard` | 29 passed on the corrected shell. Includes real egui input on all 22 pairs of standard/favorite rows, settings save and load in a new process, nine evidence branches, rendered layouts, Watch acknowledgement during detail inspection, preserved draft, keyboard, modal paging, focus return, cockpit ownership/freshness and objective entry. |
| Same test executable with `app::shell_tests::` | 2 passed. The isolated shell used search and Enter for every Page, including Accounts and Settings, returned to Dashboard, and exercised sidebar groups, narrow drawer, Escape/focus and approval controls. |
| Same locked test target with the additional filters below | 49 passed during implementation. Includes consent changes, mission history and provider boundaries, journal isolation, route fuel, settings and theme. |
| `tools/dev/Dev.ps1 Test -Filter dashboard_remaining_route` | 1 passed on the final source. The journal consumes reached hops. The regression verifies a 15 ly next leg, two jumps totalling 30 ly, one unknown class and no inferred deviation. |
| `tools/dev/Dev.ps1 Build` | Windows dev profile with Rust 1.100.0, locked dependencies, four jobs. Final build completed in 1m 20s. Existing unused manifest warnings for smallvec, authors and anyhow. Both executable version fields read 0.1.0-alpha.16. |
| Halt and restart an isolated fixture with saved display settings | Two Windows processes exited 0. The second showed Navigation as a favorite, contrast and hints, a pinned survey on a locked Travel layout and access to Current. Preferences were seeded for the native check. Pointer injection on the separate Windows desktop did not reliably change the settings. Automated interaction and on-disk checks are separate. |

Additional test executable arguments, with the same binary produced by the focused Cargo test at that stage

```text
mission_conversation mission_context consent_changes scope_policy same_scope_keeps
objective_tool_results phase02_fuel_counts design_02a_r6_navigation
refinement_objectives_drag launch::tests:: settings::tests:: pages::navigation::tests::
the_real_changelog_reads theme::tests::
```

These are 81 focused passes across the implementation and its corrections. No claim of a full-suite run at final HEAD. The first pass exposed a keyboard order change and clipped compact ship labels. Native capture then exposed a repeated favorite ID at 68ad5ab and a false route-deviation inference at e35de1e. Correcting those two native defects required two additional dev builds. Neither prior executable is the review binary.

**Review executable** `D:\PraetoriumCargoTarget\debug\Praetorium.exe`

SHA-256 `7123e15c0def67859cd647c146679e9fcb07d6912b7f7012440900f38e9d4dc6`

For owner review, ordinary PowerShell launch of the unmerged development candidate is `& 'D:\PraetoriumCargoTarget\debug\Praetorium.exe'`. Ordinary launch uses the owner's regular profile. All captures below used isolated launches.

**Protected playable** `C:\PraetoriumBuild\release\Praetorium.exe`

SHA-256 before and after `78fea68788b98510cf9c6709815b5cafefebf1ba0f91238f11bcc687adf1882f`

### Full native client captures

One 1920 × 1080 Windows display, 1920 × 1020 work area, 120 DPI (125%), Windows text and application zoom 100%. The captures use the native screenshot facility on an isolated desktop with a disposable home, synthetic journals, mute, Dashboard and no initial scroll. Measured client pixels agree with the saved PNG dimensions. Dark and light use the existing accent. The compact combat tab is available only through the isolated debug screenshot path.

| Capture | Client pixels / logical points | Layout | Process CPU / wall seconds | Sample working set |
|---|---|---|---|---|
| [Dock, route and simulated cockpit](docked.png) | 1920 × 991 / 1536 × 792.8 | Maximized, expanded, enhanced contrast, dark | Unrecorded | Unrecorded |
| [Offline recovery, checklist and retained ship](recovery.png) | 1440 × 900 / 1152 × 720 | Windowed, collapsed, light | 1.500 / 3.065 | 497.6 MiB |
| [Combat, Watch, open conversation and three draft lines](combat.png) | 1280 × 800 / 1024 × 640 | Windowed, collapsed, dark | 1.422 / 3.061 | 494.3 MiB |
| [Restarted with independent pin and lock](restart.png) | 1920 × 991 / 1536 × 792.8 | Maximized, expanded, enhanced contrast, dark | Separate persistence check | — |

The geometry test covers six available body areas × nine arrangements × idle and conversation layouts (108 cases). It checks positive contained rectangles and pairwise separation, fixed Watch top and composer bottom. The rendered test also exercises 27 mode/size combinations with three lines of draft. Full-size captures show the entire composition. Some summaries elide long records and some short datasets leave unused space. Activity history and longer content are available in details.

The docked route capture uses the final executable. The unchanged recovery, combat and restart cases use e35de1e7303735dbad5310a67512d6eef5a59de2 (executable SHA-256 b45192c28dc99ee3907d7c88f6aef7327e3ed80b69001814a245e3bd9f28778b). Those cases have no route. The subsequent executable diff only removes an unsupported warning when remaining hops exist.

CPU time, elapsed time and sampled working set come from the Windows process APIs during the short screenshot runs, including startup, replay and continuous screenshot redraw. They do not measure sustained gameplay or frame latency. No GPU, connected provider, allowance or live-game performance claim. C: and D: free space was 66,657,636,352 and 202,678,259,712 bytes at preflight, then 66,354,561,024 and 202,662,367,232 bytes after the build. These are whole-volume observations including unrelated activity. No cache cleanup.

### Independent review still required

The source map above and focused interaction checks establish access paths. Exhaustive runtime parity remains unverified. Review all conditional source items including carrier/depot states, long routes, failed requests, full accepted and blocked mission lifecycles, provider and account dialogs, accessibility tools, native 100%/150% DPI and multi-monitor transitions. No live service or gameplay acceptance was attempted. Acknowledgement lasts for the current observed condition in the session. A saved pin reopens the selected view, without persisting historical player data. Arrangement can still compact when space or usable environment evidence changes. No general alert engine, forecast, full learning service, live mission board, new voice infrastructure or provider access is included. Independent visual and technical disposition, hosted checks and owner gameplay review remain open.
