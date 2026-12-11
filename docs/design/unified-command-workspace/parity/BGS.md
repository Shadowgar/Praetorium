# Bgs source items

These spans pin the alpha.14 interface at `fe76f6efac9a2bb06d1cc9a853518498a0929fdc`. Entries list literal labels, choices, messages and selected binding expressions. A source line with a formatter or generated row includes its underlying data, conditions, default state and available actions. The linked full span governs each item and captures dynamic values and branches that do not have a literal label. Short excerpts omit source formatting.

For each item, apply the destination row in the [mandatory UI parity register](../UI_PARITY_REGISTER.md). The same-page region and checks in that row apply to each linked span. Preserve original trigger/visibility and keyboard/pointer access. Runtime parity evidence is pending DESIGN-02.

## Faction influence, period and Powerplay

[pages/bgs.rs, lines 1–249](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/bgs.rs#L1-L249)

### show

[Source lines 52–97](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/bgs.rs#L52-L97)

- L56 · Since last tick · Last 24 h · 7 days · All time — `crate::widgets::segmented(ui, &mut st.period, &[(Period::SinceTick, "Since last tick"), (Period::Day, "Last 24 h"), (Period::Week, "7 days"), (Period::All, "All time")]);`
- L58 · tick at — `ui.label(RichText::new("tick at").color(pal::DIM));`
- L59 · :00 UTC — `ui.add(egui::DragValue::new(&mut st.tick_hour_utc).range(0..=23).suffix(":00 UTC"));`
- L70 · `ui.label(RichText::new(counting(st.period, since, first)).small().color(pal::DIM));`
- L78 · No BGS activity in this period · Missions, bounties, bonds, trade and data sales are attributed to the factions they affect, and Powerplay merits to the system you were in. — `empty(ui, icon::SCALES, "No BGS activity in this period", "Missions, bounties, bonds, trade and data sales are attributed to the factions they affect, and Powerplay meri…`
- L82 · Unknown system
- L83 · `card_with(ui, title, |ui| merits_here(ui, sys.merits), |ui| {`
- L85 · No faction activity recorded here in this period. — `ui.label(RichText::new("No faction activity recorded here in this period.").color(pal::DIM));`

### factions

[Source lines 98–147](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/bgs.rs#L98-L147)

- L99 · `let kinds: Vec<BgsKind> = COLUMNS.into_iter().filter(|k| sys.factions.iter().any(|f| cell(f, *k).is_some())).collect();`
- L103 · Faction
- L104 · `let columns: f32 =`
- L105 · `kinds.iter().map(|k| sys.factions.iter().filter_map(|f| cell(f, *k)).map(|(t, _)| width(&t, &display(13.0))).fold(width(k.label(), &head), f32::max)).sum();`
- L107 · bgs
- L108 · Faction — `ui.label(RichText::new("Faction").color(pal::DIM));`
- L110 · `ui.label(RichText::new(k.label()).small().color(pal::DIM));`
- L114 · `ui.label(RichText::new(&f.faction).color(pal::TEXT));`
- L117 · `Some((text, col)) => ui.label(RichText::new(text).font(display(13.0)).color(col)),`
- L118 · `None => ui.label(RichText::new("·").color(pal::FAINT)),`
- L130 · `ui.label(RichText::new(&f.faction).color(pal::TEXT));`
- L138 · `job.append(k.label(), 0.0, format(head.clone(), pal::DIM));`
- L140 · `ui.add(egui::Label::new(job).wrap_mode(egui::TextWrapMode::Extend));`

### cell

[Source lines 148–159](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/bgs.rs#L148-L159)

- L151 · {}{amount} ({n})

### counting

[Source lines 160–168](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/bgs.rs#L160-L168)

- L162 · Counting all your journals (first activity {}) · %d %b %Y
- L163 · Counting all your journals
- L164 · Counting from {} · %d %b %H:%M

### merits_here

[Source lines 169–176](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/bgs.rs#L169-L176)

- L173 · {} {} merits — `ui.label(RichText::new(format!("{} {} merits", icon::CROWN, group_digits(merits))).font(display(14.0)).color(pal::PURPLE))`
- L174 · Powerplay merits the game awarded while you were in this system. The journal doesn't say which system an award counts for, so Praetorium places it where you were. — `.on_hover_text("Powerplay merits the game awarded while you were in this system. The journal doesn't say which system an award counts for, so Praetorium places it where…`

### powerplay

[Source lines 177–249](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/bgs.rs#L177-L249)

- L178 · Powerplay — `card(ui, "Powerplay", |ui| {`
- L180 · Not pledged to a power. — `ui.label(RichText::new("Not pledged to a power.").color(pal::DIM));`
- L184 · power — `crate::widgets::stat(ui, "power", pp.power.clone(), pal::PURPLE);`
- L186 · rank — `crate::widgets::stat(ui, "rank", pp.rank.to_string(), pal::TEXT);`
- L188 · total merits — `crate::widgets::stat(ui, "total merits", group_digits(pp.merits), pal::GOLD);`
- L190 · merits this period — `crate::widgets::stat(ui, "merits this period", group_digits(gs.bgs.merits_since(since)), pal::ACCENT);`
- L192 · pledged — `crate::widgets::stat(ui, "pledged", crate::widgets::duration(pp.time_pledged_secs), pal::DIM);`
- L205 · merits — `let plot = Plot::new("merits")`
- L218 · merits — `.show(ui, |p| p.bar_chart(BarChart::new("merits", bars).element_formatter(Box::new(|_, _| String::new()))));`
- L220 · %d %b — `let date = LocalDays::label(day, "%d %b");`
- L222 · {date}\n{} merits
- L223 · {date}\nno merits
- L228 · Each system below shows the merits you earned there. The journal doesn't say which system a merit award counts for, so it's placed in the system you were in when the game awarded it. — `crate::widgets::footnote(ui, "Each system below shows the merits you earned there. The journal doesn't say which system a merit award counts for, so it's placed in the s…`
