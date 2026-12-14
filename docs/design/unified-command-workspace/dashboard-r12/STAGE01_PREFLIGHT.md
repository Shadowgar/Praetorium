# DASH-R12-RECOVERY-01 — Overseer preflight (14 December 2026)

Preparation only. This extracts the existing approved design and native capability conflicts so the implementation agent does not repeat the investigation. It does not amend R12 or authorize a design deviation. Owner disposition of the proposals in section 3 is required before implementation. The prior recovery-01 prompt is superseded by a narrower execution prompt after disposition.

## 1. Pinned evidence

- Approved generic R12 HTML: public commit a93087595bd087e4220e8ffebb94e9acebbc1fc0, docs/design/unified-command-workspace/dashboard-r12/praetorium_dashboard_review12.html, blob 7e32be619902f010f3cd668867c633325d8f56a2. Exact private reference digest 545bdf38bd93f3b6679c60278e203734db235c18fdf9b0a499d0aa9d239f1dc3. No redesign. Reference lab, demo states, preview notices/actions and simulated data are not production requirements.
- Governance: public main 0b18b067d0124c9d5ce94a414a1e1526c2d36ea9; docs/DUAL_PARITY_STANDARD.md. Private main 76d08331cac64012885b1fb472c0a50924b231d1.
- Native candidate: draft PR #69, head 938531d0a4a0082d4859c9f2f9c61627b27901b5; built source 7acc1b8bb0c6eb61736d51718ed369fdf63cd63e. Integrated playable alpha.16 remains protected. Inspect current branch before any authorized changes; documentation-only normal merge allowed in execution prompt, no rebase/reset/force push/production replacement.
- Relevant native source at candidate: crates/nexus-app/src/app.rs:536–785 (sidebar/navigation), 786–870 (commander footer/actions), 2123–2240 (popup/group/favorite/row primitives), 2440–2510 (shell, drawer and keyboard dispatch), 2589–2625 (capacity and old dimension test); pages/mod.rs (22 Page variants); theme.rs (native palettes); pages/dashboard/board.rs:10,374–382 (favorites); shell_tests.rs:78–145 (old shell tests). Other source only as needed.

## 2. Visual extraction — use final CSS cascade, not earlier revision defaults

Logical reference pixels at 1x map to native logical points as the starting target, not physical screenshot pixels. Compare equivalent client viewport excluding the 40px prototype-only lab strip. Do not apply Windows DPI scaling twice.

| ID | Approved reference target | HTML anchor |
|---|---|---|
| S01 | Expanded width 190; at <=1320 viewport 168; at <=1100 145; explicit collapsed rail 54; at <=700 sidebar hidden by prototype (native fallback access mandatory) | CSS 3,5–7,15,17–18 |
| S02 | Brand height 48; horizontal padding 10, gap 8, emblem 25x28; name 13px/700, tracking 1.2px (12px <=1320); subtitle 8px/0.6 tracking (7.5px <=1320), COMMAND INTELLIGENCE. Existing authentic emblem and Inter per permanent design contract. | CSS 15–16, markup 67 |
| S03 | Search and rail toggle together; padding 9px 9px 4px, gap 6, min height 32, border #35414d, radius 5, icon 15; search text 12, Ctrl K hint 9 and hidden <=1320. Collapsed controls stack, padding 6, min height 29. | CSS 15–16,44, markup 67 |
| S04 | Expanded list padding 7 top / 8 sides / 12 bottom; group label 9px bold uppercase tracked 1.4, margin 9 top / 9 sides / 5 bottom (first no top); row 28px, radius 4, icon 15, text 12, gap 9, horizontal padding 9. Selected fill #30251c, text #ffc08a, 2px accent left marker, adjusted padding 7. Hover #242c34. | CSS 3,15 |
| S05 | Collapsed list padding 5x6; each actual destination icon 15, row 27, centered; group dividers 1px, margins 7px 4px 4px, first divider absent; no icon-only group popup replacement for ordinary destinations. Accessible tooltip, name, selection, keyboard. | CSS 15, HTML 89–91 |
| S06 | Bottom bar 33px, top border, 8x10 padding, 10px secondary text, expanded version and DESKTOP, collapsed compact version. Omit demo-only DESIGN wording and use real version. | CSS 3,15, markup 67 |
| S07 | Default dark roles: bg #0b0e12, sidebar #10141a, panel #151a20, secondary #1b222a, border #2b333d, text #e3e8ed, muted #a1aebc, dim #94a3b4 (R12 overrides earlier #758291), accent #ffab5a, orange #e58b36, green #7ed5ae, blue #90bfea, warn #f5c477, red #f18f89. Body 13, headings 11 bold uppercase, primary 18, small 11, tiny 10, eyebrow 9, panel radius 6, panel border 1; final composition gaps 8 (short constrained 6). Establish reusable scoped roles now; instrument adoption only in its stage. Preserve existing light/contrast/accent options, Inter and gameplay overlay palette. | CSS 3,50,54,60 |
| S08 | Focus visible 2px #ffd39d; selected marker plus text/icon, no color-only affordance. R12 high contrast text/stronger borders and reduced motion. Preserve native accessibility and supported zoom. | CSS 60,64 |
| S09 | Search opens purpose-built directory (not sidebar filter): dialog width min(840, viewport-48), two-column results with gap 4x14, search field padding 9x12, 18 icon, result 17 icon, 12/600 name, 10 secondary group, 30px star, selection and empty state. At <=700 one column. Open real full workspace; no preview-only simulation. | CSS 15,18,44; HTML 209–231, renderWorkspaceResults |
| S10 | Search button/Ctrl+K focus search; escape closes and restores focus; keyboard movement and enter; star toggles pinned; pinned group above Command while ordinary entry remains; persist rail/favorites through actual restart. Use actual native settings, not browser storage; retain valid existing user preferences and unique widget identities. | HTML 86–92,231,318–319,348,353–354 |
| S11 | Approved group order and icon semantics in section 3; selected actual page indicated, not permanently Dashboard. All native routes remain accessible; no opening a preview instead of page. | HTML 86–91 |

