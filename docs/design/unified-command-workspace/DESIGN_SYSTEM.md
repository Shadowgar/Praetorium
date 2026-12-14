# Permanent design system

## CURRENT GOVERNANCE — 14 December 2026 — Dual-parity recovery (owner authorized)

The [Praetorium Dual-Parity Implementation Standard](../../DUAL_PARITY_STANDARD.md) is binding for all approved UI assignments. R12 remains the exact approved visual/interaction target; preserve existing functionality independently. 100% of both applicable inventories must be verified, no unauthorized substitutions, no material unresolved deviations. Prior native R12 presentation at `7acc1b8bb0c6eb61736d51718ed369fdf63cd63e` (draft PR #69 checkpoint `938531d0a4a0082d4859c9f2f9c61627b27901b5`) is rejected for material visual/interaction nonconformance. Functional progress remains potentially reusable. Compilation, contained geometry and label-presence tests did not establish visual fidelity. No framework migration justified. Retain native Rust/egui.

Stage 00 governance, then **Stage 01 only** (DASH-01 shell/sidebar/shared visual foundation) under a separate bounded execution prompt. Each subsequent stage requires independent review and explicit owner acceptance of the preceding stage. No automatic advance. Exact matched reference/native comparison and focused functional regression evidence are mandatory. The protected integrated alpha.16 and owner data remain unchanged; PR #69 stays draft/unmerged. No merge, release, version increment, provider/control expansion or production replacement authorized. Core/Objectives and P01–P12 remain held until integrated R12 acceptance. Preserve all 181 requirements, existing parity obligations, historic evidence and deferrals. This section supersedes older current-checkpoint, single-closure sequencing and conflicting visual dimensions below, not the original approved design or safety and functionality constraints.


## Dashboard R12 — approved design checkpoint (14 December 2026)

[Approved presentation contract](https://github.com/Shadowgar/Praetorium/blob/docs/dashboard-r12-approved/docs/design/unified-command-workspace/dashboard-r12/README.md) · [Interactive reference](https://github.com/Shadowgar/Praetorium/blob/docs/dashboard-r12-approved/docs/design/unified-command-workspace/dashboard-r12/praetorium_dashboard_review12.html)

The ten Dashboard instrument designs, adaptive composition R11 and eight refinements R12 are owner-approved at the **design level**. This supersedes older unresolved fixed-versus-adaptive composition wording, not the implementation hold. Reference is simulated, with generic commander identity; no shipped feature, live verification or native acceptance implied.

Preserve the 22 native workspaces and stable IDs, existing source-item parity, R4 shared cockpit model, native themes, settings, data and permissions. Sidebar destinations open full pages; instruments open contextual details; approved first-view changes retain full field/action access. Watch stays visible; no outer Dashboard scrolling at supported idle/conversation sizes; truthful current/retained/unknown evidence, compact content-aware sizing, independent activity pin and layout lock, accessible persistent preferences and stable draft/detail transitions. Reuse existing Rust/egui models/services; do not embed the prototype or copy demonstration values, test controls or scripted replies.

Documentation and implementation preparation only. PR #69 stays draft/unmerged and protected playable alpha.16 unchanged. No implementation, merge, rebase, version increment, release or new provider/control integration authorized. Before authorized implementation, inventory every affected native source item and reconcile current base/head. One coordinated native UI closure with focused evidence, then bounded Core comparative-intent/adequacy correction and related Objectives UX before original P01–P12; preserve all 181 requirements, original acceptance gates and conditional deferrals. Advanced capabilities belong to their specialist or separately authorized milestones. Previous records below retain historical context and all non-superseded safeguards.


## Owner-mandated information density — 14 December 2026

The owner rejects the oversized location concept and sparse card-based Dashboard following live gameplay. This is a permanent application-wide design requirement and supersedes earlier reference spacing, fixed dashboard card proportions, oversized redundant headings and fixed-size detail dialogs wherever they create avoidable unused space. Design direction only; no new implementation assignment or final composition approval.

- Use the complete available workspace as a coherent information-dense command center. Size each region from meaningful content and actual measured text, not equal-height cards, predetermined fractions or decorative layout. A block must not reserve empty internal space unless it is genuinely needed for a defined imminent state, interaction, readability or accessibility. Reclaim unused regions for other relevant data or reduce the block's footprint; avoid large empty regions between blocks as well. Do not stretch a sparse block merely to match another block.
- Prefer compact label/value rows, grouped instruments, inline section actions, shared headers, restrained identity imagery, tables and multi-column layouts. Remove redundant titles, dedicated footer links where the surface itself is actionable, repeated labels, excessive dividers and padding. Keep text readable, units and qualifiers complete, adequate focus/hit areas and semantic warnings. Do not shrink text to illegibility, add irrelevant filler, duplicate data, invent facts or hide important controls to increase density.
- Dashboard: preserve stable, glanceable operational information, prioritize current location, route, active ship and objective/action, and reserve context-dependent space only for supported relevant intelligence. No permanent empty financial/holdings cards (proposed toolbar consolidation), irrelevant survey card or unverified local-intelligence placeholder matrix. Compact location should expose verified star class/scoopability, government/security, economy/allegiance and other useful available system facts; entire panel opens comprehensive system detail. Exact composition and local intelligence feasibility remain under owner review.
- Details/popouts: size to content up to the usable viewport, use width and height efficiently, reflow columns, expose complete information without scrolling when it fits, and only scroll actual overflow. Preserve close/focus/keyboard, expansion and detail access. This supersedes the fixed 480–560-point dialog default for detail surfaces; compact confirmations may retain their appropriate size.
- Evaluate the entire actual viewport, not isolated enlarged cards. Compare realistic docked, travel, survey and sparse/unknown states. Acceptance is useful information per screen area, not count of cards/screenshots or a target percentage of filled pixels; intentional small spacing is permitted, arbitrary dead space is not. Preserve all existing information access, original 181 requirements and outstanding acceptance gates; record owner-approved changes to first-view parity explicitly. No artificial filler or invented intelligence to satisfy density.

The approved [dashboard variants](README.md#approved-dashboard) at `fc1011884d0d0ce39def7238f212614d52f87a7d` are the visual reference. Measurements below come from the SVG artwork. Native layout values are egui logical points, with the reference rendered at 1×. The expanded/collapsed sidebar, neutral surfaces, independent accents, paired unequal card widths, and decision-first workspace carry across the application. Use the existing Praetorium emblem and repository Inter. Compare rendered screens with Elite Nexus using the same palette and masked branding. The stable sidebar, asymmetric layouts, journal-grounded recommendations and activity-first hierarchy should identify Praetorium by structure alone.

## Color roles

| Role | Dark | Light |
| --- | --- | --- |
| Canvas | `#1D1D1F` | `#F9F9FA` |
| Sidebar | `#151517` | `#F0F0F2` |
| Card | `#252527` | `#FFFFFF` |
| Inset field | `#1E1E21` | `#F7F7F9` |
| Selected/hover surface | `#29292C` | `#E5E4E9` |
| Quiet divider | `#3A3A3D` | `#DEDEE3` |
| Track | `#414047` | `#E3E0E8` |
| Primary text | `#F6F5F7` | `#202024` |
| Secondary text | `#C3C0C7` | `#44424B` |
| Muted text | `#A5A2AD` | `#5E5B68` |
| Control boundary | `#85818D` | `#797580` |
| Focus outline | `#ECE9F4` | `#342D42` |
| On accent | `#151517` | `#FFFFFF` |

Approved surface and text roles come from DESIGN-01R. Elite Dangerous-inspired **Orange** is the default accent for unconfigured appearance. The proposed theme default is System, which follows live OS appearance. Respect saved preferences. Theme or accent changes update drawing and focus in place while preserving the active route, draft, disclosure state and scroll. Explicit themes override OS appearance. Quiet borders group regions. Use the stronger boundary when a control's shape communicates affordance.

| Accent | Dark foreground / tint | Light foreground / tint |
| --- | --- | --- |
| **Orange (default)** | `#FF9D24` / `#382A1D` | `#A64B00` / `#FFF0E0` |
| Neutral | `#DDD9E3` / `#2D2D32` | `#514D58` / `#EEEEF0` |
| Violet | `#C6B8FF` / `#2C2838` | `#5B419C` / `#F3EFFB` |
| Blue | `#AFCFFF` / `#243041` | `#234F91` / `#EDF3FC` |
| Green | `#A6DCC0` / `#24342D` | `#176044` / `#EAF5EF` |
| Gold | `#E6C579` / `#372F22` | `#755416` / `#F8F2E5` |
| Rose | `#F3A9BE` / `#382932` | `#8B3555` / `#F9EDF2` |

| Orange interaction | Dark | Light |
| --- | --- | --- |
| Primary fill / text | `#FF9D24` / `#151517` | `#A64B00` / `#FFFFFF` |
| Primary hover fill | `#FFB251` | `#944300` |
| Primary pressed fill | `#EF8A0A` | `#813900` |
| Accent focus outline | `#FFB251` | `#813900` |
| Selected control/item | Orange marker and check or selected state on `#382A1D` | Orange marker and check or selected state on `#FFF0E0` |

Use a two-point ring and two-point neutral offset for focused Orange controls. Use the theme focus outline for other controls. Accent marks selection, links, neutral progress and primary actions. The following roles remain fixed across presets. Pair amber warnings with an exclamation icon, warning label and severity or quantity where available. Orange selections use a selected marker or check and selection semantics. Both are identifiable in grayscale. Avoid semantic fill behind long text.

| Meaning | Dark | Light |
| --- | --- | --- |
| Success / verified | `#A0D297` | `#316B36` |
| Warning / attention | `#F0CA81` | `#795210` |
| Error / critical | `#FFAAA2` | `#9D352F` |
| Information | `#A8D4F5` | `#28577A` |
| Unknown / offline | muted + question mark or disconnected icon | muted + question mark or disconnected icon |

## Type, geometry and layout

| Role | Size / line height | Weight |
| --- | --- | --- |
| Page title | 40 / 48 | 600 |
| Workspace/card headline | 30 / 36 | 600 |
| Data headline | 40 / 46 or 32 / 38 | 600 |
| Card section | 19 / 26 | 600 |
| Conversation prose | 16 / 25 | 400 |
| Body and navigation | 14 / 20 | 400 or 600 |
| Metadata and chart label | 12 / 17 | 400 or 600 |
| Axis micro-label | 11 / 16 | 400 |

Use Inter 400/500/600/700 from [the repository font directory](../../../data/fonts/inter/). Verify tabular digits in native rendering. Align decimal values and units with stable columns when font features are unavailable. Use 16 px outline icons on navigation and 20 px on larger actions, consistent ~1.5 px strokes at 1×. Use existing supported icon glyphs and meaningful labels. The title, destination and unit may wrap. Use ellipsis on secondary list labels only when the full value is available to focus, copy or inspect.

- Reference geometry is a 254-point sidebar, 76-point rail, 72-point toolbar, 48-point wide gutters, 18-point card gaps, 26-point card inset, 16-point card radius and 1-point rules. Use 8–12 for closely related items, 18–26 between content groups and 32–48 around page sections. Use radius 8 for navigation/actions, 12 for fields and recommendations, and 16 for cards or modal panels.
- Wide layout at ≥1440 logical points uses the expanded shell and roughly 58:42 dashboard pair. Mid-width at 1100–1439 can use the rail and retains a second pane only when its content minimum fits. Below 1100 use a rail and one content stack, or a navigation drawer below 800. Use 32 / 24 / 16 gutters as available width falls. The approved fixtures establish desktop geometry, while breakpoint values are proposals to verify at 1920, 1440, 1280, 1100, 900 and 720 logical points, with OS scaling and long labels. Provide a labeled drawer trigger.
- Reading order follows primary decision, progress/evidence, contextual actions, then secondary detail. Preserve existing visibility and access on the current page per the [UI parity register](UI_PARITY_REGISTER.md). Keep zoom, focus, selection and reading position on data refresh. Settings and exit actions remain reachable with short window heights.

## Responsive verification G1

Mandatory for every migration, including lists, dialogs, overlays and popovers. This supersedes the proposed fixed breakpoints above. Allocate from measured logical client space after chrome, navigation, gutters and scrollbars. Respect explicit navigation preferences. Measure complete values with units, qualifiers and actions in their rendered fonts. Reflow whole groups, bound imagery and reserve a readable inspector or offer the existing compact route.

1. Before editing, pin the accepted source and [same-page inventory](UI_PARITY_REGISTER.md). Record baseline and revised visibility, triggers, steps, precision, conditions and actual effects per affected item. Missing baselines stop the affected work. Unresolved losses block acceptance.
2. For each full, unscaled first viewport after loading, record immutable source, binary hash, monitor resolution, work area, actual client pixels, window mode, native DPI, Windows text scale, app zoom, logical dimensions, theme, sidebar preference, fixture/state and scroll origin. Points = client pixels / (DPI / 96 × app zoom). Label equivalent density separately.
3. Require maximized Windows 11 at 1920 × 1080 with native 100%, 125% and 150% at app 100%, plus optional 125% × 80%. Use dedicated environments. Never change owner display settings. Exercise short, dense, accepted, blocked and settled fixtures, matched and unavailable media, offline, stale, unknown, zero, long identifiers, mixed scripts, negative and large amounts, partial rewards, evidence bursts and updates after layout.
4. Probe ±1 point at every boundary, including 800/1100/1440, 930/1018, 548/698/838 and current splits. Check 720 × 600, increased zoom, all sidebar preferences, resizing, monitor transitions, restart, keyboard focus, copy, tooltips, hit targets and scroll restoration. Compare both themes, alternate accent, contrast and performance.
5. Require zero overlaps, clipped qualifiers, split values/units, numeric stacks, precision loss, inaccessible controls or added retrieval steps. Record first-view bounds against the baseline. Dashboard must show decision, objective, readiness, location, entire Ask input and Send, and Commander, Holdings and Recent activity with a datum each. Report measured alternatives for owner disposition if these conflict. Keep exact evidence visible in place.
6. Store full captures and exceptions per page and item. Geometry and rendering supplement independent technical oversight and renewed owner judgment of hierarchy, readability and rhythm. Never clear native requirements with simulations.

## Component contracts

| Component | Anatomy and interactions |
| --- | --- |
| Navigation / groups | 42-point rows, 14-point sidebar inset, 3 × 20 selected marker. Expand groups independently. Rail group flyouts expose labels and current item. Account menu anchors above the bottom row. Escape closes and restores focus. Workspace search uses a labeled input, grouped results, arrow keys and Enter. |
| Statistic / progress | Lead with label, value and unit, then time/source. Use 6–7-point progress with a visible exact numerator and denominator. With missing denominator, show verified count and unknown total. Keep neutral completion shape separate from semantic warnings. |
| Recommendation / comparison | Recommendation uses a 12-point accent tint and shows action, reason, trade-off and evidence. Comparison presents comparable units, estimated ranges/assumptions, freshness and action availability. Missing values say Unknown. Selecting a proposal opens review of scope and consequences. |
| Imagery | Use verified authentic Elite Dangerous imagery for game objects. Match a ship model by journal ID and label body and station type images as representative. Keep a text equivalent and accurate text-only fallbacks. See [authentic game imagery](#authentic-game-imagery). |
| Charts / maps | Use units and range, stable tooltips with keyboard/touch equivalent, and alternate table or ordered itinerary. Plot gaps for missing periods. Distinguish route, target and current position by marker shape and label. Preserve pan/zoom and offer reset. |
| Tables / search | Use 40-point rows and 36-point header, sortable header with direction and stable tie-breaker, numeric alignment and row actions. Show active filters and clear/reset. Preserve query/sort/selection on refresh. Offer keyed stacked rows or a local horizontal scroll region at narrow widths. Distinguish zero matches from empty data. |
| Controls | Typical button/field 40 points, compact action 32 with enlarged hit area, primary accent fill, secondary boundary, tertiary text. Hover changes fill, pressed adds inset treatment, selected adds mark, and disabled gives a reason where meaningful. Use a 2-point focus ring with 2-point offset. Toggles have a persistent label and announce On/Off. Menus use 40-point rows. |
| Dialog | Use a 480–560-point panel, 24-point inset, labeled heading, consequences and close/confirm. Keep focus contained, give safe action initial focus for destructive operations and restore trigger focus on dismiss. Confirmation continues through the existing protected action. |
| Evidence | Claim and qualifier stay inline. Disclosure shows source, observation time, data scope, evidence matched, missing coverage, assumptions and confidence basis. Preserve distinctions among observed, estimated, inferred and commander-confirmed. Show age beside stale cached values. Keep sensitive detail behind existing controls. |
| Notifications | Inline for contextual recovery, transient toast for completion, persistent alert row for unresolved action. Include text and dismissible or actionable control where applicable. Stack at most three toasts visually, coalesce repeats, respect reduced motion and retain critical status on its surface. Aggregated notification center is proposed. |

### Intelligent presentation

All workspaces use the same established gameplay services and scoped evidence. A decision and its supporting observations can feed narrative text, cards, comparisons, charts, media references, progress and timelines, source notes, contextual follow-ups and supported application actions in one ordered presentation. Project each representation from the same decision or observation. Give charts and media readable textual equivalents. Use the authentic catalogue for identity-matched media and attribution. Keep unknown, estimated, held, observed and attributed values distinct, with appropriate units, time, source and uncertainty.

Keep presentation data and action descriptors independent of egui and other widget toolkits. A renderer selects a usable representation for its device. Each application action must have a supported handler that revalidates current context and uses the existing confirmation boundary. Follow-up suggestions go through ordinary submission. Provider prose and source information remain readable where structured data or a component is unavailable. Preserve existing provider permissions and access to evidence. Extend the vocabulary to maps, calculators, selectors, filters and richer charts when there is verified data and an authorized workflow for each.

Objectives uses the shared mission lifecycle and shows the sections relevant to the activity and evidence. Present the commander's purpose, conditions and status, the next decision and its rationale, targets and destinations, verified progress or the commander checklist, activity details, financial estimates and realized outcomes, alternatives, blocked states and recovery, and contextual conversation where applicable. Keep existing create, edit, select, report, preview, confirm and lifecycle controls on the page. Keep default-visible facts visible, including their qualifiers, and retain access to supporting evidence. Apply these rules to later specialist work in its existing milestone order.

Review visual quality, intelligence, functionality, accuracy, performance and usability independently. Record concrete evidence for each applicable dimension and any gap. Development, visual, technical, gameplay and public-release acceptance remain separate gates under the authoritative development rules.

### State and accessibility behavior

Reserved layout space prevents loading or refresh from shifting the next visible action. Use a static placeholder or status line for loading. **Empty** explains initial action, **no matches** offers filter reset, **unknown** shows available evidence, **stale** preserves value and age, **offline** states local availability, and **error** offers a bounded recovery path. Confirmed zero is a value. In progress, pause and cancellation keep their own labels. Keep warnings and data qualifiers beside the affected value when a toast is dismissed.

Tab follows visible reading order, arrows move within groups and data collections, Escape dismisses the current layer and keyboard focus returns to its origin. Expose names, roles, values and states for custom widgets where supported. Provide stable keyboard alternatives for chart, map and drag controls. Verify text contrast ≥4.5:1 and essential non-text controls ≥3:1; test screen reader and keyboard behavior in the running native app. Reduced motion uses immediate transitions and static loading. Honor OS text scaling without hiding current action or evidence. See [the visual reference](design-01s/previews/components.png).

## Authentic game imagery

Use authentic Elite Dangerous media whenever Praetorium depicts a ship, celestial body, station, or other game object. This owner directive applies across future native and device surfaces, including Ask rich responses, Objectives, Fleet, Engineering, Exploration, Exobiology, Navigation, Combat and Powerplay. Native charts, progress indicators and ordinary interface icons continue to communicate data and controls.

Match ships by the recorded journal model ID. A stock model image identifies the hull type. Use an image of the actual discovered body only when its identity is verified. Match class imagery to the journal body or station type and label it as representative. When an authorized match is unavailable, show the recorded names, values and state in text.

Prefer official Frontier renders or game screenshots. Verify identity, ownership, applicable reuse conditions and attribution for each file. Community submissions require independent rights verification for the contribution and underlying game content. Document the source URL, rights, attribution, journal identity or class, transformations and asset checksum. An application's software license applies to its artwork only where its terms explicitly grant those rights.

Use the [local asset catalogue](../../../assets/game-media/README.md) to share optimized raster assets and cached textures across surfaces. Image display works offline. Keep separately licensed media with its notices and check its terms before packaging, publication, or a change of use. The original schematic artwork in the historical design references describes layout only.
