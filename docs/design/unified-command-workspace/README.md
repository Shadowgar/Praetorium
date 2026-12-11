# DESIGN-01R — Unified Command Workspace

One desktop dashboard at 1920 × 1080, shown in three states. All gameplay, conversations, credit amounts and recommendations use synthetic fixtures. The existing Praetorium emblem and repository Inter typeface appear in every state.

| View | Rendered PNG | Vector SVG |
| --- | --- | --- |
| Dark, sidebar expanded | [PNG](dashboard-dark.png) | [SVG](dashboard-dark.svg) |
| Light, sidebar expanded | [PNG](dashboard-light.png) | [SVG](dashboard-light.svg) |
| Dark, sidebar collapsed | [PNG](dashboard-dark-collapsed.png) | [SVG](dashboard-dark-collapsed.svg) |

## Desktop design

The objective leads with a large progress count and a recommendation tied to the survey destination and redemption service. An in-game mission has its own stage indicator. The adjacent ship card groups jump range and rebuy with the ship identity and keeps fuel, hull and cargo together in a readiness strip. The location card pairs the current dock and station services with the next survey body and provides a direct path to Navigation. The session chart plots net balance change over time, with gross income and spending below it and unredeemed estimates beside it.

The objective-led layout, tall readiness card, compact destination split, session chart and full-width Ask composer establish a different information hierarchy from the inherited equal-column dashboard. Their composition works with either neutral theme and independent Violet, Gold and Rose accents. The objective composer carries visible context into Ask, and **Why this?** leads to the supporting evidence. Text and quantities carry progress and status alongside color.

The ship art is labeled **Illustrative schematic** and **Generic hull**. The repository review identified no ship artwork with documented clearance for this use. Any future class-accurate illustration needs a verified ship match, documented usage rights and attribution. The body portrait is illustrative and conveys no orbit, position, distance or scale. Its name, mapped state and objective relevance would come from attributed evidence in the application.

## Navigation and controls

Workspace, Specialists and Conversations are expandable sidebar groups. The collapsed rail preserves destination order and opens group flyouts; **Find a workspace** proposes a keyboard-accessible directory search across destinations. **All specialists** exposes the existing specialist destinations in task-based groups:

| Group | Destinations |
| --- | --- |
| Survey | Exploration, Exobiology, Galaxy map |
| Commerce and logistics | Market, Mining, Colonisation, Fleet carrier |
| Ship and operations | Engineering, Fleet, Missions, Combat, BGS & Powerplay |

The workspace links cover Dashboard, Objectives, Navigation, inventory and Activity. The Activity entry leads to Logbook and Statistics. The account menu links to Profile and Accounts & sync. Settings exposes Bindings and other preferences. The top bar proposes shortcuts for Journal status and HUD & cockpit, with Accounts & sync available from the Journal detail. Notification aggregation, directory search and conversation history are proposals. Existing underlying destinations and Ask remain available through the planned navigation. Appearance, shortcuts, disclosure and responsive behavior in the mockups are static design proposals.

| Entry point | Alpha.14 detail available on demand |
| --- | --- |
| **Profile** | All ranks and progress, engineers, squadron and applications, Powerplay, legal state and game mode. |
| **Ship details** and **Fleet & inventory** | Hull, fuel and cargo measurement freshness, ship value and modules, ships and holdings, materials, locker, carrier and construction depots. |
| **System details**, **Station services** and **Navigation** | Notable bodies, bio signals, current and mapped value estimates, station services and pads, system economy and politics, distance from Sol, target and plotted route. |
| **Session details** and **Activity** | Full session counts and ledger, exact credit amounts and timestamped journal events. |
| **All objectives** and **Mission** | Objective and mission details, progress evidence and next steps. |

Details open in an expandable panel or the relevant workspace and restore the dashboard position on return. The future controls need visible keyboard focus, labels for icon-only controls, and keyboard-accessible chart values. On narrow desktops, stack cards in a stable reading order starting with the objective and ship. Gameplay changes update card contents in place and preserve focus and scroll.

## Gameplay states

| State | In-place adaptation |
| --- | --- |
| Active objective | Show verified progress, the next actionable step and its evidence. Keep the tracked mission row independent. |
| No active objective | Keep the objective card and offer **Browse objectives** or **Ask for ideas**. Preserve tracked game missions and use general Ask context. |
| Docked | Lead with station type, confirmed services and applicable turn-in or redemption actions. Put pad and system details one action away. |
| Traveling or exploring | In the location card, show current system, verified route target and jumps remaining, or current scan coverage and notable bodies. Present confirmed station services when docked and label any pre-arrival service evidence by source and age. |
| Offline or stale | Keep cards in place, show local journal and connection freshness independently, and label cached readings with their last-observed time. Use **Unknown** for missing data, keep the chart to confirmed history, and avoid guidance dependent on stale evidence. |

## Future presentation

- **iPad.** Use a touch-first layout with at least 44-point targets, readable chart labels, tap-to-inspect details and no hover dependency. Portrait uses a short top bar and one scrolling card stack with the objective first and details in sheets. Landscape can pair the objective and a detail pane, with sidebar navigation available on demand. Keep the assistant composer within reach in both orientations, including above the on-screen keyboard.
- **VR.** Show a brief, high-contrast view of the current objective, one immediate action and critical ship or mission state. Use large type and let the player summon, reposition or dismiss the panel outside the central flight view. Keep animation and rendering work bounded. Use push-to-talk or an explicit voice control with visible listening status, spoken readback and confirmation for consequential actions. Offer a quiet, dismissible transcript.

Desktop, iPad and VR share the Cognitive Core, typed commander evidence, mission lifecycle, action semantics and privacy and confirmation policies. Reuse theme tokens, status labels, progress markers, evidence summaries and action states. The pinned desktop sidebar, paired columns, dense session chart and wide composer belong to the desktop composition. iPad and VR choose their own layouts and information density, with touch and voice interaction respectively. Future device work retains the G2-014/G2-015 secure pairing, consent, revocation, disconnect and recovery, and real-host acceptance criteria. This checkpoint is for independent oversight and owner visual approval before work on the permanent component system under the [DESIGN-01R checkpoint](../../PRAETORIUM_DESIGN_DIRECTION.md).
