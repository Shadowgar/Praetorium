# Settings source items

These spans pin the alpha.14 interface at `fe76f6efac9a2bb06d1cc9a853518498a0929fdc`. Entries list literal labels, choices, messages and selected binding expressions. A source line with a formatter or generated row includes its underlying data, conditions, default state and available actions. The linked full span governs each item and captures dynamic values and branches that do not have a literal label. Short excerpts omit source formatting.

For each item, apply the destination row in the [mandatory UI parity register](../UI_PARITY_REGISTER.md). The same-page region and checks in that row apply to each linked span. Preserve original trigger/visibility and keyboard/pointer access. Runtime parity evidence is pending DESIGN-02.

## Application settings, About, Core, voice, screenshot, folder and overlay controls

[pages/settings.rs, lines 1–735](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/settings.rs#L1-L735)

### Declarations and enclosing branches

[Source lines 1–71](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/settings.rs#L1-L71)

- L17 · https://github.com/sponsors/uruskan

### slider

[Source lines 72–78](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/settings.rs#L72-L78)

- L73 · {:.*}{suffix} — `ui.add_sized([64.0, 20.0], egui::Label::new(RichText::new(format!("{:.*}{suffix}", decimals, *value)).color(pal::DIM)));`
- L74 · `ui.add(egui::Slider::new(value, range).show_value(false)).changed()`
- L77 · 90 % · 100 % · 110 % · 125 % · 150 % · 175 %

### show

[Source lines 79–270](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/settings.rs#L79-L270)

- L88 · Cognitive Core — `section(ui, "Cognitive Core");`
- L89 · `group(ui, |g| {`
- L93 · Share with {} — `let label = format!("Share with {}", ai.provider.label());`
- L94 · Allow this model destination to look up objectives, notes marked for sharing and a bounded mission summary for the current commander and journal source. — `if g.switch(&mut enabled, &label, "Allow this model destination to look up objectives, notes marked for sharing and a bounded mission summary for the current commander a…`
- L101 · Proactive mission advice · Send the active objective, shared preferences and bounded game evidence to this model when opportunities change. Requests use your Ask budget and may cost money. — `if g.switch(&mut proactive, "Proactive mission advice", "Send the active objective, shared preferences and bounded game evidence to this model when opportunities change.…`
- L108 · External memory sharing · Requires a verified commander and an authorized gameplay model. — `g.row("External memory sharing", "Requires a verified commander and an authorized gameplay model.", |_| {});`
- L114 · Voice and alerts — `section(ui, "Voice and alerts");`
- L115 · `group(ui, |g| {`
- L116 · Speak alerts · Text-to-speech for jumps, scans, missions and price alerts. — `cx.changed |= g.switch(&mut s.tts_enabled, "Speak alerts", "Text-to-speech for jumps, scans, missions and price alerts.");`
- L117 · Speak from priority — `g.row("Speak from priority", "", |ui| {`
- L118 · ttsprio · Low · Normal · High · Critical — `egui::ComboBox::from_id_salt("ttsprio").selected_text(["Low", "Normal", "High", "Critical"][s.tts_min_priority.min(3) as usize]).show_ui(ui, |ui| {`
- L119 · Low · Normal · High · Critical
- L120 · `cx.changed |= ui.selectable_value(&mut s.tts_min_priority, i as u8, *n).changed();`
- L125 · Speech engine · SAPI also has the voices other programs install for it. — `g.row("Speech engine", "SAPI also has the voices other programs install for it.", |ui| {`
- L126 · ttsengine — `egui::ComboBox::from_id_salt("ttsengine").selected_text(s.tts_engine.label()).show_ui(ui, |ui| {`
- L128 · `if ui.selectable_value(&mut s.tts_engine, e, e.label()).changed() {`
- L136 · Voice — `g.row("Voice", "", |ui| {`
- L141 · ttsvoice — `let combo = egui::ComboBox::from_id_salt("ttsvoice").width((text_w + 40.0).min(ui.available_width())).truncate().selected_text(name.clone()).show_ui(ui, |ui| {`
- L142 · Default — `cx.changed |= ui.selectable_value(&mut s.tts_voice, String::new(), "Default").changed();`
- L144 · `cx.changed |= ui.selectable_value(&mut s.tts_voice, v.id.clone(), &v.name).changed();`
- L151 · `combo.response.on_hover_text(name);`
- L154 · Speech rate — `g.row("Speech rate", "", |ui| cx.changed |= slider(ui, &mut s.tts_rate, 0.5..=2.0, 2, "×"));`
- L155 · Volume — `g.row("Volume", "", |ui| {`
- L157 · %
- L162 · Banners stay for — `g.row("Banners stay for", "", |ui| cx.changed |= slider(ui, &mut s.toast_seconds, 2.0..=30.0, 0, " s"));`
- L164 · Test voice — `if widgets::button(ui, "Test voice").clicked() {`
- L168 · `ui.add(egui::Label::new(RichText::new(text).size(size::FOOTNOTE).color(color)).wrap());`
- L171 · The chosen voice isn't installed for {}: the default voice speaks instead. — `let text = format!("The chosen voice isn't installed for {}: the default voice speaks instead.", s.tts_engine.label());`
- L172 · `ui.add(egui::Label::new(RichText::new(text).size(size::FOOTNOTE).color(pal::WARN)).wrap());`
- L176 · Exploration — `section(ui, "Exploration");`
- L177 · `group(ui, |g| {`
- L178 · High-value body · Bodies worth at least this much are highlighted and announced. — `g.row("High-value body", "Bodies worth at least this much are highlighted and announced.", |ui| {`
- L185 · Follow my flight · Exploration while you fly a system, Exobiology near a planet with life, Navigation in the galaxy map or when a jump charges or the system is done. Only while you're on one of those pages. — `cx.changed |= g.switch(&mut s.auto_page, "Follow my flight", "Exploration while you fly a system, Exobiology near a planet with life, Navigation in the galaxy map or whe…`
- L186 · Planet view below · Closer than this to a planet with biology left to analyse, Exobiology opens instead of Exploration, until you climb a tenth higher. — `g.row("Planet view below", "Closer than this to a planet with biology left to analyse, Exobiology opens instead of Exploration, until you climb a tenth higher.", |ui| {`
- L190 · Display — `section(ui, "Display");`
- L191 · `group(ui, |g| {`
- L195 · Text and controls size — `ui.label(RichText::new("Text and controls size").color(pal::TEXT));`
- L197 · `if widgets::segmented(ui, &mut scale, &UI_SCALES) {`
- L203 · Ctrl + and Ctrl − also change the size; Ctrl 0 goes back to 100 %. — `footnote(ui, "Ctrl + and Ctrl − also change the size; Ctrl 0 goes back to 100 %.");`
- L208 · Journal — `section(ui, "Journal");`
- L209 · `group(ui, |g| {`
- L211 · Starting
- L212 · Loading {done} of {total}
- L213 · Live
- L214 · Error: {e}
- L216 · State
- L217 · Folder — `g.row("Folder", "", |ui| {`
- L218 · Not found
- L219 · `ui.add(egui::Label::new(RichText::new(folder.clone()).color(pal::DIM)).truncate()).on_hover_text(folder);`
- L221 · Journal files
- L222 · History load time
- L223 · Following — `g.row("Following", "", |ui| {`
- L224 · `ui.add(egui::Label::new(RichText::new(st.current_file.clone().unwrap_or_default()).color(pal::DIM)).truncate());`
- L226 · Live events this run
- L231 · `ui.add(egui::Label::new(RichText::new(e).size(size::FOOTNOTE).color(pal::BAD)).wrap());`
- L236 · Game — `section(ui, "Game");`
- L238 · Game discovery, screenshot conversion and MCP are unavailable in an isolated run. — `footnote(ui, "Game discovery, screenshot conversion and MCP are unavailable in an isolated run.");`
- L244 · About — `section(ui, "About");`
- L245 · `group(ui, |g| {`
- L246 · Version · CARGO_PKG_VERSION
- L247 · `g.content(|ui| footnote(ui, crate::identity::ATTRIBUTION));`
- L249 · Praetorium project · Source, development history and issue reporting. — `g.row("Praetorium project", "Source, development history and issue reporting.", |ui| {`
- L250 · Project repository — `ui.hyperlink_to("Project repository", crate::identity::REPOSITORY);`
- L253 · Support the original Elite Nexus · GitHub Sponsors for CMDR Alka Uruskan. — `g.row("Support the original Elite Nexus", "GitHub Sponsors for CMDR Alka Uruskan.", |ui| {`
- L254 · {} Sponsor {} — `ui.hyperlink_to(format!("{} Sponsor {}", icon::HEART, icon::ARROW_SQUARE_OUT), SPONSOR_URL).on_hover_text(SPONSOR_URL);`
- L256 · Data folder · Settings, the market database, praetorium.log and, after a crash, crash.log. — `g.row("Data folder", "Settings, the market database, praetorium.log and, after a crash, crash.log.", |ui| {`
- L257 · Open — `if widgets::button(ui, "Open").clicked() {`
- L261 · `ui.add(egui::Label::new(RichText::new(d.clone()).color(pal::DIM)).truncate()).on_hover_text(d);`
- L266 · Praetorium is free software under the GNU GPL, version 3 or later, and comes with no warranty. See LICENSE and NOTICE.md in the project repository. Elite Dangerous is a trademark of Frontie… — `footnote(ui, "Praetorium is free software under the GNU GPL, version 3 or later, and comes with no warranty. See LICENSE and NOTICE.md in the project repository. Elite D…`

### support_reminder_row

[Source lines 271–289](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/settings.rs#L271-L289)

- L272 · Startup support reminder
- L274 · Enabled
- L277 · Dismissed for ordinary starts. — `let restore = g.row(title, "Dismissed for ordinary starts.", |ui| {`
- L278 · Reenable reminder — `ui.add_enabled_ui(can_save, |ui| widgets::button(ui, "Reenable reminder")).inner.clicked()`
- L282 · Could not restore the reminder. Check that the profile is writable and try again. — `ui.colored_label(pal::WARN, "Could not restore the reminder. Check that the profile is writable and try again.");`

### agents

[Source lines 310–331](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/settings.rs#L310-L331)

- L311 · AI agents — `section(ui, "AI agents");`
- L315 · `group(ui, |g| {`
- L316 · Let AI agents read Praetorium · Claude Code, Claude Desktop and other MCP clients on this computer can use the tools Ask uses, to read only. — `cx.changed |= g.switch(&mut ai.agents, "Let AI agents read Praetorium", "Claude Code, Claude Desktop and other MCP clients on this computer can use the tools Ask uses, t…`
- L318 · State — `g.row("State", "", |ui| {`
- L319 · `ui.add(egui::Label::new(RichText::new(&state.1).color(state.0)).wrap());`
- L322 · Claude Code · Run this once in a terminal. · mcp-claude-code · Copy command — `g.row("Claude Code", "Run this once in a terminal.", |ui| copy_button(ui, "mcp-claude-code", "Copy command", &claude_code_command(&exe)));`
- L323 · Claude Desktop · Add it under mcpServers in claude_desktop_config.json, then restart Claude Desktop. · mcp-claude-desktop · Copy entry — `g.row("Claude Desktop", "Add it under mcpServers in claude_desktop_config.json, then restart Claude Desktop.", |ui| copy_button(ui, "mcp-claude-desktop", "Copy entry", &…`
- L325 · `footnote(`
- L327 · The agent starts Praetorium's own program with --mcp, which hands each call to this window over a pipe on this computer, never the network. An agent reads what Ask reads: your commander, sh…

### agents_state

[Source lines 332–354](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/settings.rs#L332-L354)

- L337 · Not in a screenshot run: agents are answered only when Praetorium runs normally.
- L340 · Starting…
- L345 · {secs} s · {} min
- L346 · {} call{} answered this run, the last ({tool}) {ago} ago
- L348 · no calls yet this run
- L350 · , {} refused over the limits
- L351 · Waiting for agents · {calls}{refused}

### claude_code_command

[Source lines 355–359](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/settings.rs#L355-L359)

- L356 · claude mcp add --scope user praetorium -- \"{exe}\" --mcp

### claude_desktop_entry

[Source lines 360–365](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/settings.rs#L360-L365)

- L361 · command · args · --mcp
- L362 · \"praetorium\": {}

### copy_button

[Source lines 366–380](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/settings.rs#L366-L380)

- L367 · copied
- L370 · {} Copied · {} {label}
- L371 · `if widgets::button(ui, &shown).on_hover_text(text).clicked() {`
- L372 · `ui.ctx().copy_text(text.to_string());`

### overlay

[Source lines 381–435](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/settings.rs#L381-L435)

- L382 · Overlay — `section(ui, "Overlay");`
- L386 · `group(ui, |g| {`
- L387 · Show the overlay · A small black island at the top of the game's screen: it says what's going on in a word or two, opens up for the moments that need you and fades away when nothing does. — `changed |= g.switch(&mut o.enabled, "Show the overlay", "A small black island at the top of the game's screen: it says what's going on in a word or two, opens up for the…`
- L388 · Locked · Clicks go through to the game, which keeps the focus. Unlock it to drag it elsewhere; a click on it then opens its page here. — `changed |= g.switch(&mut o.locked, "Locked", "Clicks go through to the game, which keeps the focus. Unlock it to drag it elsewhere; a click on it then opens its page her…`
- L390 · Where — `ui.label(RichText::new("Where").color(pal::TEXT));`
- L392 · Top left · Top centre · Top right — `if widgets::segmented(ui, &mut anchor, &[(Anchor::Left, "Top left"), (Anchor::Centre, "Top centre"), (Anchor::Right, "Top right")]) {`
- L397 · Back to the top of the game's screen · Where you dragged it is forgotten — `if o.position.is_some() && widgets::button(ui, "Back to the top of the game's screen").on_hover_text("Where you dragged it is forgotten").clicked() {`
- L403 · Size — `ui.label(RichText::new("Size").color(pal::TEXT));`
- L405 · `if widgets::segmented(ui, &mut scale, &crate::overlay::window::SCALES) {`
- L410 · Keep it when idle · A small empty island stays at the top instead of fading away when there's nothing to say. — `changed |= g.switch(&mut o.keep_minimal, "Keep it when idle", "A small empty island stays at the top instead of fading away when there's nothing to say.");`
- L411 · Visible over every window · Off, it shows only while Elite Dangerous or Praetorium is the window in front. Wayland and macOS don't say which window that is, so there it always shows. — `changed |= g.switch(&mut o.always_visible, "Visible over every window", "Off, it shows only while Elite Dangerous or Praetorium is the window in front. Wayland and macOS…`
- L413 · Off, the island is a small opaque window in its rounded shape that switches size instead of changing shape smoothly.
- L415 · Off, the island is a small opaque black window with square corners that switches size instead of changing shape smoothly.
- L417 · See-through · Only the island is drawn, and the game shows all around it. {opaque} Applies after a restart. — `changed |= g.switch(&mut o.see_through, "See-through", &format!("Only the island is drawn, and the game shows all around it. {opaque} Applies after a restart."));`
- L419 · `if let Some(why) = crate::overlay::window::NoSeeThrough::found().filter(|_| o.see_through) {`
- L421 · `ui.add(egui::Label::new(RichText::new(why.words()).size(size::FOOTNOTE).color(pal::WARN)).wrap());`
- L425 · Restart Praetorium for this to take effect. — `ui.add(egui::Label::new(RichText::new("Restart Praetorium for this to take effect.").size(size::FOOTNOTE).color(pal::WARN)).wrap());`
- L428 · VR mode · An opaque panel of fixed size that never hides, with larger text, to mirror into a headset (the user guide says how). — `changed |= g.switch(&mut o.vr, "VR mode", "An opaque panel of fixed size that never hides, with larger text, to mirror into a headset (the user guide says how).");`
- L429 · Alerts in XSOverlay · Important alerts also appear as XSOverlay notifications in your headset. They're sent only to XSOverlay on this computer (port 42069). — `changed |= g.switch(&mut o.xsoverlay, "Alerts in XSOverlay", "Important alerts also appear as XSOverlay notifications in your headset. They're sent only to XSOverlay on…`
- L432 · The game hides every overlay in exclusive fullscreen: set Options › Graphics › Display to Borderless or Windowed. — `footnote(ui, "The game hides every overlay in exclusive fullscreen: set Options › Graphics › Display to Borderless or Windowed.");`

### voice_line

[Source lines 436–457](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/settings.rs#L436-L457)

- L440 · Speaking through {}. Nothing heard? Check the volume of the sound device it uses.
- L441 · macos · Voice uses macOS's own say (/usr/bin/say), which isn't there.
- L444 · Voice needs speech-dispatcher (spd-say) or espeak-ng, and neither is installed: install the speech-dispatcher package with its espeak-ng module, then restart Praetorium.
- L448 · spd-say
- L449 · spd-say couldn't speak: {why}. speech-dispatcher needs an output module too, for example speech-dispatcher-espeak-ng on Fedora and Nobara.
- L451 · {} couldn't speak: {why}.

### voice_name

[Source lines 458–469](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/settings.rs#L458-L469)

- L460 · Default
- L464 · …
- L465 · Not installed

### journal_setup

[Source lines 476–495](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/settings.rs#L476-L495)

- L478 · Reload fixture journals — `if widgets::button(ui, "Reload fixture journals").clicked() {`
- L485 · macos
- L486 · macOS: Praetorium looks in the game's prefix in every Steam library, where NotProton (Steam Play for macOS) keeps it (~/Library/Application Support/Steam/steamapps/compatdata/359320/pfx/dri…
- L488 · Linux: Praetorium looks in the game's Proton prefix in every Steam library (steamapps/compatdata/359320/pfx/drive_c/users/steamuser/Saved Games/Frontier Developments/Elite Dangerous), then…
- L490 · `ui.add(egui::Label::new(RichText::new(hint).size(size::FOOTNOTE).color(pal::DIM)).wrap());`

### journal_folder

[Source lines 496–569](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/settings.rs#L496-L569)

- L498 · Custom journal folder — `ui.label(RichText::new("Custom journal folder").size(size::FOOTNOTE).color(pal::DIM));`
- L500 · journal · Empty: found automatically — `let mut entered = st.journal.field(ui, "journal", &current, "Empty: found automatically");`
- L503 · Elite Dangerous's journal folder
- L506 · Reload journals · Reads every journal again, from the folder set here — `if widgets::button(ui, "Reload journals").on_hover_text("Reads every journal again, from the folder set here").clicked() {`
- L521 · Back to the folder Praetorium finds by itself.
- L531 · Could not check the journal folder: {e} Select the folder again to retry.
- L537 · no folder
- L541 · 1 journal file · {files} journal files
- L543 · Reading {files} from this folder.
- L545 · The journals are in {}, inside that folder: reading {files} from there.
- L550 · No journal files (Journal.….log) in this folder, so Praetorium keeps reading {reading} for now. The folder is saved: Reload journals, or the next start, switches to it.
- L553 · Praetorium can't open this folder ({e}), so it keeps reading {reading} for now. The folder is saved: Reload journals, or the next start, tries it again. A folder on another computer needs t…
- L560 · `ui.spinner();`
- L561 · Looking for journals in that folder… — `ui.label(RichText::new("Looking for journals in that folder…").size(size::FOOTNOTE).color(pal::DIM));`
- L565 · `ui.add(egui::Label::new(RichText::new(msg).size(size::FOOTNOTE).color(*color)).wrap());`

### game_folder

[Source lines 570–616](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/settings.rs#L570-L616)

- L579 · `group(ui, |g| {`
- L580 · Game folder — `g.row("Game folder", "", |ui| {`
- L581 · Not found
- L585 · Custom game folder — `ui.label(RichText::new("Custom game folder").size(size::FOOTNOTE).color(pal::DIM));`
- L587 · game · Empty: found automatically — `entered = st.game.field(ui, "game", &current, "Empty: found automatically");`
- L590 · Elite Dangerous's folder
- L595 · `ui.add(egui::Label::new(RichText::new(msg).size(size::FOOTNOTE).color(*color)).wrap());`
- L597 · No EliteDangerous64.exe in that folder or under it. — `ui.add(egui::Label::new(RichText::new("No EliteDangerous64.exe in that folder or under it.").size(size::FOOTNOTE).color(pal::WARN)).wrap());`
- L601 · HUD & cockpit and the game's built-in control presets (Bindings) need it. {} — `footnote(ui, &format!("HUD & cockpit and the game's built-in control presets (Bindings) need it. {}", folders::GAME_FOLDER_HINT));`
- L607 · Found the game: {f}.
- L608 · Back to the folder found automatically: {f}.
- L609 · No EliteDangerous64.exe in that folder or under it, so HUD & cockpit and Bindings have no game folder.
- L610 · Praetorium doesn't find the game by itself on this computer: choose its folder here.

### screenshots

[Source lines 617–692](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/settings.rs#L617-L692)

- L618 · Screenshots — `section(ui, "Screenshots");`
- L627 · `group(ui, |g| {`
- L628 · `changed |= g.switch(`
- L630 · Save screenshots as PNG
- L631 · The game saves each screenshot (F10, or Alt+F10 at high resolution) as an uncompressed BMP of several megabytes. Praetorium saves each new one again as a PNG, every pixel kept, named after…
- L634 · the Recycle Bin · the Trash
- L635 · Delete the BMP afterwards · Once its PNG is saved. It's deleted for good, not moved to {bin}. — `changed |= g.switch(&mut p.delete_bmp, "Delete the BMP afterwards", &format!("Once its PNG is saved. It's deleted for good, not moved to {bin}."));`
- L637 · Game's screenshots — `g.row("Game's screenshots", "", |ui| match &game_dir {`
- L639 · Open — `if widgets::button(ui, "Open").clicked() {`
- L644 · The game hasn't saved a screenshot there yet.
- L648 · `ui.add(egui::Label::new(RichText::new(d.clone()).color(pal::DIM)).truncate()).on_hover_text(d);`
- L651 · Not known · The journal folder in use isn't inside a Windows user folder, so the game's Pictures folder can't be told from it. — `ui.label(RichText::new("Not known").color(pal::WARN)).on_hover_text("The journal folder in use isn't inside a Windows user folder, so the game's Pictures folder can't be…`
- L655 · `g.content(|ui| ui.add(egui::Label::new(RichText::new(msg).size(size::FOOTNOTE).color(pal::DIM)).wrap()));`
- L659 · Save the PNGs in — `ui.label(RichText::new("Save the PNGs in").size(size::FOOTNOTE).color(pal::DIM));`
- L660 · screenshots · Empty: next to the game's BMPs — `let mut entered = st.shots_folder.field(ui, "screenshots", &p.folder, "Empty: next to the game's BMPs");`
- L663 · Folder for the PNG screenshots
- L672 · Take a screenshot in the game: it's saved as PNG within a few seconds.
- L673 · Saving {bmp} as PNG…
- L677 · `ui.add(egui::Label::new(RichText::new(text).size(size::FOOTNOTE).color(color)).wrap());`
- L680 · Show the PNG's folder — `&& widgets::button(ui, "Show the PNG's folder").clicked()`
- L688 · Only screenshots taken while Praetorium is running are saved as PNG; the ones already in the folder stay as they are. A PNG is named like Sol (Earth) 2026-11-04 14-32-05.png. — `footnote(ui, "Only screenshots taken while Praetorium is running are saved as PNG; the ones already in the folder stay as they are. A PNG is named like Sol (Earth) 2026-…`

### app_menu

[Source lines 693–735](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/settings.rs#L693-L735)

- L696 · settings-app-menu · settings-app-menu-msg
- L707 · Adds Praetorium and its icon to your desktop's app menu ({}). · Add
- L708 · Praetorium is in your desktop's app menu, with its icon.
- L709 · Your app menu starts {p}, not this copy. · Point it here
- L712 · App menu — `let clicked = g.row("App menu", &detail, |ui| {`
- L715 · `&& widgets::button(ui, label).clicked()`
- L719 · Remove — `if state != State::Missing && widgets::button(ui, "Remove").clicked() {`
- L726 · Couldn't change the app menu: {e}
- L733 · `g.content(|ui| ui.add(egui::Label::new(RichText::new(msg).size(size::FOOTNOTE).color(pal::BAD)).wrap()));`

## Journal/setup and Settings wrapper, save or reinitialize effective behavior

[app.rs, lines 1128–1233](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/app.rs#L1128-L1233)

### settings_or_journal_setup

[Source lines 1128–1188](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/app.rs#L1128-L1188)

- L1131 · Settings
- L1164 · page
- L1166 · `widgets::empty(ui, icon, title, hint);`
- L1169 · Journal folder — `widgets::card(ui, "Journal folder", |ui| pages::settings::journal_setup(ui, &mut cx));`

### after_settings

[Source lines 1189–1233](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/app.rs#L1189-L1233)

- L1205 · Praetorium voice check. All systems nominal, commander.

## Existing embedded provider setup and usage settings

[pages/ask.rs, lines 86–342](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/ask.rs#L86-L342)

### setup

[Source lines 86–246](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/ask.rs#L86-L246)

- L88 · ask-setup
- L91 · Ask settings · Connect a model for questions beyond the local answers. — `widgets::empty(ui, icon::GEAR_SIX, "Ask settings", "Connect a model for questions beyond the local answers.");`
- L97 · Start your model server. An API key is optional for Local. — `widgets::footnote(ui, "Start your model server. An API key is optional for Local.");`
- L100 · Get a {} key {} — `ui.hyperlink_to(format!("Get a {} key {}", short_name(kind), icon::ARROW_SQUARE_OUT), url);`
- L102 · Credentials belong to the current app profile. Isolated launches normally use a separate temporary profile. Changing providers or addresses can change which key is available. Keys remain st… — `widgets::footnote(ui, "Credentials belong to the current app profile. Isolated launches normally use a separate temporary profile. Changing providers or addresses can ch…`
- L107 · API key — `ui.add_sized([width, 34.0], TextEdit::singleline(&mut st.key_input).password(true).hint_text("API key"));`
- L108 · Save key
- L122 · `widgets::footnote(ui, &status.detail());`
- L123 · Remove key — `if status != secrets::CredentialStatus::Missing && widgets::button(ui, "Remove key").clicked() {`
- L129 · Set a valid model address below before saving a key. Remote addresses require HTTPS. — `widgets::footnote(ui, "Set a valid model address below before saving a key. Remote addresses require HTTPS.");`
- L133 · A legacy key is inactive and could not be read on this system. Enter a new key for this address. — `widgets::footnote(ui, "A legacy key is inactive and could not be read on this system. Enter a new key for this address.");`
- L135 · A legacy key is readable locally and inactive. Use it here only if it belongs to this model address. — `widgets::footnote(ui, "A legacy key is readable locally and inactive. Use it here only if it belongs to this model address.");`
- L136 · Use previous key for this address — `if ai.destination().is_ok() && widgets::button(ui, "Use previous key for this address").clicked() {`
- L148 · `ui.add(Label::new(RichText::new(error).color(pal::BAD)).wrap());`
- L151 · New keys are saved {}.
- L153 · {kept} On Google's free tier, questions may be used to improve Google's models; paid use is not.
- L154 · {kept} API billing depends on your provider account and selected model.
- L155 · {kept} Your OpenAI API account is billed for requests. Ask sends the prompt and relevant tool results. It requests store=false. OpenAI account data controls and retention still apply.
- L156 · Questions go to the configured model address. Online lookup tools are disabled for Local.
- L159 · `widgets::footnote(ui, &note);`
- L163 · Provider and model
- L166 · ai-advanced
- L167 · Provider — `ui.label(RichText::new("Provider").color(pal::DIM));`
- L168 · ai-provider — `egui::ComboBox::from_id_salt("ai-provider").selected_text(ai.provider.label()).width(300.0).show_ui(ui, |ui| {`
- L170 · `if ui.selectable_value(&mut ai.provider, k, k.label()).changed() {`
- L183 · Model — `ui.label(RichText::new("Model").color(pal::DIM));`
- L184 · Required model ID — `if ui.add(TextEdit::singleline(&mut ai.model).hint_text("Required model ID").desired_width(300.0)).changed() {`
- L191 · Address — `ui.label(RichText::new("Address").color(pal::DIM));`
- L193 · https://…/v1/
- L196 · `if ui.add(TextEdit::singleline(&mut ai.base_url).hint_text(hint).desired_width(300.0)).changed() {`
- L207 · This model supports function calling — `if ui.checkbox(&mut ai.confirmed_tool_support, "This model supports function calling").changed() {`
- L210 · Without confirmed function calling, model requests use text only. — `widgets::footnote(ui, "Without confirmed function calling, model requests use text only.");`
- L213 · OpenAI model capabilities · https://developers.openai.com/api/docs/models — `ui.hyperlink_to("OpenAI model capabilities", "https://developers.openai.com/api/docs/models");`
- L214 · Choose a Responses model with text output and function calling for grounded gameplay. The first successful answer verifies the connection. — `widgets::footnote(ui, "Choose a Responses model with text output and function calling for grounded gameplay. The first successful answer verifies the connection.");`
- L215 · Text only (no gameplay context or tools) — `if ui.checkbox(&mut ai.openai_text_only, "Text only (no gameplay context or tools)").changed() {`
- L218 · Allow Ask to send requests to OpenAI — `if ui.checkbox(&mut ai.openai_enabled, "Allow Ask to send requests to OpenAI").changed() {`
- L224 · Usage limits and cost estimates
- L227 · unknown
- L228 · Last proactive decision · {} request(s) · input {} tokens · output {} tokens — `ui.small(format!("Last proactive decision · {} request(s) · input {} tokens · output {} tokens",`
- L237 · Done — `if widgets::button(ui, "Done").clicked() {`

### session_usage

[Source lines 247–291](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/ask.rs#L247-L291)

- L249 · US${value:.6}
- L251 · Unavailable
- L252 · {} reported ({n}/{})
- L255 · session-ai-usage
- L256 · Activity — `widgets::kv(ui, "Activity", activity);`
- L257 · Provider and model — `widgets::kv(ui, "Provider and model", format!("{} / {}", ai.provider.label(),`
- L258 · Unconfigured
- L259 · Background AI · Authorized · Off — `widgets::kv(ui, "Background AI", if background { "Authorized" } else { "Off" });`
- L260 · Model attempts — `widgets::kv(ui, "Model attempts", format!("{} / {}", usage.attempts, ai.usage_limits.session_requests));`
- L261 · Tool calls — `widgets::kv(ui, "Tool calls", format!("{} / {}", usage.tools, ai.usage_limits.session_tools));`
- L262 · Input tokens · Cached input tokens · Output tokens · Reasoning tokens
- L263 · `widgets::kv(ui, label, token(i));`
- L265 · Estimated hosted spending · Unavailable — `widgets::kv(ui, "Estimated hosted spending", usage.estimated_usd.map_or_else(|| "Unavailable".into(), money));`
- L266 · Outstanding or unreported reserve — `widgets::kv(ui, "Outstanding or unreported reserve", money(usage.reserved_usd));`
- L267 · Estimated spending limit · Off — `widgets::kv(ui, "Estimated spending limit", ai.usage_limits.session_spend_usd.map_or_else(|| "Off".into(), money));`
- L268 · Request outcomes · {} successful / {} failed / {} pending — `widgets::kv(ui, "Request outcomes", format!("{} successful / {} failed / {} pending",`
- L271 · Attempts missing billed tokens — `widgets::kv(ui, "Attempts missing billed tokens", usage.unavailable.to_string());`
- L274 · Hosted attempts without price — `widgets::kv(ui, "Hosted attempts without price", usage.unpriced_hosted.to_string());`
- L279 · `ui.label(egui::RichText::new(status).color(crate::theme::pal::WARN));`
- L281 · `ui.label(detail);`
- L286 · Multiple models reported
- L287 · Model reported during planning / {model} — `widgets::footnote(ui, &format!("Model reported during planning / {model}"));`
- L289 · Estimates use configured flat rates and may differ from provider billing. Set rates and limits in Ask settings. — `widgets::footnote(ui, "Estimates use configured flat rates and may differ from provider billing. Set rates and limits in Ask settings.");`

### budget_settings

[Source lines 292–342](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/ask.rs#L292-L342)

- L295 · This app session: {requests} model attempts / {tools} tool calls. A limit of 0 blocks that activity. — `widgets::footnote(ui, &format!("This app session: {requests} model attempts / {tools} tool calls. A limit of 0 blocks that activity."));`
- L296 · ask-budget-limits
- L299 · Model attempts per question
- L300 · Tool calls per question
- L301 · Model attempts per session
- L302 · Tool calls per session
- L304 · `ui.label(label);`
- L305 · `changed |= ui.add(egui::DragValue::new(count).range(0..=max)).changed();`
- L310 · `widgets::group(ui, |g| {`
- L311 · Limit estimated hosted spending · Applies to Ask and background planning for this app session. — `if g.switch(&mut capped, "Limit estimated hosted spending", "Applies to Ask and background planning for this app session.") {`
- L316 · Session limit (USD) · Zero blocks hosted model requests. — `g.row("Session limit (USD)", "Zero blocks hosted model requests.", |ui| {`
- L317 · `changed |= ui.add(egui::DragValue::new(limit).range(0.0..=10_000.0).fixed_decimals(2).speed(0.01)).changed();`
- L323 · Use my model's token rates for cost estimates — `if ui.checkbox(&mut estimate, "Use my model's token rates for cost estimates").changed() {`
- L329 · USD / million input tokens — `ui.label("USD / million input tokens");`
- L330 · `changed |= ui.add(egui::DragValue::new(&mut rates.input_usd_per_million).range(0.0..=10_000.0).speed(0.01)).changed();`
- L333 · USD / million output tokens — `ui.label("USD / million output tokens");`
- L334 · `changed |= ui.add(egui::DragValue::new(&mut rates.output_usd_per_million).range(0.0..=10_000.0).speed(0.01)).changed();`
- L336 · Enter both rates. Estimates apply flat rates to reported tokens and exclude billing adjustments. — `widgets::footnote(ui, "Enter both rates. Estimates apply flat rates to reported tokens and exclude billing adjustments.");`

## Local folder fields and picker

[folders.rs, lines 1–218](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/folders.rs#L1-L218)

### Declarations and enclosing branches

[Source lines 1–17](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/folders.rs#L1-L17)

- L13 · The game's folder is the one holding its Products folder: steamapps › common › Elite Dangerous in a Steam library, Frontier › EDLaunch for the Frontier launcher, Epic Games › EliteDangerous…
- L15 · Elite Dangerous's folder

### game_not_found

[Source lines 18–27](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/folders.rs#L18-L27)

- L20 · It wasn't found in your Steam libraries, in Windows' list of installed programs or in the usual Epic and Frontier folders.
- L22 · It wasn't found in your Steam libraries or in Program Files in the game's Wine prefix.

### reveal

[Source lines 36–62](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/folders.rs#L36-L62)

- L38 · explorer
- L39 · macos
- L40 · open
- L42 · xdg-open
- L47 · reveal
- L49 · couldn't open {} with {program}: {e}

### open

[Source lines 63–79](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/folders.rs#L63-L79)

- L72 · `let dialog = match start.filter(|d| d.is_dir()) {`

### field

[Source lines 111–132](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/folders.rs#L111-L132)

- L111 · `pub fn field(&mut self, ui: &mut Ui, id_salt: &str, value: &Option<PathBuf>, hint: &str) -> Option<Option<PathBuf>> {`
- L112 · folder-field
- L118 · `let resp = ui.add(egui::TextEdit::singleline(&mut self.text).id(id).hint_text(hint).desired_width(ui.available_width()).margin(egui::Margin::symmetric(10, 6)));`

### browse

[Source lines 133–152](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/folders.rs#L133-L152)

- L135 · `ui.spinner();`
- L136 · Pick the folder in the window that opened… — `ui.label(RichText::new("Pick the folder in the window that opened…").size(size::FOOTNOTE).color(pal::DIM));`
- L137 · {} Browse… — `} else if widgets::button(ui, &format!("{} Browse…", icon::FOLDER_OPEN)).clicked() {`
- L143 · {e} Select Browse to retry. — `widgets::footnote(ui, &format!("{e} Select Browse to retry."));`

### choose_game_folder

[Source lines 160–190](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/folders.rs#L160-L190)

- L160 · `pub fn choose_game_folder(ui: &mut Ui, picker: &mut Picker, game_dir: &mut Option<PathBuf>) -> bool {`
- L163 · {} The game folder chosen in Settings, {}, doesn't hold the game: no EliteDangerous64.exe in it or under it.
- L164 · `ui.add(egui::Label::new(RichText::new(text).color(pal::WARN)).wrap());`
- L169 · `ui.spinner();`
- L170 · Pick the folder in the window that opened… — `ui.label(RichText::new("Pick the folder in the window that opened…").color(pal::DIM));`
- L171 · {} Choose the game folder…
- L174 · Find it automatically — `if game_dir.is_some() && widgets::button(ui, "Find it automatically").clicked() {`
- L184 · {e} Choose the game folder again to retry. — `widgets::footnote(ui, &format!("{e} Choose the game folder again to retry."));`
- L186 · `widgets::footnote(ui, GAME_FOLDER_HINT);`

## Update controls retained on About

[update.rs, lines 671–736](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/update.rs#L671-L736)

### sidebar_line

[Source lines 671–686](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/update.rs#L671-L686)

- L673 · {} {v} ready
- L675 · {} {} available
- L679 · `let r = ui.add(egui::Label::new(RichText::new(text).size(size::CAPTION).color(pal::ACCENT)).sense(egui::Sense::click()));`
- L680 · Show the update banner — `if r.on_hover_text("Show the update banner").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {`

### about_rows

[Source lines 687–736](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/update.rs#L687-L736)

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
- L726 · Checking… · Check now
- L727 · check
- L732 · cancel
