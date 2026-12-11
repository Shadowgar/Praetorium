# Application layout

## Shell and navigation

Desktop uses a 224 px rail, one main workspace and an optional 352–400 px inspector. The top context bar holds current commander, system and connection mode plus the destination's action. Every page starts with a title, optional operational scope or timestamp, then tabs/filters and content. Put a route, selected object, evidence or companion chat in the inspector only when it aids the main task. Panels can be closed, reopened and resized within minima. The dashboard leads with current mission and next step, then current ship or earnings and recent journal events. Use one keyboard path to Settings and Accounts & Sync.

Keep stable `Page` identities and existing deep links. Flight desk contains Dashboard, Ask and Objectives. Explore contains Navigation, Galaxy map, Exploration and Exobiology. Economy contains Market, Mining, Fleet carrier and Colonisation. Commander contains Fleet, Engineering, Missions, Combat and BGS & Powerplay. Records retains Logbook and Statistics. System retains Bindings and HUD & cockpit and exposes Settings and Accounts & Sync via persistent footer shortcuts. Keep the current labels recognizable. Nested workflows such as Where to get and Where to mine remain contextual destinations. Future specialist work attaches to these surfaces and only earns its own navigation entry after demonstrated need.

Navigation and inspector state key on destination, stable subview and selection identity. Preserve back-to-result focus, filter, sort, selected row, scroll anchor and draft. To preserve persisted compatibility, reuse existing serialization and settings where available. For new presentation-only state, maintain it in session unless separately approved. Commander switches revalidate selection and evidence scope before any action.

## Specialist presentation

Every specialist combines a summary with the same decision grid, detail inspector, step list and evidence panels. Body and system names are copyable.

| Package | Home and reuse |
| --- | --- |
| P01 Exobiology | Exobiology. Candidate rows show body/species, distance, predicted versus observed, visit count, footing uncertainty and estimated reward. Use expedition step and redemption ledger. |
| P02 Exploration/navigation | Exploration, Navigation and Galaxy map. Route leg list, fuel/access feasibility, scan and detour comparisons, copyable next jump and off-route indication. |
| P03 Outfitting/engineering | Fleet and Engineering. Ship bench, saved and compared builds, module slots, material readiness and shopping progress. |
| P04 Trading/carriers | Market and Fleet carrier. Compare quote age, demand, capacity, proceeds and cost basis. Retain Database & feed, trip views, watches and carrier balances. |
| P05 Mining | Mining. Ring/hotspot comparison, equipment readiness, material or haul ledger, cargo and sale guidance with yield uncertainty. |
| P06 Colonisation | Colonisation. Site selector, required/delivered/remaining commodity table, delivery source and progress. |
| P07 Combat/missions | Combat and Missions. Eligibility, verified objective and target scope, readiness/risk with alerts and reward reconciliation. |
| P08 Odyssey | Missions and a contextual on-foot view. Settlement/service evidence, loadout, objective and access conditions. |
| P09 Guardian/Thargoid | Exploration, Galaxy map and Combat. Site or threat layers, kit readiness, observed facts and conditional steps. |
| P10 Powerplay/BGS | BGS & Powerplay. Filters by faction, system, cycle and activity, with trends and dated observations. |
| P11 Passengers/rescue/tourism | Missions and Navigation. Cabin and access conditions, ordered stops, known/unknown passenger restrictions, time and reward evidence. |
| P12 Training | HUD & cockpit and Bindings. Search guides, practice steps, observable feedback, resume and immediately dismissible coaching. |

The map prioritizes its canvas. Keep zoom/fit, view mode and layer labels reachable and provide an equivalent route list/action surface. Preserve camera, selection, route and filters when switching views. On narrow windows allow a map/itinerary switch with the same route, rather than squeezing both.

## Settings and accounts

Settings uses a local section list at desktop widths and a labeled section selector at narrow widths. Use compact settings rows grouped by purpose. Only the selected section scrolls. Keep description below the control name and allow controls to wrap on the next line when required. Expose existing routes and values under Appearance & accessibility, Accounts & Sync, AI providers, Cognitive Core, Voice, HUD & overlays, Privacy & usage, and About & support. Keep bindings discoverable. Cognitive Core covers local preferences and mission behavior. Provider settings own hosted model/key/usage configuration and external context authorization, with explicit source, scope, destination and effect. Usage distinguishes local work, measured hosted requests and unavailable counters.

Accounts & Sync retains a dedicated destination. Show current Frontier commander/environment, connection and last successful sync, then refresh/disconnect and records by data set with observed time, empty, unsupported, stale or failed states. When actions alter an account connection, state which local records remain according to existing behavior. Keep provider credentials out of Frontier account rows and Market feed controls in Market.
