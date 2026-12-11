# Shell source items

These spans pin the alpha.14 interface at `fe76f6efac9a2bb06d1cc9a853518498a0929fdc`. Entries list literal labels, choices, messages and selected binding expressions. A source line with a formatter or generated row includes its underlying data, conditions, default state and available actions. The linked full span governs each item and captures dynamic values and branches that do not have a literal label. Short excerpts omit source formatting.

For each item, apply the destination row in the [mandatory UI parity register](../UI_PARITY_REGISTER.md). The same-page region and checks in that row apply to each linked span. Preserve original trigger/visibility and keyboard/pointer access. Runtime parity evidence is pending DESIGN-02.

## Page registry

[pages/mod.rs, lines 1–123](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/mod.rs#L1-L123)

### Declarations and enclosing branches

[Source lines 1–69](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/mod.rs#L1-L69)

- L62 · Cockpit
- L63 · Exploration
- L64 · Economy
- L65 · Commander
- L66 · Records
- L67 · System

### label

[Source lines 70–96](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/mod.rs#L70-L96)

- L70 · `pub fn label(self) -> &'static str {`
- L72 · Ask
- L73 · Objectives
- L74 · Dashboard
- L75 · Navigation
- L76 · Exploration
- L77 · Exobiology
- L78 · Galaxy map
- L79 · Market
- L80 · Mining
- L81 · Colonisation
- L82 · Fleet carrier
- L83 · Engineering
- L84 · Fleet
- L85 · Missions
- L86 · Combat
- L87 · BGS & Powerplay
- L88 · Logbook
- L89 · Statistics
- L90 · Bindings
- L91 · HUD & cockpit
- L92 · Accounts & sync
- L93 · Settings

## Sidebar, contextual toolbar, notices, dispatch, toasts, header/account shortcuts and application frame

[app.rs, lines 493–1315](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/app.rs#L493-L1315)

### sidebar

[Source lines 493–554](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/app.rs#L493-L554)

- L511 · `ui.label(RichText::new(crate::identity::NAME).font(display(size::HEADLINE)).color(pal::TEXT));`
- L512 · Version {} · CARGO_PKG_VERSION — `ui.label(RichText::new(format!("Version {}", env!("CARGO_PKG_VERSION"))).size(size::CAPTION).color(pal::DIM));`
- L513 · Based on Elite Nexus — `ui.label(RichText::new("Based on Elite Nexus").size(size::FOOTNOTE).color(pal::DIM));`
- L522 · nav

### page_header

[Source lines 555–713](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/app.rs#L555-L713)

- L569 · {cr} est.
- L570 · %d %b %Y, %H:%M:%S
- L573 · %d %b %Y, %H:%M:%S
- L574 · \n{tracked}\nLast applied transaction · {transaction_at}
- L577 · \n{freshness}
- L581 · Balance unavailable · A verified game-confirmed balance is needed.
- L586 · {} EDDN {per_min}/min
- L587 · {} {per_min}/min
- L588 · {} EDDN…
- L590 · Live market feed from EDDN. Click for the market database.
- L598 · {} {sent} · {queued} queued · {} {sent}
- L599 · Uploads sent this session (EDDN / EDSM / Inara / EDAstro). Click for details.
- L605 · `let paused: Vec<&str> = uploads.iter().filter(|(_, paused)| *paused).map(|(service, _)| service.name()).collect();`
- L606 · uploads
- L608 · Stop sharing with {}, e.g. to keep where you are to yourself. What happens while paused is dropped, not sent later.
- L609 · EDDN
- L610 · Prices go to EDDN only when you undock, so pausing while docked keeps a market you just found to yourself.
- L612 · {} Pause {what}
- L614 · Paused: {}. What happens meanwhile is dropped, not sent later. Click to share again.
- L615 · {} Resume {what}
- L621 · Live · Offline
- L623 · Loading
- L624 · Error
- L626 · Live · The game is running; the journal is followed live. · Waiting for the game.
- L633 · `ui.label(RichText::new(title).font(crate::theme::bold(size::LARGE_TITLE)).color(pal::TEXT));`
- L635 · `ui.add(egui::Label::new(RichText::new(subtitle).size(size::CALLOUT).color(pal::DIM)).truncate());`
- L643 · Alerts: every banner shown since Praetorium started, newest first, with its time
- L644 · 1 new alert since you last looked. Click for the alert history.
- L645 · {n} new alerts since you last looked. Click for the alert history.
- L659 · Ask request in progress
- L660 · Stopping Ask request
- L662 · AI usage / {activity}
- L669 · linux · WAYLAND_DISPLAY
- L671 · Overlay on: the island at the top of the game's screen. Click to switch it off.
- L673 · Overlay: a small island at the top of the game's screen that says what's going on. Wayland doesn't let apps stay on top: to keep it above the game, start Praetorium as WAYLAND_DISPLAY= ./Pr…
- L675 · Overlay: a small island at the top of the game's screen that says what's going on
- L684 · Locked: clicks go to the game. Click to unlock the overlay, then drag it where you want it.
- L686 · Unlocked: drag the overlay to move it, or click it to open its page here. Click to lock it again.

### save_settings

[Source lines 714–733](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/app.rs#L714-L733)

- L726 · settings.json not saved

### notices

[Source lines 734–754](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/app.rs#L734-L754)

- L736 · Praetorium couldn't save settings. Changes are still in memory. Check that the profile is writable and retry before closing. — `ui.label("Praetorium couldn't save settings. Changes are still in memory. Check that the profile is writable and retry before closing.");`
- L737 · Retry saving settings — `if ui.button("Retry saving settings").clicked() {`
- L746 · Could not check for the old dimmer: {e}

### content

[Source lines 755–1090](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/app.rs#L755-L1090)

- L771 · Reading your journals… — `ui.label(RichText::new("Reading your journals…").font(display(22.0)));`
- L775 · `widgets::bar(ui, *done as f32 / (*total).max(1) as f32, pal::ACCENT, 10.0, None);`
- L777 · {done} / {total} files — `ui.label(RichText::new(format!("{done} / {total} files")).color(pal::DIM));`
- L782 · {e} If the game runs on another computer, share its journal folder and pick it here.
- L783 · Journal problem
- L793 · Logbook · No current commander
- L797 · Start Elite Dangerous: Praetorium picks everything up live. If the game runs on another computer, share its journal folder and pick it here.
- L798 · No commander found
- L830 · Hide conversation · Show conversation
- L831 · `if widgets::button(ui, action).clicked() {`
- L839 · objectives-conversation-right
- L845 · Active objective · Selected inactive objective
- L846 · Conversation · {scope} · {} — `widgets::footnote(ui, &format!("Conversation · {scope} · {}", objective.draft.title));`
- L848 · `widgets::footnote(ui, &mission);`
- L851 · Conversation · No objective selected — `widgets::footnote(ui, "Conversation · No objective selected");`
- L860 · page
- L910 · `if let Some(accept) = pages::objectives::confirm_offer(ui, offer, ready, from_commander) {`
- L931 · `if let Some(accept) = pages::ask::confirm_route(ui, route)`
- L990 · Game files are unavailable in an isolated run. — `widgets::footnote(ui, "Game files are unavailable in an isolated run.");`
- L1015 · page

### accounts_page

[Source lines 1091–1127](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/app.rs#L1091-L1127)

- L1093 · `self.core.model.read().active().map(|gs| gs.cmdr.name.clone()).filter(|name| !name.is_empty())`
- L1106 · `self.page_header(ui, Page::Accounts.label(), "");`
- L1107 · page
- L1109 · `self.frontier.show_accounts(ui, &self.core.model.read(), self.rt.handle());`

### settings_or_journal_setup

[Source lines 1128–1188](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/app.rs#L1128-L1188)

- L1131 · Settings
- L1164 · page
- L1166 · `widgets::empty(ui, icon, title, hint);`
- L1169 · Journal folder — `widgets::card(ui, "Journal folder", |ui| pages::settings::journal_setup(ui, &mut cx));`

### after_settings

[Source lines 1189–1233](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/app.rs#L1189-L1233)

- L1205 · Praetorium voice check. All systems nominal, commander.

### toasts

[Source lines 1263–1315](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/app.rs#L1263-L1315)

- L1270 · toasts
- L1298 · `p.text(egui::pos2(x, rect.top() + 14.0), Align2::LEFT_TOP, t.alert.kind.label().to_uppercase(), display(size::CAPTION), tint.gamma_multiply(fade));`
- L1299 · now

## Toolbar and commander widget, heading subtitles and application frame

[app.rs, lines 1360–1835](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/app.rs#L1360-L1835)

### toolbar_button

[Source lines 1447–1459](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/app.rs#L1447-L1459)

- L1455 · `resp.on_hover_text(tip)`

### demo_alerts

[Source lines 1487–1499](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/app.rs#L1487-L1499)

- L1491 · System scan complete · 23 bodies, ~4.1 M Cr
- L1492 · Earth-like world · Brestla A 1 · 3.2 M Cr if mapped, first discovery
- L1493 · Stratum Tectonicas: sample 1 of 3 · Move at least 500 m before the next sample
- L1494 · Interdiction · By Lucan Ward
- L1495 · Next star is not scoopable · Brestla AB-C d14 — White dwarf; fuel 38%
- L1496 · Next: Brestla AB-C d14 · Copied to clipboard

### commander_card

[Source lines 1506–1547](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/app.rs#L1506-L1547)

- L1508 · cmdr-card
- L1526 · CMDR {}\n{}\n{} — `resp.on_hover_text(format!("CMDR {}\n{}\n{}", gs.cmdr.name, ship, gs.location.system));`
- L1534 · CMDR {} — `ui.add(egui::Label::new(RichText::new(format!("CMDR {}", gs.cmdr.name)).font(display(size::CALLOUT)).color(pal::TEXT)).truncate());`
- L1538 · `if let Some(s) = gs.fleet.current().filter(|s| s.fuel_main_capacity > 0.0) {`
- L1542 · {} {:.1} / {:.0} t fuel — `widgets::bar(&mut ui, f, col, 4.0, None).on_hover_text(format!("{} {:.1} / {:.0} t fuel", icon::GAS_PUMP, gs.fleet.fuel_main, s.fuel_main_capacity));`
- L1544 · `resp.on_hover_text(format!("{ship}`

### nav_item

[Source lines 1548–1569](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/app.rs#L1548-L1569)

- L1550 · `resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, ui.is_enabled(), selected, page.label()));`
- L1566 · `resp.on_hover_text(page.label()).clicked()`

### page_heading

[Source lines 1570–1583](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/app.rs#L1570-L1583)

- L1573 · {} systems explored
- L1574 · Exobiologist: {}
- L1575 · {} ships
- L1576 · {} active
- L1577 · Combat rank: {}
- L1580 · `(page.label().to_string(), sub)`

### logic

[Source lines 1584–1682](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/app.rs#L1584-L1682)

- L1608 · `.zip(model.active()).filter(|(_, g)| g.journal_arrival_in_session && !g.location.hyperspace && g.location.system_address != 0)`

### ui

[Source lines 1687–1701](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/app.rs#L1687-L1701)

- L1698 · slow frame

### save

[Source lines 1702–1710](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/app.rs#L1702-L1710)

- L1703 · page

### overlay_logic

[Source lines 1724–1755](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/app.rs#L1724-L1755)

- L1737 · `route: self.nav.planned.as_ref().filter(|p| !p.complete()),`

### draw

[Source lines 1756–1835](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/app.rs#L1756-L1835)

- L1774 · nav
- L1785 · ISOLATED TEST MODE — services and protected actions disabled; default test profile is temporary. — `widgets::footnote(ui, "ISOLATED TEST MODE — services and protected actions disabled; default test profile is temporary.");`

## Startup and no-journal Welcome

[pages/welcome.rs, lines 1–72](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/welcome.rs#L1-L72)

### show

[Source lines 18–72](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/welcome.rs#L18-L72)

- L20 · welcome
- L28 · Welcome to Praetorium — `ui.label(RichText::new("Welcome to Praetorium").font(bold(size::TITLE)).color(pal::TEXT));`
- L32 · o7 CMDR {}. Found {} journal files: {} jumps, {} systems, {} ships{}.
- L38 · and your carrier {}
- L40 · No commander found in the journal folder yet. Start the game and Praetorium picks everything up live.
- L42 · `ui.add(egui::Label::new(RichText::new(line).size(size::CALLOUT).color(pal::DIM)).wrap().halign(egui::Align::Center));`
- L45 · `group(ui, |g| {`
- L46 · Speak important alerts · High-value bodies, sample spacing, fuel, interdictions… — `g.switch(&mut settings.tts_enabled, "Speak important alerts", "High-value bodies, sample spacing, fuel, interdictions…");`
- L47 · Receive the live market feed · Fresh prices from every commander, in real time. — `g.switch(&mut settings.accounts.eddn_listen, "Receive the live market feed", "Fresh prices from every commander, in real time.");`
- L49 · Saved preference. Uploads are disabled in isolated mode.
- L51 · Saved preference. EDDN sharing awaits Praetorium owner approval.
- L53 · Saved preference. Give consent in Accounts & sync before sharing.
- L55 · Save my EDDN sharing preference — `g.switch(&mut settings.accounts.eddn_upload, "Save my EDDN sharing preference", upload_help);`
- L56 · Copy the next system after each jump · Paste it straight into the galaxy map. — `g.switch(&mut settings.auto_copy_next_system, "Copy the next system after each jump", "Paste it straight into the galaxy map.");`
- L58 · You can change any of this later in Settings and Accounts & sync. — `widgets::footnote(ui, "You can change any of this later in Settings and Accounts & sync.");`
- L61 · {} Accounts & sync — `if widgets::button(ui, &format!("{} Accounts & sync", icon::PLUGS_CONNECTED)).clicked() {`
- L65 · Let's fly

## Application notices and actions

[notices.rs, lines 1–159](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/notices.rs#L1-L159)

### show

[Source lines 27–58](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/notices.rs#L27-L58)

- L30 · `widgets::card_tinted(ui, icon::WARNING, n.title, pal::WARN, |ui| {`
- L31 · `ui.add(egui::Label::new(RichText::new(&n.text).color(pal::TEXT)).wrap());`
- L34 · Open data folder — `if n.action == Some(Action::DataFolder) && widgets::button(ui, "Open data folder").on_hover_text(data_dir.display().to_string()).clicked() {`
- L37 · Open Cockpit lights — `if n.action == Some(Action::CockpitLights) && widgets::button(ui, "Open Cockpit lights").clicked() {`
- L40 · Close — `if n.closable && widgets::button(ui, "Close").clicked() {`

### old_dimmer

[Source lines 63–76](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/notices.rs#L63-L76)

- L65 · Your cockpit-light dimmer can crash the game
- L66 · It's still the install from Praetorium 0.3.0, which runs a pattern on every shader the game loads and crashes it near the newer fleet carriers. Update on the Cockpit lights tab replaces it;…
- L73 · running

### last_run

[Source lines 77–99](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/notices.rs#L77-L99)

- L83 · Praetorium restarted after the graphics card reset
- L84 · Windows or the graphics driver reset the graphics card (after sleep, a driver update, or the card stopping under load), and the window couldn't draw on it any more, so Praetorium started ag… — `text: "Windows or the graphics driver reset the graphics card (after sleep, a driver update, or the card stopping under load), and the window couldn't draw on it any mor…`
- L90 · crash.log
- L92 · It probably crashed: crash.log in the data folder has what went wrong during that run. Sending that file (a GitHub issue or the Frontier Forums thread) helps fix it; Praetorium sends nothin…
- L94 · It may have crashed, or it was ended without closing (the computer shut down, or it was force-quit). praetorium.log in the data folder shows what it was doing; Praetorium sends nothing by i…
- L96 · Praetorium didn't close normally last time

### legacy_windows_profile

[Source lines 105–119](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/notices.rs#L105-L119)

- L112 · Praetorium found an earlier data folder
- L113 · This launch is using {}. An earlier profile is still at {}. See Windows profile migration in the User Guide before switching or copying data.

### running_from_zip

[Source lines 120–159](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/notices.rs#L120-L159)

- L123 · Praetorium is running from inside its zip file
- L124 · Windows unpacks the program to a temporary folder each time it starts. Extract All into a folder of its own and start Praetorium from there.

## Support reminder and existing update paths

[support.rs, lines 1–404](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/support.rs#L1-L404)

### Declarations and enclosing branches

[Source lines 1–24](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/support.rs#L1-L24)

- L12 · https://github.com/sponsors/uruskan
- L13 · https://buymeacoffee.com/uruskan

### at_start

[Source lines 31–55](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/support.rs#L31-L55)

- L33 · support
- L34 · support-close

### show

[Source lines 104–181](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/support.rs#L104-L181)

- L117 · support
- L127 · Support the original Elite Nexus — `ui.label(RichText::new("Support the original Elite Nexus").font(bold(size::TITLE3)).color(pal::TEXT));`
- L130 · Praetorium builds on the work of CMDR Alka Uruskan and the Elite Nexus contributors.
- L131 · These links support the original developer and the continued development of Elite Nexus.
- L133 · `ui.add(egui::Label::new(RichText::new(line).size(size::CALLOUT).color(pal::DIM)).wrap().halign(Align::Center));`
- L144 · Acknowledging the project that made Praetorium possible. — `ui.add(egui::Label::new(RichText::new("Acknowledging the project that made Praetorium possible.").size(size::FOOTNOTE).color(pal::FAINT)).wrap());`
- L147 · I supported — `ui.checkbox(&mut self.dismiss, "I supported");`
- L148 · Do not show this support reminder again. — `widgets::footnote(ui, "Do not show this support reminder again.");`
- L151 · Could not save the dismissal. Retry, or uncheck I supported to close for now. — `ui.colored_label(pal::WARN, "Could not save the dismissal. Retry, or uncheck I supported to close for now.");`
- L155 · Close
- L160 · You can close this in — `ui.label(RichText::new("You can close this in").size(size::FOOTNOTE).color(pal::DIM));`
- L169 · ../../../docs/UPSTREAM-ACKNOWLEDGMENTS.md

### thanks

[Source lines 182–232](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/support.rs#L182-L232)

- L197 · ## Thanks
- L207 · Sponsor

### github_logins

[Source lines 233–248](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/support.rs#L233-L248)

- L234 · ](https://github.com/

### thanks_lines

[Source lines 249–274](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/support.rs#L249-L274)

- L255 · Elite Nexus is possible because of its supporters: thank you to
- L257 · Elite Nexus is possible because of its supporters: thank you,
- L262 · and
- L264 · everyone who sponsors anonymously or bought a coffee!
- L265 · `ui.add(egui::Label::new(job).wrap());`
- L268 · Thanks also to {} for code, bug reports and ideas, and to many more on the Frontier Forums.
- L269 · `ui.add(egui::Label::new(RichText::new(line).size(size::FOOTNOTE).color(pal::FAINT)).wrap().halign(Align::Center));`

### support_buttons

[Source lines 275–293](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/support.rs#L275-L293)

- L283 · {} Sponsor on GitHub
- L284 · {} Buy me a coffee
- L286 · `if widgets::tinted_button(ui, &text, fill, ink, size).on_hover_text(url).clicked() {`
- L287 · `ui.ctx().open_url(egui::OpenUrl::new_tab(url));`

## Update banner, release notes/window, sidebar indicator and About controls

[update.rs, lines 462–723](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/update.rs#L462-L723)

### banner

[Source lines 462–595](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/update.rs#L462-L595)

- L467 · {} of {}. It's checked against the release's signed manifest before anything changes.
- L469 · Downloading Praetorium {}… · Cancel — `banner(ui, Tone::Info, &format!("Downloading Praetorium {}…", d.version), &detail, |ui| cancel = widgets::button(ui, "Cancel").clicked(), |ui| {`
- L470 · `widgets::bar(ui, (got as f32 / total as f32).clamp(0.0, 1.0), pal::BLUE, 4.0, None);`
- L482 · {e} Praetorium {cur} keeps running as it was.
- L486 · The update didn't work.
- L490 · Release page {} — `page = widgets::button(ui, &format!("Release page {}", icon::ARROW_SQUARE_OUT)).clicked();`
- L492 · Try again — `again = widgets::button(ui, "Try again").clicked();`
- L501 · `ctx.open_url(egui::OpenUrl::new_tab(self.found.as_ref().map_or_else(|| nexus_update::RELEASES_PAGE.to_string(), Found::page)));`
- L511 · It takes this one's place when you close Praetorium, so nothing stops while you play. Restart now does it at once, in a few seconds.
- L513 · It takes this one's place when you close Praetorium. Restart now does it at once, in a few seconds; your settings and data stay as they are.
- L519 · Praetorium {version} is ready.
- L523 · What's new — `notes = widgets::button(ui, "What's new").clicked();`
- L524 · Restart now
- L542 · You have {cur}. Update downloads it, checks it, and puts it in place when you close Praetorium or restart it. Your settings and data stay as they are.
- L543 · You have {cur}. This release has no archive for this computer: the release page has what there is.
- L544 · You have {cur}. {}
- L549 · Praetorium {} is out.
- L553 · What's new — `notes = widgets::button(ui, "What's new").clicked();`
- L555 · Update
- L557 · Download {} — `page = widgets::primary_button(ui, &format!("Download {}", icon::ARROW_SQUARE_OUT)).on_hover_text(found.page()).clicked();`
- L566 · `ctx.open_url(egui::OpenUrl::new_tab(found.page()));`
- L579 · Updated to Praetorium {cur}.
- L580 · From {from}. Your settings and data are as they were.
- L583 · What's new — `notes = widgets::button(ui, "What's new").clicked();`

### windows

[Source lines 602–670](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/update.rs#L602-L670)

- L606 · `let offered = self.found.clone().filter(|_| self.ready.is_none());`
- L608 · What's new in {}
- L609 · What's new in {}
- L610 · What's new in {}
- L614 · whats-new
- L618 · `ui.label(RichText::new(&title).font(display(size::TITLE3)).color(pal::TEXT));`
- L620 · From the changelog, for every version since {}. — `ui.label(RichText::new(format!("From the changelog, for every version since {}.", self.updated_from.clone().filter(|_| offered.is_none()).unwrap_or_else(|| self.current.…`
- L625 · The changelog has nothing for these versions: the release page says what changed. — `ui.label(RichText::new("The changelog has nothing for these versions: the release page says what changed.").color(pal::DIM));`
- L630 · `ui.spinner();`
- L631 · Reading the changelog from GitHub… — `ui.label(RichText::new("Reading the changelog from GitHub…").color(pal::DIM));`
- L635 · The changelog couldn't be read: {e}. The release page has the notes. — `ui.add(egui::Label::new(RichText::new(format!("The changelog couldn't be read: {e}. The release page has the notes.")).color(pal::DIM)).wrap());`
- L643 · Release page {} — `if widgets::button(ui, &format!("Release page {}", icon::ARROW_SQUARE_OUT)).on_hover_text(&page).clicked() {`
- L644 · `ctx.open_url(egui::OpenUrl::new_tab(&page));`
- L647 · Close
- L651 · Skip {} · No banner for this version; a newer one shows again. Settings › About can still update to it. — `skip = widgets::button(ui, &format!("Skip {}", f.version)).on_hover_text("No banner for this version; a newer one shows again. Settings › About can still update to it.")…`

### sidebar_line

[Source lines 671–686](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/update.rs#L671-L686)

- L673 · {} {v} ready
- L675 · {} {} available
- L679 · `let r = ui.add(egui::Label::new(RichText::new(text).size(size::CAPTION).color(pal::ACCENT)).sense(egui::Sense::click()));`
- L680 · Show the update banner — `if r.on_hover_text("Show the update banner").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {`

### about_rows

[Source lines 687–723](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/update.rs#L687-L723)

- L695 · Disabled pending approval of the Praetorium signing key.
- L697 · Disabled for this run.
- L699 · Updates — `g.row("Updates", status, |_| {});`
- L704 · Updates — `g.row("Updates", &status, |ui| {`
- L706 · Cancel — `if widgets::button(ui, "Cancel").clicked() {`
- L707 · cancel
- L710 · Restart now
- L711 · restart
- L715 · Update
- L716 · update
- L718 · Download {}
- L719 · page
- L721 · What's new — `if widgets::button(ui, "What's new").clicked() {`
- L722 · notes
