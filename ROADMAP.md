# Praetorium roadmap

All systems. One command.

Current development source baseline is 0.1.0-alpha.7. Phase 03 is integrated and focused live native OpenAI acceptance is recorded on the preceding alpha.3 executable. G2-013/DIFF-02 is integrated in PR #27 and the alpha.4 executable has scoped live acceptance; remaining tests are tracked in BACKLOG.md. Full consolidated runtime and release acceptance remain open.

Owner-approved rapid-alpha policy (2026-12-03): integrate technically verified scoped work, batch playable builds, accept naturally during gameplay, defer exhaustive qualification to beta/pre-release. All functional requirements and integrated acceptance gates remain. See [AGENTS.md](AGENTS.md#rapid-alpha-development--owner-decision-2026-12-03).

## Version milestones

Foundation work belongs to the 0.1.x series. All 181 requirements and all-package functional integration must be accepted before the full redesign; the first public executable is deferred until that redesign, differentiation and all applicable release gates are accepted. Completion of all 181 is necessary but not sufficient for 1.0; publication and promotion require separate owner approval. Subsequent 0.x minor milestones can track the twelve sequential specialist packages, in the owner-approved order: exobiology, exploration/navigation, outfitting/engineering, trading/carriers, mining, colonisation, combat/missions, Odyssey, Guardian/Thargoid, Powerplay/BGS, passenger/rescue/tourism and intelligent training. Minor numbers can exceed 9; there is no automatic promotion to 1.0. Additional 0.x milestones are permitted for shared architecture, performance, integration and beta stabilization.

All 181 research IDs must be individually accounted for with verified acceptance or an explicit owner-approved final disposition for evidence-dependent proposals. Deferred or unverified requirements remain open, including any currently deferred specialist expansion. The full research register stays private; this public roadmap records the completion rule only. Version numbers and public release dates remain owner-approved, not preassigned promises.

## Original phase sequence

The original phase and G2 requirement identifiers are retained for traceability. Lean development changes how work is performed, not which requirements remain in scope. REL, AI and INT labels from the simplified backlog are retained as aliases.

| Phase | Outcome | Status |
| --- | --- | --- |
| 00 | Foundation audit and specialist ecosystem assessment | Historical baseline accepted with recorded exceptions |
| 01A | Model connection and assistant isolation | Integrated |
| 01B | Journal continuity, ownership and provenance | Integrated |
| 01C / 01C-W | Independent identity, trust and Windows gameplay baseline | Integrated; earlier Windows gameplay acceptance recorded |
| 01D-A | Storage and protected operation safety | Integrated; historical Windows and hosted checks passed |
| 01E | Praetorium identity, versioning and repository consolidation | Integrated; initial Windows alpha build and dashboard accepted |
| 01D-B | Trading, market and fleet carriers | Implementation integrated — ENX-030–038; consolidated acceptance pending |
| Recovery | Restore inherited gameplay and service functionality | PR #15 / ENX-039 integrated; focused verification and preliminary owner smoke passed; community integrations, assistant tools and remaining parity acceptance next |
| 01D-C | Exploration, exobiology, colonisation and statistics | Integrated PR #22; focused exobiology acceptance recorded, remaining gameplay checks carried forward |
| 01D-D | Build imports, fitting and remaining interface defects | Integrated PR #23; 8/8 owner acceptance passed; remaining live checks carried forward |
| 01D-W | Consolidated foundation verification | Integrated PR #24; alpha.3 launch accepted; [targeted verification matrix](docs/GEN2_IMPROVEMENTS.md#phase-01d-w--consolidated-foundation-verification) recorded; deferred gameplay and release gates remain open. |
| 02 | Performance and existing feature quality | Integrated PR #25; focused owner acceptance and launch passed; [Phase 02 evidence](docs/GEN2_IMPROVEMENTS.md#phase-02-performance-and-existing-feature-quality), deferred map and accessibility checks remain open. |
| 03 | Native OpenAI integration | Integrated PR #26; focused live text and gameplay function calling accepted; DIFF-01 accepted within verified scope. |
| DIFF-04A | Original visual identity and interface design | Earlier concepts rejected. `experiment/praetorium-command-environment` remains dormant until all-package functional acceptance; separate design approval required thereafter. |
| 04+ | Advanced gameplay intelligence and specialist integrations | PR #27 integrated; scoped G2-013 acceptance recorded. PR #28 measurement foundation integrated with scoped owner acceptance. PR #29 native credit/system answers and Ask presentation integrated with scoped owner acceptance. PR #30 integrated native fleet/ordinal/objective answers and selective cargo tools; owner reported all five native checks passed. PR #31 integrated bounded contextual selection and compact evidence with scoped acceptance; cargo refresh live verification and ambiguity/freshness limitations remain open. PR #32 integrated CORE-01 relational storage, migration and rollback with scoped owner-reported production acceptance. PR #33 integrated CORE-02A deterministic scoped relevance retrieval with scoped acceptance of synthetic and Release evidence. PR #34 integrated CORE-02B native contextual retrieval with scoped owner-reported gameplay acceptance. PR #35 integrated CORE-03A objective assessment and next-step guidance with scoped screenshot-supported acceptance. PR #36 integrated CORE-03B bounded plan previews with scoped screenshot-supported acceptance. Owner feedback requires functional Objectives correction before further Core expansion. PR #37 integrated CORE-UX01A with scoped desktop acceptance. PR #38 integrated CORE-UX01B as a technical foundation only. UPSTREAM-M01 integrated as alpha.5; CORE-03C integrated at 91b4f4f4 (alpha.6) with scoped owner live survey/sampling acceptance; CORE-03D alpha.7 technically integrated at bfaf255 (tested head 91f6217); persistent missions, journal progression and verified V3 recovery. Production V1→V2→V3 conversion and ordinary alpha.7 launch succeeded per owner report; natural live acceptance remains open. Event/outcome and remaining Core gates still precede sequential specialist packages. |
| Public alpha preparation | Windows packaging, distribution and release-readiness gates | Deferred until all 181 and integrated functional acceptance, subsequent redesign and release gates; separate owner authorization |

Phase 01E was an identity and repository transition, not a replacement for the outstanding 01D tranches. Historical verification applies to its recorded revision. The initial alpha dashboard check does not complete 01D-W.

## Public alpha differentiation gates (owner decision)

Public alpha distribution is deferred by owner decision until all 181 requirements, all-package functional integration, subsequent full redesign and existing release gates are accepted. Meaningful functional and visual differentiation from the Elite Nexus foundation remains required. Renaming, recoloring, inherited feature fixes, performance work and the presence of an AI provider alone do not satisfy this gate. The owner must accept demonstrated new workflows and an original interface against an identified upstream baseline, without implying that Elite Nexus lacks a capability unless verified. All existing safety, licensing, data-integrity and distribution requirements still apply.

| Gate | Demonstrable acceptance |
| --- | --- |
| DIFF-01 — Native OpenAI integration | G2-009/010: owner-accepted native Responses provider and bounded, evidence-grounded tool orchestration, distinct from the existing Custom compatibility path. |
| DIFF-02 — Persistent objectives and contextual memory | G2-013: scoped objectives, progress and decisions persist across restart; owner-controlled review/reset and commander isolation. |
| DIFF-03 — Proactive gameplay intelligence | Contextual, explainable recommendations triggered by observed gameplay changes, with bounded work, uncertainty, dismissal and opt-in controls; no unattended gameplay. |
| DIFF-04 — Original visual identity and command-center interface | Design and owner-approve an independent theme and desktop design system (typography, colors, spacing, navigation, components, iconography, states and accessibility), then implement an original objective-and-decision-oriented shell, dashboard and representative gameplay workflows. A palette swap or renamed inherited pages is insufficient. Preserve functionality, performance, keyboard access, readability and attribution. Review original mockups before implementation; do not copy proprietary assets. |
| DIFF-05 — Substantially expanded specialist engine | At least one owner-accepted specialist package with demonstrably new useful gameplay capabilities; prioritize exobiology and exploration, retaining the approved 181-ID scope and individual acceptance rules. |
| DIFF-06 — Integrated cross-gameplay planning | At least one owner-accepted end-to-end objective linking multiple gameplay domains through shared deterministic services, progress tracking, evidence and explicit action confirmation. |
| DIFF-07 — Safe distribution and release acceptance | Existing Windows packaging, exact corresponding source, licensing, privacy, security, database, accessibility, gameplay and provider/release gates resolved or explicitly dispositioned where permissible; separate owner publication approval required. |

DIFF-02 is accepted within its documented scope. Functional work proceeds from integrated `main` on one short-lived implementation branch with one PR. The experimental design branch remains dormant until all 181 requirements and integrated functional acceptance. Shared intelligence work proceeds in bounded slices: measure baseline and account for usage, improve native dispatch and context efficiency, approve and validate any memory migration, and establish minimal shared objective/planning contracts needed for P01. Then complete P01–P12 in original order, with no advancement before individual and full-package owner acceptance. All-package functional integration precedes DIFF-04B. The original identifiers and gates remain unchanged.

Before each specialist package, establish a per-ID matrix, baseline and measurable full-loop objectives. Verify each applicable ID using actual gameplay or actual-gameplay-driven evidence, with automated/fixture tests as supplements. Test native functionality with AI disabled/no key; compare against equivalent baseline conditions and actual outcomes, then validate authorized AI explanations and planning against those same services. Include preparation, execution, recovery and reconciled rewards/costs; retain uncertainty and confounders. Technical-only/unavailable conditional cases require explicit owner final disposition; unverified is not passed. Obtain owner signoff before the next package. After all 181 IDs and integrated functional acceptance, revisit the dormant redesign, then resolve release gates before separately authorized distribution.

**User-facing acceptance.** Ordinary players should be able to understand changed workflows without developer assistance. Provide clear persistent labels and units, plain language, meaningful empty/unknown/error states, evidence and local timestamps (original available for inspection), concise contextual guidance and sensible defaults. Use progressive disclosure, accessible keyboard/focus behavior and readable existing components; separate destructive actions and explain consequences. Show useful answers rather than raw internal fields unless requested. Verify representative changed screens with the owner and record uninspected variants. This is incremental usability, not authorization to redesign the application.

**Storage management.** Use one persistent active target (`C:\PraetoriumBuild` on Windows) and one ordinary playable executable plus necessary verified rollback binaries/data. Check C: and target-volume free space before substantial builds; warn below 50 GB (decimal), prefer at least 100 GB on C:, and stop if estimated peak demand makes the build unsafe. Separate experimental outputs on D: only with owner authorization. Retire obsolete verification artifacts only after integration/acceptance, dependency and evidence checks, and explicit owner deletion approval. Never automatically delete caches, profiles, evidence or toolchains; no routine `cargo clean`. Record space and any blockers; avoid duplicating targets.

## Shared Cognitive Core — approved mission lifecycle (2026-12-02)

The commander defines the mission; Praetorium generates, monitors and adapts the plan; the commander performs gameplay. The remaining shared Core prioritizes functional intelligence rather than further manual checklist or presentation polish.

| Sequence | Shared capability |
| --- | --- |
| Revised CORE-03C | Integrated, PR #40: automatic bounded local and search-evidence mission generation, scoped live survey acceptance |
| CORE-03D | Technically integrated alpha.7; [V3 storage contract](docs/CORE-03D-V3-STORAGE.md); production conversion and launch succeeded, natural live acceptance open |
| CORE-03/07 | Technically integrated PR #42 at `65f9b5a` from `59c26dd`; five focused tests reported passed, exact-head hosted Windows compile and Codex review passed with zero findings. Bounded local replanning, explicit replacement approval and retained prior evidence; shared Objectives/native Ask; no schema change. Remote leads require route/access checks. Live/visual acceptance pending; no Release build. Combined alpha.8 Release checkpoint authorized after PR #43 integration; build pending. |
| CORE-06/09 | Technically integrated PR #43 at `7ab1bc6` from `e12baaf`; focused Windows tests and regressions reported passed; exact-head CI/review passed, zero findings, all three P2 threads resolved. Journal-backed reward/time/cost reconciliation and shared assessment; conservative attribution and immutable confirmed settlement intervals. V3 SQL schema unchanged, measured checkpoints require alpha.8. Batched Release build and live acceptance pending. |
| CORE-04/05/08 | Remaining intent/context efficiency, controlled adaptive model selection and reasoning budgets; bounded provider validation subject to consent |
| CORE-09/10 | Integrated representative mission, restart continuity, native zero-request operation, safety and owner acceptance |

All ten original CORE-01–10 workstreams remain in scope; this sequence groups shared capabilities rather than deleting requirements. Carry relevant storage/retrieval and intent/context gaps into mission work, retain remaining CORE-08 provider/budget work before Core exit, and reconcile outstanding evidence and optional research dispositions before owner-approved P01 entry.

Reuse existing typed evidence, Objective/PlanProposal, journal/model, SQLite, domain services and optional authorized model adapters. Do not duplicate the planning or state engine. Manual confirmation is reserved for unobservable outcomes or protected decisions; gameplay remains commander-controlled. The market comparison adapter remains a planned consumer, now scheduled for P04 or separately approved foundation work. No specialist algorithms are presumed complete by the Core proof.

PR #38 integrated at `021567ad5b1e486fb8d34db090612f4634fcbb48` with explicit scoped technical foundation approval; it is not acceptance of finished mission intelligence. UPSTREAM-M01 integrated as alpha.5 at c30da8b; CORE-03C integrated as alpha.6 at 91b4f4f4 with scoped owner acceptance. Each new Core slice requires separate authorization. All 181 requirements, P01–P12 order, per-ID gameplay acceptance, full redesign hold, release gates and version policy are unchanged. No implementation or release authorized by this planning update.

## Delivery approach

Work through one bounded requirement or coherent slice at a time, using the risk-based checks in [AGENTS.md](AGENTS.md). Phase 01D-W retains representative end-to-end gameplay coverage, but does not automatically repeat every unit test, toolchain or platform. Phase 02 uses measurements to identify actual bottlenecks and quality defects rather than speculative refactoring. Full cross-platform verification is reserved for an explicitly authorized acceptance need.

Phase 03 establishes a first-class OpenAI text assistant with bounded context, cancellation, validated tools and explicit authorization. Phase 04+ extends existing game-state and specialist capabilities into connected decisions, persistent goals, VoiceAttack interoperability, desktop command interfaces, paired tablet displays and VR. Evaluate compatible community integrations and their terms as needed; no repeated broad ecosystem audit or unauthorized gameplay automation.

No unfinished capability has a committed release date or version. Production service access, signing and publication require separate approval. Performance, accessibility, privacy, licensing and data integrity remain applicable throughout.

Use [BACKLOG.md](BACKLOG.md) for the requirement-level working queue. The [improvement register](docs/GEN2_IMPROVEMENTS.md) retains completed evidence and historical ENX identifiers. Earlier detailed research remains in its original repository; do not duplicate private materials into this public roadmap or load the entire audit for a routine assignment.
