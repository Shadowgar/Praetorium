# Alpha.16 fixed Dashboard · Revision 4

Development checkpoint for [PR #69](https://github.com/Shadowgar/Praetorium/pull/69). [Research and design decision](RESEARCH.md) · [R3 independent oversight](https://github.com/Shadowgar/Praetorium/pull/69#issuecomment-7681105533) · [previous access map](../revision-3/README.md) · [original inventory](../../parity/DASHBOARD.md).

**Compare at the same resolution** — [Revision 3 ship](../revision-3/monitor.png) and [Revision 4 ship](monitor.png). Both are isolated, maximized 1920 × 991 client captures at 125% native DPI, app zoom 100%, dark theme, expanded sidebar. R3 Debug source `16193c7f671097c014df86b7cb85dc46cbd08fbe`, SHA-256 `451e0d0e0278160bdda7ea7bc479d7e526241bc79aeee9742171b508c0b1b502`. R4 code source `8cf800255747c334ad2ab9bfd91cd9e687d15da2`, locked Windows Debug executable SHA-256 `9f8f99e1357677b4a083f35c40a9b8a8d0b8ed9a753927564ac3e8101a64d9af`. Only evidence and documentation follow the code checkpoint.

## Corrections and access

| ID | Change | Verification and limits |
|---|---|---|
| R4-01 | Core retains the last admitted cockpit observation, receipt time and scope. The game process, watcher problems and observation age are independent. | [Recent](monitor.png), [retained](retained.png), [earlier warnings](history.png), [missing](unknown.png), [offline](offline.png), [on foot](foot.png), [SRV](srv.png). See continuity rules below. |
| R4-02 | Explicit drive activity, gear, ship lights, flight assist, cargo scoop, hardpoints, silent running and mass lock states. Selected group A–K maps to observed indices 0–10. Other indices stay labeled and missing stays unknown. | [Full ship details](details.png) explain FSD, SC, allocation, activation, observed times and fire group semantics. No inference of readiness or shield strength. |
| R4-03 | The upper gap now holds the name beside its image, range, registration, shield icon and flight context. The lower strip is part of a measured grid with column and row separators, symbols, captions and state values. Condition bars and power allocation remain distinct. | [Dark](monitor.png), [light](light.png), [warnings](warning.png). Offline panels use recorded loadout and rebuy when available. Empty objective groups the invitation, creation and saving explanation. Fixed positions, no gameplay rearrangement. |
| R4-04 | Owner-confirmed centralized Frontier credit. Removed repeated captions from Dashboard imagery and retained tooltip, source records and notices. Credits & licenses → Sources identifies ownership and usage. Licenses → Game media retains provenance and restrictions. | [Credits](credits.png). No contrary asset-specific requirement identified in the repository. Owner interpretation only, no independent legal determination. No changes to unrelated workspaces. |
| R4-05 | Measure the action with actual font layout before sizing and wrapping. Keep immediate decisions, warnings and readings above secondary details. Short clients shed image, context and switch rows first. The R2 composer retains its own expansion and input behavior. | [Portrait draft](draft.png), [small draft](multiline.png), [short warning](short.png), [long identifiers](long.png). Open the relevant card for full text or switch inventory. |

### Field parity

The R3 access map and original obligations carry forward. No separate command surface.

- **Shell and location** — Balance stays in the toolbar. Profile beside Current location opens commander identity, legal/game mode, ranks and progress, engineers, squadron, applications and Powerplay. Account menu → Commander profile remains available. Location opens body, station, services, scans, system and Navigation. Compact rail identity and Activity / Logbook outside the permanent Dashboard reflect owner direction. The older first-view G1 exceptions still require oversight disposition.
- **Finances and holdings** — Balance change, income and spending remain separate. Session opens exact credits, times, counts, duration and observations. Holdings opens unsold cartographic and biological estimates, uncertainty, inventory, materials, locker, fleet, depots and carriers. Estimates are separate from realized credits.
- **Objective** — Editable empty state opens a draft. Saved selection, loading, unbound, unavailable and read-only states retain their respective routes. Current mission, scoped cached advice, saved checklist or review action precedes title and progress. Details keep explanations, source, time and separate journal contract with Missions access. Objectives → Mission progress → Activities and evidence retains timeline and recovery. Terminal history stays historical.
- **Ship** — Select the card for full identity, model image, registration, range, loadout, value, rebuy, engineering, exact condition, cargo remaining, reservoir when reported, legal state, shields, flight, FSD, selected group, gear, lights, night vision, flight assist, cargo scoop, hardpoints, HUD, silent running, fuel scoop, mass lock, supercruise overcharge and assist, wing, NPC crew and SYS/ENG/WEP. Fleet remains a direct route. The grid reports observations and offers no controls. Missing capacity or telemetry is not zero.
- **Travel and survey** — Navigation distinguishes mission or suggested destination, plan and waypoint, journal next jump, endpoint and remaining travel. Recorded survey preserves coverage, biological signals, mapping total and remaining potential, local services and direct Exploration and Exobiology. Exact estimates stay in details. The [outdated mapping discussion](https://github.com/Shadowgar/Praetorium/pull/69#discussion_r4906635711) was answered and resolved after rechecking the R3 regression. Both totals include earned bonuses, with only positive remaining gains for scanned unmapped planets.
- **Conversation** — Plus menu, quick questions, objective conversation, disabled voice explanation, multiline draft, Shift+Enter, Enter, Send and Ask dispatch retained. No new research, consent, budget or provider path.

## Continuity rules

The existing companion watcher tracks file identity, length and write time. Startup and subsequent observations pass through SnapshotScope under the model lock. The shared cockpit tracker consumes these outcomes. An interrupted read cannot manufacture new data. The tracker records source and active generations, session start, verified FID, ship ID and measurement boundary. New observations require explicit Flags2, the main ship, no conflicting vehicle flags or passenger evidence, an active logged-in commander and a timestamp strictly later than journal, session and ship boundaries. Future snapshots are rejected. Recorded fuel also checks vehicle flags. A journal-confirmed multicrew host in the main ship keeps their own fuel measurement. Guests remain excluded and the switch panel stays conservative for multicrew.

Recent means observed at most 30 seconds ago. It does not certify a heartbeat. A later journal event, failed read, uncertain feed or expired age can demote the same scoped reading to Last observed. Details separate earlier hazards from active warnings. A duplicate timestamp cannot renew first receipt or end an interruption. A fresh valid observation can recover. Identity, vehicle, menu, logout and process boundaries retire the sample. After confirmed process loss the same generation cannot resume it. Offline playback cannot supply current switches. A prior observation that never passed admission cannot be reconstructed from a lone old file. Rapid changes between polls may be missed.

No second watcher, event publisher, service, pairing or input execution. The app's existing process detector remains authoritative for observed process absence. Only read-only presentation consumes this projection in R4. The research report distinguishes possible later synchronization from implemented behavior.


## Windows capture register

All 25 images are native client PNGs from the isolated Debug screenshot path. These are synthetic journal replays and fixture objectives. The ship demonstrations inject a labeled simulated observation into that preview. Location, holdings and observations are separate inputs, so a docked replay can show simulated flight or hazard states. No owner gameplay or fresh live feed is represented.

Windows 11 Home build 26300, one 1920 × 1080 display, work area 1920 × 1020, 120 DPI (125%), Windows text 100%. Default below is maximized 1920 × 991 pixels, 1536 × 792.8 logical points, app zoom 100%. Sidebar state varies. Neither Windows scaling nor monitor settings changed.

| Case | Evidence | Readout |
|---|---|---|
| Active ship | [Dark](monitor.png) · [Light](light.png) · [Details](details.png) | Check identity beside the thumbnail and the final row of four switch cells against [R3](../revision-3/monitor.png). Full labels remain in details. |
| Warning lifetime | [Simultaneous](warning.png) · [Retained](retained.png) · [Previous only](history.png) | Earlier hazards leave the current warning area. Prior time and context remain available. |
| Scope | [Missing](unknown.png) · [Offline](offline.png) · [On foot](foot.png) · [SRV](srv.png) | Recorded ship facts survive separately from current switches. |
| Objective and travel | [No objective or plotted route](monitor.png) · [Active](offline.png) · [Accepted mission](accepted.png) · [Blocked](blocked.png) · [Destination](route.png) | Compare the lead action, contract and next destination. |
| Session extremes | [Empty](empty.png) · [Settled](settled.png) · [Mixed](mixed.png) · [Long ship name](long.png) | Check first use, historical context, holdings and elision. |
| Attribution | [Credits and licenses](credits.png) | Frontier ownership is centralized. |
| Landscape | [Warning](small.png) · [Multiline](multiline.png) | 1280 × 800 pixels, 1024 × 640 points. |
| Short | [Multiple warnings](short.png) | 900 × 750 pixels, 720 × 600 points. Compact body and collapsed chrome. |
| Portrait equivalent | [Ship](portrait.png) · [Long objective and draft](draft.png) | Requested 800 × 960 points, actual 1000 × 1080 pixels, 800 × 864 points. Window height was constrained. |
| App zoom | [80%](zoom80.png) · [120%](zoom120.png) | 1920 × 991 pixels at 1920 × 991 and 1280 × 660.67 points. Similar pixel density to 100% and 150% respectively. Native Windows 100% and 150% remain untested. |

### Inspection and remaining evaluation

- **First-time commander** — The creation button and saving explanation stay together. The observation label separates replay from a current report. A first-time pilot may still need details for SC, SYS, ENG and WEP.
- **Visual critique** — In the ship card the identity row now uses the former upper void. The last switch row uses the lower strip. Dividers, symbol, label and value distinguish a state from a clickable command. Room remains on purpose in empty and offline cards where filling the space would imply extra data. Long secondary names can shorten. Verify familiar ships, bright scenes and reading distance in ordinary play.
- **Interaction and accessibility** — Short clients prioritize action, warnings and measurements over decoration. Review caught the short-body cutoff and a narrow unknown-shield label. The compact branch and reduced unknown-label size address them. Controls retain existing focus and naming conventions. Switches are descriptive, with text as well as color. Warning text against the card palette measured about 8.4:1 dark and 7.04:1 light. This is a palette check, not an audit of every rendered surface. Keyboard-only traversal, assistive technology, live update cadence, performance in play and physical portrait hardware remain owner or independent checks.

All 181 requirements, finding placements, P01–P12 order, STR-14, DIFF-01–07, CMI-01/PAS-01 and outstanding acceptance obligations carry forward. No fixed baseline, gameplay acceptance, adaptive layout experiment or Objectives redesign is implied.

## Disposable local preview

On the configured Windows development machine use a fresh PowerShell process, an empty disposable home and only the synthetic fixture. Check the Debug digest above first. Close the app and shell normally. Fresh homes can show onboarding and have no seeded objectives. Never point this command at production storage.

```powershell
$ErrorActionPreference = 'Stop'
$exe = 'D:\PraetoriumCargoTarget\debug\Praetorium.exe'
$fixture = 'D:\PraetoriumTest\audit02-responsive-20261212\extended'
if ((Get-FileHash -LiteralPath $exe).Hash -ne '9f8f99e1357677b4a083f35c40a9b8a8d0b8ed9a753927564ac3e8101a64d9af') { throw 'Unexpected Debug executable' }
if (!(Test-Path -LiteralPath $fixture -PathType Container)) { throw 'Missing replay fixture' }
$env:PRAETORIUM_HOME = Join-Path 'D:\PraetoriumTest' ([guid]::NewGuid().ToString())
New-Item -ItemType Directory -Path $env:PRAETORIUM_HOME
& $exe --isolated --mute --page Dashboard --journal-dir $fixture
```

For screenshot-only Status demonstrations use a disposable copy of that synthetic journal without Shutdown, in a separate temporary folder. With the same isolation flags add `--screenshot <fresh-png-path> --shot-delay 2.8 --size 1024x640 --shot-sidebar collapsed --shot-theme dark --tab dashboard-r4-warning`. Other simulated tabs are `dashboard-r4-ship`, `dashboard-r4-stale` and `dashboard-r4-foot`. Use `dashboard-r4-draft` to preview unsent text. All overrides require Debug, isolated mode and an active screenshot job.
