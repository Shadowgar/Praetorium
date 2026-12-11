# Exobiology source items

These spans pin the alpha.14 interface at `fe76f6efac9a2bb06d1cc9a853518498a0929fdc`. Entries list literal labels, choices, messages and selected binding expressions. A source line with a formatter or generated row includes its underlying data, conditions, default state and available actions. The linked full span governs each item and captures dynamic values and branches that do not have a literal label. Short excerpts omit source formatting.

For each item, apply the destination row in the [mandatory UI parity register](../UI_PARITY_REGISTER.md). The same-page region and checks in that row apply to each linked span. Preserve original trigger/visibility and keyboard/pointer access. Runtime parity evidence is pending DESIGN-02.

## This system, Find planets, sampling and unsold evidence

[pages/exobio.rs, lines 1–1030](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exobio.rs#L1-L1030)

### default

[Source lines 127–157](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exobio.rs#L127-L157)

- L128 · Stratum Tectonicas

### new

[Source lines 175–197](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exobio.rs#L175-L197)

- L178 · untouched
- L179 · known
- L180 · clear-unsold

### show

[Source lines 198–230](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exobio.rs#L198-L230)

- L199 · This system · Find planets — `if let Some(t) = widgets::tabs(ui, st.tab, &[(Tab::ThisSystem, "This system"), (Tab::Find, "Find planets")]) {`
- L211 · Bonus Hunt · Sure Value — `widgets::segmented(ui, &mut st.strategy, &[(Strategy::Bonus, "Bonus Hunt"), (Strategy::Known, "Sure Value")]);`
- L213 · `footnote(`
- L216 · Predicted species leads. Missing reports leave first-logged eligibility unknown. Only a sale confirms the bonus.
- L217 · Community-reported species and their base values. Sample and sell the species to confirm your payout.

### bonus_hunt

[Source lines 231–335](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exobio.rs#L231-L335)

- L234 · Bonus hunt — `card_tinted(ui, icon::SPARKLE, "Bonus hunt", pal::ACCENT, |ui| {`
- L239 · untouched-species — `egui::ComboBox::from_id_salt("untouched-species")`
- L241 · {} · {} first logged
- L244 · {} · {} ({} first logged) — `ui.selectable_value(&mut st.target, i, format!("{} · {} ({} first logged)", s.name, short_credits(s.value), short_credits(nexus_data::bio_predict::payout(s.value, true))…`
- L248 · within — `ui.label(RichText::new("within").color(pal::DIM));`
- L249 · `widgets::segmented(ui, &mut st.radius, &[(250, "250 ly"), (500, "500 ly"), (1000, "1,000 ly"), (2000, "2,000 ly")]);`
- L262 · {} Searching… · {} Search
- L282 · `ui.spinner();`
- L288 · Pick a species and range. Results use available Spansh records and local footfall reports. — `footnote(ui, "Pick a species and range. Results use available Spansh records and local footfall reports.");`
- L296 · the genus
- L301 · `let shown: Vec<&Candidate> = list.iter().filter(|c| st.filters.keep(c)).collect();`
- L304 · No candidates came back from the available records and search limits. Try a wider radius, another starting system or a different species.
- L306 · The filters hide every planet found. Loosen them above.
- L308 · No planets to show — `empty(ui, icon::PLANET, "No planets to show", hint);`
- L312 · {} planet{} to try — `ui.label(RichText::new(format!("{} planet{} to try", shown.len(), if shown.len() == 1 { "" } else { "s" })).font(display(size::HEADLINE)).color(pal::TEXT));`
- L314 · {} Tour the best {n}
- L315 · A route through the best of these, nearest first, on the Navigation page — `.on_hover_text("A route through the best of these, nearest first, on the Navigation page")`
- L325 · Show {} more — `if widgets::button(ui, &format!("Show {} more", (shown.len() - st.shown).min(ROWS))).clicked() {`

### funnel

[Source lines 336–377](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exobio.rs#L336-L377)

- L337 · `let no_record = list.iter().filter(|c| c.evidence == Evidence::NoTrace).count();`
- L341 · `egui::Label::new(`
- L343 · Within {radius} ly, Spansh lists {matched} planets where {name} can grow. Of the {} nearest (out to {:.0} ly):
- L354 · `ui.label(RichText::new(mark).color(color));`
- L355 · `ui.add_sized([48.0, 18.0], egui::Label::new(RichText::new(nexus_data::names::group_digits(n as i64)).font(display(size::CALLOUT)).color(color)));`
- L356 · `ui.add(egui::Label::new(RichText::new(text).color(pal::DIM)).wrap());`
- L359 · have no mapping genera or sample landmarks in Spansh
- L360 · have mapped {genus} signals and no sample landmarks in Spansh
- L361 · have reported biological landmarks and are excluded from this search
- L362 · have reported genera that omit {genus}
- L363 · are in reported populated systems and are excluded from this search
- L365 · were landed on, according to your journal or EDDN
- L368 · don't suit {name} after all
- L371 · `footnote(`
- L373 · Ranking favors stronger species scores, larger conditional payouts and shorter travel. The species score is a rule-based estimate. Bonus eligibility stays unknown until a sale.

### bonus_filters

[Source lines 378–404](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exobio.rs#L378-L404)

- L379 · `let no_record = list.iter().filter(|c| c.evidence == Evidence::NoTrace).count();`
- L383 · Show — `ui.label(RichText::new("Show").color(pal::DIM));`
- L384 · No record ({no_record}) — `widgets::toggle(ui, &mut f.no_record, &format!("No record ({no_record})")).on_hover_text(Evidence::NoTrace.explain());`
- L385 · Mapped, no samples ({mapped}) — `widgets::toggle(ui, &mut f.mapped, &format!("Mapped, no samples ({mapped})")).on_hover_text(Evidence::GenusConfirmed.explain());`
- L390 · Species score — `ui.label(RichText::new("Species score").color(pal::DIM));`
- L392 · Any — `if widgets::segmented(ui, &mut pct, &[(0, "Any"), (50, "50+"), (80, "80+")]) {`
- L395 · From the star — `ui.label(RichText::new("From the star").color(pal::DIM));`
- L396 · Any · ≤ 25,000 ls · ≤ 5,000 ls — `widgets::segmented(ui, &mut f.max_ls, &[(0, "Any"), (25_000, "≤ 25,000 ls"), (5_000, "≤ 5,000 ls")]);`
- L397 · Gravity — `ui.label(RichText::new("Gravity").color(pal::DIM));`
- L399 · Any · ≤ 1 g · ≤ 0.5 g — `if widgets::segmented(ui, &mut g10, &[(0, "Any"), (10, "≤ 1 g"), (5, "≤ 0.5 g")]) {`

### candidates_table

[Source lines 405–454](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exobio.rs#L405-L454)

- L406 · untouched
- L407 · Planet · Distance · From star · Gravity · Evidence · Species score · Base · If first logged · Last data
- L414 · `let short = c.body.strip_prefix(&c.system).map(str::trim).filter(|s| !s.is_empty()).unwrap_or(&c.body);`
- L415 · `ui.label(RichText::new(short).font(display(size::CALLOUT)).color(pal::TEXT));`
- L416 · `ui.label(RichText::new(&c.system).size(size::CAPTION).color(pal::DIM));`
- L419 · `.on_hover_text(format!(`
- L420 · {} · {:.0} K · {} biological signal{}
- L426 · `ui.label(RichText::new(format!("{:.0} ly", c.distance_ly)).color(pal::TEXT));`
- L427 · `ui.label(RichText::new(c.distance_ls.map(|d| format!("{} ls", nexus_data::names::group_digits(d.round() as i64))).unwrap_or_else(|| "?".into())).color(pal::DIM));`
- L428 · `ui.label(RichText::new(c.gravity_g.map(|g| format!("{g:.2} g")).unwrap_or_else(|| "?".into())).color(pal::DIM));`
- L430 · `badge(ui, c.evidence.label(), pal::CYAN).on_hover_text(c.evidence.explain());`
- L431 · `ui.label(RichText::new(c.footfall.label()).size(size::FOOTNOTE).color(pal::DIM));`
- L433 · Population unverified — `ui.label(RichText::new("Population unverified").size(size::FOOTNOTE).color(pal::DIM));`
- L436 · Rule-based species likelihood — `ui.label(RichText::new(format!("{:.0}/100", c.chance * 100.0)).color(pal::TEXT)).on_hover_text("Rule-based species likelihood");`
- L437 · `ui.label(RichText::new(short_credits(c.value_base)).color(pal::DIM));`
- L438 · `ui.label(RichText::new(short_credits(c.value_first_logged)).font(display(size::CALLOUT)).color(pal::GOLD));`
- L439 · `ui.label(RichText::new(c.last_data.map(|t| widgets::ago(nexus_journal::Timestamp(t))).unwrap_or_else(|| "?".into())).color(pal::DIM))`
- L440 · Newest data Spansh has about this planet — `.on_hover_text("Newest data Spansh has about this planet");`
- L442 · Copy the system name
- L443 · `ui.ctx().copy_text(c.system.clone());`
- L445 · Plot a route there

### bonus_tour

[Source lines 455–475](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exobio.rs#L455-L475)

- L463 · {} · species score {:.0}/100 · {}
- L464 · `c.body.strip_prefix(&c.system).map(str::trim).filter(|s| !s.is_empty()).unwrap_or(&c.body),`
- L466 · `c.evidence.label()`
- L471 · {} planets · {species} · up to {} if first logged
- L472 · Bonus hunt

### known_species

[Source lines 476–587](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exobio.rs#L476-L587)

- L479 · Sure value — `card_tinted(ui, icon::PLANT, "Sure value", pal::GOOD, |ui| {`
- L483 · Within — `ui.label(RichText::new("Within").color(pal::DIM));`
- L484 · `widgets::segmented(ui, &mut k.radius, &[(25, "25 ly"), (50, "50 ly"), (100, "100 ly"), (250, "250 ly"), (500, "500 ly"), (1000, "1,000 ly")]);`
- L485 · Stops — `ui.label(RichText::new("Stops").color(pal::DIM));`
- L486 · `widgets::segmented(ui, &mut k.systems, &[(10, "10"), (25, "25"), (50, "50"), (100, "100")]);`
- L487 · Planets worth — `ui.label(RichText::new("Planets worth").color(pal::DIM));`
- L488 · `widgets::segmented(ui, &mut k.min_value, &[(1_000_000, "1 M+"), (5_000_000, "5 M+"), (10_000_000, "10 M+"), (20_000_000, "20 M+")]);`
- L490 · {} Searching… · {} Search
- L493 · `ui.spinner();`
- L497 · Options
- L500 · Within — `ui.label("Within");`
- L501 · Spansh searches up to 1,000 ly around you. — `ui.add(egui::DragValue::new(&mut k.radius).range(limits::RADIUS_LY).suffix(" ly")).on_hover_text("Spansh searches up to 1,000 ly around you.");`
- L502 · Stops — `ui.label("Stops");`
- L503 · Spansh plans up to 2,000 systems. — `ui.add(egui::DragValue::new(&mut k.systems).range(limits::SYSTEMS)).on_hover_text("Spansh plans up to 2,000 systems.");`
- L504 · Planets worth at least — `ui.label("Planets worth at least");`
- L506 · `if ui.add(egui::DragValue::new(&mut m).range(0.0..=200.0).speed(0.1).suffix(" M Cr")).changed() {`
- L536 · No species on record within {} ly · Spansh found no planets with logged species worth this much, even with the search widened. Lower the value, or search from somewhere else. — `empty(ui, icon::PLANT, &format!("No species on record within {} ly", t.radius), "Spansh found no planets with logged species worth this much, even with the search widene…`
- L539 · `let stops: Vec<_> = t.route.systems.iter().filter(|s| !s.bodies.is_empty()).collect();`
- L541 · `ui.label(`
- L542 · {} systems · {} planets · ~{} at base value
- L546 · {} Follow this route · Shows it on the Navigation page and copies the next system after every jump — `if widgets::primary_button(ui, &format!("{} Follow this route", icon::NAVIGATION_ARROW)).on_hover_text("Shows it on the Navigation page and copies the next system after…`
- L547 · Exobiology
- L549 · {} Open on Spansh — `ui.hyperlink_to(format!("{} Open on Spansh", icon::ARROW_SQUARE_OUT), &t.web_url);`
- L552 · {} Nothing within {asked} ly, so the search was widened to {} ly. — `ui.add(egui::Label::new(RichText::new(format!("{} Nothing within {asked} ly, so the search was widened to {} ly.", icon::INFO, t.radius)).color(pal::WARN)).wrap());`
- L556 · known-species
- L557 · System · Base value · Planets and species on record
- L562 · `ui.label(RichText::new((i + 1).to_string()).color(pal::FAINT));`
- L563 · Click to copy — `if ui.link(RichText::new(&s.name).color(pal::TEXT)).on_hover_text("Click to copy").clicked() {`
- L564 · `ui.ctx().copy_text(s.name.clone());`
- L566 · `ui.label(RichText::new(short_credits(s.value() as i64)).color(pal::GOLD));`
- L570 · `let short = b.name.strip_prefix(&s.name).map(str::trim).filter(|n| !n.is_empty()).unwrap_or(&b.name);`
- L572 · {short} · {:.0} ls — `ui.label(RichText::new(format!("{short} · {:.0} ls", b.distance_to_arrival)).color(pal::TEXT));`
- L573 · `ui.add(egui::Label::new(RichText::new(species.join(" · ")).size(size::FOOTNOTE).color(pal::DIM)).wrap());`
- L582 · Route data © Spansh (spansh.co.uk) — `ui.label(RichText::new("Route data © Spansh (spansh.co.uk)").size(size::CAPTION).color(pal::FAINT));`

### show_page

[Source lines 588–613](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exobio.rs#L588-L613)

- L596 · Sampling — `card_tinted(ui, icon::PLANT, "Sampling", pal::GOOD, |ui| match &gs.exobio.current {`
- L599 · No sample in progress — `ui.label(RichText::new("No sample in progress").font(display(size::TITLE3)).color(pal::TEXT));`
- L600 · Use the genetic sampler on a plant: progress, the distance to the next valid sample and the colony range appear here live. — `ui.add(egui::Label::new(RichText::new("Use the genetic sampler on a plant: progress, the distance to the next valid sample and the colony range appear here live.").color…`
- L610 · This changes only this list in Praetorium, nothing in the game or its journals, and it stays cleared when Praetorium starts again. Clear it when Vista Genomics has nothing left to sell. \"S…

### unlisted_note

[Source lines 614–628](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exobio.rs#L614-L628)

- L615 · %-d %b %Y
- L617 · on {first} · between {first} and {last}
- L619 · a sale {when} without listing its samples
- L620 · {n} sales {when} without listing their samples
- L622 · The game logged {logged}, so Praetorium can't tell which of these were sold, or for how much. If Vista Genomics has nothing left to sell, use Clear list.

### clear_question

[Source lines 629–637](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exobio.rs#L629-L637)

- L631 · Clear this sample from the list?
- L632 · Clear these {n} samples from the list?

### unsold

[Source lines 638–704](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exobio.rs#L638-L704)

- L640 · Unsold Vista Genomics data — `card_tinted(ui, icon::FLASK, "Unsold Vista Genomics data", pal::GOLD, |ui| {`
- L645 · estimated base payout — `crate::widgets::stat(ui, "estimated base payout", short_credits(base), pal::GOLD);`
- L647 · if indicated bonuses pay — `crate::widgets::stat(ui, "if indicated bonuses pay", short_credits(conditional), pal::WARN);`
- L649 · samples — `crate::widgets::stat(ui, "samples", bio.unsold.len().to_string(), pal::TEXT);`
- L650 · recorded sale proceeds — `crate::widgets::stat(ui, "recorded sale proceeds", short_credits(bio.sold_total), pal::DIM);`
- L655 · No samples listed since you cleared this list. · No unsold samples in your journals.
- L656 · `ui.label(RichText::new(text).color(pal::DIM));`
- L661 · `ui.label(RichText::new(icon::WARNING).color(pal::WARN));`
- L662 · `ui.add(egui::Label::new(RichText::new(unlisted_note(&doubtful)).color(pal::TEXT)).wrap());`
- L667 · `ui.label(RichText::new(clear_question(bio.unsold.len())).color(pal::TEXT));`
- L668 · `footnote(ui, CLEAR_TIP);`
- L671 · Clear — `if button(ui, "Clear").clicked() {`
- L675 · Cancel — `if button(ui, "Cancel").clicked() {`
- L679 · Clear list — `} else if button(ui, "Clear list").on_hover_text(CLEAR_TIP).clicked() {`
- L684 · unsoldbio-scroll
- L685 · unsoldbio
- L687 · `ui.label(RichText::new(&r.species).color(pal::TEXT));`
- L688 · `ui.label(RichText::new(&r.body_name).color(pal::DIM));`
- L689 · `ui.label(RichText::new(`
- L690 · Base value unknown
- L691 · {} base · {} if first logged
- L692 · {} base
- L700 · Organic data is lost if you die. Sell it at Vista Genomics. — `ui.add(egui::Label::new(RichText::new("Organic data is lost if you die. Sell it at Vista Genomics.").size(size::FOOTNOTE).color(pal::DIM)).wrap());`

### sampling

[Source lines 705–751](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exobio.rs#L705-L751)

- L707 · `ui.add(egui::Label::new(RichText::new(&cur.species).font(display(size::TITLE))).wrap());`
- L709 · `badge(ui, &short_credits(v), pal::GOLD);`
- L713 · `ui.label(RichText::new(var).color(pal::DIM));`
- L723 · Sample {} of 3 — `ui.label(RichText::new(format!("Sample {} of 3", cur.stage)).font(display(size::HEADLINE)));`
- L727 · Colony range {r:.0} m: samples must be at least this far apart. — `ui.add(egui::Label::new(RichText::new(format!("Colony range {r:.0} m: samples must be at least this far apart.")).color(pal::DIM)).wrap());`
- L730 · Position appears once you're on the surface. — `ui.add(egui::Label::new(RichText::new("Position appears once you're on the surface.").size(size::FOOTNOTE).color(pal::DIM)).wrap());`
- L734 · Sample positions are only recorded while Praetorium is running. — `ui.add(egui::Label::new(RichText::new("Sample positions are only recorded while Praetorium is running.").size(size::FOOTNOTE).color(pal::DIM)).wrap());`
- L741 · {} {:.0} m · OK to sample · {} {:.0} m · too close
- L742 · `ui.label(RichText::new(txt).font(display(size::TITLE)).color(col));`
- L746 · Move another {:.0} m away from the nearest sample — `ui.label(RichText::new(format!("Move another {:.0} m away from the nearest sample", (r - nearest).max(0.0))).color(pal::WARN));`

### bio_bodies

[Source lines 805–1030](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exobio.rs#L805-L1030)

- L806 · Biological signals in this system — `card_tinted(ui, icon::PLANET, "Biological signals in this system", pal::MINT, |ui| {`
- L808 · No system data. — `ui.label(RichText::new("No system data.").color(pal::DIM));`
- L811 · `let mut bodies: Vec<_> = sys.bodies.values().filter(|b| b.bio_signals > 0 || !b.organics.is_empty()).collect();`
- L813 · No biological signals detected · FSS-scan the system; bodies with life appear here, DSS-map them to reveal the genera. — `empty(ui, icon::PLANT, "No biological signals detected", "FSS-scan the system; bodies with life appear here, DSS-map them to reveal the genera.");`
- L821 · `.column(Column::initial(110.0).clip(true))`
- L822 · `.column(Column::initial(70.0))`
- L823 · `.column(Column::initial(76.0))`
- L824 · `.column(Column::initial(70.0))`
- L825 · `.column(Column::initial(170.0).clip(true))`
- L826 · `.column(Column::remainder().clip(true))`
- L827 · `.header(30.0, |mut h| {`
- L828 · Body · Signals · Gravity · Temp · Atmosphere · Genera / species
- L829 · `h.col(|ui| th(ui, t));`
- L835 · `row.col(|ui| {`
- L836 · `ui.label(b.short_name(&sys.name));`
- L838 · `row.col(|ui| {`
- L839 · `ui.label(RichText::new(b.bio_signals.to_string()).color(pal::GOOD));`
- L841 · `row.col(|ui| {`
- L843 · `ui.label(format!("{g:.2} g"));`
- L846 · `row.col(|ui| {`
- L848 · `ui.label(format!("{t:.0} K"));`
- L851 · `row.col(|ui| {`
- L852 · `ui.label(RichText::new(b.atmosphere.clone().unwrap_or_else(|| "—".into())).color(pal::DIM));`
- L854 · `row.col(|ui| {`
- L859 · Map with the DSS to reveal the genera — `ui.label(RichText::new("Map with the DSS to reveal the genera").color(pal::DIM));`
- L862 · Species score · {} Cr base · colony {} m — `badge(ui, &format!("{} {:.0}/100", p.species, p.likelihood * 100.0), pal::FAINT).on_hover_text(format!("Species score · {} Cr base · colony {} m", nexus_data::names::gro…`
- L881 · {}? {}{range} — `Some(p) => badge(ui, &format!("{}? {}{range}", p.species, short_credits(p.value)), pal::CYAN),`
- L882 · {g}{range} — `None => badge(ui, &format!("{g}{range}"), pal::CYAN),`
- L893 · Totals — `card_tinted(ui, icon::CHART_BAR, "Totals", pal::BLUE, |ui| {`
- L894 · biototals
- L895 · Species analysed — `kv(ui, "Species analysed", gs.exobio.analysed_total.to_string());`
- L896 · Sold to Vista Genomics — `kv(ui, "Sold to Vista Genomics", credits(gs.exobio.sold_total));`
- L897 · Exobiologist rank — `kv(ui, "Exobiologist rank", gs.cmdr.rank_name(nexus_data::ranks::RankKind::Exobiologist));`

## Current body evidence and explanatory states

[pages/exobio/evidence.rs, lines 1–699](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exobio/evidence.rs#L1-L699)

### provenance

[Source lines 126–161](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exobio/evidence.rs#L126-L161)

- L128 · Sure Value (Spansh)
- L129 · Bonus Hunt (Spansh and local footfall records)
- L130 · Road to Riches (Spansh)
- L133 · {source} · From {}, {} ly{} · {} · Requested {} local time
- L137 · (widened from {} ly)
- L142 · %d %b %Y, %H:%M:%S

### income_report

[Source lines 184–198](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exobio/evidence.rs#L184-L198)

- L186 · `let report = self.income_report.as_ref().filter(|(key, _, _)| context.same_research(key));`
- L189 · Refreshing previous research. · Previous research.
- L190 · {status} Recheck time-sensitive evidence before travelling.\n{}
- L192 · Research in progress. Showing available results.\n{}
- L194 · Researching permitted income opportunities.

### regional

[Source lines 265–277](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exobio/evidence.rs#L265-L277)

- L271 · `.filter(move |(key, _)| context.is_some_and(|context| {`
- L275 · `.filter(move |search| search.request.fresh(now))`

### searches

[Source lines 290–306](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exobio/evidence.rs#L290-L306)

- L299 · `.filter(move |search| {`

### regional_request

[Source lines 315–318](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exobio/evidence.rs#L315-L318)

- L316 · `self.search_context.as_ref().filter(|request| request.position.is_some()).cloned()`

### finite_position

[Source lines 467–472](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exobio/evidence.rs#L467-L472)

- L470 · `.filter(|pos| pos.iter().all(|axis| axis.is_finite()))`

### recorded

[Source lines 484–564](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exobio/evidence.rs#L484-L564)

- L493 · `let rows = tour`
- L522 · `.filter(|name| valid_name(name))`
- L545 · Recorded species list shortened. First-logged eligibility unknown.
- L547 · First-logged eligibility unknown.
- L559 · {stops} requested stops · {minimum} Cr minimum per planet · {jump:.1} ly jump range

### regional_search

[Source lines 565–599](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exobio/evidence.rs#L565-L599)

- L597 · No regional search was attempted.

### mapping

[Source lines 600–624](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exobio/evidence.rs#L600-L624)

- L616 · Provider mapping estimate. Verify equipment, scan and access on arrival.
- L621 · Bounded mapping search

### predicted

[Source lines 625–699](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exobio/evidence.rs#L625-L699)

- L652 · `conditional: u64::try_from(candidate.value_first_logged).ok().filter(|value| *value > candidate.value_base as u64),`
- L655 · `observed_at: candidate.last_data.filter(|at| *at > 0 && *at <= request.at.0).map(Timestamp),`
- L657 · No mapping or sampling report was available. First-logged eligibility unknown.
- L658 · Genus reported by a mapping record. First-logged eligibility unknown.
- L670 · {} · {} · Species score at least {:.0}% · Arrival distance {} · Gravity {}
- L673 · Missing reports and mapped genus
- L674 · Missing reports
- L675 · Mapped genus
- L676 · All report types hidden
- L680 · any
- L685 · any
