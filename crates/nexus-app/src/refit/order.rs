//! Immutable approved equipment intent, with separately observed progress.
use super::*;
pub(crate) mod itinerary;
use nexus_model::GameState;
use serde::{Deserialize, Serialize};
pub(crate) const PREFIX: &str = "[Praetorium outfitting v1]\n";
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Part {
    slot: String,
    item: String,
    blueprint: Option<(String, u8)>,
    effect: Option<String>,
    full_roll: bool,
    power: (bool, u8),
    retained_engineering: Option<serde_json::Value>,
    changed: bool,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Order {
    #[serde(default, skip_serializing_if="Option::is_none")]
    pub(crate) journey: Option<itinerary::Journey>,
    hull: String,
    ship: Option<u64>,
    baseline: Vec<u8>,
    bulkheads: String,
    armour_engineering: Option<serde_json::Value>,
    parts: Vec<Part>,
    materials: Vec<(String, u32)>,
    price: u64,
    reserve: u64,
    ceiling: Option<u64>,
    nomad: bool,
    #[serde(default)]
    hatch: Option<(bool, u8)>,
    #[serde(default)]
    new_hull: bool,
    pub since: i64,
    evidence: i64,
}
impl Order {
    pub(super) fn draft(
        h: &Hull,
        ship: Option<u64>,
        base: &Plan,
        best: &Candidate,
        r: &Request,
        text: &str,
    ) -> Draft {
        Self::build_draft(h,ship,base,best,r.budget,r.lander,text)
    }

    pub(super) fn build_draft(
        h: &Hull, ship: Option<u64>, base: &Plan, best: &Candidate,
        budget: Option<f64>, lander: bool, text: &str,
    ) -> Draft {
        let parts = best
            .plan
            .fitted
            .iter()
            .map(|m| Part {
                slot: m.slot.clone(),
                item: m.item.clone(),
                blueprint: m
                    .goal
                    .as_ref()
                    .map(|g| (g.blueprint.clone(), g.grade))
                    .or_else(|| m.blueprint.clone()),
                effect: m
                    .goal
                    .as_ref()
                    .map(|g| g.experimental.clone())
                    .unwrap_or_else(|| m.experimental.clone()),
                full_roll: m.goal.is_some(),
                power: (m.on, m.priority),
                retained_engineering: if m.goal.is_none() {
                    m.engineering.clone()
                } else {
                    None
                },
                changed: base.module_in(&m.slot) != Some(m),
            })
            .collect();
        let order = Self {
            journey: None,
            hull: h.symbol.clone(),
            ship,
            baseline: Self::signature(base),
            bulkheads: best.plan.bulkheads.clone(),
            armour_engineering: best.plan.bulkheads_engineering.clone(),
            parts,
            materials: fit::goal_materials(&best.plan),
            price: best.cost.ceil() as u64,
            reserve: best.reserve,
            ceiling: budget.map(|b| b.floor() as u64),
            nomad: lander,
            hatch: Some((best.plan.hatch, best.plan.hatch_priority)),
            new_hull: ship.is_none(),
            since: 0,
            evidence: 0,
        };
        let constraints = format!(
            "{} · estimate {} Cr plus {} Cr rebuy ({}) · ceiling {}. Verify stock and unlocks. Completion checks gross recorded purchases and a refreshed balance. Completion requires a later matching journal loadout.{}",
            ship.map_or_else(
                || "Acquire a new hull".into(),
                |id| format!("Owned ship #{id}")
            ),
            order.price,
            order.reserve,
            if best.journal_reserve {
                "journal"
            } else {
                "catalogue estimate"
            },
            order
                .ceiling
                .map_or_else(|| "unspecified".into(), |v| format!("{v} Cr")),
            if lander {
                " Nomad vehicle price excluded."
            } else {
                ""
            }
        );
        let steps = order
            .labels()
            .into_iter()
            .map(|text| Step {
                text,
                milestone: true,
                done: false,
            })
            .collect();
        Draft {
            title: format!("Fit {}", h.name),
            description: text.into(),
            constraints,
            steps,
            fitting: Some(order),
            ..Default::default()
        }
    }
    fn signature(plan: &Plan) -> Vec<u8> {
        nexus_update::sha256_bytes(&[plan.to_loadout().to_string().as_bytes()]).to_vec()
    }
    pub(crate) fn still_applicable(&self, game: &GameState) -> bool {
        if let Some(j)=&self.journey && (j.quoted_market!=game.location.station.as_ref().filter(|_|game.location.docked).map(|s|s.market_id)
            || j.storage_time!=game.fleet.stored_modules_updated.0 || j.stock_time!=itinerary::current_stock(game)) {return false;}
        if self.journey.is_some() && (self.live_plan(game).is_none() || game.fleet.measurements.pending_craft.is_some()
            || game.fleet.current_ship_id!=self.ship) {return false;}
        if self.since != 0
            || game.awaiting_loadout
            || game.fitting_changed
                > game
                    .fleet
                    .current()
                    .map(|s| s.loadout_ts)
                    .unwrap_or_default()
            || game
                .trade_capital()
                .is_none_or(|c| c < 0 || (c as u64) < self.price.saturating_add(self.reserve))
        {
            return false;
        }
        let Some(id) = self.ship else {
            return !game.fleet.ships.values().any(|s| s.ship_type == self.hull);
        };
        game.fleet
            .ships
            .get(&id)
            .filter(|s| s.ship_type == self.hull)
            .and_then(|s| s.loadout_json.as_ref())
            .and_then(|line| serde_json::from_str(line).ok())
            .and_then(|v| Plan::from_loadout(&v))
            .is_some_and(|p| Self::signature(&p) == self.baseline)
    }
    fn live_plan(&self, game: &GameState) -> Option<Plan> {
        let ship = game.fleet.current()?;
        if self.ship != Some(ship.id)
            || self.hull != ship.ship_type
            || game.awaiting_loadout
            || ship.loadout_ts.is_zero()
            || ship.loadout_ts < game.cmdr.last_login
            || ship.loadout_ts < game.fitting_changed
            || ship.loadout_ts > game.last_event
        {
            return None;
        }
        let raw: serde_json::Value = serde_json::from_str(ship.loadout_json.as_ref()?).ok()?;
        if raw["ShipID"].as_u64() != self.ship {
            return None;
        }
        Plan::from_loadout(&raw).filter(|p| p.hull == self.hull)
    }

    pub(super) fn remaining(&self, plan: Option<&Plan>) -> Vec<(String, u32)> {
        let mut needs = std::collections::BTreeMap::<String, u32>::new();
        for p in self.parts.iter().filter(|p| p.full_roll) {
            let Some((bp, grade)) = &p.blueprint else {
                return self.materials.clone();
            };
            let Some(recipe) = nexus_data::engineering::blueprint_for(&p.item, bp) else {
                return self.materials.clone();
            };
            let installed = plan
                .and_then(|v| v.module_in(&p.slot))
                .filter(|m| m.item == p.item);
            let from = installed
                .and_then(|m| {
                    let (name, level) = m.blueprint.as_ref()?;
                    if !recipe.is(name) || *level == 0 || *level > *grade {
                        return None;
                    }
                    let complete = m
                        .engineering
                        .as_ref()
                        .and_then(|e| e["Quality"].as_f64())
                        .is_some_and(|q| (0.9999..=1.).contains(&q));
                    Some(if complete {
                        level.saturating_add(1)
                    } else {
                        *level
                    })
                })
                .unwrap_or(1);
            let mut add = |key: String, n: u32| {
                let v = needs.entry(key).or_default();
                *v = v.saturating_add(n);
            };
            if from <= *grade {
                for (s, n) in nexus_data::trader::blueprint_shopping(
                    recipe,
                    from,
                    *grade,
                    fit::ROLLS_PER_GRADE,
                ) {
                    add(s, n);
                }
            }
            if let Some(effect) = &p.effect
                && !installed.and_then(|m| m.experimental.as_ref()).is_some_and(|x| x.eq_ignore_ascii_case(effect))
            {
                let Some(x) = nexus_data::engineering::experimental(effect) else {
                    return self.materials.clone();
                };
                for i in &x.cost {
                    add(i.symbol.clone(), i.count);
                }
            }
        }
        needs.into_iter().collect()
    }

    // A hypothetical loadout stays in memory. Never ingest it as a journal event.
    pub(crate) fn workshop_profile(&self, game:&GameState, cargo:u32) -> Result<(String, f64, String), String> {
        use serde_json::json;
        let hull=fit::hull(&self.hull).ok_or("Unknown workshop hull")?;
        let live=self.live_plan(game);
        let mut modules=Vec::new();
        for p in &self.parts {
            if fit::module(&p.item).is_none(){return Err(format!("Unknown module {}",p.item));}
            let mut module=json!({"Slot":p.slot,"Item":p.item,"On":p.power.0,"Priority":p.power.1});
            // Only retain existing work on a matching installed item. A goal is not an observation.
            let current=live.as_ref().and_then(|plan|plan.module_in(&p.slot)).filter(|m|m.item==p.item);
            let engineering=if let Some(m)=current {m.engineering.as_ref()} else {p.retained_engineering.as_ref()};
            if let Some(e)=engineering { module["Engineering"]=e.clone(); }
            modules.push(module);
        }
        modules.push(json!({"Slot":"Armour","Item":self.bulkheads,"Engineering":self.armour_engineering}));
        let mut plan=Plan::from_loadout(&json!({"Ship":self.hull,"Modules":modules})).ok_or("Cannot project equipment")?;
        if let Some((on,priority))=self.hatch {plan.hatch=on;plan.hatch_priority=priority;}
        let setup=fit::Setup{cargo:f64::from(cargo),..Default::default()};
        let fig=fit::figures_with(&plan,&setup).ok_or("Missing travel figures")?;
        if setup.cargo>fig.cargo{return Err(format!("{} needs cargo reduced from {cargo} t to at most {:.0} t before boarding. Review an empty hold or unload first.",hull.name,fig.cargo));}
        if !fig.jump_available || fig.range_carrying<=0. || fig.power_retracted>fig.power_generated || !fig.unknown.is_empty() ||
            !plan.module_in("FrameShiftDrive").is_some_and(|m|m.on) {return Err(format!("{} travel blocked. Check drive, power, mass and unknown equipment.",hull.name));}
        let mut profile=plan.to_loadout();
        profile["FuelCapacity"]=json!({"Main":fig.fuel,"Reserve":hull.reserve_fuel});
        profile["CargoCapacity"]=json!(fig.cargo as u32);
        profile["UnladenMass"]=json!(fig.unladen_mass);
        profile["MaxJumpRange"]=json!(fig.max_range);
        let target=self.ship.map_or_else(||"proposed hull".to_owned(),|id|format!("owned ship #{id}"));
        let mut label=format!("{} · {target} · after acquisition, before workshop · {:.1} t loaded · {cargo} t cargo · {:.1} t full tank · {:.2} ly",hull.name,fig.selected_mass,fig.fuel,fig.range_carrying);
        for p in self.parts.iter().filter(|p|p.full_roll){
            if let Some((bp,grade))=&p.blueprint && let Some(m)=plan.fitted.iter_mut().find(|m|m.slot==p.slot){
                m.goal=Some(Goal{blueprint:bp.clone(),grade:*grade,roll:1.,experimental:p.effect.clone(),exact:vec![]});
            }
        }
        if let Some(final_fit)=fit::figures_with(&plan,&setup) && final_fit.jump_available {
            label.push_str(&format!(" · final target {:.2} ly (comparison only)",final_fit.range_carrying));
        }
        Ok((profile.to_string(),fig.fuel,label))
    }

    pub(crate) fn workshops(&self) -> Vec<(String, String)> {
        let mut stops = std::collections::BTreeSet::new();
        for part in self.parts.iter().filter(|p| p.full_roll) {
            if let Some((bp, g)) = &part.blueprint
                && let Some(b) = nexus_data::engineering::blueprint_for(&part.item, bp)
            {
                for p in b.engineers_for_grade(*g) {
                    if let Some(e) = nexus_data::engineering::engineer_by_name(&p.engineer) {
                        stops.insert((e.name.clone(), e.system.clone()));
                    }
                }
            }
        }
        stops.into_iter().collect()
    }

    pub(crate) fn pending_workshops(&self,game:&GameState)->Vec<(String,String)> {
        if self.remaining(self.live_plan(game).as_ref()).is_empty(){return Vec::new()}
        if self.remote_only(game){return Vec::new()}
        let mut stops=self.workshops();
        stops.sort_by_key(|(name,_)| {
            let record=nexus_data::engineering::engineer_by_name(name);
            let rank=game.cmdr.unlocked_engineers().find(|e|e.name.eq_ignore_ascii_case(name)).and_then(|e|e.rank);
            let distance=record.zip(game.location.star_pos).map_or(u64::MAX,|(e,pos)|(100.*e.distance_to(pos)) as u64);
            (rank!=Some(5),rank.is_none(),distance)
        });
        stops
    }

    pub(crate) fn shopping(
        &self,
        game: &GameState,
    ) -> Result<(crate::shopping::Build, Vec<crate::shopping::Need>, String), String> {
        use serde_json::json;
        let mut modules:Vec<_>=self.parts.iter().map(|p|json!({
            "Slot":p.slot,"Item":p.item,"On":p.power.0,"Priority":p.power.1,
            "Engineering":p.retained_engineering.clone().or_else(||p.blueprint.as_ref().map(|(b,g)|
                json!({"BlueprintName":b,"Level":g,"ExperimentalEffect":p.effect})))
        })).collect();
        if !self.bulkheads.is_empty() {
            modules.push(json!({"Slot":"Armour","Item":self.bulkheads,"Engineering":self.armour_engineering}));
        }
        let build =
            crate::shopping::parse_build(&json!({"Ship":self.hull,"Modules":modules}).to_string())?;
        let target = self
            .ship
            .map_or_else(|| "prospective hull".into(), |id| format!("ship #{id}"));
        let needs = crate::shopping::order_needs(&build, game, self.ship)?;
        let mut notes = vec![format!(
            "{target} · original estimate {} Cr plus {} Cr reserve",
            self.price, self.reserve
        )];
        for n in needs.iter().filter(|n| n.note.is_some() && n.group!=crate::shopping::Group::Hull) {
            notes.push(format!("{} · {}",n.name,n.note.as_deref().unwrap_or_default()));
        }
        let plan = self.live_plan(game);
        let requirements = self.remaining(plan.as_ref());
        let mat = &game.inventory.materials;
        if let Some(plan) = &plan {
            let changed = || self.parts.iter().filter(|p| p.changed);
            let installed = changed()
                .filter(|p| plan.module_in(&p.slot).is_some_and(|m| m.item == p.item))
                .count();
            notes.push(format!("{installed}/{} changed slots match the item. Power, engineering and balance checked separately.",changed().count()));
        }
        if self.journey.is_none() && (!self.materials.is_empty() || !requirements.is_empty()) {
            if requirements.is_empty() {
                notes.push(
                    "Requested engineering recorded. Check final loadout and balance.".into(),
                );
            } else {
                notes.push(format!("Remaining estimate · {} · {} rolls per unfinished grade assumed. Actual rolls can vary.",
                    requirements.iter().map(|(s,n)|format!("{} × {n}",material_name(s))).collect::<Vec<_>>().join(", "),fit::ROLLS_PER_GRADE));
                if mat.updated.is_zero()
                    || mat.updated < game.cmdr.last_login
                    || mat.updated > game.last_event
                {
                    notes.push("Refresh Materials before engineering".into());
                } else {
                    let stock = mat
                        .raw
                        .iter()
                        .chain(&mat.manufactured)
                        .chain(&mat.encoded)
                        .map(|(k, v)| (k.clone(), *v))
                        .collect::<std::collections::HashMap<_, _>>();
                    let options = nexus_data::trader::plan_shopping(&requirements, &stock);
                    if options.missing.is_empty() {
                        notes.push("Recorded stock covers this estimate.".into());
                    }
                    for (s, n) in options.missing {
                        notes.push(format!("Short {} × {n}", material_name(&s)));
                    }
                    for t in options.trades {
                        notes.push(format!(
                            "Alternative · {} trader · {} × {} for {} × {}",
                            t.trader,
                            material_name(&t.give),
                            t.give_qty,
                            material_name(&t.receive),
                            t.receive_qty
                        ));
                    }
                    for gap in options.unresolved {
                        notes.push(format!(
                            "Still needed · {} × {} · check Engineering → Where to get it",
                            material_name(&gap.symbol),
                            gap.qty
                        ));
                    }
                    notes.push("Check reserves for other builds before exchanging. Stock changes only with journal evidence.".into());
                }
            }
        }
        for part in self
            .parts
            .iter()
            .filter(|p| self.journey.is_none() && p.full_roll && !requirements.is_empty())
        {
            if let Some((bp, g)) = &part.blueprint
                && let Some(b) = nexus_data::engineering::blueprint_for(&part.item, bp)
            {
                let providers = b
                    .engineers_for_grade(*g)
                    .map(|p| {
                        let ready = game.cmdr.unlocked_engineers().any(|e| {
                            e.name.eq_ignore_ascii_case(&p.engineer)
                                && e.rank.is_some_and(|rank| rank >= u32::from(*g))
                        });
                        let workshop = nexus_data::engineering::engineer_by_name(&p.engineer)
                            .map_or_else(String::new, |e| {
                                format!(
                                    " · {} in {}{}",
                                    e.base,
                                    e.system,
                                    if e.permit { " · permit required" } else { "" }
                                )
                            });
                        let workshop = if ready {
                            workshop
                        } else {
                            nexus_data::engineering::engineer_by_name(&p.engineer).map_or(
                                workshop.clone(),
                                |e| {
                                    format!(
                                        "{workshop} · discovery {} · invitation {} · unlock {}",
                                        e.discovery, e.meeting, e.unlock
                                    )
                                },
                            )
                        };
                        format!(
                            "{}{workshop} ({})",
                            p.engineer,
                            if ready {
                                "rank recorded"
                            } else {
                                "check unlock and rank"
                            }
                        )
                    })
                    .collect::<Vec<_>>();
                notes.push(format!(
                    "After fitting · {} G{g} · {}",
                    b.name,
                    providers.join(", ")
                ));
            }
        }
        if let Some(journey)=self.itinerary(game) {
            notes.insert(0,journey);
        }
        Ok((build, needs, notes.join("\n")))
    }
    fn labels(&self) -> Vec<String> {
        let mut labels = vec!["Board the intended ship and refresh its loadout".into()];
        for part in self.parts.iter().filter(|m| m.changed) {
            labels.push(format!(
                "Acquire and fit {}",
                component(&part.slot, &part.item)
            ));
        }
        if !self.materials.is_empty() {
            labels.push(
                "Gather required engineering materials or verify the completed modification".into(),
            );
        }
        if self.parts.iter().any(|p| p.full_roll) {
            if self.journey.is_some() && let Some(p)=self.parts.iter().find(|p|p.full_roll)
                && let Some((bp,g))=&p.blueprint{
                labels.push(format!("Verify {} G{g} at full quality and requested effect",nexus_data::engineering::blueprint_name(&p.item,bp)));
            } else if self.parts.iter().any(|p|p.full_roll && p.slot.eq_ignore_ascii_case("PowerDistributor")) {
                labels.push("Verify Charge Enhanced G5 at full quality and Super Conduits on the distributor".into());
            } else {
                labels.push("Engineer the drive · G5 increased range, fully rolled".into());
            }
        }
        if self.nomad {
            labels.push("Acquire and launch a Nomad from the fitted vessel bay".into());
        }
        labels.push("Verify the full approved loadout and remaining rebuy reserve".into());
        if let Some(system)=self.journey.as_ref().and_then(|j|j.home.as_ref()){
            labels.push(format!("Return to {system} after fitting"));
        }
        labels
    }
    pub(crate) fn requirements(&self) -> String {
        let mut lines = self
            .parts
            .iter()
            .map(|p| {
                format!(
                    "{}{}{} · P{}{}",
                    component(&p.slot, &p.item),
                    p.blueprint
                        .as_ref()
                        .map_or_else(String::new, |(b, g)| format!(
                            " · {} G{g}",
                            nexus_data::engineering::blueprint_name(&p.item, b)
                        )),
                    p.effect.as_ref().map_or_else(String::new, |e| format!(
                        " · {}",
                        nexus_data::engineering::experimental(e)
                            .map_or(e.as_str(), |v| v.name.as_str())
                    )),
                    p.power.1.saturating_add(1),
                    if p.power.0 { "" } else { " off" }
                )
            })
            .collect::<Vec<_>>();
        if self.hatch.is_none() {
            lines.push("Earlier fitting order lacks hatch settings. Request a new comparison before completing.".into());
        }
        if !self.materials.is_empty() {
            lines.push(format!(
                "Materials (estimated) · {}",
                self.materials
                    .iter()
                    .map(|(s, n)| format!("{} × {n}", material_name(s)))
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        if self.evidence > 0 {
            lines.push(format!(
                "Ship #{} · journal {}",
                self.ship.unwrap_or_default(),
                nexus_journal::Timestamp(self.evidence).to_iso()
            ));
        }
        lines.join("\n")
    }
    pub(crate) fn valid(&self, d: &Draft) -> bool {
        self.parts.len() <= 128
            && !self.parts.is_empty()
            && self.materials.len() <= 128
            && self
                .ceiling
                .is_none_or(|b| self.price.saturating_add(self.reserve) <= b)
            && self.baseline.len() == 32
            && self.labels().len() == d.steps.len()
            && matches!(d.criterion, crate::objectives::Criterion::Manual(1))
    }
    pub(crate) fn confirmed(&self, steps: &[Step], game: &GameState) -> bool {
        let mut current = self.clone();
        let mut check = steps.to_vec();
        current.observe(&mut check, game);
        self.evidence > self.since && current == *self && check.iter().all(|s| s.done)
    }
    pub(crate) fn observe(&mut self, steps: &mut [Step], game: &GameState) -> bool {
        let invalidate = |steps: &mut [Step]| {
            let changed = steps.iter().any(|s| s.done);
            for step in steps {
                step.done = false;
            }
            changed
        };
        let Some(ship) = game.fleet.current() else {
            return invalidate(steps);
        };
        if ship.ship_type != self.hull
            || self.ship.is_some_and(|id| id != ship.id)
            || game.awaiting_loadout
            || game.fitting_changed > ship.loadout_ts
            || ship.loadout_ts.0 <= self.since
            || ship.loadout_ts.0 < self.evidence
            || ship.loadout_ts < game.cmdr.last_login
            || self.ship.is_none()
                && (ship.acquired.0 <= self.since || ship.acquired > ship.loadout_ts)
        {
            return invalidate(steps);
        }
        let Some(raw) = ship
            .loadout_json
            .as_ref()
            .and_then(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        else {
            return invalidate(steps);
        };
        let mut slots = std::collections::HashSet::new();
        if raw["ShipID"].as_u64() != Some(ship.id)
            || raw["Rebuy"].as_i64() != Some(ship.rebuy)
            || raw["Modules"].as_array().is_none_or(|ms| {
                ms.iter().any(|m| {
                    m["Slot"]
                        .as_str()
                        .is_none_or(|n| !slots.insert(n.to_ascii_lowercase()))
                        || m["Item"].as_str().is_none()
                        || !m["On"].is_boolean()
                        || m["Priority"].as_u64().is_none_or(|n| n > 4)
                })
            })
        {
            return invalidate(steps);
        }
        let Some(plan) = Plan::from_loadout(&raw) else {
            return invalidate(steps);
        };
        if plan.hull != self.hull || steps.len() != self.labels().len() {
            return invalidate(steps);
        }
        let hull_cost = if self.new_hull {
            game.purchased_hulls
                .iter()
                .rev()
                .find(|(at, id, _)| *id == ship.id && at.0 > self.since && *at <= ship.acquired)
                .and_then(|x| x.2)
        } else {
            Some(0)
        };
        let spend = hull_cost.and_then(|price| {
            game.fitting_expenses
                .iter()
                .filter(|(at, id, _)| at.0 > self.since && id.is_none_or(|id| id == ship.id))
                .try_fold(price, |sum, (at, id, cost)| {
                    if *at > ship.loadout_ts || *at >= game.history.credit_observed_at {
                        return None;
                    }
                    (*id)?;
                    sum.checked_add((*cost)?)
                })
        });
        let equipped = |part: &Part| plan.module_in(&part.slot).filter(|m| m.item == part.item);
        let exact = |p: &Part| {
            equipped(p).is_some_and(|m| {
                let blueprint = match (&p.blueprint, &m.blueprint) {
                    (Some((b, g)), Some((b2, g2))) => b.eq_ignore_ascii_case(b2) && g == g2,
                    (None, None) => true,
                    _ => false,
                };
                blueprint
                    && (m.on, m.priority) == p.power
                    && (p.full_roll || p.retained_engineering == m.engineering)
                    && (p.effect == m.experimental || p.full_roll && p.effect.as_deref().zip(m.experimental.as_deref())
                        .is_some_and(|(a,b)|a.eq_ignore_ascii_case(b)))
                    && (!p.full_roll
                        || m.engineering.as_ref().is_some_and(|e| {
                            e["Level"].as_u64() == p.blueprint.as_ref().map(|(_, g)| u64::from(*g))
                                && e["Quality"]
                                    .as_f64()
                                    .is_some_and(|q| (0.9999..=1.0).contains(&q))
                        }))
            })
        };
        let engineered = self.parts.iter().filter(|p| p.full_roll).all(exact);
        let mut flags = vec![true];
        flags.extend(
            self.parts
                .iter()
                .filter(|p| p.changed)
                .map(|p| equipped(p).is_some()),
        );
        if !self.materials.is_empty() {
            let mat = &game.inventory.materials;
            flags.push(
                engineered
                    || (mat.updated.0 > self.since
                        && mat.updated >= game.cmdr.last_login
                        && mat.updated <= game.last_event
                        && self
                            .remaining(Some(&plan))
                            .iter()
                            .all(|(s, n)| mat.count(s) >= i64::from(*n))),
            );
        }
        if self.parts.iter().any(|p| p.full_roll) {
            flags.push(engineered);
        }
        if self.nomad {
            flags.push(
                ship.nomad_launch >= ship.loadout_ts
                    && plan.fitted.iter().any(|m| nomad_bay(&m.item)),
            );
        }
        flags.push(
            self.hatch == Some((plan.hatch,plan.hatch_priority))
                && self.parts.len() == plan.fitted.len()
                && game.history.credit_observed_at.0 > self.since
                && (game.fitting_changed.is_zero() || game.history.credit_observed_at > game.fitting_changed)
                && spend.is_some()
                && plan.bulkheads == self.bulkheads
                && plan.bulkheads_engineering == self.armour_engineering
                && self.parts.iter().all(exact)
                // Do not certify a reserve from an absent quote or silently
                // increase the approved combined budget after a refit.
                && ship.rebuy > 0
                && self.ceiling.is_none_or(|limit| {
                    self.price.max(spend.unwrap_or_default()).saturating_add(ship.rebuy as u64) <= limit
                })
                && game
                    .trade_capital()
                    .is_some_and(|c| c >= ship.rebuy && c as u64 >= self.reserve),
        );
        if let Some(home)=self.journey.as_ref().and_then(|j|j.home.as_ref()){
            flags.push(flags.iter().all(|v|*v) && game.journal_arrival_in_session
                && game.location.last_arrival.0>self.since
                && game.location.last_arrival>=game.fitting_changed
                && game.location.last_arrival<=game.last_event
                && game.location.system.eq_ignore_ascii_case(home)
                && !game.location.hyperspace && game.aboard()==Some(ship.id));
        }
        let changed = self.evidence != ship.loadout_ts.0
            || steps.iter().zip(&flags).any(|(s, v)| s.done != *v);
        self.ship = Some(ship.id);
        self.evidence = ship.loadout_ts.0;
        for (s, v) in steps.iter_mut().zip(flags) {
            s.done = v;
        }
        changed
    }
}

#[test]
fn partial_drive_retains_incomplete_grade_and_workshop_options() {
    let (draft, _) = super::fixture_order();
    let mut order = draft.fitting.unwrap();
    let part = order
        .parts
        .iter_mut()
        .find(|p| p.slot.eq_ignore_ascii_case("FrameShiftDrive"))
        .unwrap();
    part.full_roll = true;
    part.blueprint = Some(("FSD_LongRange".into(), 5));
    let mut ship = Plan::stock(fit::hull("python").unwrap());
    ship.set(&part.slot, Some(&part.item));
    let recipe = |quality: f64| {
        let mut plan = ship.clone();
        let drive = plan
            .fitted
            .iter_mut()
            .find(|f| f.slot.eq_ignore_ascii_case("FrameShiftDrive"))
            .unwrap();
        drive.blueprint = Some(("FSD_LongRange".into(), 5));
        drive.engineering = Some(serde_json::json!({"Level":5,"Quality":quality}));
        order.remaining(Some(&plan))
    };
    let partial = recipe(0.7);
    assert!(!partial.is_empty() && partial != order.remaining(None));
    assert_eq!(partial, recipe(1.1));
    assert!(recipe(1.).is_empty());
    assert!(order.workshops().iter().any(|(_, s)| s == "Deciat"));
    let notes = order.shopping(&GameState::default()).unwrap().2;
    assert!(
        notes.contains("Refresh Materials")
            && notes.contains("invitation")
            && notes.contains("Deciat"),
        "{notes}"
    );
}

#[test]
fn workshop_uses_unmodified_travel_drive_and_rejects_excess_cargo() {
    let game=GameState::default();
    for name in ["Dolphin","Python","Type-11"] {
        let h=fit::hulls().iter().find(|h|h.name.starts_with(name)).expect(name);
        let text=format!("Build an engineered {} for maximum jump range under 900 million",h.name);
        let request=parse(&text).unwrap();
        let base=Plan::stock(h);
        let best=search(h,&base,false,&request).remove(0);
        let mut order=Order::draft(h,None,&base,&best,&request,&text).fitting.unwrap();
        let (json,tank,label)=order.workshop_profile(&game,0).unwrap();
        let travel=nexus_spansh::ShipProfile::from_loadout_json(&json).unwrap();
        assert_eq!(travel.ship,h.symbol);
        assert!(!travel.fsd_engineered && tank==travel.tank_size);
        assert!(label.contains("proposed hull") && label.contains("final target"));
        assert!(order.workshop_profile(&game,travel.cargo_capacity+1).is_err());
        order.ship=Some(77);
        assert!(order.workshop_profile(&game,0).unwrap().2.contains("owned ship #77"));
    }
}
