use super::*;
use nexus_model::finance::CashFlow;
use crate::pages::combat::claim;

fn amount(value: Option<i64>) -> String {
    value.map_or_else(|| UNKNOWN.into(), credits)
}
pub(super) fn mapping(g: &GameState) -> String {
    let total = g.exploration.unsold_value();
    if total <= 0 && g.exploration.unsold().next().is_some() {
        "Value unavailable".into()
    } else {
        estimate(total)
    }
}

pub(super) fn difference(f: &CashFlow) -> String {
    if !f.independently_checked && f.unexplained == Some(0) {
        "Awaiting observation".into()
    } else {
        amount(f.unexplained)
    }
}

pub(super) fn margin(f: &CashFlow) -> String {
    if f.priced_tonnes == 0 {
        return "No costed sales".into();
    }
    format!(
        "{} on {} t{}",
        credits(f.margin),
        f.priced_tonnes,
        if f.unpriced_sales > 0 {
            " · partial coverage"
        } else {
            ""
        }
    )
}

pub(super) fn reconciliation(ui: &mut Ui, l: LayoutSpec, gs: &GameState, f: &CashFlow) {
    let key = ui.make_persistent_id(("cash-reconciliation", &gs.cmdr.fid, gs.session.start.0));
    let mut tab = ui.data(|d| d.get_temp::<usize>(key)).unwrap_or_default();
    ui.horizontal_wrapped(|ui| {
        for (i, label) in ["Overview", "Reconcile cash", "Transactions", "Cargo margin"]
            .iter()
            .enumerate()
        {
            ui.selectable_value(&mut tab, i, *label);
        }
    });
    ui.data_mut(|d| d.insert_temp(key, tab));
    if tab == 0 {
        return;
    }
    ui.add_space(8.);
    if tab == 3 {
        l.group(ui, "Session cargo receipts", |ui| {
            ui.label(format!("Realized margin {} · session fuel {}", margin(f), credits(f.fuel)));
            ui.small("Margin uses recorded sale basis before expenses. Fuel covers all activities. Purchases may still be aboard or transferred. Transfers alone confirm no sale or cost.");
            if gs.financial.commodities.is_empty() { ui.label("No purchase or sale receipts this session."); }
            for (symbol, row) in &gs.financial.commodities {
                ui.separator();
                ui.strong(nexus_data::commodities::display_name(symbol));
                if row.bought > 0 {
                    ui.label(format!("Bought {} t for {}", row.bought, credits(row.spent)));
                }
                if row.sold > 0 {
                    ui.label(format!("Sold {} t for {}", row.sold, credits(row.gross)));
                }
                if row.costed > 0 {
                    ui.label(format!("{} t with basis {} · margin {}", row.costed, credits(row.basis), credits(row.margin)));
                    if row.matched_purchase > 0 { ui.small(format!("{} t matched to uniform purchase receipts where sale cost was absent.", row.matched_purchase)); }
                    if row.mined > 0 { ui.small(format!("Includes {} t with recorded mining provenance.", row.mined)); }
                }
                if row.sold > row.costed {
                    ui.label(format!("Unknown cost · {} t · {} excluded from margin", row.sold-row.costed, credits(row.unpriced)));
                }
            }
        });
        if !gs.financial.carrier_movements.is_empty() {
            l.group(ui, "Carrier transfers · no proceeds inferred", |ui| {
                for m in gs.financial.carrier_movements.iter().rev() {
                    let direction = if m.tonnes > 0 { "to" } else { "from" };
                    ui.label(format!("{} · {} t {} {direction} carrier #{}", m.at.to_local_string("%H:%M:%S"),
                        m.tonnes.unsigned_abs(), nexus_data::commodities::display_name(&m.symbol), m.market_id));
                    ui.small(m.purchase_cost.map_or_else(|| "Transfer basis unknown".into(), |cost| format!("Purchase basis {} · already paid", credits(cost))));
                }
            });
        }
    } else if tab == 1 {
        l.group(ui,"Balance reconciliation",|ui|{
            l.facts(ui,&[
                ("Opening observation",amount(f.opening)),("Last confirmed",amount(f.confirmed)),
                ("Ledger movement",credits(f.movement)),("Unexplained difference",difference(f)),
                ("Tracked after receipts",amount(f.tracked)),("Operating costs",credits(f.operating())),
                ("Rewards & redemptions",credits(f.receipts)),("Inventory purchases",credits(f.purchases)),
                ("Gross cargo sales",credits(f.sales)),("Sold cost basis",if f.priced_tonnes>0{credits(f.cost_sold)}else{UNKNOWN.into()}),
                ("Realized cargo margin",margin(f)),("Sales without basis",credits(f.unpriced_sales)),
                ("Asset purchases",credits(f.assets_bought)),("Asset disposals",credits(f.assets_sold)),
                ("Carrier transfers",credits(f.transfers)),("Other net movement",credits(f.other))
            ]);
            ui.label("Difference = latest balance less opening balance and recorded movement. A tracked balance includes later transactions. Missing observations leave the difference unknown.");
            ui.label("Cargo margin uses only sales with recorded cost or supported mining provenance, before operating costs. Mission receipts may already be included here.");
        });
        l.group(ui, "Operating costs", |ui| {
            l.facts(
                ui,
                &[
                    ("Fuel", credits(f.fuel)),
                    ("Repairs", credits(f.repairs)),
                    ("Restock & limpets", credits(f.restock)),
                    ("Transfer & storage fees", credits(f.fees)),
                    ("Fines & bounties paid", credits(f.fines)),
                    ("Transport & rebuy", credits(f.other_operating)),
                ],
            )
        });
    } else {
        l.group(ui, "Session journal · newest first", |ui| {
            let rows: Vec<_> = gs
                .session_ledger()
                .rev()
                .map(|e| {
                    vec![
                        stamp(e.ts),
                        format!("{} · {}", e.category.label(), e.note),
                        credits(e.amount),
                    ]
                })
                .collect();
            if rows.is_empty() {
                ui.label("No cash receipts recorded for this session.");
            } else {
                l.table(
                    ui,
                    &["Time", "Journal activity", "Cash movement"],
                    &rows,
                    false,
                );
            }
        });
    }
    ui.add_space(12.);
}

