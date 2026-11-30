# Praetorium product architecture — experimental design track

Status: owner-authorized exploration, not an accepted design or implementation specification.
Baseline: 864620ca8552236f2e0568972e8189812c47656f, source 0.1.0-alpha.4. The last accepted playable executable is Phase 03 alpha.3 at 38dbd40.

## Owner decision and scope

The three prior dashboard/theme concepts were rejected: they looked like reskins rather than a fundamentally different product. Explore an adaptive shipboard operating environment using the inherited application's data and gameplay services without making its current page structure the product architecture. Preserve original attribution, existing capabilities, all 181 research obligations, and DIFF-01–07. Public distribution remains deferred.

Keep this experiment separate from the functional roadmap. The next functional assignment is G2-013 / DIFF-02 (persistent objectives and contextual memory), followed by DIFF-03 and specialist work; visual integration is later, when the necessary intelligent capabilities and an owner-approved product design exist. These priorities supersede the prior DIFF-04A-first ordering for scheduling, not scope. Record the sequencing and experimental-branch exception in the next ordinary functional PR rather than writing directly to main from this experiment.

## Isolation and delivery rules

- This is the single authorized long-lived design experiment, not a stacked dependency of normal development. No automatic PR, merge, release, signing, version bump or change to main.
- Use a separate worktree, e.g. D:\Praetorium-Design (choose an unused path), and for any eventual approved executable experiments a separate Cargo target such as C:\PraetoriumDesignBuild. Never overwrite C:\PraetoriumBuild\release\Praetorium.exe or use the permanent gameplay profile. Use synthetic/rights-cleared fixtures, explicit disposable profile and isolation; no live AI or outbound service traffic.
- Begin with product interactions and workflow prototypes only. No dependencies or production implementation before owner approves a prototype tranche. A prototype may be standalone and need not use the production rendering framework. No requirement to finish design before functional milestones.
- Keep functional changes in one short-lived main-based branch/PR at a time. Do not merge experimental code into functional branches. Refresh the experimental branch from accepted main only when needed and deliberately, without rewriting published history. A completed experiment must be reconciled with the then-current main, preserving intervening accepted functionality and tests.
- Retain failed concepts as brief decision records, not permanent parallel branches. Integrate only after explicit owner approval, bounded verification, migration/rollback review and hosted checks. The design gate DIFF-04 remains open.

## Product hypothesis

Praetorium is a commander-operated environment for pursuing objectives and understanding the next decision, not a collection of tools decorated as a starship dashboard. The primary interaction is a continuous operational workspace: activity evidence, objective state, available actions and decision explanations. All tools remain reachable manually. No autonomous game control.

## Architecture hypotheses (evaluate, do not treat as implemented)

1. Journal and game-state evidence -> deterministic activity inference with confidence, freshness, manual override and an unknown state.
2. Commander/source-scoped objective and decision model -> progress, constraints, alternatives and explicit confirmation.
3. Host-owned typed presentation model -> dynamically composed operational workspace, with a stable navigation escape hatch, activity lock, and accessible manual controls. AI may propose bounded data/decisions but cannot supply arbitrary executable UI or silently change settings or game state.
4. Local deterministic services -> existing journal, market, navigation, fleet, engineering, exploration and other specialist capabilities, shared by current and future clients.
5. Optional assistant -> conversational requests, explanations and proposals through the existing bounded orchestration; no paid background calls by default. Offline and no-key modes remain useful.

Keep persistent state and business logic independent of rendering. Evaluate egui, a standalone web-style prototype, and other feasible presentation options against actual performance, accessibility, Windows packaging, maintainability, privacy and compatibility requirements before recommending framework changes. Do not choose a new framework based on appearance alone.

## First design investigations

Prototype the experience from tasks instead of starting with palettes. Use the same fictional commander scenario across prototypes. Illustrate an expedition from an objective to system evidence to target selection, sampling, updated progress and return planning. Also cover transition between flight and station operations, unknown activity, conflicting evidence, manual workspace lock, disconnect/reconnect and refusal/cancellation. Show what changes and what remains stable. Make direct access to existing tools discoverable. Include a no-commander/no-AI experience.

Evaluate whether the experience eliminates navigation between disconnected pages, keeps decisions visible in context, avoids unwanted automatic mode switching, remains legible at gameplay sizes, and provides clear provenance, uncertainty, keyboard focus and safe confirmations. Distinguish proposed functionality from already implemented features. Reject cosmetic-only variations.

## Integration gate

Owner must approve a workflow prototype, independent visual language and feature mapping before any production rewrite. Produce a concrete phased implementation plan with dependency/contract boundaries, frame/resource measurements, accessibility and rollback strategy. Preserve the normal playable build until a candidate is independently accepted; merge only with explicit approval. All remaining release and specialist gates are unchanged.
