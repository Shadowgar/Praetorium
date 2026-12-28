//! Immutable approved equipment intent, with separately observed progress.
use super::*;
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
            hull: h.symbol.clone(),
            ship,
            baseline: Self::signature(base),
            bulkheads: best.plan.bulkheads.clone(),
            armour_engineering: best.plan.bulkheads_engineering.clone(),
            parts,
            materials: fit::goal_materials(&best.plan),
            price: best.cost.ceil() as u64,
            reserve: best.reserve,
            ceiling: r.budget.map(|b| b.floor() as u64),
            nomad: r.lander,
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
            if r.lander {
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
        let mat = &game.inventory.materials;
        if !self.materials.is_empty() {
            if mat.updated.is_zero() || mat.updated < game.cmdr.last_login {
                notes.push("Refresh Materials before engineering".into());
            } else {
                let missing = self
                    .materials
                    .iter()
                    .filter_map(|(s, n)| {
                        let gap = i64::from(*n) - mat.count(s);
                        (gap > 0).then(|| format!("{} × {gap}", material_name(s)))
                    })
                    .collect::<Vec<_>>();
                notes.push(if missing.is_empty() {
                    "Recorded stock covers original material estimate".into()
                } else {
                    format!("Original recipe shortfall · {}", missing.join(", "))
                });
            }
        }
        for part in self.parts.iter().filter(|p| p.full_roll) {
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
            labels.push("Engineer the drive · G5 increased range, fully rolled".into());
        }
        if self.nomad {
            labels.push("Acquire and launch a Nomad from the fitted vessel bay".into());
        }
        labels.push("Verify the full approved loadout and remaining rebuy reserve".into());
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
                    && p.effect == m.experimental
                    && (!p.full_roll || m.quality.is_some_and(|q| (0.9999..=1.0).contains(&q)))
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
                        && self
                            .materials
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