impl Records<'_> {
    pub(super) fn holdings_record(
        &self,
        ui: &mut Ui,
        l: LayoutSpec,
        g: &GameState,
        dest: &mut Option<Action>,
    ) {
        let (basis, cash, _) = self.cash(g);
        let balance = self.services.balance.map_or_else(
            || "Balance observation unavailable".into(),
            |b| format!("{} · {}", b.confirmed_text(), stamp(b.confirmed_at)),
        );
        l.summary(ui,None,&format!("COMMANDER CASH · {basis}"),&cash,&balance,
            "Held assets, carrier banks and offered rewards are separate from commander credits. Verify access and settlement before spending.");
        let key = ui.make_persistent_id(("holdings-detail", &g.cmdr.fid, g.session.start.0));
        let mut fleet = ui.data(|d| d.get_temp::<bool>(key)).unwrap_or_default();
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut fleet, false, "Outstanding assets");
            ui.selectable_value(&mut fleet, true, "Fleet & storage");
        });
        ui.data_mut(|d| d.insert_temp(key, fleet));
        ui.add_space(8.);
        if fleet {
            l.group(ui, "Holdings", |ui| holdings(ui, g, self.hidden_depots));
            ui.horizontal_wrapped(|ui| {
                for (name, page) in [
                    ("Fleet", Page::Fleet),
                    ("Carrier", Page::Carrier),
                    ("Colonisation", Page::Colonisation),
                ] {
                    if action(ui, l.0, name) {
                        *dest = Some(if page == Page::Fleet { Action::Holdings(page) } else { Action::Open(page) });
                    }
                }
            });
            return;
        }
        let bio = g.objective_sample_records();
        let base = bio
            .filter(|list| {
                !list.is_empty()
                    && list.iter().all(|r| r.value > 0)
                    && g.exobio.doubtful_sales().next().is_none()
            })
            .and_then(|list| list.iter().try_fold(0i64, |a, r| a.checked_add(r.value)));
        let bonus = base
            .zip(g.objective_sample_estimate())
            .and_then(|(b, total)| total.checked_sub(b))
            .filter(|n| *n > 0);
        let missions = &g.missions.active;
        let now = nexus_journal::Timestamp::now();
        let offered: Vec<_> = missions
            .values()
            .filter(|m| m.expiry.is_none_or(|at| at > now))
            .filter_map(|m| m.reward.filter(|r| *r >= 0))
            .collect();
        let offer = if offered.is_empty() {
            UNKNOWN.into()
        } else {
            format!(
                "{} listed on {} of {}",
                amount(offered.iter().try_fold(0i64, |a, b| a.checked_add(*b))),
                offered.len(),
                missions.len()
            )
        };
        let cargo = &g.inventory.cargo;
        l.grid(ui,2,|ui,i|if i==0{
            l.group(ui,"Outstanding data",|ui|{
                l.facts(ui,&[
                    ("Scan & map estimate",mapping(g)),
                    ("Systems / uncertain",format!("{} / {}",g.exploration.unsold().count(),g.exploration.skipped().count())),
                    ("Biological records",bio.map_or_else(||UNKNOWN.into(),|b|b.len().to_string())),
                    ("Estimated base",amount(base)),
                    ("Conditional bonus",bonus.map_or_else(||"Unverified".into(),estimate)),
                ]);
                ui.label("Discovery, mapping and first-logged bonuses depend on redemption. Uncertain sales are excluded from these estimates.");
                if g.exobio.doubtful_sales().next().is_some(){ui.colored_label(l.0.warn,"A sale omitted its samples. Attribution remains uncertain.");}
            });
        }else{
            l.group(ui,"Claims & inventory",|ui|{
                l.facts(ui,&[
                    ("Bounties",claim(&g.financial.bounties)),("Combat bonds",claim(&g.financial.bonds)),
                    ("Conditional missions",offer.clone()),("Ship cargo",if cargo.transfer_pending() || (cargo.updated.is_zero()&&cargo.items.is_empty()){UNKNOWN.into()}else{format!("{} t",cargo.total())})
                ]);
                ui.label("Awards are journal evidence. Offers past their deadline are excluded. Verify unknown deadlines, outstanding vouchers and final payments in the game.");
            });
        });
        ui.add_space(8.);
        ui.horizontal_wrapped(|ui| {
            for (name, page) in [
                ("Market", Page::Market),
                ("Mining", Page::Mining),
                ("Exploration", Page::Exploration),
                ("Exobiology", Page::Exobiology),
                ("Missions", Page::Missions),
            ] {
                if action(ui, l.0, name) {
                    *dest = Some(match page {
                        Page::Exploration | Page::Exobiology | Page::Missions => Action::Holdings(page),
                        _ => Action::Open(page),
                    });
                }
            }
            for (label, bond) in [("Bounty claims", false), ("Bond claims", true)] {
                if action(ui, l.0, label) {
                    *dest = Some(Action::CombatClaims(Some(bond)));
                }
            }
        });
        if cargo.transfer_pending() {
            ui.label("Cargo transfer recorded · awaiting updated manifest");
        } else if !cargo.items.is_empty() {
            l.group(ui, "Unsold cargo · local quotes", |ui| {
                let market = crate::station::local_market(g).filter(|m| {
                    (0..48 * 3600).contains(&Timestamp::now().0.saturating_sub(m.timestamp.0))
                });
                if let Some(m) = market {
                    ui.label(format!(
                        "{} · {} · indicative gross only",
                        m.station_name,
                        stamp(m.timestamp)
                    ));
                }
                let rows = cargo
                    .items
                    .iter()
                    .map(|i| {
                        let q = market.and_then(|file| crate::station::offer(file, &i.symbol));
                        let value = if i.mission_id.is_some() {
                            "Mission cargo".into()
                        } else if i.stolen > 0 {
                            "Restricted cargo".into()
                        } else if let Some(q) = q.filter(|q| q.sell_price > 0) {
                            match q.demand.filter(|n| *n >= 0) {
                                Some(0) => "No demand".into(),
                                Some(n) => {
                                    let qty = n.min(i.count);
                                    format!("{} t · {}", qty, amount(qty.checked_mul(q.sell_price)))
                                }
                                None => "Demand unknown".into(),
                            }
                        } else {
                            "Valuation unavailable".into()
                        };
                        let cargo_name = if g.refined_holding(&i.symbol).is_some() {
                            format!("{} · refined", i.name)
                        } else {
                            i.name.clone()
                        };
                        vec![cargo_name, format!("{} t", i.count), value]
                    })
                    .collect::<Vec<_>>();
                l.table(
                    ui,
                    &["Commodity", "Held", "Demand-limited estimate"],
                    &rows,
                    false,
                );
                ui.horizontal_wrapped(|ui| {
                    let mut shown = std::collections::BTreeSet::new();
                    for item in &cargo.items {
                        let symbol = item.symbol.as_str();
                        if item.count <= 0 || symbol.is_empty() || !shown.insert(symbol) { continue; }
                        if g.refined_holding(symbol).is_some() && action(ui,l.0,&format!("Mining · {symbol}")) {
                            *dest = Some(Action::Resource(symbol.into()));
                        }
                        if let Some(file) = market.filter(|file| file.market_id != 0 && crate::station::offer(file,symbol).is_some())
                            && !item.name.trim().is_empty() && action(ui,l.0,&format!("Market · {symbol}")) {
                            *dest = Some(Action::MarketGood(file.market_id,item.name.clone()));
                        }
                    }
                });
            });
        }
    }
}
