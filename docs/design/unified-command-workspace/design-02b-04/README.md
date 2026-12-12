# DESIGN-02B-04 · Independent technical oversight

[Draft PR by branch](https://github.com/Shadowgar/Praetorium/pulls?q=is%3Apr+head%3Afeature%2Fdesign-02b-04) · `feature/design-02b-04` · 0.1.0-alpha.15. Base [f837cf2](https://github.com/Shadowgar/Praetorium/commit/f837cf2e128c02bdb1f2550eb1a4cd2b4339139e). The PR description pins the exact package head including this report. Only three native page modules changed in the application. No model, shell, provider, settings schema or dependency changes.

## Native evidence

Full client PNGs from isolated Windows Debug sessions. Monitor 1920 × 1080, work area (0, 0) to (1920, 1020), text scale 100% default. **120 DPI / Windows 125%**, app zoom **100%**, orange, automatic navigation. Maximized 1920 × 991 px = 1536 × 792.8 pt. Windowed 900 × 750 px = 720 × 600 pt. Top origin except the wheel view. A fresh temporary home per launch, synthetic journal and muted screenshot mode. Report ages and countdowns advance between runs. Display settings unchanged.

| State | Integrated base | Revised | First viewport |
| --- | --- | --- | --- |
| Missions · maximized dark | [Before](missions-before.png) | [After](missions-after.png) | Both issuers, all four active rows and goods heading remain visible. Expired and ready-to-hand-in rows retain the offer qualifier. |
| Combat · windowed dark | [Before](combat-before.png) | [After](combat-after.png) | Both tabs, local civil war and warning. The source now sits beside Active. Scores and filters are below the fold in both. |
| BGS & Powerplay · maximized light | [Before](bgs-before.png) | [After](bgs-after.png) | All four factions, the tick, chart and five Powerplay metrics remain visible. The new caption identifies all recorded local days. |

[Missions · windowed dark · scripted Win32 wheel](missions-scroll.png) shows the transition from the last issuer into the narrow active comparison. This is partial scroll evidence. Final rows and return were verified by egui input only.

Debug SHA-256 before `98fe1248160b0c80920c0d72d960991db3c5165318f9a65f4270b2549cd52c97`, after `3f91199b8e93ad0b5831dfe91dd469ede269a75de0b864e4e9d54a99f1acbe71`. Captures are from the worktree at the indicated source, with test-only code excluded from Debug. Intermediate views exposed excess row spacing and an incomplete wheel traversal. The linked evidence supersedes them.

## Same-page reconciliation

The [parity register](../UI_PARITY_REGISTER.md) and its linked alpha.14 source spans remain the inventory. This delta uses the integrated base for behavior. No added tab, disclosure, drill-down or new retrieval action. Representative checks below cover changed paths. Unexercised conditions remain open.

| Inventory and baseline | Revised placement and evidence |
| --- | --- |
| [Missions](../parity/MISSIONS.md) · show, stack stats, bar, issuer grid and rule | Measured totals and issuer comparisons retain target, system, missions, progress and reward. Known offers exclude unavailable amounts with a conditional notice. Two Union contracts of 8 and 6 and one League contract of 11 with 8 credited per issuer show 6 remaining of 14, issuer rows 8/14 and 8/11. The model still credits each issuer's oldest open mission. |
| Active table, expiry order and progress branches | Full titles with wing, target and limited-detail qualifiers. Progress and urgency precede issuer, destination and offered credits. Existing station/system/settlement choice and expiry thresholds retained. Complete objectives, redirected hand-in and historical payment are separate. Passenger, kill, delivery, expiry and hand-in states exercised. Unknown quantity and offer are explicit. |
| Goods and sourcing | Existing symbol grouping, remaining tonnes, mission names, pin, panel, tooltips and delivery exclusions. The fixture opens Gold at 21 t remaining and returns the Market commodity action. Live sellers and hotspot results remain conditional. |
| shown, history, hidden_note, paid | End time, outcome, journal payment or fine and full title on each row. Exact grouped Cr replace rounded amounts. The model maps absent completion rewards to zero, displayed as “0 Cr or unreported”. Failed and abandoned retain no reward or fine. Newest 40, hidden count, wingmate limitation, empty states, Clear, Undo, Show them again and their tips remain. FID/name cutoffs round-trip through JSON. No journal mutation. |
| [Combat](../parity/COMBAT.md) · show, fights, filters, list | Both tabs, local signals, reception, range, freshness and Elections remain above the existing database results. Queries, 60-second refresh, retry, location, loading and failure logic unchanged. Empty coverage has its own heading. No known wars in reported systems remains distinct. |
| here, fight_card, sides, faction_tip, status and legal helpers | Journal arrival versus dated database reports, government, security, war type, status, location/distance, copy, participants, days, stake, dots and hover explanations stay together. A missing score no longer draws zero wins. Existing local deduplication, criminal warnings, signals and legal status retained. Tested current card, pending remote civil war, active war, zero and missing days, undetailed report, copy output and PlotTo destination. |
| Guide, topics and bullets | Original short version, legal status, locations, numbered steps, trouble topics and dated caveat remain on the guide tab. Wheel to final caveat and back to Fights near you. |
| [BGS](../parity/BGS.md) · show, counting, factions, cell | Four selectors, UTC hour, local counting text, first activity, system and faction rows. Measured comparison or labeled observed categories per faction. Exact signed Cr and occurrence counts, influence sign and count, failure and murder counts. Other crimes uses the existing Crime bucket omitted by the old nine-column list. Missing entries use a dash in aligned rows. No controlling faction, influence percentage, government, ranking or state inferred. |
| merits_here, powerplay | Period merits lead affiliation, rank, total and pledge duration. Unknown affiliation differs from observed unpledged. Original award-location tooltip and caveat retained. All recorded local days stay independent of period filtering. Hover verifies 312, a missing day and 730 from two awards. |

## Scroll ownership and focused verification

`app.rs` dispatches all three pages in a bounded vertical ScrollArea. Missions previously used an additional TableBuilder inside that page. Its replacement flows with the issuer rows, goods and history in the dispatcher. No fixed adjacent pane requires independent scrolling. Combat results and guide, and BGS faction rows, continue to use their page scroll. The plot still declines wheel input. No new nested viewport.

The existing test-only [interaction harness](../../../../crates/nexus-app/src/interaction.rs) sent egui input to page content inside bounded scroll areas. These tests establish rendered text, preference changes, returned actions and copy commands. They do not test Windows clipboard delivery, physical pointer or keyboard use, live navigation or the dispatcher itself.

- Missions 490 × 355 pt, 20 contracts through Contract 20, 42 records through Record 03 and newest-40 notice, return to Clear, Undo and Contract 01. Evidence retained. Additional 1200 × 620 pt issuer and goods fixture.
- Combat 510 × 450 pt, duplicate local report suppressed, Sector 02 through Sector 21 and back. Guide and persisted filter input at 490 × 370 pt. Election inclusion and exclusion also covered by the galaxy query fixture.
- BGS 490 × 460 pt, 30 long faction names through number 30, observed +0 (2) and back to period controls. Fixed UTC time tests inclusive tick, 24-hour and seven-day boundaries, all time, tick edit and serialized choices. Chart fixture 850 × 560 pt.

Dev.ps1 on Rust 1.100.0, locked incremental Debug Build passed with existing manifest warnings. Focused Test filters passed across targeted runs, 14 distinct tests in total.

| Package | Filter | Evidence |
| --- | --- | --- |
| nexus-app | design_02b_04 | Five passed after spacing changes. The sixth passed separately with filter design_02b_04_mission_queue_and_history after scrolling the cleared state to Undo. |
| nexus-app | pages::missions::tests | Seven passed including Clear, Undo, Show them again, commander isolation and persisted cutoffs. |
| nexus-galaxy | the_games_list_first_then_faction_states | One passed for range, age, election, state-only and detailed conflict data. |

The initial build caught a mutable closure binding, resolved by handling Clear inline. The first period fixture ended above the first row. A bounded 460 pt fixture now uses fixed timestamps and edits the UTC value. Only the test changed after the final Debug build. No broad suite.

Dev.ps1 preflight began at 60.57 GiB free on C and 199.66 GiB on D. Build required 55 and 60 GiB including demand and reserves, tests required 50 and 65 GiB. Final build preflight had 60.81 and 199.13 GiB. Existing target, test tree, playable alpha.15 and alpha.15/alpha.14 rollbacks preserved. Account meter at packaging, five-hour 5% → 24% used, weekly 17% → 20% used. Same windows. Above the initial complex-slice target after verification corrections. No reset.

## Outstanding gates

C01, C02, G1 and S08/S10/S11/S12/S20/S21 remain subject to independent review. Retain literal and fallback checks, shared attribution, load and focus obligations, structured evidence and native verification. Outstanding cases include all conditional tooltips and empty/error transitions, real commander history and restart, missing or late journal lines, mixed scripts, extreme values, actual payouts, live suppliers and reception, retry and stale reports, ended conflicts, legal warnings, multi-system attribution and calendar transitions. Native 100% and 150%, alternate accent and zoom, all sidebar modes, ±1 boundaries, monitor changes, assistive technology and performance remain open.

Hosted Windows compile and exact-head automated review remain required. CI skips ordinary draft events. No waiver, owner acceptance, merge or gameplay claim. Preserve all 181 requirements, P01–P12 order, STR-14 deferral, DIFF-01–07, approved finding placements and all earlier acceptance obligations. No Release build, cleanup, profile change, publication or start of 02B-05.
