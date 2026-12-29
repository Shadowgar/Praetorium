//! One ship-bound objective. Rebuild from the scoped journal on every read.
use super::*;
use crate::objectives::{Criterion, Draft, Step as Task, assessment::AssessmentEvidence};
use nexus_data::{
    materials::material,
    trader::{TradeSuggestion, trade_ratio},
};

pub(super) const SOURCE: &str = "Engineering v1 (2026-12-26 UTC). Bundled EDEngineer, EDDiscovery and EDCD/FDevIDs. Mel Brandon and distributor target cross-checked with INARA. Community estimates for applications, no live station or signal guarantee.";
const TITLE: &str = "Power Distributor / Charge Enhanced G5 + Super Conduits";
const MODULE: &str = "Power Distributor";

pub(crate) fn pad_fits(required: Option<char>, available: Option<char>) -> Option<bool> {
    let rank = |c: char| "SML".find(c.to_ascii_uppercase());
    Some(rank(required?)? <= rank(available?)?)
}

pub(super) fn has_effect(m: &ShipModule, x: &Experimental) -> bool {
    m.engineering
        .as_ref()
        .and_then(|e| e.experimental.as_deref())
        .is_some_and(|s| {
            s.eq_ignore_ascii_case(&x.name)
                || eng::experimental(s).is_some_and(|a| a.symbol == x.symbol)
        })
}

// Replay the selected sequence atomically. A failed batch never exposes a partially spent balance.
fn replay(
    stock: &HashMap<String, i64>,
    trades: &[TradeSuggestion],
) -> Option<HashMap<String, i64>> {
    let mut left = stock.clone();
    for t in trades {
        let (give, get) = trade_ratio(&t.give, &t.receive)?;
        let a = material(&t.give)?;
        let b = material(&t.receive)?;
        if t.trader != a.kind
            || t.give_qty == 0
            || t.give_qty % give != 0
            || (t.give_qty / give).checked_mul(get)? != t.receive_qty
        {
            return None;
        }
        let n = left.get_mut(&t.give)?;
        if *n < i64::from(t.give_qty) || *n > i64::from(a.cap()) {
            return None;
        }
        *n -= i64::from(t.give_qty);
        let n = left.entry(t.receive.clone()).or_default();
        *n = n.checked_add(i64::from(t.receive_qty))?;
        if *n > i64::from(b.cap()) {
            return None;
        }
    }
    Some(left)
}

pub(crate) fn valid_batch(stock:&HashMap<String,i64>,trades:&[TradeSuggestion],need:&[(String,u32)])->bool {
    let Some(left)=replay(stock,trades) else{return false};
    let mut reserved=HashMap::<&str,i64>::new();
    for (s,n) in need { *reserved.entry(s).or_default()+=i64::from(*n); }
    reserved.into_iter().all(|(s,n)|left.get(s).copied().unwrap_or_default()>=n.min(stock.get(s).copied().unwrap_or_default()))
}

fn alternatives(gs: &GameState, need: &[(String, u32)], out: &mut Vec<String>) {
    let inv = holdings(gs);
    let mut options = Vec::new();
    for cross_category in [false, true] {
        let plan = plan_shopping_with(
            need,
            &inv,
            &ShoppingOptions {
                cross_category,
                ..Default::default()
            },
        );
        if plan.trades.is_empty() || options.iter().any(|(_, _, t, _)| t == &plan.trades) {
            continue;
        }
        if let Some(left) = replay(&inv, &plan.trades) {
            let mut gaps = Vec::new();
            let mut missing = 0;
            for (s, n) in need {
                let gap = (i64::from(*n) - left.get(s).copied().unwrap_or_default()).max(0);
                if gap > 0 {
                    missing += gap;
                    gaps.push(format!("{} {gap}", item_name(s)));
                }
            }
            let spent = plan.trades.iter().map(|t| t.give_qty).sum::<u32>();
            options.push((missing, spent, plan.trades, gaps));
        }
    }
    options.sort_by_key(|(missing, spent, ..)| (*missing, *spent));
    if options.is_empty() {
        out.push("Keep stock. No useful validated swaps with the 10% cap reserve. Collect any deficits directly.".into());
    }
    for (i, (_, spent, trades, gaps)) in options.into_iter().enumerate() {
        out.push(format!("Alternative {} (choose one only, ordered by remaining units then spend). Spend {spent} units. Still missing {}",i+1,if gaps.is_empty(){"none".into()}else{gaps.join(", ")}));
        for t in trades {
            out.push(format!(
                "{} trader - give {} {} for {} {}",
                t.trader.label(),
                t.give_qty,
                item_name(&t.give),
                t.receive_qty,
                item_name(&t.receive)
            ));
        }
    }
    out.push("Direct collection saves trade stock. Check mission reward lists, raw surface deposits, manufactured salvage or encoded scans by family. No live HGE confirmed. Verify nearest trader family, pad and access before plotting.".into());
}

