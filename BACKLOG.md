# Praetorium active backlog

One requirement or coherent slice at a time. Original G2 identifiers and phase numbering are retained; REL/AI/INT identifiers are aliases, not replacements. Findings below originated in the earlier audit; verify the current source before changing it. This is a concise public work queue, not the complete historical research record.

## Next

- [x] **REC-01C — Community service recovery: authorization and status implementation.** Integrated from PR #19 at `d653bb3`, merge `fc3a220`. Owner reported 6/6 focused Windows acceptance checks passed on Nov 29, 2026 (reception status, sharing and Inara approval holds, credential readability, preference persistence, archive availability status). Reported locked Windows Release build and focused tests passed; hosted CI and Codex review passed. See the [service matrix](docs/GEN2_IMPROVEMENTS.md#rec-01c--community-service-recovery). This does not establish live service acceptance.

- [ ] **REC-01C — Service activation follow-through.** Keep EDDN reception available. Owner screenshots Nov 29 at `7c28638` show EDDN rates of 1083–1140 messages/min, supporting live reception; detailed relay payload/desktop Combat verification remains open. Obtain separate owner authorization for EDDN sharing, EDSM and EDAstro, Inara allowlisting and owner authorization, and EDGalaxyData endpoint/automated-use/limit confirmation and owner authorization before activating the relevant services. Verify provider-authorized live behavior separately. Retain approval holds and distinguish externally blocked services from restored functionality.

- [x] **REC-01D — Assistant functionality recovery.** Integrated PR #20 at `7c28638`, merge `f4cbb3e`. Owner accepted Nov 29, 2026: screenshots demonstrate live OpenAI Custom `gpt-5.4-mini` tool use (on-foot gear/backpack, credit history with no entries in the reported window, ranks/engineers, faction observations with source caveat), Spansh comparison calculation and explicit route proposal; owner separately confirmed rejection and acceptance passed. Reported locked Windows Release and focused tests (45 app, 14 provider, five final faction checks), hosted CI and Codex review passed. See [implementation notes](docs/GEN2_IMPROVEMENTS.md#rec-01d--assistant-functionality-recovery).

- [ ] **REC-01D — Deferred acceptance.** Owner explicitly deferred Local capability and desktop MCP checks. Other configured providers have mock coverage but no new authorized live validation; independent journal-value comparison, stale proposal runtime exercise and direct game-route preservation checks are not established. Keep these scoped to relevant future work. Improve assistant wording for last-known versus current inventory during AI quality work; no new defect asserted in the underlying data.

- [x] **REC-01E — Recovery implementation closeout.** Integrated PR #21 at `749ec2c`, merge `2fce358`. Owner accepted the Windows Release executable at `bf7f8b4` on Nov 29, 2026: EDSM account and optional in-game commander fields, matching-name guidance, readable encrypted key, permanent profile and approval holds. Screenshot shows EDDN connected, 745 received and 202 updates stored. Reported focused uplink run passed 40/41; the remaining alias test fixture was corrected and all five EDSM-filtered tests passed. Locked Windows Release, hosted CI and Codex review passed. Executable-to-PR-head changes are documentation only. Owner explicitly approves carry-forward of outstanding provider approvals and deferred verification and resumption of 01D-C. Both older integrated branch retirements are authorized subject to ancestry verification. See the [recovery matrix and unsent provider requests](docs/GEN2_IMPROVEMENTS.md#rec-01e--recovery-closeout). No live service activation or blanket parity acceptance is implied.

- [x] **ENX-042 / ENX-043 — Credential persistence and ordinary Windows profile stability.** Integrated from PR #18 at approved head `b102399`, merge `f829ccc`. Six credential tests and three ordinary-profile tests reported passed on Windows Rust 1.100.0; hosted compile and Codex review passed. Owner accepted the locked Windows Release build at `b102399` on Nov 28, 2026: stable default profile, EDSM/Inara local readability, settings persistence, restart and executable-location independence. Both original profiles and verified backups preserved; selected recovery data and sealed Inara credential migrated with consent remaining off. Actual remote validity, live updater execution and wider gameplay acceptance are not established. See [Windows profile migration](docs/USER_GUIDE.md#windows-profile-migration).

