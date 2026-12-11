# DESIGN-01S — Permanent application design system

Praetorium’s approved dashboard at `fc1011884d0d0ce39def7238f212614d52f87a7d` anchors these application-wide standards for alpha.14. DESIGN-01S is approved and integrated through PR #59 at `8e5433a09ef8f7217aff6ab4ef0889ed898bc5ae`. The owner authorized [DESIGN-02A](DESIGN-02A_PARITY.md) for the first two native tranches and the alpha.15 checkpoint.

The final correction sets Orange as the default accent and captures the alpha.14 same-page functionality baseline. The representative mockups show how to present information. All existing detail, controls and interactions stay on their original page and keep their baseline visibility and access, subject to explicit owner approval for material changes.

- [Design tokens and component specification](DESIGN_SYSTEM.md)
- [Mandatory UI functionality parity register](UI_PARITY_REGISTER.md)
- [Navigation, existing functionality and P01–P12 workspace mapping](WORKSPACES.md)
- [Ask and Objectives](CONVERSATION.md)
- [Settings, gameplay overlays, iPad and VR](PLATFORMS_AND_SETTINGS.md)
- [DESIGN-02 implementation plan and owner decisions](IMPLEMENTATION_PLAN.md)

## DESIGN-02A native visual disposition

On December 11, 2026, the owner accepted the native Dashboard at
`6ed2247d9569a34b06f0a2aa2f389042f444c375` and provisionally accepted the sidebar.
Both are locked for DESIGN-02A-R3. Sidebar refinements are deferred to a future
authorized assignment. The owner authorized Ask and Objectives together for the
existing draft PR #60 at alpha.15. The R3 review captured both workspaces.

