# Frontier Companion API

Praetorium uses Frontier's browser sign-in on Windows. In **Accounts & Sync → Frontier Companion API**, connect after the local journal has identified a commander and a supported galaxy. The registered public client uses the exact redirect URI `praetorium://auth` and requests `auth capi`. The app verifies the account returned by Frontier's token decode endpoint against the journal FID. The profile must also identify the same commander before its fields are shown. Live authorization with Praetorium's registration has been verified by the owner.

Windows registers the URI handler for the current user on **Connect Frontier**. The handler relays the callback to the existing authorization through a same-user named pipe. Pending authorization expires after five minutes. **Disconnect** clears the session, snapshots and saved refresh credential for the selected journal source and commander. Frontier account-level revocation is available through the authorized applications list at Frontier. Praetorium keeps access tokens in memory and uses Windows DPAPI for refresh credentials. The credential file is scoped to the commander, canonical journal directory and galaxy. Praetorium saves newly issued refresh credentials before account verification. Praetorium restores authorization at startup and renews it before the access token expires. On a temporary verification failure, it keeps access disabled and retries with backoff. It uses the pending access token while valid and the saved replacement credential after expiry or restart. Credential operations run in order on a background worker. A confirmed account mismatch, revoked authorization or permission denial clears the scoped credential.

Windows ShellExecute can insert a slash after the callback host. The Windows handler accepts that exact form and removes the slash before validating the original query. The registered redirect stays `praetorium://auth`. The callback process records its latest delivery failure in `%LOCALAPPDATA%/Praetorium-frontier-callback.log` using fixed messages. The running app logs rejected frames without recording the URI, code or state.

## Data and availability

| Capability | Implementation and evidence |
| --- | --- |
| Directory `/` | Reads a fixed list of known GET paths from the authenticated capability directory. A listed path is a provider advertisement. |
| Profile `/profile` | Typed commander identity, credit balance, debt, owned ship count, current ship and fitted module count. |
| Market `/market` | Typed last-docked station identity and commodity prices, stock and demand. |
| Shipyard `/shipyard` | Typed last-docked shipyard and outfitting availability counts. |
| Fleet carrier `/fleetcarrier` | Typed carrier identity, system, balance and fuel when present. An empty response can mean the account has no carrier. |
| Historical journals `/journal` and `/journal/YYYY/MM/DD` | Community references describe dated journal access. The capability directory can report the advertisement. Authenticated dated retrieval succeeded in the capability audit below. The playable application keeps remote retrieval and import disabled. |
| Community goals `/communitygoals`, squadron `/squadron`, visited stars `/visitedstars` | The playable application reports directory advertisements. The capability audit below verified authenticated responses for each endpoint. |

The owner verified browser authorization and callback delivery, account verification, profile and fleet, market, shipyard and outfitting, credential persistence, and a successful manual renewal on the prior alpha.11 build. Fleet carrier returned no data for the tested account. The playable application only reports directory advertisements for historical journals, community goals, squadron and visited stars. Actual access for the tested Live account is recorded below.

Accounts & Sync restores and synchronizes Frontier automatically. Initial synchronization requests each implemented category. Later synchronization refreshes commander and carrier data by age and station data when docking or while the current station data ages. **Sync now** queues an immediate update subject to the same cooldown and provider backoff. Requests use a five-second connection timeout, a twelve-second per-request deadline, a 4 MiB response limit and no redirects. Authorization recovery uses exponential backoff capped at five minutes, subject to a longer provider retry delay.

Snapshot cache files use Windows DPAPI and the same commander, canonical journal source and galaxy scope as the credential. Restored observations retain retrieval time, provider timestamp where supplied, and confirmed empty results. Fleet, Market, Engineering and Carrier display supplemental summaries. The local journal remains authoritative for gameplay, alerts, missions and objectives. The Local Ask commander tool can read allowlisted fleet and equipment counts and timestamped, matched station or carrier summaries. Hosted Ask providers and MCP receive no Frontier evidence.