- [ ] **REC-01 — Outstanding recovery follow-through (owner-approved carry-forward; not a blanket gate on 01D-C).** PR #15 integrated at exact tested head `88372c7` via a documentation-only acceptance commit. Restores the Spansh HTTPS API and configured Ask providers in ordinary mode, retaining isolation and credential validation. Windows release succeeded; 82 focused tests passed, one live test ignored. Owner's preliminary gameplay smoke report on Nov 27: “appears to work.” This is not individual acceptance of every service or planner. Verify normal-mode exobiology, exploration, all route planners, outfitting and material searches, plus user-authorized model requests. No external calls or paid AI tests performed during implementation. Review EDDN, EDSM, Inara, EDAstro and EDGalaxyData separately before restoring service access; keep Inara application approval and independent updater signing requirements. Review restricted historical tools and user-confirmed route actions separately. The effective EDDN reception and welcome wording correction is tracked in ENX-041. Credential storage and status are tracked in ENX-042. REC-01A–E implementation closeout is accepted; retain open service activation, EDGalaxyData extract-contract discrepancy and deferred workflow verification as tracked follow-through. Owner authorized resuming 01D-C on Nov 29, 2026. Do not claim complete inherited functional parity or activate services without the applicable approvals; perform focused checks alongside relevant work. Settings save failure handling is tracked in ENX-040. Existing G2 scope and interrupted G2-026/027 work remain intact.

- [x] **DEV-01 — Local alpha build and initial dashboard acceptance:** owner reports targeted changelog regression passed; locked Rust 1.100.0 Windows release build at `8dd4efb` succeeded in 8m 35s using a short persistent Cargo target (three nonblocking manifest warnings). Owner screenshot confirms Praetorium 0.1.0-alpha.1, commander/ship/location data and offline isolated dashboard. Live journal updates, explicit profile-separation acceptance and effective Codex configuration remain unverified; no full workspace verification or release approval implied.
- [ ] **DEV-02 — Measure workflow during normal feature development:** record actual same-account quota before/after a fresh focused assignment and compare local usage counters when available. Do not commission a separate AI assignment solely to measure usage. Keep raw session records private.

## 01D-A — Storage and protected operation safety

- [x] G2-023 / G2-029 / G2-031 — Durable storage, protected operations and scoped upload retirement. Integrated as ENX-023–025. Earlier verification is recorded in the improvement register; final production and service authorization remain separate.

## 01D-B — Trading, market and fleet carriers (REL-01)

