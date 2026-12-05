# Frontier Companion API

Praetorium uses Frontier's browser sign-in on Windows. In **Accounts & Sync → Frontier Companion API**, connect after the local journal has identified a commander and a supported galaxy. The registered public client uses the exact redirect URI `praetorium://auth` and requests `auth capi`. The app verifies the account returned by Frontier's token decode endpoint against the journal FID. The profile must also identify the same commander before its fields are shown. Authorization with Praetorium's registration still requires owner verification.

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
| Historical journals `/journal` and `/journal/YYYY/MM/DD` | Community references describe dated journal access. The capability directory can report the advertisement. Availability and permissions for Praetorium are unverified. Remote journal retrieval and import are disabled pending that evidence. |
| Community goals `/communitygoals`, squadron `/squadron`, visited stars `/visitedstars` | Discovery only. Endpoint contracts or access under this registration require verification before retrieving these payloads. |

The owner verified browser authorization and callback delivery, account verification, profile and fleet, market, shipyard and outfitting, credential persistence, and a successful manual renewal on the prior alpha.11 build. Fleet carrier returned no data for the tested account. Historical journals, community goals, squadron and visited stars remain discovery-only. Their advertisement says nothing about successful access or further registration requirements. Those requirements still need provider or authenticated evidence before any retrieval is implemented.

Accounts & Sync restores and synchronizes Frontier automatically. Initial synchronization requests each implemented category. Later synchronization refreshes commander and carrier data by age and station data when docking or while the current station data ages. **Sync now** queues an immediate update subject to the same cooldown and provider backoff. Requests use a five-second connection timeout, a twelve-second per-request deadline, a 4 MiB response limit and no redirects. Authorization recovery uses exponential backoff capped at five minutes, subject to a longer provider retry delay.

Snapshot cache files use Windows DPAPI and the same commander, canonical journal source and galaxy scope as the credential. Restored observations retain retrieval time, provider timestamp where supplied, and confirmed empty results. Fleet, Market, Engineering and Carrier display supplemental summaries. The local journal remains authoritative for gameplay, alerts, missions and objectives. The Local Ask commander tool can read allowlisted fleet and equipment counts and timestamped, matched station or carrier summaries. Hosted Ask providers and MCP receive no Frontier evidence.


The implementation follows Frontier's public-client instructions and independently implements the behavior evidenced by EDMarketConnector. EDMarketConnector is GPL-2.0-or-later and Praetorium is GPL-3.0-or-later. This change incorporates no EDMarketConnector code or assets. SHA-256, OS randomness, constant-time comparisons, zeroization, HTTP date parsing and registry access use dependency versions already in the lockfile. [Frontier OAuth documentation](https://hosting.zaonce.net/docs/oauth2/instructions.html) · [EDMarketConnector authentication and CAPI](https://github.com/EDCD/EDMarketConnector/blob/main/companion.py) · [EDMarketConnector license](https://github.com/EDCD/EDMarketConnector/blob/main/LICENSE) · [EDCD CAPI endpoint notes](https://github.com/EDCD/FDevIDs/blob/master/Frontier%20API/FrontierDevelopments-CAPI-endpoints.md)

## Owner acceptance on Windows

1. Start the ordinary playable executable and let Praetorium load the active commander from its configured journal folder. Open **Accounts & Sync** from the toolbar, then find **Frontier Companion API**.
2. Select **Connect Frontier**. Sign in on Frontier's website and allow the browser to open the Praetorium link. Verify **Connected** in the same running app and expand **Commander profile and fleet** to check that the profile matches the active commander.
3. Close and reopen Praetorium normally. Confirm Frontier restores its connection and synchronizes without opening the browser. Verify the last sync time advances and the category statuses reflect the outcomes.
4. Check Market, Engineering, Fleet and Carrier after a sync. Record unavailable or empty categories separately. Expand **Advanced diagnostics** to check advertised capabilities without treating them as verified endpoint access.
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
