# PROD-RECOVERY-05R | Community reporting recovery

P0 | 21 December 2026 | 05R-V and 05R-VR technically accepted | [05R-L checkpoint](PROD-RECOVERY-05R-L.md) pending fresh session consent | Production unverified

[Outbound event inventory](05R-EVENTS.md) | [Permanent AI requirements](AI-INTEGRATION.md) | [Recovery register](design/unified-command-workspace/dashboard-r12/RECOVERY.md)

## What blocked reporting

The application kept every service on hold before opening an uplink. Incoming EDDN traffic could still be visible. Even with that gate open, the library selected test schemas for every semantic prerelease. In the standard build those are sequential blockers. The second condition alone cannot establish that any specific event reached a test gateway. No historical event-level acceptance or rejection can be inferred from a missing map entry.

## Authorization and wire behavior

Service | Destination | Qualification still required | Positive evidence
---|---|---|---
EDDN | https://eddn.edcd.io:4430/upload/ | Owner, live source, consent, manual test off for genuine live observations | Gateway acceptance for one message, with test marker checked
EDSM | https://www.edsm.net/api-journal-v1 | Owner, consent to journal scope, account name and usable personal key, matching journal commander or explicit binding | Matching event result in 100-199 range
EDAstro | https://edastro.com/api/journal | Owner, consent and current accepted event list intersected with reviewed fields | Positive single-item response. Multi-item success only confirms some acceptance.
Inara | https://inara.cz/inapi/v1/ | Provider registration for exact app identity, separate code review to release hold, owner, personal key and commander validation, separate profile permission | Matching event status after authentication. Key check alone proves no upload.

The [application policy](../crates/nexus-app/src/sync/policy.rs) independently reads compile-time PRAETORIUM_EDDN_APPROVAL, PRAETORIUM_EDSM_APPROVAL and PRAETORIUM_EDASTRO_APPROVAL. All are absent from this candidate. Inara has no override. Debug assertions block qualification. No runtime environment change or restored preference can qualify this executable.

For an authorized build, first record approval against the reviewed revision, provider and version. Recheck the contracts and increment the real package version before shipping changed EDDN message content, including a changed schema reference. Use a clean Release build with only the approved variables set to the literal prefix qualified- followed by the exact package version. Clear them afterward and retain revision, binary hash and approvals. These flags express build policy, carry no secret and do not authenticate the builder or bind a commit. Never reuse them in routine development. Require fresh consent in Accounts & Sync on each run.

