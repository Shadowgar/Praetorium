# Missions source items

These spans pin the alpha.14 interface at `fe76f6efac9a2bb06d1cc9a853518498a0929fdc`. Entries list literal labels, choices, messages and selected binding expressions. A source line with a formatter or generated row includes its underlying data, conditions, default state and available actions. The linked full span governs each item and captures dynamic values and branches that do not have a literal label. Short excerpts omit source formatting.

For each item, apply the destination row in the [mandatory UI parity register](../UI_PARITY_REGISTER.md). The same-page region and checks in that row apply to each linked span. Preserve original trigger/visibility and keyboard/pointer access. Runtime parity evidence is pending DESIGN-02.

## Active missions, history/reward/restore and required goods

[pages/missions.rs, lines 1–684](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/missions.rs#L1-L684)

### shown

[Source lines 81–85](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/missions.rs#L81-L85)

- L82 · `history.iter().filter(move |r| cleared.is_none_or(|c| r.ts > c))`

### show

[Source lines 86–255](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/missions.rs#L86-L255)

- L90 · Massacre stack — {} — `card(ui, &format!("Massacre stack — {}", s.target_faction), |ui| {`
- L92 · kills remaining — `crate::widgets::stat(ui, "kills remaining", format!("{} / {}", s.kills_remaining, s.kills_total), pal::ACCENT);`
- L94 · missions — `crate::widgets::stat(ui, "missions", s.missions.to_string(), pal::TEXT);`
- L96 · total reward — `crate::widgets::stat(ui, "total reward", short_credits(s.total_reward), pal::GOLD);`
- L99 · target system — `crate::widgets::stat(ui, "target system", sys.clone(), pal::CYAN);`
- L103 · `bar(ui, done, pal::ACCENT, 10.0, None);`
- L105 · stack
- L107 · `ui.label(&g.faction);`
- L108 · {} missions — `ui.label(RichText::new(format!("{} missions", g.missions)).color(pal::DIM));`
- L109 · {}/{} kills — `ui.label(RichText::new(format!("{}/{} kills", g.kills_done, g.kills_needed)).color(if g.kills_done >= g.kills_needed { pal::GOOD } else { pal::TEXT }));`
- L110 · `ui.label(RichText::new(short_credits(g.reward)).color(pal::GOLD));`
- L114 · Each kill counts once for every issuing faction (its oldest open mission). The stack is done after the largest per-faction requirement. — `ui.label(RichText::new("Each kill counts once for every issuing faction (its oldest open mission). The stack is done after the largest per-faction requirement.").small()…`
- L120 · Active missions ({}) — `card(ui, &format!("Active missions ({})", gs.missions.active.len()), |ui| {`
- L122 · No active missions — `empty(ui, icon::TARGET, "No active missions", "");`
- L129 · {st} ({sys})
- L137 · expired
- L143 · Complete — hand in
- L145 · {}/{} kills
- L147 · {}/{} delivered
- L151 · {p} passengers
- L157 · Mission · Faction · Destination · Reward · Expires · Progress — `let heads = ["Mission", "Faction", "Destination", "Reward", "Expires", "Progress"];`
- L161 · wing
- L188 · `.column(Column::exact(text[0]))`
- L189 · `.column(Column::exact(text[1]))`
- L190 · `.column(Column::exact(text[2]))`
- L191 · `.column(Column::exact(want[3]))`
- L192 · `.column(Column::exact(want[4]))`
- L193 · `.column(Column::remainder().clip(true))`
- L194 · `.header(30.0, |mut h| {`
- L196 · `h.col(|ui| {`
- L204 · `row.col(|ui| {`
- L208 · `ui.add(egui::Label::new(&m.title).truncate());`
- L211 · wing — `badge(ui, "wing", pal::CYAN);`
- L214 · `row.col(|ui| {`
- L215 · `ui.add(egui::Label::new(RichText::new(&m.faction).color(pal::DIM)).truncate());`
- L217 · `row.col(|ui| {`
- L218 · `ui.add(egui::Label::new(destination(m)).truncate());`
- L220 · `row.col(|ui| {`
- L221 · `ui.label(RichText::new(reward(m)).color(pal::GOLD));`
- L223 · `row.col(|ui| {`
- L225 · `ui.label(RichText::new(t).color(col));`
- L228 · `row.col(|ui| match progress(m) {`
- L230 · `badge(ui, &t, pal::GOOD);`
- L233 · `ui.label(RichText::new(t).color(col));`
- L236 · `ui.label(t);`
- L252 · Hide these missions from this list, so it starts fresh. Only from this list: the game, its journals and every other page of Praetorium still have them, and you can show them again.
- L253 · Bring back every mission you cleared from this list

### history

[Source lines 256–346](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/missions.rs#L256-L346)

- L268 · Clear — `if !list.is_empty() && button(ui, "Clear").on_hover_text(CLEAR_TIP).clicked() {`
- L272 · Recent mission history — `card_with(ui, "Recent mission history", right, |ui| {`
- L275 · A mission a wingmate shared and handed in isn't counted: the game writes nothing about it in your journal.
- L277 · None recorded. — `ui.label(RichText::new("None recorded.").color(pal::DIM));`
- L278 · `footnote(ui, shared);`
- L283 · History cleared · Missions you complete, fail or abandon from now on show here. — `empty(ui, icon::CHECK_CIRCLE, "History cleared", "Missions you complete, fail or abandon from now on show here.");`
- L286 · Undo · Bring back the missions you just cleared — `undo = button(ui, "Undo").on_hover_text("Bring back the missions you just cleared").clicked();`
- L290 · Show them again — `show_all = button(ui, "Show them again").on_hover_text(SHOW_AGAIN_TIP).clicked();`
- L293 · Show them again — `None => show_all = button(ui, "Show them again").on_hover_text(SHOW_AGAIN_TIP).clicked(),`
- L296 · `footnote(ui, &note);`
- L297 · `footnote(ui, shared);`
- L302 · mhist
- L304 · %d %b %H:%M — `ui.label(RichText::new(r.ts.to_local_string("%d %b %H:%M")).color(pal::FAINT));`
- L306 · completed
- L307 · failed
- L308 · abandoned
- L310 · `badge(ui, t, c);`
- L312 · `ui.label(RichText::new(paid).font(display(14.0)).color(col));`
- L313 · `ui.add(egui::Label::new(&r.title).truncate());`
- L318 · The newest {HISTORY_ROWS} of {}. — `footnote(ui, &format!("The newest {HISTORY_ROWS} of {}.", nexus_data::names::group_digits(list.len() as i64)));`
- L323 · `ui.label(RichText::new(&note).size(size::FOOTNOTE).color(pal::DIM));`
- L324 · Show them again — `show_all = button(ui, "Show them again").on_hover_text(SHOW_AGAIN_TIP).clicked();`
- L327 · `footnote(ui, shared);`

### hidden_note

[Source lines 347–357](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/missions.rs#L347-L357)

- L348 · mission · missions · are · them
- L350 · {} {missions} you cleared {are} hidden from this list only: the game, its journals and every other page of Praetorium still have {them}.

### paid

[Source lines 358–377](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/missions.rs#L358-L377)

- L361 · fined {}
- L362 · no reward

### text

[Source lines 379–409](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/missions.rs#L379-L409)

- L380 · `s.map(str::trim).filter(|s| !s.is_empty())`
- L386 · delivery · smuggle
- L400 · `let name = text(m.commodity.as_deref()).filter(|n| *n != symbol).map_or_else(|| nexus_data::commodities::display_name(symbol), str::to_string);`

### goods

[Source lines 410–436](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/missions.rs#L410-L436)

- L417 · Goods your missions ask for — `card(ui, "Goods your missions ask for", |ui| {`
- L418 · `crate::widgets::group(ui, |g| {`
- L420 · `g.row(&w.name, &w.missions.join(" · "), |ui| {`
- L421 · `st.get.button(ui, w.symbol);`
- L422 · `ui.label(RichText::new(format!("{} t", nexus_data::names::group_digits(w.tonnes))).color(pal::WARN));`
- L429 · What your missions ask you to source, mine or donate. A delivery's cargo is handed to you with the mission, so it isn't here. — `crate::widgets::footnote(ui, "What your missions ask you to source, mine or donate. A delivery's cargo is handed to you with the mission, so it isn't here.");`
