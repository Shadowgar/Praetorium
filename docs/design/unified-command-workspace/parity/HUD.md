# Hud source items

These spans pin the alpha.14 interface at `fe76f6efac9a2bb06d1cc9a853518498a0929fdc`. Entries list literal labels, choices, messages and selected binding expressions. A source line with a formatter or generated row includes its underlying data, conditions, default state and available actions. The linked full span governs each item and captures dynamic values and branches that do not have a literal label. Short excerpts omit source formatting.

For each item, apply the destination row in the [mandatory UI parity register](../UI_PARITY_REGISTER.md). The same-page region and checks in that row apply to each linked span. Preserve original trigger/visibility and keyboard/pointer access. Runtime parity evidence is pending DESIGN-02.

## HUD colours, preview and protected editor controls

[pages/hud.rs, lines 1–968](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/hud.rs#L1-L968)

### new

[Source lines 120–140](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/hud.rs#L120-L140)

- L122 · `for t in tab.unwrap_or_default().split(',').map(str::trim).filter(|t| !t.is_empty()) {`
- L124 · hue:
- L126 · `st.start_hue = hue.trim().parse::<f32>().ok().filter(|h| h.is_finite()).map(|h| h.clamp(0.0, 360.0));`
- L130 · glare
- L131 · cockpit
- L132 · options

### save_protect

[Source lines 174–196](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/hud.rs#L174-L196)

- L185 · Saved. From its next start the game keeps hostile red, friendly green and shield blue, and your theme colours only the HUD's orange.
- L186 · Saved. From its next start the game themes every HUD colour again.
- L187 · Saved. The game uses these shares from its next start.

### apply

[Source lines 228–242](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/hud.rs#L228-L242)

- L236 · Saved. Elite Dangerous shows the new colours the next time it starts. · Back to the standard orange the next time Elite Dangerous starts.

### show

[Source lines 249–282](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/hud.rs#L249-L282)

- L256 · HUD colours · Glare and exposure · Cockpit lights — `if let Some(t) = widgets::tabs(ui, st.tab, &[(Tab::Colours, "HUD colours"), (Tab::Glare, "Glare and exposure"), (Tab::Cockpit, "Cockpit lights")]) {`

### colours

[Source lines 283–326](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/hud.rs#L283-L326)

- L293 · `card_with(`
- L295 · Preview
- L298 · Your colours · Standard — `widgets::segmented(ui, &mut v, &[(View::Yours, "Your colours"), (View::Standard, "Standard")]);`
- L303 · `preview(ui, &shown, protect.as_ref());`
- L315 · An impression, not a screenshot: the game draws its HUD with glow and transparency, and Odyssey renders some colours (reds especially) a little differently. — `footnote(ui, "An impression, not a screenshot: the game draws its HUD with glow and transparency, and Odyssey renders some colours (reds especially) a little differently…`

### controls

[Source lines 327–504](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/hud.rs#L327-L504)

- L329 · In the game — `card(ui, "In the game", |ui| {`
- L334 · Standard orange — `ui.label(RichText::new("Standard orange").font(display(size::BODY)).color(pal::TEXT));`
- L340 · Your own colours
- L341 · `ui.label(RichText::new(name).font(display(size::BODY)).color(pal::TEXT));`
- L347 · The game most likely ignores a file it can't read, too. Praetorium won't change it: fix or delete it, then reload. — `ui.add(egui::Label::new(RichText::new("The game most likely ignores a file it can't read, too. Praetorium won't change it: fix or delete it, then reload.").size(size::FO…`
- L353 · `ui.add(egui::Label::new(RichText::new(&path).size(size::FOOTNOTE).color(pal::DIM)).truncate()).on_hover_text(path);`
- L358 · `egui::Label::new(`
- L360 · {} EDHM is installed ({} game folder). It colours the HUD with its own shaders and needs this setting left at the standard orange: use EDHM's own colour settings instead, and expect EDHM-UI…
- L369 · `.on_hover_text(g.folder.display().to_string());`
- L376 · {} Apply to Elite Dangerous
- L379 · Undo changes — `if widgets::button(ui, "Undo changes").clicked() {`
- L384 · Pick a theme or adjust the colours, then apply them here. — `ui.label(RichText::new("Pick a theme or adjust the colours, then apply them here.").size(size::FOOTNOTE).color(pal::DIM));`
- L386 · Read the file again
- L394 · Not applied yet. — `ui.label(RichText::new("Not applied yet.").size(size::FOOTNOTE).color(pal::WARN));`
- L396 · The game is running: it reads these colours only when it starts, so they appear after you quit to the desktop and start it again. · The game reads these colours when it starts.
- L397 · `ui.add(egui::Label::new(RichText::new(restart).size(size::FOOTNOTE).color(pal::DIM)).wrap());`
- L401 · Your file as it was before Praetorium first changed it is kept next to it. — `ui.add(egui::Label::new(RichText::new("Your file as it was before Praetorium first changed it is kept next to it.").size(size::FOOTNOTE).color(pal::DIM)).wrap()).on_hove…`
- L407 · Start from — `card(ui, "Start from", |ui| {`
- L412 · `if chip(ui, p.name, colour(&p.matrix, palette::ORANGE.rgb), selected).on_hover_text(p.note).clicked() {`
- L419 · Your theme. Right-click to delete it. — `let r = chip(ui, &t.name, colour(&t.matrix, palette::ORANGE.rgb), selected).on_hover_text("Your theme. Right-click to delete it.");`
- L424 · {} Delete \"{}\" — `if ui.button(format!("{} Delete \"{}\"", icon::TRASH, t.name)).clicked() {`
- L439 · `card_with(`
- L441 · Adjust
- L444 · Simple · Matrix — `if widgets::segmented(ui, &mut mode, &[(Mode::Simple, "Simple"), (Mode::Matrix, "Matrix")]) {`
- L463 · Share and keep — `card(ui, "Share and keep", |ui| {`
- L466 · Name this theme — `ui.add(egui::TextEdit::singleline(&mut st.theme_name).hint_text("Name this theme").desired_width(w).margin(egui::Margin::symmetric(10, 6)));`
- L468 · Save theme
- L479 · {} Copy as XML · The three <Matrix…> lines commanders share on forums — `if widgets::button(ui, &format!("{} Copy as XML", icon::COPY)).on_hover_text("The three <Matrix…> lines commanders share on forums").clicked() {`
- L480 · `ui.ctx().copy_text(edit.to_snippet());`
- L481 · Copied the three matrix lines to the clipboard.
- L484 · Use a theme someone shared
- L486 · Paste the <MatrixRed>, <MatrixGreen> and <MatrixBlue> lines — `ui.add(egui::TextEdit::multiline(&mut st.paste).hint_text("Paste the <MatrixRed>, <MatrixGreen> and <MatrixBlue> lines").desired_rows(3).desired_width(f32::INFINITY).fon…`
- L489 · Use it
- L496 · No <MatrixRed>-style lines with three numbers found. — `ui.label(RichText::new("No <MatrixRed>-style lines with three numbers found.").size(size::FOOTNOTE).color(pal::WARN));`

### simple

[Source lines 505–534](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/hud.rs#L505-L534)

- L506 · Colour — `ui.label(RichText::new("Colour").color(pal::TEXT));`
- L509 · `group(ui, |g| {`
- L510 · Saturation — `g.row("Saturation", "", |ui| {`
- L512 · %
- L516 · Brightness · Below 100 % dims the whole HUD — `g.row("Brightness", "Below 100 % dims the whole HUD", |ui| {`
- L518 · %
- L523 · Reset adjustments — `if st.adjust != Adjust::default() && widgets::button(ui, "Reset adjustments").clicked() {`
- L527 · Turning the colour moves the HUD's orange round the wheel; hostile red, friendly green and shield blue keep their colours while \"Keep hostile red…\" is on. — `footnote(ui, "Turning the colour moves the HUD's orange round the wheel; hostile red, friendly green and shield blue keep their colours while \"Keep hostile red…\" is on…`
- L529 · Turning the colour moves every HUD colour round the wheel together, so hostile red and shield blue change too: check them in the preview. — `footnote(ui, "Turning the colour moves every HUD colour round the wheel together, so hostile red and shield blue change too: check them in the preview.");`

### protect_controls

[Source lines 535–591](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/hud.rs#L535-L591)

- L536 · Keep hostile red, friendly green and shield blue
- L537 · `let open_cockpit = group(ui, |g| match &st.hook {`
- L539 · Your theme then colours only the HUD's orange. — `g.switch(&mut st.protect.on, TITLE, "Your theme then colours only the HUD's orange.");`
- L542 · Needs Praetorium's graphics hook, which the Cockpit lights tab installs. Its dimmer can be switched off there if you only want this.
- L543 · Needs Praetorium to manage the graphics hook in the game folder: Cockpit lights › Let Praetorium manage it.
- L544 · Can't be used with EDHM: it needs Praetorium's graphics hook, and EDHM already holds the game's d3d11.dll.
- L545 · Can't be used with the other 3Dmigoto mod in the game folder: it needs Praetorium's graphics hook, and the two can't share the game's d3d11.dll.
- L546 · Needs Elite Dangerous's folder.
- L547 · Needs Elite Dangerous's folder. {}
- L555 · `if crate::folders::choose_game_folder(ui, &mut st.picker, &mut dir) {`
- L564 · {} Not calibrated yet: until the Cockpit lights tab has calibrated the graphics hook, the game has no HUD fix to load and your theme still colours every HUD colour. — `ui.add(egui::Label::new(RichText::new(format!("{} Not calibrated yet: until the Cockpit lights tab has calibrated the graphics hook, the game has no HUD fix to load and…`
- L567 · Options
- L570 · `group(ui, |g| {`
- L571 · Most green · In the HUD's orange, as a share of its red. Yellower colours keep theirs.
- L572 · Most blue · As a share of red. Bluer colours, such as pinks, keep theirs.
- L573 · Least green · As a share of red. Redder colours, such as hostile red, keep theirs.
- L575 · Frontier documents none of this: adjust if hostile contacts still change colour or parts of the HUD stay orange. — `footnote(ui, "Frontier documents none of this: adjust if hostile contacts still change colour or parts of the HUD stay orange.");`
- L577 · Back to the defaults — `if st.protect != defaults && widgets::button(ui, "Back to the defaults").clicked() {`

### why_not

[Source lines 592–605](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/hud.rs#L592-L605)

- L595 · `ui.add(egui::Label::new(RichText::new(title).size(size::BODY).color(pal::TEXT)).wrap());`
- L596 · `ui.add(egui::Label::new(RichText::new(detail).size(size::FOOTNOTE).color(pal::DIM)).wrap());`
- L601 · Go to Cockpit lights {} — `widgets::button(ui, &format!("Go to Cockpit lights {}", icon::ARROW_RIGHT)).clicked()`

### share

[Source lines 606–617](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/hud.rs#L606-L617)

- L607 · `g.row(title, detail, |ui| {`
- L609 · % — `let r = ui.add(egui::DragValue::new(&mut pct).range(0.0..=100.0).speed(0.1).fixed_decimals(1).suffix(" %"));`

### hue_strip

[Source lines 618–647](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/hud.rs#L618-L647)

- L644 · `resp.on_hover_text(format!("{:.0}°", st.adjust.hue));`

### matrix_grid

[Source lines 648–672](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/hud.rs#L648-L672)

- L649 · Each row says where one colour of the standard HUD goes: how much of it is shown as red, green and blue. — `ui.add(egui::Label::new(RichText::new("Each row says where one colour of the standard HUD goes: how much of it is shown as red, green and blue.").size(size::FOOTNOTE).co…`
- L653 · hud-matrix
- L654 · `ui.label("");`
- L655 · Red · Green · Blue
- L656 · → {h}
- L659 · Red · Green · Blue
- L660 · {name} {} · <{}> in the file — `ui.label(RichText::new(format!("{name} {}", HudMatrix::ROW_NAMES[i])).color(pal::DIM)).on_hover_text(format!("<{}> in the file", HudMatrix::ROW_NAMES[i]));`
- L662 · `touched |= ui.add(egui::DragValue::new(v).range(-2.0..=2.0).speed(0.005).fixed_decimals(2)).changed();`

### limits_card

[Source lines 673–699](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/hud.rs#L673-L699)

- L674 · What this setting changes, and what it can't — `card(ui, "What this setting changes, and what it can't", |ui| {`
- L676 · One colour matrix for the whole interface: cockpit HUD, panels, scanner contacts, shields, station menus, the on-foot HUD and the portraits on mission boards (strong themes give them colour…
- L677 · Friend and foe colours move with everything else, which is why the preview warns when hostile and friendly contacts end up alike. \"Keep hostile red, friendly green and shield blue\" change…
- L678 · The main menu and the store's ship previews stay in the standard colours.
- L679 · It doesn't touch the cockpit's own lighting: dashboard lights and cabin glow keep their colour and brightness.
- L680 · The game reads it only at launch; there is no way to reload it while playing.
- L683 · `ui.add(egui::Label::new(RichText::new(format!("• {l}")).color(pal::TEXT)).wrap());`
- L685 · Elsewhere on this page — `section(ui, "Elsewhere on this page");`
- L687 · Cockpit lights: the game has no setting for them, so the Cockpit lights tab dims them with Praetorium's own dimmer.
- L688 · Glare and exposure: how bright lights glare and how the picture is exposed, in the same file as these colours.
- L689 · Colours for single HUD elements: the game's setting can't do them. Praetorium's graphics hook can keep hostile red, friendly green and shield blue out of a theme (the switch under In the ga…
- L692 · `ui.add(egui::Label::new(RichText::new(format!("• {l}")).color(pal::DIM)).wrap());`

### chip

[Source lines 714–724](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/hud.rs#L714-L724)

- L714 · `fn chip(ui: &mut Ui, text: &str, c: Color32, selected: bool) -> egui::Response {`

### swatches

[Source lines 725–743](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/hud.rs#L725-L743)

- L738 · `resp.on_hover_text(s.used_for);`

### preview

[Source lines 744–752](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/hud.rs#L744-L752)

- L744 · `fn preview(ui: &mut Ui, m: &HudMatrix, protect: Option<&Protect>) {`

### paint_hud

[Source lines 753–871](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/hud.rs#L753-L871)

- L791 · WANTED
- L799 · NAVIGATION
- L801 · Deciat · Sol · Colonia
- L831 · MASS LOCKED
- L854 · 62%
- L868 · DOCKING GRANTED · PAD 07

### slider

[Source lines 893–968](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/hud.rs#L893-L968)

- L894 · {:.0}{suffix} — `ui.add_sized([56.0, 20.0], egui::Label::new(RichText::new(format!("{:.0}{suffix}", *value)).color(pal::DIM)));`
- L895 · `ui.add(egui::Slider::new(value, range).show_value(false)).changed()`

## Glare and exposure, presets and protected apply/restore

[pages/glare.rs, lines 1–220](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/glare.rs#L1-L220)

### reload

[Source lines 32–47](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/glare.rs#L32-L47)

- L33 · GraphicsConfiguration.xml

### apply

[Source lines 48–63](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/glare.rs#L48-L63)

- L57 · Back to the game's own values the next time Elite Dangerous starts. · Saved. Elite Dangerous uses these values the next time it starts.

### controls

[Source lines 69–119](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/glare.rs#L69-L119)

- L72 · Glare and exposure — `card(ui, "Glare and exposure", |ui| {`
- L77 · `if widgets::pill(ui, selected, p.name).on_hover_text(p.note).clicked() {`
- L83 · `group(ui, |g| {`
- L84 · The game uses {}; lower means less glare around bright lights.
- L85 · Glare from lights — `g.row("Glare from lights", &detail, |ui| {`
- L87 · `ui.add_sized([44.0, 20.0], egui::Label::new(RichText::new(trim(v)).color(pal::DIM)));`
- L88 · Frontier publishes no range for this value; players use 1.0. — `if ui.add(egui::Slider::new(&mut v, 0.0..=2.0).show_value(false)).on_hover_text("Frontier publishes no range for this value; players use 1.0.").changed() {`
- L93 · Standard ACES curve — `g.row("Standard ACES curve", &curve_detail(&d), |ui| {`
- L94 · `if widgets::switch(ui, &mut standard).changed() {`
- L99 · Auto-exposure targets
- L101 · The three points of the picture's brightness the auto-exposure is set from. What each one means isn't documented; the game uses {}. — `ui.add(egui::Label::new(RichText::new(format!("The three points of the picture's brightness the auto-exposure is set from. What each one means isn't documented; the game…`
- L106 · `touched |= ui.add(egui::DragValue::new(v).range(0.0..=1.0).speed(0.005).max_decimals(3)).changed();`
- L116 · Changes the whole picture, not only the cockpit: space, stations and planets too. — `footnote(ui, "Changes the whole picture, not only the cockpit: space, stations and planets too.");`

### apply_bar

[Source lines 120–154](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/glare.rs#L120-L154)

- L124 · In the game: its own values. · In the game: {}.
- L125 · `ui.label(RichText::new(text).font(display(size::BODY)).color(pal::TEXT));`
- L136 · {} Apply to Elite Dangerous
- L139 · Undo changes — `if widgets::button(ui, "Undo changes").clicked() {`
- L148 · Not applied yet. — `ui.label(RichText::new("Not applied yet.").size(size::FOOTNOTE).color(pal::WARN));`
- L150 · The game is running: it reads these values only when it starts, so quit to the desktop and start it again. · The game reads these values when it starts.
- L151 · `ui.add(egui::Label::new(RichText::new(restart).size(size::FOOTNOTE).color(pal::DIM)).wrap());`

### explain

[Source lines 155–183](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/glare.rs#L155-L183)

- L156 · What these settings do, and what they can't — `card(ui, "What these settings do, and what they can't", |ui| {`
- L158 · Odyssey's auto-exposure (brightness adaptation) reacts to the cockpit's own lights: with a bright dashboard in view, everything outside is drawn darker. Commanders have reported it on Front…
- L159 · It can't be switched off. What players change instead is how much glare bright lights produce and the shape of the tone curve, with the values on the left.
- L160 · Glare compensation: lower values reduce the peak brightness of glare from lights (CMDR Morbad, Frontier forums).
- L161 · Standard ACES curve: the widely used filmic curve. Compared with the game's own it draws darks and mid-tones brighter and leaves highlights alone, which offsets some of the darkening.
- L162 · These are the game's own tone-mapping values (HDRNode_Reference). Frontier doesn't document them, so treat them as an experiment: if you don't like the result, pick Game default and apply.
- L165 · `ui.add(egui::Label::new(RichText::new(format!("• {l}")).color(pal::TEXT)).wrap());`
- L167 · Not here — `section(ui, "Not here");`
- L169 · The cockpit lamps keep their own brightness here: the game has no setting for them. The Cockpit lights tab dims them.
- L170 · Bloom, in the game's Graphics options, sets how much bright lights glow; Off removes that glow altogether.
- L173 · `ui.add(egui::Label::new(RichText::new(format!("• {l}")).color(pal::DIM)).wrap());`
- L177 · The game's own values are read from {p}.
- L178 · The game's install wasn't found, so the values the game shipped with in 4.4 are shown as its own.
- L180 · `footnote(ui, &from);`

### describe

[Source lines 184–199](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/glare.rs#L184-L199)

- L188 · glare {}
- L191 · standard ACES curve · ACES curve {}
- L194 · auto-exposure targets {}

### curve_detail

[Source lines 200–207](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/glare.rs#L200-L207)

- L203 · The game already uses this curve.
- L205 · Darks about {dark:.1}× and mid-tones {mid:.1}× as bright as with the game's curve; highlights the same.

## Cockpit lights, setup/repair, confirmation, calibration and settings

[pages/cockpit.rs, lines 1–692](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/cockpit.rs#L1-L692)

### key_names

[Source lines 116–135](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/cockpit.rs#L116-L135)

- L119 · {} and {last}

### key_clashes

[Source lines 136–149](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/cockpit.rs#L136-L149)

- L138 · the game's Options folder wasn't found
- L141 · ControlSchemes

### clashes

[Source lines 150–171](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/cockpit.rs#L150-L171)

- L154 · Key_{key}
- L156 · `for a in b.iter().flat_map(|b| b.actions.iter()).filter(|a| a.inputs().any(|(_, i)| fires_with(i, &name))) {`

### fires_with

[Source lines 172–177](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/cockpit.rs#L172-L177)

- L173 · Keyboard
- L174 · Shift · Control · Alt · Win

### show

[Source lines 195–239](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/cockpit.rs#L195-L239)

- L205 · Installed. One step left: calibrate (below), so Praetorium can find your game's light shader.
- L211 · The download didn't work: {e}
- L225 · Could not check capture files: {e} Reopen or refresh the game folder to retry.
- L230 · Deleted {} of capture files: {}.
- L231 · Not all capture files could be deleted: {e}

### finish

[Source lines 240–255](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/cockpit.rs#L240-L255)

- L246 · and 1 HUD shader
- L247 · and {n} HUD shaders
- L249 · Calibrated: found the cockpit's light shader{hud} among the {} your game loaded. The dimmer works from the next game start.
- L251 · Not calibrated yet: {e}.

### controls

[Source lines 256–294](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/cockpit.rs#L256-L294)

- L257 · Cockpit-light dimmer — `card(ui, "Cockpit-light dimmer", |ui| {`
- L260 · The dimmer goes into Elite Dangerous's folder. · The dimmer goes into Elite Dangerous's folder. {}
- L261 · `ui.add(egui::Label::new(RichText::new(why).color(pal::DIM)).wrap());`
- L262 · `if crate::folders::choose_game_folder(ui, &mut st.picker, &mut dir) {`
- L271 · EDHM is installed in the game folder. · Another 3Dmigoto mod is installed in the game folder.
- L272 · `ui.label(RichText::new(what).font(display(size::BODY)).color(pal::TEXT));`
- L273 · Praetorium leaves it alone: two mods can't share the game's d3d11.dll. To use Praetorium's dimmer instead, remove that mod first. — `ui.add(egui::Label::new(RichText::new("Praetorium leaves it alone: two mods can't share the game's d3d11.dll. To use Praetorium's dimmer instead, remove that mod first."…`
- L283 · `ui.add(egui::Label::new(RichText::new(&path).size(size::FOOTNOTE).color(pal::DIM)).truncate()).on_hover_text(path);`
- L289 · macos
- L290 · On macOS this is untested. CrossOver (which NotProton and Whisky build on) runs Direct3D 11 through D3DMetal or DXVK and may skip the d3d11.dll in the game folder: if calibrating finds no s…
- L292 · On Linux this is untested. Proton brings its own d3d11.dll (DXVK) and may skip the one in the game folder: if calibrating finds no shaders, add WINEDLLOVERRIDES=\"d3d11,d3dcompiler_47=n,b\"…

### not_installed

[Source lines 295–350](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/cockpit.rs#L295-L350)

- L296 · Dims your cockpit's own lights (lamps, panel glow, indicator lights) and nothing else: stations, carriers, planets and the HUD stay as they are. — `ui.add(egui::Label::new(RichText::new("Dims your cockpit's own lights (lamps, panel glow, indicator lights) and nothing else: stations, carriers, planets and the HUD sta…`
- L299 · {} Install the dimmer
- L305 · Before you install — `section(ui, "Before you install");`
- L307 · Praetorium downloads 3Dmigoto {} (4.7 MB) from its official GitHub release and checks it against a pinned checksum. 3Dmigoto is an open-source (GPL-3.0) graphics modding tool; Praetorium us…
- L308 · It puts d3d11.dll, d3dcompiler_47.dll, {}, {} and a ShaderFixes folder next to EliteDangerous64.exe, in the folder below. Remove takes them out again.
- L309 · Then you calibrate once: start the game, get into your cockpit, quit. Praetorium finds the light shader among the ones your game loaded and keeps a fix for exactly that one.
- L311 · While you play, {} (pressed without Shift, Ctrl or Alt) switch and set the dimmer. None of the game's built-in control presets uses them, and the game's screenshot key (F10) is left alone.…
- L314 · No game file is changed: 3Dmigoto swaps the light shader in memory while the game runs. Frontier tolerates 3Dmigoto mods (commanders have used them for years) but has never approved them.
- L320 · `ui.add(egui::Label::new(RichText::new(format!("• {p}")).color(pal::TEXT)).wrap());`
- L323 · The game is running: calibrating starts with its next start, so quit it after installing. — `ui.label(RichText::new("The game is running: calibrating starts with its next start, so quit it after installing.").size(size::FOOTNOTE).color(pal::WARN));`
- L328 · `ui.spinner();`
- L329 · Downloading and checking 3Dmigoto… — `ui.label(RichText::new("Downloading and checking 3Dmigoto…").color(pal::DIM));`
- L331 · {} Download and install
- L342 · Cancel — `if widgets::button(ui, "Cancel").clicked() {`

### repairs

[Source lines 351–390](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/cockpit.rs#L351-L390)

- L357 · `egui::Label::new(`
- L359 · {} This install still uses the patterns of Praetorium 0.3.0, which the game runs on every shader it loads. They crash the game when it loads the newer fleet carriers. The update replaces th…
- L368 · 3Dmigoto's d3d11.dll isn't in the game folder (renamed or deleted), so the game runs without the hook: no dimmer. — `ui.add(egui::Label::new(RichText::new("3Dmigoto's d3d11.dll isn't in the game folder (renamed or deleted), so the game runs without the hook: no dimmer.").color(pal::WAR…`
- L371 · Update, put the hook back and calibrate
- L372 · Update and calibrate
- L373 · Put the hook back
- L375 · {} {label}
- L379 · Updated. Now calibrate: start the game, get into your cockpit somewhere quiet, then quit to the desktop.
- L380 · The hook is back: it runs from the next game start.
- L381 · There's no official d3d11.dll to put back (it was deleted or isn't 3Dmigoto's). Remove, then install the dimmer again.

### calibration

[Source lines 397–459](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/cockpit.rs#L397-L459)

- L398 · Calibration — `section(ui, "Calibration");`
- L401 · Start the game (if it's running, quit it first: it reads the setting when it starts).
- L402 · Get into your cockpit somewhere quiet: docked, or in open space. Stay away from the newer fleet carriers while calibrating.
- L403 · Quit to the desktop. Praetorium finishes the calibration when the game closes (or click Finish).
- L408 · The dimmer is off while calibrating. Shaders recorded so far: {}. — `ui.label(RichText::new(format!("The dimmer is off while calibrating. Shaders recorded so far: {}.", st.recorded)).size(size::FOOTNOTE).color(pal::DIM));`
- L410 · {} Finish calibration
- L411 · Works while the game runs too, once you have been in your cockpit; the fix takes effect from the next game start. · Uses the shaders the game recorded.
- L412 · Start the game and get into your cockpit first. — `if finish_button.on_hover_text(tip).on_disabled_hover_text("Start the game and get into your cockpit first.").clicked() {`
- L415 · Cancel · Stop calibrating; the previous fixes (if any) come back — `if widgets::button(ui, "Cancel").on_hover_text("Stop calibrating; the previous fixes (if any) come back").clicked() {`
- L417 · Calibration cancelled.
- L429 · %d %b %Y
- L432 · , 1 HUD shader
- L433 · , {n} HUD shaders
- L435 · Calibrated on {when} for game {} ({}): light shader found{}{hud}. · ({} versions) — `ui.label(RichText::new(format!("Calibrated on {when} for game {} ({}): light shader found{}{hud}.", c.game_version, c.game_build, if c.lights.len() > 1 { format!(" ({} v…`
- L438 · {} The game has been updated since ({version}, {}). If the update changed the light shader, the dimmer is off until you calibrate again; the game itself is fine either way. — `egui::Label::new(RichText::new(format!("{} The game has been updated since ({version}, {}). If the update changed the light shader, the dimmer is off until you calibrate…`
- L444 · Not calibrated yet: the dimmer (and the HUD colour protection) stay off until Praetorium has found your game's shaders. — `ui.add(egui::Label::new(RichText::new("Not calibrated yet: the dimmer (and the HUD colour protection) stay off until Praetorium has found your game's shaders.").color(pa…`
- L447 · Calibrate again · Calibrate
- L448 · {} {label} · {} {label} — `let clicked = if outdated || st.calibration.is_none() { widgets::primary_button(ui, &format!("{} {label}", icon::CROSSHAIR)) } else { widgets::button(ui, &format!("{} {l…`
- L449 · For one game session the game records the shaders it loads; Praetorium then finds the ones it needs — `.on_hover_text("For one game session the game records the shaders it loads; Praetorium then finds the ones it needs")`
- L453 · Calibrating: follow the steps above.

### installed

[Source lines 460–617](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/cockpit.rs#L460-L617)

- L462 · The test version you put in by hand is installed. — `ui.label(RichText::new("The test version you put in by hand is installed.").font(display(size::BODY)).color(pal::TEXT));`
- L464 · `egui::Label::new(`
- L465 · Let Praetorium manage the recognized hook with your settings. Existing unmanaged shader files stay in place. An overlapping shader must be moved aside before calibration can write its fix.
- L470 · {} Let Praetorium manage it
- L476 · Done: Praetorium manages the dimmer now. One step left: calibrate (below).
- L486 · Installed — `ui.label(RichText::new("Installed").font(display(size::BODY)).color(pal::TEXT));`
- L502 · `group(ui, |g| {`
- L503 · Dim the cockpit lights · Off keeps 3Dmigoto installed but changes nothing. — `g.switch(&mut st.edit.on, "Dim the cockpit lights", "Off keeps 3Dmigoto installed but changes nothing.");`
- L504 · Light kept · 0 % switches the cockpit lights off. — `g.row("Light kept", "0 % switches the cockpit lights off.", |ui| {`
- L506 · %
- L510 · Reach · Lights closer to your eyes than this are dimmed. About 5 m covers most cockpits; big ships need more. — `g.row("Reach", "Lights closer to your eyes than this are dimmed. About 5 m covers most cockpits; big ships need more.", |ui| {`
- L518 · {} Save
- L525 · Saved. The game uses it the next time it starts; {} change it while you play.
- L531 · {} Remove — `if widgets::button(ui, &format!("{} Remove", icon::TRASH)).clicked() {`
- L536 · Remove 3Dmigoto from the game folder? The dimmer goes, and HUD colours stops keeping hostile red, friendly green and shield blue.
- L538 · Remove 3Dmigoto and the dimmer from the game folder?
- L540 · `ui.add(egui::Label::new(RichText::new(question).color(pal::WARN)).wrap());`
- L541 · Remove — `if widgets::button(ui, "Remove").clicked() {`
- L543 · Removed. From the next game start the cockpit lights are back to normal and your HUD theme colours every HUD colour again.
- L544 · Removed. The cockpit lights are back to normal the next time the game starts.
- L545 · Removed, except {}: changed since Praetorium installed it, so it was left in place.
- L546 · {e}. Quit the game first: it keeps these files open.
- L552 · Cancel — `if widgets::button(ui, "Cancel").clicked() {`
- L558 · Not saved yet. — `ui.label(RichText::new("Not saved yet.").size(size::FOOTNOTE).color(pal::WARN));`
- L567 · Capture files from the setup are still in the game folder ({}). — `ui.label(RichText::new(format!("Capture files from the setup are still in the game folder ({}).", megabytes(leftover))).color(pal::DIM));`
- L568 · Frame captures (FrameAnalysis-…) and the game's shaders as 3Dmigoto exported them (ShaderCache), written while the dimmer was being worked out. The dimmer doesn't use them.
- L569 · {} Delete them — `if widgets::button(ui, &format!("{} Delete them", icon::TRASH)).on_hover_text(tip).clicked() {`
- L577 · `ui.spinner();`
- L578 · Deleting the capture files… — `ui.label(RichText::new("Deleting the capture files…").color(pal::DIM));`
- L581 · Keys in the game — `section(ui, "Keys in the game");`
- L586 · `ui.label(RichText::new(*what).color(pal::DIM));`
- L589 · {} {text} — `ui.add(egui::Label::new(RichText::new(format!("{} {text}", icon::WARNING)).size(size::FOOTNOTE).color(pal::WARN)).wrap());`
- L592 · {key} is also {game}, which isn't among its controls: pressing it does both.
- L594 · `if let Some(c) = clash.filter(|c| !c.actions.is_empty()) {`
- L595 · {key} is bound in your game controls too: {}. Pressing it does both, so give the game's action another key (Options › Controls in the game).
- L600 · `egui::Label::new(`
- L602 · {} These are an earlier version's keys: the light kept was on F10, the game's screenshot key, so every screenshot changed it too. Save to move the keys to {}: F7 steps the light kept, F8 th…
- L613 · {} Couldn't check these keys against the control presets the game uses ({e}). — `ui.add(egui::Label::new(RichText::new(format!("{} Couldn't check these keys against the control presets the game uses ({e}).", icon::WARNING)).size(size::FOOTNOTE).color…`
- L615 · The keys work while the game window is in front, without Shift, Ctrl or Alt held; what they set lasts until the game closes. Praetorium can't keep a key from the game: the game gets every p… — `footnote(ui, "The keys work while the game window is in front, without Shift, Ctrl or Alt held; what they set lasts until the game closes. Praetorium can't keep a key fr…`

### explain

[Source lines 618–642](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/cockpit.rs#L618-L642)

- L619 · What the dimmer does, and what it can't — `card(ui, "What the dimmer does, and what it can't", |ui| {`
- L621 · The game has no setting for its cockpit lights. 3Dmigoto, a Direct3D 11 hook that sits next to the game, lets Praetorium change one step of how the game lights the cockpit: lights within th…
- L622 · Only the cockpit's own lights change. Stations, carriers, planets, the HUD and everything else stay exactly as the game draws them.
- L623 · Calibration: for one session the game records the shaders it loads; Praetorium finds the light shader among them by what its code looks like and keeps a fix for exactly that shader, by its…
- L624 · After a game update that changes the light shader, the fingerprint no longer matches: the dimmer simply stays off until you calibrate again, and Praetorium tells you when the game has been…
- L625 · The fixes are made on your PC from your game and never leave it.
- L626 · Settings saved here apply the next time the game starts; F9, F7 and F8 change them while you play, and the game gets those presses too.
- L627 · The same install is the graphics hook HUD colours needs to keep hostile red, friendly green and shield blue out of a theme. If you only want that, switch the dimmer off here.
- L628 · It can't run alongside EDHM or another 3Dmigoto mod: they all need the game's d3d11.dll.
- L629 · Frontier tolerates mods like this but has never approved them.
- L635 · `ui.add(egui::Label::new(RichText::new(format!("• {l}")).color(pal::TEXT)).wrap());`
- L638 · {} 3Dmigoto on GitHub — `ui.hyperlink_to(format!("{} 3Dmigoto on GitHub", icon::ARROW_SQUARE_OUT), dimmer::MIGOTO_SOURCE);`

### slider

[Source lines 643–692](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/cockpit.rs#L643-L692)

- L644 · {:.*}{suffix} — `ui.add_sized([56.0, 20.0], egui::Label::new(RichText::new(format!("{:.*}{suffix}", decimals, *value)).color(pal::DIM)));`
- L645 · `ui.add(egui::Slider::new(value, range).show_value(false)).changed()`
