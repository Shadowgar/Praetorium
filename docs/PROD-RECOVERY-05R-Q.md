# PROD-RECOVERY-05R-Q | Owner decision pending

21 December 2026. Independent oversight accepted [05R-V](05R-V/README.md) and [05R-VR](05R-VR/README.md) for Windows safety and reporting explanations. The follow-up closes the two presentation findings. **Production reporting remains disabled. Operational acceptance is open for each provider.**

Public baseline `6fc06477e0f3e2c3946da4c4279552cb01cb6853`. Use implementation `224b7fd52ac05879aa6a1e213a1dbde378c705cb` (0.1.0-alpha.16) plus only a reviewed version change to **0.1.0-alpha.17** in workspace Cargo.toml and corresponding Cargo.lock entries. Record the resulting Git SHA before building. No such revision exists yet. [Baseline CI](https://github.com/Shadowgar/Praetorium/actions/runs/50833892785) was skipped, so it supplies no pass evidence.

## Provider choices

Each selection requires separate written approval, build qualification, a verified live commander and FID on the current source, its sharing preference and fresh consent for that run. Reconfirm after any scope change. All send Praetorium and full version. Providers can see network addresses. See the [reviewed routing inventory](05R-EVENTS.md) for exact mappings.

* **EDDN** • POST `https://eddn.edcd.io:4430/upload/` over HTTPS/1.1. No account or key. Public filtered travel, system/body scans, signals, codex, organic observations, settlements, docking, markets, outfitting, shipyard, route and carrier materials where supported. Time, location, game metadata and discovery flags can identify activity. Gateway receives commander name as uploader ID and obscures it for listeners. [Developer rules](https://github.com/EDCD/EDDN/blob/master/docs/Developers.md) require a version increment for changed message content, including switching schema references. Use current production schemas only for genuine live observations, manual test off. Code testing requires test schemas and is outside this authorization. Require a matching non-test gateway acceptance (HTTP 2xx) per message. Incoming reception proves nothing about uploads.
* **EDSM** • POST `https://www.edsm.net/api-journal-v1`. Owner enters EDSM account name and personal API key locally. Match journal commander or verify explicit binding. Broad personal journal synchronization includes travel, scans, docking, ship, inventory and account activity, companion contents and potentially future events outside the discard list. Docked retained. Account visibility and shared map contributions may expose activity. The [discard list](https://www.edsm.net/api-journal-v1/discard) matched all 141 reviewed names today. The [API reference](https://www.edsm.net/en/api-journal-v1) returned 403 on direct recheck. Confirm the reviewed contract before enabling EDSM. Require matching per-event application code 100-199, never just batch success or 304.
* **EDAstro** • POST `https://edastro.com/api/journal`. No account or key. Intersect the fresh [accepting list](https://edastro.com/api/accepting) with [reviewed fields](../crates/nexus-uplink/src/edastro.rs). Today's list matches CarrierStats, CarrierJumpRequest, Docked and ScanOrganic only. Share current system, Odyssey context and filtered carrier identity, access, fuel, crew, planned destination/departure, station or biology facts. No commander header. Carrier and location data can be linked publicly through [community maps](https://edastro.com/api-info.html). Require HTTP success and body status 200 for one item. Status 401 accepts none. Multi-item success cannot identify the accepted event.
* **Inara excluded** pending provider registration and separate review. No override, key or profile consent.

## Proposed procedure after approval only

1. Record owner, selected providers, scope and version-only diff against the implementation. Stop on contract drift or unrelated changes. Verify live schemas and provider lists before use. Use a clean detached Windows checkout of the recorded version commit, no local environment overrides, a fresh process, a new empty CARGO_TARGET_DIR and separate unused PRAETORIUM_RELEASE_ROOT. Leave all approval variables absent except selected entries below. These are process-only build inputs, not secrets or proof of approval.

```text
PRAETORIUM_EDDN_APPROVAL=qualified-0.1.0-alpha.17
PRAETORIUM_EDSM_APPROVAL=qualified-0.1.0-alpha.17
PRAETORIUM_EDASTRO_APPROVAL=qualified-0.1.0-alpha.17
```

2. Run `powershell.exe -NoProfile -File .\tools\dev\Dev.ps1 Build -Release` once (Rust 1.100.0, locked nexus-app). No PackageRelease. Clear flags in finally and close build shell. Verify staged release/Praetorium.exe, media, receipt, source SHA, file/product version and SHA-256 against the build record. Keep private. Do not replace the existing install.
3. With other senders stopped, launch only the staged executable from a fresh process with PRAETORIUM_HOME pointing to a new absolute private directory outside production, no arguments. This separates storage while using the real game journal. Isolated or fixture mode disables uploads. Verify profile, commander, live mode and all sharing off before granting consent. Enter only needed credentials locally. Activate one approved provider at a time in Accounts & Sync. Consent covers all eligible activity while active, including ordinary retries. Never import, replay or force a flush.
4. Observe ordinary gameplay only. Match a natural jump or scan for EDDN, journal event for EDSM and single docking or organic event for EDAstro. Privately correlate endpoint, UTC, mode, event, relevant IDs, receipt and response code. Reconcile with an independent listener or account record where possible. If inconclusive, leave open. Downstream indexing can lag or deduplicate. Neither acceptance nor map visibility establishes in-game first discovery or commander credit.
5. Revoke sharing after each observation or immediately on mismatch, rejection or unexpected traffic. Exit and confirm the process stopped. Retire candidate and separate profile securely, revoke compromised keys, clear profile override and return to the unchanged protected installation. In-flight or published data cannot be recalled. Retain only redacted evidence.

Pending backlog is retired on restart. Receipts retain 2,048 recent rows per provider and the UI and Ask expose up to 12 scoped results. History is partial. Missing evidence proves neither success nor failure. No historical EDDN backfill is authorized.

## Proposed owner statement | unsigned

I authorize the version-only change from 224b7fd52ac05879aa6a1e213a1dbde378c705cb to 0.1.0-alpha.17, one private qualified Windows Release build and a reversible live observation session for only the providers I mark below. I approve their stated data scope, required metadata requests, natural live uploads, normal retries, private receipt checks and rollback. Unmarked providers are excluded. No Inara, synthetic submissions, backfill, installation replacement, publication, merge or deployment.

- [ ] EDDN public observations and gateway identity
- [ ] EDSM personal journal and account synchronization
- [ ] EDAstro filtered carrier, station and biology data

Owner / date / commander scope ____________________. Record version commit and artifact hash before activation. Provider-specific in-app consent is still required.

Preserve all 181 requirements, approved R12 designs and 05A architecture. RECOVERY-03 remains reopened. PROD-RECOVERY-05B is the next substantive intelligence implementation assignment, pending separate direction. PR #69 stays draft and unmerged.