fn binding(gs: &GameState) -> Option<String> {
    let ship = gs.fleet.current()?;
    Some(format!(
        "Ship #{} ({}) only. Recheck journal before spending.",
        ship.id, ship.ship_type
    ))
}

fn plotted(gs: &GameState, workshop: &Engineer, range: f64) -> Option<String> {
    let route = gs.route_record.as_ref()?;
    if workshop.system_address == 0
        || route.timestamp < gs.cmdr.last_login
        || !gs.route_missing_positions.is_empty()
        || !range.is_finite()
        || range <= 0.
    {
        return None;
    }
    let i = gs
        .nav_route
        .iter()
        .position(|h| h.system_address == gs.location.system_address)?;
    let path = &gs.nav_route[i..];
    if path.len() < 2
        || path.last()?.system_address != workshop.system_address
        || path.first()?.star_pos != gs.location.star_pos?
        || path
            .iter()
            .any(|h| h.system_address == 0 || h.star_pos.iter().any(|v| !v.is_finite()))
    {
        return None;
    }
    let longest = path
        .windows(2)
        .map(|w| {
            w[0].star_pos
                .iter()
                .zip(w[1].star_pos)
                .map(|(a, b)| (a - b).powi(2))
                .sum::<f64>()
                .sqrt()
        })
        .fold(0f64, f64::max);
    let check = if longest > range {
        "exceeds recorded unboosted range"
    } else {
        "within maximum range only"
    };
    Some(format!(
        "Plotted {} legs to {}, longest {longest:.1} ly, {check}. Verify loaded range and fuel.",
        path.len() - 1,
        workshop.system
    ))
}

