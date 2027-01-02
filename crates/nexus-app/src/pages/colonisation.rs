use crate::finder::{self, Supplier};
use crate::jobs::Slot;
use crate::market::MarketService;
use crate::theme::{display, pal, size};
use crate::widgets::{badge, bar, button, card, Comparison, facts, th, disclosure, empty, footnote, icon_button, section};
use egui::{ RichText, Ui};
use egui_phosphor::regular as icon;
use nexus_journal::Timestamp;
use nexus_model::colonisation::{Depot, Involvement};
use nexus_model::GameState;
use serde::{Deserialize, Serialize};
use std::cmp::Reverse;

mod staging;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::{TempDb, good, station};
    use serde_json::json;

    #[test]
    fn suppliers_use_the_remote_depot_and_require_location_evidence() {
        let db = TempDb::new("remote-depot");
        let db = db.db();
        station(db, ("Current", 101, 0.0), "Current Port", 501, json!([good("steel", 100, 500, 0, 0)]));
        station(db, ("Remote", 102, 200.0), "Remote Port", 502, json!([good("steel", 200, 500, 0, 0)]));
        db.flush().unwrap();
        let mut request = SupplierRequest {
            market_id: 999,
            address: 102,
            journal_pos: None,
            needs: vec![("steel".into(), "Steel".into(), 500)],
            pad: None,
            hold: 100,
        };
        assert_eq!(request.search(db).unwrap()[0].hits[0].station, "Remote Port");
        request.address = 103;
        assert!(matches!(request.search(db), Err(e) if e.contains("position is unknown")));
        request.journal_pos = Some([200.0, 0.0, 0.0]);
        assert_eq!(request.search(db).unwrap()[0].hits[0].station, "Remote Port");
    }

    #[test]
    fn suppliers_discard_old_results_and_a_superseded_worker() {
        let mut state = ColonisationUi::default();
        let ctx = egui::Context::default();
        let (old_finished, old_response) = crossbeam_channel::bounded(1);
        state.suppliers.last = Some(Ok(vec![]));
        state.suppliers.run(&ctx, move || {
            old_response.recv().unwrap();
            Err("old depot".into())
        });
        state.cancel_search();
        old_finished.send(()).unwrap();
        assert!(!state.suppliers.tick_result());
        assert!(state.suppliers.last.is_none());
        assert!(!state.suppliers.busy());
    }
}

#[derive(Default)]
pub struct ColonisationUi {
    staging: staging::Plan,
    suppliers: Slot<Result<Vec<Supplier>, String>>,
    request: Option<SupplierRequest>,
}

impl ColonisationUi {
    fn cancel_search(&mut self) {
        self.request = None;
        self.suppliers = Slot::default();
    }
}

#[derive(Clone, PartialEq)]
struct SupplierRequest {
    market_id: u64,
    address: u64,
    journal_pos: Option<[f64; 3]>,
    needs: Vec<finder::Line>,
    pad: Option<char>,
    hold: i64,
}

impl SupplierRequest {
    fn search(&self, db: &nexus_galaxy::GalaxyDb) -> Result<Vec<Supplier>, String> {
        let origin = match self.journal_pos {
            Some(pos) => Some(pos),
            None => db.system_by_id(self.address).map_err(|e| format!("Could not look up the construction depot: {e}"))?.and_then(|s| s.pos),
        };
        let origin = origin.ok_or("The construction depot's position is unknown. Dock there to record its location, or import galaxy coordinates for its system.")?;
        finder::suppliers(db, origin, &self.needs, self.pad, self.hold, 7.0 * 24.0)
    }
}

/// The Colonisation page's choices, kept in settings.json.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ColonisationPrefs {
    /// Depots (market ids) hidden with their Hide button.
    pub hidden: Vec<u64>,
    /// Show the depots you only docked at.
    pub show_visited: bool,
    /// List the hidden depots, to bring one back.
    pub show_hidden: bool,
}

