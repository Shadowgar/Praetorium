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
