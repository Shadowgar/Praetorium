# Navigation source items

These spans pin the alpha.14 interface at `fe76f6efac9a2bb06d1cc9a853518498a0929fdc`. Entries list literal labels, choices, messages and selected binding expressions. A source line with a formatter or generated row includes its underlying data, conditions, default state and available actions. The linked full span governs each item and captures dynamic values and branches that do not have a literal label. Short excerpts omit source formatting.

For each item, apply the destination row in the [mandatory UI parity register](../UI_PARITY_REGISTER.md). The same-page region and checks in that row apply to each linked span. Preserve original trigger/visibility and keyboard/pointer access. Runtime parity evidence is pending DESIGN-02.

## Planner choices, forms, carrier administration, route status and itinerary

[pages/navigation.rs, lines 1–1666](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/navigation.rs#L1-L1666)

### carrier

[Source lines 82–89](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/navigation.rs#L82-L89)

- L84 · Carrier
- L85 · Squadron carrier

### advance_for

[Source lines 94–247](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/navigation.rs#L94-L247)

- L137 · Fleet Carrier Administration

### new

[Source lines 285–296](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/navigation.rs#L285-L296)

- L287 · carrier · route-carrier
- L288 · exact
- L289 · neutron
- L292 · route-carrier

### overcharges

[Source lines 407–411](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/navigation.rs#L407-L411)

- L408 · FrameShiftDrive

### algorithm_label

[Source lines 416–425](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/navigation.rs#L416-L425)

- L418 · Optimistic (fastest)
- L419 · Pessimistic
- L420 · Neutron-guided
- L421 · Least fuel
- L422 · Least fuel, fewer jumps

### class_fuel_evidence

[Source lines 470–490](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/navigation.rs#L470-L490)

- L475 · TTS · AeBe · SupermassiveBlackHole
- L476 · WNC · DAB · DAO · DAZ · DAV
- L477 · DBZ · DBV · DOV · DCV
- L478 · CHd

### show

[Source lines 527–550](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/navigation.rs#L527-L550)

- L544 · navigation

### page

[Source lines 551–615](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/navigation.rs#L551-L615)

- L554 · `let ship = gs.fleet.current().map(|s| s.type_name.clone()).filter(|n| !n.is_empty());`
- L556 · Every jump for your {s}: its FSD, fuel and cargo, where to scoop. Best for most trips.
- L557 · Every jump for your ship: its FSD, fuel and cargo, where to scoop. Best for most trips.
- L559 · `let options = [`
- L560 · In-game route · The route plotted in the game's galaxy map, or a tour you follow.
- L561 · Exact plotter
- L562 · Neutron · Long trips: hops between neutron stars to boost your jump range. Needs only the range; fuel isn't planned.
- L563 · Fleet carrier · Where your carrier is and a route to it, its jumps and tritium, the nearest carrier administration.
- L565 · `if let Some(p) = widgets::choices(ui, st.planner, &options, 190.0) {`
- L572 · Looking for something to scan? Plan a tour in — `ui.label(RichText::new("Looking for something to scan? Plan a tour in").size(size::FOOTNOTE).color(pal::DIM));`
- L573 · Exploration › Find valuable bodies — `if ui.link(RichText::new("Exploration › Find valuable bodies").size(size::FOOTNOTE)).clicked() {`
- L576 · `ui.label(RichText::new("or").size(size::FOOTNOTE).color(pal::DIM));`
- L577 · Exobiology › Find planets — `if ui.link(RichText::new("Exobiology › Find planets").size(size::FOOTNOTE)).clicked() {`
- L580 · and it shows up here. — `ui.label(RichText::new("and it shows up here.").size(size::FOOTNOTE).color(pal::DIM));`
- L596 · `if let Some(kind) = timed.filter(|k| gs.carrier_of(*k).active(now)) {`
- L607 · {} Back to the in-game route — `if st.planned.is_some() && widgets::button(ui, &format!("{} Back to the in-game route", icon::ARROW_U_UP_LEFT)).clicked() {`
- L612 · `route_view(ui, gs, st);`

### next_system_clipboard

[Source lines 616–629](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/navigation.rs#L616-L629)

- L618 · Next-system clipboard actions are unavailable in isolated mode. — `ui.label("Next-system clipboard actions are unavailable in isolated mode.");`
- L621 · Copy the next system to the clipboard after every jump
- L623 · {} Copy {} — `&& widgets::button(ui, &format!("{} Copy {}", icon::COPY, next.system)).clicked()`
- L625 · `ui.ctx().copy_text(next.system.clone());`

### copy_route_system

[Source lines 630–639](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/navigation.rs#L630-L639)

- L633 · Clipboard copying is unavailable in isolated mode. — `ui.label(label).on_hover_text("Clipboard copying is unavailable in isolated mode.");`
- L634 · Click to copy — `} else if ui.link(label).on_hover_text("Click to copy").clicked() {`
- L635 · `ui.ctx().copy_text(system.to_string());`

### planner_form

[Source lines 640–823](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/navigation.rs#L640-L823)

- L653 · `let tank = gs.fleet.current().map(|s| s.fuel_main_capacity).filter(|t| *t > 0.0).unwrap_or(32.0);`
- L654 · Plan the carrier's jumps
- L655 · `card(ui, title, |ui| {`
- L662 · From · Where your carrier is — `field(ui, "From", &mut st.carrier_from, "Where your carrier is");`
- L663 · `ui.label(RichText::new(icon::ARROW_RIGHT).size(16.0).color(pal::DIM));`
- L664 · Destination system — `field(ui, "To", &mut st.carrier_to, "Destination system");`
- L666 · From · Where you are — `field(ui, "From", &mut st.from, "Where you are");`
- L667 · `ui.label(RichText::new(icon::ARROW_RIGHT).size(16.0).color(pal::DIM));`
- L668 · Destination system — `field(ui, "To", &mut st.to, "Destination system");`
- L672 · `let load = carrier.filter(|_| for_carrier).map(|kind| {`
- L687 · {} Plotting… · Plot route
- L690 · `ui.spinner();`
- L692 · Cancel plot — `cancel = widgets::button(ui, "Cancel plot").clicked();`
- L699 · Plans every jump for {n} from its loadout: FSD, mass, fuel and cargo, with scooping stops and neutron boosts. Very long trips can take Spansh a while: Neutron is quicker for those.
- L700 · Plans every jump from your ship's loadout, which the game writes to its journal when you fly the ship; it hasn't yet. Until then, use Neutron.
- L703 · Your ship's loadout isn't in the journal yet, so this route was planned here instead of with the exact plotter.
- L704 · {instead}Routes through neutron stars, whose jets supercharge the FSD for a much longer jump: the fewest jumps on long trips. Waypoints are a few jumps apart; the game's galaxy map plots th…
- L709 · Planned as a squadron carrier: 60,000 t capacity and 15,000 t mass, Spansh's figures.
- L710 · , as carrier management last showed them ({})
- L711 · Plans {}'s jumps with its tritium ({} t in the tank) and cargo ({} t){when}.{squadron}
- L713 · No carrier of yours in the journal: Spansh works out the tritium an empty fleet carrier needs.
- L719 · `ui.add(egui::Label::new(RichText::new(hint).size(size::FOOTNOTE).color(pal::DIM)).wrap());`
- L726 · Jump range · Starts at your ship's range. Spansh plans with 10 to 100 ly. — `bar.field("Jump range", "Starts at your ship's range. Spansh plans with 10 to 100 ly.", |ui| {`
- L729 · Efficiency · How far the route may stray to reach a neutron star: lower takes more detours for fewer jumps, higher keeps it straighter. — `bar.field("Efficiency", "How far the route may stray to reach a neutron star: lower takes more detours for fewer jumps, higher keeps it straighter.", |ui| {`
- L731 · %
- L734 · Neutron boost · How far a neutron star's jet boosts the next jump: ×4 for most drives, ×6 for the Mk II Supercharge Optimised frame shift drive (Spansh's Overcharge Supercharge). Follows the drive of the s… — `bar.field("Neutron boost", "How far a neutron star's jet boosts the next jump: ×4 for most drives, ×6 for the Mk II Supercharge Optimised frame shift drive (Spansh's Ove…`
- L735 · Normal ×4 · Overcharge ×6 — `widgets::segmented(ui, &mut st.overcharge, &[(false, "Normal ×4"), (true, "Overcharge ×6")]);`
- L743 · Routing · Spansh's routing strategy: Optimistic is usually fastest; Least fuel avoids scooping; Neutron-guided follows a neutron route. — `bar.field("Routing", "Spansh's routing strategy: Optimistic is usually fastest; Least fuel avoids scooping; Neutron-guided follows a neutron route.", |ui| {`
- L744 · exact-algo — `egui::ComboBox::from_id_salt("exact-algo").selected_text(algorithm_label(o.algorithm)).show_ui(ui, |ui| {`
- L746 · `ui.selectable_value(&mut o.algorithm, a, algorithm_label(a));`
- L750 · Neutron boosts · Supercharge the FSD at neutron stars on the way. — `bar.field("Neutron boosts", "Supercharge the FSD at neutron stars on the way.", |ui| widgets::switch(ui, &mut o.use_supercharge));`
- L751 · FSD injections · Use FSD injections (synthesis) for longer jumps. — `bar.field("FSD injections", "Use FSD injections (synthesis) for longer jumps.", |ui| widgets::switch(ui, &mut o.use_injections));`
- L752 · Skip secondary stars · Don't plan stops at a system's secondary stars, which can be far from where you arrive. — `bar.field("Skip secondary stars", "Don't plan stops at a system's secondary stars, which can be far from where you arrive.", |ui| widgets::switch(ui, &mut o.exclude_seco…`
- L753 · Refuel at every scoopable · Top up at every scoopable star, not only when the tank runs low. — `bar.field("Refuel at every scoopable", "Top up at every scoopable star, not only when the tank runs low.", |ui| widgets::switch(ui, &mut o.refuel_every_scoopable));`
- L754 · Already supercharged · Your FSD is supercharged now: you've just boosted at a neutron star. — `bar.field("Already supercharged", "Your FSD is supercharged now: you've just boosted at a neutron star.", |ui| widgets::switch(ui, &mut o.already_supercharged));`
- L755 · Fuel reserve · Fuel to keep in the tank, up to a full main tank. — `bar.field("Fuel reserve", "Fuel to keep in the tank, up to a full main tank.", |ui| {`
- L775 · The plotter returned no waypoints. Check your endpoints and plot again.
- L788 · `let load = carrier.filter(|_| for_carrier).map(|kind| {`
- L800 · The exact plotter needs your ship's loadout, which the game writes to its journal when you fly the ship. Until then, use Neutron.
- L802 · Enter a starting system and destination.
- L809 · Plot cancelled. Select Plot route to start again. — `widgets::footnote(ui, "Plot cancelled. Select Plot route to start again.");`
- L818 · Route data © Spansh (spansh.co.uk) — `ui.label(RichText::new("Route data © Spansh (spansh.co.uk)").size(size::CAPTION).color(pal::FAINT));`

### carrier_card

[Source lines 849–928](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/navigation.rs#L849-L928)

- L851 · Your carrier — `card_tinted(ui, icon::ANCHOR, "Your carrier", pal::INDIGO, |ui| {`
- L852 · No fleet carrier in your journal — `ui.label(RichText::new("No fleet carrier in your journal").font(display(size::TITLE3)).color(pal::TEXT));`
- L853 · Your carrier shows here once the game reports it: it does when you log in, and when you open the carrier management screen. The planner below still works without one: Spansh works out the t… — `note(ui, "Your carrier shows here once the game reports it: it does when you log in, and when you open the carrier management screen. The planner below still works witho…`
- L859 · `card_tinted(ui, icon::ANCHOR, kind.label(), pal::INDIGO, |ui| {`
- L861 · `ui.label(RichText::new(crate::pages::carrier::carrier_name(kind, c)).font(display(size::HEADLINE)).color(pal::TEXT));`
- L863 · `ui.label(RichText::new(&c.callsign).color(pal::DIM));`
- L867 · Where it is isn't in your journal yet: the game reports it when you log in, and after the carrier jumps. — `note(ui, "Where it is isn't in your journal yet: the game reports it when you log in, and after the carrier jumps.");`
- L871 · `ui.label(RichText::new(icon::MAP_PIN).size(20.0).color(pal::INDIGO));`
- L872 · Click to copy — `if ui.link(RichText::new(&sys).font(display(size::TITLE)).color(pal::TEXT)).on_hover_text("Click to copy").clicked() {`
- L873 · `ui.ctx().copy_text(sys.clone());`
- L878 · Last confirmed position, {}.
- L879 · Other members may have moved it since: its place updates when the game next reports it.
- L881 · You're in {sys} too.{known}{squadron}
- L882 · {d:.1} ly from you (you're in {}).{known}{squadron}
- L883 · You're in {}.{known}{squadron}
- L885 · `note(ui, &whereabouts);`
- L887 · `ui.add(egui::Label::new(RichText::new(line).size(size::FOOTNOTE).color(colr)).wrap());`
- L891 · `let leaving = c.pending_jump.as_ref().map(|p| p.system.clone()).filter(|s| !s.eq_ignore_ascii_case(&sys));`
- L895 · {} Route my ship here
- L896 · Plots a route from {} to {sys} for your ship: every jump with the exact plotter, or with Neutron while your ship's loadout isn't known. — `.on_hover_text(format!("Plots a route from {} to {sys} for your ship: every jump with the exact plotter, or with Neutron while your ship's loadout isn't known.", gs.loca…`
- L902 · {} Route to {next} · Scheduled destination. Carrier arrival is unconfirmed. — `&& widgets::button(ui, &format!("{} Route to {next}", icon::ARROW_FAT_RIGHT)).on_hover_text("Scheduled destination. Carrier arrival is unconfirmed.").clicked()`
- L906 · {} Copy · Copies {sys}, to paste into the galaxy map — `if widgets::button(ui, &format!("{} Copy", icon::COPY)).on_hover_text(format!("Copies {sys}, to paste into the galaxy map")).clicked() {`
- L907 · `ui.ctx().copy_text(sys.clone());`
- L915 · Tritium in the tank — `widgets::stat(ui, "Tritium in the tank", format!("{} t", c.fuel), pal::CYAN);`
- L916 · Cargo — `widgets::stat(ui, "Cargo", format!("{} t", c.space.cargo), pal::TEXT);`
- L918 · Jump range now — `widgets::stat(ui, "Jump range now", format!("{:.0} ly", c.jump_range_curr), pal::TEXT);`
- L922 · From carrier management, {}. — `note(ui, &format!("From carrier management, {}.", widgets::ago(c.stats_updated)));`

### admin_card

[Source lines 929–1033](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/navigation.rs#L929-L1033)

- L930 · `let carrier = kind.map(|k| gs.carrier_of(k)).filter(|c| c.system.is_some());`
- L931 · `card_tinted(ui, icon::BUILDINGS, ADMIN, pal::TEAL, |ui| {`
- L933 · Near {}
- L934 · Near me — `widgets::segmented(ui, &mut st.admin.near, &[(Near::Carrier, label.as_str()), (Near::Me, "Near me")]);`
- L953 · `ui.spinner();`
- L954 · Asking Spansh for the stations nearest {reference}… — `ui.label(RichText::new(format!("Asking Spansh for the stations nearest {reference}…")).size(size::FOOTNOTE).color(pal::DIM));`
- L959 · {} Try Spansh again — `if !st.admin.job.busy() && widgets::button(ui, &format!("{} Try Spansh again", icon::ARROWS_CLOCKWISE)).clicked() {`
- L974 · `note(ui, match &list.offline {`
- L975 · Spansh couldn't be reached, and the local database knows no station with this service: it learns it from the Spansh galaxy import (Market › Database & feed).
- L976 · Spansh lists no station with this service.
- L996 · {} Route my ship there
- L997 · Plots a route to {} for your ship: every jump with the exact plotter, or with Neutron while your ship's loadout isn't known. — `.on_hover_text(format!("Plots a route to {} for your ship: every jump with the exact plotter, or with Neutron while your ship's loadout isn't known.", a.system))`
- L1004 · {} Plan the carrier's jumps there — `&& widgets::button(ui, &format!("{} Plan the carrier's jumps there", icon::ANCHOR))`
- L1005 · Plots the carrier's jumps to {} with its tritium and cargo. — `.on_hover_text(format!("Plots the carrier's jumps to {} with its tritium and cargo.", a.system))`
- L1010 · {} Copy · Copies {}, to paste into the galaxy map — `if widgets::button(ui, &format!("{} Copy", icon::COPY)).on_hover_text(format!("Copies {}, to paste into the galaxy map", a.system)).clicked() {`
- L1011 · `ui.ctx().copy_text(a.system.clone());`
- L1020 · Spansh couldn't be reached ({why}), so these come from the local database, which learns this service from the Spansh galaxy import: it may miss stations or be out of date.
- L1023 · The {} nearest of the {} stations Spansh lists with this service, by straight-line distance from {reference}. Spansh learns station services from players' game data, so a recent change may…
- L1029 · `note(ui, &source);`

### admin_row

[Source lines 1034–1070](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/navigation.rs#L1034-L1070)

- L1046 · · no large pad
- L1050 · {}{kind}{pad}

### find_admin

[Source lines 1071–1105](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/navigation.rs#L1071-L1105)

- L1085 · Spansh couldn't be reached ({why}), and the local database isn't open.
- L1088 · `let origin = place.pos.or_else(|| place.address.filter(|&a| a != 0)`
- L1090 · `.filter(|s| s.name.eq_ignore_ascii_case(&reference))`
- L1093 · Spansh couldn't be reached ({why}), and the local database doesn't know where {reference} is.
- L1096 · Spansh couldn't be reached ({why}), and the local database failed: {e}

### carrier_timer

[Source lines 1106–1138](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/navigation.rs#L1106-L1138)

- L1108 · `let route = st.planned.as_ref().filter(|p| p.follows_carrier(kind, c)).map(|p| p.remaining()).filter(|r| !r.is_empty());`
- L1109 · {} jump — `let title = format!("{} jump", kind.label());`
- L1112 · `card_tinted(ui, icon::TIMER, &title, pal::ACCENT, |ui| crate::pages::carrier::jump_timer(ui, kind, c));`
- L1116 · Carrier route — `card_tinted(ui, icon::PATH, "Carrier route", pal::BLUE, |ui| {`
- L1120 · Awaiting arrival confirmation · ETA ≈ {}
- L1121 · `ui.label(RichText::new(eta_label).font(display(size::TITLE)).color(pal::TEXT)).on_hover_text(`
- L1122 · An estimate, and a minimum: the countdown or cooldown running now, then a 15-minute countdown for each jump and a 5-minute cooldown between jumps (Frontier's figures). Busy servers set late…
- L1124 · to {} · {jumps} {} left · jump · jumps — `ui.add(egui::Label::new(RichText::new(format!("to {} · {jumps} {} left", route.last().map(|w| w.system.as_str()).unwrap_or("?"), if jumps == 1 { "jump" } else { "jumps"…`
- L1127 · Next leg — `ui.label(RichText::new("Next leg").color(pal::DIM));`
- L1130 · `if let Some(p) = c.pending_jump.as_ref().filter(|p| !p.system.eq_ignore_ascii_case(&next.system)) {`
- L1131 · {} The scheduled jump goes to {}, not the route's next stop. — `ui.add(egui::Label::new(RichText::new(format!("{} The scheduled jump goes to {}, not the route's next stop.", icon::WARNING, p.system)).size(size::FOOTNOTE).color(pal::W…`

### field

[Source lines 1139–1147](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/navigation.rs#L1139-L1147)

- L1139 · `fn field(ui: &mut Ui, label: &str, text: &mut String, hint: &str) {`
- L1142 · `ui.label(RichText::new(label).size(size::FOOTNOTE).color(pal::DIM));`
- L1143 · `ui.add(egui::TextEdit::singleline(text).hint_text(hint).desired_width(230.0).margin(egui::Margin::symmetric(10, 6)));`

### count

[Source lines 1148–1153](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/navigation.rs#L1148-L1153)

- L1149 · 1 {word} · {n} {word}s

### neutron_summary

[Source lines 1154–1159](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/navigation.rs#L1154-L1159)

- L1155 · at ×{boost}
- L1156 · waypoint · jump · neutron boost

### note

[Source lines 1160–1165](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/navigation.rs#L1160-L1165)

- L1160 · `fn note(ui: &mut Ui, text: &str) {`
- L1161 · `ui.add(egui::Label::new(RichText::new(text).size(size::FOOTNOTE).color(pal::DIM)).wrap());`

### make_request

[Source lines 1194–1271](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/navigation.rs#L1194-L1271)

- L1209 · Neutron
- L1217 · Ship profile: {e:?}
- L1230 · {} · {:.0} ly · {} · {} · {:.1} t fuel
- L1231 · jump
- L1233 · refuel
- L1234 · neutron boost
- L1237 · Exact
- L1250 · Squadron carrier · Carrier
- L1262 · {} · {:.0} ly · {} t tritium · carrier jump

### route_view

[Source lines 1272–1666](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/navigation.rs#L1272-L1666)

- L1272 · `fn route_view(ui: &mut Ui, gs: &GameState, st: &NavUi) {`
- L1276 · `badge(ui, p.kind, pal::CYAN);`
- L1277 · `ui.label(RichText::new(&p.summary).font(display(size::HEADLINE)));`
- L1279 · {} Open on Spansh — `ui.hyperlink_to(format!("{} Open on Spansh", icon::ARROW_SQUARE_OUT), &p.web_url);`
- L1285 · Route complete · You've reached every stop. Plot a route in the galaxy map and it shows here, or plan another one above. — `empty(ui, icon::FLAG_CHECKERED, "Route complete", "You've reached every stop. Plot a route in the galaxy map and it shows here, or plan another one above.");`
- L1288 · {} Tour complete, showing the route plotted in the game. — `ui.add(egui::Label::new(RichText::new(format!("{} Tour complete, showing the route plotted in the game.", icon::FLAG_CHECKERED)).size(size::FOOTNOTE).color(pal::DIM)).wr…`
- L1294 · In-game — `badge(ui, "In-game", pal::CYAN);`
- L1295 · The route plotted in the game's galaxy map — `ui.label(RichText::new("The route plotted in the game's galaxy map").font(display(size::HEADLINE)));`
- L1297 · It follows the game: plot or clear a route there and this changes with it. — `ui.add(egui::Label::new(RichText::new("It follows the game: plot or clear a route there and this changes with it.").size(size::FOOTNOTE).color(pal::DIM)).wrap());`
- L1302 · This shows the route plotted in the game's galaxy map, and nothing is plotted there now. Plot one in the galaxy map and it appears here at once, or let a planner above plan one.
- L1303 · Plot one above, or in the game's galaxy map: either shows here.
- L1305 · No route plotted — `empty(ui, icon::NAVIGATION_ARROW, "No route plotted", hint);`
- L1318 · `let neutrons = route.iter().filter(|w| w.neutron).count();`
- L1321 · `ui.add(egui::Label::new(RichText::new(text).font(display(size::TITLE3)).color(color)).wrap());`
- L1324 · `ui.add(egui::Label::new(RichText::new(text).size(size::FOOTNOTE).color(color)).wrap());`
- L1328 · Destination — `card_tinted(ui, icon::FLAG_CHECKERED, "Destination", pal::TEAL, |ui| {`
- L1333 · Remaining — `card_tinted(ui, icon::PATH, "Remaining", pal::BLUE, |ui| {`
- L1335 · {total:.0} ly
- L1337 · {total:.0} ly in known legs
- L1338 · Total distance unknown — `note(ui, "Total distance unknown".into(), pal::DIM);`
- L1340 · Distance unknown
- L1342 · waypoint · jump — `note(ui, format!("{} · {}", count(route.len() as u64, "waypoint"), count(u64::from(jumps), "jump")), pal::DIM);`
- L1346 · Fuel stars — `card_tinted(ui, icon::GAS_PUMP, "Fuel stars", pal::GOOD, |ui| {`
- L1348 · Scoopable stars unconfirmed
- L1350 · {} confirmed scoopable
- L1353 · {} confirmed non-scoopable · {} unknown — `note(ui, format!("{} confirmed non-scoopable · {} unknown", fuel.non_scoopable, fuel.unknown), pal::DIM);`
- L1355 · Fuel evidence is incomplete — `note(ui, "Fuel evidence is incomplete".into(), pal::WARN);`
- L1359 · {} {worst} confirmed non-scoopable in a row — `note(ui, format!("{} {worst} confirmed non-scoopable in a row", icon::WARNING), pal::WARN);`
- L1364 · Neutron stars — `card_tinted(ui, icon::LIGHTNING, "Neutron stars", pal::CYAN, |ui| {`
- L1365 · {neutrons} on route
- L1371 · route
- L1376 · `.column(Column::exact(44.0))`
- L1377 · `.column(Column::initial(250.0).at_least(140.0).clip(true))`
- L1378 · `.column(Column::initial(210.0).at_least(120.0).clip(true))`
- L1379 · `.column(Column::initial(125.0).at_least(90.0).clip(true))`
- L1380 · `.column(Column::initial(70.0))`
- L1381 · `.column(Column::initial(90.0))`
- L1382 · `.column(Column::remainder().at_least(120.0).clip(true))`
- L1383 · `.header(30.0, |mut h| {`
- L1384 · System · Star · Fuel · Jumps · Distance · Notes
- L1385 · `h.col(|ui| th(ui, t));`
- L1393 · `row.col(|ui| {`
- L1394 · `ui.label(RichText::new((i + 1).to_string()).color(pal::FAINT));`
- L1396 · `row.col(|ui| {`
- L1399 · `row.col(|ui| {`
- L1403 · `ui.label(RichText::new(star_description(c)).color(col));`
- L1405 · Class unknown — `ui.label(RichText::new("Class unknown").color(pal::DIM));`
- L1408 · neutron — `badge(ui, "neutron", pal::CYAN);`
- L1411 · refuel — `badge(ui, "refuel", pal::GOOD);`
- L1415 · `row.col(|ui| {`
- L1417 · Scoopable
- L1418 · Non-scoopable
- L1419 · Fuel unknown
- L1421 · `ui.label(RichText::new(text).color(color));`
- L1423 · `row.col(|ui| {`
- L1424 · `ui.label(RichText::new(w.jumps.max(1).to_string()).color(pal::DIM));`
- L1426 · `row.col(|ui| {`
- L1427 · Unknown
- L1428 · `ui.label(RichText::new(distance).color(pal::DIM));`
- L1430 · `row.col(|ui| {`
- L1432 · `if let Some(v) = w.value.filter(|v| *v > 0) {`
- L1433 · `ui.label(RichText::new(short_credits(v as i64)).color(pal::GOLD));`
- L1436 · `ui.add(egui::Label::new(RichText::new(&w.note).size(size::FOOTNOTE).color(pal::DIM)).truncate());`

## Route navigation and activity handoffs

[app.rs, lines 1033–1089](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/app.rs#L1033-L1089)
