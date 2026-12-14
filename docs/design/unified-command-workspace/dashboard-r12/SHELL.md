# R12 Stage 01 · native shell and directory

Draft PR #69, independent review pending. This extends the [UI register](../UI_PARITY_REGISTER.md) for the shell only. Integrated baseline and [reference](praetorium_dashboard_review12.html) at a93087595bd087e4220e8ffebb94e9acebbc1fc0, HTML blob 7e32be619902f010f3cd668867c633325d8f56a2. The original owner file matched the SHA-256 in the [preflight](https://github.com/Shadowgar/Praetorium/blob/22912122d68fdef51b5e70db77cfd542291ac6d8/docs/design/unified-command-workspace/dashboard-r12/STAGE01_PREFLIGHT.md). Normal merge aa5058401c1f5078bb9638909d2d43bbb3554830 combines draft 938531d0 and public governance 0b18b067. No production files, permission changes or release.

## Comparison evidence

The reference is on the left and native Windows on the right. These are unscaled crops from 125% DPI, app and browser zoom 100%, dark theme, 1440 × 760 logical clients or 1040 × 680 constrained. The HTML client excludes the 40-point review strip. The fixed search overlay uses the browser viewport directly. The underlying toolbar, instruments and fixture values are outside this stage. Native data comes from a disposable synthetic journal replay.

[Expanded](shell-evidence/compare-expanded.png) · [Rail](shell-evidence/compare-rail.png) · [Search](shell-evidence/compare-search.png) · [Constrained](shell-evidence/compare-constrained.png)

## Visual and interaction inventory

IDs and CSS/HTML anchors follow preflight section 2. Source paths below are relative to crates/nexus-app/src.

| ID | Reference | Native binding and evidence |
| --- | --- | --- |
| S01 | CSS 3, 5–7, 15–18 | shell/mod.rs shell_capacity and app.rs draw. Expanded 190, 168, 145, rail 54, hidden through 700 with Navigation drawer. Three preferences tested through 2048. |
| S02 | CSS 15–16, HTML 67 | header uses the preflight-required native emblem and repository Inter. The HTML shows a cube and Segoe UI. Compare the letter widths, subtitle and mark in both expanded captures. |
| S03 | CSS 15, 16, 44 | header pairs Search and toggle, hides the hint through 1320 and stacks 31-point controls on the rail per rendered CSS. |
| S04 | CSS 3, 15 | sidebar and row. First selected row at y117, 28-point pitch, tracked headings, selected inset marker, hover and conditional closed-group indicator. |
| S05 | CSS 15, HTML 89–91 | row, independent IDs for ordinary and pinned entries. Rail uses direct 27-point rows with accessible names, tooltips and group rules. |
| S06 | CSS 3, 15 | sidebar version from Cargo metadata, 33-point footer, compact suffix. The constrained HTML pushes the footer below the viewport. Native keeps it accessible above the bottom edge. |
| S07 | CSS 3, 50, 54, 60 | shell/foundation.rs scopes colors, Inter roles, gap and surface tokens. Retains native appearance and overlay palettes. No instrument adoption. |
| S08 | CSS 60, 64 | hit, focus, visible marker, contrast weights and borders, immediate scroll requests. Keyboard and contrast fixtures. |
| S09 | CSS 15, 18, 44, HTML 209–231 | shell/directory.rs directory and result. 840-point dialog, expand/restore, close, filtering, 2 columns or 1 through 700. Native guidance replaces simulation and transition controls. |
| S10 | HTML 86–92, 231, 318–319, 348, 353–354 | navigation_shortcut, navigation_modals, toggle_pin and appearance persistence. Keyboard, stars, Escape and restart evidence below. |
| S11 | HTML 86–91, 345 | ENTRIES and shell/icons.rs use the final icon refresh. Galaxy map follows Exploration. HUD & cockpit follows Bindings. Unavailable Odyssey is disabled. Welcome / About targets Settings without changing onboarding. |

## Functional inventory

The primary check is app::shell_tests::design07_navigation using isolated egui input. Windows checks use a separate test desktop and explicit synthetic journal and data folders.

