# CORE-REGRESSION-01 · Objective creation and approval

Phase 06 is provisionally owner-accepted with manual verification deferred. This correction is pending independent review. Earlier holds including Phase 11 composition and Phase 12 detail density remain open.

## Equivalent-profile verification · ready for owner testing

The Windows candidate remains 0.1.0-alpha.16 at `2a3d32f13f4fb703bf6e88a6b3add520e5268155`, SHA-256 `483B2F546495EDD31BA87D8711D6317A48C7648E5B75A3B20D3E94961E7C3369`. Use `D:\PraetoriumTest\CORE-REGRESSION-01\equivalent\Play-Equivalent-Profile.cmd`. Close all other instances first. The launcher checks the binary, profile files and running processes. Keep the protected application closed throughout the session. Normal services can resume under copied permissions, including uploads or paid requests. Test changes stay in the copy and do not sync back.

Both instances were closed before copying. All files including database sidecars matched by SHA-256. The private Windows copy retains sealed credential settings. The corrected executable recognized the existing active objective, completed analysis evidence and configured Responses provider in isolated offline checks using copied objective storage and settings with real journals. Database checks passed and objective storage matched byte for byte after verification. Four existing tests passed for natural-language creation, persistence, recommendations and explicit approval without accepting a real mission. No compilation, external AI request or production migration.

Owner verification remains open for the normal live session, provider connectivity, fresh recommendations and synchronized hull readings. Check history and configuration first, review a draft and cancel before activation unless intentionally proceeding. Preserve all prior holds including Phase 11 composition and Phase 12 density. This supersedes the earlier fresh-profile instructions for this comparison only.

## Live A/B follow-up · profile mismatch confirmed

The corrected executable is from `2a3d32f13f4fb703bf6e88a6b3add520e5268155`. This follow-up changes documentation only. The comparison did not use equivalent profiles. Both candidate launchers explicitly set `PRAETORIUM_HOME=%~dp0profile` in different directories while leaving journal selection at its live default. Startup logs confirmed separate application directories. This is normal live mode with independent storage, distinct from the application's isolated review mode.

- [Profile selection](../../../../crates/nexus-app/src/settings.rs) chooses the explicit directory before the Windows default. [Objective binding](../../../../crates/nexus-app/src/objectives/service.rs) uses verified commander identity and absolute journal source within that profile. Matching journal telemetry cannot recreate saved goals, approvals or evidence. Read-only inspection found the existing production history intact, the earlier manual save in its own profile and an empty objective database in the latest candidate. No evidence of data loss or criterion conversion. The earlier entry fixes cannot restore a different profile's state.
- Provider settings and sealed credentials are profile-specific. Resolution requires a matching destination. Neither candidate had a configured credential. Ask shows Local answers when configuration is unready. No credential decryption or provider request was performed.
- Both revisions read fleet hull measurements. Loadout supplies a reading, qualifying player hull damage updates it and RepairAll resets it. Dashboard Status overlays do not replace hull. A qualifying damage event between launches is consistent with the reported readings. There is no synchronized post-event sample proving or excluding stale display. The loadout-only caption is incomplete.
- The single-instance lock is per profile. Avoid concurrent live instances because external services can process the same journal twice. No production profile was copied, migrated or redirected. Equivalent-profile verification requires a separately authorized plan. Keep all prior review holds.

## Evidence

Both Windows binaries identify as 0.1.0-alpha.16. The protected executable matched its build receipt and the development executable matched the Phase 06 inventory.

| Build | Source | SHA-256 |
|---|---|---|
| Protected | `37477a464160b7b74bb1758fc97905d282a6da59` | `78FEA68788B98510CF9C6709815B5CAFEFEBF1BA0F91238F11BCC687ADF1882F` |
| Reported candidate | `7d2341d630afc0d186caa531195c2cff6f8e3cee` | `029B26BFB6B022B7DA81E28523DAD3DA36C571A96235EA91C03674FA163F9BAC` |

The affected record was already manual at initial save. A manual total correctly gets no automatic balance observation or income mission. The compatibility reader only recovers open-ended income from its reserved legacy representations. No evidence implicated a migration or a lost balance. The record does not capture the entry route.

- At the protected revision, Dashboard submission navigated to Ask, which renders the objective approval controls. `68ad5ab67fd338cdf3c603d85180448697987bf3` kept conversation inline, removing that transition without moving confirmation. A local offer could be created without showing its approval controls.
- `3dbb047a37d7031003432488ef01578abd5f75dd` introduced a direct Dashboard editor entry. The blank editor defaults to manual and hides Describe a goal after typing a title. The protected Dashboard opened the workspace. The manual form itself predates R12.
- The protected and reported versions share the goal interpreter. A maximization request followed by a desired balance selected ongoing income before parsing a balance. Neither version's manual title field invoked this interpreter. The combined target was a pre-existing gap. The exact clicks that produced the affected save cannot be reconstructed from it.

## Correction and scope

[F06-01, F06-02, F06-03, F06-04, F06-06, F06-09 and F06-10](OBJECTIVE.md) cover entry, scoped recommendations, progress, selection and consent. Dashboard local income offers now lead to Ask for review. Create opens the description step with manual entry available. A supported local income request followed by “I want 7 billion” proposes a **total balance** with an explicit local income purpose. Review both before saving. The purpose uses current-location research without inventing a fixed radius. Add supported restrictions as Conditions when needed. Changing the purpose may change research eligibility.

The reviewed balance uses journal tracking and the existing income research, restrictions, comparison and approval machinery. No existing title is reparsed. No record is converted, no provider is added and mission approval stays separate. A verified target already reached suppresses further research. The launcher uses a separate fresh profile, so provider configuration and consent may differ from the protected installation.

## Verification

Eight focused tests passed. The conversation regression submits natural language through AssistantService, reviews the local offer, exercises CreateActive and SQLite reopen, and checks journal progress, income scope, ranked opportunities and unaccepted mission choices using a synthetic mapping journal. A separate UI test exercises Dashboard Create and Review draft. The prior explicit activation, editor cache, income research sequencing and three goal parser tests passed.

```powershell
cargo +1.100.0 test --locked -p nexus-app -j 4 --bin Praetorium -- core_regression_01 objective_goal_text objective_text_entry_requires_explicit_review_and_activation fixed_dashboard_editor_and_recommendation income_recommendation_waits_for_research_and_ranks_once
cargo +1.100.0 build --locked -p nexus-app -j 4
```

One incremental locked Windows build passed. The separate live alpha.16 executable matches the build output, SHA-256 `483B2F546495EDD31BA87D8711D6317A48C7648E5B75A3B20D3E94961E7C3369`. Its source is 2a3d32f13f4fb703bf6e88a6b3add520e5268155.

For owner verification, use Dashboard Create or general Ask with “Make as much money as possible in this area. I want 7 billion”. Verify the balance criterion and research scope, then explicitly activate if correct. Compare available candidates and review the mission before any approval. Availability depends on current journal evidence, permissions, equipment and supported opportunities. No live provider, actual mission acceptance or owner gameplay verification is claimed.
