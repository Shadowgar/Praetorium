# CORE-REGRESSION-03 · Owner gameplay acceptance pending

Implementation `9497aceac3d3dd50bc3c76fddcc22feff0d42060` on the PR #69 branch. Windows alpha.16, locked development build. [Permanent behavior](OBJECTIVE.md#permanent-behavioral-requirement--core-regression-03) applies to future Dashboard changes. [Guided creation and approval](CORE-REGRESSION-01.md) remain in force. All prior approvals and outstanding holds stand. No merge, release, profile migration or next phase.

## Windows handoff

Close all Praetorium windows and use `D:\PraetoriumTest\CORE-REGRESSION-03\equivalent\Play-Equivalent-Profile.cmd`. It checks for another instance, the settings and objective files and the SHA-256 of the adjacent `Praetorium.exe`.

`BC8EEDB2554020B2624189221A54729905B7CC7647DA7E5FEE98519CB21E360B`

The launcher sets PRAETORIUM_HOME to its own profile and uses normal live journal discovery. Keep the protected application closed. All 17 profile files matched the previous private equivalent copy by SHA-256 before play. Its objective database matches the protected one. The copied settings differ from production only in the Dashboard preference. The profile retains sealed credentials and permissions. Normal play may resume uploads or paid services. Local changes stay in the copy.

## Focused evidence · 16 December 2026

The following locked commands used Rust 1.100.0 and the existing Windows Cargo target. Eleven tests passed with zero failures. One candidate build passed with existing manifest warnings.

```powershell
cargo +1.100.0 test --locked -p nexus-app -j 4 --bin Praetorium -- core03d_matching_evidence_survives_writes_pause_resume_and_restart dashboard::records::objective::tests fixed_dashboard_decision_sources core_regression_01 objective_text_entry_requires_explicit_review_and_activation fixed_dashboard_editor_and_recommendation income_recommendation_waits_for_research_and_ranks_once
cargo +1.100.0 build --locked -p nexus-app -j 4
```

The mission fixture verifies mapping and landing with an outstanding sampling step, partial samples, rejection of a mismatched chain, valid final analysis, database reopen, retained history and independent mapping-only completion. Dashboard fixtures cover active income with a historical plan, accepted destinations separate from local activity, blocked and suspended states, proposal review, selection and ledger. The entry tests retain guided creation, research and explicit approval.

### Matched offline replay

Private evidence is local under `D:\PraetoriumTest\CORE-REGRESSION-03`. See `before.png`, `after.png`, `receipt.json`, `tests.out` and `build.err`. No owner screenshots, profile or journals are committed.

Both 1800 × 1080 captures used isolated, muted Dashboard replay with matching settings and objective files copied into separate scratch directories. No synthetic objective override. The journal commander matched the database scope. The same journal recorded mapping and touchdown on body 27 with no organic scans. Both databases passed integrity and foreign-key checks, retained two completed missions and matched all 33 evidence digests. The latest completed plan targeted a different system. The database hash remained unchanged.

| Executable | Active objective | Activity and history |
|---|---|---|
| Previous `2a3d32f` | Mission complete | Previous destination shown below the badge |
| Candidate `9497ace` | Active | Recorded activity · No accepted Praetorium mission. The card directs the owner to history in details when the full destination does not fit. |

The card provides the full historical context through its accessible name and hover text. The plan inspector wraps the destination and evidence. Current instruments exclude terminal plans. No mission engine or persistence code changed.

### Owner check

During ordinary gameplay, check the running objective and the actual activity before accepting another mission. Inspect the previous destination and evidence in Objective details. If accepting a sampling mission, verify that travel preserves the target, mapping and landing leave sampling pending, and completion follows the required analyses. No live acceptance, real provider request, screen reader validation or display matrix is claimed. Stop at this gate.
