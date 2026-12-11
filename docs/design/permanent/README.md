# DESIGN-01 · Praetorium permanent design

Draft for independent technical oversight and owner visual review. The working reference is Praetorium 0.1.0-alpha.14 at `fe76f6efac9a2bb06d1cc9a853518498a0929fdc`. The proposed permanent design applies through separately authorized DESIGN-02 after owner visual approval.

Praetorium uses a compass mark, deep blue-green surfaces, quiet mint accents and a warm light theme. A shared flight desk puts the next action alongside its constraints and evidence. Ask and Objectives use a common conversation experience. Dense gameplay work keeps sortable numbers, stable selection and a supporting inspector. The compact overlay uses the same semantic roles in glanceable cards.

## Visual review

Open a PNG for a rendered preview and the corresponding SVG for a scalable original. All scenes use illustrative data, including fictional commander and ship names, route points, market quotes, state variants and mission events. Screens represent different gameplay snapshots. Controls and example replies show the design target. The original vector mark, icons, planet, ship silhouette, star map and overlay terrain were drawn for this package with system fonts and no downloaded assets.

| View | SVG | Rendered preview |
| --- | --- | --- |
| Dashboard and shell | [SVG](mockups/01-dashboard.svg) | [PNG](previews/01-dashboard.png) |
| Ask with a comparative gameplay response | [SVG](mockups/02-ask.svg) | [PNG](previews/02-ask.png) |
| Objectives and active mission conversation | [SVG](mockups/03-objectives.svg) | [PNG](previews/03-objectives.png) |
| Exobiology research and expedition | [SVG](mockups/04-exobiology.svg) | [PNG](previews/04-exobiology.png) |
| Market and cargo comparison | [SVG](mockups/05-market.svg) | [PNG](previews/05-market.png) |
| Fleet and engineering | [SVG](mockups/06-fleet-engineering.svg) | [PNG](previews/06-fleet-engineering.png) |
| Settings and Accounts & Sync · light | [SVG](mockups/07-settings-accounts-light.svg) | [PNG](previews/07-settings-accounts-light.png) |
| Galaxy map and navigation | [SVG](mockups/08-galaxy-navigation.svg) | [PNG](previews/08-galaxy-navigation.png) |
| Gameplay overlay component sheet | [SVG](mockups/09-gameplay-overlays.svg) | [PNG](previews/09-gameplay-overlays.png) |
| Components, typography, tokens and interaction states · dark and light | [SVG](mockups/10-shared-components.svg) | [PNG](previews/10-shared-components.png) |
| Objectives on a 520-point window | [SVG](mockups/11-narrow-objectives.svg) | [PNG](previews/11-narrow-objectives.png) |
| Conversation activity, recovery and mission states | [SVG](mockups/12-conversation-mission-states.svg) | [PNG](previews/12-conversation-mission-states.png) |

## Specifications

| Document | Review focus |
| --- | --- |
| [Design system](DESIGN_SYSTEM.md) | Identity, theme roles, typography, spacing and icons |
| [Component specification](COMPONENT_SPECIFICATION.md) | Shared controls, data, evidence and interaction states |
| [Application layout](APPLICATION_LAYOUT.md) | Shell, all twelve specialist presentation patterns, settings and accounts |
| [Conversation design](CONVERSATION_DESIGN.md) | Ask, Objectives, scrolling, activity and explicit action review |
| [Overlay design](OVERLAY_DESIGN.md) | Nine compact gameplay states, priority and existing platform boundaries |
| [Accessibility and responsive layout](ACCESSIBILITY_AND_RESPONSIVE.md) | Breakpoints, focus, contrast, scaling and validation |
| [Existing interface inventory](EXISTING_INTERFACE_INVENTORY.md) | Baseline routes, shared components and state to preserve |
| [Implementation plan](IMPLEMENTATION_PLAN.md) | Bounded migration, acceptance and playable checkpoints |

## Review checkpoint

Owner review covers the identity and both themes, navigation grouping, conversation proportions and evidence density, the layout of dense gameplay tables and overlay readability. The technical overseer can assess reuse, capability boundaries, sequencing and acceptance coverage. Static previews leave egui layout, keyboard/screen-reader behavior, DPI and repaint performance to DESIGN-02 verification. See the [governing sequence](../../../ROADMAP.md#governing-sequence--2026-12-11) for later milestones and release conditions.