- [x] **ENX-030 — Carrier transfer balance reconciliation.** Integrated from PR #6; reported zero is authoritative, missing balance retains transfer arithmetic. Focused red/green regression reported on Rust 1.100.0. This is separate from G2-004.
- [x] **G2-004 (REL-01A / ENX-031) — Known zero-credit trade budget.** Integrated from PR #7. Shared route search enforces zero; unknown balance leaves affordability unchecked; Ask supports an explicit hypothetical budget. Focused galaxy and commander-balance regressions reported passed. Ask test initially failed to compile due to an incorrect write-lock unwrap; corrected in `ee7cb85`, with compilation and execution deferred to 01D-W by owner direction.
- [x] **G2-022 (ENX-032) — Market precedence.** Integrated from PR #8. Independent field clocks and sources, deterministic ties, incomplete report preservation, carrier location/access protection, schema-3 migration and same-time history reconciliation. Reported 27 galaxy tests passed at `22d8dc7`; focused history regression red/green at `a4ab34a`. Legacy history reconstruction is limited to existing points at the replaced timestamp. Production-size migration and live acceptance deferred to 01D-W.
- [x] **G2-024A (ENX-033) — Market quote freshness.** Integrated from PR #9; seven focused galaxy regressions reported passed at `2e1dbc7`. Application compilation and runtime verification deferred to 01D-W.
- [x] **G2-024B (ENX-034) — Deals request identity.** Integrated PR #10; full query and commander context retire superseded results. Application check pending at handoff, test compilation/execution and runtime deferred to 01D-W. Disconnected Deals workers addressed by ENX-038; application acceptance deferred to 01D-W.
- [x] **G2-024C (ENX-035) — Market alert generation consistency.** Integrated PR #11. Eight focused galaxy tests reported passed; desktop compilation, alert regression execution and runtime acceptance deferred to 01D-W.
- [x] **G2-024D (ENX-036) — Carrier access.** Integrated PR #12. Shared reported open/restricted/unknown qualification, conservative public destination filtering and docked-origin exception; nine focused galaxy regressions reported passed. Application compilation and desktop, Ask and MCP verification deferred to 01D-W.
- [x] **G2-024 — Market freshness, deals, alerts and access.** All four implementation slices integrated as ENX-033–036; consolidated acceptance remains in 01D-W.
- [x] **G2-025 (ENX-037) — Carrier movement authority.** Integrated PR #13. Separate scheduled requests, estimated timing and verified movement by carrier identity; routes and history use verified movements. Eleven focused model/journal regressions reported passed. Application compilation and runtime verification deferred to 01D-W.
- [x] **G2-033 (market/carrier scope / ENX-038) — Worker outcomes.** Integrated PR #14. Terminal errors, retries and superseded-result retirement for affected market/carrier workers. Three shared worker tests reported passed in a standalone harness; application compilation, desktop regressions and runtime acceptance deferred to 01D-W. Other consumers remain in 01D-D.

## 01D-C — Exploration, exobiology, colonisation and statistics (REL-02)

- [x] **G2-026 — Remote depot scope (implementation).** Integrated PR #22 at `e898842`, merge `59bd5eb`. Depot-scoped supplier searches, explicit location errors and result retirement; focused regression coverage. Remote depot desktop acceptance deferred by owner.
- [x] **G2-027 — Accounting and attribution (implementation).** Integrated PR #22. Event-time activity attribution, claim and contribution chronology, conservative mined-cargo provenance and recorded cash totals. Ordinary journal comparison deferred. Cross-session or mixed cargo may remain unclassified.
- [x] **G2-028 — Exploration and biological accuracy (implementation).** Integrated PR #22. Request scoping, mapping and sale corrections, chronological evaluation. Owner demonstrated live Bonus Hunt and Sure Value searches and Bonus Hunt Navigation handoff. Mapping, itemised sales, stale request retirement and Sure Value handoff remain deferred.
- [x] **EXO-01 — Evidence and bonus eligibility (foundation implementation).** Integrated PR #22. Nov 29, 2026 owner screenshots at `e898842` verify distinct species scores, footfall evidence, estimated base and conditional first-logged values. No calibration, bonus eligibility or actual payout accuracy established; EDGalaxyData remains blocked. Full research acceptance remains open.

- [x] **01D-C — Integration acceptance.** Owner approved PR #22 on Nov 29, 2026 at `e898842`. Screenshots show 142 no-record leads and 64 mapped/no-sample records, Bonus Hunt tour handoff (15 planets, 12 waypoints, displayed 327 ly, up to 1.43B Cr conditional), and Sure Value results (25 systems, 71 planets, estimated 2.10B Cr base). Reported 26 model, 17 app and one chronological evaluator test passed; live Spansh test ignored. Locked Windows Release, hosted CI and Codex review passed. Owner authorizes carrying forward untested workflows.

- [ ] **01D-C — Deferred gameplay verification.** Remote depot supplier distances and cancellation; construction/mining accounting across ship/period boundaries; stale search retirement; Sure Value Navigation handoff; mapping and itemised Vista Genomics sales; independent prediction/payout validation. Test during applicable gameplay; no blanket gate on 01D-D. Retain evidence limitations and all research acceptance obligations.

- [x] **G2-028 follow-up — Bonus Hunt empty-state wording.** Empty results refer to available records, search limits and filters. The 30-day negative-footfall threshold remains a heuristic. Travel-time ranking and unknown scoopability remain deferred.

