# UPSTREAM-M02D historical journal and model accuracy

Praetorium base `312024e53b0f565c8b5dbfaba2de9015dc3c6be3`. Compared the five leads below at the [pinned Elite Nexus revision](https://github.com/uruskan/EliteNexus/tree/b8602ca75f80dc3d19ab66d825e3be59bd771b8d). Source credit goes to CMDR Alka Uruskan and the Elite Nexus contributors.

| Upstream candidate | Disposition | Praetorium evidence and decision |
| --- | --- | --- |
| [`14dd43b` commander identity](https://github.com/uruskan/EliteNexus/commit/14dd43ba618ab2aa78926e8e208de56662fca189) | Deferred | The model already supports a provisional owner within the current session and requires explicit FID evidence for verified identity. Source replacement and a new session apply independent boundaries. The upstream lookup would route name-only replay into shared verified state. There is no independent commander history view that could safely consume such a merge. |
| [`c1c79f8` historical scans and visits](https://github.com/uruskan/EliteNexus/commit/c1c79f88a859a75ecf21abc7539d8351bb47c8f7) | Adapted | Addressless visits with distinct exact names contribute separately to local history. A unique exact-name addressed visit can combine with its earlier history in displays if observed coordinates agree. Conflicting addresses retain separate entries. Addressed lookups and raw jumps keep their journal IDs and positions. |
| [`f045e6d` taxi and dropship state](https://github.com/uruskan/EliteNexus/commit/f045e6d591e35c5072c670cab9ab53a6a7cfa5ff) | Adapted | Identified rides leave own-ship fuel, reservoir, hull, ship cargo snapshots and loadout alone. The ship's last observed location remains available when the journal established it before the ride. The existing dashboard cockpit evidence checks continue to apply. |
| [`069b3f5` multicrew and ride deaths](https://github.com/uruskan/EliteNexus/commit/069b3f5a5dfb6d71ecac6b0a0f8469a9cfa1591f) | Adapted | Journal guest evidence survives ambiguous Status flags. Host evidence permits ordinary cockpit measurements while ambiguous multicrew flags still withhold measurements. Ride deaths belong to the commander without destroying the own-ship hold or assigning a subsequent resurrection expense to that ship. Own-ship death accounting continues through the same ledger. |
| [`3b41cbb` Operations station labels](https://github.com/uruskan/EliteNexus/commit/3b41cbbed98d1803dfeb1b470dac1e260d9d9d62) | Adapted | Docking and current-location displays prefer localized text for bare journal symbols. An explicit name after the symbol takes precedence. The fallback removes symbol parameters and the name suffix. Market ID, the canonical match string and raw journal station text remain available to their existing consumers. |

## Journal evidence and limits

A scan needs a body name and an explicit body ID, including a reported zero for the main star. For an addressless historical scan or honk, the model requires a journal arrival in the current session with an authoritative address and corroborating evidence. The scan must name that system and a matching body or match an already known body by ID and exact name. An addressed scan can borrow a missing system label from the matching arrival. The model skips unsupported body identities and addressless mapping, completion and signal records. It uses the existing cartographic sale and scan alert paths for supported records and requires a reported address for all-bodies-found objective evidence.

An earlier visit that provides a name and no address is a history record. It can appear on the map only if the journal supplied coordinates. The app cannot recover scans from a visit with no defensible address, unreported body IDs, or historical mission rewards absent from game evidence. A passenger snapshot that arrives before the first passenger marker remains indistinguishable from an own-ship snapshot. The journal's taxi vehicle marker covers both taxis and dropships without relying on booking as evidence of embarkation.

The source, session, verified FID, uploads, mission observers, and stored schema retain their existing contracts. The accepted alpha.13 executable remains the playable checkpoint. Representative gameplay and rendered acceptance remain pending for a separately authorized playable checkpoint.

## Focused verification

Ran the following synthetic checks through `tools/dev/Dev.ps1 Test` on Windows with locked Rust 1.100.0. Preflight used the ignored workstation configuration, the existing D: Cargo target and D: fixture storage.

| Package | Filter | Passed |
| --- | --- | --- |
| `nexus-model` | `state::` | 11 |
| `nexus-model` | `ships::tests::` | 3 |
| `nexus-app` | `core::tests::` | 4 |
| `nexus-app` | `deterministic_gameplay_uses_owned_evidence_and_ignores_duplicate_progress` | 1 |
| `nexus-app` | `core0609_reconciles_only_covered_mission_rewards_and_keeps_goal_semantics` | 1 |

The original code reproduced three fixture failures involving scan identity, passenger fuel and station localization. The final model run also covered conflicting commander names, later and conflicting addresses, quiet sales replay, host measurements, cargo snapshots and ride death attribution. The app checks covered historical event publication, session and source transitions, snapshot ownership and mission reward evidence. Neither owner-profile replay nor a Release build was part of verification.

## PR #55 review correction

Telepresence and physical multicrew flags now inform both the immediate fuel reading and the stored location context used by later ship events. Explicit crew roles and journal taxi evidence still take precedence. Passenger travel suppresses the own-fuel scoop warning while general navigation hazard alerts remain active.

Conflicting finite coordinates on either side prevent history consolidation regardless of observation order. A conflicted name-only entry remains in the visit count with no selected map position. Addressed lookups retain their existing recorded position.

Seven focused synthetic model tests passed through `Dev.ps1` with locked Rust 1.100.0. Three new regressions reproduced the review findings at the starting head, then passed with the correction. The four existing checks covered uniquely resolved visits, hosted crew, passenger death and snapshots, and cockpit transitions.