/// Returns true when `prefs` changed (to be saved).
pub fn show(ui: &mut Ui, gs: &GameState, market: &MarketService, st: &mut ColonisationUi, prefs: &mut ColonisationPrefs) -> bool {
    let col = &gs.colonisation;
    if col.depots.is_empty() && col.claims.is_empty() {
        if st.request.is_some() { st.cancel_search(); }
        empty(ui, icon::BUILDINGS, "No colonisation activity", "Dock at a construction site and its shopping list appears here automatically.");
        return false;
    }
    let before = prefs.clone();
    let now = Timestamp::now();
    let mut depots: Vec<(&Depot, Involvement)> = col.depots.values().map(|d| (d, col.involvement(d))).collect();
    // Up to date first, then out of date, then finished; the latest visit first in each.
    depots.sort_by_key(|(d, _)| (d.finished(), d.is_stale(now), Reverse(d.updated)));
    let (hidden, shown): (Vec<_>, Vec<_>) = depots.into_iter().partition(|(d, _)| prefs.hidden.contains(&d.market_id));
    let (yours, visited): (Vec<_>, Vec<_>) = shown.into_iter().partition(|(_, inv)| inv.is_yours());
    if st.request.as_ref().is_some_and(|request| {
        !yours.iter().chain(visited.iter().filter(|_| prefs.show_visited)).any(|(d, _)| {
            d.market_id == request.market_id && !d.finished() && !(d.is_stale(now) && d.colonisation_ship)
        })
    }) {
        st.cancel_search();
    }

    st.staging.panel(ui, gs, &yours, now);
    section(ui, "Your constructions");
    if yours.is_empty() {
        let hidden_count = hidden.iter().filter(|(_, inv)| inv.is_yours()).count();
        if hidden_count > 0 {
            footnote(ui, &format!("All {hidden_count} recorded projects with a claim or delivery are hidden. Use Hidden below to restore them."));
        } else {
            footnote(ui, "No depot with an active system claim or a recorded delivery from you.");
        }
    }
    for (d, inv) in &yours {
        if depot_card(ui, gs, d, *inv, now, market, st) {
            prefs.hidden.push(d.market_id);
        }
        ui.add_space(8.0);
    }

    if !visited.is_empty() {
        ui.add_space(4.0);
        disclosure(ui, &mut prefs.show_visited, &format!("Other recorded depots ({})", visited.len()));
        footnote(
            ui,
            "These depots have no matching active system claim or recorded delivery from you. Ownership is unverified.",
        );
        if prefs.show_visited {
            ui.add_space(6.0);
            for (d, inv) in &visited {
                if depot_card(ui, gs, d, *inv, now, market, st) {
                    prefs.hidden.push(d.market_id);
                }
                ui.add_space(8.0);
            }
        }
    }

    if !col.claims.is_empty() {
        ui.add_space(8.0);
        card(ui, "Your claims", |ui| {
            for c in &col.claims {
                ui.horizontal_wrapped(|ui| {
                    ui.label(&c.system);
                    if c.beacon_deployed {
                        badge(ui, "beacon deployed", pal::good());
                    }
                    if c.released {
                        badge(ui, "released", pal::faint());
                    }
                    ui.label(RichText::new(c.ts.to_local_string("%d %b %Y")).color(pal::dim()));
                });
            }
        });
    }

    if !hidden.is_empty() {
        ui.add_space(8.0);
        disclosure(ui, &mut prefs.show_hidden, &format!("Hidden ({})", hidden.len()));
        if prefs.show_hidden {
            for (d, _) in &hidden {
                ui.horizontal_wrapped(|ui| {
                    if button(ui, "Show again").clicked() {
                        prefs.hidden.retain(|id| *id != d.market_id);
                    }
                    ui.label(depot_title(d));
                    ui.label(RichText::new(format!("updated {}", crate::widgets::ago(d.updated))).color(pal::dim()));
                });
            }
        }
    }

    ui.add_space(10.0);
    footnote(
        ui,
        "The game records a depot's progress only while you're docked there, so every figure is from your last visit. The journal \
         doesn't say whose project a depot is: Praetorium counts it as yours when your journals show you claimed its system or \
         delivered to it.",
    );
    *prefs != before
}

