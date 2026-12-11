# DESIGN-01R — Unified Command Workspace

One desktop dashboard at 1920 × 1080, shown in three states. All gameplay, conversations, credit amounts and recommendations are illustrative. The ship and orbital diagrams are original schematics, with the map drawn out of scale. The existing Praetorium emblem and repository Inter typeface appear in every state.

| View | Rendered PNG | Vector SVG |
| --- | --- | --- |
| Dark, sidebar expanded | [PNG](dashboard-dark.png) | [SVG](dashboard-dark.svg) |
| Light, sidebar expanded | [PNG](dashboard-light.png) | [SVG](dashboard-light.svg) |
| Dark, sidebar collapsed | [PNG](dashboard-dark-collapsed.png) | [SVG](dashboard-dark-collapsed.svg) |

## Desktop design

The active objective leads with work completed, what remains, and a recommendation tied to the current system and available redemption service. A tracked in-game mission has its own status and stages. The ship schematic ties readiness meters to the active vessel, and the local map shows the docked station and survey body. The session chart plots net balance change over time. Income, spending, and net balance change appear together, with estimated unredeemed data in its own block.

The ChatGPT-inspired sidebar groups workspace destinations, specialist tools, and example recent conversations above the commander account menu. Collapsing it keeps the same destination order and gives the cards more width. At narrower desktop widths, the cards can stack in a fixed reading order, starting with the objective and ship. The dashboard composer opens Ask with the visible objective as context. **Why this?** opens the evidence for the recommendation. The theme switch and Violet, Gold, and Rose accent choices operate independently. Labels and quantities carry progress and status alongside color.

| Entry point | Alpha.14 detail available on demand |
| --- | --- |
| **Profile** | All ranks and progress, engineers, squadron and applications, Powerplay, legal state and game mode. |
| **Ship details** and **Fleet & inventory** | Hull, fuel and cargo measurement freshness, ship value and modules, ships and holdings, materials, locker, carrier and construction depots. |
| **System details**, **Station services** and **Navigation** | Notable bodies, bio signals, current and mapped value estimates, station services and pads, system economy and politics, distance from Sol, target and plotted route. |
| **Session details** and **Activity** | Full session counts and ledger, exact credit amounts and timestamped journal events. |
| **All objectives** and **Mission** | Objective and mission details, progress evidence and next steps. **More workspaces** leads to the full specialist directory. |

Details open in an expandable panel or the relevant workspace and restore the dashboard position on return. The future controls need keyboard focus, labels for the collapsed rail, keyboard-accessible chart values, and explicit unknown or last-known data states. The SVGs and PNGs are static review artifacts. The controls, responsive behavior and conversation history shown here are design proposals.

## Future presentation

- **iPad.** Use a touch-first layout with at least 44-point targets, readable chart labels, tap-to-inspect details and no hover dependency. Portrait uses a short top bar and one scrolling card stack with the objective first and details in sheets. Landscape can pair the objective and a detail pane, with sidebar navigation available on demand. Keep the assistant composer within reach in both orientations, including above the on-screen keyboard.
- **VR.** Show a brief, high-contrast view of the current objective, one immediate action and critical ship or mission state. Use large type and let the player summon, reposition or dismiss the panel outside the central flight view. Keep animation and rendering work bounded. Use push-to-talk or an explicit voice control with visible listening status, spoken readback and confirmation for consequential actions. Offer a quiet, dismissible transcript.

Desktop, iPad and VR share commander evidence, mission states, action semantics, theme tokens and privacy and confirmation policies. Future device work retains the G2-014/G2-015 secure pairing, consent, revocation, disconnect and recovery, and real-host acceptance criteria. This checkpoint is for independent oversight and owner visual approval. Implementation requires separate authorization under the [DESIGN-01R checkpoint](../../PRAETORIUM_DESIGN_DIRECTION.md).
