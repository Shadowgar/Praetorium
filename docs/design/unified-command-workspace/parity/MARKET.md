# Market source items

These spans pin the alpha.14 interface at `fe76f6efac9a2bb06d1cc9a853518498a0929fdc`. Entries list literal labels, choices, messages and selected binding expressions. A source line with a formatter or generated row includes its underlying data, conditions, default state and available actions. The linked full span governs each item and captures dynamic values and branches that do not have a literal label. Short excerpts omit source formatting.

For each item, apply the destination row in the [mandatory UI parity register](../UI_PARITY_REGISTER.md). The same-page region and checks in that row apply to each linked span. Preserve original trigger/visibility and keyboard/pointer access. Runtime parity evidence is pending DESIGN-02.

## Shared query/tab/preference state, pinned rows, local errors and navigation

[pages/market.rs, lines 1–1522](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L1-L1522)

### from_name

[Source lines 43–143](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L43-L143)

- L45 · commodity · browse
- L46 · trip
- L47 · abnormal
- L48 · plan
- L49 · sell
- L50 · routes
- L51 · services
- L52 · hotspots
- L53 · alerts
- L54 · docked · station
- L55 · database

### default

[Source lines 144–192](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L144-L192)

- L147 · Tritium
- L165 · Low Temperature Diamonds
- L186 · raw

### sanitized

[Source lines 193–226](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L193-L226)

- L211 · `self.min_pad = self.min_pad.filter(|p| matches!(p, 'S' | 'M' | 'L'));`

### pin_button

[Source lines 355–360](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L355-L360)

- L356 · Pinned: click to unpin · Pin it: it stays on top of the Market page with its latest price, and the run planner fills it

### pin_toggle

[Source lines 361–392](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L361-L392)

- L363 · `ui.add(egui::Button::new(RichText::new(icon::PUSH_PIN).size(15.0).color(col)).frame(false)).on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tip).clicked()`

### add_trip_good

[Source lines 737–754](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L737-L754)

- L742 · `let Some(c) = name.and_then(|n| self.commodities.iter().find(|c| c.name == n)).filter(|c| listed(c)) else {`

### open_source

[Source lines 755–818](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L755-L818)

- L760 · raw
- L761 · manufactured
- L762 · encoded
- L790 · Raw material trader · raw
- L791 · Manufactured material trader · manufactured
- L792 · Encoded material trader · encoded
- L793 · Human technology broker · human
- L794 · Guardian technology broker · guardian
- L795 · Universal Cartographics · cartographics
- L796 · Vista Genomics · vista
- L797 · Shipyard · shipyard
- L798 · Outfitting · outfitting
- L799 · Black market · blackmarket
- L803 · Low Temperature Diamonds
- L804 · Painite
- L805 · Void Opal
- L806 · Platinum
- L807 · Alexandrite
- L808 · Benitoite
- L809 · Grandidierite
- L810 · Monazite
- L811 · Musgravite
- L812 · Rhodplumsite
- L813 · Serendibite
- L814 · Tritium
- L815 · Bromellite

### rank_commodities

[Source lines 827–863](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L827-L863)

- L832 · `let words_of = |s: &str| s.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_string).collect::<Vec<_>>();`
- L834 · `let q_key: String = q.chars().filter(|c| c.is_alphanumeric()).collect();`

### commodity_suggestion

[Source lines 879–882](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L879-L882)

- L880 · {} · rare

### commodity_suggestions

[Source lines 883–901](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L883-L901)

- L888 · recent · {}
- L889 · recent
- L897 · Rare Goods
- L899 · classifiedexperimentalequipment · galactictravelguide

### listed

[Source lines 902–906](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L902-L906)

- L903 · NonMarketable

### rare_goods_item

[Source lines 907–915](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L907-L915)

- L908 · rare good · rare goods
- L909 · all {count} {goods}

### commodity_rows

[Source lines 916–957](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L916-L957)

- L917 · `let rares = all.iter().filter(|c| listed(c) && c.is_rare).count();`
- L920 · `let mut out: Vec<ListRow> = rank_commodities(all.iter().filter(|c| listed(c)), typed, 40).into_iter().map(|c| ListRow::Item(commodity_suggestion(c))).collect();`
- L929 · Recent
- L937 · `let mut goods: Vec<&CommodityInfo> = all.iter().filter(|c| listed(c) && !c.is_rare).collect();`
- L949 · Rare goods

### pad_picker

[Source lines 995–999](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L995-L999)

- L996 · Any — `crate::widgets::segmented(ui, pad, &[(None, "Any"), (Some('S'), "S"), (Some('M'), "M"), (Some('L'), "L")])`

### pad_field

[Source lines 1000–1011](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L1000-L1011)

- L1001 · Landing pad · automatic · {PAD_TIP}\n\nIt follows the ship you fly until you pick one. Unknown hulls use a conservative large-pad bound. · Landing pad
- L1002 · `bar.field(caption, &tip, |ui| {`

### search_filters

[Source lines 1012–1050](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L1012-L1050)

- L1016 · Within · How far from you to look. The local database has no limit of its own: up to the whole galaxy, 100,000 ly. — `bar.field("Within", "How far from you to look. The local database has no limit of its own: up to the whole galaxy, 100,000 ly.", |ui| {`
- L1020 · Prices no older than · Leaves out prices reported longer ago than this, up to 30 days. — `bar.field("Prices no older than", "Leaves out prices reported longer ago than this, up to 30 days.", |ui| {`
- L1023 · Stock or demand at least · Least stock where you buy, least demand where you sell. 1 lists every market. — `bar.field("Stock or demand at least", "Least stock where you buy, least demand where you sell. 1 lists every market.", |ui| {`
- L1029 · Include · Fleet carriers' markets (their owners set the prices and who may dock, and they move) and ports on planets' surfaces. — `bar.field("Include", "Fleet carriers' markets (their owners set the prices and who may dock, and they move) and ports on planets' surfaces.", |ui| {`
- L1033 · Fleet carriers
- L1034 · Planetary
- L1037 · Sort by — `bar.field("Sort by", "", |ui| {`
- L1038 · Best price · Nearest · Newest — `crate::widgets::segmented(ui, &mut p.sort, &[(Sort::BestPrice, "Best price"), (Sort::Nearest, "Nearest"), (Sort::Freshest, "Newest")]);`
- L1041 · `bar.field("", "", |ui| {`
- L1042 · Back to the default filters

### age

[Source lines 1061–1069](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L1061-L1069)

- L1063 · Age unknown

### reported_age

[Source lines 1070–1075](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L1070-L1075)

- L1072 · {text} ago

### headings

[Source lines 1096–1105](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L1096-L1105)

- L1096 · `fn headings(h: &mut egui_extras::TableRow<'_, '_>, heads: &[(&str, Option<(u8, bool)>)], sort: &mut TableSort, table: &str) {`
- L1098 · `h.col(|ui| match col {`

### nav_label

[Source lines 1106–1117](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L1106-L1117)

- L1108 · `let r = ui.add(egui::Label::new(text).truncate().sense(egui::Sense::click())).on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tip);`

### station_cell

[Source lines 1118–1146](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L1118-L1146)

- L1122 · {} {station} · Fleet carrier: its owner sets the prices and who may dock
- L1124 · {} {station} · Planetary port or settlement
- L1129 · `named_with_access(ui, RichText::new(name).color(pal::TEXT), access, |ui, text| ui.add(egui::Label::new(text).truncate()))`
- L1131 · `ui.add(egui::Label::new(RichText::new(name).color(pal::TEXT)).truncate())`
- L1134 · `r.on_hover_text(t);`
- L1137 · {system} · {ls:.0} ls
- L1140 · Click to copy the system — `if ui.add(egui::Label::new(RichText::new(sys).size(size::CAPTION).color(pal::DIM)).truncate().sense(egui::Sense::click())).on_hover_text("Click to copy the system").clic…`
- L1141 · `ui.ctx().copy_text(system.to_string());`

### vs_average

[Source lines 1147–1156](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L1147-L1156)

- L1148 · `let Some(avg) = average.filter(|a| *a > 0) else { return };`
- L1152 · {pct:+.0}%
- L1153 · Galactic average {} — `ui.label(RichText::new(txt).color(col)).on_hover_text(format!("Galactic average {}", cr(avg)));`

### show

[Source lines 1157–1522](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L1157-L1522)