fn depot_title(d: &Depot) -> String {
    let name = d.station.clone().unwrap_or_else(|| if d.colonisation_ship { "Colonisation ship".into() } else { "Construction site".into() });
    if d.system.is_empty() { name } else { format!("{name} — {}", d.system) }
}

/// One depot's card; returns true when its Hide button was clicked.
fn depot_card(ui: &mut Ui, gs: &GameState, d: &Depot, inv: Involvement, now: Timestamp, market: &MarketService, st: &mut ColonisationUi) -> bool {
    let cargo = &gs.inventory.cargo;
    let dated = !d.updated.is_zero() && d.updated <= now;
    let stale = dated && d.is_stale(now);
    let mut hide = false;
    card(ui, "", |ui| {
        ui.horizontal(|ui| {
            let width = (ui.available_width() - 32.0 - ui.spacing().item_spacing.x).max(1.0);
            ui.vertical(|ui| {
                ui.set_width(width);
                ui.add(egui::Label::new(RichText::new(depot_title(d)).font(display(size::HEADLINE))).wrap());
            });
            hide = icon_button(ui, icon::EYE_SLASH, "Hide this depot (Hidden, at the bottom of the page, brings it back)").clicked();
        });
        let kind = if d.colonisation_ship { "Colonisation ship (the system's first port)" } else { "Construction site" };
        let whose = match inv {
            Involvement::Claimed => "in a system you claimed".to_string(),
            Involvement::Contributed => format!("you delivered {} t", nexus_data::names::group_digits(d.delivered_tons())),
            Involvement::Visited => "no active claim or delivery recorded".to_string(),
        };
        let when = if dated { format!("updated {}", crate::widgets::ago(d.updated)) } else { "update time unverified".into() };
        ui.label(RichText::new(format!("{kind} · {whose} · {when}")).size(size::FOOTNOTE).color(pal::dim()));
        ui.add_space(4.0);
        facts(ui, &[
            ("Progress", format!("{:.1}%", d.progress * 100.0), pal::good()),
            ("Tonnes remaining", nexus_data::names::group_digits(d.remaining_tons()), pal::accent()),
            ("Tonnes required", nexus_data::names::group_digits(d.required_tons()), pal::text()),
        ]);
        if d.complete {
            badge(ui, "COMPLETE", pal::good());
        } else if d.failed {
            badge(ui, "FAILED", pal::bad());
        } else if stale {
            badge(ui, "OUT OF DATE", pal::warn());
        }
        bar(ui, d.progress as f32, pal::good(), 10.0, None);
        if stale {
            let days = now.secs_since(d.updated) / 86_400;
            let why = if d.colonisation_ship {
                "The four-week construction window has passed. Completion or expiry is unconfirmed."
            } else {
                "The game updates a depot only while you're docked there, so it may have moved on or been finished since."
            };
            ui.add(egui::Label::new(RichText::new(format!("Not updated for {days} days. {why} Dock there to update it, or hide it.")).color(pal::warn())).wrap());
        }
        ui.add_space(4.0);
        let mut res: Vec<_> = d.resources.iter().filter(|r| r.remaining() > 0).collect();
        res.sort_by_key(|r| Reverse(r.remaining()));
        if !res.is_empty() {
            let progress = |r: &nexus_model::colonisation::DepotResource| {
                format!("{} / {} t", nexus_data::names::group_digits(r.provided), nexus_data::names::group_digits(r.required))
            };
            let body = egui::TextStyle::Body.resolve(ui.style());
            let mut widths = [135.0_f32, 102.0, 132.0, 88.0, 96.0];
            for r in &res {
                widths[1] = widths[1].max(crate::widgets::line_width(ui, &nexus_data::names::group_digits(r.remaining()), display(14.0)));
                widths[2] = widths[2].max(crate::widgets::line_width(ui, &progress(r), body.clone()));
                widths[3] = widths[3].max(crate::widgets::line_width(ui, &cargo.count(&r.symbol).to_string(), body.clone()));
                widths[4] = widths[4].max(crate::widgets::line_width(ui, &format!("{} Cr", nexus_data::names::group_digits(r.payment)), body.clone()));
            }
            let table = Comparison::new(ui, &["Commodity", "Still needed", "Progress", "In your hold", "Depot rate / t"], &widths);
            let rate_tip = "Rate from the last depot snapshot. Your contribution entry records tonnes.";
            // Keep consecutive depot summaries in view when quantities and bars fit side by side.
            let spacing = ui.spacing().item_spacing.y;
            ui.spacing_mut().item_spacing.y = 2.0;
            if !table.stacked {
                table.header(ui, |ui, i| {
                    if i == 4 {
                        ui.label(RichText::new(table.labels[i]).font(display(size::FOOTNOTE)).color(pal::dim())).on_hover_text(rate_tip);
                    } else {
                        th(ui, table.labels[i]);
                    }
                });
            }
            for r in res {
                table.row(ui, |ui, i| match i {
                    0 => { ui.add(egui::Label::new(&r.name).wrap()); }
                    1 => { ui.label(RichText::new(nexus_data::names::group_digits(r.remaining())).font(display(14.0)).color(pal::accent())); }
                    2 => {
                        let text = progress(r);
                        let fraction = r.provided as f32 / r.required.max(1) as f32;
                        if crate::widgets::line_width(ui, &text, body.clone()) + ui.spacing().item_spacing.x + 72.0 <= ui.available_width() {
                            ui.horizontal(|ui| {
                                ui.label(text);
                                bar(ui, fraction, pal::good(), 8.0, None);
                            });
                        } else {
                            ui.label(text);
                            bar(ui, fraction, pal::good(), 8.0, None);
                        }
                    }
                    3 => {
                        let have = cargo.count(&r.symbol);
                        ui.label(RichText::new(if have > 0 { have.to_string() } else { "—".into() }).color(if have > 0 { pal::good() } else { pal::faint() }));
                    }
                    _ => { ui.label(RichText::new(format!("{} Cr", nexus_data::names::group_digits(r.payment))).color(pal::dim())).on_hover_text(rate_tip); }
                });
            }
            ui.spacing_mut().item_spacing.y = spacing;
        }
        // An expired colonisation ship needs nothing more; other out-of-date sites may still want the goods.
        if (hide || d.finished() || !dated || stale && d.colonisation_ship) && st.request.as_ref().is_some_and(|request| request.market_id == d.market_id) {
            st.cancel_search();
        }
        if !dated && !d.finished() {
            footnote(ui, "Refresh the depot record before searching for suppliers.");
        } else if !(hide || d.finished() || stale && d.colonisation_ship) {
            ui.add_space(6.0);
            suppliers_section(ui, gs, d, market, st);
        }
    });
    hide
}