The implementation follows Frontier's public-client instructions and independently implements the behavior evidenced by EDMarketConnector. EDMarketConnector is GPL-2.0-or-later and Praetorium is GPL-3.0-or-later. This change incorporates no EDMarketConnector code or assets. SHA-256, OS randomness, constant-time comparisons, zeroization, HTTP date parsing and registry access use dependency versions already in the lockfile. [Frontier OAuth documentation](https://hosting.zaonce.net/docs/oauth2/instructions.html) · [EDMarketConnector authentication and CAPI](https://github.com/EDCD/EDMarketConnector/blob/main/companion.py) · [EDMarketConnector license](https://github.com/EDCD/EDMarketConnector/blob/main/LICENSE) · [EDCD CAPI endpoint notes](https://github.com/EDCD/FDevIDs/blob/master/Frontier%20API/FrontierDevelopments-CAPI-endpoints.md)

## Authenticated capability audit

The probe reused the saved Live authorization from alpha.11 at `56ea19e`. It held the ordinary profile lock while Praetorium was closed, verified the renewed account against the configured local journal, and saved the rotated refresh credential through the existing DPAPI store. It used Praetorium's HTTP client with a one-minute interval between CAPI requests and bounded response reads. It kept response bodies in memory and recorded only HTTP outcomes and allowlisted schema fields. Dynamic map keys, raw response values and account identifiers were excluded.

| Endpoint | Authenticated result | Already used | Additional data observed |
| --- | --- | --- | --- |
| Directory `/` | HTTP 200. Eight advertised GET paths, with no additional GET paths in this reply. | Fixed GET capability matching and diagnostic status. | Link relations and provider descriptions. |
| Profile `/profile` | HTTP 200, populated JSON. | Commander match, credits and debt, owned ship count, active ship and matched fitted-module count. | Rank and entitlement groups, last recorded system and station services, owned-ship locations and valuations, condition and flight-support fields, detailed module state and engineering, vehicle bays, on-foot loadout, and squadron summary. Some schema groups were redacted by the allowlist. |
| Market `/market` | HTTP 200, populated JSON. | Station binding and name, commodity name, buy/sell prices, stock and demand. | Commodity IDs and localized names, legality, mean price, demand and stock brackets, status flags, station type, economies, services, and import/export/prohibition lists. |
| Shipyard `/shipyard` | HTTP 200, populated JSON. | Station binding and name, ship and module availability counts. | Ship IDs, names, base values and catalogue references, unavailable ship listings, module IDs, categories, costs, stock, engineering recipe names and levels, and station services and economies. |
| Fleet carrier `/fleetcarrier` | HTTP 204, confirmed empty for the tested account. | Empty status. The parser also supports the callsign, system, balance and fuel when present. | No live carrier payload was available for field verification. |
| Current journal `/journal` | HTTP 204, empty for the current UTC date. | Local journal ingestion. | No remote records in this response. |
| Dated journal `/journal/2026/12/04` | HTTP 200. 915 line-delimited JSON objects and zero unparsed lines. | Local journal ingestion. | Observed fields included event time and type, game version, ship, balance, system and station, market ID, and docked state. |
| Older journal `/journal/2026/11/27` | HTTP 200. 417 line-delimited JSON objects and zero unparsed lines. | Local journal ingestion. | Same categories as the recent sample. The audited source had no known gameplay date at least 30 days old. |
| Community goals `/communitygoals` | HTTP 200 with empty JSON (2 bytes). | Directory advertisement. | No goal or contribution fields in this response. |
| Squadron `/squadron` | HTTP 200, populated JSON (378,797 bytes). | Directory advertisement. | Squadron metadata, admission setting, faction and power affiliations, home system, roster and bank groups, and carrier-related access, location, finance, fuel, capacity, cargo, locker, orders, jumps and service/crew data. Roster identities and other player values were excluded from the audit record. |
| Visited stars `/visitedstars` | HTTP 200. ZIP signature and three entries from the end-of-central-directory record (10,483 bytes). | Directory advertisement. | The provider returned an archive. No entries were extracted or interpreted. |

