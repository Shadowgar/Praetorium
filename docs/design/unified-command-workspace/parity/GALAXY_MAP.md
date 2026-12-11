# Galaxy Map source items

These spans pin the alpha.14 interface at `fe76f6efac9a2bb06d1cc9a853518498a0929fdc`. Entries list literal labels, choices, messages and selected binding expressions. A source line with a formatter or generated row includes its underlying data, conditions, default state and available actions. The linked full span governs each item and captures dynamic values and branches that do not have a literal label. Short excerpts omit source formatting.

For each item, apply the destination row in the [mandatory UI parity register](../UI_PARITY_REGISTER.md). The same-page region and checks in that row apply to each linked span. Preserve original trigger/visibility and keyboard/pointer access. Runtime parity evidence is pending DESIGN-02.

## Canvas, route/layers/pins, map selection, search, guides and action dispatch

[pages/galaxy_map.rs, lines 1–1090](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/galaxy_map.rs#L1-L1090)

### Declarations and enclosing branches

[Source lines 1–61](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/galaxy_map.rs#L1-L61)

- L18 · Sol
- L19 · Shinrarta Dezhra
- L20 · Colonia
- L21 · Sagittarius A*
- L22 · Beagle Point

### show

[Source lines 285–662](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/galaxy_map.rs#L285-L662)

- L290 · Galaxy map. Use arrow keys to pan. Use Search your galaxy to select a place. — `resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Other, ui.is_enabled(), "Galaxy map. Use arrow keys to pan. Use Search your galaxy to select a place."));`
- L303 · Route stop {}
- L314 · {name} {}
- L325 · in transit · parked
- L327 · {} · {state} · Ship ID {}
- L532 · `label(&p, &mut labels, s + vec2(0.0, 9.0), &picks[pick].name, pal::GOLD);`
- L540 · `label(&p, &mut labels, at + vec2(0.0, 16.0), name, pal::TEXT);`
- L569 · Layers
- L572 · Show all your travels
- L578 · Whole galaxy
- L582 · Where you are
- L586 · Zoom out
- L589 · Zoom in
- L597 · Show on the map — `ui.label(egui::RichText::new("Show on the map").font(display(size::FOOTNOTE)).color(pal::DIM));`
- L598 · Travels and route
- L599 · Carrier and ships
- L600 · Landmarks
- L601 · Names
- L608 · Current coordinates unknown
- L625 · `ui.add(egui::Label::new(egui::RichText::new(&sel.name).font(display(size::HEADLINE)).color(pal::TEXT)).truncate());`
- L627 · Close map selection
- L634 · {} visit{} · last {} · %d %b %Y
- L639 · Distance from you unknown · {d:.1} ly from you
- L642 · `ui.label(egui::RichText::new(l).size(size::FOOTNOTE).color(pal::DIM));`
- L646 · {} Copy name — `if crate::widgets::button(ui, &format!("{} Copy name", icon::COPY)).clicked() {`
- L647 · `ui.ctx().copy_text(sel.name.clone());`
- L653 · Plot route

### travel_points

[Source lines 678–683](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/galaxy_map.rs#L678-L683)

- L680 · `.chain(picks.iter().filter(|pick| !matches!(pick.kind, PickKind::Landmark | PickKind::Visited { .. })).map(|pick| pick.pos))`

### overflow_ships

[Source lines 719–764](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/galaxy_map.rs#L719-L764)

- L725 · map-ship-overflow
- L730 · Stored ships ({}) — `if widgets::button(ui, &format!("Stored ships ({})", ships.len())).clicked() {`
- L741 · `if ui.push_id(pick, |ui| ui.add_sized([ui.available_width(), 28.0], button)).inner.on_hover_text(&name).clicked() {`
- L747 · Previous ships
- L751 · Next ships

### label

[Source lines 824–834](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/galaxy_map.rs#L824-L834)

- L824 · `fn label(p: &egui::Painter, placed: &mut Vec<Rect>, top: Pos2, text: &str, color: Color32) {`

### tooltip

[Source lines 835–858](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/galaxy_map.rs#L835-L858)

- L837 · {} visit{} · {} · %d %b %Y
- L838 · Landmark
- L842 · Distance unknown · {d:.1} ly away
- L843 · {sub} · {distance}

### scale_bar

[Source lines 859–875](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/galaxy_map.rs#L859-L875)

- L871 · {step} ly

### legend

[Source lines 876–886](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/galaxy_map.rs#L876-L886)

- L880 · {} systems visited · {} ly travelled

### round_button

[Source lines 887–902](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/galaxy_map.rs#L887-L902)

- L889 · `resp.widget_info(|| match selected {`
- L899 · `resp.on_hover_text(tip)`

### search_box

[Source lines 917–979](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/galaxy_map.rs#L917-L979)

- L927 · `ui.label(egui::RichText::new(icon::MAGNIFYING_GLASS).size(15.0).color(pal::DIM));`
- L928 · Search your galaxy — `let response = ui.add_sized([220.0, 36.0], egui::TextEdit::singleline(&mut st.search).frame(egui::Frame::new()).hint_text("Search your galaxy").vertical_align(egui::Alig…`
- L943 · `.filter(|v| v.name.to_lowercase().contains(&q))`
- L945 · `.chain(LANDMARKS.iter().filter(|(n, _)| n.to_lowercase().contains(&q)).map(|(n, xyz)| landmark(n, *xyz)))`
- L946 · `.chain(picks.iter().filter(|p| matches!(p.kind, PickKind::Carrier | PickKind::Ship | PickKind::Route) && p.name.to_lowercase().contains(&q)).cloned())`
- L957 · map-search
- L963 · No matching places — `ui.label(egui::RichText::new("No matching places").color(pal::DIM));`

### ensure_galaxy

[Source lines 980–999](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/galaxy_map.rs#L980-L999)

- L985 · galaxy
- L992 · galaxy-paint

## Map and route handoffs

[app.rs, lines 1022–1089](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/app.rs#L1022-L1089)