- L1173 · `st.docked_market = gs.location.station.as_ref().filter(|s| gs.location.docked && s.market_id != 0).map(|s| s.market_id);`
- L1174 · `if let Some(m) = gs.market.as_ref().filter(|m| m.market_id != 0)`
- L1183 · `if let Some(t) = crate::widgets::tabs(`
- L1187 · Find commodity
- L1188 · Shopping trip
- L1189 · Abnormal prices
- L1190 · Run planner
- L1191 · Sell my cargo
- L1192 · Trade routes
- L1193 · Services
- L1194 · Mining hotspots
- L1195 · Price alerts
- L1196 · Station
- L1197 · Database & feed
- L1211 · market-body
- L1216 · Market database unavailable · Starting… — `empty(ui, icon::DATABASE, "Market database unavailable", svc.db_error.as_deref().unwrap_or("Starting…"));`
- L1226 · `crate::widgets::footnote(ui, note);`
- L1248 · `let ship_cargo = flown.filter(|s| s.cargo_capacity > 0).map(|s| s.cargo_capacity as i64);`
- L1249 · `let ship_type = flown.map(|s| s.type_name.as_str()).filter(|n| !n.is_empty());`
- L1250 · your ship · your {n}
- L1252 · `let docked = gs.location.station.as_ref().filter(|s| gs.location.docked && s.market_id != 0);`
- L1254 · Around you · From this station — `if crate::widgets::segmented(ui, &mut st.prefs.routes_here, &[(false, "Around you"), (true, "From this station")]) {`
- L1260 · `let from = docked.filter(|_| st.prefs.routes_here);`
- L1266 · Buy at {}, sell within · Up to 500 ly. Every market within reach is loaded, so far reaches take a few seconds. — `bar.field(&format!("Buy at {}, sell within", s.name), "Up to 500 ly. Every market within reach is loaded, so far reaches take a few seconds.", |ui| {`
- L1271 · Routes within · How far from you the routes may start and end, up to 1,000 ly. Every market in the area is loaded, so wide areas take a few seconds. — `bar.field("Routes within", "How far from you the routes may start and end, up to 1,000 ly. Every market in the area is loaded, so wide areas take a few seconds.", |ui| {`
- L1274 · Longest hop · The longest trip between buying and selling, up to 500 ly. — `bar.field("Longest hop", "The longest trip between buying and selling, up to 500 ly.", |ui| {`
- L1279 · Landing pad — `bar.field("Landing pad", PAD_TIP, |ui| {`
- L1284 · Include · Routes include only carriers last reported open, except the market where you are already docked. — `bar.field("Include", "Routes include only carriers last reported open, except the market where you are already docked.", |ui| {`
- L1285 · Fleet carriers
- L1289 · The cargo space each route fills. It follows the hold of {ship_name} ({c} t) until you set another: a trade ship you're not flying (set its landing pad too). Up to 5,000 t, more than any sh…
- L1292 · The cargo space each route fills. {} has no cargo racks, so the routes fill 100 t until you set your trade ship's (and its landing pad). Up to 5,000 t, more than any ship holds.
- L1293 · Your ship · Your {n}
- L1295 · The cargo space each route fills. Praetorium doesn't know your ship yet, so the routes fill 100 t until you set your trade ship's (and its landing pad). Up to 5,000 t, more than any ship ho…
- L1297 · Cargo space — `bar.field("Cargo space", &cargo_tip, |ui| {`
- L1305 · Back to the hold of {ship_name} ({c} t)
- L1311 · Credits · When the balance is unknown, routes are sized without a credit limit. — `bar.field("Credits", "When the balance is unknown, routes are sized without a credit limit.", |ui| {`
- L1312 · Unknown
- L1313 · `ui.label(RichText::new(credits).font(display(size::CALLOUT)).color(pal::TEXT));`
- L1315 · Find routes — `bar.field("", "", |ui| find |= crate::widgets::primary_button(ui, "Find routes").clicked());`
- L1342 · Open the commodity market in the game for this station's latest prices. Until then Praetorium uses what its database holds for it, if anything. — `crate::widgets::footnote(ui, "Open the commodity market in the game for this station's latest prices. Until then Praetorium uses what its database holds for it, if anyth…`
- L1345 · how far to sell · the area
- L1346 · Set {what} and press Find routes. Every market in the area is loaded, so wide areas take a few seconds: this search waits for you. — `crate::widgets::footnote(ui, &format!("Set {what} and press Find routes. Every market in the area is loaded, so wide areas take a few seconds: this search waits for you.…`
- L1355 · `if crate::widgets::pill(ui, selected, label).clicked() && !selected {`
- L1364 · Landing pad — `bar.field("Landing pad", PAD_TIP, |ui| {`
- L1370 · Include · Fleet carriers move, and their owners switch services on and off, so they're left out unless you include them. Planetary: ports and settlements on planets' surfaces. — `bar.field("Include", "Fleet carriers move, and their owners switch services on and off, so they're left out unless you include them. Planetary: ports and settlements on…`
- L1373 · Fleet carriers
- L1374 · Planetary
- L1387 · Choose a current station service to search.
- L1389 · Service unavailable — `empty(ui, icon::MAGNIFYING_GLASS, "Service unavailable", detail);`
- L1394 · Position unknown · Jump or relog once so Praetorium knows where you are. — `empty(ui, icon::MAP_PIN, "Position unknown", "Jump or relog once so Praetorium knows where you are.");`
- L1403 · listed service
- L1411 · with an {c} pad — `let pad = p.min_pad.filter(|c| *c != 'S').map(|c| format!(" with an {c} pad")).unwrap_or_default();`
- L1414 · fleet carriers
- L1417 · planetary ports
- L1419 · ({} left out) · and
- L1421 · No station Praetorium knows has {}{pad}, at any distance{left_out}. It learns stations from the live feed, your journal and the Spansh import (Database & feed).
- L1424 · None found — `empty(ui, icon::MAGNIFYING_GLASS, "None found", &hint);`
- L1437 · Hotspots of — `bar.field("Hotspots of", "", |ui| {`
- L1438 · hsig — `egui::ComboBox::from_id_salt("hsig").selected_text(p.hotspot_signal.clone()).width(200.0).show_ui(ui, |ui| {`
- L1440 · `ui.selectable_value(&mut p.hotspot_signal, (*s).to_string(), *s);`
- L1444 · In one ring, at least · Hotspots of this commodity in the same ring: overlapping hotspots yield more. — `bar.field("In one ring, at least", "Hotspots of this commodity in the same ring: overlapping hotspots yield more.", |ui| {`
- L1450 · Within · Every ring Praetorium knows, up to the whole galaxy. — `bar.field("Within", "Every ring Praetorium knows, up to the whole galaxy.", |ui| {`
- L1453 · Find hotspots — `bar.field("", "", |ui| find |= crate::widgets::primary_button(ui, "Find hotspots").clicked());`
- L1475 · Hotspots come from the ring scans (DSS) commanders share over the live feed, and your own. For galaxy-wide searches use Navigation › Spansh. — `crate::widgets::footnote(ui, "Hotspots come from the ring scans (DSS) commanders share over the live feed, and your own. For galaxy-wide searches use Navigation › Spansh…`
- L1484 · Best places to sell nearby — `card(ui, "Best places to sell nearby", |ui| {`
- L1486 · Where it sells best within twice that distance, with prices up to 72 h old. — `ui.label(RichText::new("Where it sells best within twice that distance, with prices up to 72 h old.").size(size::FOOTNOTE).color(pal::DIM));`
- L1493 · No buyer in range with recent prices. — `ui.label(RichText::new("No buyer in range with recent prices.").color(pal::DIM));`
- L1494 · hotspot-sell
- L1505 · msell
- L1508 · malerts
- L1512 · mdb

## Find commodity, Buy/Sell/Latest, selection and comparable tables

[pages/market.rs, lines 1523–2383](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L1523-L2383)

### commodity_tab

[Source lines 1523–1733](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L1523-L1733)

- L1539 · commodity-search
- L1541 · commodity-search · Commodity: Tritium, LTD, Thargoid…
- L1547 · Search
- L1551 · `ui.spinner();`
- L1563 · {} No commodity called \"{t}\". Pick one from the suggestions as you type. — `ui.label(RichText::new(format!("{} No commodity called \"{t}\". Pick one from the suggestions as you type.", icon::WARNING)).color(pal::WARN));`
- L1571 · Find the best price for anything · Type a commodity: where to buy it, where to sell it, and the latest prices, nearest or best first. — `empty(ui, icon::MAGNIFYING_GLASS, "Find the best price for anything", "Type a commodity: where to buy it, where to sell it, and the latest prices, nearest or best first.…`
- L1605 · `ui.spinner();`
- L1609 · `ui.label(RichText::new(e).color(pal::BAD));`
- L1613 · Unknown commodity · The database has no commodity by that name. Pick one from the suggestions as you type. — `empty(ui, icon::QUESTION, "Unknown commodity", "The database has no commodity by that name. Pick one from the suggestions as you type.");`
- L1644 · {PAGE_LIMIT}+
- L1645 · Where to buy {} · Where to sell {} · Latest prices {} — `let labels = [format!("Where to buy {}", count(page.buy.len())), format!("Where to sell {}", count(page.sell.len())), format!("Latest prices {}", count(page.latest.len()…`
- L1646 · `if crate::widgets::segmented(ui, &mut st.side, &[(Side::Buy, &labels[0]), (Side::Sell, &labels[1]), (Side::Latest, &labels[2])]) {`
- L1650 · `ui.label(RichText::new(format!("{:.0} ms", t.as_secs_f64() * 1e3)).small().color(pal::FAINT));`
- L1687 · `ui.label(RichText::new(e).color(pal::BAD));`
- L1690 · `ui.spinner();`
- L1708 · commodity-hits

### commodity_header

[Source lines 1782–1839](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L1782-L1839)

- L1785 · `ui.label(RichText::new(&s.name).font(display(size::TITLE)).color(pal::TEXT));`
- L1787 · `badge(ui, &s.category, pal::GRAY);`
- L1791 · ★ Rare · Rare goods are sold only at their home station, in small allocations, and are worth more the farther you carry them. — `badge(ui, "★ Rare", pal::GOLD).on_hover_text("Rare goods are sold only at their home station, in small allocations, and are worth more the farther you carry them.");`
- L1795 · within {:.0} ly
- L1799 · Rare goods taken as one: the mean of their galactic averages, each good counted once. Each rare good's own price differs widely: each row compares with its own good's average.
- L1801 · The average price the game reports for this commodity (the one most stations quote). Fleet carriers don't report one.
- L1803 · Galactic average — `crate::widgets::stat(ui, "Galactic average", s.average.map_or_else(|| "—".into(), cr), pal::TEXT).on_hover_text(avg_tip);`
- L1805 · Cheapest{range} — `crate::widgets::stat(ui, &format!("Cheapest{range}"), cheapest.map_or_else(|| "—".into(), cr), pal::CYAN);`
- L1807 · Best sale{range} — `crate::widgets::stat(ui, &format!("Best sale{range}"), best.map_or_else(|| "—".into(), cr), pal::GOOD);`
- L1808 · Markets selling · buying — `crate::widgets::stat(ui, "Markets selling · buying", format!("{} · {}", s.sellers, s.buyers), pal::TEXT).on_hover_text(format!(`
- L1809 · Across the whole database, prices up to {:.0} h old: {} markets sell it ({} of them fleet carriers), {} buy it ({} carriers).
- L1815 · cheapest anywhere {}
- L1818 · best price anywhere {}
- L1821 · newest price {} ago
- L1825 · Whole database: {}. Click a row for that market's details and price history. — `ui.label(RichText::new(format!("Whole database: {}. Click a row for that market's details and price history.", facts.join(" · "))).size(size::FOOTNOTE).color(pal::DIM));`

### for_hit

[Source lines 1840–1850](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L1840-L1850)

- L1842 · `dist: h.distance_ly.filter(|d| have_origin && *d > p.max_dist),`

### reasons

[Source lines 1851–1870](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L1851-L1870)

- L1854 · farther than {:.0} ly
- L1857 · fewer than {} t
- L1860 · no {} pad
- L1863 · fleet carrier (switched off)
- L1866 · planetary (switched off)

### empty_side

[Source lines 1889–1957](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L1889-L1957)

- L1892 · Nobody in range sells {} · sells
- L1893 · Nobody in range buys {} · buys
- L1894 · No market in range trades {} · trades
- L1900 · `ui.label(RichText::new(title).font(display(size::TITLE3)).color(pal::TEXT));`
- L1905 · sold
- L1906 · bought
- L1907 · traded
- L1909 · No market in the database has {did} it in the last {:.0} h.
- L1910 · Salvage
- L1911 · Salvage isn't sold at markets: it's found in space, at signal sources and wreck sites, or earned from missions.
- L1913 · Rare goods are sold only at their home station, in small allocations.
- L1915 · The database holds the markets commanders visit while the live feed runs, the ones you open yourself, and the Spansh import if you ran it (Database & feed).
- L1918 · `ui.add(egui::Label::new(RichText::new(l).size(size::CALLOUT).color(pal::DIM)).wrap().halign(egui::Align::Center));`
- L1922 · wanted · in stock
- L1923 · , {d:.0} ly away
- L1926 · (carrier access {status})
- L1931 · `egui::Label::new(`
- L1932 · The nearest market that {verb} it: {}{kind} in {}{dist}, {}{qty}, {}.
- L1941 · Left out because: {}. — `ui.label(RichText::new(format!("Left out because: {}.", why.join(", "))).size(size::FOOTNOTE).color(pal::DIM));`
- L1943 · Widen the filters to include it

### commodity_cell

[Source lines 1958–1970](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L1958-L1970)

- L1959 · ★ {name}
- L1961 · Its own page: where to buy it, where to sell it, latest prices
- L1963 · `ui.add(egui::Label::new(text).truncate());`

### hits_table

[Source lines 1971–2093](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L1971-L2093)

- L1979 · wide · narrow · /named
- L1980 · `crate::widgets::table(ui, &layout, |mut table| {`
- L1983 · `table = table.column(Column::exact(24.0));`
- L1986 · `table = table.column(Column::initial(180.0).at_least(80.0).clip(true));`
- L1989 · `.column(Column::initial(118.0).at_least(70.0).clip(true))`
- L1990 · `.column(Column::initial(60.0).at_least(40.0).clip(true))`
- L1991 · `.column(Column::initial(76.0).at_least(40.0).clip(true))`
- L1992 · `.column(crate::widgets::flex_column(150.0))`
- L1993 · `.column(Column::initial(72.0).at_least(50.0).clip(true));`
- L1995 · `table = table.column(Column::initial(36.0).at_least(28.0).clip(true));`
- L1997 · `table = table.column(Column::initial(60.0).at_least(40.0).clip(true));`
- L2005 · Commodity
- L2008 · Buy for · Sell for
- L2009 · vs avg
- L2010 · Stock · Demand
- L2011 · Station
- L2012 · Distance
- L2015 · Pad
- L2017 · Updated
- L2018 · `let table = table.header(28.0, |mut h| headings(&mut h, &heads, &mut sort, id));`
- L2037 · `row.col(|ui| {`
- L2055 · `row.col(|ui| {`
- L2061 · `row.col(|ui| {`
- L2066 · `row.col(|ui| vs_average(ui, h.price, avg, buying));`
- L2067 · `row.col(|ui| {`
- L2068 · `ui.label(RichText::new(nexus_data::names::group_digits(h.quantity)).color(pal::DIM));`
- L2070 · `row.col(|ui| station_cell(ui, &h.station, &h.system, h.is_carrier, h.is_planetary, h.dist_ls, h.carrier_access.as_deref()));`
- L2071 · `row.col(|ui| {`
- L2072 · `ui.label(RichText::new(h.distance_ly.map(|d| format!("{d:.1} ly")).unwrap_or_default()).color(pal::DIM));`
- L2075 · `row.col(|ui| {`
- L2076 · `ui.label(RichText::new(h.max_pad.map(String::from).unwrap_or_else(|| "?".into())).color(pal::DIM));`
- L2079 · `row.col(|ui| {`
- L2081 · `ui.label(RichText::new(t).color(c));`

### latest_table

[Source lines 2094–2226](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L2094-L2226)

- L2098 · commodity-latest — `const TABLE: &str = "commodity-latest";`
- L2100 · {TABLE}/{}{} · wide · narrow · /named
- L2101 · `crate::widgets::table(ui, &layout, |table| {`
- L2102 · `let mut table = table.sense(egui::Sense::click()).column(Column::exact(24.0));`
- L2104 · `table = table.column(Column::initial(180.0).at_least(80.0).clip(true));`
- L2106 · `table = table.column(crate::widgets::flex_column(150.0)).column(Column::initial(104.0).at_least(60.0).clip(true));`
- L2108 · `table = table.column(Column::initial(66.0).at_least(40.0).clip(true));`
- L2110 · `table = table.column(Column::initial(104.0).at_least(60.0).clip(true));`
- L2112 · `table = table.column(Column::initial(66.0).at_least(40.0).clip(true));`
- L2114 · `table = table.column(Column::initial(72.0).at_least(50.0).clip(true)).column(Column::initial(60.0).at_least(40.0).clip(true));`
- L2119 · Commodity
- L2121 · Station · Buy for
- L2123 · Stock
- L2125 · Sell for
- L2127 · Demand
- L2129 · Distance · Updated
- L2130 · `let table = table.header(28.0, |mut h| headings(&mut h, &heads, &mut sort, TABLE));`
- L2153 · `let avg = q.commodity.as_ref().map_or_else(|| Some(q.mean).filter(|m| *m > 0).or(average), |c| Some(c.mean));`
- L2154 · `row.col(|ui| {`
- L2175 · `row.col(|ui| {`
- L2181 · `row.col(|ui| station_cell(ui, &q.station, &q.system, q.is_carrier, q.is_planetary, q.dist_ls, q.carrier_access.as_deref()));`
- L2184 · `let r = ui.label(RichText::new(cr(v)).color(col));`
- L2185 · `if let Some(a) = avg.filter(|a| *a > 0) {`
- L2186 · {} {what} · galactic average {} — `r.on_hover_text(format!("{} {what} · galactic average {}", nexus_data::names::group_digits(qty), cr(a)));`
- L2189 · `ui.label(RichText::new("—").color(pal::FAINT));`
- L2192 · in stock — `row.col(|ui| price(ui, q.buy, q.stock, pal::CYAN, "in stock"));`
- L2194 · `row.col(|ui| {`
- L2198 · wanted — `row.col(|ui| price(ui, q.sell, q.demand, pal::GOOD, "wanted"));`
- L2200 · `row.col(|ui| {`
- L2204 · `row.col(|ui| {`
- L2205 · `ui.label(RichText::new(q.distance_ly.map(|d| format!("{d:.1} ly")).unwrap_or_default()).color(pal::DIM));`
- L2207 · `row.col(|ui| {`
- L2209 · `ui.label(RichText::new(t).color(c));`

### docking_description

[Source lines 2227–2242](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L2227-L2242)

- L2230 · open to everyone
- L2231 · restricted to the owner
- L2232 · restricted to friends
- L2233 · restricted to the squadron
- L2234 · restricted to squadron and friends
- L2235 · `CarrierAccess::Unknown => return match access.filter(|a| !a.trim().is_empty()) {`
- L2236 · Docking access unknown (unrecognized report: {raw}).
- L2237 · Docking access unknown (no report).
- L2240 · Docking {description}, as last reported. Access can change.

### access_badge

[Source lines 2243–2247](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L2243-L2247)

- L2245 · `badge(ui, text, col).on_hover_text(docking_description(access))`

### access_badge_text

[Source lines 2248–2261](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L2248-L2261)

- L2251 · open
- L2252 · owner only
- L2253 · friends
- L2254 · squadron
- L2255 · squadron, friends
- L2256 · unknown access

### pick_card

[Source lines 2278–2383](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L2278-L2383)

- L2280 · This market is no longer in the database. — `ui.label(RichText::new("This market is no longer in the database.").color(pal::DIM));`
- L2286 · `crate::widgets::card_with(`
- L2290 · Close
- L2293 · {} Whole market · Everything this station buys and sells — `if crate::widgets::button(ui, &format!("{} Whole market", icon::STOREFRONT)).on_hover_text("Everything this station buys and sells").clicked() {`
- L2296 · {} Copy system — `if crate::widgets::button(ui, &format!("{} Copy system", icon::COPY)).clicked() {`
- L2297 · `ui.ctx().copy_text(st.system.clone());`
- L2304 · {} Pinned · {} Pin
- L2305 · Keep it on top of the Market page with its latest price; the run planner fills it — `if crate::widgets::button(ui, &label).on_hover_text("Keep it on top of the Market page with its latest price; the run planner fills it").clicked() {`
- L2334 · {p} pad
- L2337 · {ls:.0} ls from arrival
- L2341 · {d:.1} ly from you
- L2343 · `ui.add(egui::Label::new(RichText::new(facts.join(" · ")).color(pal::DIM)).wrap());`
- L2346 · Fleet carrier prices are set by the owner. {who} — `ui.add(egui::Label::new(RichText::new(format!("Fleet carrier prices are set by the owner. {who}")).size(size::FOOTNOTE).color(pal::DIM)).wrap());`
- L2351 · `if let Some(s) = s.filter(|_| st.is_carrier) {`
- L2352 · `ui.add(egui::Label::new(RichText::new(stood_words(s, selling, last)).size(size::FOOTNOTE).color(pal::DIM)).wrap());`
- L2358 · Sells {} for {} · {} in stock — `ui.label(RichText::new(format!("Sells {} for {} · {} in stock", name, cr(r.buy), nexus_data::names::group_digits(r.stock))).color(pal::CYAN));`
- L2362 · Buys {} for {} · {} wanted — `ui.label(RichText::new(format!("Buys {} for {} · {} wanted", name, cr(r.sell), nexus_data::names::group_digits(r.demand))).color(pal::GOOD));`
- L2366 · {a} · {} goods on this market — `ui.label(RichText::new(format!("{a} · {} goods on this market", m.items.len())).size(size::FOOTNOTE).color(col));`
- L2369 · Its latest market no longer lists {}. — `ui.label(RichText::new(format!("Its latest market no longer lists {}.", name)).color(pal::DIM));`
- L2373 · `|ui| history_plot(ui, st.market_id, &d.history),`

## History, Abnormal prices and pinned opportunities

[pages/market.rs, lines 2384–2849](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L2384-L2849)

### stood_words

[Source lines 2384–2412](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L2384-L2412)

- L2385 · %d %b %H:%M
- L2386 · in every report from {} to the latest, {} ({})
- L2389 · had none for sale
- L2390 · had no buy order for it
- L2391 · had {}
- L2393 · For sale · Wanted
- L2396 · {new} at this price · Price unchanged
- L2397 · {head} {}. The report before, {}, {}.
- L2400 · {new} since the latest report · Price changed in the latest report
- L2401 · {head}, {}. The report before, {}, {}.
- L2404 · Price unchanged {}. Praetorium can't see further back: it keeps 30 days of price changes, from the first report of this market it received.
- L2407 · Only the latest report, {}, is on record for this price: how long it stood before that isn't known.
- L2408 · How long this price has stood isn't known: Praetorium follows this market's prices from its next report.

### history_plot

[Source lines 2413–2455](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L2413-L2455)

- L2413 · `fn history_plot(ui: &mut Ui, market_id: u64, pts: &[PricePoint]) {`
- L2417 · `let buy: Vec<[f64; 2]> = pts.iter().filter(|p| p.buy > 0).map(|p| [p.ts_unix as f64 / DAY, p.buy as f64]).collect();`
- L2418 · `let sell: Vec<[f64; 2]> = pts.iter().filter(|p| p.sell > 0).map(|p| [p.ts_unix as f64 / DAY, p.sell as f64]).collect();`
- L2421 · `egui::Label::new(`
- L2422 · No price changes recorded here yet. History builds up from the live feed and your own visits: each price change is kept for 30 days.
- L2430 · Price history · {} changes — `ui.label(RichText::new(format!("Price history · {} changes", pts.len())).size(size::FOOTNOTE).color(pal::DIM));`
- L2431 · price-history — `Plot::new(("price-history", market_id))`
- L2438 · %d %b
- L2442 · %d %b %H:%M
- L2446 · Sells for — `p.line(Line::new("Sells for", PlotPoints::from(buy)).color(pal::CYAN).width(2.0));`
- L2449 · Buys for — `p.line(Line::new("Buys for", PlotPoints::from(sell)).color(pal::GOOD).width(2.0));`

### abnormal_tab

[Source lines 2456–2640](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L2456-L2640)

- L2463 · Stations and carriers — `bar.field("Stations and carriers", "", |ui| {`
- L2464 · Paying far above average · Selling far below average — `crate::widgets::segmented(ui, &mut p.abn_mode, &[(TradeMode::SellToStation, "Paying far above average"), (TradeMode::BuyFromStation, "Selling far below average")]);`
- L2466 · At least · How far from the galactic average: at 2×, a station pays twice the average, or sells for half of it. — `bar.field("At least", "How far from the galactic average: at 2×, a station pays twice the average, or sells for half of it.", |ui| {`
- L2467 · `let ratios: &[(u32, &str)] = &[(150, "1.5×"), (200, "2×"), (300, "3×"), (500, "5×"), (1000, "10×")];`
- L2469 · `if crate::widgets::segmented(ui, &mut r, ratios) {`
- L2473 · Where — `bar.field("Where", "", |ui| {`
- L2474 · Whole galaxy · Within 100 ly · Within 500 ly — `let scopes: &[(u32, &str)] = &[(0, "Whole galaxy"), (100, "Within 100 ly"), (500, "Within 500 ly")];`
- L2476 · `if crate::widgets::segmented(ui, &mut scope, scopes) {`
- L2480 · Prices no older than · Leaves out prices reported longer ago than this, up to 30 days. — `bar.field("Prices no older than", "Leaves out prices reported longer ago than this, up to 30 days.", |ui| {`
- L2483 · Landing pad — `bar.field("Landing pad", PAD_TIP, |ui| {`
- L2488 · Include · Fleet carriers' orders: their owners set the prices and control docking access. — `bar.field("Include", "Fleet carriers' orders: their owners set the prices and control docking access.", |ui| {`
- L2489 · Fleet carriers
- L2491 · Scan again with the latest prices — `bar.field("", "", |ui| refresh = crate::widgets::icon_button(ui, icon::ARROW_CLOCKWISE, "Scan again with the latest prices").clicked());`
- L2500 · Stations and carriers buying a commodity for far more than its galactic average: sell there. Click a commodity for where to buy it, or a station for its whole market.
- L2501 · Stations and carriers selling a commodity for far less than its galactic average: buy there. Click a commodity for where to sell it, or a station for its whole market.
- L2503 · `ui.add(egui::Label::new(RichText::new(explain).size(size::FOOTNOTE).color(pal::DIM)).wrap());`
- L2505 · Current system position unknown · Choose Whole galaxy or wait for your current system position. — `empty(ui, icon::MAGNIFYING_GLASS, "Current system position unknown", "Choose Whole galaxy or wait for your current system position.");`
- L2513 · Nothing abnormal right now · No price in range is that far from its galactic average. Try a lower multiple or older prices. — `empty(ui, icon::MAGNIFYING_GLASS, "Nothing abnormal right now", "No price in range is that far from its galactic average. Try a lower multiple or older prices.");`
- L2520 · abnormal — `const TABLE: &str = "abnormal";`
- L2524 · abnormal/wide · abnormal/narrow — `crate::widgets::table(ui, if wide { "abnormal/wide" } else { "abnormal/narrow" }, |table| {`
- L2526 · `.column(Column::exact(24.0))`
- L2527 · `.column(Column::initial(180.0).at_least(80.0).clip(true))`
- L2528 · `.column(Column::initial(118.0).at_least(70.0).clip(true));`
- L2530 · `table = table.column(Column::initial(100.0).at_least(60.0).clip(true)).column(Column::initial(70.0).at_least(44.0).clip(true)).column(Column::initial(84.0).at_least(44.0…`
- L2532 · `table = table.column(Column::initial(64.0).at_least(44.0).clip(true));`
- L2535 · Commodity · They pay · They sell for
- L2537 · Average · Demand · Stock
- L2541 · Station · Distance · Updated
- L2543 · `.column(crate::widgets::flex_column(140.0))`
- L2544 · `.column(Column::initial(76.0).at_least(50.0).clip(true))`
- L2545 · `.column(Column::initial(76.0).at_least(50.0).clip(true))`
- L2546 · `.header(30.0, |mut h| headings(&mut h, &heads, &mut sort, TABLE));`
- L2562 · `row.col(|ui| {`
- L2578 · `row.col(|ui| {`
- L2579 · Where to buy it, where else to sell it, latest prices · Where to sell it, where else to buy it, latest prices
- L2584 · `row.col(|ui| {`
- L2588 · `row.col(|ui| {`
- L2589 · `ui.label(RichText::new(cr(d.average)).color(pal::DIM));`
- L2592 · `row.col(|ui| {`
- L2594 · `ui.label(RichText::new(format!("{:.1}×", d.ratio)).font(display(size::CALLOUT)).color(col))`
- L2595 · Galactic average {} · {} {} · wanted · in stock — `.on_hover_text(format!("Galactic average {} · {} {}", cr(d.average), nexus_data::names::group_digits(d.quantity), if sell { "wanted" } else { "in stock" }));`
- L2598 · `row.col(|ui| {`
- L2599 · `ui.label(RichText::new(nexus_data::names::group_digits(d.quantity)).color(pal::DIM));`
- L2602 · `row.col(|ui| {`
- L2606 · Fleet carrier: its owner sets these prices and who may dock. Click for its whole market. · Click for the station's whole market
- L2615 · Click to copy the system — `if ui.add(egui::Label::new(RichText::new(&d.system).size(size::CAPTION).color(pal::DIM)).truncate().sense(egui::Sense::click())).on_hover_text("Click to copy the system"…`
- L2616 · `ui.ctx().copy_text(d.system.clone());`
- L2620 · `row.col(|ui| {`
- L2621 · `ui.label(RichText::new(d.distance_ly.map(|x| format!("{x:.0} ly")).unwrap_or_default()).color(pal::DIM));`
- L2623 · `row.col(|ui| {`
- L2625 · {a} ago — `ui.label(RichText::new(format!("{a} ago")).color(col));`

### pins_panel

[Source lines 2692–2849](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L2692-L2849)

- L2696 · {} Pinned {n}
- L2697 · {} Plan a run · Find where to buy what the pinned buyers want (and buyers for pinned sellers), and the order to fly it in — `if st.tab != Tab::Plan && crate::widgets::button(ui, &format!("{} Plan a run", icon::PATH)).on_hover_text("Find where to buy what the pinned buyers want (and buyers for…`
- L2705 · `ui.label(RichText::new(e).color(pal::BAD));`
- L2719 · pins — `crate::widgets::table(ui, "pins", |table| {`
- L2724 · `.column(Column::exact(24.0))`
- L2725 · `.column(Column::exact(44.0))`
- L2726 · `.column(Column::initial(150.0).at_least(70.0).clip(true))`
- L2727 · `.column(Column::initial(124.0).at_least(70.0).clip(true))`
- L2728 · `.column(crate::widgets::flex_column(140.0))`
- L2729 · `.column(Column::initial(66.0).at_least(44.0).clip(true))`
- L2730 · `.column(Column::initial(118.0).at_least(60.0).clip(true))`
- L2731 · `.column(Column::exact(26.0))`
- L2737 · `row.col(|ui| {`
- L2739 · Part of the run planner's run — `if ui.checkbox(&mut on, "").on_hover_text("Part of the run planner's run").changed() {`
- L2743 · `row.col(|ui| {`
- L2744 · SELL · BUY
- L2745 · Pinned buyer: you sell here · Pinned seller: you buy here — `ui.label(RichText::new(t).size(size::CAPTION).color(c)).on_hover_text(if p.sell_here { "Pinned buyer: you sell here" } else { "Pinned seller: you buy here" });`
- L2747 · `row.col(|ui| {`
- L2748 · Its page: where to buy, where to sell, latest prices
- L2752 · `row.col(|ui| match &now {`
- L2754 · wanted · in stock
- L2755 · {} {what}
- L2757 · · {} when pinned
- L2762 · no longer buys · sold out — `ui.label(RichText::new(if p.sell_here { "no longer buys" } else { "sold out" }).color(pal::BAD))`
- L2763 · Its latest market has no {} {} it. It was {} when pinned. · demand for · stock of — `.on_hover_text(format!("Its latest market has no {} {} it. It was {} when pinned.", if p.sell_here { "demand for" } else { "stock of" }, p.name, cr(p.price)));`
- L2766 · The price when pinned — `ui.label(RichText::new(cr(p.price)).color(pal::DIM)).on_hover_text("The price when pinned");`
- L2773 · `row.col(|ui| {`
- L2777 · Click for the station's whole market
- L2786 · Click to copy the system — `if ui.add(egui::Label::new(RichText::new(&system).size(size::CAPTION).color(pal::DIM)).truncate().sense(egui::Sense::click())).on_hover_text("Click to copy the system").…`
- L2787 · `ui.ctx().copy_text(system.clone());`
- L2791 · `row.col(|ui| {`
- L2797 · `ui.label(RichText::new(d.map(|d| format!("{d:.0} ly")).unwrap_or_default()).color(pal::DIM));`
- L2799 · `row.col(|ui| {`
- L2805 · The game listed this carrier in this system since you arrived. · The game listed it here since you arrived: it has moved here since its market was last reported.
- L2806 · {} here — `ui.label(RichText::new(format!("{} here", icon::CHECK_CIRCLE)).color(pal::GOOD)).on_hover_text(tip);`
- L2809 · {} not here — `ui.label(RichText::new(format!("{} not here", icon::X_CIRCLE)).color(pal::BAD)).on_hover_text(format!(`
- L2810 · The game listed {k} fleet carriers in {} since you arrived, and not this one: it has probably jumped away. The database still places it here.
- L2815 · {} not listed yet — `ui.label(RichText::new(format!("{} not listed yet", icon::QUESTION)).color(pal::DIM))`
- L2816 · The game lists the carriers of a system as they show up in your navigation panel: on arrival, or when you drop out of supercruise. None has been listed since you arrived. — `.on_hover_text("The game lists the carriers of a system as they show up in your navigation panel: on arrival, or when you drop out of supercruise. None has been listed s…`
- L2820 · in this system — `ui.label(RichText::new("in this system").color(pal::GOOD));`
- L2823 · When its market was last reported — `ui.label(RichText::new(a).color(c)).on_hover_text("When its market was last reported");`
- L2826 · `row.col(|ui| {`
- L2827 · Unpin

## Run planner

[pages/market.rs, lines 2850–3044](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L2850-L3044)

### plan_tab

[Source lines 2850–3021](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L2850-L3021)

- L2852 · `empty(`
- L2855 · Pin the orders you want to fill
- L2856 · Pin entries with the pin in front of a row (Find commodity, Abnormal prices, a station's market): places that buy what you'll sell, and, if you like, places to buy from. The planner finds a… — `"Pin entries with the pin in front of a row (Find commodity, Abnormal prices, a station's market): places that buy what you'll sell, and, if you like, places to buy from…`
- L2863 · Position unknown · Jump or relog once so Praetorium knows where you are. — `empty(ui, icon::MAP_PIN, "Position unknown", "Jump or relog once so Praetorium knows where you are.");`
- L2872 · Sellers and buyers within · Around each pinned order: sellers near a pinned buyer, buyers near a pinned seller. — `bar.field("Sellers and buyers within", "Around each pinned order: sellers near a pinned buyer, buyers near a pinned seller.", |ui| {`
- L2875 · Pick sellers by — `bar.field("Pick sellers by", "", |ui| {`
- L2876 · Shortest detour · Cheapest price — `crate::widgets::segmented(ui, &mut p.plan_cheapest, &[(false, "Shortest detour"), (true, "Cheapest price")]);`
- L2878 · `bar.field(`
- L2879 · Include
- L2880 · What's aboard first: cargo you already carry fills a pinned buyer before anything is bought for it. Fleet carriers: the planner may pick them as sellers or buyers (pinned carriers always co…
- L2884 · What's aboard first
- L2885 · Fleet carriers
- L2889 · Run limits · The run uses this hold and these credits. The automatic pad and price-age filters apply to newly found stops. Check the pads at manually pinned stops. — `bar.field("Run limits", "The run uses this hold and these credits. The automatic pad and price-age filters apply to newly found stops. Check the pads at manually pinned…`
- L2890 · Any pad · {p} pad search
- L2891 · {pad} · {} t, {} t free · {}
- L2892 · `ui.label(RichText::new(text).font(display(size::CALLOUT)).color(pal::TEXT));`
- L2894 · {} Plan again — `bar.field("", "", |ui| again = crate::widgets::button(ui, &format!("{} Plan again", icon::ARROWS_CLOCKWISE)).clicked());`
- L2896 · Check landing-pad compatibility at manually pinned stops. — `crate::widgets::footnote(ui, "Check landing-pad compatibility at manually pinned stops.");`
- L2898 · `p.pins.iter().filter(|x| x.in_plan).map(|x| Order { market_id: x.market_id, symbol: x.symbol.clone(), name: x.name.clone(), sell_here: x.sell_here }).collect();`
- L2902 · No pin in the run · Tick the pins the run should fill (the box in front of each). — `empty(ui, icon::PUSH_PIN, "No pin in the run", "Tick the pins the run should fill (the box in front of each).");`
- L2930 · `ui.spinner();`
- L2934 · `ui.label(RichText::new(e).color(pal::BAD));`
- L2946 · Profit — `crate::widgets::stat(ui, "Profit", short_credits(plan.profit()), if plan.profit() >= 0 { pal::GOOD } else { pal::BAD });`
- L2947 · Spend — `crate::widgets::stat(ui, "Spend", short_credits(plan.cost), pal::CYAN);`
- L2948 · Earn — `crate::widgets::stat(ui, "Earn", short_credits(plan.revenue), pal::GOLD);`
- L2949 · Stops — `crate::widgets::stat(ui, "Stops", plan.stops.len().to_string(), pal::TEXT);`
- L2950 · Straight-line distance — `crate::widgets::stat(ui, "Straight-line distance", format!("{:.0} ly", plan.distance_ly), pal::TEXT)`
- L2951 · Sum of the straight lines between the stops; the jumps you fly add a little. — `.on_hover_text("Sum of the straight lines between the stops; the jumps you fly add a little.");`
- L2957 · Nothing to fly · No pinned order can be filled with what the database knows. The notes above say why; a wider search distance may help. — `empty(ui, icon::PATH, "Nothing to fly", "No pinned order can be filled with what the database knows. The notes above say why; a wider search distance may help.");`
- L2962 · {} Follow this run · Shows the stops on the Navigation page; after each jump the next stop's system goes to the clipboard (if that's on there) — `if crate::widgets::primary_button(ui, &format!("{} Follow this run", icon::PATH)).on_hover_text("Shows the stops on the Navigation page; after each jump the next stop's…`
- L2966 · {} Copy {} — `&& crate::widgets::button(ui, &format!("{} Copy {}", icon::COPY, first.place.system)).clicked()`
- L2968 · `ui.ctx().copy_text(first.place.system.clone());`
- L2972 · plan-stops
- L2974 · `crate::widgets::card(ui, "", |ui| {`
- L2976 · `ui.label(RichText::new(format!("{}", i + 1)).font(display(size::TITLE3)).color(pal::ACCENT));`
- L2978 · Click for the station's whole market
- L2984 · Click to copy the system — `if ui.link(&s.place.system).on_hover_text("Click to copy the system").clicked() {`
- L2985 · `ui.ctx().copy_text(s.place.system.clone());`
- L2989 · from you · from the last stop
- L2992 · {pad} pad
- L2995 · prices {} old
- L2997 · `ui.label(RichText::new(facts.join(" · ")).color(pal::DIM));`
- L3000 · Buy {} t {name} at {} — `ui.label(RichText::new(format!("Buy {} t {name} at {}", nexus_data::names::group_digits(*t), cr(*price))).color(pal::CYAN));`
- L3003 · Sell {} t {name} at {} = {} — `ui.label(RichText::new(format!("Sell {} t {name} at {} = {}", nexus_data::names::group_digits(*t), cr(*price), short_credits(t * price))).color(pal::GOOD));`
- L3011 · `.filter(|l| l.found_from || l.found_to)`
- L3012 · {} from {}
- L3015 · Picked by the planner (not pinned): {}. Prices and stock are the latest reports, and can change before you arrive. — `crate::widgets::footnote(ui, &format!("Picked by the planner (not pinned): {}. Prices and stock are the latest reports, and can change before you arrive.", found.join(",…`

### run_route

[Source lines 3022–3044](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L3022-L3044)

- L3026 · buy {t} t {n}
- L3027 · sell {t} t {n}
- L3031 · {}; {note}
- L3036 · {} stops, {} profit, about {:.0} ly
- L3037 · Trade run

## Shopping trip

[pages/market.rs, lines 3045–3327](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L3045-L3327)

### trip_aboard

[Source lines 3045–3050](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L3045-L3050)

- L3046 · `gs.inventory.cargo.items.iter().filter(|c| c.mission_id.is_none() && c.symbol.eq_ignore_ascii_case(symbol)).map(|c| (c.count - c.stolen).max(0)).sum()`

### trip_tab

[Source lines 3062–3285](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L3062-L3285)

- L3077 · {} · {} t aboard
- L3078 · `bar.field(&caption, TRIP_TONNES_TIP, |ui| {`
- L3085 · Take {} off the list
- L3095 · Type a commodity (or several, with commas between), or open the whole list with ▾. Up to {} goods: the plan weighs every set of them at each station, so more would make it slow.
- L3098 · Add a good — `bar.field("Add a good", &tip, |ui| {`
- L3100 · {} goods at most, so planning stays quick: take one off to add another. — `ui.label(RichText::new(format!("{} goods at most, so planning stays quick: take one off to add another.", finder::TRIP_GOODS)).size(size::FOOTNOTE).color(pal::DIM));`
- L3106 · trip-add · A commodity: Cobalt…
- L3120 · `let parts: Vec<&str> = text.split(',').map(str::trim).filter(|t| !t.is_empty()).collect();`
- L3135 · Prices no older than · Leaves out sellers whose prices were reported longer ago than this, up to 30 days. — `bar.field("Prices no older than", "Leaves out sellers whose prices were reported longer ago than this, up to 30 days.", |ui| {`
- L3138 · Include · Shopping trips include only carriers last reported open. Planetary includes ports on planets' surfaces. — `bar.field("Include", "Shopping trips include only carriers last reported open. Planetary includes ports on planets' surfaces.", |ui| {`
- L3141 · Fleet carriers
- L3142 · Planetary
- L3145 · {} Plan again · With the latest prices and stock — `bar.field("", "", |ui| again = crate::widgets::button(ui, &format!("{} Plan again", icon::ARROWS_CLOCKWISE)).on_hover_text("With the latest prices and stock").clicked());`
- L3149 · {} No commodity called \"{t}\". Pick one from the suggestions as you type. — `ui.label(RichText::new(format!("{} No commodity called \"{t}\". Pick one from the suggestions as you type.", icon::WARNING)).color(pal::WARN));`
- L3155 · `empty(`
- L3158 · Plan a trip for several goods
- L3159 · Add the goods you need, a mission's or a build's, with the tonnes if you like. The trip goes to the nearest seller of one, then the nearest seller of the next from there, or a shorter order…
- L3166 · Position unknown · Jump or relog once so Praetorium knows where you are. — `empty(ui, icon::MAP_PIN, "Position unknown", "Jump or relog once so Praetorium knows where you are.");`
- L3174 · It's all aboard · Your hold has every good on the list, in the tonnes set for it. — `empty(ui, icon::CHECK_CIRCLE, "It's all aboard", "Your hold has every good on the list, in the tonnes set for it.");`
- L3180 · `let all_aboard: Vec<(&str, i64)> = p.trip.iter().map(|g| (g.name.as_str(), aboard(&g.symbol))).filter(|(n, have)| *have > 0 && !lines.iter().any(|l| l.1 == *n)).collect(…`
- L3183 · `let to_buy: i64 = lines.iter().filter(|l| amount(&l.0)).map(|l| l.2).sum();`
- L3192 · `ui.spinner();`
- L3196 · `ui.label(RichText::new(e).color(pal::BAD));`
- L3203 · trip-stops
- L3204 · `let spend: i64 = trip.stops.iter().flat_map(|s| &s.buys).filter(|b| amount(&b.symbol)).map(|b| b.tonnes * b.price).sum();`
- L3208 · Stops — `crate::widgets::stat(ui, "Stops", trip.stops.len().to_string(), pal::TEXT);`
- L3209 · Straight-line distance — `crate::widgets::stat(ui, "Straight-line distance", format!("{:.0} ly", trip.total_ly), pal::TEXT)`
- L3210 · From you through every stop, in straight lines; the jumps you fly add a little. — `.on_hover_text("From you through every stop, in straight lines; the jumps you fly add a little.");`
- L3212 · Spend — `crate::widgets::stat(ui, "Spend", short_credits(spend), pal::CYAN)`
- L3213 · What's still to buy of the goods you set an amount for, at each stop's latest price. Goods left at 1 t, any amount, aren't counted. — `.on_hover_text("What's still to buy of the goods you set an amount for, at each stop's latest price. Goods left at 1 t, any amount, aren't counted.");`
- L3218 · {} {name}: aboard already ({} t) — `ui.label(RichText::new(format!("{} {name}: aboard already ({} t)", icon::CHECK, nexus_data::names::group_digits(*have))).color(pal::GOOD));`
- L3224 · `let ship = gs.fleet.current().map(|s| i64::from(s.cargo_capacity)).filter(|c| *c > 0);`
- L3230 · {} Still to buy of the amounts set: {to_buy} t, more than the {free} t free in your hold. — `ui.add(egui::Label::new(RichText::new(format!("{} Still to buy of the amounts set: {to_buy} t, more than the {free} t free in your hold.", icon::WARNING)).color(pal::WAR…`
- L3234 · {} They cost about {}, more than your {}. — `ui.add(egui::Label::new(RichText::new(format!("{} They cost about {}, more than your {}.", icon::WARNING, short_credits(spend), short_credits(gs.cmdr.credits))).color(pa…`
- L3237 · No trip to fly · No good on the list has a seller the trip can use; the notes above say why. — `empty(ui, icon::PATH, "No trip to fly", "No good on the list has a seller the trip can use; the notes above say why.");`
- L3243 · {} Follow this trip
- L3244 · Shows the stops on the Navigation page; after each jump the next stop's system goes to the clipboard (if that's on there) — `.on_hover_text("Shows the stops on the Navigation page; after each jump the next stop's system goes to the clipboard (if that's on there)")`
- L3250 · {} Copy {} — `&& crate::widgets::button(ui, &format!("{} Copy {}", icon::COPY, first.hit.system)).clicked()`
- L3252 · `ui.ctx().copy_text(first.hit.system.clone());`
- L3257 · `crate::widgets::card(ui, "", |ui| {`
- L3259 · `ui.label(RichText::new(format!("{}", i + 1)).font(display(size::TITLE3)).color(pal::ACCENT));`
- L3261 · Click for the station's whole market
- L3267 · Click to copy the system — `if ui.link(&s.hit.system).on_hover_text("Click to copy the system").clicked() {`
- L3268 · `ui.ctx().copy_text(s.hit.system.clone());`
- L3270 · `ui.label(RichText::new(stop_facts(i, s)).color(pal::DIM));`
- L3274 · Buy {what} at {} · {} t in stock — `ui.label(RichText::new(format!("Buy {what} at {} · {} t in stock", cr(b.price), nexus_data::names::group_digits(b.stock))).color(pal::CYAN));`

### stop_facts

[Source lines 3286–3305](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L3286-L3305)

- L3288 · in this system
- L3289 · in the same system as stop {i}
- L3290 · {:.1} ly from you
- L3291 · {:.1} ly from stop {i}
- L3294 · {pad} pad
- L3297 · {} ls from the star
- L3300 · prices {} old

### trip_coverage

[Source lines 3306–3327](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L3306-L3327)

- L3308 · the {} markets Praetorium knows
- L3309 · the markets Praetorium knows
- L3312 · Among those, no trip is shorter.
- L3314 · So many of them are near enough to matter that it weighed the nearest stations only (a limit that keeps planning quick), so a shorter trip may exist.
- L3316 · `crate::widgets::footnote(`

## Shared statuses, Trade routes, Services and Mining hotspots result panels

[pages/market.rs, lines 3328–3750](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L3328-L3750)

### service_query

[Source lines 3328–3351](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L3328-L3351)

- L3331 · raw
- L3332 · manufactured
- L3333 · encoded
- L3334 · human
- L3335 · guardian
- L3336 · cartographics
- L3337 · vista
- L3338 · shipyard
- L3339 · outfitting
- L3340 · blackmarket

### status_bar

[Source lines 3352–3399](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L3352-L3399)

- L3355 · The live market feed (EDDN): what commanders all over the galaxy report as they dock, and what Praetorium's database holds from it, your journal and the Spansh import. Click for Database &…
- L3357 · \n\nNewest message: {h}
- L3359 · market-status-bar — `let resp = ui.interact(rect, ui.id().with("market-status-bar"), egui::Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tip);`
- L3367 · market-status
- L3371 · `ui.add(egui::Label::new(RichText::new(t).size(size::CAPTION).color(c)).selectable(false).truncate());`
- L3375 · Live · Connecting — `badge(&mut bar, if connected { "Live" } else { "Connecting" }, if connected { pal::GOOD } else { pal::WARN });`
- L3379 · Isolated — `badge(&mut bar, "Isolated", pal::GRAY);`
- L3380 · `text(&mut bar, crate::market::EddnReception::Isolated.label().into(), pal::DIM);`
- L3383 · Feed off — `badge(&mut bar, "Feed off", pal::GRAY);`
- L3384 · Turn on the live market feed in Accounts & sync for prices from all over the galaxy.

### retry_failed

[Source lines 3400–3403](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L3400-L3403)

- L3401 · Retry — `!slot.busy() && matches!(&slot.last, Some(Err(_))) && crate::widgets::button(ui, "Retry").clicked()`

### status

[Source lines 3404–3427](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L3404-L3427)

- L3407 · `ui.spinner();`
- L3408 · Searching… — `ui.label(RichText::new("Searching…").color(pal::DIM));`
- L3415 · `ui.label(RichText::new(e).color(pal::BAD));`
- L3420 · {} results in {:.1} ms — `ui.label(RichText::new(format!("{} results in {:.1} ms", v.len(), t.as_secs_f64() * 1e3)).small().color(pal::DIM));`

### results_routes

[Source lines 3466–3599](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L3466-L3599)

- L3473 · Nothing you can buy at {station} sells for more within reach, with the prices Praetorium knows.
- L3474 · No profitable routes in range with the current data.
- L3476 · `ui.label(RichText::new(text).color(pal::DIM));`
- L3482 · trade-routes — `const TABLE: &str = "trade-routes";`
- L3485 · trade-routes/here · trade-routes/around — `crate::widgets::table(ui, if here { "trade-routes/here" } else { "trade-routes/around" }, |table| {`
- L3489 · `.column(Column::exact(24.0))`
- L3490 · `.column(Column::initial(130.0).at_least(90.0).clip(true))`
- L3491 · `.column(Column::initial(76.0).at_least(60.0).clip(true))`
- L3492 · `.column(Column::initial(80.0).at_least(60.0).clip(true))`
- L3493 · `.column(if here { Column::initial(110.0).at_least(90.0).clip(true) } else { crate::widgets::flex_column(130.0) })`
- L3494 · `.column(Column::initial(80.0).at_least(60.0).clip(true))`
- L3495 · `.column(crate::widgets::flex_column(130.0))`
- L3496 · `.column(Column::initial(80.0).at_least(60.0).clip(true))`
- L3497 · `.column(Column::initial(56.0).at_least(44.0).clip(true))`
- L3498 · `.header(30.0, |mut h| {`
- L3500 · Buy here · Buy at
- L3501 · `let heads: Heads = vec![`
- L3503 · Commodity
- L3504 · Profit/t
- L3505 · Trip profit
- L3507 · Stock
- L3508 · Sell at
- L3509 · Demand
- L3510 · Hop
- L3512 · `headings(&mut h, &heads, &mut sort, TABLE);`
- L3529 · `row.col(|ui| {`
- L3534 · Pinned: buying at its start and selling at its end are in the Run planner. Click to unpin both.
- L3536 · No room to pin this route: {MAX_PINS} pins at most, and a route takes one for each end. Unpin some first.
- L3539 · Pin this route for the Run planner: buying at its start and selling at its end, priced from the latest data
- L3545 · `row.col(|ui| {`
- L3546 · Where to buy and sell it, latest prices
- L3550 · `row.col(|ui| {`
- L3551 · `ui.label(RichText::new(nexus_data::names::group_digits(r.profit_per_ton)).font(display(14.0)).color(pal::GOOD));`
- L3553 · `row.col(|ui| {`
- L3555 · {} t a trip — `ui.label(RichText::new(short_credits(r.total_profit)).color(pal::GOLD)).on_hover_text(format!("{} t a trip", nexus_data::names::group_digits(r.units)));`
- L3558 · `row.col(|ui| {`
- L3565 · `ui.label(format!("{} Cr", nexus_data::names::group_digits(price)));`
- L3566 · {a} ago — `ui.label(RichText::new(format!("{a} ago")).small().color(c));`
- L3569 · Click for the station's whole market
- L3579 · `ui.add(egui::Label::new(job).truncate());`
- L3582 · `row.col(|ui| {`
- L3583 · in stock where you buy · wanted where you sell
- L3584 · {} t {what} — `ui.label(RichText::new(nexus_data::names::group_digits(qty)).color(pal::DIM)).on_hover_text(format!("{} t {what}", nexus_data::names::group_digits(qty)));`
- L3587 · `row.col(|ui| {`
- L3588 · `ui.label(RichText::new(format!("{:.1} ly", r.hop_ly)).color(pal::DIM));`

### with_article

[Source lines 3600–3610](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L3600-L3610)

- L3601 · AEIOUaeiou
- L3602 · {} {name}

### services_reach

[Source lines 3611–3626](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L3611-L3626)

- L3612 · ({} now)
- L3614 · The {limit} nearest stations with {}, out of every station Praetorium knows{count}: those commanders report over the live feed, the ones you visit, and the Spansh import if you ran it. Ther…
- L3619 · To search the whole galaxy, import every station from Spansh in Database & feed.
- L3621 · `crate::widgets::footnote(ui, &text);`

### services_summary

[Source lines 3627–3654](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L3627-L3654)

- L3633 · All {} known · The {} nearest
- L3634 · {what} · {near:.1} to {far:.1} ly — `ui.label(RichText::new(format!("{what} · {near:.1} to {far:.1} ly")).font(display(size::FOOTNOTE)).color(pal::TEXT));`
- L3636 · `ui.label(RichText::new(format!("· {:.1} ms", t.as_secs_f64() * 1e3)).size(size::FOOTNOTE).color(pal::FAINT));`
- L3640 · Show {SERVICES_STEP} more · The next nearest stations with this service, however far — `more = crate::widgets::button(ui, &format!("Show {SERVICES_STEP} more")).on_hover_text("The next nearest stations with this service, however far").clicked();`
- L3644 · `ui.label(RichText::new(e).color(pal::BAD));`
- L3649 · `ui.spinner();`

### results_stations

[Source lines 3655–3710](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L3655-L3710)

- L3660 · services — `const TABLE: &str = "services";`
- L3662 · `crate::widgets::table(ui, TABLE, |table| {`
- L3664 · `.column(Column::initial(260.0).at_least(100.0).clip(true))`
- L3665 · `.column(Column::initial(220.0).at_least(100.0).clip(true))`
- L3666 · `.column(Column::initial(80.0).at_least(56.0).clip(true))`
- L3667 · `.column(Column::initial(80.0).at_least(56.0).clip(true))`
- L3668 · `.column(Column::initial(50.0).at_least(32.0).clip(true))`
- L3669 · `.column(Column::remainder().at_least(80.0).clip(true))`
- L3670 · `.header(30.0, |mut h| {`
- L3671 · Station · System · Distance · From star · Pad · Economy — `let heads: Heads = vec![("Station", Some((0, false))), ("System", Some((1, false))), ("Distance", Some((2, false))), ("From star", Some((3, false))), ("Pad", Some((4, tr…`
- L3672 · `headings(&mut h, &heads, &mut sort, TABLE);`
- L3686 · `row.col(|ui| {`
- L3687 · `ui.add(egui::Label::new(RichText::new(&s.station.name).color(pal::TEXT)).truncate());`
- L3689 · `row.col(|ui| {`
- L3690 · Click to copy — `if ui.link(&s.station.system).on_hover_text("Click to copy").clicked() {`
- L3691 · `ui.ctx().copy_text(s.station.system.clone());`
- L3694 · `row.col(|ui| {`
- L3695 · `ui.label(RichText::new(format!("{:.1} ly", s.distance_ly)).color(pal::DIM));`
- L3697 · `row.col(|ui| {`
- L3698 · `ui.label(RichText::new(s.station.dist_ls.map(|d| format!("{d:.0} ls")).unwrap_or_default()).color(pal::DIM));`
- L3700 · `row.col(|ui| {`
- L3701 · `ui.label(RichText::new(s.station.max_pad.map(String::from).unwrap_or_else(|| "?".into())).color(pal::DIM));`
- L3703 · `row.col(|ui| {`
- L3704 · `ui.label(RichText::new(s.station.economy.clone().unwrap_or_default()).color(pal::DIM));`

### results_hotspots

[Source lines 3711–3750](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L3711-L3750)

- L3712 · Rings — `card(ui, "Rings", |ui| {`
- L3714 · Pick a commodity and press Find hotspots: the rings with the most hotspots of it, nearest first. — `ui.label(RichText::new("Pick a commodity and press Find hotspots: the rings with the most hotspots of it, nearest first.").size(size::FOOTNOTE).color(pal::DIM));`
- L3721 · No known hotspots in range yet. — `ui.label(RichText::new("No known hotspots in range yet.").color(pal::DIM));`
- L3725 · `ui.label(RichText::new(format!("{}×", h.count)).font(display(15.0)).color(pal::GOLD));`
- L3726 · `ui.label(&h.body_name);`
- L3728 · Copy system — `if ui.small_button(icon::COPY).on_hover_text("Copy system").clicked() {`
- L3729 · `ui.ctx().copy_text(h.system.clone());`

## Station search and station comparison tiles

[pages/market.rs, lines 3751–4646](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L3751-L4646)

### tile_columns

[Source lines 3751–3770](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L3751-L3770)

- L3754 · `let rows = n.div_ceil(cols) as f32;`

### station_tab

[Source lines 3771–3790](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L3771-L3790)

- L3778 · station-list
- L3782 · station-tiles

### refresh_tiles

[Source lines 3791–3826](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L3791-L3826)

- L3801 · `if let Some(t) = st.tiles_again.filter(|t| *t > now) {`

### list_heading

[Source lines 3827–3837](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L3827-L3837)

- L3830 · `ui.label(RichText::new(text).font(display(size::FOOTNOTE)).color(pal::DIM));`

### list_row

[Source lines 3838–3900](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L3838-L3900)

- L3842 · `Some(a) => resp.on_hover_text(docking_description(a)),`
- L3883 · {} {name}

### market_line

[Source lines 3901–3909](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L3901-L3909)

- L3903 · {lead}no market in the database
- L3906 · {lead}{} goods ·

### market_list

[Source lines 3916–3979](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L3916-L3979)

- L3924 · station-list-scroll
- L3928 · `let docked = gs.location.station.as_ref().filter(|s| gs.location.docked && s.market_id != 0);`
- L3931 · Docked at
- L3932 · FleetCarrier
- L3938 · Last market you opened
- L3939 · %d %b %H:%M
- L3948 · Opened lately
- L3956 · A station's name anywhere on the Market page opens its market here too. — `crate::widgets::footnote(ui, "A station's name anywhere on the Market page opens its market here too.");`
- L3970 · `st.tiles_fresh.extend(tiles.iter().filter(|t| !st.prefs.tiles.contains(t)));`

### station_search

[Source lines 3980–4031](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L3980-L4031)

- L3984 · `ui.label(RichText::new(e).color(pal::BAD));`
- L3997 · station-find · Open a station or carrier ID…
- L4005 · `.filter(|s| s.name.to_lowercase().starts_with(&prefix))`
- L4007 · {} goods · no market
- L4008 · `Suggestion { text: label(s), detail: what, starred: false }`
- L4012 · `let picked = c.picked.and_then(|p| found.iter().find(|s| label(s) == p).map(|s| s.market_id));`

### here_list

[Source lines 4032–4172](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L4032-L4172)

- L4056 · this system
- L4062 · In {system}
- L4064 · `ui.label(RichText::new(e).color(pal::BAD));`
- L4070 · `ui.spinner();`
- L4076 · `let mut stations: Vec<&StationInfo> = recorded.iter().filter(|s| !s.is_carrier && Some(s.market_id) != docked).collect();`
- L4078 · `let gone: Vec<&StationInfo> = recorded.iter().filter(|s| s.is_carrier && !listed.iter().any(|(_, c)| c.eq_ignore_ascii_case(&s.name))).collect();`
- L4087 · `.filter(|s| has_market(s))`
- L4090 · `let unknown = stations.iter().filter(|s| !has_market(s)).count() + carriers.iter().filter(|c| !c.1.is_some_and(has_market)).count();`
- L4094 · `if let Some(origin) = gs.location.star_pos.filter(|_| ids.len() < 4) {`
- L4105 · In {system}
- L4106 · Open all · This system's markets side by side, up to eight, in place of the ones open now (the one you're docked at stays) — `if openable.len() >= 2 && crate::widgets::button(ui, "Open all").on_hover_text("This system's markets side by side, up to eight, in place of the ones open now (the one y…`
- L4129 · market not in the database
- L4134 · `for s in gone.iter().filter(|s| has_market(s)) {`
- L4136 · not listed yet this visit · · not seen since you arrived ·
- L4138 · `let r = r.on_hover_text(if listed.is_empty() {`
- L4139 · The database places this carrier here; the game hasn't listed any carrier yet this visit.
- L4141 · The database places this carrier here, but the game hasn't listed it since you arrived: it has probably jumped away. Its market is the last one reported.
- L4149 · Hide those without a known market · {} {unknown} more without a known market
- L4150 · Praetorium knows a market once a commander who shares data, or you, opened it (or the Spansh import had it). Without one there's nothing to open yet.
- L4151 · `if ui.add(egui::Button::new(RichText::new(what).size(size::FOOTNOTE).color(pal::ACCENT_SOFT)).frame(false).wrap_mode(egui::TextWrapMode::Truncate)).on_hover_text(tip).cl…`
- L4156 · The database knows no station here. — `crate::widgets::footnote(ui, "The database knows no station here.");`
- L4159 · The game lists a system's carriers as they show up in your navigation panel: on arrival, or when you drop out of supercruise. None has been listed yet this visit. — `crate::widgets::footnote(ui, "The game lists a system's carriers as they show up in your navigation panel: on arrival, or when you drop out of supercruise. None has been…`

### market_tiles

[Source lines 4215–4331](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L4215-L4331)

- L4233 · Close all — `if n > 0 && crate::widgets::button(ui, "Close all").clicked() {`
- L4236 · {n} of {MAX_TILES} open — `ui.label(RichText::new(format!("{n} of {MAX_TILES} open")).size(size::CAPTION).color(pal::FAINT));`
- L4242 · Hide the list of markets · Show the list of markets
- L4246 · Filter goods · Shows only the goods whose name or category holds this, in every market — `crate::widgets::search_field(ui, &mut st.tile_filter, "Filter goods", 190.0).on_hover_text("Shows only the goods whose name or category holds this, in every market");`
- L4248 · All goods · Buy here · Sell here — `crate::widgets::segmented(ui, &mut st.prefs.tiles_show, &[(TileShow::All, "All goods"), (TileShow::Sells, "Buy here"), (TileShow::Buys, "Sell here")]);`
- L4254 · All goods · Buy here · Sell here — `crate::widgets::segmented(ui, &mut st.prefs.tiles_show, &[(TileShow::All, "All goods"), (TileShow::Sells, "Buy here"), (TileShow::Buys, "Sell here")]);`
- L4261 · `empty(`
- L4264 · No market open
- L4265 · Pick one in the list, search for a station or carrier, or click a station's name anywhere on the Market page. Up to eight open side by side, and a market you open in the game opens here by…
- L4274 · `ui.label(RichText::new(e).color(pal::BAD));`
- L4294 · `let rows = n.div_ceil(cols);`
- L4297 · db-market
- L4300 · station-tiles-scroll
- L4308 · market-tile

### market_tile

[Source lines 4332–4369](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L4332-L4369)

- L4333 · `let lit = cx.flash.filter(|(f, _)| *f == id).map(|(_, left)| left);`
- L4354 · Not in the database · No market with this id is stored: it may have been a fleet carrier that has since been decommissioned.
- L4360 · `ui.vertical_centered(|ui| ui.spinner());`

### tile_note

[Source lines 4370–4394](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L4370-L4394)

- L4384 · `ui.label(RichText::new(icon::STOREFRONT).size(26.0).color(pal::FAINT));`
- L4386 · `ui.label(RichText::new(title).font(display(size::HEADLINE)).color(pal::TEXT));`
- L4389 · `ui.add(egui::Label::new(RichText::new(hint).size(size::FOOTNOTE).color(pal::DIM)).wrap().halign(egui::Align::Center));`

### tile_close_only

[Source lines 4395–4404](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L4395-L4404)

- L4397 · Close this market

### tile_header

[Source lines 4405–4456](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L4405-L4456)

- L4409 · Close this market
- L4413 · Docked · You're docked here — `badge(ui, "Docked", pal::GOOD).on_hover_text("You're docked here");`
- L4419 · `ui.add(egui::Label::new(t).truncate());`
- L4422 · `ui.add(egui::Label::new(title).truncate());`
- L4432 · {p} pad
- L4439 · Click to copy the system
- L4440 · `ui.ctx().copy_text(s.system.clone());`
- L4443 · `ui.label(RichText::new(format!("· {}", facts.join(" · "))).size(size::FOOTNOTE).color(pal::DIM));`
- L4447 · When this market was last reported — `ui.label(RichText::new(format!("· {a}")).size(size::FOOTNOTE).color(col)).on_hover_text("When this market was last reported");`
- L4450 · · {} {} prohibited — `ui.label(RichText::new(format!("· {} {} prohibited", icon::PROHIBIT, m.prohibited.len())).size(size::FOOTNOTE).color(pal::DIM))`
- L4451 · Prohibited here: {} — `.on_hover_text(format!("Prohibited here: {}", m.prohibited.join(", ")));`

### tile_price

[Source lines 4457–4473](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L4457-L4473)

- L4460 · `return ui.label(RichText::new(text).color(col));`

### tile_table

[Source lines 4474–4646](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L4474-L4646)

- L4477 · `let rows: Vec<&nexus_galaxy::MarketRow> = m`
- L4480 · `.filter(|i| {`
- L4496 · Nothing to show · None of its goods matches the filter above.
- L4498 · Nothing for sale or wanted · Its latest report lists goods, but none in stock and none wanted: a fleet carrier often has no orders set.
- L4500 · No prices yet · The database has no prices for this market. They arrive when a commander who shares data opens it, or when you do.
- L4511 · market-tile/{}/{layout} — `crate::widgets::table(ui, &format!("market-tile/{}/{layout}", m.station.market_id), |t| {`
- L4513 · `let mut t = t.vscroll(true).auto_shrink([false, false]).min_scrolled_height(0.0).column(Column::exact(22.0)).column(crate::widgets::flex_column(90.0)).column(Column::ini…`
- L4515 · `t = t.column(Column::initial(64.0).at_least(40.0).clip(true));`
- L4517 · `t = t.column(Column::initial(price_w).at_least(50.0).clip(true));`
- L4519 · `t = t.column(Column::initial(64.0).at_least(40.0).clip(true));`
- L4522 · `t = t.column(Column::initial(54.0).at_least(40.0).clip(true));`
- L4526 · Commodity · Buy
- L4528 · Stock
- L4530 · Sell
- L4532 · Demand
- L4535 · vs avg
- L4537 · db-market — `let t = t.header(26.0, |mut h| headings(&mut h, &heads, sort, "db-market"));`
- L4567 · `row.col(|ui| {`
- L4585 · `row.col(|ui| {`
- L4586 · {} ({}): where to buy and sell it, latest prices
- L4588 · `let r = ui.add(egui::Label::new(RichText::new(&i.name).size(size::FOOTNOTE).color(pal::TEXT)).wrap().sense(egui::Sense::click()));`
- L4589 · `let r = r.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tip);`
- L4601 · · galactic average {}
- L4602 · `row.col(|ui| {`
- L4606 · \nThe cheapest of the open markets
- L4607 · {} Cr · {} in stock{avg}{more} — `r.on_hover_text(format!("{} Cr · {} in stock{avg}{more}", nexus_data::names::group_digits(i.buy), nexus_data::names::group_digits(i.stock)));`
- L4611 · `row.col(|ui| {`
- L4613 · `ui.label(RichText::new(nexus_data::names::group_digits(i.stock)).color(pal::DIM));`
- L4617 · `row.col(|ui| {`
- L4621 · \nThe best price of the open markets
- L4622 · {} Cr · {} wanted{avg}{more} — `r.on_hover_text(format!("{} Cr · {} wanted{avg}{more}", nexus_data::names::group_digits(i.sell), nexus_data::names::group_digits(i.demand)));`
- L4626 · `row.col(|ui| {`
- L4628 · `ui.label(RichText::new(nexus_data::names::group_digits(i.demand)).color(pal::DIM));`
- L4633 · `row.col(|ui| {`

## Database & feed and import progress

[pages/market.rs, lines 4647–4863](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L4647-L4863)

### database_tab

[Source lines 4651–4810](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L4651-L4810)

- L4655 · Local galaxy database — `card(ui, "Local galaxy database", |ui| match svc.db_stats().cloned() {`
- L4657 · dbstats
- L4659 · Stations
- L4660 · Markets
- L4661 · Prices
- L4662 · Systems
- L4663 · Ring hotspots
- L4664 · Faction entries
- L4665 · Price history points · counting…
- L4666 · Size on disk
- L4667 · Pending write messages
- L4669 · `ui.label(RichText::new(k).color(pal::DIM));`
- L4670 · `ui.label(RichText::new(v).font(display(14.0)));`
- L4673 · Newest market — `ui.label(RichText::new("Newest market").color(pal::DIM));`
- L4677 · {a} ago — `ui.label(RichText::new(format!("{a} ago")).color(col))`
- L4679 · none yet — `None => ui.label(RichText::new("none yet").color(pal::FAINT)),`
- L4683 · `ui.label(`
- L4684 · {} snapshots stored this session, {} older than what was already known
- L4685 · `.small().color(pal::DIM),`
- L4688 · {} write errors this session. See praetorium.log for details. — `ui.label(RichText::new(format!("{} write errors this session. See praetorium.log for details.", digits(s.write_errors))).small().color(pal::WARN));`
- L4692 · No statistics yet. — `ui.label(RichText::new("No statistics yet.").color(pal::DIM));`
- L4696 · `ui.label(RichText::new(e).color(pal::BAD));`
- L4697 · Retry statistics — `if crate::widgets::button(ui, "Retry statistics").clicked() {`
- L4702 · Live feed (EDDN) — `card(ui, "Live feed (EDDN)", |ui| match svc.feed_snapshot() {`
- L4705 · Connected · Connecting — `badge(ui, if f.connected { "Connected" } else { "Connecting" }, if f.connected { pal::GOOD } else { pal::WARN });`
- L4706 · {} msgs/min — `ui.label(RichText::new(format!("{} msgs/min", f.messages_per_minute)).font(display(15.0)).color(pal::ACCENT_SOFT));`
- L4708 · `ui.label(`
- L4710 · {} received · {} stored · {} duplicates · {} test messages skipped
- L4716 · `.small()`
- L4720 · {} undecodable, {} dropped (backlog) — `ui.label(RichText::new(format!("{} undecodable, {} dropped (backlog)", f.decode_errors, f.dropped_backlog)).small().color(pal::WARN));`
- L4723 · `ui.label(RichText::new(e).small().color(pal::BAD));`
- L4728 · `ui.label(RichText::new(schema).small().color(pal::DIM));`
- L4730 · `ui.label(RichText::new(digits(*n)).small().color(pal::DIM));`
- L4737 · Latest messages — `ui.label(RichText::new("Latest messages").size(size::FOOTNOTE).color(pal::TEXT));`
- L4744 · Off. Turn on \"Receive the live market feed\" in Accounts & sync. — `ui.label(RichText::new("Off. Turn on \"Receive the live market feed\" in Accounts & sync.").color(pal::DIM));`
- L4749 · Baseline import (Spansh) — `card(ui, "Baseline import (Spansh)", |ui| {`
- L4750 · `ui.label(`
- L4757 · `ui.label(`
- L4763 · `.small().color(pal::DIM),`
- L4768 · {} Download and import all stations
- L4775 · market-import-file-width
- L4779 · …or a dump you downloaded, e.g. D:\galaxy_stations.json.gz — `.hint_text(r"…or a dump you downloaded, e.g. D:\galaxy_stations.json.gz")`
- L4783 · Import file — `let import = ui.button("Import file");`
- L4798 · Where the data comes from — `card(ui, "Where the data comes from", |ui| {`
- L4800 · EDDN: every commander running EDMC, EDDiscovery, EDDI or Praetorium publishes station data the moment they dock. It arrives here in real time, usually before Inara or Spansh have processed…
- L4801 · Your own journal: every station you dock at and every market you open.
- L4802 · Spansh dump: the daily baseline above.
- L4804 · • {line} — `ui.add(egui::Label::new(RichText::new(format!("• {line}")).small().color(pal::DIM)).wrap());`

### import_progress

[Source lines 4811–4863](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L4811-L4863)

- L4818 · `let eta = frac.filter(|f| *f > 0.01 && s.finished.is_none()).map(|f| elapsed * (1.0 - f as f64) / f as f64);`
- L4820 · {:.1}% · {} of {} · about {} left
- L4821 · {:.1}% · {}
- L4825 · `ui.label(`
- L4827 · {} systems · {} stations · {} markets · {} prices · {} hotspots
- L4834 · `.small()`
- L4841 · {} Cancel · What was imported so far is kept — `if ui.button(format!("{} Cancel", icon::X_CIRCLE)).on_hover_text("What was imported so far is kept").clicked() {`
- L4847 · Cancelled · Stopped early · Done
- L4848 · {} {what} after {} — `ui.label(RichText::new(format!("{} {what} after {}", icon::CHECK_CIRCLE, duration(sum.progress.elapsed.as_secs() as i64))).color(pal::GOOD));`
- L4850 · {} markets kept from newer live data — `ui.label(RichText::new(format!("{} markets kept from newer live data", digits(sum.stale_markets))).small().color(pal::DIM));`
- L4853 · Download interrupted ({e}). Everything before it was imported; run it again to finish. — `ui.label(RichText::new(format!("Download interrupted ({e}). Everything before it was imported; run it again to finish.")).small().color(pal::WARN));`

## Sell my cargo and same-commodity full-quantity evidence

[pages/market.rs, lines 4864–5185](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L4864-L5185)

### sell_tab

[Source lines 4864–5172](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L4864-L5172)

- L4869 · Nothing to sell · No sellable cargo in your hold (mission cargo, stolen goods and limpets are left out). — `empty(ui, icon::PACKAGE, "Nothing to sell", "No sellable cargo in your hold (mission cargo, stolen goods and limpets are left out).");`
- L4875 · Position unknown · Jump or relog once so Praetorium knows where you are. — `empty(ui, icon::MAP_PIN, "Position unknown", "Jump or relog once so Praetorium knows where you are.");`
- L4884 · In your hold · Mission cargo, stolen goods and limpets are left out: they can't be sold at a market. — `bar.field("In your hold", "Mission cargo, stolen goods and limpets are left out: they can't be sold at a market.", |ui| {`
- L4885 · commodity · commodities
- L4886 · {} {} t · {} {goods} — `ui.label(RichText::new(format!("{} {} t · {} {goods}", icon::PACKAGE, nexus_data::names::group_digits(tons), hold.len())).font(display(size::CALLOUT)).color(pal::TEXT));`
- L4888 · Buyers within · Every market Praetorium knows within this distance, up to the whole galaxy. — `bar.field("Buyers within", "Every market Praetorium knows within this distance, up to the whole galaxy.", |ui| {`
- L4891 · Prices no older than · The same setting as Find commodity's: prices reported longer ago are left out. — `bar.field("Prices no older than", "The same setting as Find commodity's: prices reported longer ago are left out.", |ui| {`
- L4894 · Landing pad · Automatic minimum pad filter for candidate buyers. — `bar.field("Landing pad", "Automatic minimum pad filter for candidate buyers.", |ui| {`
- L4896 · {p} · automatic
- L4897 · Any
- L4899 · `ui.label(RichText::new(text).font(display(size::CALLOUT)).color(pal::TEXT));`
- L4901 · `bar.field("", "", |ui| {`
- L4904 · Plan again with the latest prices
- L4906 · Planned in {:.1} ms — `ui.label(RichText::new(format!("Planned in {:.1} ms", t.as_secs_f64() * 1e3)).size(size::CAPTION).color(pal::FAINT));`
- L4920 · `ui.spinner();`
- L4926 · `ui.label(RichText::new(e).color(pal::BAD));`
- L4932 · 1 station · {} stations
- L4933 · Best single stop — `crate::widgets::card_with(ui, "Best single stop", |ui| {`
- L4934 · `ui.label(RichText::new(buyers).size(size::CAPTION).color(pal::FAINT));`
- L4937 · No single-stop proceeds from the available market reports. — `ui.label(RichText::new("No single-stop proceeds from the available market reports.").color(pal::DIM));`
- L4940 · sell-stops — `const TABLE: &str = "sell-stops";`
- L4942 · sell-stops/compact
- L4944 · `crate::widgets::table(ui, layout, |table| {`
- L4948 · `.column(crate::widgets::flex_column(130.0))`
- L4949 · `.column(crate::widgets::flex_column(130.0))`
- L4950 · `.column(Column::exact(65.0))`
- L4951 · `.column(Column::exact(91.0))`
- L4952 · `.column(Column::exact(120.0))`
- L4953 · `.column(Column::exact(48.0))`
- L4956 · `.column(Column::initial(250.0).at_least(100.0).clip(true))`
- L4957 · `.column(crate::widgets::flex_column(160.0))`
- L4958 · `.column(Column::initial(70.0).at_least(50.0).clip(true))`
- L4959 · `.column(Column::initial(110.0).at_least(60.0).clip(true))`
- L4960 · `.column(Column::initial(120.0).at_least(70.0).clip(true))`
- L4961 · `.column(Column::initial(60.0).at_least(40.0).clip(true))`
- L4964 · `.header(30.0, |mut h| {`
- L4965 · Station · System · Distance · Pays · Buys · Age — `let heads: Heads = vec![("Station", Some((0, false))), ("System", Some((1, false))), ("Distance", Some((2, false))), ("Pays", Some((3, true))), ("Buys", Some((4, true)))…`
- L4966 · `headings(&mut h, &heads, &mut sort, TABLE);`
- L4983 · `row.col(|ui| {`
- L4986 · Fleet carrier — `ui.label(RichText::new(icon::ANCHOR).color(pal::CYAN)).on_hover_text("Fleet carrier");`
- L4988 · Planetary — `ui.label(RichText::new(icon::PLANET).color(pal::DIM)).on_hover_text("Planetary");`
- L4990 · Click for the station's whole market
- L5002 · `row.col(|ui| {`
- L5003 · Click to copy — `if ui.link(&h.system).on_hover_text("Click to copy").clicked() {`
- L5004 · `ui.ctx().copy_text(h.system.clone());`
- L5007 · `ui.label(RichText::new(format!("{ls:.0} ls")).small().color(pal::DIM));`
- L5010 · `row.col(|ui| {`
- L5011 · `ui.label(RichText::new(h.distance_ly.map(|d| format!("{d:.1} ly")).unwrap_or_default()).color(pal::DIM));`
- L5013 · `row.col(|ui| {`
- L5014 · `ui.label(RichText::new(short_credits(s.total)).font(display(14.0)).color(pal::GOLD));`
- L5016 · `row.col(|ui| {`
- L5019 · {}/{} items · {} t — `ui.label(RichText::new(format!("{}/{} items · {} t", s.lines.len(), plan.per_item.len(), took)).color(pal::DIM)).on_hover_text(detail);`
- L5021 · `row.col(|ui| {`
- L5023 · `ui.label(RichText::new(t).color(c));`
- L5030 · Best buyer per commodity — `card(ui, "Best buyer per commodity", |ui| {`
- L5031 · sell-items — `const TABLE: &str = "sell-items";`
- L5033 · sell-items/compact
- L5037 · `crate::widgets::table(ui, layout, |table| {`
- L5042 · `.column(crate::widgets::flex_column(80.0))`
- L5043 · `.column(Column::exact(54.0))`
- L5044 · `.column(Column::exact(90.0))`
- L5045 · `.column(crate::widgets::flex_column(128.0))`
- L5046 · `.column(crate::widgets::flex_column(95.0))`
- L5047 · `.column(Column::exact(64.0))`
- L5048 · `.column(Column::exact(100.0))`
- L5051 · `.column(crate::widgets::flex_column(130.0))`
- L5052 · `.column(Column::initial(60.0).at_least(44.0).clip(true))`
- L5053 · `.column(Column::initial(96.0).at_least(70.0).clip(true))`
- L5054 · `.column(crate::widgets::flex_column(130.0))`
- L5055 · `.column(crate::widgets::flex_column(130.0))`
- L5056 · `.column(Column::initial(72.0).at_least(50.0).clip(true))`
- L5057 · `.column(Column::initial(80.0).at_least(60.0).clip(true))`
- L5060 · `.header(30.0, |mut h| {`
- L5061 · `let heads: Heads = vec![`
- L5062 · Commodity
- L5063 · Tonnes
- L5065 · Station
- L5066 · System
- L5067 · Distance
- L5068 · Demand
- L5070 · `headings(&mut h, &heads, &mut sort, TABLE);`
- L5092 · `row.col(|ui| {`
- L5093 · Every buyer and the latest prices
- L5097 · `row.col(|ui| {`
- L5098 · `ui.label(RichText::new(nexus_data::names::group_digits(*tonnes)).color(pal::DIM));`
- L5101 · `row.col(|ui| {`
- L5102 · `ui.label(RichText::new("—").color(pal::FAINT));`
- L5104 · `row.col(|ui| {`
- L5105 · `ui.add(egui::Label::new(RichText::new(full_quantity_message(full)).color(pal::DIM)).truncate())`
- L5106 · `.on_hover_text(full_quantity_message(full));`
- L5109 · `row.col(|_| {});`
- L5113 · `row.col(|ui| {`
- L5115 · `let r = ui.label(RichText::new(cr(h.price)).font(display(14.0)).color(pal::GOLD));`
- L5117 · Next best:\n{others} — `r.on_hover_text(format!("Next best:\n{others}"));`
- L5120 · `row.col(|ui| {`
- L5121 · Click for the station's whole market
- L5128 · `row.col(|ui| {`
- L5129 · Click to copy the system — `if ui.add(egui::Label::new(RichText::new(&h.system).color(pal::DIM)).truncate().sense(egui::Sense::click())).on_hover_text("Click to copy the system").clicked() {`
- L5130 · `ui.ctx().copy_text(h.system.clone());`
- L5133 · `row.col(|ui| {`
- L5134 · `ui.label(RichText::new(h.distance_ly.map(|d| format!("{d:.1} ly")).unwrap_or_default()).color(pal::DIM));`
- L5136 · `row.col(|ui| {`
- L5141 · Insufficient reported demand — `ui.label(RichText::new("Insufficient reported demand").color(pal::WARN));`
- L5142 · {} t carried · {} t reported demand · {} t above demand — `ui.label(format!("{} t carried · {} t reported demand · {} t above demand", digits(*tonnes), digits(h.quantity), digits(excess)));`
- L5143 · This price covers the reported demand. Quote age is {}. — `ui.label(format!("This price covers the reported demand. Quote age is {}.", age(h.updated_unix).0));`
- L5146 · Highest-paying observed buyer for the full quantity — `ui.label("Highest-paying observed buyer for the full quantity");`
- L5147 · Open the station market
- L5151 · Click to copy the system — `if ui.link(&buyer.system).on_hover_text("Click to copy the system").clicked() {`
- L5152 · `ui.ctx().copy_text(buyer.system.clone());`
- L5154 · Distance unknown
- L5155 · {} Cr/t · {} t demand · {distance} — `ui.label(format!("{} Cr/t · {} t demand · {distance}", digits(buyer.price), digits(buyer.quantity)));`
- L5156 · Quote age is {}. — `ui.label(format!("Quote age is {}.", age(buyer.updated_unix).0));`
- L5158 · `ui.label(full_quantity_message(full));`
- L5160 · Insufficient reported demand. Open for quantities and full-quantity buyer evidence. — `}).response.on_hover_text("Insufficient reported demand. Open for quantities and full-quantity buyer evidence.");`
- L5162 · Unknown
- L5163 · Reported demand · quote age {} — `ui.label(RichText::new(demand).color(pal::DIM)).on_hover_text(format!("Reported demand · quote age {}", age(h.updated_unix).0));`

### full_quantity_message

[Source lines 5173–5185](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L5173-L5185)

- L5176 · Full-quantity buyer observed
- L5177 · No buyer with enough observed demand met the search filters.
- L5178 · This commodity is unknown to the market database.
- L5179 · Buyer evidence is incomplete. Plan again to retry.
- L5180 · The full-quantity search was interrupted. Plan again to retry.
- L5181 · Full-quantity buyer evidence is unavailable.
- L5182 · The full-quantity quote is now outside the selected age limit. Plan again for current evidence.

## Price alerts

[pages/market.rs, lines 5186–5909](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L5186-L5909)

### describe_watch

[Source lines 5186–5204](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L5186-L5204)

- L5188 · {}: a station {} {} Cr · pays at least · sells it for at most
- L5189 · within {:.0} ly · anywhere
- L5191 · , {p} pad
- L5193 · demand · stock
- L5195 · , carriers too

### alert_reference

[Source lines 5219–5294](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L5219-L5294)

- L5227 · `ui.label(RichText::new(e).color(pal::BAD));`
- L5262 · Measure it against — `ui.label(RichText::new("Measure it against").size(size::FOOTNOTE).color(pal::DIM));`
- L5264 · Galactic average {} · The average price the game reports for it. Click to make it the alert's price. — `&& crate::widgets::button(ui, &format!("Galactic average {}", cr(a))).on_hover_text("The average price the game reports for it. Click to make it the alert's price.").cli…`
- L5268 · within {:.0} ly
- L5271 · Best paid · Cheapest
- L5273 · At {} in {}, reported {} ago, with the filters above (prices up to 72 h old). Click to make it the alert's price: the alert then fires when a station {} that.
- L5277 · pays at least · sells for at most
- L5279 · {what}{range} now {} — `if crate::widgets::button(ui, &format!("{what}{range} now {}", cr(h.price))).on_hover_text(tip).clicked() {`
- L5284 · buys · sells
- L5285 · No market{range} {side} it with these filters now (prices up to 72 h old). — `ui.label(RichText::new(format!("No market{range} {side} it with these filters now (prices up to 72 h old).")).size(size::FOOTNOTE).color(pal::FAINT));`

### alerts_tab

[Source lines 5295–5909](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/market.rs#L5295-L5909)

- L5301 · `egui::Label::new(`
- L5312 · Price alerts stopped. {e} — `ui.label(RichText::new(format!("Price alerts stopped. {e}")).color(pal::BAD));`
- L5313 · Restart price alerts — `if crate::widgets::button(ui, "Restart price alerts").clicked() {`
- L5317 · New alert — `crate::widgets::section(ui, "New alert");`
- L5324 · Commodity — `bar.field("Commodity", "", |ui| {`
- L5325 · alert-commodity · Commodity
- L5327 · Alert when a station — `bar.field("Alert when a station", "", |ui| {`
- L5328 · pays at least · sells for at most — `crate::widgets::segmented(ui, &mut w.sell, &[(true, "pays at least"), (false, "sells for at most")]);`
- L5330 · Price · Type a price, or step it with − and + by an amount that fits it: 1,000 Cr around 48,000 Cr, 100,000 Cr around 1.5 M Cr. — `bar.field("Price", "Type a price, or step it with − and + by an amount that fits it: 1,000 Cr around 48,000 Cr, 100,000 Cr around 1.5 M Cr.", |ui| {`
- L5336 · Within · From where you are when the market report arrives, or anywhere. — `bar.field("Within", "From where you are when the market report arrives, or anywhere.", |ui| {`
- L5340 · Anywhere
- L5348 · Landing pad — `bar.field("Landing pad", PAD_TIP, |ui| {`
- L5351 · Demand at least · Stock at least — `bar.field(if w.sell { "Demand at least" } else { "Stock at least" }, "", |ui| {`
- L5357 · Include · Price alerts include carriers last reported open to everyone. — `bar.field("Include", "Price alerts include carriers last reported open to everyone.", |ui| {`
- L5358 · Fleet carriers
- L5360 · `bar.field("", "", |ui| {`
- L5361 · {} Add alert
- L5366 · Unknown commodity: pick one from the suggestions — `ui.label(RichText::new("Unknown commodity: pick one from the suggestions").color(pal::BAD));`
- L5378 · Your alerts — `crate::widgets::section(ui, "Your alerts");`
- L5380 · No alerts yet. Example: Tritium, a station pays at least 60,000 Cr, within 50 ly. — `crate::widgets::footnote(ui, "No alerts yet. Example: Tritium, a station pays at least 60,000 Cr, within 50 ly.");`
- L5383 · `crate::widgets::group(ui, |g| {`
- L5385 · Unknown commodity: this rule can't fire
- L5386 · `g.row(&describe_watch(w), detail, |ui| {`
- L5387 · Delete this alert
- L5390 · On: click to pause it · Paused: click to switch it on — `changed |= crate::widgets::switch(ui, &mut w.enabled).on_hover_text(if w.enabled { "On: click to pause it" } else { "Paused: click to switch it on" }).changed();`
- L5401 · {} The live feed is off, so only markets you open yourself are checked. Turn on \"Receive the live market feed\" in Accounts & sync. — `ui.label(RichText::new(format!("{} The live feed is off, so only markets you open yourself are checked. Turn on \"Receive the live market feed\" in Accounts & sync.", ic…`
