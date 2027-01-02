# PROD-RECOVERY-05R-L | Controlled live verification

21 December 2026. Owner authorization under [05R-Q](PROD-RECOVERY-05R-Q.md), quoted verbatim.

> I explicitly approve EDDN, EDSM and EDAstro under the reviewed PROD-RECOVERY-05R-Q proposal for a private 0.1.0-alpha.17 qualified build and controlled live natural-gameplay verification, including the stated data-sharing scope and fresh in-app consent. Do not merge, deploy, replace production, submit historical data, or enable Inara. Resolve the EDSM contract verification blocker before enabling EDSM. Prepare the authorized implementation assignment.

Independent oversight authorized execution within that scope. Written permission does not grant session consent. [05R-V](05R-V/README.md) and [05R-VR](05R-VR/README.md) remain technically accepted. Baseline `f0d2bb111de68ebb38cc99dfb25e5c67fca72eed`. Relative to implementation `224b7fd52ac05879aa6a1e213a1dbde378c705cb`, the only non-documentation delta is the workspace version and 12 corresponding lockfile versions in `f95094d47ffafe463dffa2414e44ca4a0ef49188`.

## Read-only contract checks before build

- **EDDN qualified.** [Developer requirements](https://github.com/EDCD/EDDN/blob/master/docs/Developers.md) require the new sender version for changed content, HTTPS/1.1 POST to `https://eddn.edcd.io:4430/upload/`, appropriate encoding, current schema and live data only on production references. Tests require test references and are outside this trial. Compared all 18 [bundled definitions](research/eddn-schemas/) as JSON at their provider schema IDs. Seventeen matched exactly. [ScanOrganic](https://eddn.edcd.io/schemas/scanorganic/1) differed only by a trailing # in its ID. Require a natural jump or scan, production [journal/1](https://eddn.edcd.io/schemas/journal/1), matching UTC, event, identifiers, non-test flag and gateway acceptance.
- **EDSM excluded.** Direct access to the English reference remained unavailable. Publicly indexed [provider parameters](https://www.edsm.net/ja/api-journal-v1) and [official error table](https://www.edsm.net/en/api-journal-v1) document registered commander plus matching personal API key, software and live game version/build, journal messages and [dynamic discards](https://www.edsm.net/api-journal-v1/discard) (141 names). Local binding additionally requires the journal commander to match the account or an explicit mapping. Discarded events (304), ignored items, exceptions and batch success do not prove individual delivery. Code 100 is OK. Codes 101-104 include already stored, older, duplicate and crew cases without new logs. The [sender](../crates/nexus-uplink/src/service.rs) labels every individual 1xx accepted and the [parser](../crates/nexus-uplink/src/edsm.rs) can substitute a batch code for an absent item code. This conflicts with the required individual evidence standard. No EDSM flag, credential entry, submission, rewrite or second build.
- **EDAstro qualified.** The [current list](https://edastro.com/api/accepting) matched all four [reviewed filters](../crates/nexus-uplink/src/edastro.rs) for CarrierJumpRequest, CarrierStats, Docked and ScanOrganic. Follow the [provider's dynamic scope](https://edastro.com/api-info.html). The [maintained EDMC integration](https://github.com/EDCD/EDMarketConnector/blob/main/plugins/edastro_core.py) corroborates the reviewed response semantics at `https://edastro.com/api/journal`. HTTP 200 with body status 200 accepts at least one item, 401 accepts none. Require exactly one correlated item. No test POST.
- **Inara excluded** pending provider approval. No override.

## Owner checkpoint | no live delivery claimed

One locked clean Windows Release, Rust 1.100.0, detached revision above. Only PRAETORIUM_EDDN_APPROVAL and PRAETORIUM_EDASTRO_APPROVAL were set to `qualified-0.1.0-alpha.17` during the build and cleared on exit. Product and file version 0.1.0-alpha.17, 61,904,896 bytes. SHA-256 `44F07E6BD975360011D1F698E3F7417604741917A0F878D28B950462AA57778E`. Receipt verified against the artifact and revision. All three staged media hashes matched. No executable published.

Redacted native Accounts & Sync observations on a fresh separate profile, normal launch with the game running. The displayed live commander matched current journal Commander and LoadGame records with the same nonempty FID. No personal identifier, key, raw journal or live screen capture retained in this report.

| Provider | Observed before consent | Delivery |
|---|---|---|
| EDDN | Inbound connected. Sharing disabled, test mode off. Expanded evidence showed the production destination and no retained evidence. | Pending owner consent and natural jump or scan |
| EDSM | Build unqualified, no key | Excluded |
| EDAstro | Sharing disabled | Pending separate consent after EDDN revocation |
| Inara | Awaiting application approval, no key | Excluded |

All four displayed outbound blocked, consent no, zero queued and zero failed. All four queue files were empty. No other common reporting client identified in the process check. Owner must confirm no other sender before activation. Protected executable and 17 production profile files matched the prelaunch baseline at handoff. Recheck after trial shutdown.

Stop on rejection, mismatch or unexpected traffic. Revoke each provider promptly. Keep observation, queue, attempt, acknowledgement, downstream visibility and game attribution distinct. None has been demonstrated for a consented trial event. No historical or synthetic submissions. Preserve all 181 requirements, R12 and 05A. PR #69 stays draft and unmerged. 05B remains the next substantive intelligence assignment under separate direction.

## EDDN live checkpoint | 21 December 2026

**Gateway acknowledgement verified.** Four distinct live journal observations (NavRoute, FSDJump, Scan and FSSAllBodiesFound) each matched a queued record, attempt and HTTP 200 gateway acceptance at `https://eddn.edcd.io:4430/upload/`. Each event and observation UTC matched exactly once. System and body identifiers agreed where present. All four receipt keys were non-test. For the jump and scan this establishes the production `https://eddn.edcd.io/schemas/journal/1` reference via the [versioned mapping](https://github.com/Shadowgar/Praetorium/blob/f95094d47ffafe463dffa2414e44ca4a0ef49188/crates/nexus-uplink/src/eddn.rs) and [receipt test marker](https://github.com/Shadowgar/Praetorium/blob/f95094d47ffafe463dffa2414e44ca4a0ef49188/crates/nexus-uplink/src/ledger.rs). No wire capture retained.

Accounts & Sync showed four accepted, consent off, outbound blocked, zero queued and zero failed. The saved preference remains on. Incoming feed connectivity is separate. No independent listener evidence, downstream indexing or in-game attribution established. EDSM and Inara remain excluded. EDAstro is off pending separate consent and a single-item acknowledgement. Final shutdown and integrity review remain pending.

## 05R-L final result | 21 December 2026

The controlled trial is closed. EDDN met the gateway criterion above. EDAstro met the single-item criterion. EDSM and Inara remained excluded. This supersedes the pending trial checkpoints.

After separate owner consent, one genuine Docked observation matched the journal by event, UTC and system. One non-test receipt key linked observation and queue at 17:39:46 UTC, attempt at 17:39:56 and acceptance at 17:39:57. The expanded native Accounts & Sync panel showed https://edastro.com/api/journal and the same sequence. The [sender](https://github.com/Shadowgar/Praetorium/blob/f95094d47ffafe463dffa2414e44ca4a0ef49188/crates/nexus-uplink/src/service.rs#L1750-L1774) records “accepted” only for a single item after positive classification. The ledger stores the classification without a raw response code. All 294 other records were local scope skips. No independent downstream visibility or in-game discovery credit verified for either provider.

Native EDAstro consent was off, outbound blocked, zero queued and zero failed. All four queues were empty. Saved preferences may remain enabled in the private profile. Session consent ended and the candidate exited with zero Praetorium processes and no temporary shell overrides. The private executable, receipt and three media files were reverified. Protected executable SHA-256 A36E3AB56D476F303454D3AD2EC0A213BE94556044AEF66C423F7D17DA3F8352 and all 17 production profile files were unchanged. Pre/post manifest SHA-256 BE7798FE6FF82BE89E53AEBF995100271D54B4DE63E668CE95FFF13F7963F157, zero differences.

Recommend acceptance limited to the observed acknowledgements. No deployment, merge, replay or further activation. Preserve all 181 requirements, R12 and 05A. 05B awaits independent direction.
