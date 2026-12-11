# Combat source items

These spans pin the alpha.14 interface at `fe76f6efac9a2bb06d1cc9a853518498a0929fdc`. Entries list literal labels, choices, messages and selected binding expressions. A source line with a formatter or generated row includes its underlying data, conditions, default state and available actions. The linked full span governs each item and captures dynamic values and branches that do not have a literal label. Short excerpts omit source formatting.

For each item, apply the destination row in the [mandatory UI parity register](../UI_PARITY_REGISTER.md). The same-page region and checks in that row apply to each linked span. Preserve original trigger/visibility and keyboard/pointer access. Runtime parity evidence is pending DESIGN-02.

## Fights and filters, here/conflict detail and legal guide

[pages/combat.rs, lines 1–949](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/combat.rs#L1-L949)

### words

[Source lines 67–85](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/combat.rs#L67-L85)

- L69 · the last 24 hours
- L70 · the last 3 days
- L71 · the last 7 days

### id

[Source lines 86–89](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/combat.rs#L86-L89)

- L87 · combat-prefs

### new

[Source lines 121–134](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/combat.rs#L121-L134)

- L122 · guide

### show

[Source lines 135–149](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/combat.rs#L135-L149)

- L137 · Fights near you · How to fight legally — `if let Some(t) = widgets::tabs(ui, st.tab, &[(Tab::Fights, "Fights near you"), (Tab::Guide, "How to fight legally")]) {`

### fights

[Source lines 150–210](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/combat.rs#L150-L210)

- L153 · `footnote(ui, feed.label());`
- L163 · The galaxy database isn't open · Wars are looked up in Praetorium's galaxy database, which couldn't be opened. Market › Database says why. — `empty(ui, icon::DATABASE, "The galaxy database isn't open", "Wars are looked up in Praetorium's galaxy database, which couldn't be opened. Market › Database says why.");`
- L171 · Retry search — `let retry = failed && widgets::button(ui, "Retry search").clicked();`
- L180 · `.filter(|s| s.name.eq_ignore_ascii_case(&system))`
- L183 · Praetorium doesn't know where {system} is yet.
- L193 · Where are you? · Praetorium finds the fights nearest to you once the game says where you are: start the game, or jump once. — `None if gs.location.system.is_empty() => empty(ui, icon::CROSSHAIR, "Where are you?", "Praetorium finds the fights nearest to you once the game says where you are: start…`
- L196 · `ui.spinner();`
- L197 · Looking for wars near you… — `ui.label(RichText::new("Looking for wars near you…").color(pal::DIM));`
- L200 · Couldn't look for wars — `Some(Err(e)) => empty(ui, icon::WARNING, "Couldn't look for wars", e),`

### filters

[Source lines 211–225](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/combat.rs#L211-L225)

- L214 · Within — `ui.label(RichText::new("Within").color(pal::DIM));`
- L215 · Anywhere — `widgets::segmented(ui, &mut prefs.range, &[(Range::Ly25, "25 ly"), (Range::Ly50, "50 ly"), (Range::Ly100, "100 ly"), (Range::Ly250, "250 ly"), (Range::Anywhere, "Anywher…`
- L217 · Reported in — `ui.label(RichText::new("Reported in").color(pal::DIM));`
- L218 · 3 days · 7 days — `widgets::segmented(ui, &mut prefs.fresh, &[(Fresh::Day, "24 h"), (Fresh::ThreeDays, "3 days"), (Fresh::Week, "7 days")]);`
- L220 · Elections
- L221 · Elections have no conflict zones: they're won with missions, trade and other peaceful work for a faction. Off, the list shows only wars and civil wars, the fights. — `.on_hover_text("Elections have no conflict zones: they're won with missions, trade and other peaceful work for a faction. Off, the list shows only wars and civil wars, t…`

### list

[Source lines 226–292](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/combat.rs#L226-L292)

- L230 · `let hits: Vec<&ConflictHit> = scan.hits.iter().filter(|h| h.system_id64 != gs.location.system_address || h.updated_unix > journal).collect();`
- L233 · within {ly:.0} ly
- L234 · anywhere
- L237 · other
- L238 · No{other} wars, civil wars or elections · No{other} wars or civil wars
- L243 · No{other} populated system {within} has been reported in {}. Try looking further or allowing older reports.
- L248 · None of the{other} {} populated systems reported {within} in {} has {}. Look further, or allow older reports: a war lasts days, so a report from yesterday is still worth a look.
- L251 · a war or an election · a war
- L254 · {what} reported {within} — `empty(ui, icon::CROSSHAIR, &format!("{what} reported {within}"), &hint);`
- L261 · conflict · conflicts · fight · fights
- L265 · The {} nearest of {} {many} {within}
- L267 · {} {} in {} {} {within}, nearest first · system · systems
- L269 · `section(ui, &title);`
- L289 · `footnote(ui, &note);`

### kind_tip

[Source lines 293–301](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/combat.rs#L293-L301)

- L295 · Two factions fight over the system's assets (at least one of them came from another system), in conflict zones in space and at settlements.
- L296 · Two of the system's own factions fight over its assets, in conflict zones in space and at settlements.
- L297 · No fighting and no conflict zones: an election is won with missions, trade, exploration data and other peaceful work.

### status_badge

[Source lines 311–326](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/combat.rs#L311-L326)

- L311 · `fn status_badge(status: ConflictStatus) -> (&'static str, Color32, &'static str) {`
- L313 · Active · Being fought now: each day goes to the side that did more for itself.
- L315 · Pending
- L317 · Declared, not started: the fighting begins after a short wait. Frontier doesn't say how long; players report one to three days.
- L319 · Ended · Over: the factions are recovering from it, and its conflict zones are gone.
- L324 · A conflict lasts up to seven days. Each day goes to the side that did more for itself (conflict zones won, bonds, missions), and it ends early once the other side can no longer catch up: us…

### fight_card

[Source lines 327–379](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/combat.rs#L327-L379)

- L333 · `badge(ui, hit.kind.label(), kind_color(hit.kind)).on_hover_text(kind_tip(hit.kind));`
- L334 · `let (text, color, tip) = status_badge(hit.status);`
- L335 · `badge(ui, text, color).on_hover_text(tip);`
- L338 · You're here — `ui.label(RichText::new("You're here").font(display(size::CALLOUT)).color(pal::ACCENT));`
- L340 · `ui.label(RichText::new(format!("{:.1} ly", hit.distance_ly)).font(display(size::CALLOUT)).color(pal::TEXT));`
- L347 · `ui.label(RichText::new(&hit.system).font(display(size::TITLE3)).color(pal::TEXT));`
- L348 · Copy the system's name
- L349 · `ui.ctx().copy_text(hit.system.clone());`
- L358 · Low · Medium · High · {s} Security
- L363 · as of your arrival, {when} · reported {when}
- L364 · `ui.label(RichText::new(about.join(" · ")).size(size::FOOTNOTE).color(pal::DIM));`
- L370 · {} Plot route · Plan the route on the Navigation page — `if primary_button(ui, &format!("{} Plot route", icon::NAVIGATION_ARROW)).on_hover_text("Plan the route on the Navigation page").clicked() {`

### sides

[Source lines 380–414](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/combat.rs#L380-L414)

- L384 · Factions not reported
- L385 · {one} (the other side wasn't reported)
- L387 · {} (who fights whom wasn't reported)
- L389 · `ui.add(egui::Label::new(RichText::new(who).size(size::BODY).color(pal::TEXT)).wrap());`
- L390 · Score not reported — `ui.label(RichText::new("Score not reported").size(size::FOOTNOTE).color(pal::FAINT)).on_hover_text(`

### side

[Source lines 415–439](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/combat.rs#L415-L439)

- L429 · {won} {} won. {DAYS_TIP} · day · days — `resp.on_hover_text(format!("{won} {} won. {DAYS_TIP}", if won == 1 { "day" } else { "days" }));`
- L430 · `ui.add(egui::Label::new(RichText::new(&s.faction).size(size::BODY).color(pal::TEXT)).truncate()).on_hover_text(faction_tip(s));`
- L435 · stands to lose {stake} — `ui.add(egui::Label::new(RichText::new(format!("stands to lose {stake}")).size(size::FOOTNOTE).color(pal::DIM)).truncate());`

### faction_tip

[Source lines 440–456](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/combat.rs#L440-L456)

- L447 · {:.1} % influence
- L450 · {w} {} won · day · days

### here

[Source lines 457–567](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/combat.rs#L457-L567)

- L472 · `stake: Some(nexus_data::names::clean_station_name(&s.stake)).filter(|x| !x.is_empty()),`
- L475 · `allegiance: f.map(|f| f.allegiance.clone()).filter(|a| !a.is_empty()),`
- L476 · `government: f.map(|f| f.government.clone()).filter(|g| !g.is_empty()),`
- L489 · `government: Some(info.government.clone()).filter(|g| !g.is_empty()),`
- L492 · `allegiance: Some(info.allegiance.clone()).filter(|a| !a.is_empty()),`
- L505 · Clean
- L511 · {} is at war
- L513 · War is coming to {}
- L515 · Criminal government in {}
- L517 · Here: {}
- L519 · `card_tinted(ui, glyph, &title, tint, |ui| {`
- L520 · Clean — `if let Some(l) = gs.legal_state.as_deref().filter(|l| *l != "Clean") {`
- L525 · `ui.add(egui::Label::new(RichText::new(CRIMINAL_HERE).size(size::CALLOUT).color(pal::TEXT)).wrap());`
- L531 · Seen in your scans here: — `ui.label(RichText::new("Seen in your scans here:").size(size::CALLOUT).color(pal::DIM));`
- L533 · `badge(ui, label, pal::ACCENT);`
- L543 · No fighting here now: see below.
- L548 · `ui.add(egui::Label::new(RichText::new(text).size(size::CALLOUT).color(color)).wrap());`

### criminal_government

[Source lines 568–575](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/combat.rs#L568-L575)

- L569 · Criminal · Anarchy
- L572 · Criminal factions enforce their own laws with fines, bounties and enforcers. Older reports can call this government Anarchy.

### combat_signals

[Source lines 576–599](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/combat.rs#L576-L599)

- L584 · `for s in sys.signals.iter().filter(|s| s.ts >= since) {`

### combat_site

[Source lines 600–610](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/combat.rs#L600-L610)

- L603 · Combat · Conflict zone
- L604 · ResourceExtraction · Extraction site
- L605 · NavBeacon · Nav beacon

### site_named

[Source lines 611–644](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/combat.rs#L611-L644)

- L613 · warzone_powerplay · power conflict zone
- L614 · Powerplay conflict zone
- L616 · warzone_tg · ax conflict zone
- L617 · AX conflict zone
- L619 · warzone · conflict zone
- L620 · high · (high) · med · (medium) · low · (low)
- L621 · Conflict zone{intensity}
- L623 · resource extraction · scenario14_ · scenario77_ · scenario78_ · scenario79_
- L624 · hazardous · scenario79_
- L625 · (hazardous)
- L626 · [high] · scenario78_
- L627 · (high)
- L628 · [low] · scenario77_
- L629 · (low)
- L633 · Extraction site{grade}
- L635 · compromised · scenario80_
- L636 · Compromised nav beacon
- L638 · nav beacon · scenario42_
- L639 · Nav beacon

### legal_state_label

[Source lines 645–652](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/combat.rs#L645-L652)

- L647 · IllegalCargo · Illegal cargo
- L648 · PassengerWanted · Wanted passenger

### last_reported_legal_status

[Source lines 653–663](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/combat.rs#L653-L663)

- L655 · Last legal status reported by the game — `ui.label(RichText::new("Last legal status reported by the game").size(size::CALLOUT).color(pal::DIM));`
- L656 · Clean — `badge(ui, &legal_state_label(state), if state == "Clean" { pal::GOOD } else { pal::BAD });`
- L659 · `ui.label(RichText::new(meaning).size(size::CALLOUT).color(pal::DIM));`

### legal_state_meaning

[Source lines 664–818](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/combat.rs#L664-L818)

- L666 · Speeding · The game reported speeding near a station.
- L667 · IllegalCargo · The game reported illicit cargo.
- L668 · PassengerWanted · The game reported a wanted passenger.
- L686 · Check a target's legal status in the game. A completed basic targeted scan shows legal status. The game can also expose unconfirmed bounties before that scan.
- L687 · A criminal government can enforce laws. Un-Policed systems have no organized security response.
- L688 · Redeem bounty vouchers at any Administrative Contact. The contact for paying your own debt depends on its crime tier.
- L695 · Conflict zones
- L696 · Wars and civil wars are fought in them: Fights near you lists the nearest. Join a side, and the other side's ships are fair game.
- L698 · They show in your navigation panel while you're in supercruise within about 1,000 ls: Conflict Zone, at low, medium or high intensity. High intensity has the toughest ships, sometimes a cap…
- L699 · When you drop in, choose a side in the Comms panel. Don't fire before that: until you've joined, the ships there aren't legal targets.
- L700 · Once you've joined, nothing you destroy there adds notoriety. Keep off your own side's ships: they're allies, not targets.
- L701 · Combat bonds have their own redemption rules. Check the bond's issuing contact in the game.
- L702 · On foot: sign up at the Frontline Solutions desk in a port of that system (pick the settlement and the side, then ride the dropship), or land near the settlement and accept the prompt in th…
- L708 · Wanted ships
- L709 · Pirates gather at resource extraction sites and nav beacons. Check the target's legal status before engaging.
- L711 · Extraction sites come as low, normal, high and hazardous; the higher, the more ships. System security helps, except at hazardous sites and compromised nav beacons.
- L712 · The Kill Warrant Scanner was removed. Bounty vouchers are awarded on destruction even without a scan.
- L713 · Redeem bounty vouchers at any Administrative Contact in station or fleet carrier services. The issuing faction need not be present and there is no local redemption bonus.
- L719 · Criminal governments and security
- L720 · Inhabited systems formerly governed by Anarchy factions can be Criminal. Their factions issue fines and bounties and deploy enforcers.
- L722 · Low, Medium and High Criminal describe enforcer response. Low, Medium and High Security describe lawful policing. Un-Policed systems have no organized security response.
- L723 · A criminal system's government and security level do not establish your legal status there. Check the jurisdiction in the game.
- L729 · Thargoids
- L730 · Thargoids belong to no faction: each kill pays a combat bond.
- L732 · You need anti-xeno weapons and a ship built for it; ordinary weapons barely scratch them.
- L733 · The Thargoid war ended when the last Titan fell in December 3310 (2024). In 2025 Thargoids still held parts of the Pleiades, Witch Head, Coalsack and California nebulae.
- L739 · Powerplay
- L740 · The faction involved and the system's controlling Power both matter.
- L742 · A faction and a Power can treat the same crime differently. The crime system, faction presence, controlling Power and your pledge can affect where the debt applies.
- L743 · The PvP exception for opposing pledges applies in a system controlled by either player's Power.
- L749 · Combat missions
- L750 · Massacre and assassination missions name your targets. Read the details before you accept.
- L752 · Pirate massacre targets are Wanted, so killing them is legal. Massacre missions from several factions against the same target faction all count each kill: the Missions page counts the stack.
- L753 · Read the mission terms and the in-game target status. Law & Disorder suppresses crimes for lawful massacre and assassination missions.
- L754 · Massacre missions for a side in a war are done in that war's conflict zones.
- L760 · Operations
- L761 · Squad fights for up to four, started from your ship's panel while docked: Mercenary or Powerplay operations.
- L763 · Your bounties, fines and bonds are set aside before you go in, and nothing you do there adds notoriety.
- L764 · They pay credits, materials and Merc Coins, and in Powerplay mode merits for pledged commanders.
- L770 · Pick an active war in Fights near you and press Plot route; low intensity zones are the place to start.
- L771 · In the system, open the navigation panel in supercruise and drop into a Conflict Zone.
- L772 · Choose a side in the Comms panel as soon as you arrive. Before each kill, check the target's faction: only the other side.
- L773 · Check the issuing contact for your combat bonds before you leave.
- L780 · Crime tiers and confirmation
- L781 · An unconfirmed bounty can bring a response immediately. Escaping without a confirming scan can clear it.
- L783 · Authority scans can confirm crimes. Death, offences in a no-fire zone and some offences against authorities can confirm them directly.
- L784 · Tier 0 is Clean. Tier 1 is fines. Tier 2 requires payment when scanned. Tier 3 requires surrender or leads to an attack. Tiers 4 and 5 trigger combat, with significant reinforcements at tie…
- L785 · Faction, Power and Pilots' Federation status can differ. Use your in-game cockpit and map to check each jurisdiction.
- L791 · Ship notoriety
- L792 · Confirmed crimes can add notoriety to the ship.
- L794 · Notoriety draws attention and increases scan risk. It decays while playing only with the squadron Crime Decay perk.
- L795 · A Record Cleaner can clean the ship for a fee. Check the game's HUD for your ship's reading.
- L801 · Paying criminal debt
- L802 · Interstellar Factors was removed. Administrative Contacts handle tiers 1–2 and tier 3 surrender leads to prison.
- L804 · Tier 3 surrender is available through authorities or an Administrative Contact. For tiers 4–5, use the Record Cleaner filter on the game's Galaxy Map. Only some Medium and High Criminal sys…
- L805 · A Pilots' Federation bounty is paid at prison release or at a Record Cleaner in a High Criminal system. Clearing a ship's notoriety is a separate service.
- L811 · Other players
- L812 · PvP crime normally creates an immediate Pilots' Federation bounty.
- L814 · Exceptions include the victim disabling crime reporting, an uninhabited system, and opposing pledges in a system controlled by either player's Power.

### bullets

[Source lines 819–828](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/combat.rs#L819-L828)

- L823 · `ui.label(RichText::new("•").size(size::CALLOUT).color(pal::FAINT));`
- L824 · `ui.add(egui::Label::new(RichText::new(*p).size(size::CALLOUT).color(color)).wrap());`

### topic

[Source lines 829–836](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/combat.rs#L829-L836)

- L830 · `card_tinted(ui, t.icon, t.title, t.tint, |ui| {`
- L831 · `ui.add(egui::Label::new(RichText::new(t.lead).font(display(size::BODY)).color(pal::TEXT)).wrap());`

### guide

[Source lines 837–949](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/combat.rs#L837-L949)

- L838 · Law & Disorder (4.5). The in-game cockpit and Galaxy Map show your current crime tiers, jurisdictions and ship notoriety. — `footnote(ui, "Law & Disorder (4.5). The in-game cockpit and Galaxy Map show your current crime tiers, jurisdictions and ship notoriety.");`
- L840 · The short version — `card_tinted(ui, icon::SHIELD_CHECK, "The short version", pal::GOOD, |ui| bullets(ui, SHORT, pal::TEXT));`
- L846 · Where you can fight — `section(ui, "Where you can fight");`
- L853 · Your first conflict zone — `section(ui, "Your first conflict zone");`
- L854 · `card(ui, "", |ui| {`
- L861 · `ui.add(egui::Label::new(RichText::new(*step).size(size::CALLOUT).color(pal::TEXT)).wrap());`
- L867 · Staying out of trouble — `section(ui, "Staying out of trouble");`
- L874 · `footnote(`
- L876 · As the game works in November 2026. Frontier doesn't document every detail: how long a war stays pending, and exactly which stations take a side's bonds, vary between reports, so the advice…