The application supplies Praetorium and the complete package version, including prerelease text. [EDDN developer rules](https://github.com/EDCD/EDDN/blob/master/docs/Developers.md) require test references for testing EDDN code and prohibit non-live game data on main schemas. They do not impose a universal semantic-prerelease ban. Use offline mocks for development. Unqualified library configurations, manual test, beta or non-live contexts select test references or suppress traffic. Other services reject non-live gameplay input. No external test submission is authorized here.

## Delivery and privacy

- [Startup](../crates/nexus-app/src/sync.rs) skips isolated and wholly unapproved runs. Live forwarding requires commander, FID and current attachment. Source or commander changes retire authority. Preferences can persist, sharing consent does not. Pause, disable or scope replacement invalidate pending work. A request already dispatched may have an unknown outcome.
- [Service](../crates/nexus-uplink/src/service.rs) admits recent input up to one hour old with five minutes of future skew. History loading has no live forwarding authority. Use current session and matching location context. EDDN shares an uploader identity and public observations. EDSM can share much broader personal journal content. EDAstro filters fields but can include carrier details. Treat local queues as sensitive.
- Pending disk queues support the current session. Fresh startup discards the prior backlog. EDDN expires after 24 hours or one hour for station data, EDAstro after 24 hours, EDSM and Inara after seven days within the session. EDDN and EDAstro cap attempts at five. Backoff, provider pauses and authorization failures can delay or suspend delivery. Batch caps are 100 for EDSM and 50 for Inara and EDAstro.
- Exact Scan duplicate protection retains up to 512 recent keys per service epoch. Inara coalesces state. There is no general exactly-once guarantee across retries or restarts.
- [Receipts](../crates/nexus-uplink/src/ledger.rs) keep 2,048 recent rows per service, compacting the local file after 4,096 rows. They contain time, event, optional system and body numbers, local fingerprints, test flag, outcome and optional numeric code. Omit credentials, names, journal text and provider response bodies. Fingerprints and location are potentially identifying. Treat the file as private and non-authoritative for security. Commander filtering uses a name fingerprint within the profile.
- Accounts & Sync shows receiving separately from outbound eligibility, consent, suspension, attempts in progress, counts, acknowledgement and errors. Expand Transmission evidence for destination and recent rows. Correlate observation UTC, type, IDs and key. Queued, attempted, rejected, skipped, dropped and accepted differ. EDSM 304 skips, 4xx ignores and 5xx defers are application codes. Batch-only status, buffering, missing rows, interrupted delivery, degraded storage or an old queued receipt cannot establish individual success. Fully held runs never open the ledger. Some skip and drop reasons are grouped.

## AI capability and verification

Partially accessible, read only. The local Ask route SyncService::reporting_answer shares status and up to 12 recent scoped rows per provider with Accounts & Sync. Ask for reporting status, transmission history or EDDN upload status with an optional ISO UTC timestamp. Planning may use these facts to flag unresolved delivery. Never extrapolate success from a preference, count, account check or missing evidence. No tool authorizes activation or replay. Body-name resolution, full historical search and general model tool parity remain open under 05A.

Source `5286510f7ffbbc37131cba6d202f5161743402a4`. Focused locked Rust checks passed.

- nexus-uplink --lib passed 101 tests covering builders, privacy, schema preflight, account binding, retries, revocation, queue retirement, mock responses, duplicate Scan and reopened receipts. The one ignored input-dependent test selected_scan_offline passed separately with the selected arrival and discovery on stdin. It checked coordinates, body and system identity, discovery flags and schema validity without a transport.
- nexus-app sync::tests passed eight tests. A temporary Core and shared startup constructor used injected approval and a recording transport. A synthetic live channel exercised forwarding, send and scoped assistant evidence. The default production policy opened no queue. This did not exercise an OS journal watcher, rendered page or live credential.
- Read-only provider comparisons are recorded in the event inventory. No external submissions, historical replay, protected profile changes or dashboard redesign.

## Windows candidate

One clean detached Release build of the implementation revision passed on 21 December 2026. Product and file version 0.1.0-alpha.16, 60,844,032 bytes. Verified SHA-256 `7A77A0287E51EACEBCAF8928B044120B8E050201F786839FD1D6FAFAD297A768`. The build tool verified accompanying game media. One existing unused Dashboard LayoutPlan.watch field warning. The protected executable hash remained unchanged. At build handoff the candidate had not been launched or published. See the [Windows validation report](05R-V/README.md) for the subsequent isolated run and the [05R-VR follow-up](05R-VR/README.md) for both corrected explanations and native screenshots.

## Historical recovery and next gate

EDDN has no verified sender backfill route for this case. Do not replay old messages. EDSM has a [documented account import history](https://github.com/EDSM-NET/FrontEnd/issues/518). Verify current signed-in availability and scope before considering an import. EDAstro links a [signed-in missing journal submission](https://edastro.com/api/eddn-upload) from its [API page](https://edastro.com/api-info.html). Inara offers [Frontier account import](https://inara.cz/elite/cmdr-gameimportfaq/) subject to authentication and available journals. None of these routes authorizes Praetorium to resubmit, guarantees recovery or proves prior delivery.

After independent review and explicit owner authorization, use only naturally occurring gameplay. Match the active commander, endpoint, live schema, UTC and event IDs to a positive response and independently observable evidence such as a listener observation or provider account record. Check downstream system and body pages separately. Indexing delays, attribution and in-game first discovery are separate questions. Stop and revoke sharing on scope mismatch or rejection. Keep production acceptance open until each enabled service has evidence.
