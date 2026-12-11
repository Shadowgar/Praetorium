# Dashboard source items

These spans pin the alpha.14 interface at `fe76f6efac9a2bb06d1cc9a853518498a0929fdc`. Entries list literal labels, choices, messages and selected binding expressions. A source line with a formatter or generated row includes its underlying data, conditions, default state and available actions. The linked full span governs each item and captures dynamic values and branches that do not have a literal label. Short excerpts omit source formatting.

For each item, apply the destination row in the [mandatory UI parity register](../UI_PARITY_REGISTER.md). The same-page region and checks in that row apply to each linked span. Preserve original trigger/visibility and keyboard/pointer access. Runtime parity evidence is pending DESIGN-02.

## Current dashboard, all seven baseline sections and conditional fields

[pages/dashboard.rs, lines 1–328](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/dashboard.rs#L1-L328)

### hero

[Source lines 25–28](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/dashboard.rs#L25-L28)

- L26 · `ui.add(egui::Label::new(RichText::new(text).font(display(size::TITLE)).color(pal::TEXT)).wrap());`

### sub

[Source lines 29–32](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/dashboard.rs#L29-L32)

- L30 · `ui.add(egui::Label::new(RichText::new(text.into()).size(size::CALLOUT).color(color)).wrap());`

### commander

[Source lines 33–76](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/dashboard.rs#L33-L76)

- L35 · Commander — `card_tinted(ui, icon::USER_CIRCLE, "Commander", pal::ACCENT, |ui| {`
- L36 · CMDR {}
- L38 · `ui.label(RichText::new(credits(c.credits)).font(display(size::HEADLINE)).color(pal::GOLD));`
- L40 · Clean — `badge(ui, l, if l == "Clean" { pal::GOOD } else { pal::BAD });`
- L43 · `badge(ui, &c.game_mode, pal::CYAN);`
- L47 · ranks
- L49 · `ui.label(RichText::new(k.label()).color(pal::DIM));`
- L50 · `ui.label(RichText::new(c.rank_name(k)).color(pal::TEXT));`
- L55 · {p}% to the next rank — `Some(p) => bar(ui, p as f32 / 100.0, pal::ACCENT, 5.0, None).on_hover_text(format!("{p}% to the next rank")),`
- L57 · Promoted since the game last reported your progress: it does again when you next log in. — `None => bar(ui, 0.0, pal::FAINT, 5.0, None).on_hover_text("Promoted since the game last reported your progress: it does again when you next log in."),`
- L65 · {} {} engineers unlocked
- L67 · {} Squadron: {}
- L69 · {} Applied to {}
- L72 · {} {} · rank {} · {} merits

### ship

[Source lines 77–137](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/dashboard.rs#L77-L137)

- L78 · Ship — `card_tinted(ui, icon::ROCKET_LAUNCH, "Ship", pal::BLUE, |ui| {`
- L80 · No ship information yet
- L88 · Not known yet
- L90 · 0 t capacity
- L94 · {level:.1} / {cap:.0} t
- L96 · Last known {level:.1} / {cap:.0} t
- L97 · {cap:.0} t capacity
- L102 · {:.0}%
- L106 · No cargo racks
- L109 · {used} / {cap} t
- L111 · {cap} t capacity
- L114 · Fuel · Hull · Cargo
- L116 · `ui.label(RichText::new(label).color(pal::DIM));`
- L118 · `ui.label(RichText::new(text).size(size::FOOTNOTE).color(pal::TEXT));`
- L123 · `bar(ui, fraction, color, 6.0, None);`
- L130 · max jump — `crate::widgets::stat(ui, "max jump", format!("{:.1} ly", s.max_jump_range), pal::ACCENT);`
- L131 · rebuy — `crate::widgets::stat(ui, "rebuy", short_credits(s.rebuy), pal::TEXT);`
- L132 · value — `crate::widgets::stat(ui, "value", short_credits(s.total_value()), pal::TEXT);`
- L134 · {} engineered modules

### location

[Source lines 138–197](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/dashboard.rs#L138-L197)

- L140 · Location — `card_tinted(ui, icon::MAP_PIN, "Location", pal::TEAL, |ui| {`
- L141 · Unknown
- L151 · locgrid
- L153 · Population — `kv(ui, "Population", nexus_data::names::compact_credits(i.population as i64));`
- L154 · Allegiance — `kv(ui, "Allegiance", i.allegiance.clone());`
- L155 · Government — `kv(ui, "Government", i.government.clone());`
- L156 · Economy · None — `kv(ui, "Economy", if i.second_economy.is_empty() || i.second_economy == "None" { i.economy.clone() } else { format!("{} / {}", i.economy, i.second_economy) });`
- L157 · Security — `kv(ui, "Security", i.security.clone());`
- L159 · Controlled by — `kv(ui, "Controlled by", f.clone());`
- L162 · Population · Unpopulated — `kv(ui, "Population", "Unpopulated");`
- L165 · Power — `kv(ui, "Power", format!("{} ({})", p, i.powerplay_state.clone().unwrap_or_default()));`
- L168 · From Sol — `kv(ui, "From Sol", format!("{:.1} ly", nexus_model::location::distance(pos, [0.0, 0.0, 0.0])));`
- L171 · `if let Some(st) = l.station.as_ref().filter(|_| l.docked) {`
- L175 · `badge(ui, &st.station_type, pal::CYAN);`
- L177 · Pads L{} M{} S{} — `badge(ui, &format!("Pads L{} M{} S{}", p.large, p.medium, p.small), pal::GRAY);`
- L179 · shipyard · Shipyard · outfitting · Outfitting · commodities · Market · engineer · Engineer · vistagenomics · Vista Genomics · exploration · Cartographics
- L181 · `badge(ui, label, pal::GOOD);`
- L188 · {} Target: {} ({}){} · · {j} jumps left
- L192 · 1 jump · {} jumps
- L193 · {} Route: {jumps} to {}

### session

[Source lines 198–221](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/dashboard.rs#L198-L221)

- L200 · This session — `card_tinted(ui, icon::TIMER, "This session", pal::PURPLE, |ui| {`
- L205 · time — `crate::widgets::stat(ui, "time", duration(dur), pal::TEXT);`
- L206 · jumps — `crate::widgets::stat(ui, "jumps", s.jumps.to_string(), pal::TEXT);`
- L207 · light years — `crate::widgets::stat(ui, "light years", format!("{:.0}", s.distance_ly), pal::TEXT);`
- L210 · sessgrid
- L211 · Bodies scanned / mapped — `kv(ui, "Bodies scanned / mapped", format!("{} / {}", s.bodies_scanned, s.bodies_mapped));`
- L212 · Organics analysed — `kv(ui, "Organics analysed", s.organics_analysed.to_string());`
- L213 · Missions completed — `kv(ui, "Missions completed", s.missions_completed.to_string());`
- L214 · Income — `kv(ui, "Income", RichText::new(short_credits(s.income)).color(pal::GOOD));`
- L215 · Spent — `kv(ui, "Spent", RichText::new(short_credits(-s.expenses)).color(pal::BAD));`
- L217 · Balance change — `kv(ui, "Balance change", RichText::new(short_credits(delta)).color(if delta >= 0 { pal::GOOD } else { pal::BAD }));`

### system

[Source lines 222–265](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/dashboard.rs#L222-L265)

- L223 · Current system — `card_tinted(ui, icon::PLANET, "Current system", pal::MINT, |ui| {`
- L225 · No scan data for this system yet.
- L232 · bodies scanned · {scanned}/{total} — `crate::widgets::stat(ui, "bodies scanned", if total > 0 { format!("{scanned}/{total}") } else { scanned.to_string() }, pal::TEXT);`
- L233 · value now — `crate::widgets::stat(ui, "value now", short_credits(sys.value()), pal::GOLD);`
- L234 · if mapped — `crate::widgets::stat(ui, "if mapped", short_credits(sys.potential_value()), pal::ACCENT);`
- L238 · `bar(ui, scanned as f32 / total as f32, pal::MINT, 6.0, None);`
- L243 · {} {} biological signals
- L245 · `let mut notable: Vec<_> = sys.bodies.values().filter(|b| b.has_scan).collect();`
- L253 · `ui.label(RichText::new(b.short_name(&sys.name)).color(pal::TEXT));`
- L254 · `ui.label(RichText::new(short_credits(b.value.mapped)).color(pal::GOLD));`
- L256 · `badge(ui, t.label(), pal::ACCENT);`
- L261 · Unsold cartographic data: {}
- L262 · Unsold exobiology: {}

### holdings

[Source lines 266–307](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/dashboard.rs#L266-L307)

- L267 · Holdings — `card_tinted(ui, icon::VAULT, "Holdings", pal::GOLD, |ui| {`
- L268 · holdgrid
- L269 · Ships owned — `kv(ui, "Ships owned", format!("{} ({})", gs.fleet.ships.len(), short_credits(gs.fleet.total_value())));`
- L271 · `kv(`
- L273 · Materials
- L275 · {} raw · {} mfd · {} enc
- L281 · Ship locker · {} items — `kv(ui, "Ship locker", format!("{} items", gs.inventory.ship_locker.total()));`
- L282 · Active missions — `kv(ui, "Active missions", gs.missions.active.len().to_string());`
- L289 · {glyph} {} — `ui.label(RichText::new(format!("{glyph} {}", crate::pages::carrier::carrier_name(kind, c))).font(display(size::HEADLINE)).color(pal::TEXT));`
- L290 · Squadron carrier ·
- L291 · {what}{} · Last confirmed: {} · {} t tritium · {} · unknown
- L300 · `for d in gs.colonisation.active_depots(nexus_journal::Timestamp::now()).filter(|d| !hidden_depots.contains(&d.market_id)).take(2) {`
- L302 · {} {} · {:.0}%
- L303 · `bar(ui, d.progress as f32, pal::GOOD, 6.0, None);`

### feed

[Source lines 308–328](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/dashboard.rs#L308-L328)

- L309 · Activity — `card_tinted(ui, icon::PULSE, "Activity", pal::PINK, |ui| {`
- L311 · Nothing yet. Events appear here as you play.
- L322 · %d %b %H:%M — `ui.add_sized([104.0, 20.0], egui::Label::new(RichText::new(f.ts.to_local_string("%d %b %H:%M")).size(size::FOOTNOTE).color(pal::DIM)));`
- L323 · `ui.add_sized([150.0, 20.0], egui::Label::new(RichText::new(&f.event).size(size::CALLOUT).color(pal::ACCENT_SOFT)).truncate());`
- L324 · `ui.add(egui::Label::new(RichText::new(&f.text).color(pal::TEXT)).wrap());`
