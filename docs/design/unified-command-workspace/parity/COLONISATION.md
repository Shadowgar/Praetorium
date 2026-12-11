# Colonisation source items

These spans pin the alpha.14 interface at `fe76f6efac9a2bb06d1cc9a853518498a0929fdc`. Entries list literal labels, choices, messages and selected binding expressions. A source line with a formatter or generated row includes its underlying data, conditions, default state and available actions. The linked full span governs each item and captures dynamic values and branches that do not have a literal label. Short excerpts omit source formatting.

For each item, apply the destination row in the [mandatory UI parity register](../UI_PARITY_REGISTER.md). The same-page region and checks in that row apply to each linked span. Preserve original trigger/visibility and keyboard/pointer access. Runtime parity evidence is pending DESIGN-02.

## Construction depots, claims, materials, visibility and suppliers

[pages/colonisation.rs, lines 1–385](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/colonisation.rs#L1-L385)

### search

[Source lines 84–106](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/colonisation.rs#L84-L106)

- L87 · Could not look up the construction depot: {e}
- L89 · The construction depot's position is unknown. Dock there to record its location, or import galaxy coordinates for its system.

### show

[Source lines 107–201](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/colonisation.rs#L107-L201)

- L110 · No colonisation activity · Dock at a construction site and its shopping list appears here automatically. — `empty(ui, icon::BUILDINGS, "No colonisation activity", "Dock at a construction site and its shopping list appears here automatically.");`
- L121 · `!yours.iter().chain(visited.iter().filter(|_| prefs.show_visited)).any(|(d, _)| {`
- L128 · Your constructions — `section(ui, "Your constructions");`
- L130 · None in your journals. A construction counts as yours once you've claimed its system or delivered to it. — `footnote(ui, "None in your journals. A construction counts as yours once you've claimed its system or delivered to it.");`
- L141 · Depots you only docked at ({})
- L142 · `footnote(`
- L160 · Your claims — `card(ui, "Your claims", |ui| {`
- L163 · `ui.label(&c.system);`
- L165 · beacon deployed — `badge(ui, "beacon deployed", pal::GOOD);`
- L168 · released — `badge(ui, "released", pal::FAINT);`
- L170 · %d %b %Y — `ui.label(RichText::new(c.ts.to_local_string("%d %b %Y")).color(pal::DIM));`
- L178 · Hidden ({})
- L182 · Show again — `if button(ui, "Show again").clicked() {`
- L185 · `ui.label(depot_title(d));`
- L186 · updated {} — `ui.label(RichText::new(format!("updated {}", crate::widgets::ago(d.updated))).color(pal::DIM));`
- L193 · `footnote(`

### depot_title

[Source lines 202–207](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/colonisation.rs#L202-L207)

- L203 · Colonisation ship · Construction site
- L204 · {name} — {}

### depot_card

[Source lines 208–286](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/colonisation.rs#L208-L286)

- L213 · Hide this depot (Hidden, at the bottom of the page, brings it back)
- L215 · `card_with(ui, &depot_title(d), right, |ui| {`
- L216 · Colonisation ship (the system's first port) · Construction site
- L218 · in a system you claimed
- L219 · you delivered {} t
- L220 · you only docked here
- L222 · {kind} · {whose} · updated {} — `ui.label(RichText::new(format!("{kind} · {whose} · updated {}", crate::widgets::ago(d.updated))).size(size::FOOTNOTE).color(pal::DIM));`
- L225 · progress · {:.1}% — `crate::widgets::stat(ui, "progress", format!("{:.1}%", d.progress * 100.0), pal::GOOD);`
- L227 · tonnes remaining — `crate::widgets::stat(ui, "tonnes remaining", nexus_data::names::group_digits(d.remaining_tons()), pal::ACCENT);`
- L229 · `crate::widgets::stat(ui, "of", nexus_data::names::group_digits(d.required_tons()), pal::DIM);`
- L231 · COMPLETE — `badge(ui, "COMPLETE", pal::GOOD);`
- L233 · FAILED — `badge(ui, "FAILED", pal::BAD);`
- L235 · OUT OF DATE — `badge(ui, "OUT OF DATE", pal::WARN);`
- L238 · `bar(ui, d.progress as f32, pal::GOOD, 10.0, None);`
- L242 · A colonisation ship has four weeks to be finished, so this one has been finished or has expired by now.
- L244 · The game updates a depot only while you're docked there, so it may have moved on or been finished since.
- L246 · Not updated for {days} days. {why} Dock there to update it, or hide it. — `ui.add(egui::Label::new(RichText::new(format!("Not updated for {days} days. {why} Dock there to update it, or hide it.")).color(pal::WARN)).wrap());`
- L249 · `let mut res: Vec<_> = d.resources.iter().filter(|r| r.remaining() > 0).collect();`
- L252 · depot
- L253 · Commodity — `ui.label(RichText::new("Commodity").color(pal::DIM));`
- L254 · Still needed — `ui.label(RichText::new("Still needed").color(pal::DIM));`
- L255 · Progress — `ui.label(RichText::new("Progress").color(pal::DIM));`
- L256 · In your hold — `ui.label(RichText::new("In your hold").color(pal::DIM));`
- L257 · Depot rate / t · Rate from the last depot snapshot. Your contribution entry records tonnes. — `ui.label(RichText::new("Depot rate / t").color(pal::DIM)).on_hover_text("Rate from the last depot snapshot. Your contribution entry records tonnes.");`
- L260 · `ui.label(&r.name);`
- L261 · `ui.label(RichText::new(nexus_data::names::group_digits(r.remaining())).font(display(14.0)).color(pal::ACCENT));`
- L264 · `bar(ui, r.provided as f32 / r.required.max(1) as f32, pal::GOOD, 8.0, None);`
- L268 · `ui.label(RichText::new(short_credits(r.payment)).color(pal::DIM));`

### suppliers_section

[Source lines 287–385](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/colonisation.rs#L287-L385)

- L294 · Construction depot location unknown. Dock at this depot to verify its system.
- L296 · Supplier search unavailable. The local market database is unavailable.
- L298 · `footnote(ui, reason);`
- L302 · `let hold = gs.fleet.current().map(|s| i64::from(s.cargo_capacity)).filter(|c| *c > 0).unwrap_or(100);`
- L308 · `needs: d.resources.iter().filter(|r| r.remaining() > 0).map(|r| (r.symbol.clone(), r.name.clone(), r.remaining())).collect(),`
- L323 · {} Where to buy (nearest {} pad, {} t hold)
- L331 · `ui.spinner();`
- L332 · Cancel — `if button(ui, "Cancel").clicked() {`
- L342 · `ui.label(RichText::new(e).color(pal::BAD));`
- L345 · suppliers
- L346 · Commodity · Nearest seller · Distance · Price / stock · Data age
- L347 · `ui.label(RichText::new(h).color(pal::DIM));`
- L351 · `ui.label(&s.name);`
- L356 · Fleet carrier — `ui.label(RichText::new(icon::ANCHOR).color(pal::CYAN)).on_hover_text("Fleet carrier");`
- L358 · `ui.label(&h.station);`
- L359 · Click to copy the system name — `if ui.link(RichText::new(&h.system).color(pal::ACCENT_SOFT)).on_hover_text("Click to copy the system name").clicked() {`
- L360 · `ui.ctx().copy_text(h.system.clone());`
- L365 · `ui.label(RichText::new(h.distance_ly.map(|d| format!("{d:.1} ly")).unwrap_or_default()).color(pal::DIM));`
- L367 · `ui.label(RichText::new(crate::widgets::ago(nexus_journal::Timestamp(h.updated_unix))).color(pal::FAINT));`
- L370 · no known seller with enough stock — `ui.label(RichText::new("no known seller with enough stock").color(pal::FAINT));`
- L371 · `ui.label("");`
- L372 · `ui.label("");`
- L373 · `ui.label("");`
- L380 · The market database has no sellers yet: turn on the live feed or run the Spansh import (Market → Database & feed). — `ui.label(RichText::new("The market database has no sellers yet: turn on the live feed or run the Spansh import (Market → Database & feed).").small().color(pal::DIM));`