The owner subsequently accepted the R4 intelligent presentation foundation at `9ad8cd1ad9413797338edb90a124489842c72345` and provisionally accepted and locked Ask and Objectives for R5. The [R3 visual review](design-02a-recovery-r3/README.md) and [R4 evidence](DESIGN-02A_PARITY.md#design-02a-r4-presentation-and-parity) record their native states and remaining acceptance obligations. R5 covers Settings and Accounts & Sync.


## DESIGN-01S previews

Synthetic gameplay and static interaction concepts. The visual package uses original schematic shapes, the existing Praetorium emblem and Inter derived from the approved dashboard. Workspace graphics show game data, topology or clearly labeled illustrations. A class-accurate ship depiction remains an asset clearance and matching decision.

| View | Rendered PNG | Vector SVG |
| --- | --- | --- |
| Component reference | [PNG](design-01s/previews/components.png) | [SVG](design-01s/mockups/components.svg) |
| Ask | [PNG](design-01s/previews/ask.png) | [SVG](design-01s/mockups/ask.svg) |
| Objectives | [PNG](design-01s/previews/objectives.png) | [SVG](design-01s/mockups/objectives.svg) |
| Narrow Objectives | [PNG](design-01s/previews/narrow-objectives.png) | [SVG](design-01s/mockups/narrow-objectives.svg) |
| Conversation request states | [PNG](design-01s/previews/conversation-states.png) | [SVG](design-01s/mockups/conversation-states.svg) |
| Research and discovery | [PNG](design-01s/previews/research.png) | [SVG](design-01s/mockups/research.svg) |
| Economics and operations, Sell my cargo excerpt | [PNG](design-01s/previews/economics.png) | [SVG](design-01s/mockups/economics.svg) |
| Ship and equipment | [PNG](design-01s/previews/ship.png) | [SVG](design-01s/mockups/ship.svg) |
| Navigation and spatial information | [PNG](design-01s/previews/navigation.png) | [SVG](design-01s/mockups/navigation.svg) |
| Missions and operational progress | [PNG](design-01s/previews/missions.png) | [SVG](design-01s/mockups/missions.svg) |
| Settings (light theme) | [PNG](design-01s/previews/settings.png) | [SVG](design-01s/mockups/settings.svg) |
| Gameplay overlays | [PNG](design-01s/previews/overlays.png) | [SVG](design-01s/mockups/overlays.svg) |
| iPad portrait and landscape | [PNG](design-01s/previews/ipad.png) | [SVG](design-01s/mockups/ipad.svg) |
| VR | [PNG](design-01s/previews/vr.png) | [SVG](design-01s/mockups/vr.svg) |

## Review evidence

- Rendered 17 SVG/PNG pairs in headless Chrome 159 at 1× and checked 1,188 text elements for canvas bounds, declared slot widths and overlap. The narrow Objectives preview is 900 × 930. Desktop application previews use 1920 × 1080. Verified the original dashboard card rectangles and Inter metadata against the DESIGN-01R revision.
- Orange on neutral surfaces, its tint and the matching primary button text reached at least 6.66:1 dark and 4.58:1 light. Primary button text across default, hover and pressed states reached at least 7.22:1 dark and 5.79:1 light. Orange focus rings against adjacent surfaces reached at least 7.74:1 dark and 6.59:1 light. Runtime accessibility, cockpit backgrounds and mixed DPI remain unverified.
- Verified the 22-destination inventory, eleven Market tabs, 129 local links and 749 pinned source ranges across 45 baseline files. Checked the Git diff for scope. The before-and-after runtime parity checks remain part of DESIGN-02.
- The 17 vectors total 1,278,903 bytes and PNGs total 2,705,905 bytes. The review workstation measured 70,858,014,720 bytes free on C and 222,564,614,144 bytes free on D on December 11. Account quota and billing counters were unavailable. No paid application-model requests were initiated.

## Approved dashboard

One desktop dashboard at 1920 × 1080, shown in three states with the Orange default. All gameplay, conversations, credit amounts and recommendations use synthetic fixtures. The existing Praetorium emblem and repository Inter typeface appear in every state. [Original DESIGN-01R dashboard revisions](https://github.com/Shadowgar/Praetorium/tree/fc1011884d0d0ce39def7238f212614d52f87a7d/docs/design/unified-command-workspace).

| View | Rendered PNG | Vector SVG |
| --- | --- | --- |
| Dark, sidebar expanded | [PNG](dashboard-dark.png) | [SVG](dashboard-dark.svg) |
| Light, sidebar expanded | [PNG](dashboard-light.png) | [SVG](dashboard-light.svg) |
| Dark, sidebar collapsed | [PNG](dashboard-dark-collapsed.png) | [SVG](dashboard-dark-collapsed.svg) |

## Desktop design

The objective leads with a large progress count and a recommendation tied to the survey destination and redemption service. An in-game mission has its own stage indicator. The adjacent ship card groups jump range and rebuy with the ship identity and keeps fuel, hull and cargo together in a readiness strip. The location card pairs the current dock and station services with the next survey body and provides a direct path to Navigation. The session chart plots net balance change over time, with gross income and spending below it and unredeemed estimates beside it.

The objective-led layout, tall readiness card, compact destination split, session chart and full-width Ask composer establish a different information hierarchy from the inherited equal-column dashboard. Both neutral themes use Orange by default and support Neutral, Violet, Blue, Green, Gold and Rose. The objective composer carries visible context into Ask, and **Why this?** leads to the supporting evidence. Completed species analyses and individual samples are distinct measures. Text and quantities carry progress and status alongside color.

The historical preview uses the schematic ship and body artwork to demonstrate layout. The [authentic imagery directive](DESIGN_SYSTEM.md#authentic-game-imagery) governs implementation. Native graphics use verified and authorized game images matched to the journal model or class. Accurate text carries recorded identity and context where no suitable image is available.

## Navigation and controls

Workspace, Specialists and Conversations are expandable sidebar groups. The collapsed rail preserves destination order and opens group flyouts; **Find a workspace** proposes a keyboard-accessible directory search across destinations. **All specialists** exposes the existing specialist destinations in task-based groups:

| Group | Destinations |
| --- | --- |
| Survey | Exploration, Exobiology, Galaxy map |
| Commerce and logistics | Market, Mining, Colonisation, Fleet carrier |
| Ship and operations | Engineering, Fleet, Missions, Combat, BGS & Powerplay |

The workspace links cover Dashboard, Objectives, Navigation, inventory and Activity. The Activity entry leads to Logbook and Statistics. The account menu links to Profile and Accounts & sync. Settings exposes Bindings and other preferences. The top bar proposes shortcuts for Journal status and HUD & cockpit, with Accounts & sync available from the Journal detail. Notification aggregation and directory search are proposals. The conversation group shows an in-memory current session. Persistent history is a future proposal. Appearance, shortcuts, disclosure and responsive behavior in the mockups are static design proposals.

| On Dashboard | Existing alpha.14 content carried into this page |
| --- | --- |
| Commander card | All seven rank rows and progress, engineers, squadron and applications, Powerplay, legal state and game mode. |
| Ship readiness and holdings | Hull, fuel and cargo measurement freshness, ship value and engineered modules, ships and holdings, materials, locker, carriers and construction depots. |
| Location and current system cards | Notable bodies, bio signals, current and mapped value estimates, station services and pads, system economy and politics, distance from Sol, target and plotted route. |
| Finance, session and activity cards | Session amounts and counts with baseline precision, plus recent event names, timestamps and text. Preserve full ledgers on their existing pages. |

These cards keep their original default-visible information on Dashboard. Profile, Fleet, Navigation, Logbook, Objectives and Missions shortcuts supplement this content. The [Dashboard parity row and source items](UI_PARITY_REGISTER.md#shell-conversation-and-navigation) cover fields outside the representative frame. The future controls need visible keyboard focus, labels for icon-only controls, and keyboard-accessible chart values. On narrow desktops, stack cards in a stable reading order starting with the objective and ship. Gameplay changes update card contents in place and preserve focus and scroll.

## Gameplay states

| State | In-place adaptation |
| --- | --- |
| Active objective | Show verified progress, the next actionable step and its evidence. Keep the tracked mission row independent. |
| No active objective | Keep the objective card and offer **Browse objectives** or **Ask for ideas**. Preserve tracked game missions and use general Ask context. |
| Docked | Lead with station type, confirmed services and applicable turn-in or redemption actions. Keep existing pad and system details visible on the page. |
| Traveling or exploring | In the location card, show current system, verified route target and jumps remaining, or current scan coverage and notable bodies. Present confirmed station services when docked and label any pre-arrival service evidence by source and age. |
| Offline or stale | Keep cards in place, show local journal and connection freshness independently, and label cached readings with their last-observed time. Use **Unknown** for missing data, keep the chart to confirmed history, and avoid guidance dependent on stale evidence. |

## Future presentation

- **iPad.** Use a touch-first layout with at least 44-point targets, readable chart labels, tap-to-inspect details and no hover dependency. Portrait uses a short top bar and one scrolling card stack with the objective first and details in sheets. Landscape can pair the objective and a detail pane, with sidebar navigation available on demand. Keep the assistant composer within reach in both orientations, including above the on-screen keyboard.
- **VR.** Show a brief, high-contrast view of the current objective, one immediate action and critical ship or mission state. Use large type and let the player summon, reposition or dismiss the panel outside the central flight view. Keep animation and rendering work bounded. Use push-to-talk or an explicit voice control with visible listening status, spoken readback and confirmation for consequential actions. Offer a quiet, dismissible transcript.

Desktop, iPad and VR share the Cognitive Core, typed commander evidence, mission lifecycle, action semantics and privacy and confirmation policies. Reuse theme tokens, status labels, progress markers, evidence summaries and action states. The pinned desktop sidebar, paired columns, dense session chart and wide composer belong to the desktop composition. iPad and VR choose their own layouts and information density, with touch and voice interaction respectively. Future device work retains the G2-014/G2-015 secure pairing, consent, revocation, disconnect and recovery, and real-host acceptance criteria. The owner accepted these three variants as the visual reference for DESIGN-01S.
