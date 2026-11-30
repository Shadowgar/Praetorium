# Praetorium roadmap

All systems. One command.

Current development source baseline is 0.1.0-alpha.4. Phase 03 is integrated and focused live native OpenAI acceptance is recorded on the preceding alpha.3 executable. The DIFF-02 Windows checkpoint is for owner acceptance. Full consolidated runtime and release acceptance remain open.

## Version milestones

The complete 181-item research scope is the gate for 1.0, not the first public build. Foundation work belongs to the 0.1.x series. The first public Windows alpha is on hold pending owner-accepted functional and visual differentiation and the existing release gates; completion of all 181 requirements is still the separate 1.0 gate. Subsequent 0.x minor milestones can track the twelve sequential specialist packages, in the owner-approved order: exobiology, exploration/navigation, outfitting/engineering, trading/carriers, mining, colonisation, combat/missions, Odyssey, Guardian/Thargoid, Powerplay/BGS, passenger/rescue/tourism and intelligent training. Minor numbers can exceed 9; there is no automatic promotion to 1.0. Additional 0.x milestones are permitted for shared architecture, performance, integration and beta stabilization.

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
| DIFF-04A | Original visual identity and interface design | Earlier concepts rejected. Redesign exploration is isolated in `experiment/praetorium-command-environment` pending separate owner review. |
| 04+ | Advanced gameplay intelligence and specialist integrations | DIFF-02 is the active functional tranche. Follow-on intelligence, command-environment implementation and specialist expansion remain separately scoped. |
| Public alpha preparation | Windows packaging, distribution and release-readiness gates | Deferred until differentiation is demonstrated and owner authorizes preparation |

Phase 01E was an identity and repository transition, not a replacement for the outstanding 01D tranches. Historical verification applies to its recorded revision. The initial alpha dashboard check does not complete 01D-W.

## Public alpha differentiation gates (owner decision)

Public alpha distribution is deferred by owner decision until Praetorium demonstrates meaningful functional and visual differentiation from its Elite Nexus foundation. Renaming, recoloring, inherited feature fixes, performance work and the presence of an AI provider alone do not satisfy this gate. The owner must accept demonstrated new workflows and an original interface against an identified upstream baseline, without implying that Elite Nexus lacks a capability unless verified. All existing safety, licensing, data-integrity and distribution requirements still apply.

| Gate | Demonstrable acceptance |
| --- | --- |
| DIFF-01 — Native OpenAI integration | G2-009/010: owner-accepted native Responses provider and bounded, evidence-grounded tool orchestration, distinct from the existing Custom compatibility path. |
| DIFF-02 — Persistent objectives and contextual memory | G2-013: scoped objectives, progress and decisions persist across restart; owner-controlled review/reset and commander isolation. |
| DIFF-03 — Proactive gameplay intelligence | Contextual, explainable recommendations triggered by observed gameplay changes, with bounded work, uncertainty, dismissal and opt-in controls; no unattended gameplay. |
| DIFF-04 — Original visual identity and command-center interface | Design and owner-approve an independent theme and desktop design system (typography, colors, spacing, navigation, components, iconography, states and accessibility), then implement an original objective-and-decision-oriented shell, dashboard and representative gameplay workflows. A palette swap or renamed inherited pages is insufficient. Preserve functionality, performance, keyboard access, readability and attribution. Review original mockups before implementation; do not copy proprietary assets. |
| DIFF-05 — Substantially expanded specialist engine | At least one owner-accepted specialist package with demonstrably new useful gameplay capabilities; prioritize exobiology and exploration, retaining the approved 181-ID scope and individual acceptance rules. |
| DIFF-06 — Integrated cross-gameplay planning | At least one owner-accepted end-to-end objective linking multiple gameplay domains through shared deterministic services, progress tracking, evidence and explicit action confirmation. |
| DIFF-07 — Safe distribution and release acceptance | Existing Windows packaging, exact corresponding source, licensing, privacy, security, database, accessibility, gameplay and provider/release gates resolved or explicitly dispositioned where permissible; separate owner publication approval required. |

The owner moved DIFF-02 ahead of visual design approval after rejecting the earlier concepts. Functional work proceeds from integrated `main` on one short-lived implementation branch with one PR. The single experimental design branch may coexist. Functional assignments leave its checkout, changes, builds and integration to the separately scoped redesign work. After DIFF-02, the functional priorities remain proactive decision support, exobiology and exploration specialist expansion, and integrated gameplay planning. DIFF-04B requires a separately approved design and implementation assignment. The original phase identifiers, all 181 requirements and public distribution gates still apply.

## Delivery approach

Work through one bounded requirement or coherent slice at a time, using the risk-based checks in [AGENTS.md](AGENTS.md). Phase 01D-W retains representative end-to-end gameplay coverage, but does not automatically repeat every unit test, toolchain or platform. Phase 02 uses measurements to identify actual bottlenecks and quality defects rather than speculative refactoring. Full cross-platform verification is reserved for an explicitly authorized acceptance need.

Phase 03 establishes a first-class OpenAI text assistant with bounded context, cancellation, validated tools and explicit authorization. Phase 04+ extends existing game-state and specialist capabilities into connected decisions, persistent goals, VoiceAttack interoperability, desktop command interfaces, paired tablet displays and VR. Evaluate compatible community integrations and their terms as needed; no repeated broad ecosystem audit or unauthorized gameplay automation.

No unfinished capability has a committed release date or version. Production service access, signing and publication require separate approval. Performance, accessibility, privacy, licensing and data integrity remain applicable throughout.

Use [BACKLOG.md](BACKLOG.md) for the requirement-level working queue. The [improvement register](docs/GEN2_IMPROVEMENTS.md) retains completed evidence and historical ENX identifiers. Earlier detailed research remains in its original repository; do not duplicate private materials into this public roadmap or load the entire audit for a routine assignment.
