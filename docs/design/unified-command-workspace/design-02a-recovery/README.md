# DESIGN-02A-R native visual review

Visual targets come from design revision `e539b10c5bcaabeacb8c32d88fadf41c3f97dc96`. The native images are isolated Windows Debug captures at 1920 × 1080 and one pixel per egui logical point. The Colonia fixture extends the checkpoint's synthetic journal with a planetary survey, journal balance observations and a redirected mission. The synthetic objective uses commander-reported checklist progress. Alpha.14 was rerendered with the same journal and logical viewport, using its preserved executable.

| Appearance | Approved | Native | Side by side |
| --- | --- | --- | --- |
| Dark | [Mockup](../dashboard-dark.png) | [Screenshot](native-dark.png) | [Comparison](compare-dark.jpg) |
| Light | [Mockup](../dashboard-light.png) | [Screenshot](native-light.png) | [Comparison](compare-light.jpg) |
| Collapsed | [Mockup](../dashboard-dark-collapsed.png) | [Screenshot](native-collapsed.png) | [Comparison](compare-collapsed.jpg) |

The [Dashboard detail capture](native-details.png) and [activity capture](native-activity.png) continue down the same scroll area. The [normalized baseline comparison](compare-alpha14.jpg) uses the same neutral canvas, card and sidebar shades and masks both brand headers. The [original baseline capture](baseline.png) retains its colors.

## Visual differences for owner review

- The native Dashboard presents the decision and finance cards on the left and the schematic and destination context on the right. Each column has its own card heights. The composer spans both. Alpha.14 opens with two rows of three equal-width cards and vertical ship readouts. The different structure remains visible in the normalized comparison. The first cards begin at y=184 versus y=185 in the reference. The native composer begins about 25 points lower because the finance card displays the full credit balance and the first and latest observations with their original precision.
- The shell keeps additional direct navigation shortcuts below the three primary groups. The toolbar includes the actual balance, journal state, overlay, usage, alerts, and System appearance controls. The account area retains the fuel cue and tooltip.
- The approved ship and body artwork is used as generic illustration. The fixture identifies the body as a recorded scan and the objective action as a commander checklist item. A native recommendation appears when the accepted mission view provides an action. Survey status, exact balance, elapsed time and station type follow fixture evidence. The chart plots recorded changes from the first sample and keeps exact observed balances available as text and on hover.
- The profile badge summarizes identity, game mode, legal status when available, and exploration rank. The full rank rows, detailed system and station facts, holdings and activity continue below the overview. Alpha.14 showed more of these details in the first viewport. The approved four-card composition and composer use that screen space. This change in first-viewport visibility requires the owner's disposition.

## Same-page reconciliation

The [Shell inventory](../parity/SHELL.md) and [Dashboard inventory](../parity/DASHBOARD.md) remain the baseline.

| Area | Native placement and evidence |
| --- | --- |
| Shell navigation | All 22 registered routes have a direct shortcut in the expanded sidebar, rail and drawer. Compact secondary rows and the scroll area keep those routes reachable. Settings and Accounts stay in the fixed footer. The search matches both original and displayed route labels and uses the existing keyboard selection flow. The current session opens the running conversation and the separate New conversation action uses the existing clear handler. |
| Shell status and actions | Credits retain provenance and freshness in their tooltip. Journal, market, upload, pause, overlay lock, AI usage and alert actions keep their original handlers. Update notices, setup, welcome and support remain on their existing paths. The account area retains commander navigation and fuel information. Settings About and the account menu retain version and attribution. |
| Commander | Profile jumps to the on-page commander section. It provides full credits, legal state, game mode, seven ranks and their progress tooltips, engineer count, squadron or application details, and Powerplay when present. |
| Ship | Identity, type, ident, max range, rebuy, ship value, engineering count and readiness share one card. Fuel, hull and cargo keep their measurement conditions, absent states and display precision. |
| Location and system | The overview retains docked location, type, visible services, navigation target, and scan count. Same-page details retain economy, security, allegiance, population, government, faction, power, Sol distance, pads, route, discovered and potential values, organic signals, notable bodies and unsold estimates. |
| Finances and session | Exact displayed balance, elapsed time, distance, jump count, surveys, organics, completed missions, income, expenses, change and held estimates remain on the dashboard. A same-page balance observation list provides a text equivalent to the chart. |
| Holdings and activity | The Dashboard retains ships and value, three material totals, locker and missions, personal and squadron carrier details and timers, visible construction depots, and up to 40 timestamped activity rows. |

The focused checks were the incremental Windows Debug build (`cargo build -p nexus-app --locked`), a source check of the 22 direct destinations, `git diff --check`, and the isolated desktop captures. The images show the desktop fixture and its visible controls. Conditional carrier/depot, live integrations, assistive technology, and the complete interaction matrix remain open under the existing DESIGN-02A technical checks. The PR remains a draft for owner visual review.