/// One proposed load at a time. Exclude assigned and stolen cargo from
/// deliverable quantities but retain their full hold occupancy.
fn mixed_load(
    goods: &mut [(&str, &str, i64, i64, i64)],
    mut free: i64,
    mut funds: i64,
) -> (Vec<String>, i64, i128) {
    let mut seen = std::collections::HashSet::new();
    let mut load = Vec::new();
    let mut cost = 0;
    let mut margin = 0;
    goods.sort_by_key(|&(symbol, _, _, price, payment)| {
        (
            Reverse(i128::from(payment) - i128::from(price)),
            price,
            symbol,
        )
    });
    for &(symbol, name, qty, price, payment) in goods.iter() {
        if price <= 0 || payment <= 0 || !seen.insert(symbol) {
            continue;
        }
        let n = qty.min(free).min(funds / price);
        if n <= 0 {
            continue;
        }
        load.push(format!("{n} t {name}"));
        free -= n;
        funds -= n * price;
        cost += n * price;
        margin += i128::from(n) * i128::from(payment - price);
    }
    (load, cost, margin)
}

#[test]
fn shared_depot_load_never_reuses_capital_hold_or_duplicate_stock() {
    let mut rows = [
        ("b", "B", 12, 20, 30),
        ("a", "A", 3, 10, 40),
        ("a", "A", 3, 10, 40),
    ];
    assert_eq!(
        mixed_load(&mut rows, 8, 100),
        (vec!["3 t A".into(), "3 t B".into()], 90, 120)
    );
    assert_eq!(mixed_load(&mut rows, 4, 100).1, 50);
}

