# Working on Praetorium

Praetorium is an independent Rust/egui command platform based on Elite Nexus by CMDR Alka Uruskan and contributors. These are the authoritative development rules. Consult [development reference](docs/DEVELOPMENT_REFERENCE.md) only for details relevant to the current task.

## Work in small, bounded assignments

- One objective per fresh AI session; one active implementation branch from the integrated `main` and one PR. No stacked milestones. Keep unfinished work in a draft; mark ready once the focused work is ready for review. Owner approval controls integration, branch retirement and releases. Do not rewrite history.
- The owner rejected the previous visual concepts. The single `experiment/praetorium-command-environment` branch remains dormant until all 181 requirements and all-package functional integration are accepted. Functional assignments proceed from integrated `main` and leave the experiment outside their checkouts, merges, modifications and builds.
- Read the relevant files, not the whole repository. No repeat foundation audits, broad context dumps, or rereading every design document. Use concise diffs, targeted searches and short handoffs. Do not recursively load the improvement register or historical research.
- No subagents, parallel AI reviews, reasoning/model escalation, unrelated refactoring or new assignments without approval. Keep the task to its authorized scope. If a task grows, stop at a safe checkpoint with the remaining issue identified.
- Do not spend AI turns polling builds, tests, CI, sleeps or background commands. Use normal shell commands or GitHub Actions; record the command, log or run URL and stop if pending. Read completed results once on request. No repeated runs on unchanged code. For a failed check, diagnose the specific failure and rerun only that check after a relevant fix; if still blocked, report it instead of looping.
- Reuse a persistent local Cargo target directory for the active worktree. Do not clean caches or create a new target per milestone. Keep separate targets only for simultaneous builds, incompatible environments or deliberate isolation. Preserve the known-good executable/profile for rollback.
- **Storage management.** Use one persistent active target (`C:\PraetoriumBuild` on Windows) and one ordinary playable executable plus necessary verified rollback binaries/data. Check C: and target-volume free space before substantial builds; warn below 50 GB (decimal), prefer at least 100 GB on C:, and stop if estimated peak demand makes the build unsafe. Separate experimental outputs on D: only with owner authorization. Retire obsolete verification artifacts only after integration/acceptance, dependency and evidence checks, and explicit owner deletion approval. Never automatically delete caches, profiles, evidence or toolchains; no routine `cargo clean`. Record space and any blockers; avoid duplicating targets.
- At the end, report commit, changed behavior, exact checks actually run, any failure or skipped acceptance and the next action. Do not call a pending or cancelled check passed. Do not wait for a manual full matrix merely to finish a development task.

- Use the project-local `.codex/config.toml` in new trusted sessions. The [resource budget](docs/DEVELOPMENT_BUDGET.md) defines initial quota targets and the concise assignment format. Stop at the budget checkpoint; no automated goal continuation. Use [BACKLOG.md](BACKLOG.md) for the next authorized item and [ROADMAP.md](ROADMAP.md) for direction. Do not load historical research by default.

## Testing and build policy

Development toolchain: exact Rust **1.100.0**. Retained compatibility target: **1.95.0**. Record the actual toolchain and revision; use the checked-in lockfile.

| Change | Default verification |
| --- | --- |
| Non-executable documentation or metadata | Inspect the diff; no Cargo invocation. |
| Small bug fix | One relevant regression test or module filter in the affected crate. |
| Feature or interface change | Affected tests; use `cargo check --locked -p nexus-app` if application integration needs checking. |
| Security, data integrity, migration, protected writes or cross-crate contract | Relevant boundary and failure-path regressions; expand scope when justified by risk. |
| Local gameplay acceptance | Use the current verified Release checkpoint; test only changed behavior and directly affected workflows. Use disposable isolated profiles for fixtures and protected-operation tests; ordinary gameplay for authorized live behavior. |
| Broader milestone / release candidate | Owner-authorized manual verification workflow at the appropriate scope. |

Use `tools/dev/Dev.ps1` for ordinary local Check, Test, Build, Run or Usage operations; see the resource budget for examples. Run only the relevant command. Direct Cargo examples (select one):

```powershell
cargo +1.100.0 test --locked -p nexus-update --lib notes::tests::the_real_changelog_reads
cargo +1.100.0 test --locked -p nexus-model --lib <filter>
cargo +1.100.0 test --locked -p nexus-app --bin Praetorium <filter>
cargo +1.100.0 check --locked -p nexus-app
cargo +1.100.0 build --locked -p nexus-app
```

Do not add tests to hit a quota or remove existing coverage to lower a count. Add meaningful regressions for changed behavior; retain safety tests. Do not automatically run workspace-wide tests, Clippy, a release build, or multiple toolchains after every change. Use focused linting when relevant. Do not treat a compile check as runtime acceptance.

