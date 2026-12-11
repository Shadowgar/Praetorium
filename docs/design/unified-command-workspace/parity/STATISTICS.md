# Statistics source items

These spans pin the alpha.14 interface at `fe76f6efac9a2bb06d1cc9a853518498a0929fdc`. Entries list literal labels, choices, messages and selected binding expressions. A source line with a formatter or generated row includes its underlying data, conditions, default state and available actions. The linked full span governs each item and captures dynamic values and branches that do not have a literal label. Short excerpts omit source formatting.

For each item, apply the destination row in the [mandatory UI parity register](../UI_PARITY_REGISTER.md). The same-page region and checks in that row apply to each linked span. Preserve original trigger/visibility and keyboard/pointer access. Runtime parity evidence is pending DESIGN-02.

## Career, Activity, Ships and All statistics

[pages/stats.rs, lines 1–1780](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/stats.rs#L1-L1780)

### Declarations and enclosing branches

[Source lines 1–29](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/stats.rs#L1-L29)

- L27 · Career · Activity · Ships · All statistics — `const TABS: [(u8, &str); 4] = [(CAREER, "Career"), (ACTIVITY, "Activity"), (SHIPS, "Ships"), (ALL, "All statistics")];`

### tab_id

[Source lines 30–34](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/stats.rs#L30-L34)

- L31 · stats-tab

### open_tab

[Source lines 35–45](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/stats.rs#L35-L45)

- L37 · career
- L38 · activity
- L39 · ships
- L40 · all

### show

[Source lines 46–66](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/stats.rs#L46-L66)

- L48 · `if let Some(t) = widgets::tabs(ui, tab, &TABS)`

### cached

[Source lines 67–80](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/stats.rs#L67-L80)

- L68 · stats-cache

### tile

[Source lines 81–91](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/stats.rs#L81-L91)

- L82 · `card_tinted(ui, glyph, caption, tint, |ui| {`
- L83 · `ui.add(egui::Label::new(RichText::new(value).font(display(size::TITLE)).color(value_colour)).truncate());`
- L85 · `ui.add(egui::Label::new(RichText::new(text).size(size::FOOTNOTE).color(*colour)).wrap());`

### fact

[Source lines 92–108](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/stats.rs#L92-L108)

- L99 · `ui.add(egui::Label::new(RichText::new(value).color(pal::TEXT)).truncate());`
- L102 · `ui.add(egui::Label::new(RichText::new(label).color(pal::DIM)).truncate());`

### headline

[Source lines 109–116](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/stats.rs#L109-L116)

- L110 · `ui.add(egui::Label::new(RichText::new(value).font(display(size::TITLE)).color(pal::TEXT)).truncate());`
- L112 · `ui.add(egui::Label::new(RichText::new(caption).size(size::FOOTNOTE).color(pal::DIM)).wrap());`

### rank

[Source lines 117–145](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/stats.rs#L117-L145)

- L120 · {} rank — `ui.label(RichText::new(format!("{} rank", kind.label())).size(size::FOOTNOTE).color(pal::DIM));`
- L122 · `ui.label(RichText::new(kind.name_of(r)).font(display(size::FOOTNOTE)).color(tint));`
- L127 · The highest rank there is — `bar(ui, 1.0, tint, 5.0, None).on_hover_text("The highest rank there is");`
- L131 · {p}% of the way to {next} — `Some(p) => bar(ui, p as f32 / 100.0, tint, 5.0, None).on_hover_text(format!("{p}% of the way to {next}")),`
- L132 · Promoted since the game last reported your progress: it does again when you next log in. — `None => bar(ui, 0.0, pal::FAINT, 5.0, None).on_hover_text("Promoted since the game last reported your progress: it does again when you next log in."),`

### share

[Source lines 146–152](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/stats.rs#L146-L152)

- L148 · <1% · {p:.0}%

### breakdown

[Source lines 153–187](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/stats.rs#L153-L187)

- L170 · `ui.add_sized([40.0, 18.0], egui::Label::new(RichText::new(share(amount, total)).size(size::FOOTNOTE).color(pal::DIM)));`
- L171 · `ui.label(RichText::new(short_credits(amount)).font(display(size::CALLOUT)).color(pal::TEXT));`
- L173 · `ui.add(egui::Label::new(RichText::new(label).color(pal::TEXT)).truncate());`
- L183 · {} more

### bars

[Source lines 188–208](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/stats.rs#L188-L208)

- L195 · `ui.add(egui::Label::new(RichText::new(label).size(size::FOOTNOTE).color(pal::DIM)).truncate());`
- L198 · `ui.add_sized([52.0, 18.0], egui::Label::new(RichText::new(value).size(size::FOOTNOTE).color(pal::TEXT)));`
- L201 · `bar(ui, *amount as f32 / max as f32, tint, 6.0, None);`

### compared

[Source lines 209–221](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/stats.rs#L209-L221)

- L214 · {} none in the period before
- L218 · {:.0}%
- L219 · {glyph} {pct} on the period before

### as_of

[Source lines 263–267](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/stats.rs#L263-L267)

- L265 · %d %b %Y, %H:%M

### career_tab

[Source lines 268–318](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/stats.rs#L268-L318)

- L270 · `widgets::empty(`
- L273 · No career figures yet
- L274 · The game writes your statistics each time you log in, and they show here: start Elite Dangerous and load your commander. The Activity tab already counts what your journals hold.
- L280 · Exploration · Time_Played
- L282 · Exploration · Total_Hyperspace_Jumps
- L283 · Exploration · Total_Hyperspace_Distance
- L288 · about {} an hour, by the game's totals
- L290 · Time in the game · Exploration · Time_Played
- L293 · Bank_Account · Current_Wealth
- L294 · Wealth · your credits and what you own, as the game counts it
- L297 · {} jumps · {:.1} ly a jump
- L298 · Distance jumped
- L301 · Exploration · Greatest_Distance_From_Start
- L302 · farthest {} from where you started
- L303 · Systems visited · Exploration · Systems_Visited
- L307 · From the game's statistics{}. Totals cover the categories reported in that snapshot. · , written when you last logged in ({when}) — `footnote(ui, &format!("From the game's statistics{}. Totals cover the categories reported in that snapshot.", if when.is_empty() { String::new() } else { format!(", writ…`
- L311 · Activities — `section(ui, "Activities");`
- L313 · Records and milestones — `section(ui, "Records and milestones");`
- L315 · records

### career_money

[Source lines 319–366](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/stats.rs#L319-L366)

- L320 · `let earned: Vec<Part> = c.earnings().into_iter().map(|(e, v)| Part { label: e.label().into(), amount: v, colour: earning_colour(e) }).collect();`
- L321 · `let spent: Vec<Part> = c.spending().into_iter().map(|(e, v)| Part { label: e.label().into(), amount: v, colour: expense_colour(e) }).collect();`
- L324 · Where your credits came from — `card_tinted(ui, icon::HAND_COINS, "Where your credits came from", pal::GOOD, |ui| {`
- L327 · This snapshot supplies no supported earnings figures. — `ui.label(RichText::new("This snapshot supplies no supported earnings figures.").color(pal::DIM));`
- L330 · earnings in the reported categories
- L333 · Coverage excludes mission rewards, ship and module sales, retained black-market history and unverified new smuggling totals. — `footnote(ui, "Coverage excludes mission rewards, ship and module sales, retained black-market history and unverified new smuggling totals.");`
- L337 · Where they went — `card_tinted(ui, icon::RECEIPT, "Where they went", pal::ACCENT, |ui| {`
- L340 · The game hasn't counted any spending yet. — `ui.label(RichText::new("The game hasn't counted any spending yet.").color(pal::DIM));`
- L343 · spent in your career, by the game's totals
- L346 · Fines aren't here (the game counts them received, not paid), nor your fleet carrier's upkeep. — `footnote(ui, "Fines aren't here (the game counts them received, not paid), nor your fleet carrier's upkeep.");`

### career_activities

[Source lines 377–580](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/stats.rs#L377-L580)

- L402 · Trade
- L404 · Trading · Market_Profits · profit from trade
- L405 · Trading · Resources_Traded
- L406 · Trading · Markets_Traded_With
- L407 · Trading · Highest_Single_Transaction
- L408 · Smuggling · Black_Markets_Profits
- L409 · Smuggling · Resources_Smuggled
- L412 · Combat
- L414 · Combat · Bounty_Hunting_Profit · Combat · Combat_Bond_Profits · Combat · Assassination_Profits
- L415 · earned from bounties, combat bonds and assassinations
- L416 · Bounties claimed · Combat · Bounties_Claimed · Combat · Bounty_Hunting_Profit
- L417 · Combat bonds · Combat · Combat_Bonds · Combat · Combat_Bond_Profits
- L418 · Assassinations · Combat · Assassinations · Combat · Assassination_Profits
- L419 · Combat · Highest_Single_Reward
- L420 · Combat · ConflictZone_Total · Combat · ConflictZone_Total_Wins
- L422 · Conflict zones won
- L424 · TG_ENCOUNTERS · TG_ENCOUNTER_KILLED
- L425 · TG_ENCOUNTERS · TG_SCOUT_COUNT
- L426 · Combat · Skimmers_Killed
- L427 · Combat · Settlement_Defended
- L428 · Combat · Settlement_Conquered
- L431 · Exploration
- L433 · Exploration · Exploration_Profits · earned from exploration data
- L434 · Exploration · Planets_Scanned_To_Level_3
- L435 · Exploration · Efficient_Scans
- L436 · Exploration · Highest_Payout
- L437 · Exploration · Fuel_Scooped
- L440 · Exobiology
- L442 · Exobiology · Organic_Data_Profits · earned from organic data
- L443 · Species logged first · Exobiology · First_Logged · Exobiology · First_Logged_Profits
- L444 · Exobiology · Organic_Data
- L445 · genera · Organic_Genus_Encountered · species · Organic_Species_Encountered · variants · Organic_Variant_Encountered
- L446 · Exobiology · Exobiology — `let found: Vec<String> = found.iter().filter(|(_, k)| get("Exobiology", k) > 0.0).map(|(w, k)| format!("{} {w}", n(get("Exobiology", k)))).collect();`
- L448 · Found
- L450 · Exobiology · Organic_Planets
- L453 · Mining
- L454 · Mining · Mining_Profits · profit from mining
- L455 · Mining · Quantity_Mined
- L458 · Passengers
- L459 · Passengers · Passengers_Missions_Delivered · passengers delivered
- L460 · Passengers · Passengers_Missions_Accepted
- L461 · Passengers · Passengers_Missions_Ejected
- L462 · Passengers · Passengers_Missions_Disgruntled
- L463 · Search and rescue hand-ins · Search_And_Rescue · SearchRescue_Count · Search_And_Rescue · SearchRescue_Profit
- L466 · `let items: Vec<(String, String, i64)> = kinds.iter().filter(|(_, d, _)| *d > 0).take(4).map(|(k, d, _)| (k.to_string(), group_digits(*d), *d)).collect();`
- L469 · Who you carried most — `ui.label(RichText::new("Who you carried most").size(size::FOOTNOTE).color(pal::DIM));`
- L475 · On foot
- L477 · Exploration · OnFoot_Distance_Travelled · walked
- L478 · Exploration · Planet_Footfalls
- L479 · Exploration · First_Footfalls
- L480 · Exploration · Settlements_Visited
- L481 · Combat bonds on foot · Combat · OnFoot_Combat_Bonds · Combat · OnFoot_Combat_Bonds_Profits
- L482 · Combat · OnFoot_Scavs_Killed
- L483 · Combat · Dropships_Taken
- L484 · Bank_Account · Suits_Owned · Bank_Account · Weapons_Owned
- L487 · Owned · suit · suits · hand weapon · hand weapons
- L489 · Exploration · Shuttle_Journeys
- L492 · Engineering
- L493 · Crafting · Recipes_Generated · engineering rolls
- L494 · Crafting · Count_Of_Used_Engineers
- L495 · Material_Trader_Stats · Trades_Completed · Material_Trader_Stats · Materials_Traded
- L497 · Material trades · {} · {} materials
- L499 · Mining · Materials_Collected
- L500 · Crafting · Suits_Upgraded
- L501 · Crafting · Weapons_Upgraded
- L502 · Crafting · Suit_Mods_Applied
- L503 · Crafting · Weapon_Mods_Applied
- L504 · Bank_Account · MercCoins_Total_Earned
- L507 · Grade {}
- L510 · Rolls by grade — `ui.label(RichText::new("Rolls by grade").size(size::FOOTNOTE).color(pal::DIM));`
- L516 · Fleet and crew
- L517 · Bank_Account · Owned_Ship_Count · ships owned
- L518 · Ships lost and bought back · Bank_Account · Insurance_Claims · Bank_Account · Spent_On_Insurance
- L519 · Crew · NpcCrew_TotalWages
- L520 · Crew · NpcCrew_Hired
- L521 · Crew · NpcCrew_Died
- L522 · Multicrew · Multicrew_Time_Total
- L523 · Multicrew · Multicrew_Credits_Total
- L526 · Fleet carrier
- L527 · FLEETCARRIER · FLEETCARRIER_DISTANCE_TRAVELLED · the carrier jumped
- L528 · FLEETCARRIER · FLEETCARRIER_TOTAL_JUMPS
- L529 · FLEETCARRIER · FLEETCARRIER_TRADEPROFIT_TOTAL
- L530 · FLEETCARRIER · FLEETCARRIER_TRADESPEND_TOTAL
- L531 · FLEETCARRIER · FLEETCARRIER_REFUEL_TOTAL
- L532 · FLEETCARRIER · FLEETCARRIER_REPAIRS_TOTAL
- L533 · FLEETCARRIER · FLEETCARRIER_REARM_TOTAL
- L534 · FLEETCARRIER · FLEETCARRIER_OUTFITTING_PROFIT
- L535 · FLEETCARRIER · FLEETCARRIER_SHIPYARD_PROFIT
- L538 · Thargoids
- L539 · TG_ENCOUNTERS · TG_ENCOUNTER_TOTAL · encounters
- L540 · TG_ENCOUNTERS · TG_ENCOUNTER_WAKES
- L541 · TG_ENCOUNTERS · TG_ENCOUNTER_TOTAL_LAST_SYSTEM · TG_ENCOUNTERS · TG_ENCOUNTER_TOTAL_LAST_SHIP
- L543 · , in your {}
- L544 · Last encounter · {}{ship}
- L548 · Crime
- L549 · Crime · Total_Fines · in fines
- L550 · Crime · Fines
- L551 · Bounties put on you · Crime · Bounties_Received · Crime · Total_Bounties
- L552 · Crime · Highest_Bounty
- L554 · Crime · Total_Murders
- L555 · Crime · Total_Stolen
- L558 · CQC
- L560 · CQC · CQC_Credits_Earned · earned in CQC
- L561 · CQC · CQC_Time_Played
- L562 · CQC · CQC_Kills
- L563 · CQC · CQC_KD
- L566 · Squadron
- L567 · Squadron — `for f in c.figures("Squadron").into_iter().filter(|f| !f.is_zero()) {`
- L576 · Nothing counted yet for {}. — `footnote(ui, &format!("Nothing counted yet for {}.", names.join(", ")));`

### activity_card

[Source lines 581–599](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/stats.rs#L581-L599)

- L582 · `card_tinted(ui, a.glyph, a.title, a.tint, |ui| {`

### records_grid

[Source lines 606–658](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/stats.rs#L606-L658)

- L624 · career best — `tiles.push(Tile { glyph, label: rec.label(), tint, value: career::show(v, rec.unit()), detail: "career best".into() });`
- L626 · %d %b %Y
- L634 · Best day
- L635 · Biggest single payment
- L636 · Best mission reward
- L637 · Most valuable body scanned
- L638 · Longest jump
- L639 · Farthest from Sol
- L640 · Most jumps in a day
- L641 · Longest session
- L648 · `card_tinted(ui, t.glyph, t.label, t.tint, |ui| {`
- L649 · `ui.add(egui::Label::new(RichText::new(&t.value).font(display(size::TITLE3)).color(pal::TEXT)).truncate());`
- L650 · `ui.add(egui::Label::new(RichText::new(&t.detail).size(size::FOOTNOTE).color(pal::DIM)).truncate());`
- L655 · %d %b %Y
- L656 · Career bests are the game's own. The others come from your journals, so they count only what you did since the oldest one Praetorium has read{since}. — `footnote(ui, &format!("Career bests are the game's own. The others come from your journals, so they count only what you did since the oldest one Praetorium has read{sinc…`

### milestones

[Source lines 659–689](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/stats.rs#L659-L689)

- L660 · Milestones within reach — `card_tinted(ui, icon::FLAG_CHECKERED, "Milestones within reach", pal::ACCENT, |ui| {`
- L663 · Your career counters are all at zero so far. — `ui.label(RichText::new("Your career counters are all at zero so far.").color(pal::DIM));`
- L671 · `ui.label(RichText::new(m.label).color(pal::TEXT));`
- L673 · `ui.label(RichText::new(format!("{} to go", show(m.target - m.value))).size(size::FOOTNOTE).color(pal::DIM));`
- L676 · `bar(ui, m.progress() as f32, pal::ACCENT, 6.0, None);`
- L686 · 7 days · 30 days · 90 days · All time — `const RANGES: [(u32, &str); 4] = [(7, "7 days"), (30, "30 days"), (90, "90 days"), (0, "All time")];`

### why_empty

[Source lines 707–722](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/stats.rs#L707-L722)

- L711 · Praetorium hasn't read a journal of yours yet.
- L712 · Your journals start after it.
- L714 · Your journals start on {}: earlier days aren't covered. · %d %b %Y
- L716 · You didn't play in it: your last session before it was on {}. · %d %b %Y
- L717 · You didn't play in it.

### none_in

[Source lines 723–731](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/stats.rs#L723-L731)

- L725 · {what} {why}

### pick_period

[Source lines 732–740](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/stats.rs#L732-L740)

- L733 · stats-range
- L735 · `if widgets::segmented(ui, &mut days, &RANGES) {`

### historical_smuggling

[Source lines 741–754](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/stats.rs#L741-L754)

- L746 · Historical black-market statistics — `card_tinted(ui, icon::SCALES, "Historical black-market statistics", pal::GRAY, |ui| {`
- L747 · Last reported values from earlier game snapshots. Current smuggling totals have separate coverage. — `footnote(ui, "Last reported values from earlier game snapshots. Current smuggling totals have separate coverage.");`
- L749 · Smuggling
- L750 · {} · last reported {} · %d %b %Y, %H:%M

### activity_tab

[Source lines 755–829](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/stats.rs#L755-L829)

- L763 · period
- L769 · all time · the last {days} days
- L771 · From your journals: Praetorium has read them back to {}. · %d %b %Y
- L772 · From your journals, as Praetorium reads them.
- L774 · Arrows compare with the period before: as long a stretch of time, just before it.
- L775 · {coverage}{compare} — `footnote(ui, &format!("{coverage}{compare}"));`
- L784 · {} an hour in the game
- L788 · nothing sold, cashed in or handed in
- L791 · Earned · {sign}{}
- L796 · {} over {} · session · sessions · day · days
- L799 · Time in the game
- L802 · {:.0} ly · {} · {} new · system · systems
- L804 · Jumps
- L811 · {}{} in {span}
- L813 · no balance recorded in this period
- L815 · Balance
- L825 · What you did — `section(ui, "What you did");`

### credits_chart

[Source lines 830–886](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/stats.rs#L830-L886)

- L833 · stats-credits-log
- L836 · `card_with(`
- L838 · Balance
- L841 · Log scale · Each step up the axis is ten times more: small and large balances both show — `if widgets::toggle(ui, &mut on, "Log scale").on_hover_text("Each step up the axis is ten times more: small and large balances both show").changed() {`
- L848 · Your journals hold no balance for this period. — `ui.label(RichText::new("Your journals hold no balance for this period.").color(pal::DIM));`
- L861 · credits — `Plot::new(("credits", days, log))`
- L877 · %d %b %H:%M
- L880 · Credits — `p.line(Line::new("Credits", PlotPoints::from(shown)).color(pal::GOLD).width(2.0));`

### ledger_label

[Source lines 912–937](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/stats.rs#L912-L937)

- L914 · Trade profit
- L915 · Trade at a loss
- L917 · Mined and found cargo
- L918 · Ships sold
- L919 · Ships and transfers
- L920 · Modules and gear sold
- L921 · Modules and gear
- L922 · Limpets sold
- L923 · Ammunition, limpets and restocking
- L924 · Micro-resources sold
- L925 · Micro-resources
- L926 · Mission donations
- L927 · Fines and bounties paid
- L928 · Rebuys
- L929 · From the squadron carrier
- L930 · Fleet carrier
- L931 · Taxis and dropships
- L932 · Exploration data
- L933 · Exobiology data
- L934 · `(c, _) => c.label(),`

### period_money

[Source lines 938–984](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/stats.rs#L938-L984)

- L940 · Money in and out — `card_tinted(ui, icon::COINS, "Money in and out", pal::GOLD, |ui| {`
- L943 · `widgets::stat(ui, "in", format!("+{}", short_credits(m.income_total())), pal::GOOD);`
- L944 · out — `widgets::stat(ui, "out", format!("-{}", short_credits(m.spending_total())), pal::BAD);`
- L946 · estimated net — `widgets::stat(ui, "estimated net", format!("{}{}", if net > 0 { "+" } else { "" }, short_credits(net)), if net >= 0 { pal::GOOD } else { pal::BAD });`
- L947 · recorded cash net — `widgets::stat(ui, "recorded cash net", format!("{}{}", if m.recorded_net > 0 { "+" } else { "" }, short_credits(m.recorded_net)), pal::TEXT);`
- L950 · `let parts = |flows: &[nexus_model::period::Flow], earned: bool| -> Vec<Part> {`
- L955 · Cargo purchase adjustment (estimate)
- L959 · Nothing earned or spent in {span}. — `ui.label(RichText::new(none_in(gs, p.window, &format!("Nothing earned or spent in {span}."))).color(pal::DIM));`
- L961 · Out
- L962 · `ui.label(RichText::new(title).font(display(size::FOOTNOTE)).color(pal::DIM));`
- L964 · Nothing sold, cashed in or handed in. · Nothing spent. — `ui.label(RichText::new(if earned { "Nothing sold, cashed in or handed in." } else { "Nothing spent." }).color(pal::DIM));`
- L972 · {} moved to your fleet carrier · {} taken from your fleet carrier
- L973 · {what} isn't counted: it stays yours. — `ui.add(egui::Label::new(RichText::new(format!("{what} isn't counted: it stays yours.")).size(size::FOOTNOTE).color(pal::DIM)).wrap());`
- L975 · `footnote(`
- L977 · Recorded cash net adds journal transactions. Estimated net uses recorded trade profit and compares period purchase costs with the basis reported on period sales. Cargo proceeds with unknown…
- L983 · Jumps · Light years · Earned · Time — `const METRICS: [(u8, &str); 4] = [(0, "Jumps"), (1, "Light years"), (2, "Earned"), (3, "Time")];`

### by_day

[Source lines 985–1074](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/stats.rs#L985-L1074)

- L986 · stats-day-metric
- L988 · `card_with(`
- L990 · By day
- L995 · `if widgets::segmented(ui, &mut m, &METRICS) {`
- L1009 · No jumps · No jumps · Nothing earned · No time in the game
- L1012 · {what} in this period. — `ui.label(RichText::new(none_in(gs, p.window, &format!("{what} in this period."))).color(pal::DIM));`
- L1020 · `.filter(|(_, d)| value(d) != 0.0)`
- L1031 · byday — `let plot = Plot::new(("byday", days, metric))`
- L1051 · By day — `.show(ui, |pl| pl.bar_chart(BarChart::new("By day", bars).element_formatter(Box::new(|_, _| String::new()))));`
- L1053 · %d %b — `let date = LocalDays::label(day, "%d %b");`
- L1056 · jump · jumps
- L1061 · {}{} earned
- L1064 · {} in the game
- L1066 · {date}\n{}
- L1068 · {date}\nnothing recorded

### period_activities

[Source lines 1075–1235](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/stats.rs#L1075-L1235)

- L1080 · Travel
- L1082 · jump in your own ships · jumps in your own ships
- L1084 · Systems jumped to · {} · {} new
- L1087 · Docked · time · times · station · stations
- L1090 · Carrier jumps you rode
- L1095 · Trade
- L1097 · profit on cargo sold
- L1098 · Sales
- L1100 · Profit per tonne
- L1103 · recorded cargo purchases
- L1106 · Cargo bought
- L1109 · Cargo purchase adjustment (estimate)
- L1113 · Combat
- L1115 · kill for a bounty or a combat bond · kills for bounties and combat bonds
- L1117 · Worth
- L1120 · For combat bonds
- L1122 · `let cashed: i64 = s.money.income.iter().filter(|f| matches!(f.category, LedgerCategory::Bounties | LedgerCategory::CombatBonds)).map(|f| f.amount).sum();`
- L1124 · Handed in
- L1126 · Deaths
- L1130 · Exploration
- L1132 · stars and planets scanned
- L1134 · First discovered by you
- L1137 · Planets mapped · {} · {} within target
- L1140 · First mapped by you
- L1143 · New codex entries
- L1146 · Data sold
- L1151 · Exobiology
- L1153 · species analysed
- L1155 · Estimated base value
- L1158 · Samples with a bonus indication
- L1161 · Data sold
- L1166 · Mining
- L1168 · refined
- L1170 · Mining sessions
- L1173 · Asteroids prospected
- L1176 · Asteroids cracked
- L1179 · Journal-supported mined cargo sold
- L1184 · Colonisation
- L1186 · New claims
- L1187 · Delivered to construction
- L1191 · Missions
- L1193 · completed
- L1195 · Rewards
- L1198 · Failed
- L1201 · Abandoned
- L1208 · You played, but none of what these cards count: no jumps, docking, trade, kills, scans, samples, mining or missions.
- L1209 · Nothing in {span} — `widgets::empty(ui, icon::CALENDAR_BLANK, &format!("Nothing in {span}"), &why);`
- L1215 · No {} in {span}. Ranks and career totals are on the Career tab. — `footnote(ui, &format!("No {} in {span}. Ranks and career totals are on the Career tab.", names.join(", ")));`

### ship_row

[Source lines 1236–1252](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/stats.rs#L1236-L1252)

- L1238 · Out of your ships · on foot, in taxis and dropships, crewing for others
- L1241 · A ship
- L1247 · {ty} · {ident}

### ships_tab

[Source lines 1253–1312](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/stats.rs#L1253-L1312)

- L1256 · all time · the last {days} days
- L1258 · From your journals, back to {}. · %d %b %Y
- L1259 · From your journals, as Praetorium reads them.
- L1261 · {coverage} Time counts for the ship you were in, and what you did on foot beside it (sampling on its planet, selling where it's docked) counts for it too. Taxis, dropships, crewing for othe… — `footnote(ui, &format!("{coverage} Time counts for the ship you were in, and what you did on foot beside it (sampling on its planet, selling where it's docked) counts for…`
- L1263 · ships
- L1264 · `let rows: Vec<ShipRow> = summaries.iter().cloned().map(|s| ship_row(gs, s)).collect();`
- L1266 · Your journals don't show you in one of your ships in it.
- L1267 · No ship flown in {span} — `widgets::empty(ui, icon::ROCKET_LAUNCH, &format!("No ship flown in {span}"), &why);`
- L1270 · `let ships: Vec<&ShipRow> = rows.iter().filter(|r| r.s.ship.is_some()).collect();`
- L1272 · `let top = |f: &dyn Fn(&ShipSummary) -> f64| ships.iter().copied().filter(|r| f(&r.s) > 0.0).max_by(|a, b| f(&a.s).total_cmp(&f(&b.s)));`
- L1275 · Most time in
- L1276 · Most time in
- L1279 · Earned most
- L1280 · Earned most · nothing earned in a ship
- L1283 · Jumped farthest · jump · jumps
- L1284 · Jumped farthest · no jumps in your ships
- L1287 · `let gone = ships.iter().filter(|r| !r.owned).count();`
- L1288 · {} no longer in your fleet · of the {} in your fleet
- L1289 · Ships flown
- L1294 · stats-ship
- L1296 · `let selected = picked.filter(|p| rows.iter().any(|r| r.s.ship == *p)).unwrap_or(rows[0].s.ship);`
- L1298 · Ship by ship — `widgets::card(ui, "Ship by ship", |ui| clicked = ships_table(ui, &rows, selected));`
- L1306 · `footnote(`
- L1308 · A sale's profit counts for the ship that sold the cargo, and a bounty or a combat bond for the ship that made the kill, when it was made (a voucher can still be lost before it's handed in).…

### ships_table

[Source lines 1313–1419](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/stats.rs#L1313-L1419)

- L1315 · stats-ships — `const TABLE: &str = "stats-ships";`
- L1323 · stats-ships/wide · stats-ships/narrow
- L1329 · `.column(Column::remainder().at_least(170.0).clip(true))`
- L1330 · `.column(Column::exact(84.0).clip(true))`
- L1331 · `.column(Column::exact(60.0).clip(true))`
- L1332 · `.column(Column::exact(80.0).clip(true))`
- L1333 · `.column(Column::exact(92.0).clip(true))`
- L1334 · `.column(Column::exact(56.0).clip(true))`
- L1335 · `.column(Column::exact(62.0).clip(true))`
- L1336 · `.column(Column::exact(84.0).clip(true));`
- L1338 · `table = table.column(Column::exact(100.0).clip(true)).column(Column::exact(100.0).clip(true));`
- L1342 · Ship · Time · Jumps · Distance · Earned · Kills · Deaths · Costs
- L1344 · Bought · Sold
- L1346 · `let table = table.header(28.0, |mut h| {`
- L1348 · `h.col(|ui| widgets::th_sort(ui, text, *col, &mut sort, TABLE, *desc));`
- L1368 · `row.col(|ui| {`
- L1374 · sold — `widgets::badge(ui, "sold", pal::GRAY);`
- L1376 · gone · No longer in your fleet, and your journals don't show it sold — `widgets::badge(ui, "gone", pal::GRAY).on_hover_text("No longer in your fleet, and your journals don't show it sold");`
- L1380 · `ui.add(egui::Label::new(RichText::new(&r.detail).size(size::FOOTNOTE).color(pal::DIM)).truncate());`
- L1387 · `ui.label(RichText::new(text).color(colour));`
- L1390 · `row.col(|ui| num(ui, blank_or(r.s.play_secs > 0, career::duration(r.s.play_secs)), pal::TEXT));`
- L1391 · `row.col(|ui| num(ui, blank_or(r.s.jumps > 0, group_digits(r.s.jumps as i64)), pal::TEXT));`
- L1392 · `row.col(|ui| num(ui, blank_or(r.s.ly > 0.0, format!("{:.0} ly", r.s.ly)), pal::TEXT));`
- L1393 · `row.col(|ui| num(ui, blank_or(r.s.earned() != 0, short_credits(r.s.earned())), if r.s.earned() >= 0 { pal::GOOD } else { pal::BAD }));`
- L1394 · `row.col(|ui| num(ui, blank_or(r.s.kills > 0, group_digits(r.s.kills as i64)), pal::TEXT));`
- L1395 · `row.col(|ui| num(ui, blank_or(r.s.deaths > 0, group_digits(r.s.deaths as i64)), if r.s.deaths > 0 { pal::BAD } else { pal::TEXT }));`
- L1396 · `row.col(|ui| num(ui, blank_or(r.s.costs() > 0, short_credits(r.s.costs())), pal::DIM));`
- L1399 · %d %b %Y
- L1400 · `row.col(|ui| match (date(r.bought), out) {`
- L1404 · `ui.label(RichText::new("—").color(pal::FAINT))`
- L1405 · No purchase in your journals: bought before them, or a ship you didn't buy (the one you started with, a free one after a rebuy you couldn't pay) — `.on_hover_text("No purchase in your journals: bought before them, or a ship you didn't buy (the one you started with, a free one after a rebuy you couldn't pay)");`
- L1408 · `row.col(|ui| num(ui, date(r.sold).unwrap_or_default(), pal::DIM));`

### ship_detail

[Source lines 1420–1518](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/stats.rs#L1420-L1518)

- L1428 · Bought on {} for {} · %d %b %Y
- L1429 · No purchase in your journals (bought before them, or not bought at all)
- L1432 · sold on {} for {} · %d %b %Y
- L1433 · sold on {} (the journal gives no price) · %d %b %Y
- L1434 · in your fleet now
- L1435 · no longer in your fleet
- L1437 · `ui.label(RichText::new(life.join(", ")).color(pal::DIM));`
- L1442 · in the game — `widgets::stat(ui, "in the game", career::duration(s.play_secs), pal::TEXT);`
- L1443 · jumps — `widgets::stat(ui, "jumps", group_digits(s.jumps as i64), pal::TEXT);`
- L1444 · light years — `widgets::stat(ui, "light years", format!("{:.0}", s.ly), pal::CYAN);`
- L1446 · earned — `widgets::stat(ui, "earned", if earned > 0 { format!("+{}", short_credits(earned)) } else { short_credits(earned) }, if earned >= 0 { pal::GOOD } else { pal::BAD });`
- L1447 · costs — `widgets::stat(ui, "costs", if costs > 0 { format!("-{}", short_credits(costs)) } else { short_credits(0) }, if costs > 0 { pal::BAD } else { pal::DIM });`
- L1451 · `let parts = |list: &[(&str, i64, Color32)]| -> Vec<Part> {`
- L1452 · `let mut v: Vec<Part> = list.iter().filter(|(_, a, _)| *a > 0).map(|(l, a, c)| Part { label: (*l).into(), amount: *a, colour: *c }).collect();`
- L1457 · Trade profit
- L1458 · Bounties and bonds, at the kill
- L1459 · Exploration data
- L1460 · Exobiology data
- L1461 · Mined and found cargo
- L1462 · Mission rewards
- L1464 · Rebuys · Repairs · Fuel · Ammunition, limpets and restocking · Trade at a loss
- L1468 · Kills for bounties and combat bonds
- L1471 · Deaths
- L1474 · Stars and planets scanned
- L1477 · Planets mapped
- L1480 · Species analysed
- L1483 · Tonnes refined
- L1490 · Where its credits came from — `ui.label(RichText::new("Where its credits came from").font(display(size::FOOTNOTE)).color(pal::DIM));`
- L1492 · Nothing earned in it in this period. — `ui.label(RichText::new("Nothing earned in it in this period.").color(pal::DIM));`
- L1498 · What it cost — `ui.label(RichText::new("What it cost").font(display(size::FOOTNOTE)).color(pal::DIM));`
- L1500 · Nothing paid for it in this period. — `ui.label(RichText::new("Nothing paid for it in this period.").color(pal::DIM));`
- L1506 · What it did — `ui.label(RichText::new("What it did").font(display(size::FOOTNOTE)).color(pal::DIM));`

### all_tab

[Source lines 1519–1596](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/stats.rs#L1519-L1596)

- L1521 · No statistics yet · The game writes them each time you log in: start Elite Dangerous and load your commander. — `widgets::empty(ui, icon::LIST_BULLETS, "No statistics yet", "The game writes them each time you log in: start Elite Dangerous and load your commander.");`
- L1525 · stats-show-zeros
- L1526 · stats-search
- L1530 · Find a statistic
- L1534 · Show zeros
- L1539 · `footnote(`
- L1542 · Every figure the game keeps about your career{}, in plain words. The game updates them only at login, so today's play shows from your next one.
- L1543 · , as it wrote them at your last login ({when})
- L1556 · `let matching: Vec<career::Figure> = figures.into_iter().filter(|f| needle.is_empty() || f.label.to_lowercase().contains(&needle) || g.title.to_lowercase().contains(&need…`
- L1557 · `let zero = matching.iter().filter(|f| f.is_zero()).count();`
- L1568 · Every figure the game wrote is zero so far: turn on Show zeros to list them.
- L1569 · Only figures at zero match \u{201c}{}\u{201d}: turn on Show zeros to see them.
- L1570 · No statistic matches \u{201c}{}\u{201d}.
- L1572 · Nothing to show — `widgets::empty(ui, icon::MAGNIFYING_GLASS, "Nothing to show", &hint);`
- L1576 · `widgets::card(ui, title, |ui| {`
- L1577 · `for f in figures.iter().filter(|f| zeros || !f.is_zero()) {`
- L1582 · and {zero} at zero — `ui.label(RichText::new(format!("and {zero} at zero")).size(size::FOOTNOTE).color(pal::FAINT));`
- L1587 · All at zero · Matching, but all at zero
- L1588 · {what}: {}. Show zeros lists them. — `footnote(ui, &format!("{what}: {}. Show zeros lists them.", quiet.join(", ")));`

### credit_steps

[Source lines 1597–1624](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/stats.rs#L1597-L1624)

- L1604 · `for (t, v) in samples.iter().filter(|(t, _)| t.0 >= start && t.0 <= now) {`

### log_credit_marks

[Source lines 1659–1780](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/stats.rs#L1659-L1780)

- L1681 · `let even: Vec<f64> = marks_every((10f64.powf(lo), top), step).into_iter().filter(|m| m.value >= 1.0).map(|m| m.value.log10()).collect();`