| ID | Preserved capability | Binding and check |
| --- | --- | --- |
| F01 | 22 workspaces | ENTRIES maps each Page exactly once. Search by native name and Enter exercise every native route in draw. |
| F02 | Selection and return | row compares the active Page. Expanded and rail Objectives, drawer Dashboard and commander overview checks. |
| F03 | Search | results and step cover group, aliases, wrap and disabled entries. Text, arrows, Enter, Escape and unknown query exercised. |
| F04 | Favorites | toggle_pin uses existing settings and a defaulted About flag. Both copies clicked independently for every page. Stars tested both ways. |
| F05 | Rail and narrow fallback | Appearance, shell_capacity and navigation_modals. 680-point drawer, one-column search, focus return, store and restart. |
| F06 | Group collapse | closed_nav_groups toggled independently in the expanded list. Rail stays directly navigable. |
| F07 | Conversation | Ordinary Ask preserves a seeded exchange. New conversation in commander_menu clears it and opens Ask. |
| F08 | Settings and accounts | Direct clicks after short-window scrolling and Accounts via menu. |
| F09 | Commander | Brand and version bar open commander_menu. Uses active model, ship, fuel, system and situation. Overview opens Dashboard. Profile retains dashboard::request_profile. |
| F10 | Updates | update::sidebar_line restores the banner in shell_update_notification_restores_banner using an offline ready fixture. |
| F11 | Onboarding, support and notices | Welcome / About calls SettingsUi::show_about. Checked welcomed state, credits reader, welcome completion, support reminder, save retry and notice close. |
| F12 | Appearance and settings | Dark, light and enhanced contrast captures. dashboard_preferences_reopen, native save and restart preserve existing preferences. |
| F13 | Keyboard and accessibility | Ctrl+K, modal interception guard, arrows, Enter, Tab, Escape and restoration. WidgetInfo names and selection on custom controls. |
| F14 | Routes and privacy | Existing page dispatch, overlay, local-only guard, provider and sync services unchanged. Isolated fixture only, no live service calls. |


## Checkpoint disposition

| Inventory | Verified locally | Missing | Unverified | Data limited | Differences for disposition |
| --- | ---: | ---: | ---: | ---: | ---: |
| Visual and interaction | 9 / 11 | 0 | 0 | 0 | 2 |
| Native functionality | 13 / 14 | 0 | 1 | 0 | 0 |

S02 and S06 remain open against the rendered HTML. Preflight requires the authentic emblem and Inter, so this candidate keeps them even though the browser renders a generic mark and Segoe UI. At 1040 × 680 the prototype grows beyond the viewport. The native version bar and its account action stay reachable while the list scrolls. The extra approved destinations shift subsequent rows and result pairs. Browser-only previews, test controls and simulated copy are excluded. No claim of identical text rasterization. F13 passed the keyboard, modal and programmatic control checks. Windows assistive technology output remains unverified. This count covers the Stage 01 inventory only. Live play, hosted review, independent oversight and owner acceptance are outstanding.

The locked Windows development build used cargo +1.100.0 build --locked -p nexus-app -j 4 with the persistent D-drive target. The review executable is a separate alpha.16 development copy. SHA-256 is 03f89982ecdf88442bd1b8afeb0565c1189f63960d1b246f6f03e0a998f1d698.

Focused cargo test runs used the same toolchain and package with --bin Praetorium. The final app::shell and theme appearance filters passed six checks, including expand/restore and returning keyboard selection to the first item. Six additional distinct checks passed during development on the unchanged update, preference, welcome, credits and support paths. Early failures exposed an ambiguous Command test click and a clipped empty result. Both were corrected. The final executable also opened the populated commander profile, showed the one-column directory at 200% app zoom, and saved the compact rail and a new Ask pin. A second process retained the rail, existing Navigation favorite, Ask favorite, hints, enhanced contrast, activity pin and layout lock. No owner profile was used.

Stop at Stage 01. No new playable version is due for this correction. A future distinct playable would require separate approval, provisionally alpha.17.
