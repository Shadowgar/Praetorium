# Bindings source items

These spans pin the alpha.14 interface at `fe76f6efac9a2bb06d1cc9a853518498a0929fdc`. Entries list literal labels, choices, messages and selected binding expressions. A source line with a formatter or generated row includes its underlying data, conditions, default state and available actions. The linked full span governs each item and captures dynamic values and branches that do not have a literal label. Short excerpts omit source formatting.

For each item, apply the destination row in the [mandatory UI parity register](../UI_PARITY_REGISTER.md). The same-page region and checks in that row apply to each linked span. Preserve original trigger/visibility and keyboard/pointer access. Runtime parity evidence is pending DESIGN-02.

## Preset, status, context, table, conflicts and exported reference card

[pages/bindings.rs, lines 1–298](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/bindings.rs#L1-L298)

### Declarations and enclosing branches

[Source lines 1–42](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/bindings.rs#L1-L42)

- L13 · Praetorium only reads your bindings: it never changes them. Change them in the game (Options › Controls).

### load

[Source lines 43–76](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/bindings.rs#L43-L76)

- L47 · The game's Options folder wasn't found (on Linux or macOS: set the journal folder in Settings to the one in the game's Wine prefix)
- L57 · {name} isn't in your Bindings folder. If it's one of the game's built-in presets (such as KeyboardMouseOnly), it's in the game's folder, which Praetorium didn't find.
- L59 · {name} is neither in your Bindings folder nor among the game's built-in presets.
- L60 · Praetorium couldn't read them: {e}.
- L64 · one of the presets the game uses · the preset in your Bindings folder changed last
- L65 · {} ({how})

### builtin_dirs

[Source lines 77–81](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/bindings.rs#L77-L81)

- L78 · ControlSchemes — `nexus_hud::install::installs().into_iter().map(|i| i.folder.join("ControlSchemes")).filter(|cs| cs.is_dir()).collect()`

### active_list

[Source lines 82–90](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/bindings.rs#L82-L90)

- L85 · {} for all its controls

### show

[Source lines 91–298](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/bindings.rs#L91-L298)

- L98 · {} Reload — `if ui.button(format!("{} Reload", icon::ARROW_CLOCKWISE)).clicked() {`
- L102 · {} Printable reference card · Writes an HTML card and opens it in your browser — `&& ui.button(format!("{} Printable reference card", icon::PRINTER)).on_hover_text("Writes an HTML card and opens it in your browser").clicked() {`
- L104 · bindings-refcard.html
- L108 · file:///{}
- L109 · `ui.ctx().open_url(egui::OpenUrl::new_tab(url));`
- L112 · Could not write card: {e}
- L116 · `ui.label(RichText::new(p).small().color(pal::DIM));`
- L123 · Couldn't read your bindings — `empty(ui, icon::GAME_CONTROLLER, "Couldn't read your bindings", e);`
- L126 · `if crate::folders::choose_game_folder(ui, &mut st.picker, &mut dir) {`
- L138 · These aren't the bindings your game uses — `let picked = widgets::card_tinted(ui, icon::WARNING, "These aren't the bindings your game uses", pal::WARN, |ui| {`
- L139 · its start file
- L140 · The game uses {} (from {start}). {}
- L141 · `ui.add(egui::Label::new(RichText::new(text).color(pal::TEXT)).wrap());`
- L142 · Shown instead: {}. The conflicts and missing essentials below are that preset's. {READ_ONLY}
- L143 · `ui.add(egui::Label::new(RichText::new(shown).size(size::FOOTNOTE).color(pal::DIM)).wrap());`
- L144 · `st.needs_game_folder && crate::folders::choose_game_folder(ui, &mut st.picker, &mut dir)`
- L155 · Active presets — `card(ui, "Active presets", |ui| {`
- L158 · `ui.label(RichText::new(cat.label()).color(pal::DIM));`
- L159 · `ui.label(RichText::new(loaded.dir.active_name(cat).unwrap_or("?")).color(pal::TEXT));`
- L162 · {} actions bound · {} bindings — `ui.label(RichText::new(format!("{} actions bound · {} bindings", r.totals.bound_actions, r.totals.bindings)).small().color(pal::DIM));`
- L163 · `ui.add(egui::Label::new(RichText::new(READ_ONLY).size(size::FOOTNOTE).color(pal::DIM)).wrap()).on_hover_text(loaded.dir.dir.display().to_string());`
- L167 · Health — `card(ui, "Health", |ui| {`
- L170 · conflicts — `crate::widgets::stat(ui, "conflicts", r.conflicts.len().to_string(), if r.conflicts.is_empty() { pal::GOOD } else { pal::BAD });`
- L172 · missing essentials — `crate::widgets::stat(ui, "missing essentials", essentials.to_string(), if essentials == 0 { pal::GOOD } else { pal::WARN });`
- L174 · recommended — `crate::widgets::stat(ui, "recommended", (r.missing.len() - essentials).to_string(), pal::DIM);`
- L179 · Devices — `card(ui, "Devices", |ui| {`
- L183 · {} · {} btn · {} axes — `badge(ui, &format!("{} · {} btn · {} axes", d.name, d.buttons, d.axes), col);`
- L193 · Conflicts — `card(ui, "Conflicts", |ui| {`
- L195 · None — nice. — `ui.label(RichText::new("None — nice.").color(pal::GOOD));`
- L199 · `badge(ui, &cf.input.display(), pal::BAD);`
- L206 · Missing essentials — `card(ui, "Missing essentials", |ui| {`
- L211 · `badge(ui, m.context.label(), pal::WARN);`
- L212 · `ui.label(RichText::new(m.label).color(pal::TEXT));`
- L216 · All essentials bound. — `ui.label(RichText::new("All essentials bound.").color(pal::GOOD));`
- L225 · Search actions or keys
- L226 · bindctx — `egui::ComboBox::from_id_salt("bindctx")`
- L227 · All contexts — `.selected_text(st.context.map(|c| c.label()).unwrap_or("All contexts"))`
- L229 · All contexts — `ui.selectable_value(&mut st.context, None, "All contexts");`
- L231 · `ui.selectable_value(&mut st.context, Some(c), c.label());`
- L234 · Only conflicts
- L237 · `let rows: Vec<_> = loaded`
- L241 · `.filter(|a| a.is_bound())`
- L243 · `.filter(|(_, i)| !i.legacy)`
- L244 · `.filter(|(_, i)| st.context.is_none_or(|c| i.context == c))`
- L245 · `.filter(|(a, _)| !st.only_problems || a.inputs().any(|(slot, _)| r.is_conflicted(&a.action, slot)))`
- L246 · `.filter(|(a, i)| {`
- L256 · `.column(Column::initial(110.0))`
- L257 · `.column(Column::initial(170.0))`
- L258 · `.column(Column::initial(260.0))`
- L259 · `.column(Column::initial(200.0))`
- L260 · `.column(Column::initial(200.0))`
- L261 · `.column(Column::remainder())`
- L262 · `.header(30.0, |mut h| {`
- L263 · Context · Category · Action · Primary · Secondary · Axis
- L264 · `h.col(|ui| {`
- L272 · `row.col(|ui| {`
- L273 · `ui.label(RichText::new(info.context.label()).color(pal::DIM));`
- L275 · `row.col(|ui| {`
- L276 · `ui.label(RichText::new(info.category.label()).color(pal::DIM));`
- L278 · `row.col(|ui| {`
- L279 · `ui.label(RichText::new(info.name.as_ref()).color(pal::TEXT));`
- L282 · `row.col(|ui| {`
- L289 · `row.col(|ui| {`
- L292 · (inverted) — `ui.label(RichText::new(format!("{}{}", ax.input.display(), if ax.inverted { " (inverted)" } else { "" })).color(if bad { pal::BAD } else { pal::CYAN }));`

## Existing game-directory picker control

[folders.rs, lines 153–196](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/folders.rs#L153-L196)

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
