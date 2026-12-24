# Fixed desktop Dashboard · Revision 3

Internal alpha.16 development preview on [draft #69](https://github.com/Shadowgar/Praetorium/pull/69). For independent oversight and owner evaluation. No fixed baseline, live gameplay or release acceptance. Compare [R2](../revision-2/README.md), [R6](../../design-02a-r6/final-wide.png) and the [parity register](../../UI_PARITY_REGISTER.md).

## Correction register and field access

Baseline [20eb302](https://github.com/Shadowgar/Praetorium/tree/20eb302d3df8c8f4904f0b84d44973466a493a7a), Debug SHA-256 `4770370060e8eb45ac4e3e8bb2e3e9a46346ba23f6b8ff63911e65bdb96596c6`. IDs refer to the [owner-approved review](../../ALPHA16_DASHBOARD_UX_REVIEW.md). Workspace arrows switch pages. Selecting a summary opens details with Close and Escape. Navigation opens the existing workspace directly.

| DASH-UX | R2 field or concern | Revision 3 first view and retrieval |
|---|---|---|
| 01 | Empty objective | Invitation and one-click Create objective open the existing editor when editable and empty. No save or activation. Otherwise select a saved goal or see loading, unbound, read-only or unavailable guidance. Preserve drafts and confirmations. |
| 02 | Balance, change, income, expenses, assets | Balance stays in the shell. Session finances separates change from income and spending. Open once for full credits, observations with local times, plot, elapsed time, mission and flight counts. Holdings shows unsold cartography and biology estimates separately, flags uncertain sales and opens fleet, inventory, locker, materials, carrier and depot details. No estimated income added. |
| 03 | Help | Hover cards and shortcuts for purpose and destination. Ship details explain allocation and drive limits. Empty and blocked states give next actions. These labels, the editor entry and existing help are extension points for LEARN-01–04. No learning system or narration added. |
| 04 | Active goal, progress and decision | Current accepted mission action first. Review blocked journal coverage or suspended missions in Objectives. Terminal history cannot supply a mission instruction. Otherwise reuse the exact matching cached Objectives recommendation, then a labeled saved step, then direct review. No fresh search. Open details for full title, action, preparation, reason, progress source and observation time where present. Objectives → Mission progress → Activities and evidence retains the timeline. |
| 05 | Location and travel | Location opens system, station, body, scans and services. Navigation separates mission or suggestion, plan waypoint and remaining waypoints, and recorded next jump, final destination and remaining jumps as space permits. Open Navigation for complete route details. No inferred plot. Session distance remains in Session finances. |
| 06 | Local opportunities | Recorded survey gives coverage, biological signals and mapping estimates. Open once for exact current, mapped total and potential gain, local dock services and scan details. Explore and Exobiology are direct links. Missing coverage is not proof of no opportunities. No regional comparison. |
| 07 | Active ship | Smaller genuine image, identity, recorded condition, Status indicators and priority warnings. One click for full model, name, registration, jump range, rebuy, engineering, value, readings, timing and switch details. Direct Fleet link. See observation limits below. |
| 08 | Commander tile | Compact Profile within location, one click to identity, legal state, mode, engineers, ranks and progress. Also account menu → Commander profile. Overview and Accounts & Sync preserved. |
| 09 | Journal contract | Moved out of permanent goal area. Active objective details retain separate contract and delivery or kill counts with Missions access. No inferred relationship. |
| 10 | Density | Three top summaries, balanced objective and ship, then Navigation and recorded survey. Reserve bottom editor height, measure shortcut widths, reduce image and indicator rows when constrained. No gameplay rearrangement or outer scroll. |
| 11 | Details versus workspace | Header shortcuts and existing popout links retain access. Activity / Logbook remains outside Dashboard. The G1 recent-event datum is still absent from the first view. Commander visibility varies with the rail. These alternatives require owner disposition. |
| 12 | Ask | R2 compact composer preserved. Plus menu, quick questions, objective conversation, disabled microphone explanation, Shift+Enter, Enter, Send and draft retention. Replies still go to Ask. |
| 13 | Provenance | Separate recorded, offline, unknown and observed states. No current switch readings on stale or unverified snapshots. Historical progress stays inspectable. |
| 14 | Attribution | [Original Frontier terms](https://forums.frontier.co.uk/threads/elite-dangerous-media-usage-rules.510879/post-7773248) could not be retrieved. No proof that centralized attribution suffices. Kept adjacent credit, image tooltip, Welcome, notices and [source records](../../../../../assets/game-media/README.md). Both PNG hashes match. No legal conclusion. |
| 15 | Verification | See evidence, tests and remaining gates below. |

The first automated review caught a mismatch between earned system bonuses and projected mapping totals. Both views now carry forward earned bonuses and add only positive remaining gains for scanned unmapped planets. A two-body regression covers a completed scan and zero remaining gain after mapping.

## Observation limits

The existing snapshot admission, commander and session logic remain authoritative. The monitor additionally requires a live journal, Current snapshot, nonempty commander FID, login, dated session, active own ship and explicit Flags2. Status lacks a ship ID. The timestamp must follow session start, ship measurement boundary and latest journal event strictly, including after a same-second event. Future times are rejected. Age 30 seconds passes, 31 seconds suppresses switches. Recorded model readings remain separately labeled.

An unchanged file can therefore disappear from the live display even after an unrelated event. The [Status reference](https://elite-journal.readthedocs.io/en/latest/Status%20File.html) describes timestamped replacement updates. It does not make an old file proof of unchanged ownership. No relaxation of R2 freshness or change to journal state processing. The parser preserves the distinction between missing Flags2 and explicit zero for this view. Legacy defaults remain intact.

The [EDDI Status reader](https://github.com/EDCD/EDDI/blob/develop/EddiStatusService/StatusService.cs) corroborates SYS, ENG, WEP order and division by two. Check against [distributor limits](https://elite-dangerous.fandom.com/wiki/Power_Distributor). Display only the ordinary six-pip allocation with each half-unit count in 0–8 and total 12. Missing and unsupported distributions are unavailable. Fire group is the raw index. Shields indicate activation. Clear drive flags do not establish readiness. No inferred charge, heat, speed, throttle, ammunition or continuous module condition.

Flight and drive use reported bits with jump taking priority. Warnings precede identity and switches. Full details include gear, lights, night vision, flight assist, cargo scoop, hardpoints, HUD, silent running, fuel scooping, mass lock, overcharge, cruise assist, wing, NPC crew, legal state and fire group when available. Positive fuel reservoir readings only because omitted and zero share a parser default. Main fuel and cargo can individually fall back to recorded evidence. Capacity comes from the ship record. No free-space value for contradictory loads.

## Native Windows evidence

[Debug source](https://github.com/Shadowgar/Praetorium/commit/16193c7f671097c014df86b7cb85dc46cbd08fbe) `16193c7f671097c014df86b7cb85dc46cbd08fbe`. Local Debug executable SHA-256 `451e0d0e0278160bdda7ea7bc479d7e526241bc79aeee9742171b508c0b1b502`. Evidence commit changes documentation and captures only.

Windows 11 Home build 26300, one 1920 × 1080 monitor, 1920 × 1020 work area, native 120 DPI (125%), Windows text 100%. Raw first-view PNGs from isolated synthetic journal replay, no outer scrolling. The app's own screenshot path captured the full client. Measured pixels exclude window chrome. Default accent. Zoom 100% except where indicated. Maximized M = 1920 × 991 px / 1536 × 792.8 points. Other rows are windowed, with size given in pixels / points. Portrait height was constrained by Windows. Rail denotes collapsed preference unless specified.

| Capture | State | Client and sidebar |
|---|---|---|
| [Dark](dark.png) | Dense checklist, 123 billion credits, incomplete survey, potential mapping gain, no plot | M expanded |
| [Light](light.png) | Simulated overheating, low fuel, interdiction and danger | M expanded |
| [Monitor](monitor.png) | Simulated docked own ship, half-pips and switches | M expanded |
| [Small](warning.png) | Simulated warnings, dark | 1280 × 800 / 1024 × 640 rail |
| [Portrait](portrait.png) | Simulated monitor, light | 1000 × 1080 / 800 × 864 rail |
| [Multiline](draft.png) | Unsent three-line draft, light | 1280 × 800 / 1024 × 640 rail |
| [Portrait draft](portrait-draft.png) | Unsent wrapped draft and long goal, light | 1000 × 1080 / 800 × 864 expanded preference |
| [Empty](empty.png) | No saved objective, dark | M expanded |
| [Accepted](accepted.png) | Active mission and destination without a plot, unknown loadout, dark | M expanded |
| [Blocked](blocked.png) | Recovery review with preserved evidence, light | M expanded |
| [Settled](settled.png) | Historical mission, active goal without current recommendation, dark | M expanded |
| [Route](route.png) | Announced synthetic NavRoute with two remaining jumps, light | M expanded |
| [Stale](stale.png) and [on foot](foot.png) | Simulated rejected observations, dark | M expanded |
| [Long](long.png) | Long station and ship, simulated monitor, dark | M expanded |
| [Mixed](mixed.png) | Synthetic mixed-script name, unmatched image, zero cargo capacity and negative session change, dark | M automatic |
| [Short](short.png) and [short warning](small-warning.png) | Short checklist, dark and simulated warnings, light | 900 × 750 / 720 × 600 rail preference |
| [80%](zoom80.png) | Effective 100% density, dark | Maximized 1920 × 991 / 1920 × 991 expanded |
| [120%](zoom120.png) | Effective 150% density, light | Maximized 1920 × 991 / 1280 × 660.67 rail |

The simulated Status cases use a separate synthetic journal without a closing Shutdown. A Debug-only isolated screenshot override supplies the observation to presentation only. It bypasses live admission for demonstration and cannot establish real ownership, accuracy or refresh timing. Other replay values are independent synthetic data. A cockpit warning can coexist with a recorded docked location in these combined samples. The draft case preloads text and sends nothing.

### G1 observations

The first native pass exposed shortcut wrapping. Wider measured controls resolved it. At 720 × 600 the wrapped shell reduced space for condition data. The compact monitor now gives up the thumbnail before readings. The full image and details remain in the ship popout. Wide panels retain room when there is little or no evidence. Long station, action and service text can elide. Select the card to inspect complete content. Lower-priority switch rows move to details as height falls. No universal minimum established.

Geometry probes cover ±1 around 548, 698, 800, 838, 930, 1018, 1100 and 1440 points, compact height changes, two editor heights and multiple rendered bodies. Nominal sRGB contrast of text, secondary text, caution and warning against the card is respectively 14.08, 8.51, 9.81 and 8.40 to one in dark, and 16.24, 9.87, 6.94 and 7.04 in light. Warning icon and text supplement color. Cards register button names and use accent borders for focus. Individual painted readings do not establish screen reader support.

Only 125% native DPI was available. App zoom is supplementary. Native 100% and 150%, monitor transitions, alternate accent visual checks, exhaustive resizing and scroll restoration, restart, mixed scripts beyond this sample, reward and evidence bursts, sustained performance, full keyboard traversal, copy and assistive technology remain open. No owner display settings changed. No universal fit or accessibility claim.

## Local verification

Locked Dev.ps1 filters passed across this revision. The 119 passing results represent 102 distinct test names after removing overlaps. The final mapping estimate correction was followed by all 17 focused tests, locked Debug compilation, package lint and fresh captures. The broader suite preceded the final compact layout and bonus corrections.

| Area | Filters and passed cases |
|---|---|
| Dashboard | `fixed_dashboard` 17. Rendered routes, popouts, keyboard activation, Escape, objective evidence, creation, cache invalidation, editor preservation, composer, travel, geometry and monitor. |
| Objectives and navigation | `pages::objectives::tests::` 14, `objectives::tests::` 28, `pages::navigation::tests::` 9, R6 navigation 1, five-line draft and scrolling 1 |
| Assistant and storage | Configured provider isolation, pending consent change, raw journal guard, bounded Ask and inactive objective scope 1 each. Settings 23 and core 4. No external model request. |
| Journal and budget | nexus-model `dashboard_` 4, nexus-journal `companion::` 4, nexus-ai `budget::tests::` 4 |
| Notices and settings | Credits 3, changelog reader 1, appearance 1 |

The targeted tests check a valid main cockpit, session/login/commander loss, stale owners, ship swap boundary, SRV, fighter, foot, taxi, both multicrew modes, menu, closed game, replay, missing fields, same-second, future and stale Status. Bit tests include warning combinations, FSD, flight modes, HUD and individual switches. Cases cover missing and invalid pips, half-pips, partial fuel and cargo, zero, absent capacity and inconsistent load. Synthetic observations do not prove live timing.

Rendered pointer events exercise cards, Profile, Create, shortcuts, popup routes, evidence disclosure and the quick question menu. Enter activates focused Navigation. Composer tests cover Enter, Shift+Enter, expansion and contraction, Send, IME coincidence and busy drafts. Scope and consent checks use local tests. The account-menu bridge, contextual hover text and downstream dispatch also received source review. No claim of full OS input, assistive technology, live assistant or gameplay verification.

Rustfmt applied to the new module and selected changed regions. Diff whitespace check passed. Strict `Dev.ps1 Check -Lint` stops at three existing too-many-arguments diagnostics in nexus-ai agent.rs and provider.rs. Locked package Clippy with `--no-deps` for nexus-app and nexus-journal completed with existing warnings. Dashboard findings corrected. No lint suppression or unrelated cleanup.

## Integration and preservation

The previous unmergeable state could not be reproduced. GitHub initially returned unknown while calculating, then clean, with a PR base field older than the actual branch tip. Local merge-tree found no conflict. Merged documentation-only main `8b43e1794382f1666105dad46daba28805061c40` into the feature at `196821530f346fcea6f1d4776cd5521974c10923`. No main write. Hosted Windows compilation normally waits for a ready PR. See the PR for head-specific gates.

Free space in GiB, C/D respectively, started at 61.30/192.09, measured 61.28/190.97 before the initial evidence build and 61.08/190.96 after capture. Final Debug preflight measured 61.06/190.97. Build required 55/60 and tests 50/65 including protected reserves of 50/30. Dev.ps1 checked required space including peak demand. No production profile, V3, journal, game settings, permissions, credential, provider, version, Release or packaging changes. Staged alpha.16 SHA-256 `78fea68788b98510cf9c6709815b5cafefebf1ba0f91238f11bcc687adf1882f` unchanged. All four previous executables under `C:\PraetoriumBuild\build-records\rollback` matched their respective receipts.

All 181 requirements, finding placements, P01–P12 order, STR-14, DIFF-01–07, CMI-01/PAS-01 and outstanding obligations remain. Independent technical oversight, hosted checks, owner visual evaluation and ordinary gameplay are outstanding. No adaptive Dashboard or Objectives redesign.

## Disposable local preview

On the configured Windows development machine use a fresh PowerShell process, an empty disposable home and only the synthetic fixture. Check the Debug digest above first. Close the app and shell normally. Fresh homes can show onboarding and have no seeded objectives. Never point this command at production storage.

```powershell
$ErrorActionPreference = 'Stop'
$exe = 'D:\PraetoriumCargoTarget\debug\Praetorium.exe'
$fixture = 'D:\PraetoriumTest\audit02-responsive-20261212\extended'
if ((Get-FileHash -LiteralPath $exe).Hash -ne '451e0d0e0278160bdda7ea7bc479d7e526241bc79aeee9742171b508c0b1b502') { throw 'Unexpected Debug executable' }
if (!(Test-Path -LiteralPath $fixture -PathType Container)) { throw 'Missing replay fixture' }
$env:PRAETORIUM_HOME = Join-Path 'D:\PraetoriumTest' ([guid]::NewGuid().ToString())
New-Item -ItemType Directory -Path $env:PRAETORIUM_HOME
& $exe --isolated --mute --page Dashboard --journal-dir $fixture
```

For screenshot-only Status demonstrations use a disposable copy of that synthetic journal without Shutdown, in a separate temporary folder. With the same isolation flags add `--screenshot <fresh-png-path> --shot-delay 2.8 --size 1024x640 --shot-sidebar collapsed --shot-theme dark --tab dashboard-r3-warning`. Other simulated tabs are `dashboard-r3-ship`, `dashboard-r3-stale` and `dashboard-r3-foot`. Use `dashboard-r3-draft` to preview unsent text. All overrides require Debug, isolated mode and an active screenshot job.
