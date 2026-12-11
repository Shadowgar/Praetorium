# Logbook source items

These spans pin the alpha.14 interface at `fe76f6efac9a2bb06d1cc9a853518498a0929fdc`. Entries list literal labels, choices, messages and selected binding expressions. A source line with a formatter or generated row includes its underlying data, conditions, default state and available actions. The linked full span governs each item and captures dynamic values and branches that do not have a literal label. Short excerpts omit source formatting.

For each item, apply the destination row in the [mandatory UI parity register](../UI_PARITY_REGISTER.md). The same-page region and checks in that row apply to each linked span. Preserve original trigger/visibility and keyboard/pointer access. Runtime parity evidence is pending DESIGN-02.

## Activity, All commanders, Travel, Docking and Credits ledger

[pages/logbook.rs, lines 1–327](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/logbook.rs#L1-L327)

### show

[Source lines 35–115](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/logbook.rs#L35-L115)

- L38 · Activity · All commanders · Travel · Docking · Credits ledger — `if let Some(t) = crate::widgets::tabs(ui, st.tab, &[(Tab::Activity, "Activity"), (Tab::Journal, "All commanders"), (Tab::Jumps, "Travel"), (Tab::Docks, "Docking"), (Tab:…`
- L42 · Filter
- L50 · `let rows: Vec<_> = gs.feed.iter().rev().filter(|x| matches(&x.text) || matches(&x.event)).collect();`
- L51 · When · Event · Details — `table(ui, &["When", "Event", "Details"], rows.len(), |i, col, ui| {`
- L54 · %d %b %H:%M:%S — `0 => ui.label(RichText::new(r.ts.to_local_string("%d %b %H:%M:%S")).color(pal::FAINT)),`
- L55 · `1 => ui.label(RichText::new(&r.event).color(pal::ACCENT_SOFT)),`
- L56 · `_ => ui.label(&r.text),`
- L63 · `card(ui, "", |ui| {`
- L65 · jumps — `crate::widgets::stat(ui, "jumps", h.jumps.len().to_string(), pal::TEXT);`
- L67 · distance — `crate::widgets::stat(ui, "distance", format!("{:.0} ly", h.total_distance_ly), pal::ACCENT);`
- L69 · systems visited — `crate::widgets::stat(ui, "systems visited", h.visited_count().to_string(), pal::TEXT);`
- L73 · farthest from Sol ({}) — `crate::widgets::stat(ui, &format!("farthest from Sol ({})", v.name), format!("{d:.0} ly"), pal::PURPLE);`
- L78 · `let rows: Vec<_> = h.jumps.iter().rev().filter(|j| matches(&j.system)).collect();`
- L79 · When · System · Distance · Fuel used — `table(ui, &["When", "System", "Distance", "Fuel used"], rows.len(), |i, col, ui| {`
- L82 · %d %b %H:%M — `0 => ui.label(RichText::new(j.ts.to_local_string("%d %b %H:%M")).color(pal::FAINT)),`
- L84 · `2 => ui.label(RichText::new(format!("{:.2} ly", j.dist)).color(pal::DIM)),`
- L85 · `_ => ui.label(RichText::new(format!("{:.2} t", j.fuel_used)).color(pal::DIM)),`
- L90 · `let rows: Vec<_> = gs.history.docks.iter().rev().filter(|d| matches(&d.station) || matches(&d.system)).collect();`
- L91 · When · Station · Type · System — `table(ui, &["When", "Station", "Type", "System"], rows.len(), |i, col, ui| {`
- L94 · %d %b %H:%M — `0 => ui.label(RichText::new(d.ts.to_local_string("%d %b %H:%M")).color(pal::FAINT)),`
- L95 · `1 => ui.label(&d.station),`
- L96 · `2 => ui.label(RichText::new(&d.station_type).color(pal::DIM)),`
- L97 · `_ => ui.label(&d.system),`
- L102 · `let rows: Vec<_> = gs.history.ledger.iter().rev().filter(|e| matches(&e.note) || matches(e.category.label())).collect();`
- L103 · When · Category · Amount · Note — `table(ui, &["When", "Category", "Amount", "Note"], rows.len(), |i, col, ui| {`
- L106 · %d %b %H:%M — `0 => ui.label(RichText::new(e.ts.to_local_string("%d %b %H:%M")).color(pal::FAINT)),`
- L107 · `1 => ui.label(RichText::new(e.category.label()).color(pal::ACCENT_SOFT)),`
- L109 · `_ => ui.label(&e.note),`

### show_without_commander

[Source lines 116–124](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/logbook.rs#L116-L124)

- L117 · All commanders — `if st.tab != Tab::Journal && crate::widgets::button(ui, "All commanders").clicked() {`

### journal

[Source lines 125–251](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/logbook.rs#L125-L251)

- L139 · All events
- L140 · evfilter — `egui::ComboBox::from_id_salt("evfilter").width(240.0).selected_text(current).show_ui(ui, |ui| {`
- L141 · All events ({}) — `if ui.selectable_label(st.event.is_none(), format!("All events ({})", idx.len())).clicked() {`
- L146 · {name} ({n}) — `if ui.selectable_label(st.event == Some(id), format!("{name} ({n})")).clicked() {`
- L152 · Search every event: a system, station, CMDR…
- L159 · Search
- L168 · `ui.spinner();`
- L172 · {e} Select Search to retry. — `ui.label(format!("{e} Select Search to retry."));`
- L181 · {} events — `ui.label(RichText::new(format!("{} events", rows.len())).small().color(pal::DIM));`
- L187 · journalgrid
- L190 · `.column(Column::initial(150.0))`
- L191 · `.column(Column::initial(230.0))`
- L192 · `.column(Column::remainder())`
- L193 · `.header(30.0, |mut h| {`
- L194 · When · Event · File
- L195 · `h.col(|ui| {`
- L205 · `row.col(|ui| {`
- L206 · %Y-%m-%d %H:%M:%S — `ui.label(RichText::new(Timestamp(e.ts).to_local_string("%Y-%m-%d %H:%M:%S")).color(pal::FAINT));`
- L208 · `row.col(|ui| {`
- L209 · `ui.label(RichText::new(idx.name(e.name)).color(pal::ACCENT_SOFT));`
- L211 · `row.col(|ui| {`
- L213 · `ui.label(RichText::new(f).small().color(pal::DIM));`
- L223 · `if let Some(i) = st.selected.filter(|&i| idx.entries.get(i).is_some()) {`
- L228 · (could not read the journal file)
- L232 · `card(ui, idx.name(idx.entries[i].name), |ui| {`
- L233 · {} Copy JSON — `if ui.small_button(format!("{} Copy JSON", icon::COPY)).clicked() {`
- L234 · `ui.ctx().copy_text(text.clone());`
- L236 · jsondetail
- L237 · `ui.label(RichText::new(text).monospace().size(12.0).color(pal::TEXT));`
- L242 · Event details — `card(ui, "Event details", |ui| {`
- L243 · Select an event to see its full JSON. — `ui.label(RichText::new("Select an event to see its full JSON.").color(pal::DIM));`
- L244 · {} events indexed from {} journal files. — `ui.label(RichText::new(format!("{} events indexed from {} journal files.", idx.len(), idx.files.len())).font(display(13.0)).color(pal::FAINT));`

### table

[Source lines 277–327](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/logbook.rs#L277-L327)

- L277 · `fn table(ui: &mut Ui, headers: &[&str], rows: usize, mut cell: impl FnMut(usize, usize, &mut Ui)) {`
- L281 · `b = b.column(if i + 1 == headers.len() { Column::remainder() } else { Column::initial(if i == 0 { 130.0 } else { 220.0 }) });`
- L283 · `b.header(30.0, |mut h| {`
- L285 · `h.col(|ui| {`
- L294 · `row.col(|ui| cell(i, c, ui));`
