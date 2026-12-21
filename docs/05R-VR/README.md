# PROD-RECOVERY-05R-VR | Windows reporting explanations

21 December 2026 | Both presentation checks passed. Recommend final 05R-V acceptance after independent review. Production reporting remains disabled.

[Source correction](https://github.com/Shadowgar/Praetorium/commit/224b7fd52ac05879aa6a1e213a1dbde378c705cb) on baseline `0a9fe290b81761e2489afa2bc9cb5f2c54f2c81c`. The [original Windows report and captures](../05R-V/README.md) remain intact. This follow-up covers only the two open explanations.

## Native checks

One Windows development build, 0.1.0-alpha.16, 71,713,792 bytes, SHA-256 `23CCC6AAEEF8B9721CBC7B7B09E7ECA687546AFCAEA290C2D7701D097A6CAC31`. Launched with `--isolated --mute` and a fresh PRAETORIUM_HOME. Inspected the panels before loading a commander to expose missing account setup. Ask used a newly generated local fixture identity. The application was closed after capture.

| Check | Observed result |
|---|---|
| [EDDN and EDSM](eddn-edsm.jpg) | Pass. Both identify isolation, missing production qualification, disabled sharing and missing session consent. EDSM also identifies missing account name and API key. |
| [EDAstro and Inara](edastro-inara.jpg) | Pass. EDAstro identifies the build hold. Inara names the separate provider approval and missing key. Both show isolation, sharing off and no session consent. |
| [Is EDDN uploading my discoveries?](discoveries.jpg) | Pass. Local Ask explicitly reports blocked uploads, separates reception from uploads, explains preference limits and treats absent receipts as proof of neither delivery nor historical failure. |
| Outbound reporting | Pass. All four panels showed blocked, no consent, zero queued and zero failed. No credentials, qualification flags, external submissions or historical replay. |

## Focused tests

Four passed, zero failed. The three `sync::tests::reporting_explanation_` tests cover simultaneous restrictions, a saved preference without authorization, and simulated eligible, beta/test-only, suspended and disabled transport states. The existing `sync::tests::effective_status_requires_runtime_evidence` test also passed. Eligible behavior was exercised with local test inputs only.

Accounts & Sync and Ask use the same reporting summary from the existing policy, account, journal and transport state. Only the presentation changed. No upload authorization, provider activation or production delivery is implied. Keep PR #69 draft and unmerged pending review. Stop before qualification and 05B.
