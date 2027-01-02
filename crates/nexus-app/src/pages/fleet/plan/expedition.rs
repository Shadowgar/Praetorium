//! Expedition choices use the same proposed build and payload as the Fleet figures.
use super::{Figures, Live, Plan, Ui, fitting, footnote, pal};

#[derive(Default, PartialEq, Clone, Copy)]
pub(super) enum Aim {
    #[default]
    Survey,
    Landing,
    Distance,
}

fn advice(plan: &Plan, f: &Figures, aim: Aim) -> Vec<String> {
    let modules: Vec<_> = plan.fitted.iter().filter_map(|m| fitting::module(&m.item).map(|d| (m, d))).collect();
    let enabled = |group: &str| modules.iter().any(|(m, d)| m.on && d.grp == group);
    let status = |group: &str| if enabled(group) { "on" }
        else if modules.iter().any(|(_, d)| d.grp == group) { "switched off" }
        else { "unconfirmed" };
    let mut lines = Vec::new();
    if !f.unknown.is_empty() || modules.len() != plan.fitted.len() {
        lines.push("Unrecognized modules make these estimates incomplete. Check the original loadout.".into());
    }
    if f.power_retracted > f.power_generated {
        lines.push("Retracted demand exceeds generation. Review module priorities in Power & heat before relying on enabled equipment.".into());
    }
    lines.push(match aim {
        Aim::Survey => "Survey • Use the FSS to find bodies. Reserve a slot for a Detailed Surface Scanner to map them.",
        Aim::Landing => "Landings • Prioritize shields and low mass. Check gravity and terrain before descent and keep boost in reserve.",
        Aim::Distance => "Long crossings • Compare full-tank range with the longest leg. A larger scoop reduces time close to stars but uses a larger slot.",
    }.into());
    if aim == Aim::Landing {
        let shield = f.shield.as_ref().filter(|s| s.strength > 0.0 && enabled("sg"))
            .map_or_else(|| "no confirmed active shield".to_string(), |s| format!("{:.0} MJ planned shields", s.strength));
        let srv = if ["pv", "lpv", "lpvmkii"].iter().any(|g| enabled(g)) { "Check that the hangar carries an SRV." }
            else { "Consider an SRV hangar for ground travel." };
        lines.push(format!("Landing gear check · {shield}. {srv}"));
    }
    if aim != Aim::Distance || enabled("ss") {
        lines.push(format!("Detailed Surface Scanner · {}", status("ss")));
    }
    if f.range_carrying > 0.0 && f.full_tank_range > 0.0 {
        lines.push(format!("Selected load {:.1} ly · full tank with empty hold {:.1} ly · capacity {:.1} t", f.range_carrying, f.full_tank_range, f.fuel));
    } else {
        lines.push("Jump range unavailable. Check the drive, fuel and payload.".into());
    }
    let rate = modules.iter().filter(|(m, d)| m.on && d.grp == "fs")
        .map(|(m, d)| Live::new(m, d).get("rate")).filter(|r| r.is_finite()).fold(0.0, f64::max);
    if rate > 0.0 && f.max_fuel_per_jump > 0.0 {
        lines.push(format!("Scoop peak {rate:.0} kg/s · at least {:.1} s to replace {:.2} t at that rate. Allow extra time for heat and approach.",
            1000.0 * f.max_fuel_per_jump / rate, f.max_fuel_per_jump));
    } else {
        lines.push(format!("Fuel scoop · {}. Confirm refuelling stops when scoop performance is unknown.", status("fs")));
    }
    lines.push(format!("Plant heat {:.1}/s retracted · heat sink launcher {}. Verify charges before departure.", f.heat.plant_retracted, status("hs")));
    lines.push(format!("AFMU · {}. Plan power for module repairs, especially on neutron routes.", status("am")));
    if aim != Aim::Survey {
        let repair = enabled("rpl") || modules.iter().any(|(m, d)| m.on && d.grp == "mlc"
            && ["_rescue_", "_universal_", "_xeno_"].iter().any(|s| m.item.contains(s)));
        lines.push(if repair && f.cargo > 0.0 { "Hull repairs · verify limpets aboard and account for their mass." }
            else if repair { "Hull repairs · allow cargo space for limpets." }
            else { "Optional hull repairs need a compatible controller, cargo space and limpets. Compare the range cost." }.into());
    }
    lines
}

pub(super) fn show(ui: &mut Ui, plan: &Plan, f: &Figures, aim: &mut Aim) {
    ui.collapsing("Expedition preparation", |ui| {
        ui.horizontal_wrapped(|ui| {
            for (choice, label) in [(Aim::Survey, "Survey"), (Aim::Landing, "Surface visits"), (Aim::Distance, "Long crossings")] {
                ui.selectable_value(aim, choice, label);
            }
        });
        footnote(ui, "Planned modules and switches only. Check actual power, supplies and damage aboard ship.");
        for line in advice(plan, f, *aim) {
            ui.add(egui::Label::new(egui::RichText::new(line).color(pal::text())).wrap());
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn expedition_choices_follow_planned_slots_and_switches() {
        let mut plan = Plan::stock(fitting::hull("sidewinder").unwrap());
        let summary = |p: &Plan, aim| advice(p, &fitting::figures(p).unwrap(), aim).join(" ");
        let survey = summary(&plan, Aim::Survey);
        assert!(survey.contains("FSS") && !survey.contains("SRV"));
        plan.fitted.push(fitting::Fitted::new("Slot06_Size1", "int_fuelscoop_size1_class1"));
        let crossing = summary(&plan, Aim::Distance);
        assert!(crossing.contains("18 kg/s") && crossing.contains("neutron"), "{crossing}");
        plan.fitted.last_mut().unwrap().on = false;
        let landing = summary(&plan, Aim::Landing);
        assert!(landing.contains("switched off") && landing.contains("gravity") && landing.contains("SRV"));
        assert!(!landing.contains("18 kg/s"));
    }
}
