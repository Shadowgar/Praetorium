# Navigation and specialist workspaces

The application keeps its 22 [stable Page destinations](../../../crates/nexus-app/src/pages/mod.rs). Section labels organize them by the decision a commander makes. Reuse route IDs, deep links, start page, saved route, tab, inspector, and page scroll. The first-time Welcome and journal setup paths remain available. Preserve the existing cockpit and Glare controls and the Where to Get / Where to Mine subflows under the relevant parent.

The [mandatory UI parity register](UI_PARITY_REGISTER.md) governs the full information and interaction baseline. Directory links and cross-workspace actions supplement existing on-page details. Preserve visibility and existing access paths, including each tab, conditional block and detailed specialist control.

## Existing functionality map

| Existing destination | Proposed entry | Preserve in DESIGN-02 |
| --- | --- | --- |
| Ask | Workspace / Ask or New conversation | Existing sessions, native/hosted setup, route and rich results, scope, pending, Stop. Ask remains directly reachable even when the current draft exists. |
| Dashboard | Workspace / Dashboard | Commander, active ship, readiness, telemetry freshness, finance/session, profile, target, station, system and next action. |
| Objectives | Workspace / Objectives | Saved objectives, create/edit, preview and acceptance, journal/manual progress, recovery, outcome and mission conversation. |
| Navigation | Workspace / Navigation | Current target, routes and planner, pins, copy, map handoffs and retained planned route. |
| Exploration | Specialists / Survey | System history/current system, bodies, signals, scan and map states, search and evidence. |
| Exobiology | Specialists / Survey | Current system, predicted vs observed species, samples, action and redemption, discoverable source/search paths. |
| Galaxy map | Specialists / Survey or Navigation | Existing layers, camera, picking, pins, current target, route and map-to-workspace handoff. |
| Market | Specialists / Commerce and logistics | Keep all eleven tabs and their related details in Market. Preserve filters, source/age, quantities and constraints, pins, quote history, station details and feed state. |
| Mining | Specialists / Commerce and logistics | Profiles, recommendations, commodity/ring filters, sourcing, market handoffs. |
| Colonisation | Specialists / Commerce and logistics | System/depot projects, needed and delivered quantities, sourcing, existing visibility controls. |
| Fleet carrier | Specialists / Commerce and logistics | Carrier summary, cargo and logistics, observed locations and existing details. |
| Engineering | Specialists / Ship and operations | Engineers, requirements, material inventory, effects and material sourcing. |
| Fleet | Workspace / Fleet & inventory and specialist directory | Roster, manifests/holdings, fit planning, saved builds, compare and associated inventory detail. |
| Missions | Specialists / Ship and operations | Active/completed records, progress, rewards and destinations. |
| Combat | Specialists / Ship and operations | Existing rank, state, activity and statistics, with scoped evidence. |
| BGS & Powerplay | Specialists / Ship and operations | Factions, local influence/state, Powerplay and existing filters/preferences. |
| Logbook | Workspace / Activity | Exact journal entries, search/filters and chronology, live vs replay distinction. |
| Statistics | Workspace / Activity | Existing totals, category details, units and provenance. |
| Bindings | Settings / Voice & bindings | Existing native edits, import/path flows, isolation restrictions and conflicts. |
| HUD & cockpit | Settings / HUD & overlays and toolbar | Glare, overlay settings, supported preview, write/apply/restore and isolation restrictions. |
| Accounts & Sync | Account menu, Settings and Journal details | Dedicated Frontier status, reconnect/disconnect, scoped refresh, records and missing/stale/auth states. |
| Settings | Sidebar bottom and account menu | Existing sections, local journal/game paths, screenshot settings, voice, providers, usage, permission and support actions. |

Profile, Activity and the directory are presentation entry points. Activity routes to Logbook and Statistics. Profile preserves ranks, engineers, squadron/applications, Powerplay, legal status and game mode through existing data paths. Proposed global search returns local destination matches before any content search and never sends a request. Notification aggregation and conversation history remain proposals. Escape restores focus to the group or menu trigger. Sidebar settings and account controls stay reachable as expandable content scrolls. Directory results include all existing specialist destinations even when the sidebar shows favorites or shortcuts.

## Reusable layouts

| Template | Decision and primary regions | Reuse and narrow behavior |
| --- | --- | --- |
| [Research and discovery](design-01s/previews/research.png) | Choose the next observation. Wide bodies/species queue plus short selected-body evidence, sampling and redemption. | Sort/filter stays with list. At narrow widths open item detail in the same pane and return closest to selected row. |
| [Economics and operations](design-01s/previews/economics.png) | Compare viable options. Wide quotes/loads table plus slimmer constraints and selected alternative. | Keep exact amount, time, demand and constraints together. At narrow widths put selected route above locally scrolling details and preserve sorting. |
| [Ship and equipment](design-01s/previews/ship.png) | Judge readiness and effects before saving a fitting. Unequal fitting and readiness panels with comparison underneath. | Slot group, quality and incompatibility are compact rows. Preserve current build, selection and comparison as stacks. |
| [Navigation and spatial](design-01s/previews/navigation.png) | Orient the commander and inspect the next leg. Large map and shorter itinerary/status pane. | Keep pan/zoom and route identity stable. Offer the itinerary as a full keyboard-operable alternative in narrow layout. |
| [Missions and progress](design-01s/previews/missions.png) | Resolve next stage. Timeline and tracked mission queue with status, payout and last evidence. | Stable phase keys, verified progress and recovery. Narrow layout shows active stage first and keeps the mission switcher reachable. |

## P01–P12 placement

These rows are placement standards for the original requirements. Future components remain subject to the package's per-ID and full-loop acceptance.

| Package | Template and specialist component |
| --- | --- |
| P01 Exobiology | Research. Sample sequence, species evidence and distinct redemption ledger. |
| P02 Exploration and navigation | Research and Navigation. Body signal/evidence rows, plot and itinerary with position and distance. |
| P03 Outfitting and engineering | Ship. Slot tree, engineering effects, materials and sourcing handoff. |
| P04 Trading and fleet carriers | Economics and Navigation. Quantity/demand feasibility, carrier cargo transfer and route constraints. |
| P05 Mining | Economics and Research. Ring/hotspot evidence, loadout constraints and recovery/yield assumptions. |
| P06 Colonisation | Economics and Missions. Depot bill of materials, delivered vs outstanding and sourced quantities. |
| P07 Combat and missions | Missions and Ship. Combat outcome, readiness and verified mission phase/reward. |
| P08 Odyssey | Missions and Ship. On-foot kit, surface objective/location and permissions/status, when implemented. |
| P09 Guardian and Thargoid | Research, Ship and Missions. Site/artifact evidence, compatibility and encounter-readiness components as scoped. |
| P10 Powerplay and BGS | Missions, Economics and Navigation. Time-bounded influence and territory/layer summaries with cycle evidence. |
| P11 Passengers, rescue and tourism | Missions, Navigation and Ship. Manifest constraints, itinerary, capacity and handoff status. |
| P12 Intelligent training | Missions and Research. Lesson step, measured result, feedback and optional compact cue. |

Source baseline is integrated alpha.14 with governance at `fe76f6efac9a2bb06d1cc9a853518498a0929fdc`. The route/scroll inventory follows the technical inventory from [PR #58](https://github.com/Shadowgar/Praetorium/pull/58) and was checked against the current page registry and app dispatcher. Existing support paths remain under their current controller until migrated. Current visual compositions follow the approved dashboard. Fixtures show illustrative states and do not establish package availability.