These are reference measurements, not a new mockup or a claim of runtime pixel parity. Existing native default dark is flat gray, rows 42/38 and widths 254/76; replace conflicting presentation and old dimension assertions, not services. Verify the rendered reference itself before acceptance.

## 3. Destination reconciliation — PROPOSED, OWNER DECISION REQUIRED

The prototype has 22 labels, native Page has 22 variants, but the sets differ. Do not lose GalaxyMap/Hud or implement a fictitious Odyssey page. Proposed final ordering:

- Pinned: saved native destinations, stable Page IDs; no duplicate control identity.
- Command: Dashboard, Ask, Objectives.
- Operations: Navigation, Exploration, Exobiology, **Galaxy map** (existing Page::GalaxyMap, inserted after Exobiology), Market, Mining, Missions, Combat, Odyssey (approved label; unavailable until P08, clearly qualified, not a functioning page), Powerplay / BGS (Page::Bgs; search alias BGS & Powerplay).
- Assets: Fleet (Page::Fleet; alias Fleet & inventory), Engineering, Fleet carrier (Page::Carrier), Colonisation.
- Records & setup: Logbook (alias Activity), Statistics, Bindings, **HUD & cockpit** (existing Page::Hud, inserted after Bindings), Settings, Accounts & sync, Welcome / About (proposed link to existing Settings About & support; first-run Welcome remains separate; no new Page variant, do not claim reopening Welcome if not supported).

Proposed preservation decisions:
1. Keep original sidebar group collapsing via accessible small heading control, default all groups expanded, no replacement of ordinary rail icons by group menus.
2. New conversation must remain an explicit action from any workspace; put it in Ask row contextual menu (keyboard accessible), preserving clear + open Ask; normal Ask click never clears. Existing Ask page New conversation also remains.
3. Preserve Commander/account menu, profile and overview actions, ship/fuel/location evidence through compact version/footer context menu using existing actions, not permanent 124/100pt footer. Existing top commander remains unchanged until Stage 02. Preserve Settings/Accounts as actual rows, no duplicate large footer. Conditional update notification remains compact and actionable, no updater changes.
4. Preserve narrow-window navigation drawer when rail cannot fit; reference hides sidebar <=700 but native navigation cannot disappear. Search dialog remains available in every shell mode. Preserve existing saved preferences incl any saved Dashboard favorite unless owner explicitly approves migration; ordinary Dashboard need not be newly pinnable if existing control conflict is reconciled.
5. Preserve exact existing Welcome/onboarding and About/licensing/support actions; use actual Settings About anchor or explicit existing link, never reset setup to simulate reopening.
6. Keep native font Inter per approved spec even though CSS prefers Segoe UI when installed. Use approved dark reference roles scoped to shell, retain other workspace appearances until their authorized stage. No global HUD/overlay recoloring.

These are proposed bounded reconciliations, not pre-approved deviations or new functionality. Odyssey functional implementation and any additional Welcome feature are outside Stage 01; record real limitation, no fake page or false parity. Owner must resolve how they affect stage acceptance. No unapproved feature deletion.

## 4. Native functionality checklist

F01 all 22 Page variants and full-page dispatch; F02 direct selection and current highlight, return; F03 search names/aliases/group, Up/Down/Enter/Escape, no results; F04 favorite toggle, unique IDs, persisted order/validity; F05 expanded/rail preference and constrained fallback, focus restoration; F06 group collapse action; F07 New conversation clear+open and normal Ask navigation preserved; F08 Settings and Accounts direct access; F09 Commander profile/overview/menu and existing evidence; F10 conditional update notification/action; F11 startup welcome, About/support/credits/licenses retained; F12 light/dark/accent/contrast, existing data and preferences; F13 keyboard/accessibility, no modal interception of unrelated shortcuts; F14 preserve existing shell routes, privacy, overlays and provider permissions. Verify against both integrated native and useful candidate changes; the list is a targeted starting inventory, not an exhaustive regression result.

## 5. Bounded implementation and resource control

After owner resolves section 3, issue a fresh short execution prompt. First checkpoint 01A: native shell/sidebar visual foundation and direct navigation (S01–S08, S11; preserve existing search/favorite/actions without claiming S09–S10 acceptance). Do not touch toolbar, individual instruments, adaptive board, Core or specialist pages. Existing search path remains functional during interim. Then separately authorize 01B for exact search directory/persistence and remaining shell interaction verification; no stage 02 until all Stage 01 parity is verified. Shared visual tokens may be defined but not globally propagated to unreviewed pages.

For 01A use existing reference and this extraction, targeted source only; no full historical handoff/status or 181 audit, no broad research, no new mockup, no repeated full suite. One bounded implementation pass and one native incremental build for paired expanded/rail captures at matched usable logical size, with focused shell tests; one targeted correction only if necessary, otherwise report blocker and stop. Existing full test expectations for old geometry may need scoped updates; do not delete behavior coverage simply to get green tests. No release build. No external provider calls. Use isolated fixtures for evidence. Record exact head, build path/hash, separate parity counts and unresolved items; never self-accept. If actual quota meter is unavailable, do not claim token budget enforcement. Owner can review the usage delta at checkpoint before authorizing 01B. No automatic continuation or PR #69 merge.

Prepared from actual reference and source inspection; no runtime render, build, code change, or parity acceptance performed. This file is preflight, not permission to change approved design.
