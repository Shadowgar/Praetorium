# Praetorium changelog

Independent semantic versions. Development milestones are not public releases. The original Elite Nexus release history remains intact in [UPSTREAM-CHANGELOG.md](docs/UPSTREAM-CHANGELOG.md).

## Unreleased

- Dashboard now follows the selected activity through evidence, alternatives and workspace links. Ask shows the observation time for attached location, ship and route records when available.
- A newly plotted route withdraws the previous destination while Praetorium waits for the matching route file. Ship changes retire queued warnings tied to the previous vessel.
- Station prices, module transfers, Vista sales and proposed objectives use more specific commander and visit evidence. Older pending proposals may need a fresh comparison before approval.
- Fleet retains working drafts when comparison ships change. Reload saved builds after a file conflict. HUD can preview the original backup colours before applying them.
- Missions omits expired and redirected contracts from commodity sourcing and keeps history recovery tied to the most recent clear.

### 0.1.0-alpha.38 | Operational and financial continuity

- Added session reconciliation and transaction inspection, with separate cargo basis, operating costs, asset movements, transfers and unexplained differences.
- Connected Holdings, Results, Ask and Market to recorded financial evidence. Exposed conditional rewards, uncertain redemptions, demand-limited cargo estimates and all eligible visible depots. Replayed financial receipts are filtered per commander.

- Connected accepted trade stops to station, access, ship fit, market and receipt evidence across Dashboard, Navigation, Objectives and Market. Corrected local demand matching for journal commodity names.
- Added long itinerary controls and neutron warnings. Distinguished empty reservoirs, missing measurements and retained fuel after refueling.

- Frontier separates token refusal, cooldown, permission and endpoint failures. Saved records show retrieval age. Carrier diagnostics describe field types without recording payloads.
- Windows brings off-screen overlay positions back onto the nearest monitor. Dashboard keeps transit warnings separate from route clearing, fits constrained fuel guidance and keeps Environment workspace links in reach.

- Frontier identifies the balance behind a journal conflict and uses the latest local confirmation even when the amount is unchanged. Carrier and sign-in errors have clearer labels.
- The locked desktop overlay keeps its anchor across focus changes. Fleet shows exact observed rebuy.
- Dashboard fits longer actions above the controls, shares the inspector tab row with terminology help and uses a compact itinerary when space is tight.

### 0.1.0-alpha.37 | Proposal continuity and integrated commodity trading

- Review grouped receipts for frequent fills, see gross proceeds in session finances and reopen the appropriate commander record after a scope change.

- Follow split commodity purchases and sales across restarts. Check the approved stop against the plotted route and inspect receipt totals, margin and recorded costs in Evidence & results.

- Follow the accepted mission from Dashboard to the local Navigation planner and check journal evidence in Objectives. Pending Ask proposals stay separate.
- Limit explicit income comparisons to the requested activities, duration and exclusions.
- Prepare separate compatible Alpha.36 and Alpha.35 profile copies while retaining pending proposals in the upgraded original.

- Keep a pending Ask proposal across follow-ups, editing, navigation and local restarts. Review alternatives separately and recheck commander evidence before saving. Authorized model follow-ups can use a bounded excerpt of the proposal.

### 0.1.0-alpha.36 | Mining, acquisition and engineering