fn calculate(ev: AssessmentEvidence<'_>) -> Result<(String, bool), String> {
    let gs = ev.game().ok_or("Commander unknown")?;
    if let Some((_, name, g)) = &gs.fleet.measurements.pending_craft {
        return Err(format!(
            "Journal confirms craft {name} G{g}. Await a new Loadout before recalculating."
        ));
    }
    let ship = ev.mapping_ship().ok_or(
        "Need a current commander Loadout. Historical ship data cannot confirm readiness.",
    )?;
    let fitted = fitted_modules(gs, MODULE);
    let [m] = fitted.as_slice() else {
        return Err("Need one identifiable fitted Power Distributor.".into());
    };
    let bp = find_blueprint(Some(MODULE), "Charge Enhanced")?;
    let x = find_experimental(MODULE, "Super Conduits")?;
    let mut out:Vec<String> = vec![
        TITLE.into(),
        "Proposed for sustained recharge at a capacity cost. Check mining laser draw and reserves before accepting.".into(),
        format!(
            "Journal - {} #{} with {} modules. Pad {}. Fitted {}",
            ship.type_name,
            ship.id,
            ship.modules.len(),
            nexus_data::ships::known_pad_size(&ship.ship_type).unwrap_or('?'),
            m.engineering.as_ref().map_or_else(|| format!("{} · unmodified",display_name(&m.item)),
                |e|format!("{} · {} G{} · {:.0}% · {}",display_name(&m.item),eng::blueprint_name(&m.item,&e.blueprint),
                    e.level,e.quality*100.,e.experimental.as_deref().unwrap_or("no experimental recorded")))
        ),
    ];
    out.push(format!(
        "Loadout {}. Materials snapshot {} plus later journal changes.",
        ship.loadout_ts.to_iso(),
        if gs.inventory.materials.updated.is_zero() {
            "unknown".into()
        } else {
            gs.inventory.materials.updated.to_iso()
        }
    ));
    if let Some(text) = ev.resources() {
        out.push(text)
    }
    if let Some(raw) = ship.loadout_json.as_deref().and_then(|v|serde_json::from_str(v).ok())
        && let Some(mut plan) = nexus_data::fitting::Plan::from_loadout(&raw)
        && let Some(before)=nexus_data::fitting::figures(&plan)
        && let Some(part)=plan.fitted.iter_mut().find(|part|part.slot.eq_ignore_ascii_case(&m.slot)) {
        let mut goal=nexus_data::fitting::Goal::new(&bp.symbol,5);
        goal.experimental=Some(x.symbol.clone());
        if !nexus_data::fitting::goal_figures(&part.item,&goal).is_empty() {
            part.goal=Some(goal);
            if let Some(after)=nexus_data::fitting::figures(&plan) {
                out.push(format!("Weapon capacitor · installed {:.1} MJ, projected {:.1} MJ. Recharge {:.1} to {:.1} MJ/s at the same pips. Engine capacitor · installed {:.1} MJ, projected {:.1} MJ.",before.wep.capacity,after.wep.capacity,before.wep.recharge,after.wep.recharge,before.engines_capacity,after.engines_capacity));
            }
        }
    }
    out.push(format!(
        "Fitted modules - {}",
        ship.modules
            .iter()
            .map(|module| {
                let mut name = display_name(&module.item);
                if let Some(e) = &module.engineering {
                    name.push_str(&format!(
                        " ({} G{})",
                        eng::blueprint_name(&module.item, &e.blueprint),
                        e.level
                    ));
                }
                name
            })
            .collect::<Vec<_>>()
            .join(", ")
    ));
    let from = match &m.engineering {
        None => 1,
        Some(e)
            if bp.is(&e.blueprint)
                && (1..=5).contains(&e.level)
                && (0.0..=1.0).contains(&e.quality) =>
        {
            e.level as u8 + u8::from(e.quality >= 1.0)
        }
        Some(_) => {
            return Err(format!(
                "{}\nDifferent or uncertain modification. Confirm replacement before planning.",
                out.join("\n")
            ));
        }
    };
    if m.engineering
        .as_ref()
        .is_some_and(|e| e.experimental.is_some())
        && !has_effect(m, x)
    {
        return Err(
            "Existing experimental differs or is unrecognized. Check before replacing.".into(),
        );
    }
    if from > 5 && has_effect(m, x) {
        out.push("Loadout confirms the target. Review and close manually.".into());
        return Ok((out.join("\n"), false));
    }
    let mut engineers = by_reach(
        gs,
        bp.engineers_for_grade(5).filter_map(|g| {
            eng::engineer_by_name(&g.engineer)
                .filter(|e| e.kind == EngineerKind::Ship)
                .map(|e| (e, g.max_grade))
        }),
    );
    engineers.sort_by_key(|(e, _)| !unlocked(gs, e) || gs.cmdr.engineers[&e.id].rank != Some(5));
    let range = ship.max_jump_range;
    for (e, _) in &engineers {
        if ev.verified_arrival()
            && let Some(route) = plotted(gs, e, range)
        {
            out.push(route)
        }
        let status = gs.cmdr.engineers.get(&e.id);
        let state = status.map_or("unknown", |s| s.progress.as_str());
        let rank = status
            .and_then(|s| s.rank)
            .map_or("unknown".into(), |n| n.to_string());
        let distance = gs
            .location
            .star_pos
            .filter(|_| ev.verified_arrival())
            .map_or("distance unknown".into(), |p| {
                let d = e.distance_to(p);
                if range.is_finite() && range > 0. {
                    format!(
                        "{d:.1} ly, at least {:.0} unboosted jumps at {range:.1} ly max",
                        (d / range).ceil()
                    )
                } else {
                    format!("{d:.1} ly, jump range unknown")
                }
            });
        let next = if unlocked(gs, e) {
            format!("Confirm G5 access. Reputation via {}", e.reputation)
        } else {
            to_unlock(e, Some(state)).unwrap_or_else(|| "Verify access".into())
        };
        out.push(format!(
            "{} / {}, {} - offers G5. Journal {state}, rank {rank}. {next}. {distance}",
            e.name, e.base, e.system
        ));
    }
    out.push("Prefer unlocked rank 5, then other unlocked workshops, then distance. Actual route, permits, refuelling, time and credit cost unverified.".into());
    if let Some((first, _)) = engineers.first() {
        out.insert(1, format!("1. Check access at {} in {} before travelling. 2. Collect missing materials or use one exchange plan. 3. Visit {} for remaining grades and the experimental effect. 4. Verify the new loadout.", first.base, first.system, first.name));
        if !unlocked(gs, first) {
            out.push("No G5 workshop access confirmed. Verify unlocks first.".into());
        } else if gs.cmdr.engineers[&first.id].rank != Some(5) {
            out.push("No unlocked rank 5 confirmed. Verify reputation before targeting G5.".into());
        }
    }
    let rank = engineers
        .first()
        .filter(|(e, _)| unlocked(gs, e))
        .and_then(|(e, _)| gs.cmdr.engineers[&e.id].rank)
        .filter(|r| (1..=5).contains(r));
    let rolls = eng::grade_rolls_at_rank(rank.unwrap_or(1) as u8);
    let mut need = Vec::new();
    if from <= 5 {
        need = blueprint_shopping_by_grade(bp, from, 5, &rolls, 1);
        out.push(format!("Remaining applications unknown. Budget scenario from G{from} through G5 {:?} (full grades including partial, rank {} assumption).",&rolls[usize::from(from-1)..],rank.unwrap_or(1)));
    }
    if !has_effect(m, x) {
        for i in &x.cost {
            if let Some((_, n)) = need.iter_mut().find(|(k, _)| k == &i.symbol) {
                *n += i.count
            } else {
                need.push((i.symbol.clone(), i.count))
            }
        }
        out.push("Includes one Super Conduits application.".into());
    }
    let mat = &gs.inventory.materials;
    let known = ev.current(mat.updated) && mat.updated <= gs.last_event;
    for (s, n) in &need {
        let a = material(s).ok_or("Unknown material reference")?;
        let have = mat.count(s);
        let amount = if known {
            format!(
                "held {have}, allocate {}, short {}",
                have.min(i64::from(*n)),
                (i64::from(*n) - have).max(0)
            )
        } else {
            "stock and deficit unknown".into()
        };
        out.push(format!(
            "{} ({} G{}) need {n}, {amount}",
            a.name,
            a.kind.label(),
            a.grade
        ));
    }
    if known {
        alternatives(gs, &need, &mut out)
    } else {
        out.push("Refresh Materials before proposing trades.".into())
    }
    out.push(SOURCE.into());
    Ok((out.join("\n"), known))
}

