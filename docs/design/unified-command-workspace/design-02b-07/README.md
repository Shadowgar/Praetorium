# DESIGN-02B-07 | Navigation and migration reconciliation

Base `4332b475742e46349759e6d44eb9e5aebfa0810a` | alpha.15 | [register](../UI_PARITY_REGISTER.md) | [R6 baseline](../design-02a-r6/README.md). All linked source spans include conditional branches, units, tooltips, keyboard and pointer access. Unchanged items retain their in-page placements and checks.

Branch `feature/design-02b-07`. The accompanying PR description supplies its number, immutable head, test disposition and handoff meter to avoid a self-referential commit. [Implementation and captures](#shell-implementation-and-verification) and [acceptance plan](#integrated-interface-acceptance-matrix). Independent oversight is next.

## Owner-directed Welcome and acknowledgments

[PR #67 hold](https://github.com/Shadowgar/Praetorium/pull/67#issuecomment-7673425538) on `a0cda169d0a839d0657ab32af366649f628b9d51`. Revised source [5d416e97ce22e2fbeb80d0a997e2330d20346e61](https://github.com/Shadowgar/Praetorium/commit/5d416e97ce22e2fbeb80d0a997e2330d20346e61). This section supersedes the original support comparison below. PR #67 was already ready for review at the start of this follow-up. Hold integration for independent oversight, fresh exact-head checks and owner visual acceptance.

| Windows Debug first view | Dark | Light | Short window |
|---|---|---|---|
| First-run setup | [Welcome](welcome-dark.png) | [Welcome](welcome-light.png) | [Light, 720 × 460](welcome-short-light.png) |
| Recurring reminder | [Acknowledgments](support-dark.png) | [Acknowledgments](support-light.png) | [Dark, countdown](support-short-dark.png) |

Six restored native captures, Orange, Settings behind the sheet, collapsed preference, top of scroll, 1920 × 1080 display, 1920 × 1020 work area, native 120 DPI (125%), text 100%, app zoom 100%. Client and PNG matched at 1400 × 938 pixels (1120 × 750.4 points) and 900 × 575 (720 × 460). All exited 0. Locked Rust 1.100.0 Dev.ps1 Build, SHA-256 `a176a6f907c279040dc2f6962867bc16d187205b6290ec0fb2a2f60997999b37`. The working source was committed after compilation. Isolated muted screenshot runs used disposable homes and synthetic journals. Tab welcome renders the existing first-run path with welcomed false. Support-close and support exercise the existing screenshot overrides. No automatic reminder in ordinary isolation. The disabled dismissal is intentional. Short-window content scrolls behind a separate action row.

### Coverage and effects

- [Shared reader](../../../../crates/nexus-app/src/credits.rs) opens from both sheets and Settings → About & support. The real emblem and build version lead both. The original journal counts and conditional carrier line remain. Sources separates inherited Elite Nexus code and subsequent adaptations, including Umut Piynar’s layout work, from transcribed data, reference schemas, bindings, HUD and glare contributors, media, external services, optional tools and runtime dependencies.
- [Origin](../../../LICENSING.md), [adaptations](../../../GEN2_IMPROVEMENTS.md), [notices](../../../../NOTICE.md), [historical thanks](../../../UPSTREAM-ACKNOWLEDGMENTS.md) and [third-party texts](../../../THIRD-PARTY-LICENSES.txt) remain intact. People groups the original names and contributions. Licenses exposes 18 original documents offline, including the full acknowledgment source with links, GPL, additional terms, naming policy, fonts, schema licenses, media and data provenance. No new clearance or distribution conclusion.
- Research groups public project names from existing ecosystem comparisons and all twelve specialist plans. Listing a reference confers no adoption, permission, activation or endorsement. No private source material was copied. No provider, dependency, sharing, persistence or timer policy changed.
- **Ten distinct focused passes** across Dev.ps1 Test filters. The three credits::tests checks cover attribution separation, all four switches, both Welcome outcomes, both original support URL commands, credits return, enabled and disabled dismissal, and scrolling at 440 × 375 and 460 × 390. The 480 × 390 credits_about_reader test activates the actual About row, reaches the last Research and People entries, opens the GPL, returns, displays the complete historical source and closes the reader. Four support::tests checks cover ten visible seconds, background pause, startup exclusions and names. Two support_reminder checks cover About gating, failed saves, reload and restoration.
- The first compile needed Debug on the scroll key. An initial About assertion overscrolled a heading and now checks the final acknowledgment paragraph. The first captures prompted singular count fixes and explicit isolation wording. Final About, inventory and setup checks passed after these changes. No unrelated navigation suite. The harness intercepted URL commands without opening browsers. Native input, assistive technology, other DPI and accents, actual live startup, and all earlier acceptance limits remain open.
- Follow-up shared meter through report preparation moved from 37% to 73% five-hour and 38% to 43% weekly. C/D free moved from 62.18/198.26 to 62.01/198.26 GiB. Dev preflight retained required reserves. No Release, playable replacement, version change, production or game change, merge or Core work.

## Original shell package

## C01 entry inventory

| Base trigger and placement | Revised target and effect to check |
|---|---|
| [Shell](../parity/SHELL.md) app.rs sidebar, draw, open_workspace, save. Direct rows one click, independent headings one, search type then arrows and Enter, drawer adds Navigation. Compact grid even on rail, rail search can persist expansion. | Same direct entries and groups, additional labeled rail menus, transient directory, Escape to opener, current Page and explicit preference survive. List owns scroll separately from page. |
| Account text, initials and dots one click each, rail account one or context menu. Clipped fixture identity. | Same targets, full identity on hover and menu, existing ship, location, fuel with 1 decimal / integer capacity t. Check bottom access. |
| page_header journal phase, game state and EDDN tooltip, balance including est. and transaction times. Isolated LoadGame appears Live. Notices above content, save failure and retry. | Preserve data, clarify phase and disconnected state, retain notice actions without consuming whole workspace. [Settings](../parity/SETTINGS.md) and [Accounts](../parity/ACCOUNTS.md) retain shortcuts, preferences, consent, provider and recovery handlers. |
| Welcome and support modals fixed width, no scroll. Close below 500 pt viewport. | Same choices, links, timer, dismissal and save restrictions, fit client and bound overflow. |
| [Ask](../parity/ASK.md) confirm_route proposal with 96 pt waypoint scroll and unwrapped approval pair, session_usage toolbar menu with unbounded grid. | Existing one-click decisions and stable waypoint scroll, height/width containment for usage with all counters and qualifiers. |

## Regional reconciliation

The [register](../UI_PARITY_REGISTER.md) supplies each row's source index, branch conditions, placement and required checks, including all child controls, inspectors, context menus, confirmations, loading, empty and error states. **Verified** below covers only the stated observation in the cited package. Visual evidence covers the rendered fixture only. Behavioral evidence covers the listed effects only. Every other item or state in each linked span is **Unverified**, including native equivalents of egui inputs. **Missing** identifies absent evidence or functionality explicitly below. No known new destination omission. No waiver.

[Integrated heads, technical closures and owner decisions](../../../CURRENT.md) govern over earlier reports. **Owner-approved disposition** applies to the [02A visual foundation](../DESIGN-02A_PARITY.md) within its accepted scope and [PR 62's individual review substitution](https://github.com/Shadowgar/Praetorium/pull/62#issuecomment-7658112136) only as recorded. The [02A authorization](https://github.com/Shadowgar/Praetorium/pull/60#issuecomment-7655331999) and 01–06 provisional integrations grant no full parity or requirement acceptance. No review exception here.

| Region and reuse | Verified observation | Unverified follow-through |
|---|---|---|
| [02A Dashboard](../design-02a-r6/README.md) | Native decision, commander and holdings layouts, stale and unknown examples | G1 first-view data in all geometries, conditional media, current ship and live freshness |
| [02A Ask](../DESIGN-02A_PARITY.md) | Native multiline draft shared across split resize, scoped Stop fixture | IME, long transcripts, live provider failures and cancellation, full proposal dispatch |
| [02A Objectives](../DESIGN-02A_PARITY.md) | Accepted, blocked and settled captures distinguish attributed Vista receipt and unknown batch attribution. Saved scroll regression | All criteria, persistence failures, independent scroll over time, natural recovery |
| [02A Settings](../design-02a-recovery-r5/settings-narrow.png) | Section jumps and native Light restart | Every conditional option, game folders, voice and picker effects |
| [02A Accounts & sync](../DESIGN-02A_PARITY.md) | Isolated Frontier guard, mocked account actions and credential checks | Real authorization, endpoint freshness, disconnect, sync and session-specific consent |
| [01 Navigation](../design-02b-01/README.md) | Route and carrier views, progress and invalidation tests | Live arrival, administration, clipboard and all route returns |
| [01 Galaxy map](../design-02b-01/README.md) | Camera, cluster picking and layers fixture | Combined layer, overflow, selection and short inspector |
| [01 Exploration](../../../CURRENT.md#integrated-design-02b-01-evidence) | Corrected History minutes at 720 × 600 and survey selection | Dense notes and live history, remaining tour and Codex paths |
| [01 Exobiology](../../../CURRENT.md#integrated-design-02b-01-evidence) | Localized and untranslated captures, bonus uncertainty and clear/cancel fixture | S08 short sampler codes cannot prove identity, live sample and settlement |
| [02 Market](../design-02b-02/README.md) | All eleven tab choices activated, in-memory preference updated. See breakdown below | Real prices and service effects, native menu and clipboard |
| [02 Mining](../design-02b-02/README.md) | Injected results, radar note changed and retained across resize | Live radar, rig and lookup states |
| [03 Fleet](../design-02b-03/README.md) | P1 correction, narrow final modules 22–24 captured, fixture returned to copy and selected wide roster | Dense native return, Plan/Buy and full modifiers |
| [03 Engineering](../design-02b-03/README.md) | G3 wishlist, Materials, pin and trader request | Full recipe, engineer and synthesis variants |
| [03 Fleet carrier](../design-02b-03/README.md) | Stale/unknown switch, Gamma route and selector keys | Live management. Separate upkeep field Missing at baseline |
| [03 Colonisation](../design-02b-03/README.md) | Depot switch, supplier copy, hide/cancel/restore | Live deliveries. Direct supplier route action Missing at baseline |
| [04 Missions](../design-02b-04/README.md) | Queue/history ends, Undo and commander cutoff, Gold to Market | Expired journal-active offers can enter stack estimates. Preserve S03/S10 and S11 load review |
| [04 Combat](../design-02b-04/README.md) | Duplicate suppression, filter and guide, final sector and return | Live remote reports, all links and plot/copy |
| [04 BGS & Powerplay](../design-02b-04/README.md) | Four periods, UTC boundaries, faction 30 and return | Real tick changes, inherited Crime bucket and Powerplay evidence |
| [05 Logbook](../design-02b-05/README.md) | Aggregate selection and JSON command, 100,000-entry bounded row fixture | Concurrent index refresh, worker recovery |
| [05 Statistics](../design-02b-05/README.md) | Ten ship sorts and details, populated date fixtures | All coverage, chart hover, real history, S08 malformed nonfinite numeric strings in Career. Earlier pairs precede click correction |
| [06 Bindings](../design-02b-06/README.md) | Fallback, conflicts, 1,003 actions, inverted axis and disposable HTML | Native populated short view, controllers, browser and export failures |
| [06 HUD & cockpit](../design-02b-06/README.md) | Disposable matrix, glare, calibration and conflict cases | Real game effects and protected recovery. Three ignored dimmer cases remain |
| [06 overlays](../design-02b-06/README.md) | Native demo windows, sampled hit test and foreground | Game focus, click-through, drag, transparency, extreme content, headset. Earlier stage images predate final changes |
| [07 shell](../parity/SHELL.md) | See changed-state record below and [02A shell](../DESIGN-02A_PARITY.md) for retained dispatch | All other header, startup, recovery, notices, support, alert, About/update, AI activity and toolbar combinations |

### Market detail

[02 closure](../design-02b-02/README.md) supplies the figures and original versus corrected captures. Each entry has Verified tab activation. Unlisted behavior stays Unverified.

| Tab | Further Verified evidence | Unverified |
|---|---|---|
| Find commodity | 36 rows, inspector return, Latest prices | Station text versus adjacent row activation baseline |
| Shopping trip | Beta copy command and Follow | Complete live purchase sequence |
| Abnormal prices | Source placement | Conditional price anomalies |
| Run planner | Pinned cargo waypoint and sell note | Live run and refresh |
| Sell my cargo | Gold age and demand, sort, menu, station and commodity jumps | Native menu and realized proceeds |
| Trade routes | Source placement | Replanning and live follow |
| Services | Source placement | Conditional filters and results |
| Mining hotspots | Source placement | Live lookup and routing |
| Price alerts | Source placement | Trigger and delivery |
| Station | Stations 501 and 502 targeted | Complete history and cross-page return |
| Database & feed | Disposable import, failure and cancellation | Live EDDN and network import |

## Integrated interface acceptance matrix

Each row remains **Unverified** beyond the evidence cited above. Missing native evidence holds acceptance. Track all 181 existing IDs in place, P01–P12 in sequence, STR-14 deferred, DIFF-01–07, CMI-01/PAS-01, pending targeted Cognitive Core analytical-routing correction (not accepted or implemented by this migration) and all [finding placements](../../../CURRENT.md). Preserve earlier limitations even where this summary cites only a representative example.

| Gate | Reuse | Required evidence and responsible checkpoint |
|---|---|---|
| C01/C02/G1, S08/S18/S19/S20/S21 | Package first views, harness widths and corrections above | Technical evaluation on dedicated Windows 100%, 125% and 150% DPI at app 100%, actual maximized client and ±1 boundaries, zoom/monitor transitions, restart, alternate accent/contrast, both themes, short, mixed scripts, dense and exceptional states. Record first-view bounds and every retrieval step |
| S12 input and accessibility | R5 native draft and settings trials, egui output commands | Keyboard-only traversal and return, IME, screen reader names/order, tooltips, system clipboard, real popups, dialogs, file pickers and assistive technology |
| S11 performance | Virtual Logbook and Bindings bounds, limited tall fixtures | Sustained replay, live indexing, large Missions and filter scans, long conversations, dense overlays, memory and repaint timing |
| Gameplay and S10 | Synthetic mission evidence and scoped older owner trials | Real commander, attribution, journal continuity, mission recovery, ordinary use and later per-ID and full-loop signoff |
| S13/S14/V03 services | Isolated gates and mock responses | Separately authorized live services, stale/error/cancel, scoped authorization, revocation and secrets. Keep EDDN/Spansh boundaries, provider holds and separate Inara snapshot permission |
| S16 protected operations | Disposable file and ownership tests | Authorized recovery environment for backups, checksums, conflicts, restart, failed restore and ignored cases. Preserve update/signing and distribution gates |
| Native overlay | 06 demo and hit samples | Real game focus, lock/unlock, drag, click-through, anchors and transitions |
| S15 rights and release | Existing catalogue hashes and notices | Coverage, attribution and distribution rights plus separate release qualification and publication authority |
| Devices | Existing desktop and VR demo renderers | Separate VR/headset, XSOverlay and G2-014/G2-015 pairing, consent, revocation, disconnect and real-host checks |

### Proposed owner gameplay evaluation

Only after separate authorization of a distinct **0.1.0-alpha.16** integrated playable checkpoint, use a normal session and the usual commander. A new candidate would distinguish integrated migrations from the retained alpha.15. No new credentials, protected writes or test trips required.

1. Start normally. Compare location, ship, fuel, balances and freshness with the game. Open the workspace needed for today's activity, try search or a group and return to the original task.
2. Ask a normal question and check the current objective. Switch to a relevant specialist during travel, trading, surveying or mission work. Check the draft, selection and scroll on return. Report anything obscured or unexpectedly changed.
3. When a jump, sample, sale or reward naturally occurs, compare progress and the recorded result. Note any stale or misleading estimate. Observe ordinary overlay behavior only if already enabled.
4. On the next ordinary launch, check the chosen appearance, destination and mission continuity. Report the action, expected and observed result and approximate window size. Conditional cases that did not arise stay open. Technical evaluators handle synthetic edge cases.


## Shell implementation and verification

[app.rs](../../../../crates/nexus-app/src/app.rs) keeps the 254/76 pt shell and R6 workspace minima after gutters. Explicit collapse persists when looking up a destination. Direct rail icons remain in order with full-width hit areas in the final group. Additional group buttons open labeled menus. Group state stays independent for the session. The active marker survives folding. The footer reserves room for the account menu, avatar, fuel and Settings. The long name uses measured ellipsis with full text in details. In short clients, header and list scroll together above the footer. Larger clients keep the header fixed. Both use separate sidebar offsets, independent of page scrolling. No workspace table, dataset cache or page scroll owner changed.

The journal capsule distinguishes isolated replay, and the EDDN tooltip follows connection state. The balance calculation, estimate marker, exact hover evidence, sent/queued counts, pause controls, alerts, overlays, subtitles and service gates retain their sources. AI usage has local overflow. [Notices](../../../../crates/nexus-app/src/notices.rs) wrap actions and the shell limits the stack to 40% of available height. [Welcome](../../../../crates/nexus-app/src/pages/welcome.rs) and [support](../../../../crates/nexus-app/src/support.rs) reserve the final action row outside scrollable content. The support timer and dismissal policy remain in force. [Ask route approval](../../../../crates/nexus-app/src/pages/ask.rs) uses wrapping shared buttons with the same return values. No change to Objectives, Dashboard, specialist pages, providers, permissions, version or installation.

### Native evidence

Windows restored client, 1920 × 1080 display, 1920 × 1020 work area, native 120 DPI (125%), Windows text 100%, app zoom 100%, Orange, Settings at origin. Existing muted screenshot mode, fresh D-drive isolated homes, synthetic journal from 05 with a longer fixture commander. All sizes read from GetClientRect and matched PNG pixels. All listed processes exited 0. The capture script did not send the intended clicks for the menu or drawer. The images evidence resting states only.

| State | Pixels / logical points | Before | Revised |
|---|---|---|---|
| Collapsed dark | 1250 × 575 / 1000 × 460 | [Rail](before-rail.png) | [Group affordance and anchored footer](after-rail.png) |
| Expanded light | 1440 × 650 / 1152 × 520 | [Name cut off](before-account.png) | [Ellipsis, menu space, Replay and 123,465,951,472 Cr est.](after-account.png) |
| Narrow dark, collapsed preference | 900 × 750 / 720 × 600 | [Navigation](before-drawer.png) | [Trigger and 123.47 B Cr est.](after-drawer.png) |
| Support-close, dark, collapsed preference | 900 × 625 / 720 × 500 | [Close missing from viewport](before-support.png) | [Bounded reminder](after-support.png) |

Base Debug SHA-256 `3982cbcf336cc0f442b48d7fa5b8ba29a441c7d3626dcb18a2d5998bf4df6b60`. First three revised captures used `c474d0f8133307a10dc95ea83b541c4fd01e651c56931e53ace046e919b30df4` before the focus, header capacity and popup refinements and final support footer. No native traversal, complete clipping audit, alternate accent, 100% or 150% DPI claim. The rail viewport can end partway through a scrollable row. The content below the fold requires scrolling.


Revised support Debug SHA-256 `6ae8613060a28ef10278e7ff7fa0eca621c29408fdd7a8594bf8b2d3787e6295` predates the last rail-search focus adjustment. Close fits. The reminder's acknowledgement and dismissal preference now scroll with the credits when space runs out. Verify the ordinary writable and failure cases independently.

### Focused verification and resources

[Shell fixtures](../../../../crates/nexus-app/src/shell_tests.rs) use the existing interaction harness. The navigation test runs itself alone in a child process because isolation and data home are process-wide. It removes any inherited home override, starts with a fresh isolated profile and empty journal folder, and uses eframe test context. No OS input or clipboard claim.

Rust 1.100.0, locked incremental Windows Debug via `tools/dev/Dev.ps1 Build`. Dev preflight required 55/60 GiB free C/D for Build and 50/65 for Test, including estimated peaks and the 50/30 reserves. Start 62.22/198.59 GiB, 62.20/197.97 after support capture. Target and fixtures stayed on D. No cleanup or Release. Retained alpha.15 SHA-256 `98b1edd5d2ec783d810f02d5b57787eb29fa43052f32e4d89f75ca9bc1a096ec` verified on C, rollback artifacts untouched. Existing manifest warnings remain. A double reference on an attribution tooltip failed compilation during refinement. Corrected before the successful support build.

Dev.ps1 Test filters and scope, across incremental revisions:

- `design_02a_r6_navigation` passed 1, all integer widths 720 through 2048 for Auto, expanded and collapsed, before expressing the same minima as body widths.
- `sync::tests::` passed 7 including independent consent, defaults, paused uploads, effective evidence, queue and Inara gates. `model_gate_preserves`, `fixture_switches_preserve` and `design06_preview_xml_and_disposable_override` passed one each. No real provider, upload or game operation.
- `support::tests::` passed 4 for timer, startup and attribution. `design07_sheets_and_confirmation` passed at 720 × 420 for Escape followed by Close returning ThisTime, and at 242 × 360 for both route decisions returning the expected booleans. No route installation or persistent dismissal inferred.
- The initial navigation test reached the directory and exposed lost focus after Escape. The next check exposed ignored typing after opening. Both requests now follow modal layer ownership.

- Final `design07_navigation` passed. Enter selected each of the 22 Page identities from the local directory. Up and Down changed the Fleet match. Two headings folded independently. Pointer selection opened Objectives directly and through the Workspace flyout. Escape closed the flyout with focus present. Rail search accepted text, preserved collapsed preference and returned focus to the same trigger on Escape. At 360 pt height a wheel exposed HUD & cockpit, Settings and Accounts remained actionable, initials returned to Dashboard and dots opened the account route. At 720 × 600 the drawer selected Dashboard. Retry cleared the simulated failure flag and wrote disposable settings, Close removed the synthetic notice, and eframe storage read back Page and appearance. This checks serialization, not an OS restart. The R6 width filter also passed again after the capacity edit.

**17 distinct passes** across focused filters. The final focus change compiled under the locked test profile. The last standalone Debug capture precedes it. No broad suite. At final local verification free C/D was 62.19/198.26 GiB. Shared usage moved from 0% to 29% five-hour and 32% to 37% weekly through verification. See PR for handoff reading.

### Review boundary

Visual quality and usability have representative evidence for name handling, footer access, scroll and support closure. Intelligence and accuracy retain native calculations and evidence with a corrected replay label. Functionality has bounded input and guard coverage. Performance retains bounded lists and existing virtualized workspaces, with no sustained-load claim. Unverified shell cases include alternate entry and return combination beyond the tests, actual native keyboard, group and context popups, rare header combinations, live queue control, no-journal Welcome effects, support dismissal persistence, update recovery and cross-mode scroll continuity. Full parity, technical, visual, owner gameplay and distribution gates remain open. Hosted Windows compile waits for ready status under the existing workflow. Independent oversight and normal exact-head review are required.