## 01D-D — Build imports, fitting and remaining interface defects (REL-03)

- [x] **G2-020 — Bounded ship-build imports.** Pasted and inflated builds are limited to 1 MiB and compressed link payloads to 256 KiB. The parser validates loadout fields and rejects malformed compression and unsupported share formats. Imports stay detached from saved builds.
- [x] **G2-032 — Fitting and payload.** Selected fuel, cargo and reserve produce one mass for thruster support and selected jump range, speed, boost and turning. Unladen, selected and full-load mass are separate. Game-reference ranges retain the documented convention.
- [x] **G2-033 (remaining scope) — Worker outcomes.** Ship plotting, fleet shopping, mining sites, combat, Engineering and Missions sourcing, Journal search, journal folder checks, folder picking, cockpit maintenance and updater work handle terminal outcomes. Superseded async jobs are aborted locally. Running synchronous work can finish after its result is retired.
- [x] **G2-035 — Sidebar identity.** Praetorium branding visible in the owner Windows dashboard screenshot; attribution retained.
- [x] **G2-036 — Isolated clipboard UI.** Navigation identifies clipboard protection during isolation. Route advancement stays available. Ordinary auto-copy retains its saved setting, and explicit copy remains available with auto-copy off.

- [x] **01D-D owner acceptance.** Integrated PR #23 at `aa70c66`, merge `0759f7b`. Owner reported 8/8 passed Nov 29, 2026: valid SLEF import, malformed build rejection, saved builds preserved, fuel/cargo mass and jump-range consistency, Navigation error and retry, cancellation and stale-result retirement, isolated clipboard behavior, and Bonus Hunt empty-results wording. Reported locked Windows Release `0.1.0-alpha.2` succeeded; 36 desktop and 17 fitting tests passed, two live Spansh tests ignored. Hosted CI and Codex review passed. See [implementation notes](docs/GEN2_IMPROVEMENTS.md#phase-01d-d--ship-fitting-imports-and-application-reliability).

- [ ] **01D-D — Deferred verification.** Live jump-driven auto-copy, broader worker outcomes, native folder-picker/cockpit/updater operations and remaining applicable live provider responses. Reuse focused acceptance; no blanket retest. Existing 01D-W and REC-01 follow-through remain open.

## 01D-W — Consolidated foundation verification

- [x] Owner reports Windows release build at `4d4b484`, Rust 1.100.0, `C:/PraetoriumBuild`, 5m 41s, three nonblocking manifest warnings. Initial normal-mode smoke showed EDDN reception and journal state; blocked Spansh Bonus hunt exposed service parity regression. Recovery revision `88372c7` subsequently compiled successfully with 82 focused tests passed and one ignored; owner reported a preliminary gameplay pass. Remaining desktop regressions and consolidated gameplay acceptance are outstanding.

- [x] ENX-041: deferred local regression `cargo +1.100.0 test --locked -p nexus-app --bin Praetorium reports_effective_eddn_reception` reported passed (1/1) on Windows Rust 1.100.0 at `3f5db52` with `C:\PraetoriumBuild`.
- [x] ENX-041: reuse accepted effective reception and sharing-preference evidence from REC-01C/E and the live rate screenshots at `7c28638`. No additional automated status gap identified.
- [ ] ENX-041: carry detailed Combat/relay payload checks into service acceptance. Outbound sharing remains held.

- [x] G2-033 (market/carrier scope): Deals and Navigation worker regressions passed. Reuse 01D-D's accepted Navigation error, retry, cancellation and stale-result handling.
- [ ] G2-033: carry desktop Deals and carrier-specific worker acceptance into related Phase 02 work, including source, commander and carrier changes during requests.

- [x] G2-025: synthetic replay passed for personal and squadron Navigation, including cancellation, rescheduling, elapsed estimates, unrelated identity, last confirmed location and duplicate observations.
- [ ] G2-025: carry Fleet Carrier, Dashboard, overlay, Ask and MCP journal-driven acceptance and isolated route progress into the next carrier gameplay or release-candidate check.