Hosted routine CI is one Windows compile-only job on a ready code PR, with superseded runs cancelled. Draft PRs do not start the build job; pushes to `main` do not trigger Rust CI. Website checks are separate. Use the manual verification workflow only with owner authorization: one Windows workspace job, three-platform pinned-toolchain verification, or the full nine-job compatibility matrix. No automatic live-service tests, publishing or signing.

## Playable local Release checkpoints

- Keep the owner supplied with a usable Windows Release executable between coding sessions. A local Release-profile build is not a public release, version bump, tag, signing or publishing approval.
- Build once at the end of each coherent user-facing implementation assignment that requires local acceptance, when executable changes are stable and focused checks pass. Batch small internal corrections into a checkpoint after two or three completed slices, or at the end of a coding session with stable executable changes, whichever comes first. Also build when the owner explicitly requests a playable checkpoint. Do not rebuild identical code, build after documentation-only work, or replace the playable executable with known-broken or unfinished code.
- On the owner's Windows machine, use Rust 1.100.0, locked dependencies and the existing `C:\PraetoriumBuild` Cargo target. Prefer `tools/dev/Dev.ps1 Build -Release` with `CARGO_TARGET_DIR` set to that target. Preserve the last known-good executable before replacement; if the game companion is running, do not terminate it or overwrite a locked executable. Report a blocked or failed build and retain the playable fallback. Never claim a new build is ready until Cargo succeeds and the executable identity is verified.
- The normal playable artifact is `C:\PraetoriumBuild\release\Praetorium.exe`. Preserve `%LOCALAPPDATA%\Praetorium`, existing credentials and service consent; do not migrate, reset or copy real profiles as part of routine builds. Ordinary gameplay launches must not use isolation flags or unintended profile overrides. Keep automated tests isolated. If the session cannot build on the owner's Windows machine, provide the exact local command and report that the checkpoint is not yet built.
- Handoff: record exact source commit, executable path, version, build result and a simple ordinary launch command. Identify whether it is an integrated build or an unmerged acceptance candidate; distinguish unverified workflows from known failures. Do not use the AI to poll a build.

## Focused owner acceptance

- For ordinary assignments, give exact steps, expected results and failure criteria for only the changed or newly added behavior and its directly affected workflows. Aim for 5–15 minutes of manual testing; gameplay-dependent checks may span sessions. Reuse previously accepted evidence unless affected by the change. Automated checks are preferred where meaningful.
- Keep broader REC-01 and 01D-W verification visible in the backlog, scheduling it with relevant future work or a separately approved milestone/release candidate. Do not require the entire application regression checklist after each build or as a blanket prerequisite for all development. Critical data integrity, security or blocking gameplay failures must still be addressed before relying on affected behavior.
- Do not interpret an integrated build or a successful compile as full runtime acceptance. Public release acceptance is a separate owner-approved milestone; incomplete optional features must be disclosed, disabled where necessary, and not represented as accepted.

- **User-facing acceptance.** Ordinary players should be able to understand changed workflows without developer assistance. Provide clear persistent labels and units, plain language, meaningful empty/unknown/error states, evidence and local timestamps (original available for inspection), concise contextual guidance and sensible defaults. Use progressive disclosure, accessible keyboard/focus behavior and readable existing components; separate destructive actions and explain consequences. Show useful answers rather than raw internal fields unless requested. Verify representative changed screens with the owner and record uninspected variants. This is incremental usability, not authorization to redesign the application.
- **Existing design is mandatory.** For every changed user-facing screen or control, follow [docs/DESIGN.md](docs/DESIGN.md) and the existing shared widgets, theme, typography, spacing and responsive layout. Review a representative changed state against the surrounding application before declaring UI work ready. Do not add developer-only owner-acceptance badges, notices or release-gate status to ordinary gameplay; keep those in PRs and project records. Retain actionable permission, error, data-quality and safety warnings. Record any design deviation with its rationale for owner review. The full redesign remains dormant.
- Before each specialist package, establish a per-ID matrix, baseline and measurable full-loop objectives. Verify each applicable ID using actual gameplay or actual-gameplay-driven evidence, with automated/fixture tests as supplements. Test native functionality with AI disabled/no key; compare against equivalent baseline conditions and actual outcomes, then validate authorized AI explanations and planning against those same services. Include preparation, execution, recovery and reconciled rewards/costs; retain uncertainty and confounders. Technical-only/unavailable conditional cases require explicit owner final disposition; unverified is not passed. Obtain owner signoff before the next package. After all 181 IDs and integrated functional acceptance, revisit the dormant redesign, then resolve release gates before separately authorized distribution.

## Versioning and the 1.0 completion gate