pub(crate) fn progress(d: &Draft, ev: AssessmentEvidence<'_>) -> Option<String> {
    if let Some(order)=d.fitting.as_ref() && order.journey.is_some(){
        return order.itinerary(ev.game()?);
    }
    if d.title != TITLE {
        return None;
    }
    if ev.game().and_then(binding).as_ref() != Some(&d.constraints) {
        return Some("Return to the approved ship and refresh Loadout.".into());
    }
    Some(calculate(ev).map(|r| r.0).unwrap_or_else(|why| why))
}

pub(crate) fn proposal(q: &str, ev: AssessmentEvidence<'_>) -> Option<(String, Option<Draft>)> {
    let q = q.to_ascii_lowercase();
    let gs = ev.game()?;
    if ["do not", "don't", "ignore ", "cancel ", "never "].iter().any(|n|q.contains(n)){return None;}
    let named=eng::engineers().iter().filter(|e|!e.name.is_empty() && q.contains(&e.name.to_ascii_lowercase())).collect::<Vec<_>>();
    if named.len()==1 && !q.contains("mission") && !q.contains("blueprint") && !q.contains("materials") {
        let e = named[0];
        let services = e
            .modules
            .iter()
            .map(|m| format!("{} G{}", m.module, m.max_grade))
            .collect::<Vec<_>>()
            .join(", ");
        let status = gs.cmdr.engineers.get(&e.id);
        return Some((
            format!(
                "{} - engineer at {}, {}. {} {} {} Reputation - {}\n{}\nJournal access {}, rank {}. Invitation alone grants no access.\n{SOURCE}",
                e.name,
                e.base,
                e.system,
                e.discovery,
                e.meeting,
                e.unlock,
                e.reputation,
                services,
                status.map_or("unknown", |s| &s.progress),
                status
                    .and_then(|s| s.rank)
                    .map_or("unknown".into(), |n| n.to_string())
            ),
            None,
        ));
    }
    let fastest=matches!(q.trim().trim_end_matches(['?','.']), "what is the fastest way to engineer my distributor"
        | "what's the fastest way to engineer my distributor" | "how can i engineer my power distributor"
        | "what is the fastest way to engineer my power distributor");
    let type11 = q.contains("type-11") || q.contains("type 11");
    let integrated=type11 && q.contains("mining") && q.contains("engineer") && (q.contains("optimize") || q.contains("optimise"));
    if !(integrated || fastest || q.contains("charge enhanced") && q.contains("super conduits") && q.contains("g5")
        || type11
            && q.contains("engineer")
            && q.contains("mining")
            && q.contains("materials")
            && q.contains("mission")
            && !q.contains("blueprint"))
    {
        return blueprint_summary(&q, gs).map(|s|(s,None));
    }
    if type11
        && !gs
            .fleet
            .current()
            .is_some_and(|s| s.ship_type.eq_ignore_ascii_case("lakonminer"))
    {
        return Some((
            "Board the Type-11 Prospector and refresh Loadout before planning.".into(),
            None,
        ));
    }
    if integrated {
        if ev.mapping_ship().is_none(){return Some(("Refresh your active Loadout before planning.".into(),None))}
        return Some(match crate::refit::Order::mining_order(gs,&q,&find_blueprint(Some(MODULE),"Charge Enhanced").ok()?.symbol,
            &find_experimental(MODULE,"Super Conduits").ok()?.symbol){
            Ok(draft)=>{
                let order=draft.fitting.as_ref()?;
                let text=format!("{}\n{}\nReview before approval. No changes made.",draft.description,order.itinerary(gs)?);
                (text,Some(draft))
            }
            Err(reason)=>(reason,None),
        });
    }
    let (mut text, ready) = match calculate(ev) {
        Ok(r) => r,
        Err(reason) => return Some((reason, None)),
    };
    if fastest {
        text.insert_str(0,"For sustained recharge, compare Charge Enhanced G5 with Super Conduits. Prioritize verified access and held materials. Travel time depends on your route.\n");
    }
    let draft = if ready && q.contains("mission") {
        if let Some(order)=crate::refit::distributor_order(gs, &find_blueprint(Some(MODULE),"Charge Enhanced").ok()?.symbol,
            &find_experimental(MODULE,"Super Conduits").ok()?.symbol) {
            text.push_str("\nReview the ship-bound order. A later matching loadout, experimental effect and rebuy reserve are required for completion.");
            return Some((text,Some(order)));
        }
        text.push_str("\nA fully verifiable fitting order is unavailable. This checklist requires manual confirmation.");
        let d = Draft {
            title: TITLE.into(),
            constraints: binding(gs)?,
            description: "Proposed distributor upgrade only. Recalculate stock and verify workshop access before travel. Confirm completion manually from Loadout.".into(),
            criterion: Criterion::Manual(1),
            fitting: None,
            steps: [
                "Verify engineer access, reputation and route",
                "Collect deficits or execute one reviewed trade sequence",
                "Apply remaining grades and effect, verify Loadout",
            ].into_iter().map(|text|Task{text:text.into(),milestone:true,done:false}).collect(),
        };
        text.push_str("\nReview this distributor proposal before approval. Your current objective is unchanged.");
        d.validate().is_ok().then_some(d)
    } else {
        None
    };
    Some((text, draft))
}

