# Mining source items

These spans pin the alpha.14 interface at `fe76f6efac9a2bb06d1cc9a853518498a0929fdc`. Entries list literal labels, choices, messages and selected binding expressions. A source line with a formatter or generated row includes its underlying data, conditions, default state and available actions. The linked full span governs each item and captures dynamic values and branches that do not have a literal label. Short excerpts omit source formatting.

For each item, apply the destination row in the [mandatory UI parity register](../UI_PARITY_REGISTER.md). The same-page region and checks in that row apply to each linked span. Preserve original trigger/visibility and keyboard/pointer access. Runtime parity evidence is pending DESIGN-02.

## Sessions and sites, surface approach/radar, guide and site list

[pages/mining.rs, lines 1–1181](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/mining.rs#L1-L1181)

### note

[Source lines 97–101](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/mining.rs#L97-L101)

- L97 · `fn note(&self, k: SiteKey) -> &str {`

### number_deposits

[Source lines 172–182](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/mining.rs#L172-L182)

- L173 · `let mut new: Vec<usize> = (0..deposits.len()).filter(|&i| deposits[i].number == 0).collect();`
- L177 · `let top = deposits.iter().filter(|d| (d.system_address, d.body_id) == body).map(|d| d.number).max().unwrap_or(0);`

### new

[Source lines 207–215](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/mining.rs#L207-L215)

- L209 · where · where-route · where:

### show

[Source lines 216–242](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/mining.rs#L216-L242)

- L225 · Sessions and sites · Where to mine — `if let Some(t) = widgets::tabs(ui, st.tab, &[(Tab::Sites, "Sessions and sites"), (Tab::Where, "Where to mine")]) {`

### sessions_and_sites

[Source lines 243–278](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/mining.rs#L243-L278)

- L248 · `None => empty(`
- L251 · Not mining right now
- L252 · Fire a prospector limpet, or refine with the Rhino on a planet, and a live session starts: tonnes/hour, prospect quality, motherlodes.
- L257 · Surface radar — `changed |= card_tinted(ui, icon::CROSSHAIR, "Surface radar", pal::ACCENT, |ui| surface_radar(ui, &v, prefs));`
- L261 · Placing rigs — `card_tinted(ui, icon::CROSSHAIR, "Placing rigs", pal::ACCENT, |ui| rig_guide(ui, false));`
- L265 · SURFACE MINING SITES — `ui.label(RichText::new("SURFACE MINING SITES").font(display(14.0)).color(pal::ACCENT));`
- L270 · PREVIOUS SESSIONS — `ui.label(RichText::new("PREVIOUS SESSIONS").font(display(14.0)).color(pal::ACCENT));`

### session

[Source lines 279–329](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/mining.rs#L279-L329)

- L280 · Live session —
- L281 · `card(ui, &title, |ui| {`
- L286 · `r.on_hover_text(NOT_NAMED);`
- L290 · refined — `crate::widgets::stat(ui, "refined", format!("{} t", s.total_refined()), pal::ACCENT);`
- L292 · per hour — `crate::widgets::stat(ui, "per hour", format!("{:.1} t", s.tons_per_hour()), pal::GOOD);`
- L294 · duration — `crate::widgets::stat(ui, "duration", duration(s.duration_secs()), pal::TEXT);`
- L296 · prospected — `crate::widgets::stat(ui, "prospected", s.prospected.to_string(), pal::TEXT);`
- L299 · high / med / low — `crate::widgets::stat(ui, "high / med / low", format!("{h} / {m} / {l}"), pal::CYAN);`
- L303 · refined
- L305 · `ui.label(name);`
- L306 · `ui.label(RichText::new(format!("{n} t")).color(pal::ACCENT_SOFT));`
- L314 · {n}× {m} core — `badge(ui, &format!("{n}× {m} core"), pal::GOLD);`
- L321 · Best {m}: {p:.1}% — `ui.label(RichText::new(format!("Best {m}: {p:.1}%")).color(pal::DIM));`
- L327 · The game names a mining location only when your ship touches down or lifts off within 50 km of one. This time it named none: the Rhino was dropped while the ship hovered with no mining loca…

### site_title

[Source lines 330–339](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/mining.rs#L330-L339)

- L332 · Body {short}
- L334 · {body} · Mining location {n}
- L335 · {body} · location not named

### sites

[Source lines 340–382](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/mining.rs#L340-L382)

- L347 · `let filter = Some(prefs.commodity.as_str()).filter(|c| commodities.contains(c)).map(str::to_string);`
- L348 · `card(ui, "", |ui| {`
- L352 · All — `if widgets::pill(ui, filter.is_none(), "All").clicked() {`
- L357 · `if widgets::pill(ui, filter.as_deref() == Some(*c), c).clicked() {`
- L365 · `let shown = list.iter().filter(|s| filter.as_ref().is_none_or(|c| s.refined.contains_key(c)));`
- L372 · `footnote(`

### site_row

[Source lines 383–423](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/mining.rs#L383-L423)

- L385 · `ui.label(RichText::new(icon::MAP_PIN).color(pal::ACCENT));`
- L386 · `let title = ui.label(RichText::new(site_title(site)).font(display(size::HEADLINE)).color(pal::TEXT));`
- L388 · `title.on_hover_text(NOT_NAMED);`
- L391 · Plot a route there
- L394 · Copy the system name
- L395 · `ui.ctx().copy_text(site.system.clone());`
- L399 · 1 visit · {} visits
- L400 · {} · {visits} · last {} — `ui.label(RichText::new(format!("{} · {visits} · last {}", site.system, widgets::ago(site.last))).size(size::CAPTION).color(pal::DIM));`
- L407 · `ui.label(RichText::new(line).size(size::CAPTION).color(pal::DIM))`
- L408 · From your FSS or DSS scan of the body. \"At least\" when the game didn't name a location you worked here: it may be one of those it named. — `.on_hover_text("From your FSS or DSS scan of the body. \"At least\" when the game didn't name a location you worked here: it may be one of those it named.");`
- L410 · `let mut text = prefs.note(site.key).to_string();`
- L412 · Note: rigs that fit, density, worked out… — `.hint_text("Note: rigs that fit, density, worked out…")`
- L414 · mining-note

### locations_line

[Source lines 424–473](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/mining.rs#L424-L473)

- L429 · `let on_body = gs.mining.sites.keys().filter(|k| k.system_address == site.key.system_address && k.body_id == site.key.body_id);`
- L431 · at least {}
- L432 · {total} mining location{} on this body; you've worked {worked}

### radar_view

[Source lines 497–562](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/mining.rs#L497-L562)

- L500 · `let radius_m = st.planet_radius.filter(|r| *r > 0.0)?;`
- L507 · (mining location {n})
- L520 · `for (i, d) in prefs.deposits.iter().enumerate().filter(|(_, d)| on_body(d.key())) {`
- L522 · {} deposit{}
- L524 · `marks.push(Mark { number: Some(d.number).filter(|n| *n > 0), deposit: Some(i), outline, ..mark(MarkKind::Deposit, (d.lat, d.lon), tag, label, d.location) });`
- L526 · `let ship = gs.mining.here.as_ref().filter(|h| on_body(h.key)).and_then(|h| h.ship);`
- L528 · Ship · Your ship
- L530 · `for site in gs.mining.sites.values().filter(|s| on_body(s.key)) {`
- L532 · Landed · Where your ship landed last time{}

### fit

[Source lines 568–575](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/mining.rs#L568-L575)

- L570 · `let far = dists.iter().copied().filter(|d| *d <= near).fold(0.0, f64::max);`

### surface_radar

[Source lines 588–634](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/mining.rs#L588-L634)

- L591 · `const GUIDE: f32 = 290.0;`
- L596 · North up · a ring is the ground the Rhino refined on — `ui.label(RichText::new("North up · a ring is the ground the Rhino refined on").size(size::CAPTION).color(pal::DIM));`
- L623 · `footnote(`

### rig_guide

[Source lines 659–701](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/mining.rs#L659-L701)

- L661 · Placing rigs — `ui.label(RichText::new("Placing rigs").font(display(size::HEADLINE)).color(pal::TEXT));`
- L665 · Rigs need about {spacing} between them, and commanders report up to {MAX_RIGS} working at once. A round deposit takes: — `egui::Label::new(RichText::new(format!("Rigs need about {spacing} between them, and commanders report up to {MAX_RIGS} working at once. A round deposit takes:")).color(p…`
- L669 · rigs-fit
- L670 · Across
- L672 · `ui.label(RichText::new(distance_text(patch_width(n, RIG_SPACING_M).round())).color(pal::TEXT));`
- L675 · Rigs
- L677 · `ui.label(RichText::new(n.to_string()).font(display(size::BODY)).color(pal::ACCENT));`
- L682 · `footnote(`
- L684 · For six, one in the middle and five on a ring {spacing} out, evenly spaced. Deposits aren't round, so take the widths as a guide; a deposit's note keeps what really fitted.
- L686 · `footnote(`

### minimap

[Source lines 702–778](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/mining.rs#L702-L778)

- L703 · `let near: Vec<(&Mark, (f64, f64))> = v.marks.iter().filter(|m| !scale.beyond(m.dist_m)).map(|m| (m, east_north(m.dist_m, m.bearing))).collect();`

### map_bar

[Source lines 779–788](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/mining.rs#L779-L788)

- L781 · {} · rig spacing

### radar

[Source lines 789–870](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/mining.rs#L789-L870)

- L813 · {} · rings every {}
- L820 · `for o in v.marks.iter().filter(|m| !scale.beyond(m.dist_m)).filter_map(|m| m.outline.as_ref()) {`

### radar_list

[Source lines 908–946](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/mining.rs#L908-L946)

- L912 · radar-list
- L921 · `ui.label(RichText::new(glyph).color(col));`
- L923 · `ui.label(RichText::new(n.to_string()).font(display(size::BODY)).color(pal::TEXT));`
- L926 · `ui.label(RichText::new(&m.label).color(pal::TEXT));`
- L927 · {} · bearing {bearing:03}° — `ui.label(RichText::new(format!("{} · bearing {bearing:03}°", distance_text(m.dist_m))).color(pal::DIM));`
- L931 · Note: rigs that fit, density… — `.hint_text("Note: rigs that fit, density…")`
- L933 · deposit-note
- L937 · `ui.label("");`

## Where to mine, both search modes and results

[pages/where_to_mine.rs, lines 1–886](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/where_to_mine.rs#L1-L886)

### new

[Source lines 92–123](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/where_to_mine.rs#L92-L123)

- L95 · where
- L96 · where-route · Colonia
- L97 · where:
- L98 · where:
- L121 · No journal or feed says what a mining location holds: the game records what the Rhino's refinery made, not what was in the deposit. A ground, its odds and your own runs are leads, not promi…

### search

[Source lines 150–186](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/where_to_mine.rs#L150-L186)

- L160 · Bodies to mine — `card_tinted(ui, icon::MAGNIFYING_GLASS, "Bodies to mine", pal::ACCENT, |ui| {`
- L161 · Near you · Along a route — `widgets::segmented(ui, &mut st.mode, &[(Mode::Near, "Near you"), (Mode::Route, "Along a route")]);`
- L163 · `footnote(`
- L166 · Landable bodies with planetary mining locations around you, nearest first, from the scans commanders share.
- L167 · Stops on the way to a destination: in each stretch of the trip, the system nearby with the most mining locations.
- L176 · `footnote(`
- L178 · Mining-location counts come from FSS and DSS scans commanders share through EDDN (EDMC, EDDiscovery…), collected by Spansh. Only scans since the Rhino update (September 2026) carry them, so…
- L180 · `footnote(ui, &odds_note());`
- L181 · `footnote(ui, NO_PROMISE);`
- L182 · Body data © Spansh (spansh.co.uk) — `ui.label(RichText::new("Body data © Spansh (spansh.co.uk)").size(size::CAPTION).color(pal::FAINT));`

### label

[Source lines 195–199](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/where_to_mine.rs#L195-L199)

- L195 · `fn label(ui: &mut Ui, text: &str) {`
- L196 · `ui.label(RichText::new(text).color(pal::DIM));`

### option_text

[Source lines 200–203](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/where_to_mine.rs#L200-L203)

- L201 · {label} · you worked {worked}

### class_control

[Source lines 204–219](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/where_to_mine.rs#L204-L219)

- L205 · Class — `label(ui, "Class");`
- L206 · where-class — `egui::ComboBox::from_id_salt("where-class")`
- L208 · Any class
- L210 · Any class — `ui.selectable_value(&mut st.class, None, "Any class");`
- L212 · `let worked = own.iter().filter(|y| y.ground.is_some_and(|g| g.class == c)).map(|y| y.locations).sum();`
- L213 · `ui.selectable_value(&mut st.class, Some(c), option_text(c.label(), worked));`
- L217 · The body's class, as the game reports it. Your grounds shows what your own runs gave on each class and volcanism. — `.on_hover_text("The body's class, as the game reports it. Your grounds shows what your own runs gave on each class and volcanism.");`

### volcanism_control

[Source lines 220–235](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/where_to_mine.rs#L220-L235)

- L221 · Volcanism — `label(ui, "Volcanism");`
- L222 · where-volcanism — `egui::ComboBox::from_id_salt("where-volcanism")`
- L224 · Any volcanism — `.selected_text(st.volcanism.map_or("Any volcanism", |v| v.label()))`
- L226 · Any volcanism — `ui.selectable_value(&mut st.volcanism, None, "Any volcanism");`
- L228 · `let worked = own.iter().filter(|y| y.ground.is_some_and(|g| g.volcanism == v)).map(|y| y.locations).sum();`
- L229 · `ui.selectable_value(&mut st.volcanism, Some(v), option_text(v.label(), worked));`
- L233 · What the body's volcanism erupts, as the game reports it, minor or major alike. Silicate magma isn't offered: no body Spansh knows has it. — `.on_hover_text("What the body's volcanism erupts, as the game reports it, minor or major alike. Silicate magma isn't offered: no body Spansh knows has it.");`

### locations_control

[Source lines 236–240](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/where_to_mine.rs#L236-L240)

- L237 · Mining locations — `label(ui, "Mining locations");`
- L238 · `widgets::segmented(ui, &mut st.min_locations, &[(1, "1+"), (5, "5+"), (10, "10+"), (20, "20+")]);`

### material_control

[Source lines 241–256](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/where_to_mine.rs#L241-L256)

- L242 · Material — `label(ui, "Material");`
- L243 · where-material — `egui::ComboBox::from_id_salt("where-material")`
- L245 · Any material
- L247 · Any material — `ui.selectable_value(&mut st.material, None, "Any material");`
- L249 · `ui.selectable_value(&mut st.material, Some(m), m);`
- L253 · A material the Rhino mines. The grounds where it turned up show below, each body gets its odds of it, and with no class picked only the classes where it turned up are searched. — `.on_hover_text("A material the Rhino mines. The grounds where it turned up show below, each body gets its odds of it, and with no class picked only the classes where it…`

### and_list

[Source lines 257–266](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/where_to_mine.rs#L257-L266)

- L261 · {} and {last}

### material_grounds

[Source lines 267–290](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/where_to_mine.rs#L267-L290)

- L271 · {m} turned up on — `label(ui, &format!("{m} turned up on"));`
- L274 · {} of the {} locations read on {} listed it. Click to search this ground. — `let tip = format!("{} of the {} locations read on {} listed it. Click to search this ground.", s.listed, s.of, g.label().to_lowercase());`
- L275 · {} {:.0}% — `if widgets::pill(ui, on, &format!("{} {:.0}%", g.label(), s.pct())).on_hover_text(tip).clicked() {`
- L281 · `let none: Vec<&ground_odds::SurveyGround> = ground_odds::GROUNDS.iter().copied().filter(|g| g.share(m).listed == 0).collect();`
- L284 · `let names: Vec<String> = none.iter().map(|g| g.label().to_lowercase()).collect();`
- L285 · None of the {} locations read on {} listed it. — `footnote(ui, &format!("None of the {} locations read on {} listed it.", group_digits(i64::from(read)), and_list(&names)));`

### odds_cell

[Source lines 291–313](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/where_to_mine.rs#L291-L313)

- L297 · {:.0}% — `ui.label(RichText::new(format!("{:.0}%", s.pct())).font(display(size::CALLOUT)).color(pal::GOLD)).on_hover_text(format!(`
- L298 · {} of the {} locations read on its ground listed {material}; of this body's {}, {likely} would if they're like those
- L301 · {likely} of {} — `ui.label(RichText::new(format!("{likely} of {}", c.locations)).size(size::CAPTION).color(pal::DIM));`
- L304 · 0% · None of the {} locations read on its ground listed {material} — `ui.label(RichText::new("0%").color(pal::FAINT)).on_hover_text(format!("None of the {} locations read on its ground listed {material}", s.of));`
- L307 · The survey read no locations on its ground — `ui.label(RichText::new("?").color(pal::FAINT)).on_hover_text("The survey read no locations on its ground");`

### odds_line

[Source lines 325–337](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/where_to_mine.rs#L325-L337)

- L327 · {:.0}%
- L331 · , {} of its {locations}
- L332 · {m}: {} of {} read{likely}

### search_button

[Source lines 338–346](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/where_to_mine.rs#L338-L346)

- L339 · {} Searching… · {} Search
- L342 · `ui.spinner();`

### arrival_option

[Source lines 347–351](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/where_to_mine.rs#L347-L351)

- L348 · From the star — `label(ui, "From the star");`
- L349 · Any · ≤ 25,000 ls · ≤ 5,000 ls · ≤ 1,000 ls — `widgets::segmented(ui, &mut st.max_ls, &[(0, "Any"), (25_000, "≤ 25,000 ls"), (5_000, "≤ 5,000 ls"), (1_000, "≤ 1,000 ls")]);`

### near_you

[Source lines 352–449](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/where_to_mine.rs#L352-L449)

- L366 · Options
- L370 · Within — `label(ui, "Within");`
- L371 · `widgets::segmented(ui, &mut st.radius, &[(25, "25 ly"), (50, "50 ly"), (100, "100 ly"), (250, "250 ly"), (500, "500 ly"), (1000, "1,000 ly")]);`
- L395 · Your position isn't known yet: jump or relog and Praetorium reads it from the journal. — `footnote(ui, "Your position isn't known yet: jump or relog and Praetorium reads it from the journal.");`
- L408 · Nothing within {:.0} ly · No landable body there has as many mining locations on record. Search further, or ask for fewer locations or any class, volcanism or material. — `widgets::empty(ui, icon::PLANET, &format!("Nothing within {:.0} ly", q.radius_ly), "No landable body there has as many mining locations on record. Search further, or ask…`
- L411 · `ui.add(egui::Label::new(RichText::new(found_line(found, q)).color(pal::TEXT)).wrap());`
- L425 · Sort — `ui.label(RichText::new("Sort").color(pal::DIM));`
- L427 · Nearest · Most locations · Best odds — `Some(_) => widgets::segmented(ui, &mut st.order, &[(Order::Nearest, "Nearest"), (Order::MostLocations, "Most locations"), (Order::BestOdds, "Best odds")]),`
- L428 · Nearest · Most locations — `None => widgets::segmented(ui, &mut st.order, &[(Order::Nearest, "Nearest"), (Order::MostLocations, "Most locations")]),`
- L431 · {} Tour {systems} systems
- L432 · A route through the first systems in this list, each leg to the nearest one left, on the Navigation page — `.on_hover_text("A route through the first systems in this list, each leg to the nearest one left, on the Navigation page")`
- L442 · Show {} more — `if widgets::button(ui, &format!("Show {} more", (list.len() - st.shown).min(ROWS))).clicked() {`

### subject

[Source lines 450–473](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/where_to_mine.rs#L450-L473)

- L456 · bodies · body
- L460 · `let names: Vec<String> = some.iter().map(|c| c.label().to_lowercase()).collect();`
- L461 · {} {bodies}
- L467 · {noun} without volcanism
- L468 · {noun} with {} — `Some(v) => format!("{noun} with {}", v.label()),`

### found_line

[Source lines 474–489](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/where_to_mine.rs#L474-L489)

- L477 · have · has
- L478 · mining locations · {} or more mining locations
- L480 · , the classes where {m} turned up
- L483 · Within {:.0} ly, Spansh lists {matched} {} that {have} {locations}{why}.
- L485 · These are the {} nearest, out to {:.0} ly.

### ground_cell

[Source lines 506–526](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/where_to_mine.rs#L506-L526)

- L511 · `ui.label(RichText::new(g.class.label()).color(pal::TEXT));`
- L513 · `ui.label(RichText::new(g.volcanism.label()).size(size::CAPTION).color(pal::DIM));`
- L517 · `ui.label(RichText::new("?").color(pal::DIM));`
- L522 · Its surveyed locations listed most: {line} — `cell.response.on_hover_text(format!("Its surveyed locations listed most: {line}"));`

### distance_cell

[Source lines 527–534](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/where_to_mine.rs#L527-L534)

- L530 · `ui.label(RichText::new(format!("{ly:.0} ly")).color(pal::TEXT));`
- L531 · `ui.label(RichText::new(ls.map(|d| format!("{} ls", group_digits(d.round() as i64))).unwrap_or_else(|| "? ls".into())).size(size::CAPTION).color(pal::DIM));`

### bodies_table

[Source lines 535–592](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/where_to_mine.rs#L535-L592)

- L537 · where-bodies
- L538 · Body · Ground · Locations
- L544 · Distance · Gravity · Reported
- L552 · `ui.label(RichText::new(c.short_body()).font(display(size::CALLOUT)).color(pal::TEXT));`
- L558 · Mined · You've worked {worked} mining location{} here: see Sessions and sites. — `badge(ui, "Mined", pal::GOOD).on_hover_text(format!("You've worked {worked} mining location{} here: see Sessions and sites.", if worked == 1 { "" } else { "s" }));`
- L561 · `ui.label(RichText::new(&c.system).size(size::CAPTION).color(pal::DIM));`
- L564 · `.on_hover_text(format!(`
- L567 · No volcanism — `c.volcanism.as_deref().filter(|v| !v.is_empty() && !v.eq_ignore_ascii_case("No volcanism")).map(|v| format!(", {}", v.to_lowercase())).unwrap_or_default(),`
- L568 · atmosphere not on record
- L571 · `ui.label(RichText::new(c.locations.to_string()).font(display(size::CALLOUT)).color(pal::ACCENT));`
- L576 · `ui.label(RichText::new(c.gravity_g.map(|g| format!("{g:.2} g")).unwrap_or_else(|| "?".into())).color(pal::DIM));`
- L577 · `ui.label(RichText::new(c.reported.map(|t| widgets::ago(nexus_journal::Timestamp(t))).unwrap_or_else(|| "?".into())).color(pal::DIM))`
- L578 · When a commander's scan last reported this body's signals to Spansh — `.on_hover_text("When a commander's scan last reported this body's signals to Spansh");`
- L580 · Copy the system name
- L581 · `ui.ctx().copy_text(c.system.clone());`
- L583 · Plot a route there

### along_route

[Source lines 593–712](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/where_to_mine.rs#L593-L712)

- L606 · Destination system · {e} (your route's end)
- L607 · `label(ui, "To");`
- L608 · `ui.add(egui::TextEdit::singleline(&mut st.to).hint_text(hint).desired_width(230.0).margin(egui::Margin::symmetric(10, 6)));`
- L619 · Options
- L622 · Off the line — `label(ui, "Off the line");`
- L623 · Up to 1,000 ly, as Spansh's own planners. — `ui.add(egui::DragValue::new(&mut st.corridor).range(limits::RADIUS_LY).suffix(" ly")).on_hover_text("Up to 1,000 ly, as Spansh's own planners.");`
- L624 · Stops — `label(ui, "Stops");`
- L625 · Up to 2,000, as Spansh's own planners. — `ui.add(egui::DragValue::new(&mut st.stops).range(limits::SYSTEMS)).on_hover_text("Up to 2,000, as Spansh's own planners.");`
- L629 · Off the line — `label(ui, "Off the line");`
- L630 · `widgets::segmented(ui, &mut st.corridor, &[(10, "10 ly"), (25, "25 ly"), (50, "50 ly"), (100, "100 ly")]);`
- L631 · Stops — `label(ui, "Stops");`
- L632 · `widgets::segmented(ui, &mut st.stops, &[(5, "5"), (10, "10"), (25, "25"), (50, "50")]);`
- L633 · `let query = to.as_ref().filter(|t| !from.is_empty() && !t.eq_ignore_ascii_case(&from)).map(|to| (Query {`
- L656 · Type a destination, or plot a route in the game's galaxy map or on the Navigation page: its end is used. — `footnote(ui, "Type a destination, or plot a route in the game's galaxy map or on the Navigation page: its end is used.");`
- L672 · `widgets::empty(`
- L675 · No stops on this route
- L676 · Spansh lists no landable body with mining locations within {:.0} ly of the line from {from} to {to}. Widen the search, or ask for fewer locations or any class, volcanism or material.
- L682 · the best system · the system with the most locations likely to list {m}
- L684 · From {from} to {to}, {} ly. Within {:.0} ly of the line Spansh lists {matched} {} with mining locations; of the {} nearest it, here is {best} in each {} ly stretch.
- L693 · {empty} stretch{} had none.
- L695 · `ui.add(egui::Label::new(RichText::new(line).color(pal::TEXT)).wrap());`
- L697 · {} Follow this route
- L698 · The stops in order, then your destination, on the Navigation page; the next system goes to the clipboard after every jump — `.on_hover_text("The stops in order, then your destination, on the Navigation page; the next system goes to the clipboard after every jump")`
- L706 · `footnote(`

### stops_table

[Source lines 713–757](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/where_to_mine.rs#L713-L757)

- L715 · where-stops
- L716 · System · On the way · Off the line · Bodies with mining locations
- L721 · `ui.label(RichText::new((i + 1).to_string()).color(pal::FAINT));`
- L723 · Click to copy — `if ui.link(RichText::new(&s.system).color(pal::TEXT)).on_hover_text("Click to copy").clicked() {`
- L724 · `ui.ctx().copy_text(s.system.clone());`
- L726 · Plot a route there
- L730 · `ui.label(RichText::new(format!("{} ly", group_digits(s.along_ly.round() as i64))).color(pal::DIM));`
- L731 · `ui.label(RichText::new(format!("{:.0} ly", s.off_line_ly)).color(pal::DIM));`
- L739 · · mined
- L741 · · {m} {:.0}%
- L743 · {} · {} · {} locations{odds}{ls}{mined} — `egui::Label::new(RichText::new(format!("{} · {} · {} locations{odds}{ls}{mined}", c.short_body(), ground_text(c.ground), c.locations)).color(pal::TEXT))`
- L748 · and {} more — `ui.label(RichText::new(format!("and {} more", s.bodies.len() - 4)).size(size::FOOTNOTE).color(pal::DIM));`

### this_system

[Source lines 758–796](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/where_to_mine.rs#L758-L796)

- L759 · In this system — `card_tinted(ui, icon::PLANET, "In this system", pal::CYAN, |ui| {`
- L762 · Scan this system with the FSS: its landable planets show here with their ground and mining locations. — `footnote(ui, "Scan this system with the FSS: its landable planets show here with their ground and mining locations.");`
- L771 · `ui.label(RichText::new(&b.name).font(display(size::CALLOUT)).color(pal::TEXT));`
- L773 · Mined · You've worked {} mining location{} here — `badge(ui, "Mined", pal::GOOD).on_hover_text(format!("You've worked {} mining location{} here", b.worked, if b.worked == 1 { "" } else { "s" }));`
- L776 · {} location{} — `ui.label(RichText::new(format!("{} location{}", b.locations, if b.locations == 1 { "" } else { "s" })).size(size::CAPTION).color(pal::ACCENT));`
- L778 · no locations in your scans — `ui.label(RichText::new("no locations in your scans").size(size::CAPTION).color(pal::FAINT))`
- L779 · The FSS and the DSS report them, and scans from before September 2026 don't. — `.on_hover_text("The FSS and the DSS report them, and scans from before September 2026 don't.");`
- L783 · {} · {} ls{gravity} — `ui.label(RichText::new(format!("{} · {} ls{gravity}", ground_text(b.ground), group_digits(b.distance_ls.round() as i64))).size(size::CAPTION).color(pal::DIM));`
- L785 · `ui.add(egui::Label::new(RichText::new(line).size(size::CAPTION).color(pal::TEXT)).wrap());`
- L789 · `footnote(`
- L791 · From your own scans; the odds come from the survey (see the footnotes under the search). To mine one, target the body and pick a Planetary Mining Location in the navigation panel.

### your_grounds

[Source lines 797–886](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/where_to_mine.rs#L797-L886)

- L798 · Your grounds — `card_tinted(ui, icon::DIAMONDS_FOUR, "Your grounds", pal::GOLD, |ui| {`
- L800 · Refine with the Rhino and the grounds you mined show here, with what came out on each. — `footnote(ui, "Refine with the Rhino and the grounds you mined show here, with what came out on each.");`
- L809 · Not scanned — `let name = ui.label(RichText::new(y.ground.map_or_else(|| "Not scanned".to_string(), Ground::label)).color(pal::TEXT));`
- L811 · Bodies with no class on record: your journal has no scan of them — `name.on_hover_text("Bodies with no class on record: your journal has no scan of them");`
- L814 · {} location{} on {} bod{} · {} t
- L818 · ies
- L821 · `ui.label(RichText::new(places).size(size::CAPTION).color(pal::ACCENT));`
- L824 · `ui.add(egui::Label::new(RichText::new(parts.join(" · ")).color(pal::DIM)).wrap());`
- L827 · `footnote(`
- L829 · From your Surface mining sites, by the ground of each body as your scan of it says. Tonnes are what the refinery made, by-products included, and \"2 of 3\" is how many of the locations gave…