- Track new extraction, cargo losses and partial sales across sessions. Review replacement mining proposals when conditions change.
- Compare recorded mining fits, supplies, buyer demand and carrier access.
- Plan refits for six roles with equipment sourcing, material exchanges, gathering leads and workshop routes. Confirm transfer arrival and completed engineering from journal evidence.
- Prepare an isolated Alpha.35 fallback from a migrated V3 profile using the [offline procedure](docs/CORE-03D-V3-STORAGE.md#preparing-a-separate-alpha35-fallback-in-development).

### 0.1.0-alpha.35 | Gameplay monitoring and Cognitive Core

- Recover same-session cockpit readings on startup. Retain dated switch and power observations across unrelated journal entries.
- Show reported fines and bounties in Operational Watch and reconcile attributable journal payments. High-priority spoken alerts respect existing voice controls.
- Track approved quantities through refining, delivery and partial market sales. Keep sale receipts separate from extraction.
- Protect the focused dashboard header, identify the departure station and trade goods, and show local flight information without a plotted destination.

- Keep time, ship and activity limits across follow-ups and compare complete trips using free cargo space, compatible pads, rebuy and the slower time estimate.
- Compare stored fits conditionally and show mining yield scenarios and break-even quantities. Keep technical evidence separate from mission steps.
- Limit hosted requests to GPT-5.4-mini with Low or Medium reasoning and price cached input separately.

### 0.1.0-alpha.34 | Reporting and provider reliability

- Reconcile missing EDSM jumps with manual imports and saved receipts through a separate journal recovery command. Keep historical market and unsupported records local.
- Show retained acknowledgements, unresolved submissions and event list freshness in Accounts & Sync. Preserve queued work across temporary list failures.
- Finish Frontier refresh rotation on normal shutdown and retry temporary credential access failures. Preserve independently verified station and carrier evidence during profile outages.
- Refresh EDDN station observations across minutes and use cached Spansh and EDSM evidence in local queries.

### 0.1.0-alpha.33 | Ask mission approval, trip comparisons and cockpit status

- Keep income follow-ups in the native planner, compare complete trips within the requested time and show conditional mining and biology thresholds.
- Preview a selected trip in Ask. Accepting saves the objective and mission together. Modifying or cancelling leaves the active objective unchanged.
- Distinguish a live journal from current cockpit telemetry and retain the last verified reading across repeated status reads.

### 0.1.0-alpha.32 | Dashboard presentation and on-demand income comparisons

- Research nearby income opportunities directly in Ask, refine constraints and preview a selected trip without changing the active objective. Use observed limpet purchases and fitted drive data when available.
- Compare future trading, mining, exploration and exobiology trips in Ask. Inspect conditional net earnings, time, costs and uncertainty, then preview an activity before approving a mission separately.
- Keep System and Navigation tabs, record dismissal and Ask dialog controls visible while scrolling.
- Adapt objective actions, Environment names, power readings, Watch and Preferences to the available space. Separate unread counts from the toolbar menu dots.
- Restore composer focus after closing context or voice options and keep multiline drafts visible with tools open.

### 0.1.0-alpha.31 | Dashboard comparisons and checklist entry

- Keep objective tabs visible while reading candidates and preview a mission from its selected record.
- Adapt activity rows to their text and focus newly added checklist tasks.

### 0.1.0-alpha.30 | Workshop projections and mission review

- Bring selected mission previews into view, reset shopping list scroll on review and remove duplicate headings on stacked comparisons.
- Rank exact workspace names first. Distinguish recorded timing from conditional trade scenarios.
- Preview workshop travel using the acquisition loadout, check cargo and keep engineering targets separate from the approach route.

### 0.1.0-alpha.29 | Income constraints and refit progress

- Preview tighter time, destination, ship and spending conditions together. Check exclusions, route costs, ring history and combat contract evidence.
- Keep review controls accessible on shorter windows. Inspect remaining engineering grades, material exchanges and workshop destinations.
- Check construction loads against shared capacity and funds. Distinguish carrier finance snapshots and conflicting catalogue prices. Search synthesis recipes locally.
- Check report identity and queue limits across writers. Uncertain submissions remain unresolved. RECOVERY-01 and integrated M1 remain open.

### 0.1.0-alpha.28 | Fitting review and income alternatives

* Review fitting purchases in Fleet, with ship identity, remaining quantities and engineering prerequisites. Rank estimates covered by recorded funds first.
* Preview current income candidates in Ask and preserve saved conditions during reassessment. Compare trade travel and fuel estimates when evidence supports them.
* Distinguish equipment variants and retrieve workshop and recipe evidence in the local Codex.
* Guard against older balance and inventory updates. Recheck held reports inside the local closure transaction.

### 0.1.0-alpha.27 | Local evidence and cockpit controls

* Keep the locked overlay clear of the focused application. Show complete words in Codex results.
* Search ships, modules, engineering, materials, commodities and resource records in the local index.
* Check journal order on equipment changes and reject invalid biological sale amounts.
* Review inactive reporting partitions locally without restoring consent.
* Compare recorded net credits per hour and review constrained income objectives.
* Evaluate distributor and shield alternatives and compatible FSD experimental effects.

### 0.1.0-alpha.26 | Local quarantine review and outfitting evidence

* Inspect held submissions and close them locally after confirmation, with no retransmission.
* Apply the Alpha.25 source corrections to rebuy, capacity, slot labels, login and constrained Vista lookup.
* Recheck equipment, ship, purchase, power and balance evidence. Compare boost performance with shield requirements.
* Preserve radius and time in either order for supported expeditions. Refresh bundled Codex sections transactionally and retain owner scope.

### 0.1.0-alpha.25 | Reporting custody and journal-backed fitting

- Protect queue changes across account switches. Preserve uncertain submissions, batch membership and receipt outcomes across restart.
- Review supported outfitting proposals against later ship, equipment, engineering and reserve evidence. Ask for clarification on conflicting targets.
- Combine time and distance limits in supported expeditions. Check scoped sample balances and keep unverified estimates separate from sale proceeds.
- Show journal arrival-class evidence separately from scans. Retain read-only binding inspection and HUD preview in ordinary offline sessions.

### 0.1.0-alpha.24 | Reporting, commander evidence and expeditions

- Authorize live sharing once per commander, journal source, account and mode in Accounts. Uncertain deliveries are held for review. Inara still requires provider approval.
- Use --offline for local startup with the usual profile. Search journal text in Logbook and ask for Codex entries or fitting comparisons.
- Check target location and expiry before counting kills. Distinguish unknown passenger risk.

- Check earlier contiguous commander journals for competing samples. Separate Vista proceeds, system receipts, fuel and supported service expenses.
- Compare biological trips with time and cost scenarios. First-logged rewards remain conditional.

### 0.1.0-alpha.23 | Survey missions

- Compare estimated travel, field work, gross credits, fuel and net hourly returns in survey proposals. A paid refuel and same-ship jump observations support a replacement cost scenario.
- Track the first verified target touchdown separately from samples. Reconcile completed Vista collections against the accepted base estimate and keep system or batch cartographic receipts separate from body proceeds.

### 0.1.0-alpha.22 | Engineering readiness

- Ask can prepare a ship-bound distributor objective, check workshop access and compare material swaps against one balance. Review progress in Objectives after journal changes.
- A fitted effect is counted once. Explicit from-scratch simulations still include it. Local trader suggestions show pad fit and data age.

### 0.1.0-alpha.21 | M3-01

- Research and objective planning share personal survey exclusions and gross return scenarios. Show catalog totals separately from the value of remaining work.
- Ask can review a current ranked mission and propose bounded mining or delivery goals. Review and accept goals and missions separately. Unsupported AI choices lead back to validated options.
- Show journal resources alongside mission context. Keep personal progress, held inventory and confirmed receipts separate.

### 0.1.0-alpha.20 | M2-03

- Ask and Game & Services share journal and database provenance plus recent public catalog checks. A missed lookup leaves the observed system available. Conflicting body IDs are flagged.
- Respect provider delays during outages, bound Spansh polling by its deadline and reject mismatched jobs. Keep dated Frontier observations through incomplete refreshes. Reporting and account permissions stay unchanged.

### 0.1.0-alpha.19 | M2-02

- Ask can recover an observed system from the active journal before the galaxy database catches up. Hover over Game & Services for the recorded location, source and age across workspaces.
- Keep system addresses and body IDs through conflicting catalog updates. Distinguish unavailable, stale and missing evidence. Online Ask can check public EDSM system and body identities after a Spansh miss. Reporting settings are unchanged.

### 0.1.0-alpha.18 | M2-01

- Accounts and Ask distinguish gateway receipts, journal acknowledgements and batch lower bounds. Tightened EDSM and Inara correlation, EDDN schema and freshness checks, EDAstro context and duplicate handling. No additional upload authorization.

- Replaying a completed exobiology chain no longer reopens its partial samples or replaces a newer sampling attempt.

- Logbook horizontal scrolling now reaches the end of long history descriptions when the table rounds down a fractional text width.

- Recover the local survey group from journal location, cruise exit and surface events. Changing bodies clears stale surface context. A map result cannot move the commander or replace an accepted mission.

- Income planning now reviews local mapping groups before departure and separates arrival-star distance from unknown ship range. Ask checks shared proposals and labels survey alternatives. Accepted missions still require explicit review to change.

- Ask reserves the last permitted model request for an answer using available evidence. Follow-ups can reuse unchanged, authorized survey observations. Existing request, tool and spending limits still apply.

- Ask recognizes polite income requests, keeps equivalent active goals and offers changed restrictions for review. Explicit new survey goals can reach proposal review. Current questions can follow a newly accepted mission without reopening Objectives.

- Ask separates income commands from advice about the current system. Mapping questions can use journal estimates and biology evidence through the configured model. Mission status, attributed rewards and balance remain available locally. Changes still require review.

- All workspaces share the application toolbar. Commander, balance and service details open over the current workspace. The narrow layout keeps Navigation in the toolbar.
- Ask recognizes a restated income objective and keeps saved restrictions. Objectives separates completed missions from current steps. Navigation shows the accepted destination alongside the plotted route. Sampling guidance follows the journal through mapping, specimen collection and redemption.
- Income comparisons show supported time ranges, reward basis, readiness and cost uncertainty. An alternative can open its own preview in Objectives. Acceptance still requires confirmation.

- Draft Dashboard Objective details now separates proposals, accepted plans, candidate comparison, results and lifecycle records. Review opens the existing Objectives workspace.

- Draft Dashboard Environment now follows actual activity, hides when coverage is lost and opens structured local records with system and workspace links.

- The draft Dashboard now shows Navigation as a selectable route sequence with itinerary, refueling and source details. Recorded stops stay distinct from verified arrivals and companion plans stay separate from the plotted route.

- Current System on the draft Dashboard opens six views of local journal evidence. Select a scanned body to inspect conditions, mapping estimates and recorded signals. The inspector distinguishes replay and retained locations from live arrivals.
- The draft Dashboard toolbar opens Commander, Credits, session & holdings, and Connections & services. The three-dot menu keeps alerts, AI usage, sharing, appearance and overlay controls together.
- The draft R12 sidebar opens workspaces directly from the expanded list or compact rail. Search by name or group with Ctrl+K and star shortcuts. Galaxy map and HUD & cockpit remain available. The brand and version bar open the commander menu.

- The Dashboard adapts to journal activity. Pin a view, lock placement, save favorite workspaces, inspect Watch conditions, and read replies alongside the instruments. The toolbar opens commander, session, holdings and service details. The shared cockpit retains its observation and ownership checks. Native validation and owner gameplay review are pending.
- Keyboard navigation restores focus after closing details and supports paging. A fresh, local Debug profile can opt into bounded cockpit diagnostics.

## [0.1.0-alpha.16] - 2026-12-13

- This internal checkpoint brings all seven DESIGN-02B interface packages together for owner gameplay evaluation. The responsive sidebar, destination search and shared acknowledgments reader join the migrated workspaces. [Integrated acceptance remains open](docs/design/unified-command-workspace/design-02b-07/README.md#integrated-interface-acceptance-matrix).

- DESIGN-02B-06 adds a scrollable read-only binding report, distinguishes graphics file state from edits, surfaces cockpit hook ownership and improves the layout of gameplay overlays. [Evidence and remaining checks](docs/design/unified-command-workspace/design-02b-06/README.md).

- DESIGN-02B-03 improves Fleet loadouts, comparison and offer prices, Engineering inventory and shortfalls, Fleet Carrier finances and Colonisation procurement. Uses the existing ship catalogue and native controls. [Evidence and outstanding checks](docs/design/unified-command-workspace/design-02b-03/README.md).

- DESIGN-02B-01 adds a leg and fuel inspector, searchable planetary survey and biological queue, and selectable itinerary beside the existing galaxy map. No route, prediction or payout changes.

- DESIGN-02A-R6 reflows Dashboard readings, mission evidence and conversation tables. Accessibility adds 80%, custom app zoom and reset. The existing alpha.15 playable build predates this correction.

- Organize Settings around a persistent section index, a compact picker, and a live appearance preview. Accounts & Sync shows Frontier connection state and record availability beside existing service preferences.
- Share journal-backed cards, comparisons, timelines and evidence between Ask and Objectives. Label balance history with exact credits and dates, distinguish held biological estimates from observed and attributed sales, and expand the shared composer as you type.

## [0.1.0-alpha.15] - 2026-12-11

- Introduce workspace navigation with expandable groups, rail flyouts, a narrow drawer, and a commander account menu. Appearance includes System, Dark and Light with seven accent choices and Orange as the default.
- Lead Dashboard with the active objective, ship, and contextual Ask composer. Keep commander, session, location, system, holdings and activity detail on Dashboard.
- Add an appearance and section index to Settings, and update the Accounts & Sync, Ask and Objectives presentation. Objectives uses Mission and Conversation views at narrow widths.

## [0.1.0-alpha.14] - 2026-12-11

- Combat and Ask explain Law & Disorder crime tiers, jurisdiction, bounty vouchers, debt clearance and ship notoriety. Current service searches retire Interstellar Factors, and current equipment recommendations retire the Kill Warrant Scanner.
- Galaxy reports distinguish criminal from lawful security. Fleet recognizes the medium-pad Copperhead. Automatic station searches disclose a conservative large-pad bound for an observed hull with unknown size.
- Career and Activity show the last reported legacy Smuggling figures separately when a newer snapshot omits them. Reported earnings use only supported categories from the current snapshot.

- Travel history keeps named visits from older journals that omit system addresses. Exploration files historical scans only when the journal identifies the system and body.
- Taxi, dropship and multicrew guest readings leave your own ship's measurements and cargo snapshots alone. Ride deaths are recorded separately from destruction of your own ship.
- Docking notices and the current station display prefer the game's localized text for station symbols.
- Market summaries release the commodity cache before reading prices, and bounded deal searches enforce cancellation and read limits across parallel workers.
- **Market › Sell my cargo** warns when the highest reported price per tonne covers only part of a commodity in your hold. Open the demand warning for the shortfall and, when observed, the highest-paying buyer that can take the full quantity under the same filters. The assistant uses the same demand evidence.

- Exploration scan alerts follow **Settings › Exploration › High-value body**. Rescans announce only newly noteworthy information about that body.
- Cognitive Core can investigate and present conditional income strategies even when there are no ready missions. Creation of a persistent mission still requires a commander selection and current native feasibility.
- The AI toolbar shows session usage and estimated hosted spending. Ask settings can limit estimated spending for both Ask and background planning.

- Active objectives can automatically use ordinary read-only Spansh research, including on existing profiles. Local results stay available while regional lookups run, with provider outcomes in Objectives research evidence.
- Accounts & Sync consolidates Frontier connection controls and commander, fleet, station and carrier snapshots, with retrieval times and journal comparison.
- Objectives separates recommendations from research evidence. Ask exposes Cognitive Core activity and proactive model usage from its toolbar.

## [0.1.0-alpha.13] - 2026-12-07

- Objectives and Ask share a resizable mission conversation with one session transcript, composer and Stop control. Native answers use existing evidence for progress, next actions and rewards. Material changes still require explicit approval in Objectives.
- Includes the PR #49 commercial presentation correction. Objectives shows accepted trade and mining instructions, verified trade receipts and commodity margin, mining gross proceeds with unverified operating costs, and guidance when cargo attribution is interrupted.
- Conversation history resets on restart. Saved missions retain their existing persistence. Original rationale can be incomplete for accepted missions, and hosted replay is partial. Ordinary gameplay verification is pending.

## [0.1.0-alpha.12] - 2026-12-06

- Stabilize the Cognitive Core during ordinary gameplay. The executive reuses compatible recommendations and limits hosted recovery. Journal-confirmed system context survives local relocation. Objectives show accepted species, collection and redemption separately, with itemized Vista receipts and recorded expenses where the journal supports attribution.

- **Cognitive Core:** Ask and Objectives recognize ongoing income goals and explicit restrictions. Bounded research compares journal and market evidence, with hourly margin ranges where supported and uncertainty shown when rates are unavailable.
- Track selected exploration, exobiology, trade and bounded laser-mining missions in V3 storage. Journal events advance and reconcile missions, and an active income objective can research follow-on opportunities after a sale.
- Native feasibility checks use matched Frontier evidence. Hosted ranking excludes Frontier evidence and uses authorized read-only tools after native research. Active research refreshes when the scoped cache expires.
- PR #49 received technical acceptance at source commit `7d2bcd9`. This local playable checkpoint remains an unmerged candidate. Ordinary gameplay acceptance, including the Colonia income objective, remains pending.

## [0.1.0-alpha.11] - 2026-12-05

- **Accounts & Sync:** Connect Frontier from a normal Windows launch and retrieve commander, fleet, market, shipyard, outfitting and carrier snapshots.
- Frontier credentials use Windows DPAPI and are scoped to the verified commander and journal source. Local journals continue to drive gameplay, missions and objectives.
- Correct Windows callback normalization; restore and renew authorization automatically, synchronize supported endpoints, persist scoped snapshots, and show compact service status with one optional Sync now action.
- Owner verified live authentication, token refresh, startup restoration and automatic synchronization. PR #48 integrated; the authenticated audit reached all eight advertised Live GET paths. Historical journal retrieval, community goals, squadron and visited stars remain discovery-only in the playable application. See [capability audit](docs/FRONTIER.md#authenticated-capability-audit).

## [0.1.0-alpha.10] - 2026-12-04

- Objectives, native Ask and PIP share exploration, biology and redemption recommendations. The planner considers every body in the current system, held discoveries across sessions and known station services before docking.
- Optional proactive advice uses the configured gameplay model and Ask budget. The commander reviews material mission changes. Local planning remains available offline from recorded evidence with live-state limitations.

## [0.1.0-alpha.9] - 2026-12-03

- Objectives and native Ask use confirmed regional boundaries, carry eligible exobiology leads across jumps, and account for already analysed species. Sure Value can look for opportunities with session-only opt-in.
- Ask checks native answers first and applies separate budgets for short explanations, ordinary tool reasoning and cross-domain planning. Expanded planning requires permission for each question.
- Model requests use the configured model ID. Ask limits model attempts and tool calls per question and app session and shows reported usage, budget stops and optional token cost estimates.

## [0.1.0-alpha.8] - 2026-12-03

- Objectives and native Ask show journal-based recovery guidance for accepted missions. Commander-approved replacements retain prior verified mission steps under Earlier missions.
- Accepted exploration and exobiology missions show their estimates, verified steps, recorded reward outcomes and elapsed time in Objectives and native Ask.
- Payouts and performance figures use attributable journal evidence. Mission history retains unsuccessful and replaced attempts.

## [0.1.0-alpha.7] - 2026-12-03

- With explicitly enabled V3 storage, accept a survey destination or a local mapping mission from Objectives. The accepted destination, original conditions, and verified steps remain available after travel, search expiration, and restart. Objectives and native Ask display the same committed plan. Manual checklist tasks remain available separately.
- Verified journal arrivals, body scans, maps, and complete organic sampling chains advance eligible tasks. Partial samples and held analysis are reported separately. Mission-specific sale proceeds remain unverified where the journal lacks body-level attribution.
- Added offline V3 initialization, V2 conversion, recovery, latest V2 rollback and retained V3 restoration. Ordinary startup keeps the existing V1 or V2 format. See the V3 storage contract for isolated verification and recovery limits.

## [0.1.0-alpha.6] - 2026-12-02

- Objectives automatically proposes a local mission for an active exploration or exobiology credit goal. It can compare mapping value and distance from system arrival for unmapped planets, guide you through completing a recorded organic sample, or suggest redeeming verified held samples at the Vista Genomics outlet where you just docked. Saved conditions, incomplete measurements and older journal records are visible when they affect a recommendation.
- Objectives also recommends named survey destinations from completed user-initiated Sure Value and Bonus Hunt searches. Recorded and predicted species, estimated base and conditional first-logged rewards, and observation/request freshness remain distinct. Search evidence is limited to 200 rows per search and expires after 30 minutes or scope/origin changes; no new search is started by the planner.
- Native Ask uses the same local planner and evidence with zero model requests for supported active-objective questions. Survey previews are conditional, not persistent accepted missions; travel can retire search evidence. The commander remains in control of every gameplay action.

## [0.1.0-alpha.5] - 2026-12-02

- Galaxy Map uses verified X, Y and Z coordinates for Sol, Shinrarta Dezhra, Colonia, Sagittarius A* and Beagle Point. Landmark distances include height, and Colonia appears once.
- Dashboard shows a fuel meter and low-fuel warning only with current main-ship fuel and capacity evidence. Switching ships, sessions or vehicles cannot turn an old reading into a current measurement. A last-known reading stays labelled, and an explicit zero remains meaningful.
- Hull health stays unknown until measured. Cargo shows capacity alone until a scoped inventory arrives, then shows used and total tonnes. A confirmed zero-capacity hold reads **No cargo racks**.
- Fleet keeps the loadout planner’s module selector scrollable near the bottom of short windows, including while filtering modules.
- On the startup support card, the acknowledgment appears above **I supported**. After the countdown, selecting the checkbox and closing saves the dismissal for future ordinary starts. Settings › About always shows the saved state and offers **Reenable reminder** when dismissed. A failed save keeps the previous state. Both donation links and the original contributor credits remain on the card.

- Objectives can turn an explicit goal into an editable local draft. The compact progress view and native Ask share conditional guidance for supported exploration and exobiology goals, using available journal evidence and existing tools.

- Objectives explains all five measurements with examples and offers **Save and make active**. Players can tick off tasks from the objective’s checklist and review saved conditions, measured progress, a next action and an expandable basic workflow.
- Objectives distinguishes the last game-confirmed balance and shortfall from tracked balance estimates and estimated amounts remaining. The toolbar and local Ask answers use the same balance evidence.
- Ask proposals explain the target and how it is measured before a player accepts it or records a rejection.

- Ask can find saved objectives, preferences and decisions locally by topic, name or record ID, including private notes. Follow-ups use the records shown in the preceding local answer. Local lookups use zero model requests and stay out of provider history.

- Objective storage continues to use V1 on ordinary profiles until an explicit offline conversion verifies V2. Objectives reports storage problems and offers reload guidance. The offline command can recover an interrupted operation or roll back to a verified V1 copy.
- Authorized Ask lookups rank saved objectives and shared notes by exact names and keywords, support stable record IDs, and report ambiguous or missing matches. Native intelligence uses the same retrieval engine for the active objective.

- Ask answers current credit balance and system questions locally, including when no model is configured. It labels last recorded facts when the current value is unconfirmed.
- Ask offers a smaller tool catalog for recognized current cargo sale questions at the start of a conversation. If the tools provide insufficient information, Ask can use the full authorized catalog when you resubmit the question.
- Ask uses focused tools for supported jump-range follow-ups tied to a displayed fleet roster and sale refreshes for unchanged cargo.

- Settings controls external objective and memory sharing for each commander, journal source, and model destination. Ask can retrieve the active objective locally without model setup. Local answers put journal evidence and calculation details under **Usage details**.
- Ask answers recognized fleet questions and ordinal location follow-ups locally with zero model requests. It labels omitted records and last recorded or unknown locations.
- Ask adds expandable **Usage details** with the model, outcome, elapsed time, tool counts and provider-reported tokens for each request and the whole question. It distinguishes zero from unavailable counts.

- **G2-013:** Save commander objectives, progress evidence, preferences and decisions in the local profile. The Objectives page explains each target and shows progress sources with local times. Running travel objectives show unknown progress until a verified arrival in the current session. Ask distinguishes an absent active objective from other lookup outcomes and can propose an objective for local confirmation.

## [0.1.0-alpha.4] - 2026-11-30

Owner-approved source milestone with public distribution deferred. Integrates Phase 02 (PR #25) and Phase 03 (PR #26), including the crowded-ship overflow picker and live native OpenAI Responses text and gameplay tool acceptance. The accepted Phase 03 executable is alpha.3 at `38dbd40`. The DIFF-02 alpha.4 Windows checkpoint awaits owner acceptance. [Checkpoint evidence](docs/GEN2_IMPROVEMENTS.md#diff-02--g2-013-persistent-objectives-and-contextual-memory)

- **G2-009:** Bound Ask context, output, tool rounds, request time, retries and host work. Stop retires pending results, and a failed question preserves completed conversation history. Ask displays provider-reported token usage when available.
- **G2-010:** Add an opt-in OpenAI Responses provider with a dedicated credential, explicit model selection, local conversation state and gameplay function calling. Custom continues to use Chat Completions.

- **G2-007:** Avoid cloning visited-system names and building the full selection list on every Galaxy map frame. Drawing keeps the same travelled systems and only the nearest travel dot needs a selection record.
- **G2-008:** Open Settings and Accounts & sync while journals are loading or when no commander is loaded. Navigation shows confirmed scoopable and non-scoopable stops, unknown classifications and incomplete distance and fuel evidence.
- **G2-034:** Select displaced Galaxy map pins at their drawn positions, use three-axis distances when coordinates are complete and add keyboard panning, named controls and focus indicators.

## [0.1.0-alpha.3] - 2026-11-29

Owner-approved local foundation checkpoint. Includes integrated REC-01C–E and 01D-C/D corrections through PR #23. Owner accepted all eight 01D-D checks on the preceding 0.1.0-alpha.2 executable. Phase 01D-W records targeted verification, deferred gameplay checks and outstanding service approvals.

- **G2-020:** Bound EDSY, Coriolis and SLEF imports, explain malformed or unsupported builds, and require a unique name when saving an imported build.
- **G2-032:** Use the selected payload mass for the thruster limit and travel performance, and show unavailable figures when required inputs are missing.
- **G2-033:** End disconnected desktop requests with a failure outcome, retire outdated search results, and let users cancel and retry ship plots.
- **G2-036:** Show that next-system clipboard actions are unavailable in isolation and keep the ordinary auto-copy preference.
- **G2-028:** Explain empty Bonus Hunt results in terms of available search evidence.

- **G2-026:** Search for construction suppliers around the selected depot's verified system. Clear old results when the depot or search inputs change, and show when coordinates or market data are unavailable.
- **G2-027:** Assign recorded activity to the ship and reporting period at the time of the event. Preserve contributions recorded before the first depot snapshot, distinguish unclassified cargo proceeds, and show recorded cash net alongside the estimate.
- **G2-028:** Keep route search results tied to their inputs, exclude ring probes and repeated maps from mapping totals, and reconcile Vista Genomics sales using species and variant evidence.
- **EXO-01:** Show species scores, footfall evidence, base value and conditional first-logged value separately. The journal evaluator uses only the facts available at each prediction point.
- Restore on-foot gear, credit history, faction observations and commander progress in Ask and MCP. Show which evidence is unknown or incomplete. Faction observations from another commander expose public fields only.
- Restore Ask’s Spansh route calculations and offer route changes for local acceptance or rejection. Proposals expire and are retired when the commander, journal source, conversation or navigation context changes. Preserve Local’s offline tool restrictions.
- Reject malformed model replies and tool arguments with a readable error.
- Accounts & sync shows approval and effective status per service. Saved sharing preferences and locally readable keys carry forward. Eligible services require fresh per-run consent before using live journal data, and Inara profile snapshots require their own consent.
- EDAstro submissions require a current accepting-events list. Replies reporting zero accepted events no longer indicate an active upload connection. EDGalaxyData archive evidence must match the requested body and a production schema. Network archive lookups and all outbound sharing are held for authorization.
- EDSM sync scopes journal events to the configured in-game commander. An optional separate name supports EDSM accounts registered under a different name. EDAstro shows the minimum number of accepted events confirmed by batch replies.

## [0.1.0-alpha.2] - 2026-11-29

Development checkpoint, not a public release. Includes the integrated correction tranches through ENX-043; owner verified permanent profile and credential persistence on the preceding executable. Version-specific build and broader gameplay acceptance remain pending.

- Ordinary Windows launches use `%LOCALAPPDATA%\Praetorium`. Explicit overrides and isolated test profiles remain available. Updater restarts carry the active profile forward. The user guide describes owner-approved migration and rollback.

- Ask and Accounts & sync distinguish missing, locally readable and unreadable API keys. Ask also identifies inactive legacy keys and explains how profiles and model addresses affect which keys are available.

- Show effective EDDN reception in Combat and Accounts & sync. The welcome screen identifies EDDN sharing as a saved preference while uploads are disabled.

- Show a persistent notice when settings cannot be saved. Keep pending changes in memory and let the user retry after restoring write access.

- Restore normal-mode Spansh searches and route planners and configured Ask model providers with isolation, credential binding and HTTPS transport safeguards. Restore Spansh's JSON request headers and clear stale search results when the commander or journal source changes. Identify isolated profiles and hide upload toolbar controls while outbound sync is disabled. [PR #15](https://github.com/Shadowgar/Praetorium/pull/15) records verification and remaining gameplay checks.

- Market and fleet carrier tasks show an error and allow retry if their worker fails or exits early. A new Deals scan can start while a superseded scan finishes.

- Fleet and squadron carrier routes and jump history use verified journal movement for the specific carrier. The desktop and assistant show scheduled destinations and unconfirmed arrivals separately from the last confirmed system.

- Market and assistant quote results distinguish reported open, restricted and unknown carrier docking access. New trade-route destinations, shopping-trip stops and price alerts require carriers reported open to everyone.

- Price alerts use the active commander's system and current watches. Changing commander, location or watch settings discards pending alerts, and overlapping watches share one notification for each commodity and trade direction in a market update.

- Abnormal prices recalculates when the commander system, origin, ship capacity or search settings change. Superseded scans no longer show prices or offer row actions.

- Find commodity refreshes open quote lists and selected market details every 30 seconds. Quote age uses the market report time. Reports without a usable observation timestamp have unknown age and are excluded by age limits.

- Market and station updates now track timestamps and sources separately for station details and commodity listings. Incomplete reports preserve existing listings, and older observations cannot roll back carrier location or docking access.

- Trade routes respect a known zero-credit balance. Market leaves affordability unchecked when the balance is unknown, and Ask can use an explicit hypothetical budget.

- Carrier bank transfers reconcile commander credits with the reported balance, including zero. Transfers without a reported balance continue to use the deposit or withdrawal amount.

## [0.1.0-alpha.1] - Development milestone (verification pending)

First independent Praetorium version; based on the audited Elite Nexus 0.8.2 source lineage. No public release or production update is authorized.

- **Identity:** Praetorium is the new development name. It uses original icons, an independent executable, application ID, profile and MCP transport. Settings shows the Elite Nexus attribution. The optional profile migration copies supported local data while preserving the earlier installations. Production updates and publication remain disabled.

- **Market database:** Report failed writes and incomplete import checkpoints. Compatible older databases upgrade in place. Newer or unreadable databases are preserved for recovery.
- **HUD and cockpit:** Verify the selected installation and file contents before saving or installing. Preserve inherited tone settings and unmanaged files. The controls list shows axis conflicts when filtered to conflicts.
- **Outbound sync:** Retire queued observations at consent, source and commander boundaries. Previous-run queues require fresh observations in the new session. Production uploads remain disabled.

- GPU recovery preserves original launch options and the resolved Gen2 profile. Isolated runs keep speech, network services, MCP and game-file access disabled across restart.
- Gen2 uses its own executable, data directory and MCP identity. Existing Elite Nexus profiles stay separate.
- Public EDDN receive and documented Spansh public reads are available in ordinary runs. Outbound community sync, hosted Ask providers and unapproved service operations remain gated. Inara has separate, revocable consent for current-session profile snapshots.

- **Updates:** EliteNexus-Gen2 checks, downloads and installs are disabled pending approval of Gen2 signing.
  Local Windows and macOS development packages carry the separate Gen2 identity.

- **Journals:** Keep complete records in order when new parts appear and rebuild local views when a journal is replaced.
  Logbook's **All commanders** tab shows the aggregate source. Ask and AI agents can search records attributed to
  the active verified commander. Route-writing tools remain unavailable through AI.
- **Current state:** Reject old or unqualified companion snapshots and clear coordinates after a move when the destination
  address has no position. Folder and commander changes retire pending plans and replies.

- **Ask:** Save credentials for each model service address. Earlier keys need explicit confirmation before use.
  Ask starts a fresh conversation when its model connection, key, commander or journal source changes.
  Ask and AI agents offer current-state tools while historical and route-writing tools are unavailable.
- **Credential storage:** Windows keeps the existing credential when it cannot protect a new key.
