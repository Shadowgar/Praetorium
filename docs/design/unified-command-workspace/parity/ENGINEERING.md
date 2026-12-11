# Engineering source items

These spans pin the alpha.14 interface at `fe76f6efac9a2bb06d1cc9a853518498a0929fdc`. Entries list literal labels, choices, messages and selected binding expressions. A source line with a formatter or generated row includes its underlying data, conditions, default state and available actions. The linked full span governs each item and captures dynamic values and branches that do not have a literal label. Short excerpts omit source formatting.

For each item, apply the destination row in the [mandatory UI parity register](../UI_PARITY_REGISTER.md). The same-page region and checks in that row apply to each linked span. Preserve original trigger/visibility and keyboard/pointer access. Runtime parity evidence is pending DESIGN-02.

## Blueprint planner, Materials, Engineers, Suits & weapons and Synthesis

[pages/engineering.rs, lines 1–1317](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/engineering.rs#L1-L1317)

### new

[Source lines 89–114](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/engineering.rs#L89-L114)

- L90 · engineers:
- L96 · materials
- L97 · engineers
- L98 · suits
- L99 · synthesis
- L100 · merc
- L101 · cargoracks5c1_extended
- L102 · Cargo Rack
- L104 · rolls
- L105 · HullReinforcement_HeavyDuty
- L106 · Hull Reinforcement Package

### default

[Source lines 115–141](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/engineering.rs#L115-L141)

- L119 · FrameShiftDrive

### show

[Source lines 164–183](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/engineering.rs#L164-L183)

- L167 · Blueprint planner · Materials · Engineers · Suits & weapons · Synthesis — `if let Some(t) = crate::widgets::tabs(ui, st.tab, &[(Tab::Planner, "Blueprint planner"), (Tab::Materials, "Materials"), (Tab::Engineers, "Engineers"), (Tab::Odyssey, "Su…`

### rolls_text

[Source lines 193–197](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/engineering.rs#L193-L197)

- L194 · 1 roll · {n} rolls

### planner

[Source lines 233–264](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/engineering.rs#L233-L264)

- L239 · Blueprints — `card(ui, "Blueprints", |ui| {`
- L245 · From your ship — `card(ui, "From your ship", |ui| changed |= from_your_ship(ui, gs, wishlist, prefs.rolls()));`
- L249 · Wishlist ({}) — `card(ui, &format!("Wishlist ({})", wishlist.len()), |ui| {`
- L253 · Shopping list — `crate::widgets::section(ui, "Shopping list");`

### blueprint_card

[Source lines 265–398](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/engineering.rs#L265-L398)

- L266 · modtype — `egui::ComboBox::from_id_salt("modtype").width(240.0).selected_text(nexus_data::names::split_camel(&st.module)).show_ui(ui, |ui| {`
- L268 · `if ui.selectable_label(st.module == *m, nexus_data::names::split_camel(m)).clicked() {`
- L282 · `if crate::widgets::pill(ui, st.blueprint.as_deref() == Some(bp.symbol.as_str()), &label).clicked() {`
- L289 · Pick a blueprint to see what it needs and who can do it. — `crate::widgets::footnote(ui, "Pick a blueprint to see what it needs and who can do it.");`
- L300 · `ui.label(RichText::new(&bp.name).font(display(20.0)).color(pal::TEXT));`
- L302 · {} Merc — `badge(ui, &format!("{} Merc", icon::COINS), pal::GOLD);`
- L307 · For the {m} you buy with Merc Coins. It comes at G1. — `ui.label(RichText::new(format!("For the {m} you buy with Merc Coins. It comes at G1.")).color(pal::DIM));`
- L310 · Each roll costs Merc Coins as well as materials. — `ui.label(RichText::new("Each roll costs Merc Coins as well as materials.").color(pal::DIM));`
- L314 · `if let Some(effects) = bp.effects.get(usize::from(st.to) - 1).filter(|e| !e.is_empty()) {`
- L316 · `ui.label(RichText::new(format!("At G{}:", st.to)).size(size::FOOTNOTE).color(pal::DIM));`
- L328 · Upgrade to — `ui.label(RichText::new("Upgrade to").size(size::FOOTNOTE).color(pal::DIM));`
- L329 · `if crate::widgets::segmented(ui, &mut st.to, &grade_options(lo..=hi)) {`
- L334 · Modules {} — `ui.label(RichText::new(format!("Modules {}", icon::INFO)).size(size::FOOTNOTE).color(pal::DIM)).on_hover_text(`
- L335 · How many modules get this blueprint, on one ship or several. Each is rolled on its own, so four hull reinforcement packages take four times the rolls and materials.
- L346 · Experimental effect — `ui.label(RichText::new("Experimental effect").color(pal::TEXT));`
- L347 · None
- L348 · exp — `egui::ComboBox::from_id_salt("exp").width(220.0).selected_text(selected).show_ui(ui, |ui| {`
- L349 · None — `ui.selectable_value(&mut st.experimental, None, "None");`
- L351 · `ui.selectable_value(&mut st.experimental, Some(e.symbol.clone()), &e.name);`
- L358 · Options
- L360 · Start at — `ui.label(RichText::new("Start at").color(pal::TEXT));`
- L361 · `crate::widgets::segmented(ui, &mut st.from, &grade_options(lo..=st.to));`
- L363 · For a module that already has some grades of this blueprint. — `crate::widgets::footnote(ui, "For a module that already has some grades of this blueprint.");`
- L378 · {} Add to wishlist
- L386 · Recipe for each grade
- L394 · A roll is one craft at the engineer: it takes one set of the grade's materials. Since the game's August 2024 update (18.08) each roll fills a fixed share of its grade, set by the grade and…

### rolls_editor

[Source lines 399–469](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/engineering.rs#L399-L469)

- L406 · `.filter(|e| unlocked(gs, e))`
- L411 · Rolls at each grade {} — `ui.label(RichText::new(format!("Rolls at each grade {}", icon::INFO)).size(size::FOOTNOTE).color(pal::DIM)).on_hover_text(ROLLS_TIP);`
- L415 · {} at G{g}: click to change — `if crate::widgets::count_chip(ui, &format!("G{g}"), &n.to_string()).on_hover_text(format!("{} at G{g}: click to change", rolls_text(n))).clicked() {`
- L419 · Done · Change the rolls at each grade
- L424 · {} a module, {} in all
- L426 · `ui.add(egui::Label::new(RichText::new(total).size(size::FOOTNOTE).color(pal::DIM)).extend());`
- L430 · `crate::widgets::group(ui, |g| {`
- L433 · 5 rolls: only rank 5 opens it
- L434 · {} at rank 5, up to 5 at rank {grade}
- L436 · Grade {grade} — `g.row(&format!("Grade {grade}"), &detail, |ui| {`
- L443 · Top rank's counts · 1 roll at G1 up to 5 at G5, as at an engineer's rank 5 — `if rolls != eng::GRADE_ROLLS && crate::widgets::button(ui, "Top rank's counts").on_hover_text("1 roll at G1 up to 5 at G5, as at an engineer's rank 5").clicked() {`
- L446 · `if let Some((e, r)) = lead.filter(|(_, r)| *r < 5) {`
- L448 · For rank {r} with {} · Your rank with them, as your journal last reported it, and the rolls commanders report at that rank: until it climbs, grades take more — `if at != rolls && crate::widgets::button(ui, &format!("For rank {r} with {}", e.name)).on_hover_text("Your rank with them, as your journal last reported it, and the roll…`
- L453 · Since the game's August 2024 update each roll fills a fixed share of its grade, set by your rank with the engineer rather than by luck (Frontier's update notes). The counts below the top ra… — `crate::widgets::footnote(ui, "Since the game's August 2024 update each roll fills a fixed share of its grade, set by your rank with the engineer rather than by luck (Fro…`
- L454 · `} else if let Some((e, r)) = lead.filter(|(_, r)| *r < 5 && short_at(*r, &rolls)) {`
- L455 · Your rank with {} is {r} of 5: until it climbs, these grades take more rolls than at the top rank, up to 5 each. The pen sets the counts for rank {r}. — `crate::widgets::footnote(ui, &format!("Your rank with {} is {r} of 5: until it climbs, these grades take more rolls than at the top rank, up to 5 each. The pen sets the…`
- L457 · No engineer who does G{} works for you yet. With a new engineer each grade takes 5 rolls until your rank climbs: the pen changes the counts. — `crate::widgets::footnote(ui, &format!("No engineer who does G{} works for you yet. With a new engineer each grade takes 5 rolls until your rank climbs: the pen changes t…`

### needs

[Source lines 470–537](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/engineering.rs#L470-L537)

- L479 · 1 material
- L480 · {n} materials
- L483 · {coins_short} Merc Coins
- L486 · Short of {} · and
- L488 · You have the materials; it also takes {coins} Merc Coins
- L490 · You have everything it needs
- L493 · `ui.label(RichText::new(glyph).size(size::HEADLINE).color(tint));`
- L494 · `ui.label(RichText::new(text).font(display(size::HEADLINE)).color(pal::TEXT));`
- L500 · `bar(ui, in_hand as f32 / total as f32, pal::GOOD, 6.0, None);`
- L501 · {in_hand} of {total} materials in hand — `crate::widgets::footnote(ui, &format!("{in_hand} of {total} materials in hand"));`
- L505 · `crate::widgets::group(ui, |g| {`
- L507 · Your balance shows after you next log in.
- L508 · Merc Coins
- L511 · `g.content(|ui| need_row(ui, icon::CIRCLE_DASHED, pal::WARN, &item_name(s), Some(have(s)), u64::from(*n), None, |ui| get.button(ui, s)));`
- L520 · 1 more you already have
- L521 · {n} more you already have
- L522 · All {n} materials in hand

### need_row

[Source lines 538–571](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/engineering.rs#L538-L571)

- L540 · `ui.label(RichText::new(glyph).color(tint));`
- L546 · {} more — `ui.label(RichText::new(format!("{} more", need - h)).color(pal::WARN));`
- L547 · {h} of {need} — `ui.label(RichText::new(format!("{h} of {need}")).color(pal::DIM));`
- L550 · {h} of {need} — `ui.label(RichText::new(format!("{h} of {need}")).color(pal::DIM));`
- L553 · {need} needed — `ui.label(RichText::new(format!("{need} needed")).color(pal::DIM));`
- L559 · `ui.add(egui::Label::new(RichText::new(name).color(pal::TEXT)).truncate());`
- L560 · `ui.add(egui::Label::new(RichText::new(n).size(size::FOOTNOTE).color(pal::DIM)).wrap());`
- L564 · `ui.add(egui::Label::new(RichText::new(name).color(pal::TEXT)).truncate());`

### recipes

[Source lines 572–589](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/engineering.rs#L572-L589)

- L574 · recipes
- L575 · `for (grade, ings) in (1u8..).zip(&bp.grades).filter(|(_, g)| !g.is_empty()) {`
- L576 · G{grade} — `ui.label(RichText::new(format!("G{grade}")).font(display(size::FOOTNOTE)).color(pal::DIM));`
- L581 · `ui.add(egui::Label::new(RichText::new(list.join(", ")).color(pal::TEXT)).wrap());`
- L585 · One roll at each grade, with its Merc Coins. · One roll at each grade. — `crate::widgets::footnote(ui, if merc { "One roll at each grade, with its Merc Coins." } else { "One roll at each grade." });`

### where_to_engineer

[Source lines 590–616](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/engineering.rs#L590-L616)

- L596 · Who can do G{grade} — `crate::widgets::section(ui, &format!("Who can do G{grade}"));`
- L598 · No engineer offers G{grade} of this blueprint. — `crate::widgets::footnote(ui, &format!("No engineer offers G{grade} of this blueprint."));`
- L601 · `crate::widgets::group(ui, |g| {`
- L604 · 1 other engineer · {} other engineers

### progress

[Source lines 617–620](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/engineering.rs#L617-L620)

- L618 · `gs.cmdr.engineers.get(&e.id).map(|s| s.progress.as_str()).filter(|p| !p.is_empty())`

### unlocked

[Source lines 621–626](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/engineering.rs#L621-L626)

- L622 · Unlocked

### engineer_row

[Source lines 627–647](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/engineering.rs#L627-L647)

- L629 · {} · {:.0} ly · up to G{max}
- L630 · {} · up to G{max}
- L635 · `g.row(&e.name, &detail, |ui| {`
- L640 · `status.on_hover_text(next);`

### from_your_ship

[Source lines 648–694](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/engineering.rs#L648-L694)

- L650 · No ship loadout yet. — `ui.label(RichText::new("No ship loadout yet.").color(pal::DIM));`
- L675 · Every engineered module on this ship is at its top grade. — `ui.label(RichText::new("Every engineered module on this ship is at its top grade.").color(pal::DIM));`
- L679 · `crate::widgets::group(ui, |g| {`
- L682 · {count} × {name}
- L683 · {} · G{level} to G{top} · Add — `if g.row(&title, &format!("{} · G{level} to G{top}", bp.name), |ui| crate::widgets::button(ui, "Add").clicked()) {`
- L686 · {name} — {}

### wishlist_rows

[Source lines 695–733](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/engineering.rs#L695-L733)

- L697 · Nothing planned yet · Add a blueprint, and everything your plan needs adds up here. — `empty(ui, icon::LIST_BULLETS, "Nothing planned yet", "Add a blueprint, and everything your plan needs adds up here.");`
- L701 · `crate::widgets::group(ui, |g| {`
- L704 · Historical plan · module removed in Law & Disorder · Remove — `if g.row(&w.label, "Historical plan · module removed in Law & Disorder", |ui| crate::widgets::icon_button(ui, icon::TRASH, "Remove").clicked()) {`
- L712 · {grades}, {rolls}
- L713 · {grades} on {n} modules, {rolls} each
- L716 · {detail} · {}
- L718 · Remove — `if g.row(&w.label, &detail, |ui| crate::widgets::icon_button(ui, icon::TRASH, "Remove").clicked()) {`

### shopping_list

[Source lines 734–784](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/engineering.rs#L734-L784)

- L737 · `for w in wishlist.iter().filter(|w| !nexus_data::outfitting::is_retired(&w.module)) {`
- L748 · Nothing needed yet. — `ui.label(RichText::new("Nothing needed yet.").color(pal::DIM));`
- L754 · Trade at a material trader — `crate::widgets::section(ui, "Trade at a material trader");`
- L755 · `crate::widgets::group(ui, |g| {`
- L758 · Raw
- L759 · Manufactured
- L760 · Encoded
- L763 · {trader} material trader — `g.row(&title, &format!("{trader} material trader"), |_| {});`
- L768 · Still to find — `crate::widgets::section(ui, "Still to find");`
- L769 · `crate::widgets::group(ui, |g| {`
- L771 · `g.row(&item_name(&u.symbol), "", |ui| {`
- L772 · {} more — `ui.label(RichText::new(format!("{} more", u.qty)).color(pal::WARN));`
- L778 · Options
- L779 · Trade across categories (costs 6× more)

### merc_coin_balance

[Source lines 785–788](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/engineering.rs#L785-L788)

- L786 · MercCoins_Current

### materials

[Source lines 789–831](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/engineering.rs#L789-L831)

- L791 · Filter materials
- L808 · `.filter(|mat| mat.kind == kind)`
- L816 · mats

### material_row

[Source lines 832–857](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/engineering.rs#L832-L857)

- L843 · {n}/{cap} — `bar(ui, if cap > 0 { n as f32 / cap as f32 } else { 0.0 }, if full { pal::WARN } else { pal::ACCENT }, 12.0, Some(&if cap > 0 { format!("{n}/{cap}") } else { n.to_string…`
- L845 · G{grade} — `ui.label(RichText::new(if grade > 0 { format!("G{grade}") } else { String::new() }).small().color(pal::PURPLE));`

### standing_order

[Source lines 858–869](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/engineering.rs#L858-L869)

- L860 · Unlocked
- L861 · Invited · Acquainted
- L862 · Known

### standing

[Source lines 870–883](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/engineering.rs#L870-L883)

- L872 · Unlocked
- L873 · Unlocked · G{r}
- L874 · Unlocked
- L876 · Barred · Barred
- L877 · Known
- L879 · Not known yet

### engineer_kind

[Source lines 884–895](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/engineering.rs#L884-L895)

- L885 · Suits & weapons · Ship modules
- L887 · · Colonia
- L890 · · system permit

### engineers

[Source lines 905–967](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/engineering.rs#L905-L967)

- L910 · Your journal hasn't listed your engineers yet: the game writes them when you log in.
- L912 · `let count = |o: u8| list.iter().filter(|e| standing_order(progress(gs, e)) == o).count();`
- L913 · From your journal: {} unlocked, {} invited, {} known, {} not known yet.
- L915 · {summary} Click an engineer for the whole way to them, how to rank up and what they work on. — `crate::widgets::footnote(ui, &format!("{summary} Click an engineer for the whole way to them, how to rank up and what they work on."));`
- L938 · engineer-height

### engineers_table

[Source lines 968–1039](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/engineering.rs#L968-L1039)

- L972 · engineers
- L978 · `.column(Column::exact(name_w).clip(true))`
- L979 · `.column(Column::exact(where_w).clip(true))`
- L980 · `.column(Column::exact(status_w).clip(true))`
- L981 · `.column(Column::remainder().at_least(next_w).clip(true))`
- L982 · `.header(28.0, |mut h| {`
- L983 · Engineer · Where · Status · Next step
- L984 · `h.col(|ui| crate::widgets::th(ui, t));`
- L996 · `ui.add(egui::Label::new(first).truncate());`
- L997 · `ui.add(egui::Label::new(second.size(size::FOOTNOTE).color(pal::DIM)).truncate());`
- L1000 · `row.col(|ui| two_lines(ui, RichText::new(&e.name).color(pal::TEXT), RichText::new(engineer_kind(e))));`
- L1001 · `row.col(|ui| {`
- L1004 · Click to copy — `if ui.link(&e.system).on_hover_text("Click to copy").clicked() {`
- L1005 · `ui.ctx().copy_text(e.system.clone());`
- L1011 · `ui.add(egui::Label::new(RichText::new(place).size(size::FOOTNOTE).color(pal::DIM)).truncate());`
- L1014 · `row.col(|ui| {`
- L1016 · Barred
- L1020 · `ui.add(egui::Label::new(RichText::new(text).color(tint)).truncate());`
- L1022 · `row.col(|ui| match next {`
- L1023 · Barred · Your journal says they've barred you. · Barred
- L1024 · `Some(s) => two_lines(ui, RichText::new(e.step(s)).color(pal::TEXT), RichText::new(s.label())),`
- L1025 · Works on

### engineer_detail

[Source lines 1040–1126](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/engineering.rs#L1040-L1126)

- L1045 · Close
- L1049 · `crate::widgets::card_with(ui, &e.name, close, |ui| {`
- L1050 · `ui.label(RichText::new(engineer_kind(e)).size(size::FOOTNOTE).color(pal::DIM));`
- L1054 · `ui.label(RichText::new(icon::MAP_PIN).color(pal::DIM));`
- L1055 · Click to copy — `if ui.link(&e.system).on_hover_text("Click to copy").clicked() {`
- L1056 · `ui.ctx().copy_text(e.system.clone());`
- L1060 · {}{body}{far} — `ui.label(RichText::new(format!("{}{body}{far}", e.base)).color(pal::DIM));`
- L1066 · : grades 1 to {r}, {pct} % of the way to {}
- L1067 · : grades 1 to {r}
- L1069 · : every grade they offer
- L1072 · Your journal hasn't listed your engineers yet. · {text}{rank}
- L1073 · `ui.label(RichText::new(line).color(tint));`
- L1075 · The way to them — `crate::widgets::section(ui, "The way to them");`
- L1076 · `crate::widgets::group(ui, |g| {`
- L1079 · Barred
- L1086 · `ui.label(RichText::new(glyph).size(size::HEADLINE).color(tint));`
- L1090 · `ui.add(egui::Label::new(RichText::new(e.step(s)).color(pal::TEXT)).wrap());`
- L1095 · `ui.add(egui::Label::new(RichText::new(you.join(" ")).size(size::FOOTNOTE).color(pal::ACCENT_SOFT)).wrap());`
- L1103 · Barred
- L1104 · Your journal says this engineer has barred you. — `crate::widgets::footnote(ui, "Your journal says this engineer has barred you.");`
- L1106 · The steps you've done show once your journal lists your engineers (at your next login). — `crate::widgets::footnote(ui, "The steps you've done show once your journal lists your engineers (at your next login).");`
- L1110 · Higher grades — `crate::widgets::section(ui, "Higher grades");`
- L1111 · `crate::widgets::footnote(ui, &tidy(&e.reputation));`
- L1114 · Leads to — `crate::widgets::section(ui, "Leads to");`
- L1115 · `crate::widgets::footnote(ui, &tidy(&e.referral));`
- L1119 · Works on — `crate::widgets::section(ui, "Works on");`
- L1120 · `ui.add(egui::Label::new(RichText::new(offers.join(" · ")).color(pal::TEXT)).wrap());`

### referrer_standing

[Source lines 1127–1136](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/engineering.rs#L1127-L1136)

- L1129 · Unlocked · You're at grade {rank} with {}.
- L1130 · Unlocked · {} works for you.
- L1131 · {} isn't unlocked yet ({}).
- L1132 · You haven't heard of {} yet.

### odyssey

[Source lines 1153–1193](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/engineering.rs#L1153-L1193)

- L1156 · No Odyssey data — `empty(ui, icon::BACKPACK, "No Odyssey data", "");`
- L1161 · Suits · Weapons
- L1163 · `card(ui, title, |ui| {`
- L1164 · `for item in eng::odyssey_items().iter().filter(|i| i.kind == kind) {`
- L1166 · Upgrades — `crate::widgets::section(ui, "Upgrades");`
- L1167 · `crate::widgets::group(ui, |g| {`
- L1171 · Grade {grade}
- L1177 · Modifications — `crate::widgets::section(ui, "Modifications");`
- L1178 · `crate::widgets::group(ui, |g| {`
- L1185 · Goods, assets and data counted in your ship locker. — `crate::widgets::footnote(ui, "Goods, assets and data counted in your ship locker.");`

### synthesis

[Source lines 1194–1214](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/engineering.rs#L1194-L1214)

- L1203 · `card(ui, fam, |ui| {`
- L1204 · `crate::widgets::group(ui, |g| {`
- L1205 · `for r in eng::synthesis_recipes().iter().filter(|r| r.family == fam) {`

### recipe_row

[Source lines 1221–1317](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/engineering.rs#L1221-L1317)

- L1222 · `let short = cost.iter().filter(|i| have(&i.symbol) < i64::from(i.count)).count();`
- L1227 · {} Ready — `0 => ui.label(RichText::new(format!("{} Ready", icon::CHECK_CIRCLE)).color(pal::GOOD)),`
- L1228 · Short of 1 material — `1 => ui.label(RichText::new("Short of 1 material").color(pal::WARN)),`
- L1229 · Short of {n} materials — `n => ui.label(RichText::new(format!("Short of {n} materials")).color(pal::WARN)),`
- L1232 · `ui.add(egui::Label::new(RichText::new(name).color(pal::TEXT)).truncate());`
- L1234 · `ui.add(egui::Label::new(RichText::new(detail).size(size::FOOTNOTE).color(pal::DIM)).truncate());`

## Where to get and market sourcing

[pages/where_to_get.rs, lines 1–433](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/where_to_get.rs#L1-L433)

### button

[Source lines 103–112](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/where_to_get.rs#L103-L112)

- L103 · `pub fn button(&mut self, ui: &mut Ui, symbol: &str) {`
- L105 · Close · Where to get it

### panel

[Source lines 118–146](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/where_to_get.rs#L118-L146)

- L127 · Praetorium doesn't know where you are yet: jump or relog once. — `crate::widgets::footnote(ui, "Praetorium doesn't know where you are yet: jump or relog once.");`
- L132 · Retry search — `if self.key.as_ref() != Some(&key) || (failed && !self.local.busy() && !self.planets.busy() && crate::widgets::button(ui, "Retry search").clicked()) {`
- L140 · Praetorium has no record of where {name} comes from. — `crate::widgets::footnote(ui, &format!("Praetorium has no record of where {name} comes from."));`

### material

[Source lines 216–276](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/where_to_get.rs#L216-L276)

- L218 · `let kind = m.kind.label();`
- L220 · {kind} material trader — `crate::widgets::section(ui, &format!("{kind} material trader"));`
- L226 · · {p} pad
- L227 · {:.0} ly{pad}
- L230 · No {} material trader Praetorium knows of has a pad your ship fits.
- L232 · The market database isn't open.
- L235 · {} All {} traders — `if crate::widgets::button(ui, &format!("{} All {} traders", icon::STOREFRONT, kind.to_lowercase())).clicked() {`
- L239 · `crate::widgets::footnote(`
- L242 · {} The nearest Praetorium's market database knows (from the live feed, your journal and the Spansh import): a trader it hasn't heard of isn't here.
- L247 · Material traders — `crate::widgets::section(ui, "Material traders");`
- L248 · No material trader takes {} materials.
- L251 · Planets within {PLANETS_LY:.0} ly richest in it — `crate::widgets::section(ui, &format!("Planets within {PLANETS_LY:.0} ly richest in it"));`
- L257 · {:.0} ly · {:.1} % {}{g}
- L260 · {} of {} landable planets with it. — `quiet(ui, &format!("{} of {} landable planets with it.", p.list.len(), group(p.matched)));`
- L263 · Spansh knows no landable planet with {} within {PLANETS_LY:.0} ly.
- L264 · Spansh didn't answer: {e}
- L267 · `crate::widgets::footnote(`
- L269 · From Spansh, among the planets commanders scanned and shared. The share is the planet's own mix, as its scan shows it: what you find on the ground varies from spot to spot.
- L272 · {} Praetorium has no list of where each material drops. — `crate::widgets::footnote(ui, &format!("{} Praetorium has no list of where each material drops.", other_sources(m)));`

### commodity

[Source lines 277–334](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/where_to_get.rs#L277-L334)

- L279 · Markets that sell it — `crate::widgets::section(ui, "Markets that sell it");`
- L291 · The market database isn't open.
- L297 · No market Praetorium knows sold {} in the last {MARKET_AGE_H:.0} hours (with a pad your ship fits).
- L302 · {d}{} Cr · {} t · {age} ago
- L306 · Rings with hotspots for it — `crate::widgets::section(ui, "Rings with hotspots for it");`
- L308 · {:.0} ly · {} hotspot{}
- L313 · {} Where to buy it — `if crate::widgets::button(ui, &format!("{} Where to buy it", icon::STOREFRONT)).clicked() {`
- L317 · `if let Some(s) = signal.filter(|_| local.is_some_and(|l| !l.hotspots.is_empty()))`
- L318 · {} Mining hotspots — `&& crate::widgets::button(ui, &format!("{} Mining hotspots", icon::DIAMONDS_FOUR)).clicked()`
- L323 · `crate::widgets::footnote(`
- L326 · The nearest Praetorium's market database knows: markets as someone last reported them, and rings someone scanned. A market or ring nobody reported isn't here. A fleet carrier ({}) says who…

### rich_planets

[Source lines 335–346](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/where_to_get.rs#L335-L346)

- L339 · is_landable — `.filter("is_landable", filter::eq(true))`
- L340 · materials · name · value · comparison — `.filter("materials", json!([{ "name": material, "value": [0, 100], "comparison": "<=>" }]))`
- L341 · materials

### trade_words

[Source lines 347–355](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/where_to_get.rs#L347-L355)

- L349 · category {c} · the other categories
- L350 · the {} family · the other families
- L352 · There, any other {} material trades for it: from {own} at the usual rate, from {others} at six times the cost. — `format!("There, any other {} material trades for it: from {own} at the usual rate, from {others} at six times the cost.", m.kind.label().to_lowercase())`

### other_sources

[Source lines 356–365](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/where_to_get.rs#L356-L365)

- L358 · Raw materials are also mined: on planet surfaces with the SRV, and from asteroids.
- L359 · Manufactured materials are also salvaged: from signal sources, settlements and the ships you destroy.
- L360 · Encoded materials are also scanned: from ships, data points, signal sources and settlements.

### place

[Source lines 366–384](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/where_to_get.rs#L366-L384)

- L371 · {} {name} · Fleet carrier: its owner sets the prices and who may dock — `ui.label(RichText::new(format!("{} {name}", icon::ANCHOR)).color(pal::TEXT)).on_hover_text("Fleet carrier: its owner sets the prices and who may dock");`
- L375 · `ui.label(RichText::new(name).color(pal::TEXT));`
- L378 · Click to copy the system — `if ui.add(egui::Label::new(RichText::new(system).color(pal::ACCENT_SOFT)).sense(egui::Sense::click())).on_hover_text("Click to copy the system").clicked() {`
- L379 · `ui.ctx().copy_text(system.to_string());`
- L381 · `ui.label(RichText::new(figures).size(size::FOOTNOTE).color(pal::DIM));`

### searching

[Source lines 385–391](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/where_to_get.rs#L385-L391)

- L387 · `ui.spinner();`
- L388 · Looking… — `ui.label(RichText::new("Looking…").color(pal::DIM));`

### quiet

[Source lines 392–395](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/where_to_get.rs#L392-L395)

- L393 · `ui.add(egui::Label::new(RichText::new(text).color(pal::DIM)).wrap());`

### group

[Source lines 396–433](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/where_to_get.rs#L396-L433)

- L396 · `fn group(n: u64) -> String {`
