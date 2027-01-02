# Fixed desktop Dashboard · Revision 2

Draft PR #69 continues `ddd1ba259224e2a2be277d0a523b5c7f7b7ce362`. See the [prior access map](../README.md), [oversight findings](https://github.com/Shadowgar/Praetorium/pull/69#issuecomment-7677122671) and [governing scope](../../ALPHA16_DASHBOARD_CORRECTIONS.md). Review and owner evaluation remain pending. The PR handoff records the exact revised head and resource counters.

## Native Debug preview

Windows at 120 DPI (125%), text 100%, app zoom 100%, isolated replay of synthetic journals and copied fixture objectives. Native client dimensions exclude window chrome.

| Capture | Client pixels | Logical points | Navigation |
|---|---|---|---|
| [Desktop dark](dark.png) and [light](light.png) | 1920 × 991 | 1536 × 792.8 | Expanded |
| [Draft expanded upward](draft.png) | 1920 × 991 | 1536 × 792.8 | Expanded |
| [Smaller landscape](small.png) | 1280 × 800 | 1024 × 640 | Rail |
| [Portrait window](portrait.png) | 1000 × 1080 | 800 × 864 | Rail |

Use 1024 × 640 landscape and 800 × 864 portrait as the smallest verified clients in their respective orientations under these conditions. The OS constrained the requested portrait height. No universal minimum inferred. The five geometry samples include a 720 × 480 body and measure rectangles only. The Dashboard has no outer scroll owner. Local scrolling remains in the editor and details. Shorter clients, additional banners, other scale factors, mixed scripts and extreme values require further verification.

Debug SHA-256 `4770370060e8eb45ac4e3e8bb2e3e9a46346ba23f6b8ff63911e65bdb96596c6`. The [isolated preview procedure](../README.md#checks-and-preview) still applies. Use a fresh disposable home and synthetic journal. The production executable remains alpha.16.

## What to inspect

- **DASH-R2-01** · Empty and short drafts use one 56-point pill. The measured draft grows upward to five rows or the available space, then scrolls locally. Plus retains quick questions and objective conversation. Enter or Send dispatches once. Shift+Enter adds a line. The crossed-out microphone has an unavailable tooltip. Objective context still travels through the existing app dispatch.
- **DASH-R2-02** · Ship identity, authentic model, max jump, fuel, hull, cargo used and free take priority. Open Active ship for full status, valuation, engineering and Fleet. Status activation uses the main ship flag and rejects ambiguous ownership, same-second transitions, passenger and other vehicle contexts. A conservative 30-second display cutoff marks older snapshots last known and suppresses active warnings. Status can remain unchanged longer. Shields up/down describes activation only. Offline replay does not establish live readiness.
- **DASH-R2-03** · Sources now points to Licenses → Game media in the shared credits reader. [Frontier's linked notice](https://forums.frontier.co.uk/threads/elite-dangerous-media-usage-rules.510879/post-7773248) returned no readable terms. Centralized attribution alone remains unverified. The caption, tooltip, [media README](../../../../../assets/game-media/README.md), NOTICE and original provenance remain. Both image SHA-256 values matched the catalogue.
- **DASH-R2-04** · Local opportunities uses the current recorded system, body count, biological signals and estimated system value if mapped. When space permits it highlights an unmapped body with higher mapped value. The body estimate is part of the system estimate. Recorded dock services are separate. Select the card for full system evidence, Navigation, Exploration and Exobiology. No lookup or new recommendation engine.
- **DASH-R2-05** · Holdings separates unredeemed cartographic and biological estimates. A potentially unmatched sale marks the biological amount uncertain. The popout retains exact estimates, fleet value, inventory, materials and depots. Session earnings remain separate.
- **DASH-R2-06** · Objective and action use measured wrapped text. The journal contract is subordinate and remains distinct from the active objective. Select Active objective for the full text and Objectives for Mission progress → Activities and evidence. Activity remains in the sidebar. The measured samples show no obvious panel collisions or outer scrolling. Smaller summaries elide some commander, finance heading and service text. No permanent mission timeline or activity panel.

## DASH-R2-07 verification

Twelve distinct focused tests passed through locked Dev.ps1. The only Objectives change is a test.

| Filter | Result |
|---|---|
| `fixed_dashboard` | 6 passed. Geometry, routes, composer, pill, Status and Objectives evidence |
| `credits::tests::` | 3 passed. Original notices, Welcome access and support dismissal |
| `model_gate_preserves_configured_providers_and_blocks_isolated_sessions` | 1 passed |
| `openai_mode_and_consent_changes_retire_pending_answers` | 1 passed |
| `hosted_budget_reserves_outstanding_and_incomplete_requests` (nexus-ai) | 1 passed |

Rendered egui events exercised Profile close, Escape, every summary and operational popout, direct Navigation and specialist dispatch, Fleet and Objectives. The Objectives fixture expands the evidence disclosure and checks every timeline title, evidence line and progress entry. The editor tests cover the plus menu, quick question, Enter, Shift+Enter, expansion, contraction, Send, an IME event coincident with Enter, and busy draft retention. No real provider submission. Native typing used window-targeted events in the isolated preview. Full OS IME, hardware input, live shield transitions, actual commander evidence and complete end-to-end service workflows remain open.

Dev.ps1 enforced 50/30 GiB reserves on C/D. The first test compilation exposed an ownership error, then two editor bounds checks failed. Both were corrected. Incremental Debug previews were repeated for small-screen action wrapping and warning priority. Existing manifest warnings remain. No Release, version, profile, provider, permission or dependency changes. All 181 requirements, finding placements, P01–P12 order, STR-14, DIFF-01–07, CMI-01/PAS-01 and prior acceptance gates remain in force.