fn supply_load(remaining:i64,aboard:i64,free:i64,stock:i64,price:i64,capital:i64,reserve:i64,rate:i64)->Option<(i64,i64,i128)>{
    if remaining<=0 || aboard<0 || free<0 || price<=0 || stock<0 || reserve<=0 || rate<=0 {return None;}
    let tonnes=(remaining-aboard).max(0).min(free).min(stock).min(capital.saturating_sub(reserve).max(0)/price);
    Some((tonnes,tonnes*price,i128::from(tonnes)*i128::from(rate-price)))
}
#[test]
fn depot_load_reserves_rebuy_and_excludes_delivered_or_held_units(){
    assert_eq!(supply_load(100,10,15,30,50,1500,1000,40),Some((10,500,-100)));
    assert_eq!(supply_load(11,10,15,30,50,1500,1000,90),Some((1,50,40)));
    assert!(supply_load(11,10,15,30,50,1500,0,90).is_none());
}

fn deliverable(cargo: &nexus_model::inventory::CargoHold, symbol: &str) -> i64 {
    cargo.items.iter().filter(|i| i.symbol == symbol && i.mission_id.is_none() && i.stolen >= 0)
        .map(|i| i.count.saturating_sub(i.stolen).max(0)).fold(0, i64::saturating_add)
}

fn purchases(d: &Depot, aboard: impl Fn(&str) -> i64) -> Vec<finder::Line> {
    d.resources.iter().filter_map(|r| {
        let missing = r.remaining().saturating_sub(aboard(&r.symbol));
        (missing > 0).then(|| (r.symbol.clone(), r.name.clone(), missing))
    }).collect()
}

#[test]
fn depot_search_excludes_covered_lines_and_only_counts_unassigned_clean_tonnes() {
    use nexus_model::{colonisation::DepotResource, inventory::CargoEntry};
    let mut gs = GameState::default();
    let cargo = &mut gs.inventory.cargo;
    let entry = |count, stolen, mission_id| CargoEntry { symbol: "steel".into(), name: "Steel".into(), count, stolen, mission_id };
    cargo.items = vec![entry(8, 3, None), entry(6, 0, Some(7))];
    let mut depot = Depot::default();
    depot.resources.push(DepotResource { symbol: "steel".into(), name: "Steel".into(), required: 9, provided: 3, payment: 10 });
    assert_eq!(purchases(&depot, |_| 0)[0].2, 6);
    assert_eq!(purchases(&depot, |s| deliverable(cargo, s))[0].2, 1);
    cargo.items.push(entry(1, 0, None));
    assert!(purchases(&depot, |s| deliverable(cargo, s)).is_empty());
    assert_eq!(cargo.total(), 15);
}

