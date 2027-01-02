# Phase 08 · Active ship

[Draft PR #69](https://github.com/Shadowgar/Praetorium/pull/69) · Independent technical review passed. The owner explicitly approved Phase 08 visually at `32e76c5e0eba29195d5271482d2dd85aab48ffb7`. Carry compact ship operational-indicator density forward to Phase 11 adaptive composition.

The owner approved [Phase 07R2](PHASE-07R2.md) after independent review at `9ddac3df323a198c970601b2141acf30d2d81edd`. [R1–R9](RECOVERY.md), Phase 06 gameplay acceptance and all other outstanding holds remain open.

Implementation `67db31d7dafe27de9d6eadaac5191293c35f4436`
Windows development executable SHA-256 `9CB85D0A1F75758151CD0E142A145C8BE0D8026A6DB09652463F85EA0DBB7570`
Local review index `D:\PraetoriumTest\Parity08\Candidate\index.html`

## Comparison method

Approved [interactive HTML](praetorium_dashboard_review12.html) on the left, Windows egui on the right. Each client is 1440 × 760 logical pixels in dark mode at 125%, captured at 1800 × 950. As in 07R2 the HTML shell excludes its 40 px scenario strip. Dialog crops are centered. The seven native cards come from ordinary interactive launchers. Detail pictures use the isolated capture driver. These are different synthetic datasets. Compare structure and meaning within Active ship, including unavailable values.

The HTML uses a 17 px ship name, 8 px stack gaps, 7 × 11 px reading gaps, 15 px monospace values and 5 px tracks. Unknown tracks are striped. Retained bars are grey. Shield and allocation divide the inset roughly 41/59. Each distributor has four 10 px blocks with 2 px gutters. Full flags use two columns and 10 px text, increasing to 12 px in details. Compact layout reduces gauge gaps to 5 × 8 px and uses 18 px minimum flag rows. The desktop summary uses four meters and either power or a retained warning. Combat uses the full monitor. The HTML's landed and SRV variants come from shipPreview applied to the sampling card with layout11Summary. SRV details use the same preview state.

| Comparison | Review focus |
| --- | --- |
| [01 Docked readiness](phase-08/dock.jpg) | Compact monitor and departure configuration. Check the recorded hull and the 2.5 / 2.0 / 1.5 allocation. |
| [02 Supercruise](phase-08/flight.jpg) | Supercruise, shield activation and fractional distribution. The native flight layout retains its environment card. |
| [03 Combat danger](phase-08/combat.jpg) | Full center monitor, low fuel, reported overheating and mass lock. The replay has a different hardpoint state from the HTML. |
| [04 Landed](phase-08/land.jpg) | Landed ship with gear down and mass lock. The activity remains independently selected. |
| [05 Commander on foot](phase-08/foot.jpg) | On-foot commander, recorded Krait Phantom and separate suit context. |
| [06 Commander in SRV](phase-08/srv.jpg) | Current SRV, retained spacecraft and no current spacecraft flags. |
| [07 Degraded telemetry](phase-08/stale.jpg) | Unverified context, age of the previous Status observation and historical journal readings. |
| [08 Condition](phase-08/dock0.jpg) | Monitor beside identity, capacity, readiness limits and workspace actions. |
| [09 Flight systems](phase-08/dock1.jpg) | Instrument table, power and protection, and retained observation scope. |
| [10 Loadout and readiness](phase-08/dock2.jpg) | System evidence, ship management and recorded module list. |
| [11 Evidence and limits](phase-08/dock3.jpg) | Selectable fields, values, provenance, times and limits. |
| [12 On foot - Condition](phase-08/foot0.jpg) | Recorded identity and fuel with no current activation or allocation. |
| [13 SRV - Flight systems](phase-08/srv1.jpg) | Current readings unknown. No historical switches are invented for the SRV. |
| [14 Degraded - Evidence](phase-08/stale3.jpg) | Journal values stay recorded. Current cockpit fields are unverified. |

## Findings

- **Matched** — Two-by-two meters, unavailable hatching, retained treatment, four proportional cells per distributor, scoped flags and four specialized tabs. After the first pass the retained fuel value was shortened to keep capacity visible. The compact flag priority and footer spacing were adjusted. Detail facts were regrouped so the protection, history and freshness sections fit more readily.
- **Remaining visual deviation** — Native ship artwork replaces the generic symbol where available. Native type metrics, spacing, compact row count, dialog actions, selectable register and recorded module list differ. The reference's simulated variant buttons are represented by separate isolated scenarios and fractional readings. The surrounding dashboard can show different arrangements and activities. Phase 11 composition and automatic context selection are unchanged.
- **Blocked by unavailable structured data** — No numerical heat, shield strength, capacitor charge, reliable module integrity or departure verdict. Overheating is a flag. A missing secondary flags field remains unknown. Individual hull timestamps are unavailable. A ship location or historical cockpit snapshot can be absent. A prior Status reading is historical only. Journal field times, loadout time and cockpit observation time are separate.
- **Unverified** — Live gameplay, other DPI and viewport combinations, long real loadouts, light theme and full keyboard or assistive technology coverage. No integrated acceptance claim.

## Focused checks and freeze

The locked Rust 1.100.0 development build passed. Four focused tests passed before the final adjustment to the flag row height budget. The three monitor tests cover partial observations, unknown versus zero, switch and warning semantics, and valid and invalid half units. The board input test uses rendered egui coordinates with no screenshot shortcuts. It exercises opening the card, all tabs, selecting Fuel, Expand, Tab focus, Escape, Close, retained SRV scope and dispatch to Fleet and Engineering.

After adjusting the flag row budget, the four current ship cards and docked Condition view were captured again. The other nine pairs retain the unchanged views from the preceding build. All seven numbered launchers opened isolated 1800 × 950 clients.

In mixed files, dashboard::preview adds debug-only cruise and landed samples. The old ship panel and its private heading helpers were retired. board::render handles only the ship body, temporary selected field, dialog sizing and tabs, and isolated preview gates. The existing monitor admission, readings, route tank, Watch, alerts and activity logic remain intact. No journal, telemetry processing, mission, provider, persistence, profile, navigation, control or global layout changes. No release, merge or further phase.
