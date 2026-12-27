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
            since: 0,
            evidence: 0,
        };
        let constraints = format!(
            "{} · estimate {} Cr plus {} Cr rebuy ({}) · ceiling {}. Verify actual spend, stock and unlocks separately. Completion requires a later matching journal loadout.{}",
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
    fn labels(&self) -> Vec<String> {
        let mut labels = vec!["Board the intended ship and refresh its loadout".into()];
        for part in self.parts.iter().filter(|m| m.changed) {
            labels.push(format!(
                "Acquire and fit {} · {}",
                module_name(&part.item),
                slot_name(&part.slot)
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
                    "{} · {}{}{} · P{}{}",
                    slot_name(&p.slot),
                    module_name(&p.item),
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
    pub(crate) fn observe(&mut self, steps: &mut [Step], game: &GameState) -> bool {
        let Some(ship) = game.fleet.current() else {
            return false;
        };
        if ship.ship_type != self.hull
            || self.ship.is_some_and(|id| id != ship.id)
            || ship.loadout_ts.0 <= self.since
            || ship.loadout_ts.0 < self.evidence
            || ship.loadout_ts < game.cmdr.last_login
            || self.ship.is_none()
                && (ship.acquired.0 <= self.since || ship.acquired > ship.loadout_ts)
        {
            return false;
        }
        let Some(plan) = ship
            .loadout_json
            .as_ref()
            .and_then(|s| serde_json::from_str(s).ok())
            .and_then(|v| Plan::from_loadout(&v))
        else {
            return false;
        };
        if plan.hull != self.hull || steps.len() != self.labels().len() {
            return false;
        }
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
                    && (!p.full_roll || m.quality.is_some_and(|q| q >= 0.9999))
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
            self.parts.len() == plan.fitted.len()
                && plan.bulkheads == self.bulkheads
                && plan.bulkheads_engineering == self.armour_engineering
                && self.parts.iter().all(exact)
                // Do not certify a reserve from an absent quote or silently
                // increase the approved combined budget after a refit.
                && ship.rebuy > 0
                && self.ceiling.is_none_or(|limit| {
                    self.price.saturating_add(ship.rebuy as u64) <= limit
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