/// "Where do I buy this?": the nearest stations with stock for each commodity still needed,
/// searched around the construction site (from the local market database).
fn suppliers_section(ui: &mut Ui, gs: &GameState, d: &Depot, market: &MarketService, st: &mut ColonisationUi) {
    let selected = st.request.as_ref().is_some_and(|request| request.market_id == d.market_id);
    if d.system_address == 0 || market.db.is_none() {
        if selected {
            st.cancel_search();
        }
        let reason = if d.system_address == 0 {
            "Construction depot location unknown. Dock at this depot to verify its system."
        } else {
            "Supplier search unavailable. The local market database is unavailable."
        };
        footnote(ui, reason);
        return;
    }
    let Some(db) = market.db.clone() else { return };
    let cargo=&gs.inventory.cargo;
    let now=Timestamp::now();
    let ship=gs.fleet.current().filter(|_| staging::manifest(gs, now));
    let available=ship.map(|s|(i64::from(s.cargo_capacity)-cargo.total()).max(0));
    let hold=available.unwrap_or(1).max(1);
    let assigned: std::collections::BTreeMap<_, _> = d.resources.iter().map(|r| {
        (r.symbol.as_str(), st.staging.available(d.market_id, &r.symbol, ship.map_or(0, |_| deliverable(cargo, &r.symbol))) + st.staging.staged(d.market_id, &r.symbol))
    }).collect();
    let aboard = |item: &str| assigned.get(item).copied().unwrap_or(0);
    let needs = purchases(d, aboard);
    if needs.is_empty() {
        if selected { st.cancel_search(); }
        if d.remaining_tons() > 0 {
            footnote(ui, "Ship reservations and any manually verified carrier stock cover the remaining quantities. Delivery is still required.");
        }
        return;
    }
    let capital = gs.trade_capital().filter(|_| {
        let at = gs.history.credit_observed_at;
        !at.is_zero() && at >= gs.cmdr.last_login && at <= gs.last_event && at <= now
    });
    if available.is_none(){footnote(ui,"Capacity unverified. Searching for single-tonne listings. Refresh loadout and cargo to plan a load.");}
    else if available==Some(0){footnote(ui,"No recorded free space. Unload before buying. Showing single-tonne listings.");}
    else {footnote(ui,"Each load is a separate alternative. Recheck stock and depot demand before buying. Margins exclude travel expenses.");}
    let pad = finder::ship_pad(gs);
    let request = SupplierRequest {
        market_id: d.market_id,
        address: d.system_address,
        journal_pos: d.star_pos,
        needs,
        pad,
        hold,
    };
    if selected && st.request.as_ref() != Some(&request) {
        st.cancel_search();
    }
    if st.request.as_ref() == Some(&request) {
        st.suppliers.tick_result();
    }
    ui.horizontal_wrapped(|ui| {
        let busy = st.suppliers.busy() && st.request.as_ref() == Some(&request);
        let label = format!("{} Where to buy (nearest {} pad, up to {} t)", icon::MAGNIFYING_GLASS, pad.unwrap_or('L'), hold);
        if ui.add_enabled(!busy, egui::Button::new(RichText::new(label).color(pal::accent()))).clicked() {
            st.cancel_search();
            let search = request.clone();
            st.suppliers.run(ui.ctx(), move || search.search(&db));
            st.request = Some(request);
        }
        if busy {
            ui.spinner();
            if button(ui, "Cancel").clicked() {
                st.cancel_search();
            }
        }
    });
    if !st.request.as_ref().is_some_and(|request| request.market_id == d.market_id) {
        return;
    }
    match &st.suppliers.last {
        Some(Err(e)) => {
            ui.label(RichText::new(e).color(pal::bad()));
        }
        Some(Ok(list)) => {
            if !d.is_stale(now)
                && d.updated <= now
                && !d.updated.is_zero()
                && let (Some(ship), Some(free), Some(credits)) =
                    (ship, available, capital)
                && ship.rebuy > 0
                && free > 0
            {
                let mut stops = std::collections::BTreeMap::new();
                for s in list {
                    let Some(r) = d.resources.iter().find(|r| r.symbol == s.symbol) else {
                        continue;
                    };
                    for h in &s.hits {
                        if h.market_id == 0
                            || h.market_id == d.market_id
                            || h.is_carrier
                            || h.price <= 0
                            || h.quantity <= 0
                            || !now
                                .0
                                .checked_sub(h.updated_unix)
                                .is_some_and(|age| (0..=7 * 86400).contains(&age))
                        {
                            continue;
                        }
                        let qty = r
                            .remaining()
                            .saturating_sub(aboard(&s.symbol))
                            .min(h.quantity);
                        if qty > 0 && r.payment > 0 {
                            stops
                                .entry((h.market_id, &h.station, &h.system))
                                .or_insert_with(Vec::new)
                                .push((
                                    s.symbol.as_str(),
                                    s.name.as_str(),
                                    qty,
                                    h.price,
                                    r.payment,
                                ));
                        }
                    }
                }
                for ((_, station, system), mut goods) in stops {
                    let (load, cost, margin) =
                        mixed_load(&mut goods, free, credits.saturating_sub(ship.rebuy));
                    if load.len() > 1 {
                        ui.label(format!("One pickup · {station} in {system} → {} · {} · {cost} Cr purchase · {margin:+} Cr projected margin",d.system,load.join(", ")));
                        footnote(
                            ui,
                            "Alternative load by margin per tonne. Shared hold and funds after rebuy. Check pads, docking and demand. Travel expenses excluded.",
                        );
                    }
                }
            }
            let table = Comparison::new(ui, &["Commodity", "Nearest seller", "Distance", "Price / stock", "Data age"], &[128.0, 180.0, 84.0, 184.0, 92.0]);
            if !table.stacked {
                table.header(ui, |ui, i| th(ui, table.labels[i]));
            }
            for s in list {
                table.row(ui, |ui, i| {
                    if i == 0 {
                        ui.label(&s.name);
                        return;
                    }
                    let Some(h) = s.hits.first() else {
                        if i == 1 {
                            ui.label(RichText::new("no known seller with enough stock").color(pal::faint()));
                        }
                        return;
                    };
                    match i {
                        1 => {
                            ui.vertical(|ui| {
                                if h.is_carrier {
                                    ui.label(RichText::new(icon::ANCHOR).color(pal::cyan())).on_hover_text("Fleet carrier");
                                }
                                ui.label(&h.station);
                                if ui.link(RichText::new(&h.system).color(pal::accent_soft())).on_hover_text("Click to copy the system name").clicked() {
                                    ui.ctx().copy_text(h.system.clone());
                                }
                            }).response.on_hover_text(s.hits.iter().skip(1).map(|o| {
                                let distance = o.distance_ly.map_or_else(|| "unknown distance".into(), |d| format!("{d:.1} ly"));
                                format!("{} — {} ({distance})", o.station, o.system)
                            }).collect::<Vec<_>>().join("\n"));
                        }
                        2 => { ui.label(RichText::new(h.distance_ly.map_or_else(|| "Unknown".into(), |d| format!("{d:.1} ly"))).color(pal::dim())); }
                        3 => {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(RichText::new(format!("{} Cr", nexus_data::names::group_digits(h.price))).color(pal::gold()));
                                ui.label(RichText::new(format!("{} t", nexus_data::names::group_digits(h.quantity))).color(pal::text()));
                                if !d.is_stale(now) && d.updated<=now && !d.updated.is_zero()
                                    && now.0.checked_sub(h.updated_unix).is_some_and(|age|(0..=7*86400).contains(&age))
                                    && h.market_id != 0 && h.market_id != d.market_id && !h.is_carrier
                                    && let (Some(ship),Some(free),Some(credits),Some(line))=(ship,available,capital,d.resources.iter().find(|r|r.symbol==s.symbol))
                                    && let Some((tons,cost,margin))=supply_load(line.remaining(),aboard(&s.symbol),free,h.quantity,h.price,credits,ship.rebuy,line.payment){
                                    if tons>0{ui.label(format!("{tons} t · {cost} Cr · {margin:+} Cr margin"));}
                                    else{ui.label("No additional load within recorded limits");}
                                } else {ui.label("Load estimate unverified");}
                            });
                        }
                        _ => { ui.label(RichText::new(crate::widgets::ago(Timestamp(h.updated_unix))).color(pal::faint())); }
                    }
                });
            }
            if list.iter().all(|s| s.hits.is_empty()) {
                ui.label(RichText::new("The market database has no sellers yet: turn on the live feed or run the Spansh import (Market → Database & feed).").small().color(pal::dim()));
            }
        }
        None => {}
    }
}

