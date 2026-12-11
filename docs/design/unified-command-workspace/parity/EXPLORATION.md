# Exploration source items

These spans pin the alpha.14 interface at `fe76f6efac9a2bb06d1cc9a853518498a0929fdc`. Entries list literal labels, choices, messages and selected binding expressions. A source line with a formatter or generated row includes its underlying data, conditions, default state and available actions. The linked full span governs each item and captures dynamic values and branches that do not have a literal label. Short excerpts omit source formatting.

For each item, apply the destination row in the [mandatory UI parity register](../UI_PARITY_REGISTER.md). The same-page region and checks in that row apply to each linked span. Preserve original trigger/visibility and keyboard/pointer access. Runtime parity evidence is pending DESIGN-02.

## Current system, Find valuable bodies, Unsold data, History and Codex

[pages/exploration.rs, lines 1–1232](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exploration.rs#L1-L1232)

### new

[Source lines 107–120](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exploration.rs#L107-L120)

- L109 · find
- L110 · history
- L111 · unsold

### show

[Source lines 121–161](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exploration.rs#L121-L161)

- L124 · Current system · Find valuable bodies · Unsold data · History · Codex — `if let Some(t) = widgets::tabs(ui, st.tab, &[(Tab::Current, "Current system"), (Tab::Find, "Find valuable bodies"), (Tab::Unsold, "Unsold data"), (Tab::History, "History…`
- L134 · {unsold} unsold · {} — `ui.label(RichText::new(format!("{unsold} unsold · {}", short_credits(ex.unsold_value()))).font(display(size::CALLOUT)).color(pal::GOLD));`
- L136 · All sold · last sale {} · {} · %d %b — `ui.label(RichText::new(format!("All sold · last sale {} · {}", s.ts.to_local_string("%d %b"), short_credits(s.earnings))).font(display(size::CALLOUT)).color(pal::DIM));`
- L145 · current-system
- L151 · find-bodies
- L153 · No unsold cartographic data.

### nothing_scanned

[Source lines 162–197](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exploration.rs#L162-L197)

- L168 · {name} is populated
- L169 · Every body here was discovered long ago, so scanning pays very little. Explorers earn in unpopulated space: Find valuable bodies plans a tour there.
- L173 · Nothing scanned in {name} yet
- L175 · {n} bodies detected by the discovery scan. Open the FSS to resolve them: values, signals and first-discovery flags appear here as you scan.
- L176 · Honk (discovery scan) and open the FSS: every body appears here as you resolve it.
- L181 · `card_tinted(ui, icon::PLANET, &title, pal::TEAL, |ui| {`
- L182 · `ui.add(egui::Label::new(RichText::new(&hint).color(pal::DIM)).wrap());`
- L184 · {} Find valuable bodies
- L190 · `empty(ui, icon::PLANET, &title, &hint);`
- L192 · {} Find valuable bodies

### status_badge

[Source lines 198–215](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exploration.rs#L198-L215)

- L198 · `fn status_badge(ui: &mut Ui, s: &SystemScan) -> egui::Response {`
- L200 · Unsold — `DataStatus::Unsold => badge(ui, "Unsold", pal::GOLD),`
- L201 · Sold {} · %d %b — `DataStatus::Sold(ts) => badge(ui, &format!("Sold {}", ts.to_local_string("%d %b")), pal::GOOD),`
- L202 · Partly sold — `DataStatus::SoldThenUnsold(ts) => badge(ui, "Partly sold", pal::GOLD).on_hover_text(format!(`
- L203 · Sold on {}. What you scanned or mapped here since isn't sold yet: about {}, and only that counts as unsold. Value is the whole system's.
- L204 · %d %b
- L207 · Sold {} · %d %b — `DataStatus::SoldThenLost(ts) => badge(ui, &format!("Sold {}", ts.to_local_string("%d %b")), pal::GOOD)`
- L208 · What you scanned or mapped here after that sale was lost when the ship was destroyed. — `.on_hover_text("What you scanned or mapped here after that sale was lost when the ship was destroyed."),`
- L209 · Not sellable — `DataStatus::NotSellable => badge(ui, "Not sellable", pal::WARN)`
- L210 · Scanned before a sale that Universal Cartographics didn't buy. The game keeps refusing it, so it's left out of unsold totals. — `.on_hover_text("Scanned before a sale that Universal Cartographics didn't buy. The game keeps refusing it, so it's left out of unsold totals."),`
- L211 · Lost · Unsold when the ship was destroyed. — `DataStatus::Lost => badge(ui, "Lost", pal::BAD).on_hover_text("Unsold when the ship was destroyed."),`

### history

[Source lines 216–296](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exploration.rs#L216-L296)

- L220 · No scans yet · Every system you scan is listed here, sold or not. — `empty(ui, icon::CLOCK_COUNTER_CLOCKWISE, "No scans yet", "Every system you scan is listed here, sold or not.");`
- L223 · `let count = |f: HistoryFilter| all.iter().filter(|s| keep(f, s.status())).count();`
- L225 · `ui.label(`
- L226 · {} systems scanned · {} sales · {} earned
- L233 · All {}
- L234 · Unsold {}
- L235 · Sold {}
- L236 · Not sellable {}
- L240 · Lost {lost}
- L243 · `widgets::segmented(ui, &mut st.history, &opts);`
- L245 · Data scanned before a sale that Universal Cartographics didn't buy. The game keeps refusing it, so it's left out of unsold totals. — `footnote(ui, "Data scanned before a sale that Universal Cartographics didn't buy. The game keeps refusing it, so it's left out of unsold totals.");`
- L248 · `let mut list: Vec<&SystemScan> = all.into_iter().filter(|s| keep(st.history, s.status())).collect();`
- L251 · Nothing here — `empty(ui, icon::CHECK_CIRCLE, "Nothing here", "");`
- L255 · history
- L260 · `.column(Column::initial(280.0).at_least(160.0).clip(true))`
- L261 · `.column(Column::initial(70.0))`
- L262 · `.column(Column::initial(100.0))`
- L263 · `.column(Column::initial(130.0))`
- L264 · `.column(Column::remainder())`
- L265 · `.header(30.0, |mut h| {`
- L266 · System · Bodies · Value · Data · Last visit
- L267 · `h.col(|ui| th(ui, t));`
- L273 · `row.col(|ui| {`
- L274 · `ui.label(&s.name);`
- L276 · `row.col(|ui| {`
- L277 · `ui.label(s.scanned_bodies().to_string());`
- L279 · `row.col(|ui| {`
- L280 · `ui.label(RichText::new(short_credits(s.value())).color(pal::GOLD));`
- L282 · `row.col(|ui| {`
- L283 · `status_badge(ui, s);`
- L285 · `row.col(|ui| {`
- L286 · %d %b %H:%M — `ui.label(RichText::new(s.last_visit.to_local_string("%d %b %H:%M")).color(pal::DIM));`

### find_bodies

[Source lines 308–406](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exploration.rs#L308-L406)

- L311 · Find valuable bodies — `card_tinted(ui, icon::COINS, "Find valuable bodies", pal::GOLD, |ui| {`
- L313 · `egui::Label::new(`
- L314 · A tour of systems with bodies worth scanning: Earth-likes, water and ammonia worlds, terraformables (Spansh's Road to Riches). Spansh skips populated systems, so from the bubble the search…
- L325 · From {} — `ui.add(egui::TextEdit::singleline(&mut f.from).hint_text(format!("From {}", gs.location.system)).desired_width(200.0).margin(egui::Margin::symmetric(10, 6)))`
- L326 · Where the tour starts: empty for where you are now. — `.on_hover_text("Where the tour starts: empty for where you are now.");`
- L327 · All valuable · Earth-likes · Ammonia worlds · Rocky & metal-rich — `widgets::segmented(ui, &mut f.kind, &[(BodyFilter::All, "All valuable"), (BodyFilter::EarthLike, "Earth-likes"), (BodyFilter::Ammonia, "Ammonia worlds"), (BodyFilter::Ro…`
- L328 · {} Searching… · {} Search
- L331 · `ui.spinner();`
- L335 · your ship · your {n} — `let ship = gs.fleet.current().map(|s| s.type_name.clone()).filter(|n| !n.is_empty()).map_or_else(|| "your ship".to_string(), |n| format!("your {n}"));`
- L337 · Within · How far from the start Spansh looks, up to 1,000 ly. When it finds nothing (it skips populated systems), the search widens by itself. — `bar.field("Within", "How far from the start Spansh looks, up to 1,000 ly. When it finds nothing (it skips populated systems), the search widens by itself.", |ui| {`
- L340 · Stops · Systems in the tour: Spansh plans up to 2,000. — `bar.field("Stops", "Systems in the tour: Spansh plans up to 2,000.", |ui| {`
- L343 · Jump range · Follows {ship}'s range until you change it. Spansh plans with 10 to 100 ly. — `bar.field("Jump range", &format!("Follows {ship}'s range until you change it. Spansh plans with 10 to 100 ly."), |ui| {`
- L347 · Bodies worth at least · Bodies worth less than this are left out of the tour. — `bar.field("Bodies worth at least", "Bodies worth less than this are left out of the tour.", |ui| {`
- L354 · Furthest from the star · Bodies further out take long to reach in supercruise. — `bar.field("Furthest from the star", "Bodies further out take long to reach in supercruise.", |ui| {`
- L357 · Values · What a body is worth to you: once mapped with the Detailed Surface Scanner, or from the FSS scan alone (quicker, but it pays much less). — `bar.field("Values", "What a body is worth to you: once mapped with the Detailed Surface Scanner, or from the FSS scan alone (quicker, but it pays much less).", |ui| {`
- L358 · If I map them · Scan only — `widgets::segmented(ui, &mut f.mapping, &[(true, "If I map them"), (false, "Scan only")]);`
- L391 · `empty(`
- L394 · Nothing worth scanning within {} ly
- L395 · Spansh skips populated systems and found no bodies that match, even with the search widened. Lower \"Bodies worth at least\", or start from somewhere further out.
- L401 · Route data © Spansh (spansh.co.uk) — `ui.label(RichText::new("Route data © Spansh (spansh.co.uk)").size(size::CAPTION).color(pal::FAINT));`

### tour_results

[Source lines 407–459](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exploration.rs#L407-L459)

- L409 · `let stops: Vec<_> = t.route.systems.iter().filter(|s| !s.bodies.is_empty()).collect();`
- L411 · `ui.label(`
- L413 · {} systems · {} bodies · ~{} {} · about {} jumps
- L417 · if you map them · from FSS scans
- L423 · {} Follow this route · Shows it on the Navigation page and copies the next system after every jump — `if widgets::primary_button(ui, &format!("{} Follow this route", icon::NAVIGATION_ARROW)).on_hover_text("Shows it on the Navigation page and copies the next system after…`
- L424 · Road to riches
- L426 · {} Open on Spansh — `ui.hyperlink_to(format!("{} Open on Spansh", icon::ARROW_SQUARE_OUT), &t.web_url);`
- L429 · {} Nothing within {asked} ly (Spansh skips populated systems), so the search was widened to {} ly. — `ui.add(egui::Label::new(RichText::new(format!("{} Nothing within {asked} ly (Spansh skips populated systems), so the search was widened to {} ly.", icon::INFO, t.radius)…`
- L433 · riches
- L434 · System · Jumps · Value · Bodies to scan
- L439 · `ui.label(RichText::new((i + 1).to_string()).color(pal::FAINT));`
- L440 · Click to copy — `if ui.link(RichText::new(&s.name).color(pal::TEXT)).on_hover_text("Click to copy").clicked() {`
- L441 · `ui.ctx().copy_text(s.name.clone());`
- L443 · `ui.label(RichText::new(s.jumps.max(1).to_string()).color(pal::DIM));`
- L444 · `ui.label(RichText::new(short_credits(s.value() as i64)).color(pal::GOLD));`
- L448 · `let short = b.name.strip_prefix(&s.name).map(str::trim).filter(|n| !n.is_empty()).unwrap_or(&b.name);`
- L449 · Body
- L450 · (terraformable)
- L451 · {short} · {kind}{terra} · {:.0} ls · {} — `ui.add(egui::Label::new(RichText::new(format!("{short} · {kind}{terra} · {:.0} ls · {}", b.distance_to_arrival, short_credits(b.exploration_value() as i64))).color(pal::…`

### systems_list

[Source lines 460–516](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exploration.rs#L460-L516)

- L462 · `empty(ui, icon::CHECK_CIRCLE, empty_text, "");`
- L467 · {} systems · {} — `ui.label(RichText::new(format!("{} systems · {}", list.len(), short_credits(total))).font(display(size::HEADLINE)).color(pal::GOLD));`
- L469 · `footnote(`
- L471 · Where you sold data before, only what you scanned or mapped since counts. A planet mapped after you sold its scan counts at its full mapped value: what Universal Cartographics pays for it t…
- L480 · `.column(Column::initial(280.0).at_least(160.0).clip(true))`
- L481 · `.column(Column::initial(80.0))`
- L482 · `.column(Column::initial(110.0))`
- L483 · `.column(Column::initial(110.0))`
- L484 · `.column(Column::remainder())`
- L485 · `.header(30.0, |mut h| {`
- L486 · System · Bodies · Value · If mapped · Last visit
- L487 · `h.col(|ui| th(ui, t));`
- L493 · `row.col(|ui| {`
- L494 · `ui.label(&s.name);`
- L496 · `row.col(|ui| {`
- L497 · `ui.label(s.unsold_bodies().to_string());`
- L499 · `row.col(|ui| {`
- L500 · `ui.label(RichText::new(short_credits(s.unsold_value())).color(pal::GOLD));`
- L502 · `row.col(|ui| {`
- L503 · `ui.label(short_credits(s.unsold_potential_value()));`
- L505 · `row.col(|ui| {`
- L506 · %d %b %H:%M — `ui.label(RichText::new(s.last_visit.to_local_string("%d %b %H:%M")).color(pal::DIM));`

### system_view

[Source lines 517–642](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exploration.rs#L517-L642)

- L520 · {} Back to the current system — `if st.system.is_some() && Some(sys.address) != gs.exploration.current && widgets::button(ui, &format!("{} Back to the current system", icon::ARROW_U_UP_LEFT)).clicked() {`
- L530 · `ui.add(egui::Label::new(RichText::new(text).font(display(size::TITLE3)).color(color)).wrap());`
- L533 · `ui.add(egui::Label::new(RichText::new(text).size(size::FOOTNOTE).color(pal::DIM)).wrap());`
- L538 · System — `card_tinted(ui, icon::PLANET, "System", pal::TEAL, |ui| {`
- L540 · Back to the current system — `if st.system.is_some() && Some(sys.address) != gs.exploration.current && widgets::button(ui, "Back to the current system").clicked() {`
- L546 · FSS progress — `card_tinted(ui, icon::BROADCAST, "FSS progress", pal::BLUE, |ui| {`
- L547 · {scanned} / {total} bodies · {scanned} bodies
- L552 · {n} non-body signals — `note(ui, format!("{n} non-body signals"));`
- L557 · Value — `card_tinted(ui, icon::COINS, "Value", pal::GOLD, |ui| {`
- L559 · {} if all mapped — `note(ui, format!("{} if all mapped", short_credits(sys.potential_value())));`
- L563 · Signals — `card_tinted(ui, icon::PLANT, "Signals", pal::GOOD, |ui| {`
- L566 · {bio} bio · {geo} geo
- L568 · {} stations, carriers and other signal sources, listed below — `note(ui, format!("{} stations, carriers and other signal sources, listed below", sys.signals.len()));`
- L578 · `let mut bodies: Vec<&Body> = sys.bodies.values().filter(|b| b.kind != BodyKind::BeltCluster).collect();`
- L600 · detail-height

### of

[Source lines 643–667](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exploration.rs#L643-L667)

- L645 · FleetCarrier
- L646 · SquadronCarrier
- L647 · Megaship · StationMegaShip
- L648 · Installation
- L649 · Combat
- L650 · ResourceExtraction
- L651 · USS
- L652 · NavBeacon · TouristBeacon
- L653 · Titan
- L654 · Station · Outpost

### label

[Source lines 668–683](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exploration.rs#L668-L683)

- L668 · `fn label(self) -> &'static str {`
- L670 · Stations
- L671 · Installations
- L672 · Megaships
- L673 · Conflict zones
- L674 · Resource extraction sites
- L675 · Unidentified signal sources
- L676 · Beacons
- L677 · Titans
- L678 · Other signals
- L679 · Squadron carriers
- L680 · Fleet carriers

### station_kind

[Source lines 730–742](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exploration.rs#L730-L742)

- L732 · StationCoriolis · Coriolis starport
- L734 · StationONeilOrbis · StationONeilCylinder · Orbis starport
- L735 · StationBernalSphere · Ocellus starport
- L736 · StationAsteroid · Asteroid base
- L737 · Outpost · Outpost
- L738 · Station

### signal_text

[Source lines 743–762](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exploration.rs#L743-L762)

- L745 · `let faction = || s.faction.clone().filter(|f| !f.is_empty() && !f.starts_with('$')).unwrap_or_default();`
- L750 · StationMegaShip · dockable
- L752 · threat {n}
- L753 · `(s.uss_type.clone().unwrap_or_else(|| s.name.clone()), [threat, faction()].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" · "))`

### signals_panel

[Source lines 763–823](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exploration.rs#L763-L823)

- L776 · `let earlier = sys.signals.iter().filter(|s| !fresh(s)).count();`
- L780 · `ui.label(RichText::new(icon::BROADCAST).size(20.0).color(pal::BLUE));`
- L781 · Signals in {} — `ui.label(RichText::new(format!("Signals in {}", sys.name)).font(display(size::TITLE3)).color(pal::TEXT));`
- L782 · this visit · your last visit
- L783 · {n} signal sources · {} seen {visit} · {n} signal sources
- L784 · `ui.label(RichText::new(seen).color(pal::DIM));`
- L787 · this time · on your last visit
- L788 · The list keeps what earlier visits saw: carriers come and go, so the {earlier} not seen {time} show when they were.
- L792 · `footnote(`
- L794 · From your journal: the game lists a system's signal sources as you enter or drop out of supercruise there, and the Full Spectrum Scanner (FSS) adds what it finds. Click a name to copy it.{o…

### signal_cell

[Source lines 845–881](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exploration.rs#L845-L881)

- L846 · signal
- L848 · %d %b %H:%M
- L850 · Seen this visit, {seen}.
- L851 · Seen on your last visit, {seen}.
- L852 · Last seen {seen}, on an earlier visit: it may be gone since.
- L853 · Last seen {seen}, on an earlier visit.
- L855 · {}\n{tip} Click to copy. — `let resp = resp.on_hover_text(format!("{}\n{tip} Click to copy.", s.name));`
- L857 · `ui.ctx().copy_text(s.name.clone());`
- L864 · seen {} · %d %b
- L865 · {detail} · {when}
- L874 · {detail}

### depth

[Source lines 889–892](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exploration.rs#L889-L892)

- L890 · Null — `b.parents.iter().filter(|(k, _)| k != "Null").count().saturating_sub(1)`

### type_label

[Source lines 893–903](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exploration.rs#L893-L903)

- L897 · Ring
- L898 · Belt cluster
- L899 · Barycentre
- L900 · Unscanned

### body_table

[Source lines 915–1005](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exploration.rs#L915-L1005)

- L917 · bodies
- L923 · `.column(Column::initial(130.0).at_least(90.0).clip(true))`
- L924 · `.column(Column::initial(150.0).at_least(90.0).clip(true))`
- L925 · `.column(Column::initial(84.0))`
- L926 · `.column(Column::initial(92.0))`
- L927 · `.column(Column::initial(92.0))`
- L928 · `.column(Column::initial(70.0))`
- L929 · `.column(Column::initial(70.0))`
- L930 · `.column(Column::remainder().at_least(160.0).clip(true))`
- L931 · `.header(30.0, |mut h| {`
- L932 · Body · Type · Distance · Value · Mapped · Gravity · Temp · Notes
- L933 · `h.col(|ui| th(ui, t));`
- L941 · `row.col(|ui| {`
- L944 · {indent}{prefix}{}
- L948 · `ui.label(t);`
- L950 · `row.col(|ui| {`
- L955 · `ui.label(t);`
- L957 · `row.col(|ui| {`
- L958 · `ui.label(RichText::new(format!("{:.0} ls", b.distance_ls)).color(pal::DIM));`
- L960 · `row.col(|ui| {`
- L963 · `row.col(|ui| {`
- L966 · `ui.label(RichText::new(short_credits(b.value.mapped)).color(col));`
- L969 · `row.col(|ui| {`
- L972 · `ui.label(RichText::new(format!("{g:.2} g")).color(col));`
- L975 · `row.col(|ui| {`
- L977 · `ui.label(RichText::new(format!("{t:.0} K")).color(pal::DIM));`
- L980 · `row.col(|ui| {`
- L983 · Landable — `ui.label(RichText::new(icon::FOOTPRINTS).color(if b.footfall { pal::GOOD } else { pal::DIM })).on_hover_text("Landable");`
- L987 · {} {} ≈{} base
- L988 · {} (species score {:.0}/100) — `badge(ui, &label, pal::GOOD).on_hover_text(b.likely_species().iter().map(|p| format!("{} (species score {:.0}/100)", p.species, p.likelihood * 100.0)).collect::<Vec<_>>(…`
- L993 · `for t in tags.iter().filter(|t| !matches!(t, Interest::BioSignals | Interest::GeoSignals)).take(3) {`
- L994 · `badge(ui, t.label(), interest_color(*t));`

### body_detail

[Source lines 1006–1146](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exploration.rs#L1006-L1146)

- L1007 · `card(ui, "", |ui| {`
- L1009 · `ui.add(egui::Label::new(RichText::new(b.short_name(&sys.name)).font(display(size::TITLE3))).truncate());`
- L1011 · Close
- L1016 · `ui.label(RichText::new(type_label(b)).color(pal::ACCENT_SOFT));`
- L1019 · `badge(ui, t.label(), interest_color(t));`
- L1023 · bodydetail
- L1024 · Value now — `kv(ui, "Value now", RichText::new(short_credits(b.value.current)).color(pal::GOLD));`
- L1026 · If mapped — `kv(ui, "If mapped", short_credits(b.value.mapped));`
- L1028 · Distance — `kv(ui, "Distance", format!("{:.1} ls", b.distance_ls));`
- L1030 · Mass — `kv(ui, "Mass", format!("{m:.4} EM"));`
- L1033 · Mass · {m:.3} solar — `kv(ui, "Mass", format!("{m:.3} solar"));`
- L1036 · Radius — `kv(ui, "Radius", format!("{:.0} km", r / 1000.0));`
- L1039 · Gravity — `kv(ui, "Gravity", format!("{g:.2} g"));`
- L1042 · Temperature — `kv(ui, "Temperature", format!("{t:.0} K"));`
- L1044 · `if let Some(p) = b.pressure_atm().filter(|p| *p > 0.0) {`
- L1045 · Pressure · {p:.3} atm — `kv(ui, "Pressure", format!("{p:.3} atm"));`
- L1048 · Atmosphere — `kv(ui, "Atmosphere", a.clone());`
- L1051 · Volcanism — `kv(ui, "Volcanism", v.clone());`
- L1054 · Terraform — `kv(ui, "Terraform", t.clone());`
- L1057 · Day length · (locked) — `kv(ui, "Day length", format!("{:.1} h{}", p.abs() / 3600.0, if b.tidal_lock { " (locked)" } else { "" }));`
- L1060 · Orbit · {:.1} days — `kv(ui, "Orbit", format!("{:.1} days", p / 86_400.0));`
- L1063 · Eccentricity — `kv(ui, "Eccentricity", format!("{e:.3}"));`
- L1066 · First discovery!
- L1067 · Already discovered
- L1070 · Discovery — `kv(ui, "Discovery", disc);`
- L1073 · You have walked here
- L1074 · Nobody has set foot here
- L1075 · Visited before
- L1077 · Footfall — `kv(ui, "Footfall", ff);`
- L1081 · {p} probes (target {t})
- L1082 · yes
- L1084 · Mapped — `kv(ui, "Mapped", eff);`
- L1089 · Signals — `ui.label(RichText::new("Signals").font(display(size::FOOTNOTE)).color(pal::DIM));`
- L1096 · Biology — `ui.label(RichText::new("Biology").font(display(size::FOOTNOTE)).color(pal::DIM));`
- L1101 · `None => ui.label(RichText::new(g).color(pal::DIM)),`
- L1107 · Predicted species — `ui.label(RichText::new("Predicted species").font(display(size::FOOTNOTE)).color(pal::DIM));`
- L1108 · `for p in b.predictions.iter().filter(|p| p.likelihood >= 0.05).take(10) {`
- L1110 · Rule-based species score — `ui.label(RichText::new(format!("{:>3.0}/100", p.likelihood * 100.0)).monospace().color(pal::DIM)).on_hover_text("Rule-based species score");`
- L1111 · `ui.label(RichText::new(&p.species).color(pal::TEXT));`
- L1112 · {} base — `ui.label(RichText::new(format!("{} base", short_credits(p.value))).color(pal::GOLD));`
- L1113 · {} if first logged — `ui.label(RichText::new(format!("{} if first logged", short_credits(nexus_data::bio_predict::payout(p.value, true)))).color(pal::DIM));`
- L1115 · `ui.label(RichText::new(v).small().color(pal::DIM));`
- L1117 · `ui.label(RichText::new(format!("{} m", p.colony_range_m)).small().color(pal::DIM));`
- L1120 · First-logged eligibility is confirmed by a sale. — `footnote(ui, "First-logged eligibility is confirmed by a sale.");`
- L1124 · Materials — `ui.label(RichText::new("Materials").font(display(size::FOOTNOTE)).color(pal::DIM));`
- L1127 · arsenic · germanium · niobium · polonium · vanadium · yttrium · cadmium
- L1128 · {} {:.1}%
- L1135 · Rings — `ui.label(RichText::new("Rings").font(display(size::FOOTNOTE)).color(pal::DIM));`
- L1137 · eRingClass_
- L1140 · {n} × {k} hotspot — `ui.label(RichText::new(format!(" {n} × {k} hotspot")).color(pal::GOLD));`

### codex

[Source lines 1147–1232](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/exploration.rs#L1147-L1232)

- L1150 · No codex entries yet · Scan anything new and it shows up here. — `empty(ui, icon::BOOK_BOOKMARK, "No codex entries yet", "Scan anything new and it shows up here.");`
- L1157 · `.column(Column::initial(124.0))`
- L1158 · `.column(Column::initial(260.0).clip(true))`
- L1159 · `.column(Column::initial(160.0).clip(true))`
- L1160 · `.column(Column::initial(200.0).clip(true))`
- L1161 · `.column(Column::remainder().clip(true))`
- L1162 · `.header(30.0, |mut h| {`
- L1163 · When · Entry · Category · System · Region
- L1164 · `h.col(|ui| th(ui, t));`
- L1170 · `row.col(|ui| {`
- L1171 · %d %b %H:%M — `ui.label(RichText::new(c.ts.to_local_string("%d %b %H:%M")).color(pal::DIM));`
- L1173 · `row.col(|ui| {`
- L1176 · `row.col(|ui| {`
- L1177 · `ui.label(&c.sub_category);`
- L1179 · `row.col(|ui| {`
- L1180 · `ui.label(&c.system);`
- L1182 · `row.col(|ui| {`
- L1183 · `ui.label(RichText::new(&c.region).color(pal::DIM));`

## Tour summary and planner inputs

[tours.rs, lines 19–137](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/tours.rs#L19-L137)

### jump_range

[Source lines 23–29](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/tours.rs#L23-L29)

- L24 · `let r = gs.fleet.current().map(|s| (s.max_jump_range * 10.0).round() / 10.0).filter(|r| *r > 0.0).unwrap_or(20.0);`

### planned

[Source lines 55–64](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/tours.rs#L55-L64)

- L57 · `let stops = self.route.systems.iter().filter(|s| !s.bodies.is_empty()).count();`
- L58 · {stops} systems · {} bodies · ~{} Cr

### wider_radii

[Source lines 65–69](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/tours.rs#L65-L69)

- L66 · `[100, 250, 500, 1000].into_iter().filter(move |r| *r > asked)`

### widening

[Source lines 70–87](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/tours.rs#L70-L87)

- L84 · Spansh returned nothing.