The audit ran on 2026-12-05 UTC. Both dated samples confirmed access, including eight days back. This is a lower bound for the tested account, with no established retention cutoff. HTTP 204 for the current day is an empty result under the documented contract. It does not establish that history was purged. No request returned a permission denial, partial content, redirect, archive-generation delay, or rate-limit response. These results apply to this Live commander and registration. Legacy, carrier-owning profiles, an active community goal and older known gameplay dates still lack sample evidence. The schema inventory is grouped by useful fields. Unlisted keys and archive internals remain uncharacterized. [EDCD endpoint and response reference](https://github.com/EDCD/FDevIDs/blob/master/Frontier%20API/FrontierDevelopments-CAPI-endpoints.md)

### Integration priorities

1. Extend existing Market and Engineering queries with matched station and ship evidence. Use station services, stock and availability for feasibility and use price age in net-income comparisons. Use fleet locations, module state and engineering grades for build readiness. This supports the next Core research and evidence packages and existing **ENG-01?05**, **TRD-01?05** and **G2-022** requirements. Journal and existing market sources remain authoritative within their respective freshness and identity rules.
2. Assess dated journals as an explicit historical recovery source. Use existing journal reconciliation and objective evidence boundaries to deduplicate overlap. Treat HTTP 206 as partial and distinguish confirmed absence, sampled coverage and unknown retention. Historical observations must stay out of live alerts and mission progression. This supports Core mission recovery and existing **EXP-01/02** and **XEN-02** requirements.
3. Keep optional domains behind verified data and separate permissions decisions. A populated goal response is needed before using it for opportunity ranking. Squadron carrier logistics may inform **TRD-06/07**, while roster and bank data warrant strict local minimization. **STR-14** remains deferred. Visited stars could supplement **EXP-03?08** and **EXO-03?06** with prior-visit evidence after the archive format and coverage are verified. Absence from a cache provides no first-discovery guarantee. These links identify existing requirements that could use the evidence. The audit establishes no specialist acceptance or change in sequencing.


## Scoped owner acceptance and remaining checks on Windows

PR #48 integrated at `c33805c`; the alpha.11 executable at `56ea19e` was accepted for automatic startup restoration, synchronization and compact Accounts & Sync. The later `dfc7218` audit commit is documentation only. The audit verifies endpoint access, not implementation of every payload. Remaining ordinary gameplay observations include docking-triggered/long-running renewal and live disconnect/cancel. Advanced diagnostics in this executable still label the newly audited optional capabilities as advertised/access unverified; distinguish UI implementation status from actual audited access. The following reference checklist is not a requirement to repeat already accepted checks.

1. Start the ordinary playable executable and let Praetorium load the active commander from its configured journal folder. Open **Accounts & Sync** from the toolbar, then find **Frontier Companion API**.
2. Select **Connect Frontier**. Sign in on Frontier's website and allow the browser to open the Praetorium link. Verify **Connected** in the same running app and expand **Commander profile and fleet** to check that the profile matches the active commander.
3. Close and reopen Praetorium normally. Confirm Frontier restores its connection and synchronizes without opening the browser. Verify the last sync time advances and the category statuses reflect the outcomes.
4. Check Market, Engineering, Fleet and Carrier after a sync. Record unavailable or empty categories separately. Expand **Advanced diagnostics** to check advertised capabilities and consult the audit table for actual access evidence.
5. Dock at a different station and verify the station data refreshes within the request limits. Use **Sync now** once to confirm it respects the same limits. Compare the Frontier readings with the journal-derived balance and station, and verify the local mission history remains authoritative.
6. Select **Disconnect** and confirm the snapshots clear and the state persists after restarting. Start another sign-in and cancel in Praetorium before returning from the browser. Confirm the cancelled attempt leaves Frontier disconnected.

## External integration readiness

| Provider | Current evidence |
| --- | --- |
| EDDN | Reception is implemented and previously observed operating in the desktop app. The detailed Combat/relay acceptance remains open. Outbound sharing is separately gated. |
| Spansh | HTTPS client and route tools are implemented and enabled for ordinary use. Prior smoke and representative route evidence exist. Desktop coverage varies by planner. |
| EDSM | Transport, commander matching and credential handling are implemented. Live access and upload acceptance are held for separate authorization. |
| EDAstro | Filtered outbound transport and event allowlist handling are implemented. Upload remains permission-blocked and awaits provider-field and response validation. |
| Inara | Credential handling and upload transport are implemented. Application allowlisting and separate owner authorization are still required for a live check. |

Evidence comes from the current code paths and the recorded REC-01C and REC-01E results. This assignment did not exercise those providers. Local journal and objective workflows operate without them. [REC-01C service matrix](GEN2_IMPROVEMENTS.md#rec-01c--community-service-recovery) · [REC-01E closeout](GEN2_IMPROVEMENTS.md#rec-01e--recovery-closeout)
