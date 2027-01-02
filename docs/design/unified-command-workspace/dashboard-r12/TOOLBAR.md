# Dashboard R12 · Stage 02 review

This candidate builds on accepted Phase 01 `c0d90ec1d5a2e2ab583812eba0c13eafc564ef57` in draft PR #69. The implementation head is the commit adding this report. [Stage 02 preflight](https://github.com/Shadowgar/Praetorium/blob/a336923981105f44bf07ac52b96c48353b438621/docs/design/unified-command-workspace/dashboard-r12/STAGE02_PREFLIGHT.md) defines the inventory and source anchors below. [Approved R12](praetorium_dashboard_review12.html) matches the public reference at a93087595bd087e4220e8ffebb94e9acebbc1fc0. Private reference SHA-256 is `545bdf38bd93f3b6679c60278e203734db235c18fdf9b0a499d0aa9d239f1dc3`. Only the public identity variant appears here.

## Matched captures

Each PNG stacks the browser reference above the isolated Windows development build. Both use 125% display scale, 100% zoom, expanded sidebar and dark theme. The toolbar crops exclude the browser's 40-point review strip. Fixed dialogs use the browser viewport directly. Crops preserve physical resolution. The desktop reference uses the docked demonstration and the constrained reference uses degraded mode. Native records use a synthetic closed session with a recorded balance, ranks and ship. Values, warning states and the unmodified workspace behind the modal differ. The previously accepted sidebar emblem and font are retained.

| Logical client | Header | Profile | Finances | Services |
|---|---|---|---|---|
| 1440 × 760 | [Toolbar](toolbar-evidence/compare-toolbar.png) | [Commander](toolbar-evidence/compare-commander.png) | [Credits](toolbar-evidence/compare-finances.png) | [Connections](toolbar-evidence/compare-connections.png) |
| 1040 × 680 | [Toolbar](toolbar-evidence/compare-toolbar-small.png) | [Commander](toolbar-evidence/compare-commander-small.png) | [Credits](toolbar-evidence/compare-finances-small.png) | [Connections](toolbar-evidence/compare-connections-small.png) |

## Visual and interaction inventory

Source paths are relative to crates/nexus-app/src. Each row corresponds to the same ID in the preflight.

| ID | Approved source | Native binding and disposition |
|---|---|---|
| T01 | CSS 3, 5–7, 15–18 and HTML 68, 208 | shell/toolbar.rs and shell/icons.rs. The 48-point bar uses the Phase 01 palette, original SVG paths, compact clock breakpoint and responsive groups. The extra ellipsis and unseen badge need placement approval. Other workspaces retain page_header. |
| T02 | HTML 224 | pages/dashboard/records.rs commander. Avatar, scope, command, pilot and affiliation grids, career and all three cross-links. Native engineer and squadron information adds a fact row. |
| T03 | HTML 222 | records.rs finance. Cash, session flow, exposure, obligations, accounting, coverage and Statistics. Session finances and Holdings stay in the footer. Balance history exposes the chart and individual observations. |
| T04 | HTML 223 | records.rs connections and shell/toolbar.rs service_records. Local evidence, permissions, diagnostics, external service rows and shortcuts. EDAstro retains its own row. |
| T05 | CSS 15, 44 and responsive rules | records.rs show, pages/dashboard/board.rs. Constrained body scroll, fixed header and footer, expand, restore, Escape and Watch. The native Watch control replaces the demonstration-only footer content. |

## Functional inventory

