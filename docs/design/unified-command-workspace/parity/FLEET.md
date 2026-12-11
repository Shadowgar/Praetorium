# Fleet source items

These spans pin the alpha.14 interface at `fe76f6efac9a2bb06d1cc9a853518498a0929fdc`. Entries list literal labels, choices, messages and selected binding expressions. A source line with a formatter or generated row includes its underlying data, conditions, default state and available actions. The linked full span governs each item and captures dynamic values and branches that do not have a literal label. Short excerpts omit source formatting.

For each item, apply the destination row in the [mandatory UI parity register](../UI_PARITY_REGISTER.md). The same-page region and checks in that row apply to each linked span. Preserve original trigger/visibility and keyboard/pointer access. Runtime parity evidence is pending DESIGN-02.

## Ships and current/stored selection, Plan a loadout entry, Where to buy modes and offers

[pages/fleet.rs, lines 1–1312](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet.rs#L1-L1312)

### new

[Source lines 52–140](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet.rs#L52-L140)

- L55 · plan
- L59 · plan-fsd
- L64 · plan-new
- L65 · plan-defence · plan-weapons · plan-power · plan-travel · plan-compare
- L68 · plan-
- L70 · plan-hull
- L72 · python
- L74 · buy
- L79 · buy-build
- L83 · buy-one
- L86 · 6A Frame Shift Drive

### load_ship

[Source lines 195–210](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet.rs#L195-L210)

- L203 · No loadout recorded for this ship yet: fly it once and Praetorium captures the build.

### found

[Source lines 224–234](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet.rs#L224-L234)

- L227 · {} {e} Select Find stations to retry. — `ui.add(Label::new(RichText::new(format!("{} {e} Select Find stations to retry.", icon::WARNING_CIRCLE)).color(pal::BAD)).wrap());`

### show

[Source lines 235–303](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet.rs#L235-L303)

- L238 · Ships · Plan a loadout · Where to buy — `if let Some(t) = widgets::tabs(ui, st.tab, &[(Tab::Ships, "Ships"), (Tab::Plan, "Plan a loadout"), (Tab::Buy, "Where to buy")]) {`

### ships_tab

[Source lines 304–355](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet.rs#L304-L355)

- L306 · No ships yet · Your ships appear once the game records them: the one you fly when you start the game, the others when you open a shipyard. — `empty(ui, icon::ROCKET, "No ships yet", "Your ships appear once the game records them: the one you fly when you start the game, the others when you open a shipyard.");`
- L320 · `if crate::widgets::pill(ui, selected == Some(s.id), &name).clicked() {`
- L336 · {} ships · {} — `ui.label(RichText::new(format!("{} ships · {}", ships.len(), short_credits(gs.fleet.total_value()))).font(display(16.0)).color(pal::GOLD));`
- L337 · shiplist

### ship_tile

[Source lines 356–408](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet.rs#L356-L408)

- L370 · Active — `badge(ui, "Active", pal::GOOD);`
- L373 · Hot — `badge(ui, "Hot", pal::BAD);`
- L378 · {} · {pad} pad
- L381 · `ui.label(RichText::new(kind).color(pal::DIM));`
- L386 · `ui.label(RichText::new(short_credits(s.total_value())).color(pal::GOLD));`
- L393 · {} Left at {} · a place your journal doesn't name
- L394 · {} Not with you: your journal doesn't say where you left it
- L395 · {} In transit → {}
- L397 · Location unknown
- L399 · `ui.add(Label::new(RichText::new(loc).small().color(pal::DIM)).wrap());`

### slot_group

[Source lines 409–436](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet.rs#L409-L436)

- L411 · hardpoint
- L412 · tiny · Utility · Hardpoints
- L415 · armour · powerplant · mainengines · frameshiftdrive · lifesupport · powerdistributor · radar · fueltank
- L417 · Core internals
- L418 · slot · military
- L419 · Optional internals
- L421 · Other

### label

[Source lines 437–445](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet.rs#L437-L445)

- L437 · `fn label(self) -> String {`
- L439 · {} Plan changes
- L440 · {} Copy build
- L441 · {} EDSY
- L442 · {} Coriolis

### tip

[Source lines 446–457](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet.rs#L446-L457)

- L448 · Plan changes to this ship's modules and see what they come to (jump range, speed, shields, armour, power, cost), then find where to buy what's new
- L449 · Copy the build as the game records it, to paste into EDSY, Coriolis or Where to buy
- L450 · Open this exact build in edsy.org
- L451 · Open this exact build in coriolis.io

### build_buttons

[Source lines 458–478](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet.rs#L458-L478)

- L461 · `let r = ui.button(b.label());`
- L463 · `Some(tip) => r.on_hover_text(tip),`

### ship_detail

[Source lines 479–649](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet.rs#L479-L649)

- L481 · Loadout — `card(ui, "Loadout", |ui| {`
- L485 · `ui.add(Label::new(name).wrap());`
- L493 · `let buttons_w: f32 = BuildButton::ALL.iter().map(|b| ui.painter().layout_no_wrap(b.label(), font.clone(), pal::TEXT).size().x + pad + gap).sum();`
- L497 · `ui.label(name);`
- L502 · `ui.add(Label::new(name).wrap());`
- L507 · `Some(BuildButton::CopyBuild) => ui.ctx().copy_text(json.clone()),`
- L510 · `ui.ctx().open_url(egui::OpenUrl::new_tab(url));`
- L515 · `ui.ctx().open_url(egui::OpenUrl::new_tab(url));`
- L522 · shipstats
- L523 · Jump range — `kv_inline(ui, "Jump range", format!("{:.2} ly", s.max_jump_range));`
- L524 · Cargo — `kv_inline(ui, "Cargo", format!("{} t", s.cargo_capacity));`
- L525 · Fuel — `kv_inline(ui, "Fuel", format!("{:.0} t", s.fuel_main_capacity));`
- L527 · Hull value — `kv_inline(ui, "Hull value", short_credits(s.hull_value));`
- L528 · Modules — `kv_inline(ui, "Modules", short_credits(s.modules_value));`
- L529 · Rebuy — `kv_inline(ui, "Rebuy", short_credits(s.rebuy));`
- L531 · Unladen mass — `kv_inline(ui, "Unladen mass", format!("{:.1} t", s.unladen_mass));`
- L532 · Hull · {:.0}% — `kv_inline(ui, "Hull", format!("{:.0}%", s.hull_health * 100.0));`
- L533 · Loadout seen · never · %d %b %Y — `kv_inline(ui, "Loadout seen", if s.loadout_ts.is_zero() { "never".into() } else { s.loadout_ts.to_local_string("%d %b %Y") });`
- L536 · Landing pad — `kv_inline(ui, "Landing pad", match pad {`
- L537 · Large
- L538 · Medium
- L539 · Small
- L547 · Modules — `card(ui, "Modules", |ui| {`
- L548 · No loadout recorded for this ship yet — fly it once and Praetorium captures the full build. — `ui.label(RichText::new("No loadout recorded for this ship yet — fly it once and Praetorium captures the full build.").color(pal::DIM));`
- L552 · _cockpit · VesselVoice · Paint · Decal · Name · Bobble · Livery — `let mut modules: Vec<&ShipModule> = s.modules.iter().filter(|m| !m.item.contains("_cockpit") && !m.slot.eq_ignore_ascii_case("VesselVoice") && !m.slot.contains("Paint")…`
- L591 · `.column(Column::exact(slot_w).clip(true))`
- L592 · `.column(Column::exact(module_w).clip(true))`
- L593 · `.column(Column::exact(value_w))`
- L594 · `.column(Column::remainder().clip(true))`
- L595 · `.header(30.0, |mut h| {`
- L596 · Slot · Module · Value · Engineering
- L597 · `h.col(|ui| {`
- L606 · `row.col(|ui| {`
- L607 · `ui.add(egui::Label::new(RichText::new(&slots[i]).color(pal::DIM)).truncate());`
- L609 · `row.col(|ui| {`
- L613 · `row.col(|ui| {`
- L615 · `ui.label(RichText::new(&values[i]).color(pal::DIM));`
- L618 · `row.col(|ui| {`
- L621 · `badge(ui, bp, pal::PURPLE);`
- L623 · `badge(ui, x, pal::ACCENT);`
- L639 · {}: {:+.1}% — `ui.label(RichText::new(format!("{}: {:+.1}%", md.label, p)).color(col));`

### kv_inline

[Source lines 650–657](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet.rs#L650-L657)

- L650 · `fn kv_inline(ui: &mut Ui, k: &str, v: String) {`
- L651 · `ui.label(RichText::new(k).color(pal::DIM));`
- L652 · `ui.label(RichText::new(v).color(pal::TEXT));`

### buy_tab

[Source lines 658–702](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet.rs#L658-L702)

- L668 · `st.needs.iter_mut().filter(|n| !n.retired()).for_each(|n| n.buy = true);`
- L676 · buy
- L677 · A ship or module · A whole build — `widgets::segmented(ui, &mut st.mode, &[(Mode::One, "A ship or module"), (Mode::Build, "A whole build")]);`

### build_card

[Source lines 703–757](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet.rs#L703-L757)

- L705 · Build — `card(ui, "Build", |ui| paste_box(ui, gs, st));`
- L713 · `card_with(`
- L717 · Change · Paste another build or pick another ship — `change = widgets::button(ui, "Change").on_hover_text("Paste another build or pick another ship").clicked();`
- L718 · {} Coriolis · Open this build in coriolis.io: power, shields, jump range — `if ui.button(format!("{} Coriolis", icon::ARROW_SQUARE_OUT)).on_hover_text("Open this build in coriolis.io: power, shields, jump range").clicked()`
- L721 · `ui.ctx().open_url(egui::OpenUrl::new_tab(url));`
- L723 · {} EDSY · Open this build in edsy.org: power, shields, jump range — `if ui.button(format!("{} EDSY", icon::ARROW_SQUARE_OUT)).on_hover_text("Open this build in edsy.org: power, shields, jump range").clicked()`
- L726 · `ui.ctx().open_url(egui::OpenUrl::new_tab(url));`
- L730 · `let to_buy = st.needs.iter().filter(|n| n.selected_for_purchase()).count();`
- L731 · {to_buy} of {} to buy · from {} — `ui.label(RichText::new(format!("{to_buy} of {} to buy · from {}", st.needs.len(), st.source)).color(pal::DIM));`
- L733 · `footnote(ui, shopping::RETIRED_BUILD_SCOPE);`
- L736 · {} You have all of it already: the hull, and every module fitted on it or in your storage. Tick what you'd buy again, for a second ship like it, or plan changes to it on the Plan a loadout… — `ui.add(Label::new(RichText::new(format!("{} You have all of it already: the hull, and every module fitted on it or in your storage. Tick what you'd buy again, for a seco…`
- L742 · `widgets::section(ui, n.group.label());`
- L748 · Untick what you don't need to buy. Stations sell modules plain: engineer them afterwards. — `footnote(ui, "Untick what you don't need to buy. Stations sell modules plain: engineer them afterwards.");`

### need_row

[Source lines 758–786](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet.rs#L758-L786)

- L761 · `ui.label(RichText::new(name).color(pal::DIM));`
- L762 · `footnote(ui, shopping::RETIRED_ITEM_REASON);`
- L766 · `ui.checkbox(&mut n.buy, RichText::new(name).color(col));`
- L773 · `badge(ui, u.label(), pal::WARN).on_hover_text(u.explain());`
- L778 · Engineered in the build: stations sell the plain module, and engineers do the rest — `badge(ui, &e.join(" · "), pal::PURPLE).on_hover_text("Engineered in the build: stations sell the plain module, and engineers do the rest");`
- L781 · `ui.label(RichText::new(note).size(size::FOOTNOTE).color(pal::DIM));`

### paste_box

[Source lines 787–867](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet.rs#L787-L867)

- L789 · `Label::new(`
- L790 · Paste a ship build: exported from EDSY (OPS › Export… › SLEF) or Coriolis (name the build, then Export › SLEF), a link from EDSY or Coriolis that opens a build, or one of your ships' builds…
- L796 · Paste the build here
- L804 · pasted
- L814 · Read build
- L816 · pasted
- L830 · Or start from one of your ships — `ui.label(RichText::new("Or start from one of your ships").color(pal::DIM));`
- L846 · No recorded build yet. {WHEN_BUILDS_ARE_RECORDED} — `r.on_disabled_hover_text(format!("No recorded build yet. {WHEN_BUILDS_ARE_RECORDED}"));`
- L850 · `let unknown = mine.iter().filter(|s| s.loadout_json.is_none()).count();`
- L854 · None of your ships has a recorded build yet
- L855 · One of your ships has no recorded build yet, so it can't be picked
- L856 · {n} of your {} ships have no recorded build yet, so they can't be picked
- L858 · {which}. {WHEN_BUILDS_ARE_RECORDED} — `footnote(ui, &format!("{which}. {WHEN_BUILDS_ARE_RECORDED}"));`

### ship_label

[Source lines 868–876](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet.rs#L868-L876)

- L870 · {name} · {}
- L874 · The game writes a ship's modules to its journal only while you fly it (when you board it, log in in it or change its outfitting), and the journals Praetorium has read have none for ships yo…

### search_card

[Source lines 877–925](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet.rs#L877-L925)

- L879 · Find stations — `card(ui, "Find stations", |ui| {`
- L881 · Paste a build or pick one of your ships, and this finds the nearest stations that sell all of it: starports, outposts, settlements and fleet carriers. — `ui.add(Label::new(RichText::new("Paste a build or pick one of your ships, and this finds the nearest stations that sell all of it: starports, outposts, settlements and f…`
- L886 · {} {name}
- L895 · {} Searching… · {} Find stations
- L902 · `ui.spinner();`
- L903 · Spansh checks the nearest stations first, a page at a time — `ui.label(RichText::new("Spansh checks the nearest stations first, a page at a time").color(pal::DIM));`
- L906 · No searchable items selected
- L908 · Nothing ticked to buy
- L910 · `ui.label(RichText::new(message).color(pal::DIM));`
- L916 · `footnote(`
- L918 · Stations, prices and data dates come from Spansh, which players' tools keep up to date through EDDN; a station's list is only as new as the last visit by someone who shares data. Outfitting…
- L920 · Station data © Spansh (spansh.co.uk) — `ui.label(RichText::new("Station data © Spansh (spansh.co.uk)").size(size::CAPTION).color(pal::FAINT));`

### one_card

[Source lines 926–1007](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet.rs#L926-L1007)

- L928 · Find a ship or module — `card(ui, "Find a ship or module", |ui| {`
- L929 · Type what you want to buy and pick it from the list: Praetorium finds the nearest stations that sell it, starports, outposts, settlements and fleet carriers. — `ui.add(Label::new(RichText::new("Type what you want to buy and pick it from the list: Praetorium finds the nearest stations that sell it, starports, outposts, settlement…`
- L932 · buy-one · A ship or module: Anaconda, 6A FSD, gimballed multi-cannon…
- L956 · Your ship · Your {}
- L959 · `let current = |st: &BuyUi| st.item.filter(|i| i.name().eq_ignore_ascii_case(st.item_text.trim())).map(|item| {`
- L969 · {} Searching… · {} Find stations
- L984 · `ui.spinner();`
- L985 · Spansh checks the nearest stations first, a page at a time — `ui.label(RichText::new("Spansh checks the nearest stations first, a page at a time").color(pal::DIM));`
- L989 · `badge(ui, u.label(), pal::WARN).on_hover_text(u.explain());`
- L992 · Pick a ship or module first — `ui.label(RichText::new("Pick a ship or module first").color(pal::DIM));`
- L998 · `footnote(`
- L1000 · Stations, prices and data dates come from Spansh, which players' tools keep up to date through EDDN; a station's list is only as new as the last visit by someone who shares data. Fleet carr…
- L1002 · Station data © Spansh (spansh.co.uk) — `ui.label(RichText::new("Station data © Spansh (spansh.co.uk)").size(size::CAPTION).color(pal::FAINT));`

### pick_by_name

[Source lines 1008–1017](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet.rs#L1008-L1017)

- L1011 · Type a ship or module first.

### search_settings

[Source lines 1018–1034](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet.rs#L1018-L1034)

- L1021 · Near — `ui.label(RichText::new("Near").color(pal::DIM));`
- L1022 · `ui.add(TextEdit::singleline(&mut st.near).hint_text(gs.location.system.as_str()).desired_width(190.0).margin(egui::Margin::symmetric(10, 6)));`
- L1024 · {pad} pad · {who} lands on {} pads: stations without one are left out. — `Some(pad) => badge(ui, &format!("{pad} pad"), pal::GRAY).on_hover_text(format!("{who} lands on {} pads: stations without one are left out.", pad_word(pad))),`
- L1025 · Any pad · Praetorium doesn't know which ship you fly yet, so stations with any pad are listed: check a station's pads before you fly there. — `None if hull.is_none() => badge(ui, "Any pad", pal::GRAY).on_hover_text("Praetorium doesn't know which ship you fly yet, so stations with any pad are listed: check a sta…`
- L1026 · Pad unknown · searching large · The hull pad is unknown. The search requires a reported large pad as a conservative bound. — `None => badge(ui, "Pad unknown · searching large", pal::WARN).on_hover_text("The hull pad is unknown. The search requires a reported large pad as a conservative bound."),`
- L1028 · Fleet carriers · Carriers sell what their owner stocks, and they move. Those that let only the owner's friends or squadron dock are left out. — `widgets::toggle(ui, &mut st.carriers, "Fleet carriers").on_hover_text("Carriers sell what their owner stocks, and they move. Those that let only the owner's friends or s…`
- L1029 · Outfitting data no older than — `ui.label(RichText::new("Outfitting data no older than").color(pal::DIM));`
- L1030 · Any age · 30 days · 7 days — `widgets::segmented(ui, &mut st.max_age, &[(None, "Any age"), (Some(30), "30 days"), (Some(7), "7 days")]);`

### pad_word

[Source lines 1048–1056](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet.rs#L1048-L1056)

- L1050 · large
- L1051 · medium or large
- L1052 · any

### outcome

[Source lines 1057–1111](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet.rs#L1057-L1111)

- L1061 · Nearest to {from} that sell {} · Nearest to {from} that sell all {n} selected items
- L1062 · `ui.label(RichText::new(what).font(display(size::HEADLINE)).color(pal::GOLD));`
- L1066 · buy-one-stop
- L1071 · any of these {n} items
- L1072 · No station found · Spansh knows no station near {from} that sells {what}{}. Try without the data-age limit, with fleet carriers, or from another system. — `empty(ui, icon::STOREFRONT, "No station found", &format!("Spansh knows no station near {from} that sells {what}{}. Try without the data-age limit, with fleet carriers, o…`
- L1075 · No station near {from} sells all {n} selected items — `ui.label(RichText::new(format!("No station near {from} sells all {n} selected items")).font(display(size::HEADLINE)).color(pal::WARN));`
- L1078 · `let have: Vec<usize> = all.iter().copied().filter(|&i| first.sells(i)).collect();`
- L1079 · `let rest: Vec<usize> = all.iter().copied().filter(|&i| !first.sells(i)).collect();`
- L1083 · buy-stops
- L1085 · Two stops: {} sells {} of the {n}, and {}, {:.1} ly further, the rest. — `footnote(ui, &format!("Two stops: {} sells {} of the {n}, and {}, {:.1} ly further, the rest.", first.station, have.len(), second.station, second.distance_ly));`
- L1097 · buy-stops
- L1099 · {} sells {} of the {n}. No one station near it sells the rest, so the rows under it are the nearest seller of each other piece. — `footnote(ui, &format!("{} sells {} of the {n}. No one station near it sells the rest, so the rows under it are the nearest seller of each other piece.", first.station, h…`
- L1102 · {} No station Spansh knows near {from} sells: {}. — `ui.add(Label::new(RichText::new(format!("{} No station Spansh knows near {from} sells: {}.", icon::WARNING_CIRCLE, nowhere.join(", "))).color(pal::WARN)).wrap());`
- L1105 · {} more weren't looked up one by one (at most {} are). — `footnote(ui, &format!("{} more weren't looked up one by one (at most {} are).", out.not_looked_up, shopping::SINGLES));`

### arx_note

[Source lines 1112–1120](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet.rs#L1112-L1120)

- L1117 · {} Spansh lists no credit price for the {} at these stations: it may still be sold for ARX only (early access), so the totals leave it out. — `ui.add(Label::new(RichText::new(format!("{} Spansh lists no credit price for the {} at these stations: it may still be sold for ARX only (early access), so the totals le…`

### pad_clause

[Source lines 1121–1137](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet.rs#L1121-L1137)

- L1123 · with a large pad
- L1124 · with a medium or large pad

### offers_table

[Source lines 1138–1183](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet.rs#L1138-L1183)

- L1146 · `.column(Column::remainder().at_least(150.0).clip(true))`
- L1147 · `.column(Column::initial(72.0))`
- L1148 · `.column(Column::initial(78.0))`
- L1149 · `.column(Column::initial(92.0))`
- L1150 · `.column(Column::initial(68.0))`
- L1151 · `.header(28.0, |mut h| {`
- L1152 · Station · Distance · Data · Price
- L1153 · `h.col(|ui| widgets::th(ui, t));`
- L1159 · `body.row(12.0 + 18.0 * lines as f32, |mut row| {`
- L1160 · `row.col(|ui| station_cell(ui, r, q));`
- L1161 · `row.col(|ui| {`
- L1162 · `ui.label(RichText::new(&r.distance).color(pal::TEXT));`
- L1164 · `row.col(|ui| {`
- L1166 · When Spansh last had this station's outfitting list (the shipyard too, for a hull) — `ui.label(RichText::new(age).color(col)).on_hover_text("When Spansh last had this station's outfitting list (the shipyard too, for a hull)");`
- L1168 · `row.col(|ui| price_cell(ui, r, q));`
- L1169 · `row.col(|ui| {`
- L1170 · Plot a route there on the Navigation page
- L1173 · Open on Spansh: everything this station sells
- L1174 · `ui.ctx().open_url(egui::OpenUrl::new_tab(nexus_spansh::station_url(r.offer.market_id)));`

### stats_line

[Source lines 1184–1205](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet.rs#L1184-L1205)

- L1188 · {} sold a different mount or another hull's bulkheads
- L1191 · {} carriers let only friends or their squadron dock
- L1194 · {} have no {} pad
- L1196 · over 10,000
- L1197 · Spansh matched {matched} stations by module name; the nearest {} were checked one by one
- L1202 · `footnote(ui, &line);`

### station_cell

[Source lines 1206–1237](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet.rs#L1206-L1237)

- L1211 · Fleet carrier: its owner stocks it, and it moves
- L1213 · Planetary port or settlement
- L1217 · {mark}{} — `let name = ui.add(Label::new(RichText::new(format!("{mark}{}", o.station)).color(pal::TEXT)).truncate());`
- L1218 · Station
- L1219 · {kind}. {tip} — `name.on_hover_text(if tip.is_empty() { kind.to_string() } else { format!("{kind}. {tip}") });`
- L1224 · Click to copy the system — `if ui.add(Label::new(RichText::new(sys).size(size::CAPTION).color(pal::DIM)).truncate().sense(Sense::click())).on_hover_text("Click to copy the system").clicked() {`
- L1225 · `ui.ctx().copy_text(o.system.clone());`
- L1228 · Spansh last saw the station in this state: its services may be down — `badge(ui, state, pal::WARN).on_hover_text("Spansh last saw the station in this state: its services may be down");`
- L1232 · Buy {} here — `ui.add(Label::new(RichText::new(format!("Buy {} here", list_or_count(&names))).size(size::CAPTION).color(pal::ACCENT_SOFT)).truncate()).on_hover_text(names.join("\n"));`

### price_cell

[Source lines 1238–1249](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet.rs#L1238-L1249)

- L1241 · `let label = ui.label(RichText::new(price).color(pal::GOLD));`
- L1244 · A hull without a credit price may be sold for ARX only (early access).
- L1245 · {unpriced} of these have no price on Spansh, so the total leaves them out.{why} — `label.on_hover_text(format!("{unpriced} of these have no price on Spansh, so the total leaves them out.{why}"));`

### list_or_count

[Source lines 1250–1260](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet.rs#L1250-L1260)

- L1252 · nothing
- L1254 · {a} and {b}
- L1255 · {a}, {b} and {c}
- L1256 · these {}

### data_age

[Source lines 1261–1312](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet.rs#L1261-L1312)

- L1262 · unknown
- L1265 · today
- L1266 · {days} d ago
- L1267 · {} wk ago
- L1268 · {} mo ago
- L1269 · {} y ago

## Plan a loadout builder, draft/import/save and relevant controls

[pages/fleet/plan.rs, lines 1–1513](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan.rs#L1-L1513)

### begin

[Source lines 91–111](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan.rs#L91-L111)

- L95 · `self.base = base.filter(|_| ship.is_some());`
- L96 · `let ship = ship.filter(|_| self.base.is_some());`
- L100 · your {}
- L101 · a new {hull}

### open_saved

[Source lines 112–127](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan.rs#L112-L127)

- L114 · The saved build \u{201c}{}\u{201d} can't be read.
- L118 · This version of Praetorium has no figures for the {} yet.
- L121 · `let ship = b.ship.and_then(|id| gs.fleet.ships.get(&id)).filter(|s| s.ship_type.eq_ignore_ascii_case(&plan.hull));`

### demo_fsd

[Source lines 128–137](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan.rs#L128-L137)

- L130 · FrameShiftDrive
- L131 · special_fsd_heavy · FSD_LongRange

### show_panel

[Source lines 138–160](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan.rs#L138-L160)

- L140 · defence
- L141 · weapons
- L142 · power
- L143 · travel
- L144 · compare
- L154 · anaconda

### start_pasted

[Source lines 171–184](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan.rs#L171-L184)

- L173 · That build can't be read.
- L174 · That build can't be read.
- L176 · This version of Praetorium has no figures for the {} yet.
- L179 · a pasted build

### new_hull

[Source lines 212–216](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan.rs#L212-L216)

- L213 · {}, as a shipyard sells it · A new {} · New hull

### lower_first

[Source lines 223–232](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan.rs#L223-L232)

- L224 · A new · Your
- L226 · {}{rest}

### plan_of

[Source lines 233–242](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan.rs#L233-L242)

- L234 · No recorded build for your {} yet: the game writes a ship's modules to its journal only while you fly it. Fly it once and it can be planned.
- L235 · This ship's recorded build can't be read.
- L236 · This ship's recorded build can't be read.
- L238 · This version of Praetorium has no figures for the {} yet.

### show

[Source lines 243–358](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan.rs#L243-L358)

- L245 · plan-start
- L256 · plan
- L257 · `out = header(ui, gs, st, hull, &plan, &figures);`
- L260 · `let again = |c: &Option<CompareWith>| c.as_ref().and_then(|c| c.pick.clone()).filter(|p| matches!(p, Pick::Saved(n) if n.eq_ignore_ascii_case(&name)));`
- L269 · This build includes a historical Kill Warrant Scanner. It was removed in Law & Disorder. — `widgets::footnote(ui, "This build includes a historical Kill Warrant Scanner. It was removed in Law & Disorder.");`
- L275 · {} No figures for {}: newer than this version's data, so their mass, power and the rest aren't counted. — `ui.add(Label::new(RichText::new(format!("{} No figures for {}: newer than this version's data, so their mass, power and the rest aren't counted.", icon::WARNING, names.j…`
- L304 · `panels::tabs(ui, &mut panel);`
- L314 · `panels::overview(ui, hull, &figures, before.as_ref(), owned, game.filter(|_| as_now));`
- L337 · `PowerEdit::Priority(slot, g) => p.fitted.iter_mut().filter(|f| f.slot == slot).for_each(|f| f.priority = g),`
- L338 · `PowerEdit::On(slot, on) => p.fitted.iter_mut().filter(|f| f.slot == slot).for_each(|f| f.on = on),`
- L349 · `footnote(`
- L351 · Hull, module and engineering figures come from EDCD's coriolis-data (October 2026), summed the way the game sums them: an unengineered Kestrel Mk II comes to the unladen mass and jump range…

### start

[Source lines 359–382](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan.rs#L359-L382)

- L373 · Every hull — `card(ui, "Every hull", |ui| {`
- L374 · Sort them by price, speed, shields, armour, mass or slots; a ship's name starts a plan from it as a shipyard sells it. — `ui.add(Label::new(RichText::new("Sort them by price, speed, shields, armour, mass or slots; a ship's name starts a plan from it as a shipyard sells it.").color(pal::DIM)…`
- L376 · `if let Some(h) = hulls::table(ui) {`

### saved_card

[Source lines 383–507](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan.rs#L383-L507)

- L384 · Your saved builds — `card(ui, "Your saved builds", |ui| {`
- L395 · plan-rename
- L396 · plan-saved — `widgets::table(ui, "plan-saved", |t| {`
- L398 · `.column(widgets::flex_column(160.0))`
- L399 · `.column(egui_extras::Column::initial(150.0).at_least(110.0))`
- L400 · `.column(egui_extras::Column::initial(110.0).at_least(96.0))`
- L401 · `.column(egui_extras::Column::exact(180.0).resizable(false))`
- L402 · `.header(28.0, |mut h| {`
- L403 · Build · Ship · Saved
- L404 · `h.col(|ui| widgets::th(ui, t));`
- L412 · `row.col(|ui| match &mut st.renaming {`
- L414 · `let edit = ui.add(egui::TextEdit::singleline(text).id(field(i)).desired_width(ui.available_width() - 8.0));`
- L424 · `ui.add(Label::new(RichText::new(&b.name).color(pal::TEXT)).truncate());`
- L427 · `row.col(|ui| {`
- L428 · , planned from your {}
- L429 · {}{mine} — `ui.add(Label::new(b.hull()).truncate()).on_hover_text(format!("{}{mine}", b.hull()));`
- L431 · `row.col(|ui| {`
- L432 · %d %b %Y — `ui.label(RichText::new(nexus_journal::Timestamp(b.saved).to_local_string("%d %b %Y")).color(pal::DIM));`
- L434 · `row.col(|ui| {`
- L439 · {} Delete · Delete this saved build for good — `if widgets::button(ui, &format!("{} Delete", icon::TRASH)).on_hover_text("Delete this saved build for good").clicked() {`
- L442 · Keep — `if widgets::button(ui, "Keep").clicked() {`
- L450 · Rename — `if widgets::button(ui, "Rename").clicked() {`
- L453 · Cancel — `if widgets::button(ui, "Cancel").clicked() {`
- L458 · Open · Plan from this build — `if widgets::button(ui, "Open").on_hover_text("Plan from this build").clicked() {`
- L461 · Rename
- L464 · `ui.memory_mut(|m| m.request_focus(field(i)));`
- L466 · Delete
- L481 · Saved on this computer, in Praetorium's data folder (builds.json), with the engineering planned for each. — `footnote(ui, "Saved on this computer, in Praetorium's data folder (builds.json), with the engineering planned for each.");`

### start_card

[Source lines 508–578](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan.rs#L508-L578)

- L509 · Plan a loadout — `card(ui, "Plan a loadout", |ui| {`
- L510 · Plan a ship's modules and see what they come to as you change them: jump range, speed, shields, armour, power, mass and cost. Then find the stations that sell what you'd buy. — `ui.add(Label::new(RichText::new("Plan a ship's modules and see what they come to as you change them: jump range, speed, shields, armour, power, mass and cost. Then find…`
- L512 · Start from a new hull — `ui.label(RichText::new("Start from a new hull").font(display(size::CALLOUT)));`
- L517 · plan-hull · Type a ship: Python, Mandalay, Type-9…
- L521 · `.filter(|h| k.is_empty() || nexus_data::commodities::name_key(&h.name).contains(&k))`
- L522 · {} pad · {}
- L533 · `let mut mine: Vec<&Ship> = gs.fleet.ships.values().filter(|s| s.loadout_json.is_some()).collect();`
- L537 · Or plan changes to one of your ships — `ui.label(RichText::new("Or plan changes to one of your ships").font(display(size::CALLOUT)));`
- L543 · `if widgets::pill(ui, false, &super::ship_label(s)).clicked() {`
- L553 · {without} more of your ships have no recorded build: the game writes a ship's modules to its journal only while you fly it. Fly one once and it appears here. — `footnote(ui, &format!("{without} more of your ships have no recorded build: the game writes a ship's modules to its journal only while you fly it. Fly one once and it ap…`
- L557 · Or paste a build — `ui.label(RichText::new("Or paste a build").font(display(size::CALLOUT)));`
- L559 · A SLEF export from EDSY or Coriolis, a link from either that opens a build, or a build copied on the Ships tab

### header

[Source lines 579–629](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan.rs#L579-L629)

- L579 · `fn header(ui: &mut Ui, gs: &GameState, st: &mut PlanUi, hull: &Hull, plan: &Plan, f: &Figures) -> Option<PlanOut> {`
- L584 · `ui.label(RichText::new(&hull.name).font(display(22.0)));`
- L585 · {} pad — `badge(ui, &format!("{} pad", hull.pad), pal::GRAY);`
- L588 · \u{201c}{name}\u{201d}
- L591 · changes to {}
- L596 · `ui.label(RichText::new(what.join(" · ")).color(pal::DIM));`
- L602 · {} Where to buy it · Find the nearest stations that sell what you'd buy for this build: what you don't have already, on a ship of yours of this type or in your storage — `if widgets::primary_button(ui, &format!("{} Where to buy it", icon::STOREFRONT)).on_hover_text("Find the nearest stations that sell what you'd buy for this build: what y…`
- L603 · planned ({})
- L605 · {} Save · Keep this build on this computer, with the engineering planned for it, to open, compare or share later — `if widgets::button(ui, &format!("{} Save", icon::FLOPPY_DISK)).on_hover_text("Keep this build on this computer, with the engineering planned for it, to open, compare or…`
- L612 · {} Undo changes · Back to {} · \u{201c}{n}\u{201d} as it was saved — `if st.start.is_some() && st.plan.as_ref() != st.start.as_ref() && widgets::button(ui, &format!("{} Undo changes", icon::ARROW_COUNTER_CLOCKWISE)).on_hover_text(format!("…`
- L615 · Start over · Pick another hull, ship or saved build — `reset = widgets::button(ui, "Start over").on_hover_text("Pick another hull, ship or saved build").clicked();`

### build_choices

[Source lines 630–648](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan.rs#L630-L648)

- L633 · `for b in st.builds.list.iter().filter(|b| !others_only || st.saved_as.as_deref() != Some(b.name.as_str())) {`
- L634 · Ship
- L635 · {} (saved) · Saved build · {}
- L638 · `let mut mine: Vec<&Ship> = gs.fleet.ships.values().filter(|s| s.loadout_json.is_some() && known(&s.ship_type) && !(others_only && Some(s.id) == st.ship)).collect();`
- L642 · Your {} · Your ship, as the game last reported it · Your ship {ident}, as the game last reported it

### compare_options

[Source lines 649–660](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan.rs#L649-L660)

- L652 · Your ship, as the game last reported it
- L654 · A new {} · As a shipyard sells it

### target_options

[Source lines 661–668](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan.rs#L661-L668)

- L663 · Hardness {:.0}

### resolve

[Source lines 669–687](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan.rs#L669-L687)

- L675 · {}, saved ({}) · {} (saved)
- L681 · Your {}

### compare_panel

[Source lines 694–731](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan.rs#L694-L731)

- L696 · Compare with — `card(ui, "Compare with", |ui| {`
- L697 · Put the plan beside your ship as it is, the hull as a shipyard sells it, a saved build or another of your ships. — `ui.add(Label::new(RichText::new("Put the plan beside your ship as it is, the hull as a shipyard sells it, a saved build or another of your ships.").color(pal::DIM)).wrap…`
- L702 · plan-compare-with
- L712 · Side by side — `card(ui, "Side by side", |ui| match fitting::figures_with(&with.plan, setup) {`
- L719 · This plan beside {} — `ui.add(Label::new(RichText::new(format!("This plan beside {}", lower_first(&label))).color(pal::DIM)).wrap());`
- L721 · `compare::table(ui, figures, &label, &with.short, &theirs);`
- L722 · Green where this plan does better, red where it does worse. Both at the same pips, cargo, fuel and discount. — `footnote(ui, "Green where this plan does better, red where it does worse. Both at the same pips, cargo, fuel and discount.");`
- L725 · This version of Praetorium has no figures for that hull. — `ui.label(RichText::new("This version of Praetorium has no figures for that hull.").color(pal::DIM));`

### default_name

[Source lines 732–737](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan.rs#L732-L737)

- L733 · `let stem = st.ship.and_then(|id| gs.fleet.ships.get(&id)).map(|s| s.name.trim().to_string()).filter(|n| !n.is_empty()).unwrap_or_else(|| hull.name.clone());`
- L734 · {stem} {n}

### save_row

[Source lines 738–786](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan.rs#L738-L786)

- L745 · Save as — `ui.label(RichText::new("Save as").color(pal::DIM));`
- L746 · A name for this build — `let edit = ui.add(egui::TextEdit::singleline(name).hint_text("A name for this build").desired_width(260.0));`
- L749 · {} Save
- L752 · Cancel — `cancel = widgets::button(ui, "Cancel").clicked();`
- L761 · {} Saving replaces your saved build \u{201c}{}\u{201d}. — `ui.label(RichText::new(format!("{} Saving replaces your saved build \u{201c}{}\u{201d}.", icon::INFO, name.trim())).size(size::FOOTNOTE).color(pal::WARN));`
- L765 · That name belongs to another saved build. Choose a different name.
- L780 · `if let Some(p) = failed.or_else(|| st.builds.problem.clone().filter(|_| st.save_name.is_some())) {`

### share_menu

[Source lines 787–816](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan.rs#L787-L816)

- L788 · {} Share {} · Open this build in EDSY or Coriolis, or copy it — `let button = widgets::button(ui, &format!("{} Share {}", icon::SHARE_NETWORK, icon::CARET_DOWN)).on_hover_text("Open this build in EDSY or Coriolis, or copy it");`
- L791 · {glyph} {text} — `let item = |ui: &mut Ui, glyph: &str, text: &str, tip: &str| ui.add(egui::Button::new(RichText::new(format!("{glyph} {text}")).size(size::CALLOUT).color(pal::TEXT)).fram…`
- L792 · Open in EDSY · Opens edsy.org in your browser with this build
- L795 · `ui.ctx().open_url(egui::OpenUrl::new_tab(url));`
- L797 · Open in Coriolis · Opens coriolis.io in your browser with this build
- L800 · `ui.ctx().open_url(egui::OpenUrl::new_tab(url));`
- L802 · Copy build · The game's own Loadout format, which EDSY, Coriolis and Where to buy read
- L803 · `ui.ctx().copy_text(loadout.to_string());`
- L805 · Copy SLEF · The format EDSY and Coriolis export builds in, with Praetorium as the app it came from
- L808 · `ui.ctx().copy_text(text);`
- L811 · With the engineering on its modules, and the engineering planned here at the rolls you set, as the game writes engineering. — `ui.add(Label::new(RichText::new("With the engineering on its modules, and the engineering planned here at the rolls you set, as the game writes engineering.").size(size:…`

### slots

[Source lines 817–907](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan.rs#L817-L907)

- L820 · Bulkheads — `card(ui, "Bulkheads", |ui| {`
- L825 · +{:.0} % armour · {:.0} t · {}
- L826 · `if widgets::pill(ui, current, &b.name).on_hover_text(tip).clicked() && !current {`
- L830 · `match st.start.as_ref().filter(|s| s.bulkheads == b.symbol) {`
- L850 · Armour
- L853 · Planned: G{} {}
- L854 · G{grade} {}, as the game reported it
- L855 · None
- L857 · Engineering
- L858 · Armour
- L867 · Core internals · Optional internals · Hardpoints · Utility mounts
- L868 · `let in_group: Vec<&SlotDef> = hull.slots.iter().filter(|s| kinds.contains(&s.kind)).collect();`
- L873 · `card(ui, title, |ui| {`
- L886 · `let was = st.start.as_ref().and_then(|b| b.module_in(&s.name)).filter(|w| pick.as_deref() == Some(w.item.as_str())).cloned();`

### disclosure_row

[Source lines 908–931](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan.rs#L908-L931)

- L920 · `ui.label(RichText::new(caption).size(size::CAPTION).color(pal::DIM));`
- L921 · `ui.add(Label::new(value).truncate());`

### slot_label

[Source lines 932–942](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan.rs#L932-L942)

- L934 · slot · Optional · size {}
- L935 · Military · size {}
- L936 · {} · size {}
- L937 · {} · size {}

### slot_row

[Source lines 943–997](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan.rs#L943-L997)

- L955 · `ui.label(RichText::new(slot_label(s)).size(size::CAPTION).color(pal::DIM));`
- L962 · `ui.label(name);`
- L964 · New — `badge(ui, "New", pal::ACCENT);`
- L968 · Planned engineering: the figures include it, rolled as set · Planned engineering: this version's data has no figures for it, so it adds up its materials but doesn't change the figures
- L969 · Plan: G{} {} — `badge(ui, &format!("Plan: G{} {}", g.grade, nexus_data::engineering::blueprint_name(&f.item, &g.blueprint)), pal::ACCENT).on_hover_text(tip);`
- L972 · G{grade} {} · Engineered, as the game reported it: the figures use its engineered values. A different module here would be plain. — `badge(ui, &format!("G{grade} {}", nexus_data::engineering::blueprint_name(&f.item, bp)), pal::PURPLE).on_hover_text("Engineered, as the game reported it: the figures use…`
- L977 · No figures · This module is newer than the figures in this version of Praetorium: its mass, power and the rest aren't counted. — `badge(ui, "No figures", pal::WARN).on_hover_text("This module is newer than the figures in this version of Praetorium: its mass, power and the rest aren't counted.");`
- L981 · `ui.add(Label::new(RichText::new(figure_line(&Live::new(f, m))).size(size::CAPTION).color(pal::DIM)).truncate());`
- L985 · Empty — `ui.label(RichText::new("Empty").color(pal::FAINT));`

### figure_line

[Source lines 998–1036](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan.rs#L998-L1036)

- L1002 · fsd · optimal mass {:.0} t, {:.1} t of fuel a jump · optmass · maxfuel
- L1003 · pgen
- L1004 · optimal mass {:.0} t · optmass
- L1005 · bsg · psg · optimal mass {:.0} t · optmass
- L1006 · weapons {:.0} MJ, {:.1} MW · wepcap · weprate
- L1007 · {:.0} t of fuel · fuel
- L1008 · +{:.1} % shields · shieldboost
- L1009 · ghrp · mahr · +{:.0} armour · hullreinforcement
- L1010 · gfsb · +{:.2} ly a jump · jumpboost
- L1011 · gsrp · +{:.0} MJ shields · shieldaddition
- L1012 · cargo · {:.0} t of cargo · cargo
- L1013 · fuel · {:.0} t of fuel · fuel
- L1014 · passengers · {:.0} passengers · passengers
- L1016 · damage · {:.1} damage a second
- L1020 · mass · power
- L1021 · {mass:.1} t · {power:.2} MW — `let parts = [main, if mass > 0.0 { format!("{mass:.1} t") } else { String::new() }, if power > 0.0 { format!("{power:.2} MW") } else { String::new() }];`
- L1022 · `parts.into_iter().filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" · ")`

### goal_picker

[Source lines 1037–1117](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan.rs#L1037-L1117)

- L1038 · `let blueprints: Vec<_> = nexus_data::engineering::blueprints_for_module(item).into_iter().filter(|b| b.merc_module.is_none()).collect();`
- L1043 · Engineering to plan — `widgets::section(ui, "Engineering to plan");`
- L1046 · None — `if widgets::pill(ui, goal.is_none(), "None").clicked() && goal.is_some() {`
- L1051 · `if widgets::pill(ui, on, &bp.name).clicked() && !on {`
- L1069 · To grade — `ui.label(RichText::new("To grade").color(pal::DIM));`
- L1070 · `let labels: Vec<String> = (bp.min_grade()..=bp.max_grade()).map(|n| format!("G{n}")).collect();`
- L1071 · `let options: Vec<(u8, &str)> = (bp.min_grade()..=bp.max_grade()).zip(labels.iter().map(String::as_str)).collect();`
- L1074 · `if widgets::segmented(ui, &mut grade, &options) {`
- L1078 · Rolled · How far through the grade's range its rolls get: 100 % is a full roll, the most the grade gives — `ui.label(RichText::new("Rolled").color(pal::DIM)).on_hover_text("How far through the grade's range its rolls get: 100 % is a full roll, the most the grade gives");`
- L1080 · %
- L1090 · Experimental — `ui.label(RichText::new("Experimental").color(pal::DIM));`
- L1091 · None — `if widgets::pill(ui, g.experimental.is_none(), "None").clicked() && g.experimental.is_some() {`
- L1096 · `if widgets::pill(ui, on, &x.name).clicked() && !on {`
- L1104 · {} This version's data has no figures for this blueprint at this grade: it adds up its materials, but the figures stay as they are. — `ui.add(Label::new(RichText::new(format!("{} This version's data has no figures for this blueprint at this grade: it adds up its materials, but the figures stay as they a…`
- L1105 · `} else if let Some(x) = g.experimental.as_deref().filter(|x| !fitting::effect_has_figures(x)) {`
- L1108 · {} {name} changes what the figures here don't show (how the weapon behaves), so it adds up its materials only. — `ui.add(Label::new(RichText::new(format!("{} {name} changes what the figures here don't show (how the weapon behaves), so it adds up its materials only.", icon::INFO)).si…`

### figure_spec

[Source lines 1118–1169](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan.rs#L1118-L1169)

- L1120 · optmass · Optimal mass
- L1121 · maxfuel · Fuel a jump
- L1122 · mass · Mass
- L1123 · integrity · Integrity
- L1124 · power · Power draw
- L1125 · boot · Boot time
- L1126 · optmul · Optimal multiplier · %
- L1127 · pgen · Power
- L1128 · eff · Heat efficiency
- L1129 · engcap · Engines capacity
- L1130 · engrate · Engines recharge
- L1131 · wepcap · Weapons capacity
- L1132 · weprate · Weapons recharge
- L1133 · syscap · Systems capacity
- L1134 · sysrate · Systems recharge
- L1135 · kinres · Kinetic resistance · %
- L1136 · thermres · Thermal resistance · %
- L1137 · explres · Explosive resistance · %
- L1138 · causres · Caustic resistance · %
- L1139 · shieldboost · Shield boost · %
- L1140 · shieldaddition · Shields added
- L1141 · hullboost · Hull boost · %
- L1142 · hullreinforcement · Hull reinforcement
- L1143 · regen · Regeneration
- L1144 · brokenregen · Broken regeneration
- L1145 · distdraw · Distributor draw
- L1146 · damage · Damage
- L1147 · rof · Rate of fire
- L1148 · thermload · Thermal load
- L1149 · clip · Clip
- L1150 · ammo · Reserve
- L1151 · reload · Reload
- L1152 · range · Range
- L1153 · falloff · Falloff from
- L1154 · piercing · Armour piercing
- L1155 · shotspeed · Shot speed
- L1156 · jitter · Jitter
- L1157 · burst · Burst
- L1158 · burstrof · Burst rate of fire
- L1159 · fuel · Fuel
- L1160 · cargo · Cargo
- L1161 · shieldreinforcement · Shield cell charge
- L1162 · duration · Duration
- L1163 · spinup · Spin-up

### exact_figures

[Source lines 1170–1203](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan.rs#L1170-L1203)

- L1172 · damage
- L1173 · range — `let figures: Vec<_> = fitting::goal_figures(item, g).into_iter().filter(|(k, ..)| weapon || k != "range").filter_map(|(k, v, base)| figure_spec(&k).map(|s| (k, v, base,…`
- L1179 · Its figures · As rolled. Type a module's real values, as the game shows them, to plan from it: a value typed replaces what the roll works out, until the blueprint, grade, roll or effect changes. — `ui.label(RichText::new("Its figures").color(pal::DIM)).on_hover_text("As rolled. Type a module's real values, as the game shows them, to plan from it: a value typed repl…`
- L1180 · plan-goal-figures
- L1186 · `let mut exact: Vec<(String, f64)> = g.exact.iter().filter(|(x, _)| x != k).cloned().collect();`
- L1191 · from {:.*}{unit} — `ui.label(RichText::new(format!("from {:.*}{unit}", *decimals, base * scale)).size(size::FOOTNOTE).color(pal::FAINT));`
- L1192 · Back to the roll's value
- L1193 · `out = Some(Goal { exact: g.exact.iter().filter(|(x, _)| x != k).cloned().collect(), ..g.clone() });`

### engineers_line

[Source lines 1204–1244](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan.rs#L1204-L1244)

- L1207 · Unlocked — `let unlocked = |name: &str| status(name).filter(|s| s.progress.eq_ignore_ascii_case("Unlocked"));`
- L1219 · G{grade} from — `ui.label(RichText::new(format!("G{grade} from")).color(pal::DIM));`
- L1221 · no engineer this version knows of — `ui.label(RichText::new("no engineer this version knows of").color(pal::WARN));`
- L1227 · : unlocked{} · , grade {r} with you
- L1228 · : unlocked, grade {} with you so far
- L1230 · : not met yet
- L1234 · (G{} for you)
- L1237 · {mark}{}{below}{}
- L1238 · {}{place}{how} — `ui.label(RichText::new(text).color(col)).on_hover_text(format!("{}{place}{how}", e.engineer));`

### module_list

[Source lines 1245–1328](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan.rs#L1245-L1328)

- L1257 · Filter: 5A, gimballed, scoop…
- L1259 · Empty this slot — `if s.kind != SlotKind::Core && widgets::button(ui, "Empty this slot").clicked() {`
- L1262 · {} Where to buy it · Find the nearest stations that sell the module in this slot — `if widgets::button(ui, &format!("{} Where to buy it", icon::STOREFRONT)).on_hover_text("Find the nearest stations that sell the module in this slot").clicked() {`
- L1268 · `let words: Vec<String> = st.filter.split_whitespace().map(nexus_data::commodities::name_key).filter(|w| !w.is_empty()).collect();`
- L1270 · `let taken: Vec<&[&str]> = plan.fitted.iter().filter(|f| !f.slot.eq_ignore_ascii_case(&s.name)).filter_map(|f| fitting::module(&f.item)).filter_map(fitting::one_per_ship)…`
- L1274 · `.filter(|m| fitting::one_per_ship(m).is_none_or(|kind| !taken.contains(&kind)))`
- L1275 · `.filter(|m| words.iter().all(|w| nexus_data::commodities::name_key(&m.display_name()).contains(w.as_str())))`
- L1280 · Nothing that fits here matches. — `ui.label(RichText::new("Nothing that fits here matches.").color(pal::DIM));`
- L1285 · plan-list
- L1290 · `widgets::section(ui, &kind);`
- L1303 · `ui.label(RichText::new(short_credits(m.cost as i64)).color(pal::GOLD));`
- L1310 · `ui.add(Label::new(RichText::new(figure_line(&Live::new(&plain, m))).size(size::CAPTION).color(pal::DIM)).truncate());`
- L1316 · `Some(d) => r.on_hover_text(d.as_str()),`

### materials_card

[Source lines 1334–1371](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan.rs#L1334-L1371)

- L1343 · Materials for the engineering — `card(ui, "Materials for the engineering", |ui| {`
- L1344 · `let short = need.iter().filter(|(s, n)| have(s) < *n).count();`
- L1345 · You have all {} materials · Short of {short} of {} materials
- L1348 · plan-materials
- L1351 · `ui.label(nexus_data::engineering::Ingredient { symbol: symbol.clone(), count: *n }.name());`
- L1354 · {} short — `ui.label(RichText::new(format!("{} short", n - h)).color(pal::WARN));`
- L1356 · `ui.label("");`
- L1362 · `footnote(`
- L1364 · Each planned blueprint from the grade above the one the module has of it, {} rolls a grade as the Engineering page plans, and each new experimental effect. The figures include planned engin…

### whats_new

[Source lines 1372–1513](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan.rs#L1372-L1513)

- L1389 · `let new_bh = now_bh.filter(|b| was_bh.is_some_and(|w| w.symbol != b.symbol));`
- L1393 · What's new · What to buy
- L1394 · `card_with(`
- L1398 · {} Find stations · Search Where to buy for stations that sell it — `if anything && widgets::button(ui, &format!("{} Find stations", icon::MAGNIFYING_GLASS)).on_hover_text("Search Where to buy for stations that sell it").clicked() {`
- L1399 · planned ({source})
- L1404 · No other modules yet: open a slot and pick one. — `ui.label(RichText::new("No other modules yet: open a slot and pick one.").color(pal::DIM));`
- L1409 · `ui.label(RichText::new(icon::PLUS).color(pal::GOOD));`
- L1411 · `ui.label(RichText::new(short_credits(price as i64)).color(pal::GOLD));`
- L1413 · `ui.add(Label::new(name).truncate());`
- L1420 · `ui.label(RichText::new(icon::MINUS).color(pal::DIM));`
- L1421 · `ui.add(Label::new(RichText::new(name).color(pal::DIM)).truncate());`
- L1427 · {} with its standard modules — `row(ui, format!("{} with its standard modules", hull.name), price);`
- L1431 · {} bulkheads — `row(ui, format!("{} bulkheads", b.name), b.cost * keep);`
- L1436 · `row(ui, outfitting::display_name(&f.item), price);`
- L1439 · {} bulkheads come out
- L1442 · {} comes out
- L1446 · {:.0}\u{a0}% off list prices · list prices
- L1449 · `footnote(`
- L1452 · Find stations takes the build to Where to buy, which leaves out what's fitted on your ship of this type or in your storage.
- L1454 · Find stations takes the build to Where to buy, which leaves out what a new hull comes with and what you have already: in your storage, or on a ship of yours of this type.

## Plan a loadout side panels and measured figures

[pages/fleet/plan/panels.rs, lines 1–837](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan/panels.rs#L1-L837)

### tabs

[Source lines 34–44](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan/panels.rs#L34-L44)

- L34 · `pub fn tabs(ui: &mut Ui, panel: &mut Panel) {`
- L35 · Overview · Defence · Weapons · Power & heat · Travel · Compare — `if let Some(p) = widgets::tabs(ui, *panel, &[(Panel::Overview, "Overview"), (Panel::Defence, "Defence"), (Panel::Weapons, "Weapons"), (Panel::Power, "Power & heat"), (Pa…`

### setup_bar

[Source lines 45–84](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan/panels.rs#L45-L84)

- L49 · Pips · Systems, engines, weapons: a click moves a pip there, as the game's buttons do. Systems pips harden the shields and recharge them, engine pips speed the ship and its turns, weapon pips rech… — `bar.field("Pips", "Systems, engines, weapons: a click moves a pip there, as the game's buttons do. Systems pips harden the shields and recharge them, engine pips speed t…`
- L53 · Discount · Stations in some systems sell ships and modules for less than their list price: the hull's and modules' prices, and the rebuy, are worked out at this discount. — `bar.field("Discount", "Stations in some systems sell ships and modules for less than their list price: the hull's and modules' prices, and the rebuy, are worked out at t…`
- L55 · %
- L62 · Cargo carried · Tonnes in the hold: the jump range and speed below are for this much — `bar.field("Cargo carried", "Tonnes in the hold: the jump range and speed below are for this much", |ui| {`
- L71 · Fuel · Tonnes in the tanks: the jump range and speed below are for this much — `bar.field("Fuel", "Tonnes in the tanks: the jump range and speed below are for this much", |ui| {`

### pips

[Source lines 85–133](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan/panels.rs#L85-L133)

- L89 · SYS · ENG · WEP
- L91 · {name}: {value} pips. Click to move a pip here — `let resp = resp.on_hover_text(format!("{name}: {value} pips. Click to move a pip here")).on_hover_cursor(egui::CursorIcon::PointingHand);`
- L113 · Reset · Two pips each — `if widgets::button(ui, "Reset").on_hover_text("Two pips each").clicked() && *pips != Pips::default() {`

### diff

[Source lines 134–145](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan/panels.rs#L134-L145)

- L141 · {}{d:.prec$}{unit}

### overview

[Source lines 146–209](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan/panels.rs#L146-L209)

- L147 · The game reports {what:.decimals$}{unit} for this ship
- L148 · Compared with the ship as it is · Compared with the hull as a shipyard sells it
- L153 · Selected fuel and cargo at {:.1} t
- L154 · Game-reference maximum {:.2} ly
- L158 · Unavailable · Requires a supported, powered frame shift drive and known ship mass.
- L160 · Jump range
- L165 · Speed · Four engine pips at the selected payload
- L168 · Shields
- L170 · Shield cells add {:.0} MJ
- L172 · Shields · None · No shield generator fitted, or it's switched off
- L175 · Armour
- L177 · Modules protected {:.0} % · Hardness {:.0}
- L182 · Mass
- L183 · Selected {:.1} t · full tanks and hold {:.1} t
- L184 · Cargo {:.0} t · fuel {:.0} t{} · · {:.0} passengers
- L192 · Firepower · {sdps:.1} DPS
- L193 · {} weapons · {:.1} DPS while the clips last
- L199 · Cost
- L200 · Hull {} · modules {}{} · , {:.0}\u{a0}% off
- L201 · Rebuy {}{} · · ammunition {}
- L203 · The game values this ship at {}, rebuy {} — `game.filter(|g| g.value > 0).map(|g| format!("The game values this ship at {}, rebuy {}", short_credits(g.value), short_credits(g.rebuy))).unwrap_or_default(),`

### boost_line

[Source lines 210–226](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan/panels.rs#L210-L226)

- L212 · More than these thrusters can move
- L215 · Boost unavailable: requires known hull and powered distributor figures.
- L218 · Can't boost: the power distributor's engines capacitor holds {:.0} MJ, a boost takes {:.0} MJ
- L221 · Boost {boost:.0} m/s, every {t:.1} s at {} engine pips
- L222 · Boost {boost:.0} m/s

### drain_line

[Source lines 227–234](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan/panels.rs#L227-L234)

- L229 · All firing, the weapons capacitor lasts {t:.0} s at {} weapon pips
- L230 · All firing, the weapons capacitor keeps up at {} weapon pips

### res_line

[Source lines 246–254](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan/panels.rs#L246-L254)

- L247 · Kinetic\u{a0}{:.0}\u{a0}% · thermal\u{a0}{:.0}\u{a0}% · explosive\u{a0}{:.0}\u{a0}%
- L249 · · caustic\u{a0}{:.0}\u{a0}%

### facts

[Source lines 255–267](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan/panels.rs#L255-L267)

- L258 · `ui.label(RichText::new(*k).color(pal::DIM));`
- L259 · `ui.label(v);`

### tile

[Source lines 268–282](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan/panels.rs#L268-L282)

- L269 · `card_tinted(ui, glyph, title, tint, |ui| {`
- L271 · `ui.label(RichText::new(value).font(display(24.0)).color(pal::TEXT));`
- L273 · `ui.label(RichText::new(text).font(display(size::CALLOUT)).color(col)).on_hover_text(compared);`
- L276 · `for l in lines.iter().filter(|l| !l.is_empty()) {`
- L277 · `ui.add(Label::new(RichText::new(l).size(size::FOOTNOTE).color(pal::DIM)).wrap());`

### power_tile

[Source lines 283–300](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan/panels.rs#L283-L300)

- L284 · Power — `card_tinted(ui, icon::LIGHTNING, "Power", pal::WARN, |ui| {`
- L289 · `widgets::bar(ui, (f.power_deployed / plant) as f32, col, 8.0, None);`
- L290 · Deployed {:.0} % · retracted {:.0} % — `ui.add(Label::new(RichText::new(format!("Deployed {:.0} % · retracted {:.0} %", f.power_deployed / plant * 100.0, f.power_retracted / plant * 100.0)).size(size::FOOTNOTE…`
- L292 · More than the power plant makes: the lowest priority groups switch off when you deploy hardpoints. See Power & heat. — `ui.add(Label::new(RichText::new("More than the power plant makes: the lowest priority groups switch off when you deploy hardpoints. See Power & heat.").size(size::FOOTNO…`

### defence

[Source lines 301–314](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan/panels.rs#L301-L314)

- L306 · Shields — `card_tinted(ui, icon::SHIELD, "Shields", pal::BLUE, |ui| {`
- L307 · No shield generator fitted, or it's switched off. — `ui.label(RichText::new("No shield generator fitted, or it's switched off.").color(pal::DIM));`

### shields_card

[Source lines 315–344](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan/panels.rs#L315-L344)

- L316 · Shields — `card_tinted(ui, icon::SHIELD, "Shields", pal::BLUE, |ui| {`
- L317 · `ui.label(RichText::new(format!("{:.0} MJ", s.strength)).font(display(24.0)));`
- L318 · generator {:.0}
- L320 · boosters {:.0}
- L323 · Guardian reinforcement {:.0}
- L326 · and {:.0} MJ of shield cells
- L328 · `ui.add(Label::new(RichText::new(capitalise(&parts.join(" · "))).size(size::FOOTNOTE).color(pal::DIM)).wrap());`
- L331 · plan-shield-types
- L332 · Kinetic
- L333 · Thermal
- L334 · Explosive
- L335 · Absolute
- L336 · MJ to break at {sys} systems pips
- L338 · never at these pips
- L339 · Regenerates {:.1} MJ/s, {:.1} MJ/s while broken — `ui.add(Label::new(RichText::new(format!("Regenerates {:.1} MJ/s, {:.1} MJ/s while broken", s.regen, s.broken_regen)).color(pal::TEXT)).wrap());`
- L340 · Half to full in {} · broken back to half in {} — `ui.add(Label::new(RichText::new(format!("Half to full in {} · broken back to half in {}", when(s.recharge), when(s.recover))).color(pal::TEXT)).wrap());`
- L341 · At {sys} systems pips: they harden the shields by {:.0} % on top of their resistances and refill the systems capacitor the shields regenerate from. Coming back from broken takes 16 seconds… — `footnote(ui, &format!("At {sys} systems pips: they harden the shields by {:.0} % on top of their resistances and refill the systems capacitor the shields regenerate from…`

### armour_card

[Source lines 345–368](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan/panels.rs#L345-L368)

- L346 · Armour — `card_tinted(ui, icon::SHIELD_CHEVRON, "Armour", pal::GRAY, |ui| {`
- L347 · `ui.label(RichText::new(format!("{:.0}", f.armour)).font(display(24.0)));`
- L350 · plan-armour-types
- L351 · Kinetic
- L352 · Thermal
- L353 · Explosive
- L354 · Caustic
- L355 · Absolute
- L356 · Damage to destroy the hull
- L358 · Hardness {:.0}: weapons that pierce less do less to the hull
- L360 · Module reinforcements take {:.0} % of the damage to modules, {:.0} in all
- L363 · `ui.add(Label::new(RichText::new(l).color(pal::TEXT)).wrap());`

### damage_grid

[Source lines 369–383](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan/panels.rs#L369-L383)

- L371 · Damage · Resistance
- L376 · `ui.label(*name);`
- L377 · {:.1} % — `ui.label(RichText::new(format!("{:.1} %", res * 100.0)).color(if *res < 0.0 { pal::BAD } else { pal::TEXT }));`
- L378 · {total:.0} · all of it — `ui.label(if total.is_finite() { format!("{total:.0}") } else { "all of it".into() });`

### weapons

[Source lines 395–523](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan/panels.rs#L395-L523)

- L397 · Weapons — `card(ui, "Weapons", |ui| {`
- L398 · No weapons fitted. — `ui.label(RichText::new("No weapons fitted.").color(pal::DIM));`
- L405 · `let parts = [`
- L406 · kinetic
- L407 · thermal
- L408 · explosive
- L409 · absolute
- L410 · caustic
- L414 · Firepower — `card_tinted(ui, icon::CROSSHAIR, "Firepower", pal::BAD, |ui| {`
- L415 · {sdps:.1} DPS — `ui.label(RichText::new(format!("{sdps:.1} DPS")).font(display(24.0)));`
- L416 · Over time, reloads included; {dps:.1} DPS while the clips last — `ui.add(Label::new(RichText::new(format!("Over time, reloads included; {dps:.1} DPS while the clips last")).size(size::FOOTNOTE).color(pal::DIM)).wrap());`
- L418 · `let bars: Vec<(f64, Color32)> = parts.iter().filter(|p| p.0 > 0.0).map(|p| (p.0, p.1)).collect();`
- L420 · {} {:.0} % — `let text: Vec<String> = parts.iter().filter(|p| p.0 > 0.0).map(|p| format!("{} {:.0} %", p.2, p.0 / sdps.max(1e-9) * 100.0)).collect();`
- L421 · `ui.add(Label::new(RichText::new(capitalise(&text.join(" · "))).size(size::FOOTNOTE).color(pal::DIM)).wrap());`
- L425 · Weapons capacitor — `card_tinted(ui, icon::BATTERY_HIGH, "Weapons capacitor", pal::WARN, |ui| {`
- L429 · Keeps up
- L431 · `ui.label(RichText::new(lasts).font(display(24.0)));`
- L432 · {:.0} MJ, refilling {:.1} MJ/s at {} weapon pips; all firing draws {:.1} MJ/s — `ui.add(Label::new(RichText::new(format!("{:.0} MJ, refilling {:.1} MJ/s at {} weapon pips; all firing draws {:.1} MJ/s", w.capacity, w.recharge, pips_text(f.setup.pips.w…`
- L437 · Each weapon — `card(ui, "Each weapon", |ui| {`
- L438 · `let rows = &f.weapons;`
- L441 · `let columns: Vec<Column> = if narrow {`
- L446 · Weapon · DPS · Draw · Ammunition · Weapon · DPS · Draw · Heat · Range · Ammunition — `let heads: &[&str] = if narrow { &["Weapon", "DPS", "Draw", "Ammunition"] } else { &["Weapon", "DPS", "Draw", "Heat", "Range", "Ammunition"] };`
- L447 · plan-weapons — `widgets::table(ui, "plan-weapons", |t| {`
- L450 · `t = t.column(c);`
- L452 · `t.header(28.0, |mut h| {`
- L454 · `h.col(|ui| widgets::th(ui, t));`
- L463 · `ui.add(Label::new(top).truncate());`
- L464 · `ui.add(Label::new(RichText::new(under).size(size::CAPTION).color(pal::DIM)).truncate());`
- L471 · Full damage to {:.0} m, then less and less to {:.0} m
- L473 · Full damage to {:.0} m
- L475 · `row.col(|ui| {`
- L477 · \n{falls} — `two(ui, outfitting::display_name(&w.item), under).on_hover_text(format!("{} · {}{}", outfitting::display_name(&w.item), outfitting::slot_display(&w.slot), if narrow && !…`
- L479 · `row.col(|ui| {`
- L480 · {:.1} while the clip lasts, {:.2} shots a second — `ui.label(format!("{:.1}", w.sustained_dps)).on_hover_text(format!("{:.1} while the clip lasts, {:.2} shots a second", w.dps, w.rate));`
- L482 · `row.col(|ui| {`
- L484 · {:.1} heat · Draw on the weapons capacitor, MJ a second, and heat a second, while firing — `two(ui, format!("{:.2}", w.eps), format!("{:.1} heat", w.hps)).on_hover_text("Draw on the weapons capacitor, MJ a second, and heat a second, while firing");`
- L486 · `ui.label(format!("{:.2}", w.eps));`
- L490 · `row.col(|ui| {`
- L491 · `ui.label(format!("{:.1}", w.hps));`
- L493 · `row.col(|ui| {`
- L495 · full to {:.0}\u{a0}m — `two(ui, format!("{:.0}\u{a0}m", w.range), format!("full to {:.0}\u{a0}m", w.falloff)).on_hover_text(falls.clone());`
- L497 · `ui.label("—");`
- L501 · `row.col(|ui| {`
- L503 · · {}\u{a0}reload
- L504 · Clip {:.0}, reserve {:.0}{}{} · : {} of firing · , reloading in {}
- L506 · {}{reload}
- L507 · Unlimited · clip {:.0}{reload}
- L508 · Unlimited — `None => ui.label("Unlimited"),`
- L511 · `r.on_hover_text(whole);`
- L517 · DPS over time, reloads included; draw on the weapons capacitor in MJ a second and heat a second, while firing; the range it reaches and how far its damage stays full; clip and reserve, how… — `footnote(ui, "DPS over time, reloads included; draw on the weapons capacitor in MJ a second and heat a second, while firing; the range it reaches and how far its damage…`

### span

[Source lines 524–530](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan/panels.rs#L524-L530)

- L525 · {secs:.0}\u{a0}s

### against_card

[Source lines 531–605](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan/panels.rs#L531-L605)

- L533 · Against a target — `card(ui, "Against a target", |ui| {`
- L534 · Pick a ship as a shipyard sells it, a saved build or one of yours: how long your weapons take to break its shields and destroy its hull. — `ui.add(Label::new(RichText::new("Pick a ship as a shipyard sells it, a saved build or one of yours: how long your weapons take to break its shields and destroy its hull.…`
- L537 · A ship: Anaconda, Python, Federal Corvette…
- L540 · plan-target
- L550 · `ui.label(RichText::new(label).font(display(size::CALLOUT)));`
- L553 · None
- L554 · {:.0} MJ, broken in {}
- L555 · {:.0} MJ, nothing gets through
- L558 · {:.0}, then destroyed in {}
- L559 · {:.0}, nothing gets through
- L566 · plan-target-facts
- L567 · Shields
- L568 · On its shields · {:.1} damage a second
- L569 · Hull
- L570 · On its hull · {:.1} a second, hardness {:.0}
- L571 · In all · Never, with these weapons
- L574 · Your weapons capacitor lasts {} at {} weapon pips: past that, weapons that draw on it fire slower.
- L581 · `if let Some(t) = w.time_to_empty.filter(|t| *t < end) {`
- L582 · {} after {}
- L588 · Out of ammunition first, and stopped from then: {}.
- L589 · Every weapon firing and hitting at full damage, reloads included, until its ammunition runs out, against its resistances and two systems pips; its shields don't regenerate meanwhile, and sh… — `footnote(ui, &format!("Every weapon firing and hitting at full damage, reloads included, until its ammunition runs out, against its resistances and two systems pips; its…`

### power

[Source lines 606–698](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan/panels.rs#L606-L698)

- L608 · Power by priority — `card_tinted(ui, icon::LIGHTNING, "Power by priority", pal::WARN, |ui| {`
- L610 · The power plant makes {:.1} MW. When the ship draws more, the highest-numbered groups switch off first, so give what you can't lose a low number. Each group counts what it and the groups be… — `ui.add(Label::new(RichText::new(format!("The power plant makes {:.1} MW. When the ship draws more, the highest-numbered groups switch off first, so give what you can't l…`
- L615 · plan-power-groups
- L616 · Group
- L617 · Of the plant, deployed
- L618 · Retracted
- L619 · Deployed
- L624 · `ui.label(RichText::new(format!("{}", i + 1)).color(pal::DIM));`
- L627 · `widgets::bar(ui, (g.deployed / plant).min(1.0) as f32, col, 8.0, None);`
- L636 · Deployed, the ship draws more than the plant makes: groups {first_off} to 5 switch off. — `ui.add(Label::new(RichText::new(format!("Deployed, the ship draws more than the plant makes: groups {first_off} to 5 switch off.")).color(pal::BAD)).wrap());`
- L640 · Modules — `card(ui, "Modules", |ui| {`
- L641 · CargoHatch · Cargo hatch
- L644 · power
- L648 · plan-power — `widgets::table(ui, "plan-power", |t| {`
- L650 · `.column(widgets::flex_column(120.0))`
- L651 · `.column(Column::exact(52.0))`
- L652 · `.column(Column::exact(100.0))`
- L653 · `.column(Column::exact(58.0))`
- L654 · `.header(28.0, |mut h| {`
- L655 · Module · Group
- L656 · `h.col(|ui| widgets::th(ui, t));`
- L662 · `row.col(|ui| {`
- L666 · `ui.label(RichText::new(outfitting::slot_display(slot)).size(size::CAPTION).color(pal::DIM));`
- L669 · `row.col(|ui| {`
- L670 · {power:.2} — `ui.label(format!("{power:.2}"));`
- L672 · `row.col(|ui| {`
- L676 · CargoHatch
- L679 · `row.col(|ui| {`
- L682 · Always · Core modules stay on — `ui.label(RichText::new("Always").color(pal::FAINT)).on_hover_text("Core modules stay on");`
- L686 · `if widgets::switch(ui, &mut v).changed() {`
- L687 · CargoHatch

### heat_card

[Source lines 699–723](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan/panels.rs#L699-L723)

- L701 · Heat — `card_tinted(ui, icon::THERMOMETER, "Heat", pal::BAD, |ui| {`
- L702 · Holds {:.0} — `ui.label(RichText::new(format!("Holds {:.0}", h.capacity)).font(display(24.0)));`
- L703 · , {:.1} % of what it holds
- L704 · The power plant makes {:.1} heat a second retracted, {:.1} deployed (what's drawn × its heat efficiency)
- L706 · Every weapon firing adds {:.1} a second{}
- L709 · A shield cell adds {:.0} at once{}
- L712 · {} heat sinks to vent it
- L715 · `ui.add(Label::new(RichText::new(l).color(pal::TEXT)).wrap());`
- L717 · How fast a hull sheds heat isn't in this data, so the heat level over time and the time to overheat aren't worked out. — `footnote(ui, "How fast a hull sheds heat isn't in this data, so the heat level over time and the time to overheat aren't worked out.");`

### selected_speed

[Source lines 724–735](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan/panels.rs#L724-L735)

- L727 · Too heavy
- L728 · Selected mass {:.1} t exceeds the thrusters' {:.1} t limit.
- L730 · {speed:.0} m/s
- L731 · Unavailable · Requires supported, powered thrusters, a valid mass curve and known ship mass.

### travel

[Source lines 736–837](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan/panels.rs#L736-L837)

- L739 · Jump range — `card_tinted(ui, icon::ARROW_FAT_RIGHT, "Jump range", pal::ACCENT, |ui| {`
- L741 · Requires a supported, powered frame shift drive and known ship mass. — `ui.label("Requires a supported, powered frame shift drive and known ship mass.");`
- L744 · `ui.label(RichText::new(format!("{:.2} ly", f.range_carrying)).font(display(24.0)));`
- L745 · With {:.0} t of cargo and {:.1} t of fuel — `ui.add(Label::new(RichText::new(format!("With {:.0} t of cargo and {:.1} t of fuel", f.selected_cargo, f.selected_fuel)).size(size::FOOTNOTE).color(pal::DIM)).wrap());`
- L747 · plan-jump
- L748 · The game's maximum
- L749 · Full tank, empty hold
- L750 · Full tank, full hold
- L751 · On one tank
- L752 · Fuel a jump, at most
- L761 · Neutron star, ×{}
- L762 · White dwarf, ×{}
- L767 · Basic FSD injection, +25\u{a0}% · Standard, +50\u{a0}% · Premium, +100\u{a0}%
- L769 · One jump boosted
- L770 · plan-jump-boost
- L773 · The Guardian FSD booster's {:.2} ly are added after the boost, not multiplied with the drive's range: the lower reading, as it isn't settled here whether the game boosts them too.
- L776 · How far a white dwarf supercharges this drive isn't known here.
- L779 · `footnote(ui, &notes.join(" "));`
- L785 · Speed — `card_tinted(ui, icon::GAUGE, "Speed", pal::CYAN, |ui| {`
- L794 · `ui.label(RichText::new(headline).font(display(24.0)));`
- L796 · `footnote(ui, &warning);`
- L799 · At {} engine pips, with what's carried — `ui.add(Label::new(RichText::new(format!("At {} engine pips, with what's carried", pips_text(eng))).size(size::FOOTNOTE).color(pal::DIM)).wrap());`
- L802 · plan-speed-pips
- L803 · Pips
- L808 · `ui.label(RichText::new("m/s").color(pal::DIM));`
- L810 · `ui.label(format!("{s:.0}"));`
- L815 · `ui.add(Label::new(RichText::new(boost_line(f, f.speed_by_pips[4], f.boost_carrying)).color(pal::TEXT)).wrap());`
- L816 · Turns: pitch {:.1}°/s, yaw {:.1}°/s, roll {:.1}°/s — `ui.add(Label::new(RichText::new(format!("Turns: pitch {:.1}°/s, yaw {:.1}°/s, roll {:.1}°/s", f.pitch, f.yaw, f.roll)).color(pal::TEXT)).wrap());`
- L820 · Mass and hold — `card_tinted(ui, icon::SCALES, "Mass and hold", pal::MINT, |ui| {`
- L821 · `ui.label(RichText::new(format!("{:.1} t", f.unladen_mass)).font(display(24.0)));`
- L822 · Unladen: hull and modules, no fuel or cargo — `ui.add(Label::new(RichText::new("Unladen: hull and modules, no fuel or cargo").size(size::FOOTNOTE).color(pal::DIM)).wrap());`
- L824 · plan-mass
- L825 · The hull alone
- L826 · Selected mass with fuel and cargo
- L827 · Laden, full tanks and hold
- L828 · Cargo
- L829 · Fuel
- L830 · Passengers
- L831 · Crew seats
- L832 · Mass lock factor

## Compare list, values and deltas

[pages/fleet/plan/compare.rs, lines 1–222](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan/compare.rs#L1-L222)

### group

[Source lines 41–51](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan/compare.rs#L41-L51)

- L41 · `fn group(&self) -> &'static str {`
- L43 · Your ship
- L44 · As a shipyard sells it
- L45 · Saved builds
- L46 · Your ships

### rows

[Source lines 52–67](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan/compare.rs#L52-L67)

- L56 · `for c in choices.iter().filter(|c| k.is_empty() || nexus_data::commodities::name_key(&c.label).contains(&k)) {`
- L57 · `let group = c.pick.group();`

### unique

[Source lines 68–96](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan/compare.rs#L68-L96)

- L69 · `let labels: Vec<String> = choices.iter().map(|c| c.label.clone()).collect();`
- L71 · `if labels.iter().filter(|l| **l == c.label).count() > 1`

### write

[Source lines 97–104](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan/compare.rs#L97-L104)

- L99 · {v:.decimals$}{unit}

### change

[Source lines 105–113](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan/compare.rs#L105-L113)

- L108 · {sign}{:.decimals$}{unit}
- L109 · {sign}{}

### table

[Source lines 124–222](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan/compare.rs#L124-L222)

- L124 · `pub fn table(ui: &mut Ui, ours: &Figures, label: &str, short: &str, theirs: &Figures) {`
- L131 · `let rows = [`
- L132 · Jump range (max)
- L133 · Jump range, laden
- L134 · On one tank
- L135 · Top speed
- L136 · Boost
- L137 · Shields
- L138 · Armour
- L139 · Firepower · \u{a0}DPS
- L140 · Power to spare
- L141 · Unladen mass
- L142 · Cargo
- L143 · Fuel
- L144 · Cost
- L145 · Rebuy
- L148 · The game's own maximum: no cargo, fuel for one jump
- L149 · A full tank and a full hold
- L150 · Jumping on one full tank until it runs dry
- L151 · Four engine pips at the selected fuel and cargo
- L152 · Four engine pips at the selected fuel and cargo
- L153 · Generator, boosters and Guardian reinforcement
- L154 · Hull points
- L155 · Damage a second over time, reloads included
- L156 · What the power plant makes less what the ship draws with its hardpoints deployed
- L157 · Hull and modules, no fuel or cargo
- L160 · Hull and modules, at the discount set on Overview
- L161 · 5 % of the cost
- L165 · plan-compare — `widgets::table(ui, "plan-compare", |t| {`
- L167 · `.column(widgets::flex_column(110.0))`
- L168 · `.column(Column::exact(v))`
- L169 · `.column(Column::exact(v))`
- L170 · `.column(Column::exact(v))`
- L171 · `.header(30.0, |mut h| {`
- L172 · This plan · This plan · Difference · This plan less the other
- L173 · `h.col(|ui| {`
- L174 · `let r = ui.add(Label::new(RichText::new(t).font(display(size::FOOTNOTE)).color(pal::DIM)).truncate());`
- L176 · `r.on_hover_text(tip);`
- L185 · `row.col(|ui| {`
- L186 · `let name = ui.add(Label::new(RichText::new(r.name).color(pal::DIM)).truncate());`
- L187 · `if let Some(tip) = tips.get(i).filter(|t| !t.is_empty()) {`
- L188 · `name.on_hover_text(*tip);`
- L197 · `row.col(|ui| {`
- L198 · Unavailable — `ui.label(if available(ours) { r.unit.write(r.ours) } else { "Unavailable".into() });`
- L200 · `row.col(|ui| {`
- L201 · Unavailable — `ui.label(if available(theirs) { r.unit.write(r.theirs) } else { "Unavailable".into() });`
- L203 · `row.col(|ui| {`
- L209 · Same — `ui.label(RichText::new("Same").color(pal::FAINT));`
- L217 · `ui.label(RichText::new(r.unit.change(d)).color(col));`

## Available hull and hull slot comparison table

[pages/fleet/plan/hulls.rs, lines 1–117](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan/hulls.rs#L1-L117)

### Declarations and enclosing branches

[Source lines 1–12](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan/hulls.rs#L1-L12)

- L10 · plan-hulls — `const TABLE: &str = "plan-hulls";`

### hardpoints

[Source lines 18–28](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan/hulls.rs#L18-L28)

- L19 · `let count = |kind: SlotKind, size: u8| h.slots.iter().filter(|s| s.kind == kind && s.size == size).count();`
- L20 · huge · large · medium · small · {} {name} — `let mut parts: Vec<String> = [(4, "huge"), (3, "large"), (2, "medium"), (1, "small")].iter().filter(|(s, _)| count(SlotKind::Hardpoint, *s) > 0).map(|(s, name)| format!(…`
- L22 · No hardpoints
- L24 · `let utility = h.slots.iter().filter(|s| s.kind == SlotKind::Utility).count();`
- L25 · {} · {utility} utility

### internals

[Source lines 29–39](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan/hulls.rs#L29-L39)

- L31 · `let mut v: Vec<u8> = h.slots.iter().filter(|s| s.kind == kind).map(|s| s.size).collect();`
- L36 · Sizes {}{} · · military {military}

### capacity

[Source lines 40–45](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan/hulls.rs#L40-L45)

- L41 · `let s: Vec<_> = h.slots.iter().filter(|s| kinds.contains(&s.kind)).collect();`

### table

[Source lines 46–117](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan/hulls.rs#L46-L117)

- L46 · `pub fn table(ui: &mut Ui) -> Option<&'static Hull> {`
- L47 · `let rows = fitting::hulls();`
- L63 · `widgets::table(ui, TABLE, |t| {`
- L65 · `.column(widgets::flex_column(130.0))`
- L66 · `.column(Column::initial(80.0).at_least(72.0))`
- L67 · `.column(Column::initial(84.0).at_least(76.0))`
- L68 · `.column(Column::initial(62.0).at_least(56.0))`
- L69 · `.column(Column::initial(62.0).at_least(56.0))`
- L70 · `.column(Column::initial(62.0).at_least(56.0))`
- L71 · `.column(Column::initial(66.0).at_least(60.0))`
- L72 · `.column(Column::initial(66.0).at_least(60.0))`
- L73 · `.header(30.0, |mut h| {`
- L74 · Ship · Price · Speed · Shields · Armour · Mass · Weapons · Internals
- L75 · `h.col(|ui| widgets::th_sort(ui, t, i as u8, &mut sort, TABLE, desc));`
- L81 · `row.col(|ui| {`
- L84 · Plan a {} from the modules a shipyard sells it with — `let name = ui.add(Label::new(RichText::new(&h.name).color(pal::ACCENT_SOFT)).truncate().sense(Sense::click())).on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_t…`
- L88 · {} · {} pad — `ui.add(Label::new(RichText::new(format!("{} · {} pad", h.manufacturer, h.pad)).size(size::CAPTION).color(pal::DIM)).truncate());`
- L91 · `row.col(|ui| {`
- L92 · `ui.label(RichText::new(short_credits(shipyard_price(h) as i64)).color(pal::GOLD));`
- L94 · `row.col(|ui| {`
- L95 · Top speed and boost the hull is rated for, m/s — `ui.label(format!("{:.0} / {:.0}", h.speed, h.boost)).on_hover_text("Top speed and boost the hull is rated for, m/s");`
- L97 · `row.col(|ui| {`
- L98 · `ui.label(format!("{:.0}", h.base_shield));`
- L100 · `row.col(|ui| {`
- L101 · `ui.label(format!("{:.0}", h.base_armour));`
- L103 · `row.col(|ui| {`
- L106 · `row.col(|ui| {`
- L107 · `ui.label(capacity(h, &weapons).0.to_string()).on_hover_text(hardpoints(h));`
- L109 · `row.col(|ui| {`
- L110 · `ui.label(capacity(h, &optional).0.to_string()).on_hover_text(internals(h));`
- L115 · The hull's own ratings: its thrusters and mass change the speed and boost, a shield generator multiplies the shields, bulkheads and reinforcements add to the armour. Weapons counts hardpoin… — `footnote(ui, "The hull's own ratings: its thrusters and mass change the speed and boost, a shield generator multiplies the shields, bulkheads and reinforcements add to t…`

## Saved loadout storage and user-visible failure cases

[pages/fleet/plan/saved.rs, lines 1–311](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan/saved.rs#L1-L311)

### from_plan

[Source lines 50–64](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan/saved.rs#L50-L64)

- L60 · Armour

### to_plan

[Source lines 65–84](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan/saved.rs#L65-L84)

- L73 · `exact: g.exact.iter().filter(|x| x.value.is_finite() && !x.key.is_empty()).map(|x| (x.key.clone(), x.value)).collect(),`
- L75 · Armour

### hull

[Source lines 85–107](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan/saved.rs#L85-L107)

- L86 · Ship

### parse

[Source lines 108–122](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan/saved.rs#L108-L122)

- L109 · \xEF\xBB\xBF

### ensure_loaded

[Source lines 123–128](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan/saved.rs#L123-L128)

- L125 · builds.json

### load

[Source lines 129–174](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan/saved.rs#L129-L174)

- L135 · {} entries in the saved builds file can't be read here; they're kept in it as they are.
- L141 · builds.json not read: {e}
- L148 · builds.unreadable-
- L149 · builds.unreadable-{}.json
- L156 · The saved builds file can't be read: it's kept as {}, and saving a build starts a new one.
- L157 · The saved builds file can't be read, nor kept aside: saving a build replaces it.
- L164 · builds.json not read: {e}
- L165 · The saved builds file can't be read ({e}), so builds can't be saved until it can.

### rename

[Source lines 186–201](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan/saved.rs#L186-L201)

- L189 · A build needs a name.
- L192 · You have a saved build called \u{201c}{name}\u{201d} already.

### commit

[Source lines 216–237](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan/saved.rs#L216-L237)

- L218 · The saved builds file hasn't been read.
- L227 · builds.json not saved: {e}
- L228 · The saved builds couldn't be written: {e}

### write_file

[Source lines 238–311](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/pages/fleet/plan/saved.rs#L238-L311)

- L243 · json.tmp

## Import/share formats and errors

[export.rs, lines 1–269](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/export.rs#L1-L269)

### loadout_event

[Source lines 12–23](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/export.rs#L12-L23)

- L17 · data — `if let Some(data) = v.get("data").filter(|d| d.is_object()) {`
- L20 · event · Loadout

### encode_loadout

[Source lines 24–32](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/export.rs#L24-L32)

- L29 · %3D

### edsy_url

[Source lines 33–37](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/export.rs#L33-L37)

- L34 · https://edsy.org/#/I={d}

### coriolis_url

[Source lines 38–43](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/export.rs#L38-L43)

- L39 · https://coriolis.io/import?data={d}

### slef

[Source lines 44–60](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/export.rs#L44-L60)

- L46 · appName · appVersion · CARGO_PKG_VERSION · appURL
- L47 · header · data
- L55 · The build link contains an invalid or incomplete compressed build. Copy the complete link or export it as SLEF.

### decode_link

[Source lines 61–97](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/export.rs#L61-L97)

- L63 · The build link is too large. Export one build as SLEF instead.
- L66 · http · https
- L70 · edsy.org · .edsy.org
- L73 · coriolis.io · .coriolis.io
- L74 · /import
- L75 · data=
- L77 · /import/
- L83 · %3D · %3d
- L86 · The compressed build is too large. Export one build as SLEF instead.
- L90 · The build link has invalid encoding. Copy the complete link or export it as SLEF.
- L92 · The compressed build is too large. Export one build as SLEF instead.
- L95 · The build link does not contain UTF-8 text. Export it as SLEF instead.

### decompress_build

[Source lines 98–147](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/export.rs#L98-L147)

- L99 · The decoded build exceeds 1 MiB. Export one build as SLEF instead.

### edsy_imports

[Source lines 148–155](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/export.rs#L148-L155)

- L150 · /header/appName · /data/Ship
- L151 · event · Loadout · Ship · Modules

### coriolis_imports

[Source lines 156–161](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/export.rs#L156-L161)

- L157 · data
- L158 · modules · Modules

### link_json

[Source lines 162–166](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/export.rs#L162-L166)

- L163 · valid link · decodes · JSON

### both_sites_import

[Source lines 167–176](https://github.com/Shadowgar/Praetorium/blob/fe76f6efac9a2bb06d1cc9a853518498a0929fdc/crates/nexus-app/src/export.rs#L167-L176)

- L168 · EDSY link · Coriolis link
- L169 · https://edsy.org/#/I=H4sI · https://coriolis.io/import?data=H4sI
- L171 · EDSY can't import {json}
- L172 · Coriolis can't import {json}