#[cfg(test)]
#[test]
fn design_02b_03_depots_and_suppliers() {
    use crate::testutil::{good, station};
    use nexus_model::colonisation::DepotResource;
    let mut screen = crate::interaction::Screen::new(480.0, 1900.0);
    let path = std::env::temp_dir().join(format!("design-02b-03-{}-{}", std::process::id(), Timestamp::now().0));
    std::fs::create_dir(&path).unwrap();
    let market = MarketService::open(&path, &screen.ctx);
    let db = market.db.as_ref().unwrap();
    station(db, ("Remote", 102, 200.0), "Remote Exchange", 502, serde_json::json!([good("steel", 200, 500, 0, 0)]));
    db.flush().unwrap();
    let mut gs = GameState::default();
    for id in [1, 2] {
        let d = Depot {
            market_id: id, system_address: 102, system: format!("Depot {id}"),
            station: Some("Meridian Construction and Research Centre".into()),
            updated: if id == 1 { Timestamp::now() } else { Timestamp(1) },
            resources: vec![DepotResource {
                name: "Steel".into(), symbol: "steel".into(), required: 1234567, provided: 12345, payment: 12345,
            }],
            my_contributions: [("Steel".into(), 10)].into(),
            ..Default::default()
        };
        gs.colonisation.depots.insert(id, d);
    }
    let mut st = ColonisationUi::default();
    let mut prefs = ColonisationPrefs::default();
    let mut draw = |ui: &mut Ui| { show(ui, &gs, &market, &mut st, &mut prefs); };
    screen.settle(&mut draw);
    screen.whole("12,345 / 1,234,567 t");
    screen.whole("1,222,222");
    screen.rect("OUT OF DATE");
    screen.click("Where to buy", &mut draw);
    for _ in 0..100 {
        screen.frame(vec![], &mut draw);
        if screen.find("Remote Exchange").is_some() { break; }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    screen.rect("Remote Exchange");
    let system = screen.text.iter().find(|t| t.0 == "Remote").unwrap().1.center();
    screen.click_at(system, &mut draw);
    let second = screen.text.iter().filter(|t| t.0.contains("Where to buy")).nth(1).unwrap().1.center();
    screen.click_at(second, &mut draw);
    assert_eq!(st.request.as_ref().unwrap().market_id, 2);
    let mut draw = |ui: &mut Ui| { show(ui, &gs, &market, &mut st, &mut prefs); };
    screen.settle(&mut draw);
    let hide = screen.text.iter().filter(|t| t.0.contains(icon::EYE_SLASH)).nth(1).unwrap().1.center();
    screen.click_at(hide, &mut draw);
    screen.settle(&mut draw);
    screen.click("Hidden (1)", &mut draw);
    screen.settle(&mut draw);
    screen.click("Show again", &mut draw);
    screen.settle(&mut draw);
    screen.rect("Depot 2");
    assert!(prefs.hidden.is_empty() && st.request.is_none());
    assert_eq!(screen.copied, ["Remote"]);
    prefs.hidden = vec![1, 2];
    screen.settle(|ui| { show(ui, &gs, &market, &mut st, &mut prefs); });
    screen.rect("All 2 recorded projects");
    assert!(screen.find("No depot with an active").is_none());
    prefs.hidden.clear();

    for depot in gs.colonisation.depots.values_mut() {
        depot.complete = depot.market_id == 1;
        for resource in &mut depot.resources {
            resource.provided = resource.required;
        }
    }
    screen.settle(|ui| { show(ui, &gs, &market, &mut st, &mut prefs); });
    screen.rect("COMPLETE");
    assert!(screen.find("Where to buy").is_none());
}
