# Carrier source items

These spans pin the alpha.14 interface at `fe76f6efac9a2bb06d1cc9a853518498a0929fdc`. Entries list literal labels, choices, messages and selected binding expressions. A source line with a formatter or generated row includes its underlying data, conditions, default state and available actions. The linked full span governs each item and captures dynamic values and branches that do not have a literal label. Short excerpts omit source formatting.

For each item, apply the destination row in the [mandatory UI parity register](../UI_PARITY_REGISTER.md). The same-page region and checks in that row apply to each linked span. Preserve original trigger/visibility and keyboard/pointer access. Runtime parity evidence is pending DESIGN-02.

## Personal and squadron carrier, timer, services, finance, cargo/orders and history

[pages/carrier.rs, lines 1–415](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/carrier.rs#L1-L415)

### Declarations and enclosing branches

[Source lines 1–19](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/carrier.rs#L1-L19)

- L11 · The departure time comes from the game's journal (CarrierJumpRequest) and already includes any wait for busy servers.\n\nThe 5-minute cooldown after a jump is from Frontier's patch notes wh…
- L14 · The journal records only the jumps you schedule, not other squadron members': the carrier's place updates when the game next reports it (CarrierLocation), or when you're aboard as it jumps.

### carrier_name

[Source lines 26–31](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/carrier.rs#L26-L31)

- L27 · `[&c.name, &c.callsign].into_iter().find(|s| !s.is_empty()).cloned().unwrap_or_else(|| kind.label().to_string())`

### carrier_switch

[Source lines 32–51](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/carrier.rs#L32-L51)

- L37 · `let labels: Vec<(CarrierKind, String)> = live`
- L41 · `let options: Vec<(CarrierKind, &str)> = labels.iter().map(|(k, l)| (*k, l.as_str())).collect();`
- L43 · `let changed = crate::widgets::segmented(ui, &mut shown, &options);`

### jump_timer

[Source lines 52–115](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/carrier.rs#L52-L115)

- L56 · READY — `badge(ui, "READY", pal::GOOD);`
- L57 · No jump you scheduled · No jump scheduled — `ui.label(RichText::new(if squadron { "No jump you scheduled" } else { "No jump scheduled" }).font(display(size::TITLE)).color(pal::TEXT));`
- L59 · `note(ui, SQUADRON_JUMPS);`
- L61 · Schedule a jump in the carrier management screen: the countdown, and the cooldown after the jump, show here. — `note(ui, "Schedule a jump in the carrier management screen: the countdown, and the cooldown after the jump, show here.");`
- L72 · LOCKDOWN · JUMP COUNTDOWN
- L73 · `badge(ui, phase, colr);`
- L74 · Scheduled
- L75 · `ui.label(RichText::new(big).font(display(size::TITLE)).color(colr)).on_hover_text(TIMING_SOURCES);`
- L79 · Departs {} · can be cancelled until about {}
- L82 · Departs {} · too late to cancel · lockdown from about {}
- L84 · Departs {} · pre-flight lockdown: pads closed, services stopped
- L85 · The journal didn't give a departure time.
- L87 · `note(ui, &detail);`
- L89 · You scheduled this jump: it's in your journal. — `note(ui, "You scheduled this jump: it's in your journal.");`
- L93 · `bar(ui, (now.0 - p.requested.0) as f32 / total, colr, 6.0, None);`
- L97 · ARRIVAL UNCONFIRMED — `badge(ui, "ARRIVAL UNCONFIRMED", pal::WARN);`
- L99 · Scheduled departure was {}. Waiting for a matching journal observation. — `note(ui, &format!("Scheduled departure was {}. Waiting for a matching journal observation.", local(*departs)));`
- L101 · Earliest estimated cooldown end {} — `note(ui, &format!("Earliest estimated cooldown end {}", local(*earliest_ready)));`
- L105 · ESTIMATED COOLDOWN — `badge(ui, "ESTIMATED COOLDOWN", pal::CYAN);`
- L107 · ≈ {big} — `ui.label(RichText::new(format!("≈ {big}")).font(display(size::TITLE)).color(pal::CYAN)).on_hover_text(TIMING_SOURCES);`
- L109 · Movement confirmed by the journal. Estimated cooldown ends at {}. — `note(ui, &format!("Movement confirmed by the journal. Estimated cooldown ends at {}.", local(*ready)));`
- L110 · `bar(ui, 1.0 - left.unwrap_or(0) as f32 / timing::COOLDOWN_SECS as f32, pal::CYAN, 6.0, None);`

### jump_timer_line

[Source lines 116–130](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/carrier.rs#L116-L130)

- L121 · {} Scheduled to {to} in {} (lockdown)
- L122 · {} Scheduled to {to} in {}
- L123 · {} Jump to {to} scheduled
- L125 · {} Arrival at {to} unconfirmed
- L126 · {} Confirmed in {at} · cooldown ≈ {}

### decommission_line

[Source lines 131–137](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/carrier.rs#L131-L137)

- L133 · {} Decommissioning: scrapped {} unless cancelled
- L134 · {} Decommission pending

### destination

[Source lines 138–147](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/carrier.rs#L138-L147)

- L139 · `let text = match body.filter(|b| !b.is_empty() && !b.eq_ignore_ascii_case(system)) {`
- L140 · {glyph} {system} · {b}
- L141 · {glyph} {system}
- L143 · Click to copy the system name — `if ui.link(RichText::new(text).color(pal::TEXT)).on_hover_text("Click to copy the system name").clicked() {`
- L144 · `ui.ctx().copy_text(system.to_string());`

### note

[Source lines 148–151](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/carrier.rs#L148-L151)

- L148 · `fn note(ui: &mut Ui, text: &str) {`
- L149 · `ui.add(egui::Label::new(RichText::new(text).size(size::FOOTNOTE).color(pal::DIM)).wrap());`

### local

[Source lines 152–155](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/carrier.rs#L152-L155)

- L153 · %H:%M:%S

### date

[Source lines 156–160](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/carrier.rs#L156-L160)

- L157 · %d %b %Y %H:%M

### scrapped

[Source lines 161–191](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/carrier.rs#L161-L191)

- L165 · Your fleet carrier {name}{callsign} was decommissioned on {when}, with a refund of {refund}.
- L167 · `empty(`
- L170 · Fleet carrier decommissioned
- L171 · {text} If your squadron has a carrier, it shows here once the game writes its data: open its carrier management screen.
- L175 · `ui.label(RichText::new(icon::INFO).color(pal::DIM));`
- L176 · `ui.add(egui::Label::new(RichText::new(text).size(size::FOOTNOTE).color(pal::DIM)).wrap());`

### show

[Source lines 192–217](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/carrier.rs#L192-L217)

- L201 · `empty(`
- L204 · No fleet carrier
- L205 · Carrier data appears when the game writes CarrierStats: open the carrier management screen. That goes for your squadron's carrier too.

### carrier_view

[Source lines 218–415](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/carrier.rs#L218-L415)

- L224 · `card(ui, kind.label(), |ui| {`
- L225 · `ui.label(RichText::new(carrier_name(kind, c)).font(display(24.0)));`
- L227 · `ui.label(RichText::new(&c.callsign).font(display(16.0)).color(pal::ACCENT));`
- L230 · {} Last confirmed system · {} · Unknown — `ui.label(RichText::new(format!("{} Last confirmed system · {}", icon::MAP_PIN, c.system.as_deref().unwrap_or("Unknown"))).color(pal::TEXT));`
- L232 · `if let Some(sq) = gs.cmdr.squadron.as_ref().filter(|_| squadron) {`
- L233 · `badge(ui, &sq.name, pal::PURPLE);`
- L236 · Docking: {} — `badge(ui, &format!("Docking: {}", c.docking_access), pal::CYAN);`
- L239 · Notorious allowed — `badge(ui, "Notorious allowed", pal::WARN);`
- L242 · DECOMMISSIONING — `badge(ui, "DECOMMISSIONING", pal::BAD);`
- L246 · Scrapped on {} unless the decommission is cancelled first · refund {} — `Some(d) => note(ui, &format!("Scrapped on {} unless the decommission is cancelled first · refund {}", date(d.scrap_time), short_credits(d.refund))),`
- L247 · Carrier management reported a decommission, but the journal didn't record when it completes. — `None if c.pending_decommission => note(ui, "Carrier management reported a decommission, but the journal didn't record when it completes."),`
- L252 · Changes other members make show the next time you open it.
- L253 · From carrier management, {}.{more} — `note(ui, &format!("From carrier management, {}.{more}", ago(c.stats_updated)));`
- L262 · {} Route my ship here
- L263 · Navigation plots a route from {} to {sys} for your ship: every jump with the exact plotter, or with Neutron while your ship's loadout isn't known. — `.on_hover_text(format!("Navigation plots a route from {} to {sys} for your ship: every jump with the exact plotter, or with Neutron while your ship's loadout isn't known…`
- L269 · {} Nearest carrier administration — `if crate::widgets::button(ui, &format!("{} Nearest carrier administration", icon::BUILDINGS))`
- L270 · Navigation › Fleet carrier lists the stations with Fleet Carrier Administration nearest the carrier or you, with a route there. — `.on_hover_text("Navigation › Fleet carrier lists the stations with Fleet Carrier Administration nearest the carrier or you, with a route there.")`
- L279 · Jump — `card(ui, "Jump", |ui| jump_timer(ui, kind, c));`
- L284 · `empty(`
- L287 · No carrier management data yet
- L288 · Tritium, finances, capacity and services come from CarrierStats, which the game writes when you open the carrier management screen.
- L294 · Tritium — `card(ui, "Tritium", |ui| {`
- L295 · `ui.label(RichText::new(format!("{} t", c.fuel)).font(display(24.0)).color(pal::CYAN));`
- L297 · `bar(ui, c.fuel as f32 / PERSONAL_TANK_T, pal::CYAN, 10.0, None);`
- L299 · Jump range {:.0} / {:.0} ly — `ui.label(RichText::new(format!("Jump range {:.0} / {:.0} ly", c.jump_range_curr, c.jump_range_max)).color(pal::DIM));`
- L301 · {} Plan jumps with this tritium and cargo — `.link(RichText::new(format!("{} Plan jumps with this tritium and cargo", icon::PATH)).size(size::FOOTNOTE))`
- L302 · Navigation › Fleet carrier plans the carrier's jumps (Spansh). — `.on_hover_text("Navigation › Fleet carrier plans the carrier's jumps (Spansh).")`
- L310 · Finance — `card(ui, "Finance", |ui| {`
- L311 · `ui.label(RichText::new(short_credits(c.finance.carrier_balance)).font(display(24.0)).color(pal::GOLD));`
- L312 · cfin
- L313 · Available — `kv(ui, "Available", short_credits(c.finance.available_balance));`
- L314 · Reserved — `kv(ui, "Reserved", short_credits(c.finance.reserve_balance));`
- L316 · Reserve % · {p:.0}% — `kv(ui, "Reserve %", format!("{p:.0}%"));`
- L325 · Capacity — `card(ui, "Capacity", |ui| {`
- L328 · cspace
- L330 · Cargo
- L331 · Reserved for orders
- L332 · Crew
- L333 · Ship packs
- L334 · Module packs
- L335 · Free
- L337 · `ui.label(RichText::new(label).color(pal::DIM));`
- L338 · `bar(ui, v as f32 / total, colr, 12.0, Some(&format!("{v} t")));`
- L345 · Crew & services — `card(ui, "Crew & services", |ui| {`
- L347 · No services recorded. — `ui.label(RichText::new("No services recorded.").color(pal::DIM));`
- L349 · ccrew
- L351 · `ui.label(nexus_data::names::split_camel(&m.crew_role));`
- L353 · inactive
- L355 · suspended
- L357 · active
- L359 · `badge(ui, t, colr);`
- L360 · `ui.label(RichText::new(m.crew_name.clone().unwrap_or_default()).color(pal::DIM));`
- L370 · Market orders — `card(ui, "Market orders", |ui| {`
- L372 · No orders you set. · No orders recorded. — `ui.label(RichText::new(if squadron { "No orders you set." } else { "No orders recorded." }).color(pal::DIM));`
- L374 · corders
- L376 · `ui.label(&o.commodity);`
- L378 · BUY {p} — `ui.label(RichText::new(format!("BUY {p}")).color(pal::GOOD));`
- L380 · SELL {s} — `ui.label(RichText::new(format!("SELL {s}")).color(pal::ACCENT));`
- L382 · `ui.label("");`
- L384 · `ui.label(RichText::new(o.price.map(|p| format!("{} Cr", nexus_data::names::group_digits(p))).unwrap_or_default()).color(pal::GOLD));`
- L389 · Only orders you set are in your journal; other members' aren't. — `note(ui, "Only orders you set are in your journal; other members' aren't.");`
- L392 · Orders as you set them. The journal doesn't record what other commanders buy or sell, so what's already filled doesn't show here. — `note(ui, "Orders as you set them. The journal doesn't record what other commanders buy or sell, so what's already filled doesn't show here.");`
- L397 · Verified jump history — `card(ui, "Verified jump history", |ui| {`
- L399 · No jumps recorded yet. — `ui.label(RichText::new("No jumps recorded yet.").color(pal::DIM));`
- L401 · cjumps
- L403 · %d %b %H:%M — `ui.label(RichText::new(j.ts.to_local_string("%d %b %H:%M")).color(pal::FAINT));`
- L404 · `ui.label(&j.system);`
- L409 · Jumps seen in your journal: ones you scheduled or rode along, and moves the game reported. — `note(ui, "Jumps seen in your journal: ones you scheduled or rode along, and moves the game reported.");`