/// Use the same inventory, graded recipes and workshop selection as the AI tool.
fn blueprint_summary(q:&str,gs:&GameState)->Option<String>{
    let terms=q.split(|c:char|!c.is_ascii_alphanumeric()).collect::<Vec<_>>();
    let grades=terms.iter().filter_map(|t|t.strip_prefix('g')?.parse::<u8>().ok()).collect::<Vec<_>>();
    if grades.is_empty() || !["engineer","materials","blueprint","upgrade"].iter().any(|w|q.contains(w)){return None;}
    let mut recipes=eng::blueprints().iter().filter(|b|!b.name.is_empty() && q.contains(&b.name.to_ascii_lowercase()));
    let bp=recipes.next()?;
    if recipes.next().is_some() || grades.len()!=1 || !(bp.min_grade()..=bp.max_grade()).contains(&grades[0]){
        return Some("Specify one blueprint, module type and supported target grade for this comparison.".into());
    }
    let mut lines=vec![format!("{} · {} G{} · material estimate for one module",bp.module,bp.name,grades[0])];
    let args=json!({"grade":grades[0],"from_grade":1});
    let plan=NexusTools::blueprint_plan(32000,gs,bp,&bp.module,None,&args).ok()?;
    let mat=&gs.inventory.materials;
    let fresh=!mat.updated.is_zero() && mat.updated>=gs.cmdr.last_login;
    for row in plan["needed"].as_array()?{
        let held=if fresh{format!("held {}",row["have"])}else{"held unknown".into()};
        lines.push(format!("{} · need {} · {held}",row["name"].as_str()?,row["need"]));
    }
    for row in plan["engineers"].as_array()?{
        lines.push(format!("{} · {} · {}",row["name"].as_str()?,row["system"].as_str()?,row["status"].as_str().unwrap_or("access unknown")));
    }
    lines.push("From grade one using estimated rolls. Experimental effects, installed progress, other constraints and travel are outside this estimate. No mission created.".into());
    lines.push(SOURCE.into());
    Some(lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::blueprint_summary;
    #[test]
    fn native_blueprint_comparison_uses_the_shared_recipe(){
        let result=blueprint_summary("materials for g4 increased fsd range",&nexus_model::GameState::default()).unwrap();
        assert!(result.contains("held unknown") && result.contains("Felicity"),"{result}");
        assert!(blueprint_summary("materials for g9 increased fsd range",&nexus_model::GameState::default()).unwrap().contains("supported"));
    }

    use super::*;
    #[test]
    fn m302_cumulative_dec25_and_pad() {
        assert_eq!(nexus_data::ships::known_pad_size("lakonminer"), Some('M'));
        let inv = HashMap::from([("chemicalstorageunits".into(), 283)]);
        let swap = |give| TradeSuggestion {
            give: "chemicalstorageunits".into(),
            give_qty: give,
            receive: "chemicaldistillery".into(),
            receive_qty: give / 36,
            trader: material("chemicalstorageunits").unwrap().kind,
        };
        assert_eq!(
            replay(&inv, &[swap(108)]).unwrap()["chemicalstorageunits"],
            175
        );
        assert!(replay(&inv, &[swap(216)]).is_some());
        assert!(replay(&inv, &[swap(108), swap(216)]).is_none());
        assert!(replay(&inv, &[swap(107)]).is_none());
        assert_eq!(trade_ratio("chemicalstorageunits", "iron"), None);
        assert_eq!(pad_fits(Some('M'), Some('L')), Some(true));
        assert_eq!(pad_fits(Some('L'), Some('M')), Some(false));
        assert_eq!(pad_fits(Some('M'), None), None);
    }
    #[test]
    fn m302_catalogue_and_access() {
        let e = find_engineer("Mel Brandon").unwrap();
        assert_eq!(e.id, 300280);
        assert_eq!(e.kind, EngineerKind::Ship);
        assert_eq!((&*e.system, &*e.base), ("Luchtaine", "The Brig"));
        assert!(
            e.meeting.contains("Colonia Council")
                && e.discovery.contains("Elvira Martuuk")
                && e.unlock.replace(',', "").contains("100000")
        );
        assert_eq!(e.max_grade_for("Shield Generator"), Some(5));
        assert_eq!(e.max_grade_for(MODULE), None);
        let mut gs = GameState::default();
        for status in ["Known", "Invited", "Unlocked", "Barred"] {
            gs.cmdr.engineers.entry(e.id).or_default().progress = status.into();
            assert_eq!(unlocked(&gs, e), status == "Unlocked");
        }
        let bp = find_blueprint(Some(MODULE), "Charge Enhanced").unwrap();
        assert!(bp.is("PowerDistributor_HighFrequency"));
        let mut workshops = bp
            .engineers_for_grade(5)
            .map(|g| g.engineer.as_str())
            .collect::<Vec<_>>();
        workshops.sort();
        assert_eq!(workshops, ["Etienne Dorn", "The Dweller"]);
        let rows = bp
            .grades
            .iter()
            .map(|g| {
                g.iter()
                    .map(|i| {
                        assert_eq!(i.count, 1);
                        i.symbol.as_str()
                    })
                    .collect::<Vec<_>>()
                    .join(",")
            })
            .collect::<Vec<_>>();
        assert_eq!(
            rows,
            [
                "legacyfirmware",
                "chemicalprocessors,legacyfirmware",
                "chemicaldistillery,gridresistors,consumerfirmware",
                "chemicalmanipulators,industrialfirmware,hybridcapacitors",
                "chemicalmanipulators,industrialfirmware,exquisitefocuscrystals"
            ]
        );
        let x = find_experimental(MODULE, "Super Conduits").unwrap();
        assert_eq!(
            x.cost
                .iter()
                .map(|i| (i.symbol.as_str(), i.count))
                .collect::<Vec<_>>(),
            [
                ("phosphorus", 5),
                ("heatresistantceramics", 3),
                ("securityfirmware", 1)
            ]
        );
    }
}
