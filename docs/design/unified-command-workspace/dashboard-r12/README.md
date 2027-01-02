# Dashboard R12 — approved native presentation contract

## Current R12 direction — 16 December 2026

Follow the [presentation freeze and recovery plan](RECOVERY.md). This takes precedence over earlier stage sequencing, resource holds and per-phase acceptance instructions for R12. Keep 01–05 scoped decisions. Phase 06 gameplay acceptance remains open. When assigned, complete 07–12 as one native Rust/egui presentation package with a consolidated visual review. Preserve both parity inventories for final acceptance. Keep PR #69 draft and all 181 requirements intact. Separate authorization follows for targeted architecture and gameplay repairs, then integrated owner acceptance before roadmap continuation. No release or merge.

## Historical governance — 14 December 2026 — Dual-parity recovery (owner authorized)

The [Praetorium Dual-Parity Implementation Standard](../../../DUAL_PARITY_STANDARD.md) is binding for all approved UI assignments. R12 remains the exact approved visual/interaction target; preserve existing functionality independently. 100% of both applicable inventories must be verified, no unauthorized substitutions, no material unresolved deviations. Prior native R12 presentation at `7acc1b8bb0c6eb61736d51718ed369fdf63cd63e` (draft PR #69 checkpoint `938531d0a4a0082d4859c9f2f9c61627b27901b5`) is rejected for material visual/interaction nonconformance. Functional progress remains potentially reusable. Compilation, contained geometry and label-presence tests did not establish visual fidelity. No framework migration justified. Retain native Rust/egui.

Stage 00 governance, then **Stage 01 only** (DASH-01 shell/sidebar/shared visual foundation) under a separate bounded execution prompt. Each subsequent stage requires independent review and explicit owner acceptance of the preceding stage. No automatic advance. Exact matched reference/native comparison and focused functional regression evidence are mandatory. The protected integrated alpha.16 and owner data remain unchanged; PR #69 stays draft/unmerged. No merge, release, version increment, provider/control expansion or production replacement authorized. Core/Objectives and P01–P12 remain held until integrated R12 acceptance. Preserve all 181 requirements, existing parity obligations, historic evidence and deferrals. This section supersedes older current-checkpoint, single-closure sequencing and conflicting visual dimensions below, not the original approved design or safety and functionality constraints.


**Owner-approved design, 14 December 2026. Not shipped functionality.**

[Interactive reference](praetorium_dashboard_review12.html) uses simulated data with a generic commander identity. Native Rust/egui remains the target; use existing design tokens, light/dark and accent settings. Do not embed HTML or copy demo values, scenario controls or scripted replies. Preserve existing [design system](../DESIGN_SYSTEM.md), [UI parity](../UI_PARITY_REGISTER.md), [Objectives UX](../ALPHA16_OBJECTIVES_UX_REVIEW.md), original roadmap, conditional requirements and acceptance gates. No implementation authority is granted here.

## 2. Permanent product rules

Desktop is strategic intelligence, planning and decision support; future iPad is tactical instrumentation and touch controls; VoiceAttack/HCS is hands-free game interaction. Preserve R4 shared cockpit state; no new transport, game input, voice provider or iPad work implied. Pocket TTS CPU-only is owner-selected architectural direction, not a claim of feasibility or implementation.

Preserve all 22 workspace destinations and stable page IDs, every existing control, data field, workflow, conditional state, provider consent, storage, budget, notices, HUD, support and setup path. Sidebar opens full native pages, Dashboard instruments open contextual details, and detail shortcuts open related full workspaces with supported context. Do not replace existing pages with modal previews. Existing parity source inventories control over omissions from HTML. Only approved first-view rearrangements (e.g., finances in toolbar, compact variants) may reduce default visibility; full information must remain accessible. No removal of functionality.

Use the whole available client area, readable type, meaningful compact labels, content-driven sizing and relevant information. No fixed equal-height empty boxes, oversized headings, filler metrics, artificial decoration or duplicated panels. Preserve theme/contrast and keyboard affordances. No outer Dashboard scroll in supported idle/conversation layouts; genuine detail and conversation overflow can scroll internally. Dedicated pages can scroll. Dialogs size to content and viewport; use multi-column layouts, consistent expand/close, focus restoration and contextual links. Urgent watch access is non-negotiable, including when layouts lock or dialogs are open.

## 3. Approved component contracts

| ID / visual reference | Required summary and behavior | Expanded details / native reuse | Scope limit |
|---|---|---|---|
| DASH-01 shell (R02, R07, R12) | Existing 22 destinations, expanded/compact rail, distinct icons, searchable workspace names, favorites, current selection, relevant shortcuts. Retain keyboard navigation. | Actual native workspace dispatch and settings persistence, not placeholder pages. | No new workspace redesign. |
| DASH-02 toolbar (R02) | Session, commander, credits, local-game vs external services. Eliminate permanent finances/holdings boxes while retaining meaningful contextual holdings. | Commander ranks, profile, affiliations and existing details; credit balance, cash flow, realized/held, costs and other assets; service capabilities, freshness/errors, permission states. Preserve existing controls and all source fields. | Request providers are not permanently connected; no new provider integrations. |
| DASH-03 system (R03) | Current system, location/mode, supported star class/scoopability, political/economic facts; discovery coverage when relevant; last-known identity when unverified. | Overview; stars/bodies; stations/services/pads; factions/conflicts; signals/opportunities; evidence. Select body without losing context. Reuse journal/location/exploration records. | No invented system map or new astronomy/political engine. Representative graphics labeled; richer P02/P10 data later. |
| DASH-04 navigation (R04) | Next system/distance, destination, jumps/distance remaining, selectable stellar route, scoopable/non-scoopable/unknown and boost class, recorded fuel, non-scoopable streak, route state. Docked/no route compact; retained route while paused; degraded unverified. | Itinerary, fuel/refueling, evidence/limits; reuse route and existing star classification service; distinguish visited/skipped/remaining and route deviation where supported. | No exact fuel forecast without validated inputs. No auto-plot/game command. Three approved P02 extensions remain mandatory roadmap items. |
| DASH-05 environment (R05) | Docked facilities, travel destination context, survey body characteristics, landed/on-foot conditions, redemption services, trade access, mining ring, combat environment; omit irrelevant/unsupported panel. | Current supported environment facts and evidence; no repetition of ship, navigation, financial or mission instructions. | Do not implement unsupported local-intelligence engine, market-board access or fake availability. |
| DASH-06 objective (R06) | Single goal identity, recommendation and rationale, decision/next action first, state/progress/confirmed vs held/unknown rewards. No objective, draft, proposed, accepted, executing, blocked, paused, settled, reassessment. | Decision, plan/milestones, alternatives, evidence/results; real existing objective management and explicit accept/activate. Preserve active vs viewed identity and accepted mission scope. | Native comparative intent defect is separately bounded Core work; no false recommendations or replacement of goal from a question. |
| DASH-07 activity (R07) | Planning profitability ranges, route arrival tasks, survey coverage, exobio sample segments, trade demand vs cargo, mining inventory composition, combat evidence, redemption ledger, degraded unavailable results. Unrank insufficient evidence. | Selected candidate, body, species, buyer, resource or result evidence, plus dedicated workspace links. Use existing specialist state and models. | No new specialist estimators solely to populate the Dashboard; don't imply unverified bonuses or live offers. |
| DASH-08 ship (R08) | Ship identity, hull, fuel, heat, cargo, shield activation vs strength, fractional pips, operational flags, FSD/mass lock, context and freshness. Docked readiness, flight, combat, landed, on foot, SRV, disconnected. | Condition, flight systems, loadout/readiness, evidence. Preserve R4 model and all native Fleet/Engineering information. | Retained ship readings distinct from active suit/SRV readings; no new desktop game controls or assumed module condition. |
| DASH-09 Watch (R09/R11) | Anchored attention strip above instruments, immediate/before action/opportunity/information priority, explicit label/icon, critical remains visible after acknowledgement. | Attention queue, consequence, supported next response, evidence, unresolved/acknowledged state, workspace link. Deduplicate by condition identity; update/resolve from evidence. | No fabricated detection or all-clear on connection loss. Advanced predictive/shared alerts follow existing roadmap. |
| DASH-10 Ask (R10–R12) | Bottom-anchored ChatGPT-style multiline composer, plus/context, microphone options as supported, send, conversation visibility; Enter submits, Shift+Enter newline; integrated conversation column. | Shared existing Ask conversation, contextual snapshot, evidence and links; same history in full Ask; preserve provider setup, limits, cancel and authorization controls. | No scripted AI responses in production. Unsupported attachments, speech or inference remain truthful; no new AI provider or voice service in UI closure. |

### Objective workspace obligations (separate from the Dashboard summary)

Carry all OBJ-UX-01–18 from the authoritative review, not just the R06 example. Bounded UI rehabilitation: 01 compact title, 02 single goal identity (active/viewed), 11 shared composer, 13 plain language, 16 decision-first density, 17 responsive/accessibility/parity of changed surfaces. Shared Core/Objective follow-up: 03 natural-language-first goal creation (starter/manual/advanced; review criterion and conditions; explicit activation), 05 distinguish goal/opportunity/mission/action/evidence, 06 next action before timeline, 07 preview/accept/continue with expiry, 08 blocked cause/recovery alternatives, 09 actual vs held vs unknown attribution and time, 12 alternatives and evidence, 15 game contracts vs Praetorium plans, 18 native/AI rationale and limits. 04 basic contextual help in Dashboard closure; complete guided first-goal flow through P12/LEARN-02; 10 preserve existing conversation/drafts now, deeper optional preference later; 14 preserve all existing edit/pause/resume/complete/delete safeguards, richer management separately scoped. This proposed sequencing does not cancel or mark any OBJ-UX item complete. Objectives may scroll; no permanent blank conversation pane. LEARN-01 glossary/reference, LEARN-02 guided objective, LEARN-03 onboarding and LEARN-04 optional narration remain separately scoped. R12 glossary is not full training acceptance.

## 4. Adaptive composition and state model (R11/R12)

Keep rail, toolbar, attention strip and composer anchored. Each state has a preferred instrument arrangement, not a fixed size allocation. Current context is independent of pinned activity and locked layout. Use the current native model as evidence, with an explicit unknown/retained branch; manual pin selects a view, never relabels old data live. Use semantic activity transitions rather than reacting to every journal update. Multi-activity ambiguity falls back to stable relevant layout, user control or explicit uncertainty. Critical alerts bypass normal transition deferral. Transition timing/hysteresis implementation details to be selected and tested, not prescribed as invented timing constants.

| Context | Primary focus | Supporting information |
|---|---|---|
| Docked/planning | Objective and opportunity comparisons | System, facilities, ship readiness, inactive route |
| Travel | Route and arrival intelligence | System, objective, flight state, environmental facts |
| Survey | Body/scan priorities | System, route, objective, ship/environment |
| Sampling | Biological collection | Surface conditions, objective, retained ship, route |
| Trade | Demand, cargo and net proceeds | Delivery access, ship, route, objective |
| Mining | Resource/extraction/capacity | Ring evidence, ship, route, objective |
| Combat | Central full ship monitor | Watch first, combat context and objective |
| Redemption | Actual settlement and next opportunities | Facilities, route, ship, objective |
| Degraded | Recovery and evidence limits | Last-known information; hide unsupported panels |

Conversation: dedicated integrated region, not overlay covering telemetry. Compact secondary instruments as needed. Full details remain one action away. Prioritize Watch and ship critical readings above lower-priority details; scroll conversation content only. Closed conversation restores activity layout. Use progressively richer instrument variants if space permits, measured native content and actual usable logical viewport. No filler to meet a size target.

### Eight R12 refinements (all approved at design level)

1. Personalization: persist rail/favorites, locked arrangement, independent activity pin, beginner hints and contrast using existing validated settings path. Reset display settings without deleting game data, credentials or objectives. Corrupt/old settings safely default; no accidental commander mixing. HTML browser-local persistence simulated in tests; actual local storage reopening not established.
2. Independent activity pin: preserve selected activity instrument while live system/route/ship/objective/Watch update; mark retained identity, age, source and unavailable information; Inspect current activity shortcut; unpin resumes context. Never freeze safety observations. Distinguish locked placement from pinning content.
3. Space optimization: content-aware full, compact, summary and minimal variants; remove irrelevant panels, allocate reclaimed space to useful information; no illegible text. Restore detail as viewport permits.
4. Conversation sizing: maintain anchored multiline composer and Watch, bounded independently scrolling thread; preserve draft/caret/attachments and current selection. Test small combat + multiline and degraded state; keep essential instruments visible.
5. Beginner assistance: optional terminology definitions, searchable guide and contextual links, nonblocking. Version/source full learning content later; do not force lessons or treat glossary as completed P12.
6. Navigation refinement: distinct icons, tooltips/accessible names, relevant shortcuts, dedicated pages, return context and stable favorites. Keep all page IDs, controls and behavior.
7. Transition behavior: defer noncritical rearrangement during detail inspection; preserve open record, workspace, draft and focus; show incoming critical evidence immediately; resume pending activity when appropriate. Locked placement remains stable; no loss of mission state. Use real event replay for validation; remove prototype-only test switches from native UI.
8. Accessibility: enhanced contrast, readable labels, non-color status cues, focus ring, dialog focus restoration, reduced-motion preference where applicable, keyboard access. Ctrl+K search, Alt+H help, Alt+D main content, Escape close, Enter/Shift+Enter composer subject to existing app shortcut conflicts and owner-approved equivalent. Native accessibility and DPI validation pending; no conformance claim.

## 5. Evidence and intelligence invariants

All displayed facts must carry meaningful scope (commander/session/ship/system/body/mission as applicable), source, freshness and observed/estimated/retained/unknown status. Distinguish absent, confirmed zero, no report, stale, request failure and unsupported. Never infer biological eligibility or first footfall from missing catalog records. Separate held data, estimated sale, confirmed cash, net proceeds and objective attribution. Do not infer station availability, module integrity, current shield strength or safety from unrelated status flags. Distinguish game and remote-service readiness, permission vs availability, local/replay vs live. Retain native data and journal pathways. No new network activity or uploads by default, no credentials in diagnostics, no automatic game input or undocumented provider access. Shared view models should consume existing authoritative services, not duplicate their business logic.

Local intelligence (GalNet, community goals, nearby events/activities, factions/conflicts) is a future feasibility decision: verify supported sources, permissions, current coverage and relevance before exposing claims. No placeholder matrix or inferred unaccepted mission-board offers.

## 6. Recommendation register: all earlier review findings carried forward

Status keys: **D** = approved design with native presentation implementation pending; **R** = retained roadmap enhancement, not approved to implement immediately; **G** = explicit governance/feasibility gate. Original requirement traceability is retained in the project governance register. These design IDs do not add to the original 181.

| ID | Improvement | Status / intended delivery |
|---|---|---|
| REC-01 | Collapsible rail, favorites, search, icons, shortcuts, persistence | D DASH-01/R12 |
| REC-02 | Commander, session, credit/holdings, truthful connections, complete native field access and dialog sizing | D DASH-02 and shared parity |
| REC-03 | Compact stellar identity and complete reachable system/body/station/faction/conflict/evidence views | D DASH-03; R richer orbital/system intelligence P02/P10 |
| REC-04 | Long routes, validated fuel forecasts, comprehensive pre-arrival intelligence (explicit owner-approved future improvements) | R P02 EXP-03/04/08/09/10/11/13/16 |
| REC-05 | Rich surface/planetary environment, ring/hotspot/resource conditions | R P01/P02/P05/P08; D hide irrelevant and reclaim space |
| REC-06 | Proactive reassessment without interruption, explainable recommendations, historical realized outcome estimates | R existing Core plus specialist ledgers; preserve explicit acceptance, budget and evidence |
| REC-07 | Exobiology species imagery, values, collection guidance, minimum genetic diversity, sample locations | R P01; G licensed assets and accurate prediction/eligibility |
| REC-08 | Planetary/orbital visualization, fuller survey intelligence | R P02 |
| REC-09 | Market trends, demand and projected net; refinery/extraction rates and sale planning | R P04/P05 |
| REC-10 | Contract progress/combat outcomes, Odyssey equipment/activity, Powerplay/faction instruments | R P07/P08/P10 |
| REC-11 | Independent pin and retained/current distinction | D DASH-07/R12 |
| REC-12 | Authentic ship imagery/loadout, module integrity/power, mission-specific readiness | R P03 plus specialist packages; G rights/telemetry availability |
| REC-13 | Fuel/arrival predictions, historical ship-condition/performance trends, SRV and suit instruments | R P02/P03/P08 and relevant specialist packages |
| REC-14 | Context-aware alerts, predictive verified warnings, thresholds, shared notification service, logbook history | D truthful supported Watch presentation; R Core/Settings/Logbook and specialists |
| REC-15 | Persistent conversations, streaming/cancellation, interactive results, authorized fallback | D preserve existing supported Ask functions; R missing infrastructure only after gap audit; no new provider permission |
| REC-16 | Screenshot/document analysis, proactive contextual assistance | R assistant infrastructure/Core, G consent/rights/feasibility |
| REC-17 | Local CPU Pocket TTS, transcription, spoken notifications, HCS integration | R separately authorized voice milestone; G benchmark, compatibility, privacy/licensing; no proprietary pack changes |
| REC-18 | iPad tactical instrumentation and touch controls, coordinated notifications, distinct desktop role | R companion milestone; G transport/control/security approval |
| REC-19 | Full game encyclopedia, first-objective wizard, first-start tutorial, optional narration, learning record | R P12/LEARN-01–04; D basic glossary now |
| REC-20 | Compact composition, anchored Watch, responsive conversation, personalization, transition stability, accessibility | D R11/R12; native validation pending |
| REC-21 | Colonisation, Guardian/Thargoid, passengers/rescue/tourism and other activity-specific views beyond nine prototypes | R P06/P09/P11 plus remaining specialist scope; not precondition for Dashboard closure |
| REC-22 | Local intelligence including GalNet/community goals/local opportunities | G source feasibility, privacy/coverage; R appropriate specialist package if approved |

## 7. Bounded delivery and acceptance plan — proposed, not an implementation assignment

A. Governance checkpoint: preserve approved presentation, historical decisions and original requirements. The existing application and open implementation draft remain protected; no implementation, merge, version increment, rebase or release authorization follows from this document.

B. One coordinated native UI closure: reuse existing native state, preserve all page parity, apply the approved shell, toolbar, contextual detail and adaptive composition, R12 settings and interaction rules, and existing supported Watch/Ask behavior. Use small composable components, not HTML embedding or a new data engine. Identify unavailable data with explicit states; record genuine backend gaps in specialist register rather than implementing them ad hoc. Preserve R4 cockpit and current saved settings/data. Audit actual source inventory before coding each changed surface; include exact locators and before/after behavior. No broad repetitive test matrices or repeated release builds.

C. Targeted Core adequacy/intent correction with directly related Objectives UX: distinguish analytical comparison from new objective intent; use adequate native evidence when sufficient, authorized scoped research when not, clear limitation/clarification when necessary; preserve consent, budgets, scope/revision identity, explicit activation and zero-request native fast paths. Reproduce the comparative-question regression and test original cases. No Core rewrite, phrase catalogue or invented live results. Use permissioned connected test independently of diagnostics, with replay isolation and no uploads. This correction precedes P01. Group related UI and Core work if owner approves, but keep separate acceptance gates and no scope creep.

D. Resume P01–P12, in original order, then integrated product acceptance and release qualification, separately authorized distribution. No new series of Dashboard-only revisions for deferred specialist features.

### Native acceptance gates (focused, risk-based)

| Gate | Minimum evidence / pass criterion |
|---|---|
| A1 parity | Source-item inventory for all changed surfaces and newer accepted alpha.16 items; native field/action paths verified or explicitly owner-dispositioned. No missing mandatory parity, no replacing full pages with modals. Exercise all 22 destination paths and representative return links. |
| A2 layout | Representative nine gameplay contexts in native usable client areas equivalent to approved 1920×1080, 1440×900, 1280×800 prototype viewports; account for window chrome/DPI. At least normal and constrained DPI/theme cases, measured content bounds and representative captures, not redundant screenshots for every combination. No outer Dashboard scroll, clipped important controls or unreadable reductions; Watch continuously reachable. |
| A3 interactions | One coherent replay covering sidebar/search/pin/settings reload and reset, lock vs independent pin, detail selection, incoming warning with dialog open, pending layout, workspace return, multiline draft and conversation. Test corrupt preference fallback; real persistence; keyboard focus and contrast. |
| A4 data truth | Live/retained/unknown fixtures; local disconnected vs permissioned remote request failure; ship/on-foot/SRV identity, fractional pips, shield flag/strength, route unknown and skipped legs, held vs realized money; no stale data represented as current. Preserve accepted mission through comparison, degraded and recovery. |
| A5 Core seam | Comparative question does not stage a new goal; explicit goal creation still works; adequate native answer no external call; evidence-limited authorized research/fallback bounded by consent and budget; blocked case preserves goal. Use representative connected evidence, no real secret exports. |
| A6 performance and build | Focused existing/new tests for changed contracts, one final appropriate Windows build at exact head; review normal resource impact with representative game workload, avoid speculative optimization. Report actual CPU/GPU/memory/frame effects where measured; no invented thresholds. Release build/distribution separately authorized. |
| A7 owner gameplay | Owner-approved representative docked→travel→survey→sample→sell or selected available activity plus degraded/recovery, exact build and observed evidence. Record defects and unresolved limits; no full acceptance solely from mockups or automated tests. |

Prototype evidence: previous R12 report records 27/27 idle checks and 12/12 conversation/draft checks in Chromium, zero reported JS errors; storage was simulated. Not rerun for this consolidation. Native DPI/theme/keyboard/platform accessibility, actual game data, full source-item parity, genuine connected Core behavior and performance remain unverified. Subjective design scores are not acceptance metrics.
