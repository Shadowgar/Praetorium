# Frontier Companion API

Praetorium uses Frontier's browser sign-in on Windows. In **Accounts & Sync → Frontier Companion API**, connect after the local journal has identified a commander and a supported galaxy. The registered public client uses the exact redirect URI `praetorium://auth` and requests `auth capi`. The app verifies the account returned by Frontier's token decode endpoint against the journal FID. The profile must also identify the same commander before its fields are shown. Authorization with Praetorium's registration still requires owner verification.

Windows registers the URI handler for the current user on **Connect Frontier**. The handler relays the callback to the existing authorization through a same-user named pipe. Pending authorization expires after five minutes. **Disconnect** clears the session, snapshots and saved refresh credential for the selected journal source and commander. Frontier account-level revocation is available through the authorized applications list at Frontier. Praetorium keeps access tokens in memory and uses Windows DPAPI for refresh credentials. The credential file is scoped to the commander, canonical journal directory and galaxy. Praetorium saves newly issued refresh credentials before account verification. A temporary verification failure leaves access disabled. Select **Retry verification** to retry with the pending access token. After that token expires or the app restarts, Praetorium uses the saved replacement refresh credential and verifies the account before retrieving snapshots. Credential operations run in order on a background worker. A confirmed account mismatch, revoked authorization or permission denial clears the scoped credential.

Windows ShellExecute can insert a slash after the callback host. The Windows handler accepts that exact form and removes the slash before validating the original query. The registered redirect stays `praetorium://auth`. The callback process records its latest delivery failure in `%LOCALAPPDATA%/Praetorium-frontier-callback.log` using fixed messages. The running app logs rejected frames without recording the URI, code or state.

## Data and availability

| Capability | Implementation and evidence |
| --- | --- |
| Directory `/` | Reads a fixed list of known GET paths from the authenticated capability directory. A listed path is a provider advertisement. |
| Profile `/profile` | Typed commander identity, credit balance, debt, owned ship count, current ship and fitted module count. |
| Market `/market` | Typed last-docked station identity and commodity prices, stock and demand. |
| Shipyard `/shipyard` | Typed last-docked shipyard and outfitting availability counts. |
| Fleet carrier `/fleetcarrier` | Typed carrier identity, system, balance and fuel when present. An empty response can mean the account has no carrier. |
| Historical journals `/journal` and `/journal/YYYY/MM/DD` | Community references describe dated journal access. The capability directory can report the advertisement. Availability and permissions for Praetorium are unverified. Remote journal retrieval and import are disabled pending that evidence. |
| Community goals `/communitygoals`, squadron `/squadron`, visited stars `/visitedstars` | Discovery only. Endpoint contracts or access under this registration require verification before retrieving these payloads. |

The first five rows have local implementation and synthetic coverage. Live and Legacy use distinct hosts based on the local Elite journal's game version. Unknown versions and unverified commander IDs keep Frontier inactive. An authorization failure, a permission denial, an unavailable endpoint, a partial reply and absent data each have their own status. After sign-in the service retrieves the profile when its cooldown permits. Further retrievals and refreshes are driven by user actions. The endpoint cache applies one-minute minimum intervals for profile, market and shipyard and fifteen minutes for fleet carrier and capability discovery. Requests have a five-second connection timeout, a twelve-second per-request deadline, a 4 MiB snapshot body limit, no redirects and no automatic HTTP retries. Provider backoff applies across endpoints.

Fleet, Market and Carrier display relevant Frontier snapshots when available. Accounts displays connection status and the last successful retrieval. Snapshot labels distinguish journal agreement, conflict, stale evidence and unknown data age. Retrieval time and the provider's `Last-Modified` header are shown separately. Market and shipyard agreement refers to station identity. Carrier agreement refers to the callsign. The local journal continues to drive current gameplay, balance history, alerts, objectives and missions. Frontier snapshots live in a read-only cache scoped to the active commander and journal generation, with no path into journal replay or event ingestion. The Local Ask commander tool can receive allowlisted fleet and fitted module counts with their source and observation time. Hosted Ask providers and MCP receive no Frontier evidence. Provider account details, raw responses and credentials stay out of tool results.

The implementation follows Frontier's public-client instructions and independently implements the behavior evidenced by EDMarketConnector. EDMarketConnector is GPL-2.0-or-later and Praetorium is GPL-3.0-or-later. This change incorporates no EDMarketConnector code or assets. SHA-256, OS randomness, constant-time comparisons, zeroization, HTTP date parsing and registry access use dependency versions already in the lockfile. [Frontier OAuth documentation](https://hosting.zaonce.net/docs/oauth2/instructions.html) · [EDMarketConnector authentication and CAPI](https://github.com/EDCD/EDMarketConnector/blob/main/companion.py) · [EDMarketConnector license](https://github.com/EDCD/EDMarketConnector/blob/main/LICENSE) · [EDCD CAPI endpoint notes](https://github.com/EDCD/FDevIDs/blob/master/Frontier%20API/FrontierDevelopments-CAPI-endpoints.md)

## Owner acceptance on Windows

1. Start the ordinary playable executable and let Praetorium load the active commander from its configured journal folder. Open **Accounts & Sync** from the toolbar, then find **Frontier Companion API**.
2. Select **Connect Frontier**. Sign in on Frontier's website and allow the browser to open the Praetorium link. Verify **Connected** in the same running app and expand **Commander profile and fleet** to check that the profile matches the active commander.
3. Select **Refresh authorization** and confirm the connection returns to **Connected**. Close and reopen Praetorium normally. Verify **Refresh required** appears, then refresh again to confirm the credential persisted. If Frontier reports a temporary verification failure, use **Retry verification**.
4. Retrieve **Endpoint directory**, **Last docked market**, **Last docked shipyard and outfitting**, and **Fleet carrier** separately. Record data, no data, permission denial or endpoint unavailability for each. A station with market, shipyard and outfitting services is useful for the station checks. Record whether the directory advertises journals and community goals. Their retrieval remains unverified.
5. Compare the Frontier snapshots with the journal-derived balance and station. Check the provenance and freshness labels and confirm the dashboard, missions and history still follow the local journal. An immediate repeat request should respect the displayed cooldown.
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