Public executable distribution is held until all 181 research requirements and all-package functional integration are accepted, the subsequent full redesign is accepted, and all differentiation gates DIFF-01–07 and existing release gates are resolved. Phase 03 and G2-013/DIFF-02 are integrated within recorded scope. Shared intelligence measurement (PR #28), bounded native credit/system dispatch (PR #29), and native fleet/ordinal/active-objective dispatch plus selective cargo tools (PR #30) are integrated within scoped acceptance; remaining follow-through is in BACKLOG.md. Local memory and objectives are foundational, not Ask switches; external sharing permissions remain separate and scoped. PR #31 contextual selection and compact evidence are integrated within scoped owner acceptance, with remaining cargo refresh and contextual correctness limitations recorded in BACKLOG.md. PR #32 relational memory, explicit migration and recovery/rollback are integrated within scoped owner-reported acceptance. PR #33 bounded deterministic retrieval is integrated within scoped synthetic and Release acceptance. PR #34 native contextual retrieval is integrated with scoped owner-reported zero-request gameplay acceptance. Next is CORE-03A evidence-grounded objective assessment and next-step contract over current scoped objective and journal evidence; subsequent planning alternatives/event/outcome slices before P01. No inferred feasibility, unapproved actions or schema changes. Preserve private local memory and external authorization separation; no automatic context forwarding. Preserve explicit migration authorization, existing storage limits and recovery artifacts. No research or proposed target is implementation authorization. Subsequent work requires its own scoped assignment.

Praetorium remains in the 0.x development series until the owner accepts the complete scope of all 181 distinct research requirements across the twelve specialist packages, as well as the applicable foundation, integration, safety, and release acceptance requirements. Every research ID must have a traceable verified implementation or an explicit owner-approved final disposition where evidence makes a conditional proposal inapplicable or unsuitable. Deferred, unreviewed, incomplete or unverified items do not count as addressed; shared implementation does not remove individual acceptance obligations. A decision to omit or change scope requires owner approval. Do not infer completion from a phase number, a version number, a successful build, or public alpha/beta availability.

Use independent SemVer. Within a 0.x milestone, advance the numbered alpha suffix for an owner-approved distinct playable development checkpoint; use minor increments for substantial accepted capability milestones and patch increments for corrective releases where appropriate. Public alpha and beta distribution may occur during 0.x only after the complete functional, redesign and release gates above and explicit owner publication authorization, with accurate release notes and known limitations. Keep the workspace manifest, all twelve internal lock entries, versioned changelog, current-version references and generated package metadata aligned. Do not bump for unchanged rebuilds or documentation-only changes. Never publish, tag or promote to 1.0 without separate owner approval. Historical versions and upstream attribution remain intact.

## Non-negotiable safety and quality

- External services require project authorization and user opt-in; production uploads, updates and hosted AI remain gated. Inara profile snapshots require separate current-session consent.
- Protect game files, credentials, profiles and player data. Use synthetic fixtures, explicit sources and disposable profiles for tests. Isolated mode blocks discovery and protected writes. Do not commit logs, databases, keys, application profiles or Frontier shader exports. Never use real credentials in test fixtures.
- No panics on external input; use fallible I/O and appropriate serde defaults. Preserve source/commander/session ownership across async work, and truthful UI states. Explain data provenance and real limits.
- Respect the GPL, third-party terms and original attribution. Review applicable integration specs before changing services; do not blindly sync upstream or copy release keys or branding. Keep original installations and trust roots separate.
- Preserve the native app's performance: no blocking work on the UI thread. Follow existing formatting, widgets and theme conventions; no workspace-wide reformat.
- `Cargo.toml` defines independent SemVer; synchronize internal lock entries and relevant version metadata, preserve historical upstream release notes separately, and do not churn dependencies for a version bump.
- Keep [user guide](docs/USER_GUIDE.md), [changelog](CHANGELOG.md) and [improvement register](docs/GEN2_IMPROVEMENTS.md) accurate for changed behavior. Record actual verification, risks and upstream applicability. Group related mechanical changes; do not produce redundant reports. Documentation alone is not acceptance.
- No release, tag, production signing, production update or external service activation without separate owner approval.

## Read only what the task needs

- [Development reference](docs/DEVELOPMENT_REFERENCE.md): platform specifics, UI checks, local tools and technical conventions.
- [Architecture](docs/ARCHITECTURE.md) / [design](docs/DESIGN.md): affected subsystem or UI only.
- [Contributor guide](CONTRIBUTING.md): local workflow and commands.
- `docs/research/`: relevant public-safe service spec only. Original research and supporting evidence belong in the separate private research repository; do not copy that corpus or private user material into public commits. Use only owner-authorized task excerpts.
