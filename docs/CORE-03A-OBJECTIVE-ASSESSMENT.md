# CORE-03A objective assessment and planning contract

Objectives details and native Ask assess the same validated local snapshot against the current verified commander model. The assessment is read-only and carries the objective ID, snapshot revision, authored status, criterion and verbatim saved conditions. A fresh read evaluates running gameplay criteria against the loaded journal. Paused and completed objectives retain saved progress. Commander reports and checklist flags retain their manual provenance.

A confirmed count is scoped to its evidence. Survey and Vista Genomics totals describe the loaded journals. A zero means no qualifying recorded value in an available evidence set or an explicitly recorded zero. Missing balance snapshots, commander reports and arrivals stay unavailable. Unsold sample estimates stay separate from itemized sale proceeds. A new session needs its own verified arrival. An older credit snapshot or an offline arrival may support a last-recorded assessment, with verification as the next step.

## Future proposal inputs

- **Identity and revision.** Carry a scoped objective ID, the input snapshot revision and a proposal ID and revision. Keep the goal, status and saved conditions that the proposal used. Treat saved conditions as unverified until explicit evidence resolves them.
- **Evidence and prerequisites.** For each prerequisite, keep the required fact, its source and observation time if known, and an explicit satisfied, unmet or unknown state. Preserve evidence scope and distinguish confirmed, estimated and last-recorded facts. Missing current information stays unknown. Travel, ship readiness, affordability, duration and expected rewards each require evidence appropriate to that claim.
- **Dependencies.** Give each proposed step a local ID and explicit prerequisite and predecessor references. Validate that references resolve, IDs are unique and dependencies are acyclic before offering an ordered proposal. Saved checklist order and commander-maintained flags remain manual inputs.
- **Alternatives.** Keep a bounded set of proposals against the same input revision. Identify the applicable prerequisites, trade-offs and unresolved facts for each. Leave unsupported estimates unset.
- **Revalidation.** Re-read the scope and objective revision before presenting a proposal for acceptance. Recheck relevant evidence even if the revision matches, because journal evidence can change before the stored snapshot does. A scope change, edit, deletion or changed prerequisite can make a proposal stale. Any future acceptance must name the specific proposal revision and require commander confirmation.

CORE-03A returns one suggested action or verification requirement. General dependency execution, alternative scoring, automatic replanning, proposal persistence and outcome tracking are deferred.

## Focused acceptance

1. With a disposable fixture profile and verified journal, view a running manual objective with recorded progress, one marked-done step and one open step. In Objectives, check the commander-reported total, the first open step and the saved conditions. Make it active in the fixture, then ask **What's the next step for my active objective?**. The total, conditions and suggestion should agree. **Usage details** should report zero model requests.
2. Pause or complete the fixture objective. The detail should retain its recorded evidence and show the appropriate status guidance. Ask should report no active objective when there is no other selection.
3. View a running destination objective after a new login without an arrival. Both surfaces should report unavailable arrival evidence until the selected journal records an arrival. A historical destination match must not complete the target.


## Scoped integration and next assignment (2026-12-02)

PR #35 integrated at `0d005b395c180e84af857b9c1fa0e0db7b377fab` following owner approval. Screenshot evidence confirms manual-objective missing-progress and checklist assessment parity, no-active handling and zero model requests. Other criteria were exercised in focused fixtures, not separately accepted live. CORE-03B implements a bounded read-only preview contract with scoped revisioned proposals, evidence-qualified prerequisites, validated acyclic dependencies and revalidation; persistence, execution, broad alternative scoring and automatic replan remain deferred. See BACKLOG.md for exact scope. The focused fixture acceptance examples above are not a requirement to repeat already accepted technical tests.

## CORE-03B plan proposals

The native service takes a validated snapshot for the selected commander and journal source and builds one proposal per requested objective. The proposal ID combines this scope, the current scope binding and the objective ID. Its exact revision carries the snapshot revision, saved goal and checklist, authored status and assessed evidence, including qualification and observation time when available. Freshness compares the exact proposal against a new assessment, including evidence changes between memory revisions. The preview expires on a change and can be requested again. Restarting leaves the preview closed and a new request recomputes it.

A proposal can contain up to five steps and three prerequisite facts. Step and fact references must resolve and the dependency graph must be acyclic. Valid steps are ordered by taking the lowest available ID at each point. Unmet facts block the steps that require them and unknown facts call for verification. **Ready for review** describes the proposal review state. Feasibility, costs, rewards, travel and equipment readiness remain unassessed. The criterion evidence displayed in the assessment keeps its existing scope, including loaded-journal totals, last-recorded values and separate sample estimates. Paused and completed objectives have no proposed steps.

A future acceptance flow must submit the specific proposal ID and exact revision, revalidate both against the current scope and evidence at confirmation, and obtain explicit commander confirmation. CORE-03B only exposes preview and dismissal.

### Focused owner review

1. In a disposable fixture, open a running manual objective with a reported total below target, one marked-done checklist item and a saved condition. Select **Preview plan**. The reported total and checklist markings should match the detail. The saved condition should be **Unknown**, the final review should show **Blocked**, and earlier verification steps should be visible.
2. Hide the preview, reopen it, then record a different total using the existing objective controls. Expect the old preview to expire and a new request to show the updated evidence. A preview for a paused or completed objective should show its status without workflow steps.
3. Open a destination objective in a new journal session before any arrival and preview it. Expect **Needs verification**. After a verified arrival, request a fresh preview. An arrival elsewhere should leave the target **Unmet** and a matching arrival should offer target review.


## CORE-03B scoped integration; CORE-03C comparison (2026-12-02)

PR #36 integrated at `5326598ff520e0d0cbc469415109c1913d9eee61` after owner approval. Populated manual-objective preview screenshot establishes scoped acceptance of ordered steps and unknown prerequisites; other criteria and freshness remain fixture-tested. CORE-03C adds a reusable evidence-based comparison contract, initially exercised against existing single-stop cargo-sale candidates, not a new specialist package. Compare comparable metrics, preserve missing evidence and hard prerequisites, expose conditional Pareto trade-offs rather than inventing scores or time/earnings estimates. Existing PlanProposal preview and revision contract remain intact. See BACKLOG.md for exact assignment. Future objective-specific candidate generators can supply this comparison service; no unverified feasibility or automatic execution is implied.


## Functional review checkpoint (2026-12-02)

The owner has identified a usability and goal-to-plan gap during normal gameplay. See [Objectives functional review](CORE-OBJECTIVES-FUNCTIONAL-REVIEW.md). The current typed assessment/preview contract remains accepted within scope. CORE-UX01A clarifies existing behavior and controls; CORE-UX01B will be scoped separately for actual goal interpretation and plan integration. CORE-03C is held, not deleted. No automatic actions, persistence/schema changes or external-sharing expansion are authorized.


## CORE-UX01A integration and CORE-UX01B scope (2026-12-02)

PR #37 integrated at `18fd2a3144eb6452b58930f9275348f134689a0a` following scoped owner acceptance. CORE-UX01B extends existing typed plan proposals with one bounded goal-purpose adapter using existing exploration/exobiology evidence and a local goal-to-draft review path. Keep prerequisite truth distinct from player conditions, and evidence refresh distinct from gameplay action. Compact presentation only; incremental goals readiness design, no storage change. See BACKLOG.md and the functional review. CORE-03C stays held.
