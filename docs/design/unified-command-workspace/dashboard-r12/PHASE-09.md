# Phase 09 · Operational Watch

[Draft PR #69](https://github.com/Shadowgar/Praetorium/pull/69) · Phase 09R passed independent technical review and received explicit owner visual approval at e4cef89c7e90a4a6f2ecd07732e5e27c1756d93e. R4 and all functional stabilization holds remain open. [Phase 08](PHASE-08.md) passed independent technical review and received explicit owner visual approval at `32e76c5e0eba29195d5271482d2dd85aab48ffb7`. Compact ship indicator density remains with Phase 11.

## Phase 09R · Watch reopening

- Corrected implementation `b4db6a35a5f4711817cf046b98149e2f3ae56928`
- Windows development executable SHA-256 `EE0ED482E4A2B3260113DA2529ECF21EAA97B2DE1250F0C64433B863FA4FC791`
- Review index `D:\PraetoriumTest\Parity09\Candidate\index.html`

At `186bc5ed12747602f82db26a839d5eea1ce22744`, reopening the immediate warning after Back to details retained Priority policy from Active ship and Evidence & lifecycle from Navigation. Returning from Watch now resets only its tab, restoring the previous detail's scroll key before the next frame. Existing selection and acknowledgement handling remain intact.

The extended native `watch_queue_interactions` test reproduced both failures before the fix and passed afterward. It reopens the acknowledged Overheating warning from Flight systems and Fuel & refueling, checks Attention queue and the selected warning, and verifies both detail tabs on return. It also checks specific strip selection and normal tab switching. The locked Windows build succeeded. The original nine scenarios, interactive HTML and twelve pairs remain unchanged. No rendering change or recapture. [R4](RECOVERY.md) and all other holds remain open.

## Original Phase 09 comparison build

- Implementation `d22bbcefe0a342c2dc127b7d18b5224599cdac8f`
- Windows development executable SHA-256 `24E17FED193B9E1397C0529CE117813455D4B9DBC17563DA280619DE74B1E033`

## Visual evidence

[Approved HTML](praetorium_dashboard_review12.html) on the left and native Windows egui on the right. Both use a 1440 × 760 logical client at 125% (1800 × 950 physical), dark theme. As in Phase 08, crops omit the HTML demo toolbar for the board and center the dialog captures. Open each pair at full size. Compare Watch only.

- [01 Quiet](phase-09/01.jpg)
- [02 Information - neutron example](phase-09/02.jpg)
- [03 Opportunity](phase-09/03.jpg)
- [04 Before action](phase-09/04.jpg)
- [05 Immediate](phase-09/05.jpg)
- [06 Simultaneous warnings](phase-09/06.jpg)
- [07 Acknowledged unresolved](phase-09/07.jpg)
- [08 Degraded](phase-09/08.jpg)
- [09 Warning during ship detail](phase-09/09.jpg)
- [10 Attention queue](phase-09/10.jpg)
- [11 Evidence & lifecycle](phase-09/11.jpg)
- [12 Priority policy](phase-09/12.jpg)

The [DASH-09 requirement](README.md) and [freeze](RECOVERY.md) govern scope. Reviewed the reference's watch09Kinds, Fixtures, Entries, Visible, Status, watchPanel, Record, Body, Overview, Refresh, selection and acknowledgement handlers, CSS and breakpoints. The final layout11Band supersedes the standalone panel. It shows two rows side by side, counts all observations and retains acknowledged urgent items. The transition example uses r12Queue while ship detail is open.

Chrome rendered the original file with temporary scenario entries in memory. Quiet, single-priority, overlapping, acknowledged and incoming examples use the combat scenario slot and representative records, including two additional synthetic records for overheating and navigation. The degraded example uses the original degraded scenario. The packaged HTML is byte-identical to the approved file. Native 01–09 use numbered launchers in separate fixture homes. Images 10–12 use the isolated screenshot driver on scenario 06. Open 06 normally and click Watch to exercise them. Preview state is debug-only and gated on isolation and the named fixture commander and ID. No alert generation is simulated in the running model.

## Findings

**Matched** · The strip remains above the instruments. Counts, priority text, icons, urgent fill and border, two separate targets, quiet disclaimer, queue-only information, unresolved acknowledgement and a direct warning entry inside details are represented. The selected record and list use approximately 65/35 of the content width. Evidence and policy use full-width tables and explanatory sections. Condition text is the existing queue identity. Reordering preserves selection. If the selected observation disappears, the record reports that loss without selecting a different row or claiming resolution.

**Remaining visual deviation** · At this desktop size the native strip occupies the existing 49 logical pixels, compared with 52 in the normal HTML example and 60 for wrapped quiet counts. Its top is about 10 logical pixels higher in the native shell. The native compact layout retains a combined Watch button when a second strip would displace instruments. Native typography, window controls, content height and icon outlines differ. The native urgent banner opens the current queue directly. The HTML queues a demo transition. Native actions retain one-way acknowledgement and open existing workspaces. There is no demo undo, transition selector or invented action. Different synthetic conditions and counts are intentional, including the single native journal coverage warning versus two HTML degraded items.

**Blocked by unavailable structured data** · Native notices supply condition, priority, response and destination. Summary and significance are presentation copy for those conditions. Current cockpit evidence uses the existing status label. Other event timestamps, resolved records and a historical Watch timeline are unavailable. The register names these limitations. Current absence cannot prove resolution.

## R4 · Deferred functional defect

The owner heard a warning and recorded “Next: Neutron star” for Eol Prou KR-W e1-2520. The post-arrival view alone cannot establish pre-jump display timing.

- `crates/nexus-model/src/state.rs:488–499,1389–1404` handles hyperspace StartJump with system and class, saves the pending class and generates the Normal Navigation alert with speech. FSDTarget separately updates destination state. `crates/nexus-data/src/exploration.rs:171` maps N to Neutron star. The pending class is exposed while in hyperspace (state.rs:221–222) and cleared on arrival (453–462).
- `crates/nexus-app/src/core.rs:425–443,483,562–563` separates live and quiet ingestion and sends live alerts. `app.rs:520–546` drains them, checks speech settings, mute and threshold, calls speaker.say, forwards overlay notifications and calls notify. Speech precedes history deduplication. The speaker queues TtsCmd::Say in `tts.rs:95–97`.
- `app.rs:424–432,1645–1662,2208` and `alert_history.rs:45–82` record history and create a separate transient banner. A matching title and detail among the last four within 20 seconds suppresses a duplicate. History retains up to 200. Opening the bell clears unseen count. At most five toasts remain, expire after configured toast seconds (minimum one), and are hidden during open history.
- The separate island overlay accepts Normal Navigation (`overlay.rs:786–788,821–865`). Its three-item queue can wait behind cockpit panels, lose noncritical alerts during danger or clear outside the game. Its alert window lasts four seconds once displayed. Whether it was enabled or visible is unknown.
- Under `crates/nexus-app/src/pages/dashboard`, `monitor.rs:13–53,198–204,449–452` admits observed overheating, low fuel, interdiction and danger flags. `board.rs::queue` also reads coverage, save, mission, route request, application notice and cartography conditions. It consumes neither navigation alert events nor pending star class. `board.rs::render` retains acknowledgement only for present identities. `board/watch.rs::visible` keeps immediate conditions through acknowledgement. No toast timer controls Watch. Cockpit retention after 30 seconds or an interruption (`core/cockpit.rs:8,279–292`) affects status warnings, independently of navigation history.

**Confirmed** · The destination alert is excluded from the existing Watch source. An eligible neutron row was never supplied by this path. A display-only fix cannot route it. Functional stabilization must determine admission, identity, priority, validity across jump and arrival, acknowledgement and deduplication without replaying speech. No routing or lifecycle changes here. The informational neutron record in 02 and 06 demonstrates rendering only. It does not assign production priority or close R4.

**Unverified** · Whether the separate toast appeared, was obscured or expired in the reported session, its actual timing, and live gameplay delivery. No evidence from these fixtures establishes those facts.

## Focused verification and freeze

The locked Rust 1.100.0 development build succeeded. All five focused tests passed. All nine launchers produced 1800 × 950 clients. The packaged reference and 12 comparison files match the repository copies byte for byte. Native egui input tests use rendered coordinates and keyboard events without a preview opener. The queue test opens the second immediate warning, switches all tabs, changes flag membership, selects another record, acknowledges, closes with Escape, confirms retained urgency, reopens via Watch and keyboard focus, and checks Navigation dispatch. Existing inspection and environment tests exercise a warning arriving while inspecting, return to prior details including route and system tabs, Escape and focus restoration. The native variants test checks the compact and full board. A focused visibility test covers all priority classes, overflow and acknowledgement. Workspace dispatch is tested at the Dashboard action boundary.

Only Watch rendering, local selection, isolated examples and tests changed in board.rs and its watch module. Records::show reserves space for the urgent Watch entry. Production queue admission, priority values, cockpit handling, journal, alert delivery, lifecycle, audio, navigation, mission, providers, persistence, profiles, approved instrument bodies and composition logic are unchanged. All [R1–R9](RECOVERY.md) and outstanding holds including Phase 06 gameplay remain open. Stop at Phase 09 independent review.
