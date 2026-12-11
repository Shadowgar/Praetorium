# Accounts source items

These spans pin the alpha.14 interface at `fe76f6efac9a2bb06d1cc9a853518498a0929fdc`. Entries list literal labels, choices, messages and selected binding expressions. A source line with a formatter or generated row includes its underlying data, conditions, default state and available actions. The linked full span governs each item and captures dynamic values and branches that do not have a literal label. Short excerpts omit source formatting.

For each item, apply the destination row in the [mandatory UI parity register](../UI_PARITY_REGISTER.md). The same-page region and checks in that row apply to each linked span. Preserve original trigger/visibility and keyboard/pointer access. Runtime parity evidence is pending DESIGN-02.

## EDDN, EDAstro, EDGalaxyData, EDSM, Inara, consent, keys and status

[pages/accounts.rs, lines 1–338](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/accounts.rs#L1-L338)

### upload_state

[Source lines 38–63](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/accounts.rs#L38-L63)

- L40 · Waiting for a commander — `g.content(|ui| { badge(ui, "Waiting for a commander", pal::GRAY); });`
- L45 · Isolated
- L46 · Unavailable for a replay or screenshot run
- L47 · Awaiting Praetorium owner approval
- L48 · Awaiting application approval from Inara
- L49 · Disabled
- L50 · Enter your EDSM commander name
- L51 · Missing API key
- L52 · API key unreadable. Replace or remove the stored key.
- L53 · Awaiting your consent for this run
- L54 · Paused
- L55 · Ready. Waiting for eligible live game activity.
- L56 · Connecting to verify the Inara key
- L57 · Active
- L58 · Failed. Review the service message below.
- L60 · `g.content(|ui| { badge(ui, label, color); });`

### sharing_consent

[Source lines 64–73](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/accounts.rs#L64-L73)

- L67 · Allow sharing for this run · Applies to eligible live events from the current journal source. Switch off to discard pending uploads. — `g.switch(consent, "Allow sharing for this run", "Applies to eligible live events from the current journal source. Switch off to discard pending uploads.")`

### status_row

[Source lines 74–110](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/accounts.rs#L74-L110)

- L82 · At least {} accepted
- L84 · {} sent
- L86 · `badge(ui, &sent, pal::GOOD);`
- L88 · {} queued — `badge(ui, &format!("{} queued", s.queued), pal::CYAN);`
- L91 · {} failed — `badge(ui, &format!("{} failed", s.failed), pal::BAD);`
- L94 · Last accepted {} — `ui.label(RichText::new(format!("Last accepted {}", ago(t))).size(size::FOOTNOTE).color(pal::DIM));`
- L98 · {} Paused: {p} — `ui.add(egui::Label::new(RichText::new(format!("{} Paused: {p}", icon::PAUSE_CIRCLE)).size(size::FOOTNOTE).color(pal::WARN)).wrap());`
- L103 · Earlier{when}, since recovered: {e} · {e}{when}
- L104 · `ui.add(egui::Label::new(RichText::new(text).size(size::FOOTNOTE).color(col)).wrap());`

### key_row

[Source lines 111–139](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/accounts.rs#L111-L139)

- L114 · API key — `g.row("API key", &detail, |ui| {`
- L116 · Remove — `if !stored.is_empty() && widgets::button(ui, "Remove").clicked() {`
- L120 · Save — `let save = ui.add_enabled_ui(!input.trim().is_empty(), |ui| widgets::button(ui, "Save")).inner;`
- L121 · Paste a new key to replace it — `let field = ui.add(egui::TextEdit::singleline(input).password(true).hint_text(if stored.is_empty() { hint } else { "Paste a new key to replace it" }).desired_width(200.0…`
- L135 · `g.content(|ui| footnote(ui, message));`

### link_row

[Source lines 140–150](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/accounts.rs#L140-L150)

- L143 · {text} — external links are disabled in isolated mode. — `footnote(ui, &format!("{text} — external links are disabled in isolated mode."));`
- L145 · {text} {} — `ui.hyperlink_to(format!("{text} {}", icon::ARROW_SQUARE_OUT), url);`

### show

[Source lines 151–338](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/accounts.rs#L151-L338)

- L154 · Isolated mode: service traffic and external links are disabled. Settings are saved to the test profile. The default test profile is temporary, and an explicitly configured PRAETORIUM_HOME c… — `footnote(ui, "Isolated mode: service traffic and external links are disabled. Settings are saved to the test profile. The default test profile is temporary, and an expli…`
- L156 · Preferences and API keys belong to this app profile. New keys are {}. Sharing requires approval for the service and your consent for this run. — `footnote(ui, &format!("Preferences and API keys belong to this app profile. New keys are {}. Sharing requires approval for the service and your consent for this run.", s…`
- L158 · You can save account names, keys and sharing preferences now. Load a commander to change market reception or access live sharing and connection checks. — `footnote(ui, "You can save account names, keys and sharing preferences now. Load a commander to change market reception or access live sharing and connection checks.");`
- L171 · EDDN · Elite Dangerous Data Network — `ui.collapsing("EDDN · Elite Dangerous Data Network", |ui| {`
- L172 · `group(ui, |g| {`
- L174 · Receive the live market feed · Every commander's station data, in real time. — `changed |= g.switch(&mut acc.eddn_listen, "Receive the live market feed", "Every commander's station data, in real time.");`
- L175 · `g.content(|ui| footnote(ui, status.eddn_reception.label()));`
- L182 · `changed |= g.switch(`
- L184 · Prefer to share market and exploration data
- L185 · Includes station prices and services, system and body scans and routes. EDDN receives your commander name as the uploader identifier and publishes a gateway-hashed identifier to listeners.
- L188 · `changed |= g.switch(`
- L190 · Pause sharing
- L191 · Send nothing until you resume (also in the toolbar). What happens while paused is dropped, not sent later. Prices are only sent when you undock, so pausing while docked keeps a market you j…
- L194 · Test mode · Use EDDN test schemas. Prerelease builds and game beta data also use test schemas. — `if g.switch(&mut acc.eddn_test_mode, "Test mode", "Use EDDN test schemas. Prerelease builds and game beta data also use test schemas.") {`
- L202 · EDAstro — `ui.collapsing("EDAstro", |ui| {`
- L203 · `group(ui, |g| {`
- L204 · Prefer to share with EDAstro · Carrier jumps and stats, station docking and organic scans requested by EDAstro. No key needed. — `changed |= g.switch(&mut acc.edastro_enabled, "Prefer to share with EDAstro", "Carrier jumps and stats, station docking and organic scans requested by EDAstro. No key ne…`
- L206 · Pause sharing · Send nothing until you resume (also in the toolbar). What happens while paused is dropped, not sent later. — `changed |= g.switch(&mut acc.edastro_paused, "Pause sharing", "Send nothing until you resume (also in the toolbar). What happens while paused is dropped, not sent later.…`
- L212 · EDGalaxyData — `ui.collapsing("EDGalaxyData", |ui| {`
- L213 · `footnote(ui, crate::ai_tools::archive_status(crate::launch::isolated()));`
- L217 · EDSM · flight log and star map — `ui.collapsing("EDSM · flight log and star map", |ui| {`
- L218 · `group(ui, |g| {`
- L219 · Prefer to sync my journal to EDSM · Shares supported live journal events and their current game context with your EDSM account. — `changed |= g.switch(&mut acc.edsm_enabled, "Prefer to sync my journal to EDSM", "Shares supported live journal events and their current game context with your EDSM accou…`
- L221 · `changed |= g.switch(`
- L223 · Pause sync
- L224 · Send nothing until you resume (also in the toolbar). What happens while paused is dropped, not sent later, so your EDSM flight log has a gap for that time.
- L227 · EDSM account name — `g.row("EDSM account name", "", |ui| {`
- L233 · In-game commander name · Leave blank if it matches your EDSM account name. — `g.row("In-game commander name", "Leave blank if it matches your EDSM account name.", |ui| {`
- L240 · EDSM API key
- L244 · Get your EDSM API key · https://www.edsm.net/en/settings/api
- L249 · Inara · commander profile — `ui.collapsing("Inara · commander profile", |ui| {`
- L250 · `group(ui, |g| {`
- L251 · Prefer to sync my live activity to Inara · When authorized, sends supported commander and activity events as they occur. — `changed |= g.switch(&mut acc.inara_enabled, "Prefer to sync my live activity to Inara", "When authorized, sends supported commander and activity events as they occur.");`
- L257 · `if g.switch(`
- L259 · Pause sync
- L260 · Pauses live synchronization and key checks. Resume and give fresh snapshot consent to share the current profile.
- L266 · Inara API key
- L274 · `changed |= g.switch(`
- L276 · Allow a current-session profile snapshot
- L277 · At startup, enablement or resume, Inara can receive credits, ranks, reputation, ship and loadout, materials, cargo and location from the verified current game session. Some entries can pred…
- L282 · Turn off sync or remove your key to withdraw authorization. Revoke the key at Inara to stop its reuse. Replacing it requires fresh snapshot consent. — `g.content(|ui| footnote(ui, "Turn off sync or remove your key to withdraw authorization. Revoke the key at Inara to stop its reuse. Replacing it requires fresh snapshot…`
- L283 · Get your Inara API key · https://inara.cz/elite/cmdr-settings-api/
- L293 · {} Connected as CMDR {} — `ui.label(RichText::new(format!("{} Connected as CMDR {}", icon::CHECK_CIRCLE, a.name)).color(pal::GOOD));`
- L295 · View your Inara profile {} — `ui.hyperlink_to(format!("View your Inara profile {}", icon::ARROW_SQUARE_OUT), url);`
- L299 · `ui.spinner();`
- L300 · Checking the key with Inara… — `ui.label(RichText::new("Checking the key with Inara…").color(pal::DIM));`
- L303 · Not confirmed yet: sync is paused · Not confirmed yet — `ui.label(RichText::new(if paused { "Not confirmed yet: sync is paused" } else { "Not confirmed yet" }).color(pal::DIM));`
- L308 · Check again · Asks Inara who this key belongs to (counts towards its limit of about 2 requests a minute) — `&& widgets::button(ui, "Check again").on_hover_text("Asks Inara who this key belongs to (counts towards its limit of about 2 requests a minute)").clicked()`
- L316 · no access allowed
- L320 · `egui::Label::new(`
- L322 · {} Inara answered \"no access allowed\": it is not accepting requests from this application identity.
- L329 · Contact Inara {} · https://inara.cz/elite/cmdr/1/ — `ui.hyperlink_to(format!("Contact Inara {}", icon::ARROW_SQUARE_OUT), "https://inara.cz/elite/cmdr/1/");`

## Dedicated Frontier account and record renderers

[frontier/ui.rs, lines 1–273](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/frontier/ui.rs#L1-L273)

### show_accounts

[Source lines 10–99](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/frontier/ui.rs#L10-L99)

- L10 · `pub(crate) fn show_accounts(`
- L17 · Frontier
- L19 · `widgets::group(ui, |group| {`
- L22 · `ui.strong(if self.session.is_some() {`
- L23 · Connected
- L30 · `ui.label(&scope.commander);`
- L33 · `ui.label(if self.busy() {`
- L34 · Synchronizing
- L36 · Automatic sync on
- L42 · Last sync {} — `widgets::footnote(ui, &format!("Last sync {}", local_time(at)));`
- L46 · Sync details — `ui.collapsing("Sync details", |ui| {`
- L48 · `ui.label(issue.label());`
- L51 · The saved snapshot cache could not be read or written. — `ui.label("The saved snapshot cache could not be read or written.");`
- L67 · `&& widgets::button(ui, if self.auth_issue.is_some() {`
- L68 · Reconnect
- L70 · Connect Frontier
- L77 · Sync now — `&& ui.add_enabled_ui(!self.busy(), |ui| widgets::button(ui, "Sync now")).inner.clicked()`
- L82 · Authorization required in your browser
- L84 · Cancel — `&& widgets::button(ui, "Cancel").clicked()`
- L89 · Disconnect — `&& widgets::button(ui, "Disconnect").clicked()`

### show_records

[Source lines 100–136](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/frontier/ui.rs#L100-L136)

- L103 · Connect a verified commander to see Frontier snapshots. — `group.content(|ui| widgets::footnote(ui, "Connect a verified commander to see Frontier snapshots."));`
- L109 · Frontier snapshots supplement the local journal. — `widgets::footnote(ui, "Frontier snapshots supplement the local journal.");`
- L111 · Showing last known records. Frontier is not currently connected. — `widgets::footnote(ui, "Showing last known records. Frontier is not currently connected.");`
- L117 · `ui.collapsing(endpoint.label(), |ui| {`
- L119 · Waiting for the first sync. — `widgets::footnote(ui, "Waiting for the first sync.");`
- L123 · `widgets::footnote(ui, issue.label());`
- L128 · Last checked {} — `widgets::footnote(ui, &format!("Last checked {}", local_time(at)));`

### show_snapshot

[Source lines 137–221](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/frontier/ui.rs#L137-L221)

- L138 · {} / Retrieved {} — `widgets::footnote(ui, &format!("{} / Retrieved {}", obs.assess(endpoint, local, now).label(), local_time(obs.received)));`
- L140 · Provider updated {} — `widgets::footnote(ui, &format!("Provider updated {}", local_time(at)));`
- L144 · Advertised endpoints — `ui.collapsing("Advertised endpoints", |ui| {`
- L145 · frontier-directory
- L147 · /profile · Profile · /market · Market · /shipyard · Shipyard and outfitting
- L148 · /fleetcarrier · Fleet carrier · /journal · Historical journals
- L149 · /communitygoals · Community goals · /squadron · Squadron · /visitedstars · Visited stars
- L151 · Advertised · Not advertised — `widgets::kv(ui, name, if directory.advertises(path) { "Advertised" } else { "Not advertised" });`
- L157 · frontier-commander
- L158 · Commander — `widgets::kv(ui, "Commander", profile.commander_name());`
- L159 · Credit balance — `widgets::kv(ui, "Credit balance", credits(profile.credits()));`
- L160 · Debt — `widgets::kv(ui, "Debt", credits(profile.debt()));`
- L161 · Owned ships — `widgets::kv(ui, "Owned ships", count(profile.fleet_size()));`
- L162 · Current ship · Unavailable — `widgets::kv(ui, "Current ship", profile.ship.as_ref().and_then(|ship| ship.name()).unwrap_or("Unavailable"));`
- L165 · Current ship loadout — `ui.collapsing("Current ship loadout", |ui| show_loadout(ui, ship));`
- L168 · Owned ships — `ui.collapsing("Owned ships", |ui| {`
- L171 · Unknown ship
- L172 · {title} #{id}
- L173 · `ui.collapsing(title, |ui| show_loadout(ui, ship));`
- L180 · Station — `copyable_name(ui, "Station", market.name.as_deref());`
- L182 · Commodities ({}) — `ui.collapsing(format!("Commodities ({})", items.len()), |ui| {`
- L183 · frontier-commodities — `widgets::table(ui, "frontier-commodities", |table| {`
- L187 · `.column(widgets::flex_column(80.0))`
- L189 · `.header(24.0, |mut header| {`
- L190 · Commodity · Buy · Sell · Stock · Demand
- L191 · `header.col(|ui| widgets::th(ui, heading));`
- L195 · Unknown — `row.col(|ui| { ui.label(item.name.as_deref().unwrap_or("Unknown")); });`
- L197 · `row.col(|ui| { ui.with_layout(Layout::right_to_left(Align::Center), |ui| ui.label(value)); });`
- L203 · Commodity list unavailable. — `widgets::footnote(ui, "Commodity list unavailable.");`
- L207 · Station — `copyable_name(ui, "Station", yard.name.as_deref());`
- L208 · Ships for sale
- L209 · Modules for sale
- L212 · Callsign — `copyable_name(ui, "Callsign", carrier.callsign());`
- L213 · System — `copyable_name(ui, "System", carrier.current_star_system.as_deref());`
- L214 · frontier-carrier
- L215 · Carrier bank — `widgets::kv(ui, "Carrier bank", credits(carrier.balance));`
- L216 · Tritium reserve · Unavailable — `widgets::kv(ui, "Tritium reserve", carrier.fuel.map_or_else(|| "Unavailable".into(), |fuel| format!("{} t", count(Some(fuel)))));`

### show_loadout

[Source lines 222–235](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/frontier/ui.rs#L222-L235)

- L225 · frontier-loadout
- L227 · `widgets::kv(ui, slot, module);`
- L231 · No fitted modules listed. — `Some(_) => widgets::footnote(ui, "No fitted modules listed."),`
- L232 · Loadout unavailable. — `None => widgets::footnote(ui, "Loadout unavailable."),`

### listings

[Source lines 236–249](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/frontier/ui.rs#L236-L249)

- L239 · {label} ({size}) — `ui.collapsing(format!("{label} ({size})"), |ui| {`
- L241 · `ui.label(name);`
- L245 · {label}: none listed. — `Some(_) => widgets::footnote(ui, &format!("{label}: none listed.")),`
- L246 · {label}: unavailable. — `None => widgets::footnote(ui, &format!("{label}: unavailable.")),`

### copyable_name

[Source lines 250–260](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/frontier/ui.rs#L250-L260)

- L250 · `fn copyable_name(ui: &mut Ui, label: &str, name: Option<&str>) {`
- L252 · `ui.label(egui::RichText::new(label).color(crate::theme::pal::DIM));`
- L253 · Unavailable — `let Some(name) = name else { ui.label("Unavailable"); return };`
- L254 · `ui.label(name);`
- L255 · Copy {label}
- L256 · `ui.ctx().copy_text(name.to_owned());`

### local_time

[Source lines 261–264](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/frontier/ui.rs#L261-L264)

- L262 · %d %b %Y, %H:%M:%S

### credits

[Source lines 265–269](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/frontier/ui.rs#L265-L269)

- L267 · Unavailable

### count

[Source lines 270–273](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/frontier/ui.rs#L270-L273)

- L272 · Unavailable

## Accounts wrapper and effective service actions

[app.rs, lines 1091–1127](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/app.rs#L1091-L1127)

### accounts_page

[Source lines 1091–1127](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/app.rs#L1091-L1127)

- L1093 · `self.core.model.read().active().map(|gs| gs.cmdr.name.clone()).filter(|name| !name.is_empty())`
- L1106 · `self.page_header(ui, Page::Accounts.label(), "");`
- L1107 · page
- L1109 · `self.frontier.show_accounts(ui, &self.core.model.read(), self.rt.handle());`
