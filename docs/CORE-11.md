# CORE-11 hybrid executive handoff

## Follow-up decision — 2026-12-05

CORE-11 technical integration is preserved, but its executive uses precomputed choices (one model request, zero tools). Frontier foundation is accepted in scope and integrated through PR #48. The next authorized five-package correction reuses the existing Ask agent loop and validated read-only tools, including relevant normalized Frontier ship/station evidence, broad intent and adaptive search geography, persistent mission/follow-on behavior, observable research and existing consent/budgets. Final acceptance includes broad cross-domain income research, not merely mixed survey/redemption fixtures. See [ROADMAP](../ROADMAP.md), [BACKLOG](../BACKLOG.md) and [Frontier audit](FRONTIER.md#authenticated-capability-audit). No Core implementation or integrated gameplay acceptance is implied.

[PR #46](https://github.com/Shadowgar/Praetorium/pull/46) carries the implementation on `feat/core-11-hybrid-executive`, based on `bac0ea1f2ab64b46da88b833e6c12c4115f0e41c`.

## Implemented behavior

| Stage | Result |
| --- | --- |
| A · Shared opportunities | The old PIP read every body while the objective adapter shortlisted by journal ID, treated biological preference as a mapping veto and required docking for redemption advice. Shared planning now ranks candidates across the recorded system, considers biology before sampling, and carries verified unsold inventory across sessions. A bounded station lookup compares known local and nearby outlets for access, services, distance, proceeds, fees and conditional bonuses. Destination and ship-service advice uses available evidence. |
| B · Executive reasoning | The configured model can select a strategy from evidence-backed candidates using scoped intent, mission, ship, preferences, outcomes and destination context. The local validator resolves actions and evidence references and rejects unsupported proposals. Existing mission confirmation and journal-based progression remain authoritative. |
| C · Proactive reasoning | Explicit commander-, source- and model-scoped opt-in defaults off. Material changes can schedule a coalesced request under the existing CORE-08 budgets. One worker, cooldown, deduplication and stale-result checks bound dispatch. Local guidance remains available during provider or validation failures. |
| D · Commander experience | Objectives, native Ask and PIP share the recommendation and its origin. The desktop plan preserves its scroll state. The expedition loop identifies eligible outlets before docking, recognizes docking, reconciles itemized sales and reassesses the next expedition from available evidence. |
| E · Focused verification | Local tests exercised synthetic journals, an isolated station catalog, mocked responses and headless presentation. Hosted Windows compilation, automated review and owner gameplay are tracked separately on the PR. |

## Verification record

With Rust 1.100.0 and the existing `C:\PraetoriumBuild` target, 55 distinct focused tests passed across two invocations. The combined run passed 54 of 55. After correcting the survey fixture to record a classified star through a journal Scan, its individual rerun passed (1/1). The 54 successful cases were retained. The filter groups were `core11`, `objective_mission`, `objectives::mission::`, `core03d_objective_scroll`, `core0307_`, `core08_`, `overlay::tests::` and `objective_plan_`.

The seven CORE-11 tests cover mixed mapping and biology, cross-session inventory and the next expedition after a sale, pre-dock outlet selection and ship services, shared presentation, provider validation and budget fallback, event coalescing and stale results, and scoped opt-in. Regression coverage includes verified mission progress, historical earnings, recovery, provider budgets, overlay behavior and objective scroll. Three stale regression fixtures or expectations also failed against the unchanged alpha.9 source before correction. Local logs are `core11-final-scenarios.log`, `core11-survey-fixture.log` and `core11-baseline-regressions.log` in the persistent target.

## Remaining acceptance

Use the exact-head Windows compile and automated review on PR #46 for technical integration. Owner gameplay still needs to exercise a mixed survey system and the pre-dock Colonia redemption loop, including the recommendation after sale. Outlet selection depends on recorded service and accessibility evidence and a bounded nearby search. Guidance can propose preparation when there is no verified next destination.

The playable alpha.9 and its production profile were preserved. Development used no paid model calls and made no storage-format or version changes. Cognitive Core acceptance and all 181 requirements retain their existing gates. The owner subsequently authorized `0.1.0-alpha.10` as a distinct local playable checkpoint.
