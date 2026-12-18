# Alpha.16 fixed desktop Dashboard

See [Revision 4](revision-4/README.md) for the current evidence and access map. [Revision 3](revision-3/README.md) preserves the prior comparison. [Revision 2](revision-2/README.md) records the previous checkpoint. The captures and hash below describe the initial submission.

Development preview for independent oversight and owner visual evaluation. Compare [R6](../design-02a-r6/final-wide.png). All 181 IDs, finding placements and existing acceptance gates remain open where previously outstanding.

## Native Windows evidence

Synthetic isolated journal replay at 120 DPI (125%), Windows text and app zoom 100%. Client pixels and logical points, excluding OS chrome.

- [Dark](dark.png) and [light](light.png) maximized 1920 x 991 / 1536 x 792.8 expanded
- [Small light](small.png) 1280 x 800 / 1024 x 640 rail
- [Portrait equivalent](portrait.png) 1000 x 1080 / 800 x 864 rail, OS constrained requested height

Use 1024 x 640 landscape or 800 x 864 portrait with rail as provisional tested minima for this fixture. No universal minimum established. All panels and bottom controls visible without outer scroll or apparent collisions in these samples. Narrow summaries elide long text. Open details for full readings. Larger zoom, additional notices, shorter bodies, extreme text and different DPI may clip and need separate evaluation. No device or live gameplay claim.

## Access map

| Former reading | Access |
|---|---|
| Heading and commander | Breadcrumb, Profile for identity, legal state, mode, engineers, ranks and progress |
| Location, scans, station, services, body, system, unsold estimates | Current location or Local opportunities, then System or Location details. Opportunities show recorded dock services only |
| Balance, change, income, spending, elapsed time, flight and mission counts | Toolbar and Finances & session, Session details for exact timestamped observations |
| Fleet, materials, locker, carriers, depots | Holdings |
| Ship identity, media, attribution, range, rebuy, engineering, value, fuel, hull and cargo | Active ship, then Fleet & inventory |
| Objective, confirmed progress, source, time, recommendation or checklist | Active objective details. Journal contract and delivery/kill counts remain separate there, with Missions link |
| Mission evidence | Objectives, select active objective, Mission progress and Activities and evidence. Same mission view and timeline renderer by source inspection |
| Recent activity | Activity / Logbook |
| Quick questions and objective conversation | Plus menu. Disabled microphone tooltip identifies unavailable dictation |

## Checks and preview

Dev.ps1 Test -Filter fixed_dashboard passed 3 tests. Rectangles disjoint and composer bottom aligned across five body samples from 720 x 480 to 1700 x 1000 (geometry only). Rendered input verified Profile open/close and Navigation dispatch with long names, offline and missing records, Enter once and busy draft retention. Native replay shows last-known fuel. Ask target, consent and budget dispatch unchanged by inspection. Other links, IME, live submission, provider permissions and complete evidence retrieval still need interactive verification.

On the configured workstation use the existing Debug executable with a new disposable home in a fresh PowerShell process. Use only the synthetic fixture. Close the shell afterwards.

```powershell
$env:PRAETORIUM_HOME = Join-Path 'D:\PraetoriumTest' ([guid]::NewGuid().ToString())
New-Item -ItemType Directory -Path $env:PRAETORIUM_HOME
& 'D:\PraetoriumCargoTarget\debug\Praetorium.exe' --mute --page Dashboard --journal-dir 'D:\PraetoriumTest\audit02-responsive-20261212\extended'
```

Fresh profiles may show onboarding and lack seeded objectives. Debug SHA-256 a71e7a501fd401c7158fdb7372201a8b1c045a738628b1c4577080e6ddea58b5.
