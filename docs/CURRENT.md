# Current development checkpoint · DESIGN-02B-04 · 12 December 2026

- DESIGN-02B-01 provisionally accepted for internal development and integrated by [PR #61](https://github.com/Shadowgar/Praetorium/pull/61), merge `44e16633911efbe41838a6bfb891b8d58b4e0851`, reviewed head `59d2f874eea352c9a1020525ebc59ce005ddef58`. Integrated files identical to reviewed head; [final Windows compile](https://github.com/Shadowgar/Praetorium/actions/runs/49002949630) passed, [exact-head Codex review](https://github.com/Shadowgar/Praetorium/pull/61#issuecomment-7655941808) zero findings, zero review threads. [Independent closure](https://github.com/Shadowgar/Praetorium/pull/61#issuecomment-7656596872) and [owner acceptance / next-package authorization](https://github.com/Shadowgar/Praetorium/pull/61#issuecomment-7656646833).
- DESIGN-02B-02 provisionally accepted for internal development and integrated by [PR #62](https://github.com/Shadowgar/Praetorium/pull/62), merge `097f6cc2e4f58ae15068f63504d9f5c76cc3165d`, exact reviewed head `79cca76169dd7c1a03300f4ac4e98361ddcafa89`. Integrated files identical to reviewed head; [final Windows compile](https://github.com/Shadowgar/Praetorium/actions/runs/49014283677) passed, zero review threads. [Independent closure](https://github.com/Shadowgar/Praetorium/pull/62#issuecomment-7658091539) and [owner acceptance / one-time exception / next package](https://github.com/Shadowgar/Praetorium/pull/62#issuecomment-7658112136). Automated review unavailable due to usage limit, not passed; independent technical review substituted only for PR #62 by explicit owner authority. No general waiver. CodeRabbit skipped, no separate security review.
- DESIGN-02B-03 provisionally accepted for internal development and integrated by [PR #63](https://github.com/Shadowgar/Praetorium/pull/63), merge `185239e0c1044c8ec686cd1f2f9134b1eac71494`, reviewed head `745b15da7ecaababd738b6c3c39f613d46213efb`. Integrated files identical to reviewed head; [final Windows compile](https://github.com/Shadowgar/Praetorium/actions/runs/49019524229) passed, [exact-head Codex review](https://github.com/Shadowgar/Praetorium/pull/63#issuecomment-7658487030) completed zero findings, P1 resolved, zero unresolved threads. [Independent closure](https://github.com/Shadowgar/Praetorium/pull/63#issuecomment-7658857179), [owner conditional authorization](https://github.com/Shadowgar/Praetorium/pull/63#issuecomment-7658871505) and [gate satisfaction](https://github.com/Shadowgar/Praetorium/pull/63#issuecomment-7658876221). No automated review exception used. CodeRabbit skipped; separate security review not performed.
- DESIGN-02B-04 at independent technical oversight on `feature/design-02b-04`, base `f837cf2e128c02bdb1f2550eb1a4cd2b4339139e`. [Consolidated report, native captures and parity delta](design/unified-command-workspace/design-02b-04/README.md). Missions, Combat and BGS & Powerplay only. Locked local Debug and 14 distinct focused checks passed across targeted runs. Bounded egui final-row and return checks, representative native Windows 125% at app 100%. Native 100/150%, conditional C01/C02/G1, live commander and gameplay checks remain open. Exact-head hosted Windows compile, automated review and independent oversight required. No acceptance, merge, Release, version change or 02B-05.
- Authorization for this package: one cohesive DESIGN-02B-04 Missions, Combat and BGS & Powerplay package, branch `feature/design-02b-04`, one draft PR from current integrated main. Preserve existing native intelligence and calculations, all original same-page fields, actions, states, evidence, permission boundaries and permanent design system. Apply C01/C02/G1, S08/S10/S11/S12/S20/S21. Preserve mission attribution and commander-scoped history visibility; distinguish offered rewards from verified payment, conflict source/score limitations and local journal versus remote reports, BGS attribution and period/tick bounds, Powerplay award location caveat. Reuse shared measured layouts and test-only `interaction.rs`; check actual bounded scrolling whenever replacing a table or scroll container, changed interactions and conditional states within original assignment. Do not repeat proofs of unchanged behavior. No new specialist intelligence, provider expansion, production storage changes, Release build, version increment, merge of new PR, 02B-05 or publication without applicable authority. Stop at independent oversight.

## Integrated DESIGN-02B-03 evidence

[Package report and native evidence](design/unified-command-workspace/design-02b-03/README.md) · implementation `02feba8a8a9f46fa4724c2ae3b08dbb20fbe223a`, Fleet P1 correction `6d29040520312f1a832ccac7b2b810209beb15b7`, final head above. Initial 18 targeted checks and one additional bounded Fleet test reported passed, locked Debug reported passed; not independently rerun. Independently reviewed nine Rust diffs, representative native captures, correction and test assertions. Narrow Ships shares roster/detail scroll; wide preserves independent scroll; Plan/Buy unchanged. Dense 26-ship/24-module fixture at 490x310 and 1350x555 points asserts last module, return to copy, selection and wide roster. Native 125%/app100% scripted bottom capture shows slots 22–24; wide and return harness only. Existing verified media catalogue reused, no new artwork; release distribution rights remain open. Carry C01/C02/G1/S21, native 100/150 DPI, OS clipboard, manual tooltip/native keyboard, alternate accent/zoom, conditional workflows, live services and real commander/gameplay, known baseline absence of separate carrier upkeep and direct supplier route action. Preserve all prior 02A/02B obligations. No full requirement acceptance, no Release; alpha.15 unchanged.

## Integrated DESIGN-02B-02 evidence

[Package report and native captures](design/unified-command-workspace/design-02b-02/README.md) · initial implementation `a9a019a1fd524be531a9f3ae5539c0a132ba2894`, closure at reviewed head above. Initial 46 focused checks and 13 closure checks reported passed across targeted runs, locked Debug reported passed; not independently rerun. Source and asserted effects independently reviewed; mixed-freshness Gold regression preserves native planner, 36-row commodity viewport and inspector, selected sort/menu/copy/route actions, populated injected mining results, radar notes and disposable import/error/cancel. Native 125% wheel captures show complete demand units; native click replay did not capture open menu. Carry C01/C02/G1, native 100/150% DPI, native keyboard/menu and OS clipboard, real commander/live services/gameplay, remaining conditional parity and unresolved station text vs adjacent row selection baseline. No full requirement acceptance. Preserve S08/P02 and prior package obligations. No local Release; alpha.15 unchanged.

## Integrated DESIGN-02B-01 evidence

[DESIGN-02B-01 package and native evidence](design/unified-command-workspace/design-02b-01/README.md) · branch `feature/design-02b-01` from `2168c31068d022f5c61df13a4007e878ae8ea34a` after [PR #60 and owner authorization](https://github.com/Shadowgar/Praetorium/pull/60#issuecomment-7655331999). [PR #61](https://github.com/Shadowgar/Praetorium/pull/61) technical closure at code revision `fc5976c8a113e92bc1a97a0129eb2c09e5e5807c` supersedes the original report for the following checks.

- Integrated baseline reproduced both stale Progress assertions (7/9). Only test expectations changed to Objective details. Final focused checks passed 9/9 Objectives and 16/16 Exploration, shared rows and Exobiology. Locked Windows Debug succeeded. [Hosted Windows](https://github.com/Shadowgar/Praetorium/actions/runs/49002629887) passed and Codex reported zero findings on the code revision. CodeRabbit skipped.
- Windows 125%, app 100%, 720 × 600 points. History last visit sat at the edge on [integrated main](design/unified-command-workspace/design-02b-01/history-integrated.png), lost minutes on the [reviewed head](design/unified-command-workspace/design-02b-01/survey-Exploration--720x600-history.png) and fits without horizontal scrolling in [responsive rows](design/unified-command-workspace/design-02b-01/history-fixed.png). Same five fields and row selection.
- [Localized journal replay](design/unified-command-workspace/design-02b-01/species-localized.png) shows Stratum Tectonicas in sampler, holdings and queue, with a completed analysis and separate 2/3 samples. [Untranslated replay](design/unified-command-workspace/design-02b-01/species-fallback.png) retains literal queue identifiers and inherited short sampler/ledger codes. Those codes do not establish identity. No species or valuation changes.
- Bounded closure accepted; owner provisional internal acceptance only. Conditional C01/G1, native Windows 100% and 150%, dense/real commander visual and interaction checks and ordinary gameplay remain open for integrated interface acceptance or earlier when changed behavior implicates them. Inherited untranslated short codes remain S08/P02 readability work; do not infer identity. Broader 116/118 suite not rerun in full; local focused passes reported, not independently executed. CodeRabbit skipped, no separate security review. No waiver or full requirement acceptance.

Retain playable 0.1.0-alpha.15 from `52201a4dc0a87335db7d160c43204fb742616cea` at `C:/PraetoriumBuild/release/Praetorium.exe`, SHA-256 `98b1edd5d2ec783d810f02d5b57787eb29fa43052f32e4d89f75ca9bc1a096ec`, existing receipt and both rollbacks. DESIGN-02A/R6 remains provisionally accepted for internal use. Keep the [alpha.14 inventory](design/unified-command-workspace/UI_PARITY_REGISTER.md), [alpha.15 deltas](design/unified-command-workspace/DESIGN-02A_PARITY.md), Core corrections, 181 IDs, P01–P12 order, per-ID and full-loop gates, STR-14 and DIFF-01–07.

## Approved placements · 30 findings

Placement is planning authority only. Keep shared decisions, native planners and mission persistence.

| ID | Obligation | Placement |
|---|---|---|
| C01 | Same-page item evidence | R6 and each 02B entry/exit |
| C02 | Responsive foundation | R6 provisionally integrated; G1 verification remains open; mandatory for new work |
| S01 | Analytical intent | Targeted Core repair |
| S02 | Current guidance after settlement | Core with S01 |
| S03 | Feasibility and income comparison | Core, P01–05, DIFF-06 |
| S04 | Typed limits and feasibility freshness | Core routing and P01–04 |
| S05 | Replay convergence | Recovery before P01/02 cache acceptance |
| S06 | Journal quality | Core recovery and P01 |
| S07 | Separate scheduling and snapshot ownership | Design boundaries then Core/P01 |
| S08 | Literal and fallback fidelity | 02B shared components and 07 |
| S09 | Validated projection updates | Define in DESIGN-02, implement under Core/device authority |
| S10 | Shared mission and financial attribution | P01 onward, P04 ledger, DIFF-06 |
| S11 | Load control | 02B baseline, packages and integration |
| S12 | Accessible focus and evidence | 02B-01 through 07 |
| S13 | Directional consent | Before expansion or activation, Core and DIFF-07 |
| S14 | Platform secret protection | Before affected release, DIFF-07 |
| S15 | Authentic media rights and coverage | 02B-01/03 before assets and distribution |
| S16 | Package integrity and restoration | DIFF-07 and release |
| S17 | Single checkpoint and delta review | Here and each meaningful checkpoint |
| S18 | Shell capacity | R6 and 02B-07 |
| S19 | Complete metrics and media | R6 before reuse |
| S20 | Structured mission evidence | R6 and 02B-04 |
| S21 | Native verification | R6 and every migration |
| E01 | Forecast calibration | P01–05 and integration |
| E02 | Decision-specific visualizations | Applicable 02B patterns and specialists |
| E03 | Companion projections | Future separately authorized device work |
| V01 | Preserve native platform and design | DESIGN-02 onward |
| V02 | Preserve scoped replay and recovery | Core and all packages |
| V03 | Preserve consent and budget | Every change |
| V04 | Preserve shared representation | 02B and subsequent Core |

After authorized design work, retain targeted Core repair and remaining Core acceptance, ordered specialists, integrated acceptance, release qualification and separately approved distribution.