| ID | Preserved behavior and evidence |
|---|---|
| F02-01 | app.rs page_header, toolbar_action and shell/toolbar.rs share existing workspace, Market database, Accounts and pause handlers. Isolated shell test covers all three header destinations, session, Accounts and workspace navigation. |
| F02-02 | AssessmentEvidence and BalanceEvidence retain verified identity, amounts, transaction times and freshness. Toolbar and finance distinguish replay, missing, retained and tracked values. Closed-session capture, empty-source shell test and tracked-balance test. |
| F02-03 | app.rs sharing_controls retains EDDN feed/rate, upload counts, trouble, pause/drop and undocking explanation. pages/accounts.rs shares upload labels from the same policy. Pause test runs offline. No connected traffic exercised. |
| F02-04 | app.rs toolbar_tools retains system/light/dark, accent, appearance, isolated and diagnostic indicators, alerts, AI usage and overlay controls. No HUD or settings schema change. The palette shortcut selects Appearance and resets the settings scroll. The Accent trigger reflects the selected color and names it on hover. Isolated shell tests cover the three themes, seven listed accents, Blue preference round-trip and section return. RECOVERY-01 also exercises alert dismissal, source changes, overlay enable and lock, settings.json reload and a second app instance using a disk-backed test store. Settings offers theme and accent previews on hover. Native window storage and live overlay behavior still need qualification. |
| F02-05 | records.rs commander uses reported ranks and progress, legal state, mode, engineer, squadron/application, Powerplay, available controlling-faction reputation and history. Unreported fields stay qualified. |
| F02-06 | records.rs finance and dashboard.rs session_balance and balance_samples retain the clock, session totals, flight activity, chart, readings and Statistics. Existing objective reward rows supply attributed amounts and bases. |
| F02-07 | dashboard.rs holdings retains unredeemed and doubtful-sale coverage, fleet, materials, locker, mission count, both carrier kinds, timers and filtered depots. Focused route test opens Holdings. |
| F02-08 | records.rs connections uses process observation, journal, monitor, route snapshot, feed, upload state, Spansh, AI readiness and Frontier session status. All five workspace shortcuts remain available with a commander. No new service call. |
| F02-09 | board.rs preserves selected section, Watch interruption and Back, expansion, close and navigation. The existing board test now interrupts Connections with a critical warning. |
| F02-10 | shell/mod.rs hit, focus and tracked plus foundation.rs colors. Native widget names and custom reading descriptions, constrained captures and keyboard checks. Integrated screen-reader verification remains deferred under F13. |


## Checkpoint results

Counts use the preflight rows as units. Verified here means checked against the binding, captured presentation and focused offline behavior as applicable. No independent or owner sign-off is implied.

| Inventory | Verified | Missing | Unverified | Data-limited | Deviation |
|---|---|---|---|---|---|
| Visual and interaction | 4/5 · T02–T05 | 0 | 0 | 0 | 1 · T01 |
| Existing functionality | 6/10 · F02-01, 02, 05, 06, 09, 10 | 0 identified | 2 · F02-04, 07 | 2 · F02-03, 08 | 0 identified |

The Dashboard menu occupies part of the spacer on desktop and precedes the groups at constrained widths. This placement keeps the extra native controls reachable but differs from the HTML and needs owner disposition. The profile has an additional records row and the service table includes EDAstro. Window heights follow the measured content. Reference-renderer font metrics, chevron weight and native button treatment differ. The profile links, retained data, table layouts and supporting actions are visible in the paired images. There is no claim of pixel identity.

T05 has paired desktop and constrained evidence and automated expansion, restoration, dismissal, Watch and scroll checks. Additional local native captures cover an empty journal, the single-column light finance window at 680 × 600, contrasted Connections at 1536 × 800 (limited by the monitor), and Commander at 1600 logical width using 90% app zoom. The latter measured 1620 physical pixels across the dialog in an 1800-pixel client at 1.125 pixels per point, consistent with viewport minus 160. The paired desktop dialogs measure 1500–1501 pixels across including antialiasing, the constrained dialogs 1240 pixels and the bar 60 pixels high. F02-04 has executable evidence for the menu, bell visibility and AI usage, with source preservation for individual appearance, alert and overlay toggles. F02-07 has entry and ship evidence but no complete two-carrier, decommission and construction fixture. F02-10 retains the integrated accessibility hold. Live authentication, network requests and actual upload traffic were deliberately outside the isolated run. F02-02 loading and error handling were checked at the source. No simulated value was promoted to a live reading. No version, provider, saved-data format, HUD rendering or playable change.

Focused Windows tests used Cargo +1.100.0 with --locked, -p nexus-app, -j 4 and --bin Praetorium. Six passed, zero failed. The child process inside the shell test is included once.

- app::shell_tests::design07_navigation
- pages::dashboard::tests::fixed_dashboard_routes
- pages::dashboard::records::tests::toolbar_record_transitions
- pages::dashboard::board::tests::dashboard_warning_while_inspecting
- sync::tests::pause_every_upload_that_is_on
- objectives::tests::assessment::balance_estimate_never_replaces_confirmed_progress_or_frozen_evidence

The review executable is a Windows development build from cargo +1.100.0 build --locked -p nexus-app -j 4. Executable SHA-256 is `A5AF8FC38B17FD32CB2B83395BEE50CDA76089D47E428E247D2EBB1F640B0F8C`. The isolated launcher and raw captures stay in the local review directory. Phase 02 remains at independent review and owner acceptance.