- [x] G2-024D: synthetic carrier quotes, Shopping Trip and pending alert retirement passed. Reuse the accepted PR #12 evidence for public routes and the current docked-origin exception.
- [ ] G2-024D: carry interactive carrier access and destination checks in Market, Deals, Ask and MCP into related Phase 02 or release-candidate verification.

- [x] G2-024C: all five focused application `price_alert_` regressions passed with controlled events, including generation changes, overlapping watches, duplicate observations and access-change retirement.
- [ ] G2-024C: carry desktop notification, speech and overlay acceptance into a market gameplay or release-candidate check.

- [x] G2-024B: both application `deals_` regressions passed for request identity, refresh, terminal outcomes, retries and superseded-result retirement.
- [ ] G2-024B: carry interactive Abnormal prices acceptance into related Phase 02 work, including radius origin loss and recovery and opening or pinning only current results.

- [x] G2-024A: controlled desktop commodity-page refresh passed for expiry and unknown age.
- [ ] G2-024A: carry interactive Find commodity and Ask acceptance into related Phase 02 work.

- [x] G2-022: migrated a disposable synthetic schema-2 copy and verified data integrity, provenance growth and preservation of legacy history. The schema-2 source file survived byte for byte.
- [ ] G2-022: before release acceptance, test a disposable production-size schema-2 copy, preserve the rollback database, exercise live market/carrier history and measure provenance/history storage growth. Older builds reject schema 3.

- [x] G2-004: `shopping_trip_chains_the_stops_from_one_to_the_next` passed, including chained legs, known-zero credit budget and explicit hypothetical budget.

- [x] **01D-W — Owner launch and integration acceptance.** Owner confirms normal launch and displayed 0.1.0-alpha.3 at `8c46c20`. Integrated PR #24, merge `601e12a`; hosted CI and Codex review passed. Reported locked Rust 1.100.0 Windows Release succeeded in 6m 00s; 19 distinct targeted checks passed, zero selected tests ignored. No production logic changes; initial failures were fixture-only. Phase 02 authorized; remaining gameplay, production-size migration, live history growth and external approval/release gates remain open.

