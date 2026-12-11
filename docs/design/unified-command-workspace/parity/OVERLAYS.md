# Overlays source items

These spans pin the alpha.14 interface at `fe76f6efac9a2bb06d1cc9a853518498a0929fdc`. Entries list literal labels, choices, messages and selected binding expressions. A source line with a formatter or generated row includes its underlying data, conditions, default state and available actions. The linked full span governs each item and captures dynamic values and branches that do not have a literal label. Short excerpts omit source formatting.

For each item, apply the destination row in the [mandatory UI parity register](../UI_PARITY_REGISTER.md). The same-page region and checks in that row apply to each linked span. Preserve original trigger/visibility and keyboard/pointer access. Runtime parity evidence is pending DESIGN-02.

## Existing moment selection, warnings, status, compact and expanded presentations

[overlay.rs, lines 1–1925](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/overlay.rs#L1-L1925)

### of

[Source lines 113–311](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/overlay.rs#L113-L311)

- L119 · TTS · AeBe
- L120 · CHd
- L123 · SupermassiveBlackHole

### position

[Source lines 474–479](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/overlay.rs#L474-L479)

- L476 · `Some(Here { pos: st.lat_lon()?, radius_m: st.planet_radius.filter(|r| *r > 0.0)?, heading: st.heading.unwrap_or(0.0) })`

### read_jump

[Source lines 488–526](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/overlay.rs#L488-L526)

- L494 · `let fsd = loc.fsd_target.as_ref().filter(|t| !t.name.is_empty() && t.system_address != loc.system_address);`
- L504 · `let fuel = gs.fleet.current().filter(|s| s.fuel_main_capacity > 0.0).map(|s| (gs.fleet.fuel_main / s.fuel_main_capacity * 100.0).round().clamp(0.0, 100.0) as u8);`
- L510 · `let destination = last.filter(|(s, _)| !s.is_empty()).map(|(s, pos)| Destination {`

### read_arrival

[Source lines 547–582](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/overlay.rs#L547-L582)

- L548 · `let sys = gs.exploration.current_system().filter(|s| s.address == gs.location.system_address)?;`
- L561 · Earthlike body · Earth-like world
- L562 · Water world · Water world
- L563 · Ammonia world · Ammonia world

### read_approach

[Source lines 583–618](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/overlay.rs#L583-L618)

- L588 · `let short = body_ref.name.strip_prefix(loc.system.as_str()).map(str::trim).filter(|s| !s.is_empty()).unwrap_or(&body_ref.name).to_string();`
- L594 · atmosphere — `let atmosphere = body.and_then(|b| b.atmosphere.as_deref()).map(|a| a.trim().trim_end_matches(" atmosphere").to_string()).filter(|a| !a.is_empty() && !a.eq_ignore_ascii_…`

### landing_target

[Source lines 619–643](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/overlay.rs#L619-L643)

- L630 · `.filter(|d| on_body(d.system_address, d.body_id))`
- L634 · Mining
- L636 · {what} deposit · location {n}
- L637 · {what} deposit
- L641 · Your last landing here — `gs.mining.sites.values().filter(|s| on_body(s.key.system_address, s.key.body_id)).filter_map(|s| s.landings.last().map(|p| (s.last, *p))).max_by_key(|(t, _)| t.0).map(|(…`

### read_sampling

[Source lines 644–678](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/overlay.rs#L644-L678)

- L647 · `let near = here.filter(|_| !cur.points.is_empty()).and_then(|h| cur.nearest_sample_m(h.pos, h.radius_m).map(|d| (h, d)));`

### read_mining

[Source lines 688–717](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/overlay.rs#L688-L717)

- L690 · `let nearest = |kind: MarkKind| v.marks.iter().filter(|m| m.kind == kind).min_by(|a, b| a.dist_m.total_cmp(&b.dist_m));`
- L712 · Ship
- L713 · Landed

### read_trade

[Source lines 718–751](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/overlay.rs#L718-L751)

- L727 · `let signal = listed.iter().find(|(_, c)| *c == cs).and_then(|(s, _)| s.trim().rsplit_once(char::is_whitespace)).map(|(name, _)| name.trim().to_string()).filter(|s| !s.is…`
- L728 · Fleet carrier
- L733 · `Some(gs.inventory.cargo.count(&pin.symbol)).filter(|n| *n > 0)`
- L735 · `let free = gs.fleet.current().map(|s| i64::from(s.cargo_capacity) - gs.inventory.cargo.total()).filter(|f| *f > 0);`
- L736 · `Some(free.map_or(pin.qty, |f| f.min(pin.qty))).filter(|n| *n > 0)`

### read_docked

[Source lines 752–768](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/overlay.rs#L752-L768)

- L754 · `let st = loc.station.as_ref().filter(|_| loc.docked)?;`
- L759 · vistagenomics
- L762 · exploration
- L765 · `orders: pins.iter().filter(|p| p.market_id == st.market_id).map(|p| (!p.sell_here, p.name.clone(), p.price)).take(2).collect(),`

### view

[Source lines 842–902](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/overlay.rs#L842-L902)

- L890 · `let side = i.carrier.as_ref().filter(|_| card.moment != Moment::Carrier).map(|cj| Side {`
- L893 · Carrier

### watch

[Source lines 903–961](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/overlay.rs#L903-L961)

- L906 · `if let Some(a) = i.arrival.as_ref().filter(|a| a.worth_it)`
- L923 · `if let Some(m) = i.mining.as_ref().filter(|_| c.activity == Activity::Srv(Vehicle::Rhino)) {`
- L936 · `match i.docked.as_ref().filter(|_| c.activity == Activity::Docked) {`

### main_card

[Source lines 989–1037](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/overlay.rs#L989-L1037)

- L993 · `let worth = || i.arrival.as_ref().filter(|a| a.worth_it).map(arrival_card);`
- L1001 · `.or_else(|| i.mining.as_ref().filter(|_| c.activity == Activity::Srv(Vehicle::Rhino)).map(mining_card))`
- L1007 · `(Activity::Docked, _) => i.docked.as_ref().filter(|d| d.has_news()).map(docked_card),`

### star_word

[Source lines 1056–1072](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/overlay.rs#L1056-L1072)

- L1059 · Next jump
- L1061 · Scoopable
- L1063 · Neutron star
- L1065 · White dwarf
- L1066 · SupermassiveBlackHole
- L1067 · Black hole
- L1069 · Not scoopable

### jump_card

[Source lines 1073–1128](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/overlay.rs#L1073-L1128)

- L1083 · jump · · jumps ·
- L1084 · jump left · jumps left
- L1089 · Jumping to
- L1091 · Next jump · on your clipboard
- L1093 · Next jump
- L1095 · jump · jumps
- L1103 · Neutron next · Neutron in {n}
- L1106 · {f} %
- L1116 · Last jump of the route
- L1117 · Last stop of the route
- L1122 · away

### bodies_words

[Source lines 1137–1143](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/overlay.rs#L1137-L1143)

- L1139 · {} of {t} bodies
- L1140 · body · bodies

### bio_words

[Source lines 1144–1147](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/overlay.rs#L1144-L1147)

- L1145 · Bio on 1 body · Bio on {n} bodies

### arrival_card

[Source lines 1148–1178](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/overlay.rs#L1148-L1178)

- L1154 · First discovery
- L1163 · New system · Arrived
- L1164 · if mapped
- L1170 · First discovery

### signals_words

[Source lines 1179–1186](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/overlay.rs#L1179-L1186)

- L1181 · No bio signals
- L1182 · 1 bio signal
- L1183 · {n} bio signals

### approach_card

[Source lines 1187–1227](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/overlay.rs#L1187-L1227)

- L1193 · genus · genera
- L1195 · Mapping
- L1206 · {} base
- L1209 · {} if first logged

### sampling_card

[Source lines 1228–1261](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/overlay.rs#L1228-L1261)

- L1229 · {} of 3 samples
- L1231 · Far enough
- L1238 · Colony range {r} m
- L1250 · Nearest sample {d} m away
- L1254 · Colony range {r} m
- L1256 · Positions are recorded while Praetorium runs

### mining_card

[Source lines 1262–1295](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/overlay.rs#L1262-L1295)

- L1265 · Ship
- L1273 · {word} deposit · {word} deposit {n}
- L1275 · {deposit} · location {n}
- L1277 · Your ship
- L1281 · Bearing {:03}°
- L1285 · Ship · Landed
- L1286 · Ship — `if let Some(t) = t.as_ref().filter(|_| m.deposit.is_some() || name != "Ship") {`

### presence_words

[Source lines 1296–1304](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/overlay.rs#L1296-L1304)

- L1298 · In system
- L1299 · Not here
- L1300 · Not listed yet

### ago

[Source lines 1305–1313](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/overlay.rs#L1305-L1313)

- L1307 · just now
- L1308 · {} min ago
- L1309 · {} h ago
- L1310 · {} d ago

### trade_card

[Source lines 1314–1337](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/overlay.rs#L1314-L1337)

- L1323 · Buy · Sell
- L1324 · Buy · Sell
- L1327 · Here
- L1332 · Then {system}, {} · jump · jumps
- L1334 · `let rows = vec![Row::Header { lead: Some(icon(glyph::PACKAGE, Tint::Blue, 30)), top: span(top, Style::Caption, Tint::Dim), bottom: span(what, Style::Title, Tint::White),…`

### docked_card

[Source lines 1338–1370](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/overlay.rs#L1338-L1370)

- L1340 · Quote unknown
- L1343 · Pinned here
- L1344 · {} {name} · Buy · Sell
- L1346 · Sell here
- L1350 · Docked · {}
- L1356 · Vista Genomics
- L1359 · Universal Cartographics
- L1362 · {} {name} · Buy · Sell

### docking_card

[Source lines 1371–1379](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/overlay.rs#L1371-L1379)

- L1373 · Pad
- L1374 · Granted

### carrier_card

[Source lines 1385–1392](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/overlay.rs#L1385-L1392)

- L1387 · Scheduled carrier jump to {}

### alert_card

[Source lines 1415–1434](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/overlay.rs#L1415-L1434)

- L1432 · jump · hyperspace · arrival · approach · sampling · close · mining · trade · docking · docked · carrier · two · alert · quiet

### demo

[Source lines 1435–1925](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/overlay.rs#L1435-L1925)

- L1438 · Pru Aescs NC-M d7-192
- L1444 · Pru Aescs NC-M d7-192
- L1445 · Colonia
- L1453 · Stratum Tectonicas
- L1468 · Colonia
- L1470 · jump
- L1471 · hyperspace
- L1472 · arrival
- L1474 · Brestla AB-C d1-23
- L1480 · Earth-like world
- L1483 · approach
- L1485 · thin ammonia
- L1487 · Bacterium · Stratum · Osseus · Fonticulua
- L1490 · Your last landing here
- L1494 · sampling · two
- L1495 · close
- L1496 · mining
- L1497 · Bauxite
- L1498 · Bauxite
- L1501 · Ship
- L1502 · Landed
- L1514 · trade
- L1515 · VOYAGER'S REST
- L1519 · Tritium
- L1523 · Shinrarta Dezhra
- L1525 · docked
- L1526 · Jameson Memorial
- L1527 · Shinrarta Dezhra
- L1533 · carrier
- L1535 · docking
- L1536 · Jameson Memorial
- L1537 · Docking granted · Pad 36 · Jameson Memorial
- L1540 · alert · Earth-like world · A 1 · first discovery · worth mapping
- L1541 · quiet
- L1547 · two · Carrier

## Viewport rendering, placement, animation, compact and expanded UI

[overlay/draw.rs, lines 1–818](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/overlay/draw.rs#L1-L818)

### Declarations and enclosing branches

[Source lines 1–70](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/overlay/draw.rs#L1-L70)

- L24 · Drag to move it · click to open its page

### rows

[Source lines 269–278](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/overlay/draw.rs#L269-L278)

- L274 · `self.row(row, Rect::from_min_size(Pos2::new(rect.left(), y), Vec2::new(rect.width(), h)));`

### row

[Source lines 279–370](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/overlay/draw.rs#L279-L370)

- L279 · `fn row(&self, row: &Row, rect: Rect) {`
- L332 · `x += paint::chip(&self.p, Pos2::new(x, cy), &c.text, c.done, k, self.min) + 6.0 * k;`
- L342 · samples

### expanded_height

[Source lines 403–408](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/overlay/draw.rs#L403-L408)

- L404 · `let rows: f32 = e.rows.iter().map(row_height).sum();`

### cut

[Source lines 469–487](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/overlay/draw.rs#L469-L487)

- L479 · `if let Some(side) = view.side.as_ref().filter(|_| size == Size::Compact) {`

### island

[Source lines 508–618](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/overlay/draw.rs#L508-L618)

- L517 · island
- L588 · `let parts = placed(&c, canvas);`

### cut_content

[Source lines 625–637](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/overlay/draw.rs#L625-L637)

- L628 · `if let (Some(side), Some((r, _))) = (view.side.as_ref().filter(|_| size == Size::Compact), parts.get(1)) {`

### stage

[Source lines 664–818](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/overlay/draw.rs#L664-L818)

- L670 · Overlay · {name}
- L677 · compact · open
- L682 · See-through, {what}
- L689 · `if let Some(side) = view.side.as_ref().filter(|_| view.size == Size::Compact) {`
- L696 · See-through off: its own window, {what}
- L703 · `let parts = placed(&c, window);`
- L713 · VR mode: a panel of fixed size

## Overlay settings on Settings

[pages/settings.rs, lines 381–435](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/settings.rs#L381-L435)

### overlay

[Source lines 381–435](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/settings.rs#L381-L435)

- L382 · Overlay — `section(ui, "Overlay");`
- L386 · `group(ui, |g| {`
- L387 · Show the overlay · A small black island at the top of the game's screen: it says what's going on in a word or two, opens up for the moments that need you and fades away when nothing does. — `changed |= g.switch(&mut o.enabled, "Show the overlay", "A small black island at the top of the game's screen: it says what's going on in a word or two, opens up for the…`
- L388 · Locked · Clicks go through to the game, which keeps the focus. Unlock it to drag it elsewhere; a click on it then opens its page here. — `changed |= g.switch(&mut o.locked, "Locked", "Clicks go through to the game, which keeps the focus. Unlock it to drag it elsewhere; a click on it then opens its page her…`
- L390 · Where — `ui.label(RichText::new("Where").color(pal::TEXT));`
- L392 · Top left · Top centre · Top right — `if widgets::segmented(ui, &mut anchor, &[(Anchor::Left, "Top left"), (Anchor::Centre, "Top centre"), (Anchor::Right, "Top right")]) {`
- L397 · Back to the top of the game's screen · Where you dragged it is forgotten — `if o.position.is_some() && widgets::button(ui, "Back to the top of the game's screen").on_hover_text("Where you dragged it is forgotten").clicked() {`
- L403 · Size — `ui.label(RichText::new("Size").color(pal::TEXT));`
- L405 · `if widgets::segmented(ui, &mut scale, &crate::overlay::window::SCALES) {`
- L410 · Keep it when idle · A small empty island stays at the top instead of fading away when there's nothing to say. — `changed |= g.switch(&mut o.keep_minimal, "Keep it when idle", "A small empty island stays at the top instead of fading away when there's nothing to say.");`
- L411 · Visible over every window · Off, it shows only while Elite Dangerous or Praetorium is the window in front. Wayland and macOS don't say which window that is, so there it always shows. — `changed |= g.switch(&mut o.always_visible, "Visible over every window", "Off, it shows only while Elite Dangerous or Praetorium is the window in front. Wayland and macOS…`
- L413 · Off, the island is a small opaque window in its rounded shape that switches size instead of changing shape smoothly.
- L415 · Off, the island is a small opaque black window with square corners that switches size instead of changing shape smoothly.
- L417 · See-through · Only the island is drawn, and the game shows all around it. {opaque} Applies after a restart. — `changed |= g.switch(&mut o.see_through, "See-through", &format!("Only the island is drawn, and the game shows all around it. {opaque} Applies after a restart."));`
- L419 · `if let Some(why) = crate::overlay::window::NoSeeThrough::found().filter(|_| o.see_through) {`
- L421 · `ui.add(egui::Label::new(RichText::new(why.words()).size(size::FOOTNOTE).color(pal::WARN)).wrap());`
- L425 · Restart Praetorium for this to take effect. — `ui.add(egui::Label::new(RichText::new("Restart Praetorium for this to take effect.").size(size::FOOTNOTE).color(pal::WARN)).wrap());`
- L428 · VR mode · An opaque panel of fixed size that never hides, with larger text, to mirror into a headset (the user guide says how). — `changed |= g.switch(&mut o.vr, "VR mode", "An opaque panel of fixed size that never hides, with larger text, to mirror into a headset (the user guide says how).");`
- L429 · Alerts in XSOverlay · Important alerts also appear as XSOverlay notifications in your headset. They're sent only to XSOverlay on this computer (port 42069). — `changed |= g.switch(&mut o.xsoverlay, "Alerts in XSOverlay", "Important alerts also appear as XSOverlay notifications in your headset. They're sent only to XSOverlay on…`
- L432 · The game hides every overlay in exclusive fullscreen: set Options › Graphics › Display to Borderless or Windowed. — `footnote(ui, "The game hides every overlay in exclusive fullscreen: set Options › Graphics › Display to Borderless or Windowed.");`