See the [01D-W verification matrix](docs/GEN2_IMPROVEMENTS.md#phase-01d-w--consolidated-foundation-verification) for commands, results and carry-forward gates.

- [ ] Exercise representative affected Windows gameplay journeys after the correction tranches: commander and journal updates, Market/Ask, navigation/carrier, exploration/exobiology, colonisation, fleet/fitting and interface recovery. Preserve isolated profiles, safe copies and existing service gates. Record the tested revision, observed results and outstanding limitations. Reuse valid prior evidence; do not repeat unrelated automated suites by default. Broader verification requires a concrete reason and owner authorization.

## 02 — Performance and existing feature quality (REL-04)

- [x] **G2-007 (implementation) — Measured performance.** The Phase 02 fixture comparison records startup, replay, query latency and resource use. Galaxy map frame preparation creates at most one visit selection record. An alternating single-process recheck did not reproduce the earlier GUI slowdown or timeouts. Tail-read timing remains a process-I/O proxy. Retain production-scale migration and live history growth for release acceptance.
- [x] **G2-008 (implementation) — Gameplay usability.** Phase 02 fixes Settings and Accounts & sync access without a commander and Navigation fuel evidence. The owner passed Accounts & sync and Settings without a commander and Navigation fuel evidence on `3b35f07`. The isolated Market footer explains feed unavailability. Deferred interactive Market and Deals cases remain open. Supercruise travel-time and credits-per-hour ranking stay in exobiology specialist development.
- [x] **G2-034 (implementation) — Galaxy map and accessibility.** Phase 02 aligns marker interactions with the rendered positions and uses three-axis distances when known. All four retained map regressions passed. Four Galaxy map owner checks remain deferred, and Windows screen-reader behavior remains unverified. Five map regressions passed after the crowded-pin correction, including 24 co-located ships with individual overflow-picker access. Manual map and platform accessibility acceptance remain open.
- [x] **Phase 02 — Owner and integration acceptance.** Owner confirmed ordinary launch of `0.1.0-alpha.3` at executable revision `41b0c97`; prior owner passes at `3b35f07` cover Accounts & sync, Settings without a commander, and Navigation fuel evidence. Integrated PR #25 at `d5274b7`, merge `03424c2`; hosted CI and renewed Codex review passed, P2 thread resolved. Reported locked Windows Release succeeded and five focused map checks passed; executable-to-PR-head changes are documentation only. Controlled single-process performance recheck did not reproduce the earlier large latency increases or timeout spike; model-application and GPU presentation timing remain unmeasured. Owner authorizes public alpha preparation, not publication, signing or service activation.

- [ ] **Phase 02 — Deferred acceptance.** Four owner map checks (marker selection, 70 ly height fixture, pan/zoom/resize, keyboard interaction), Windows screen-reader behavior, interactive Market/Deals and previously deferred gameplay remain open. Production-size schema migration and sustained live history growth remain release gates; do not claim unmeasured end-to-end performance.

- [ ] Retain measured quality refinements from G2-011, G2-012 and G2-028 when evidence warrants them; advanced specialist engines remain in 04+.

## Public alpha preparation — Windows distribution (owner-authorized)

- [ ] Establish a release-readiness matrix and prepare a local Windows distribution candidate using existing packaging tooling. Verify exact corresponding source, GPL/third-party notices and independent identity; clean install, ordinary launch, profile isolation/preservation, rollback and package contents; exclude credentials, private data and unapproved trust roots. Keep production updater/signing disabled pending separate approval.
- [ ] Resolve or explicitly report outstanding release gates, including production-size schema-2 migration, sustained live market history growth, critical gameplay and security acceptance, map/accessibility checks and optional service holds. Do not silently waive them; disclose optional unavailable capabilities and ask owner for any release-scope disposition. No release, tag, signing or publication without separate approval.

## 03 — Native OpenAI integration (AI-01)

- [ ] **G2-009 — AI resource and tool boundaries.** Bound context, tokens, retries, time and host work; support cancellation, validate arguments and preserve scoped provenance.
- [ ] **G2-010 — First-class OpenAI provider.** Add optional native text/Responses integration with explicit opt-in, model selection, protected credentials, typed tool rounds and scoped history. Preserve existing Local, Custom, Gemini and Claude functionality. Paid live requests require separate approval.

## 04+ — Advanced gameplay intelligence and specialist integrations

- [ ] **G2-011 (INT-01) — Trading and carrier logistics.** Feasible optimization, route constraints, time/credits, fuel and operating economics with qualified market evidence.
- [ ] **G2-012 (INT-01) — Exploration, biology, mining and fitting intelligence.** Improve calculations and recommendations against appropriate rights-cleared evidence and held-out cases. Exobiology specialist follow-through: rank by estimated travel time and credits/hour, including supercruise distance, landing and sampling; owner screenshot shows a 176,090 ls target ranked second. Preserve evidence/uncertainty and distinguish estimated from realised earnings.
- [ ] **G2-013 (INT-02) — Persistent objectives and memory.** Local scoped goals, deterministic comparisons, proposal selection, restart continuity and user-controlled retention/reset.
- [ ] **G2-014 (INT-03) — Conversational voice, VoiceAttack and PCVR.** Opt-in speech, interruption, validated controls, offline fallback and actual host/runtime acceptance; no unattended gameplay automation.
- [ ] **G2-015 (INT-03) — Paired visual devices.** Host-owned typed desktop/tablet/VR presentations, secure pairing, revocation and disconnect handling; prioritize glanceable tasks.

Keep original technical evidence in its existing research record. Record substantive implementation and actual checks in the [improvement register](docs/GEN2_IMPROVEMENTS.md). Do not import private research or logs into the public repository. Check licensing and service terms before adopting specialist code, data or integrations. Do not silently waive outstanding acceptance or publication gates.
