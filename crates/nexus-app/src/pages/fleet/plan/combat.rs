//! Compare the same builds, engineering and setup used by the Fleet panels.
use super::{Figures, Ui, footnote, short_credits};

#[derive(Clone, Copy, PartialEq, Default)]
pub(super) enum Role {
    #[default]
    Bounty,
    Conflict,
    Assassination,
    Player,
    Alien,
}

fn advice(role: Role, f: &Figures) -> Vec<&'static str> {
    let mut notes = Vec::new();
    if !f.unknown.is_empty() { notes.push("Some modules lack figures. Verify power and cost in game."); }
    if f.power_generated <= 0.0 { notes.push("Power generation unknown. Check the power plant."); }
    else if f.power_deployed > f.power_generated { notes.push("Deployed demand exceeds generation. Check priorities before deploying hardpoints."); }
    if !f.boost_available { notes.push("Boost unavailable in this configuration. Compare distributor capacity and engine demand."); }
    if f.weapons.is_empty() { notes.push("No modelled weapons. Check hardpoints and switches before using damage estimates."); }
    if f.shield.is_none() && role != Role::Alien { notes.push("No modelled shield. Check hull and module protection against the intended target."); }
    match role {
        Role::Bounty => {
            notes.push("For repeated engagements compare sustained fire and restock cost. Verify wanted status on each target.");
            if f.wep.time_to_empty.is_some() { notes.push("All weapons together drain the capacitor. Compare weapon pips or a lower-draw fire group."); }
        }
        Role::Conflict => {
            notes.push("Compare armour and ammunition endurance for multiple waves. Check the chosen side and reserve a retreat route.");
            if f.module_protection <= 0.0 { notes.push("No module protection modelled. Compare a reinforcement package against lost internal space."); }
        }
        Role::Assassination => {
            notes.push("Compare boost under load, burst damage and the first reload. Confirm mission identity and target support before engaging.");
            if f.range_carrying <= 0.0 { notes.push("Travel range unavailable. Check fuel and mission distance."); }
        }
        Role::Player => {
            notes.push("Check the resistance breakdown and target assumptions in Defence and Weapons. Compare escape speed and rebuy exposure.");
            if f.heat.sinks == 0 { notes.push("No heat sink charges modelled. Compare heat management before committing utility slots."); }
        }
        Role::Alien => {
            notes.push("Verify AX weapon compatibility and current encounter conditions in game. Standard weapon DPS cannot establish AX effectiveness.");
            if f.heat.sinks == 0 { notes.push("Check heat sink capacity and available synthesis supplies."); }
            if f.module_protection <= 0.0 { notes.push("Compare module reinforcement and repair capacity for extended sorties."); }
        }
    }
    notes
}

fn metrics(f: &Figures) -> Vec<(&'static str, String)> {
    let seconds = |t: f64| format!("{t:.1} s");
    let weapons = !f.weapons.is_empty();
    let damage = |d: f64| if weapons { format!("{d:.1}") } else { "Unknown".into() };
    vec![
        ("Shields", f.shield.as_ref().map_or_else(|| "None modelled".into(), |s| format!("{:.0} MJ", s.strength))),
        ("Armour", format!("{:.0}", f.armour)),
        ("Module protection", format!("{:.0}%", f.module_protection * 100.0)),
        ("Loaded boost", if f.boost_available { format!("{:.0} m/s", f.boost_carrying) } else { "Unavailable".into() }),
        ("Burst DPS", damage(f.weapons.iter().map(|w| w.dps).sum())),
        ("DPS with reloads", damage(f.weapons.iter().map(|w| w.sustained_dps).sum())),
        ("WEP endurance", if weapons { f.wep.time_to_empty.map_or_else(|| "Keeps up".into(), seconds) } else { "Unknown".into() }),
        ("First ammo depletion", f.weapons.iter().filter_map(|w| w.time_to_empty).reduce(f64::min).map_or_else(|| "None modelled".into(), seconds)),
        ("Heat per second", format!("{:.1} plant + {:.1} weapons", f.heat.plant_deployed, f.heat.weapons)),
        ("Deployed margin", format!("{:+.2} MW", f.power_generated - f.power_deployed)),
        ("Build cost", short_credits(f.total_cost() as i64)),
        ("Rebuy estimate", short_credits(f.rebuy() as i64)),
        ("Full restock", short_credits(f.ammo_cost as i64)),
    ]
}

pub(super) fn show(ui: &mut Ui, role: &mut Role, f: &Figures, label: &str, other: Option<&Figures>) {
    ui.horizontal_wrapped(|ui| {
        for (r, title) in [(Role::Bounty, "PvE bounty"), (Role::Conflict, "Conflict zone"),
            (Role::Assassination, "Assassination"), (Role::Player, "PvP"), (Role::Alien, "AX")] {
            ui.selectable_value(role, r, title);
        }
    });
    for note in advice(*role, f) { ui.label(note); }
    footnote(ui, "Uses the planned payload and pips. Continuous fire assumes every weapon hits. Select another owned or saved build in Compare.");
    let Some(other) = other else { ui.label("Comparison unavailable."); return };
    if !other.unknown.is_empty() { ui.label("Comparison excludes unrecognized modules."); }
    ui.strong(format!("Plan compared with {label}"));
    for ((metric, plan), (_, reference)) in metrics(f).into_iter().zip(metrics(other)) {
        ui.horizontal_wrapped(|ui| {
            ui.strong(metric);
            ui.label(format!("Plan {plan}"));
            ui.weak(format!("Comparison {reference}"));
        });
    }
}

#[test]
fn combat_roles_follow_load_and_capacity_without_rating_unverified_ax_damage() {
    let mut f = Figures::default();
    f.power_generated = 10.0;
    f.power_deployed = 12.0;
    f.wep.time_to_empty = Some(3.0);
    let bounty = advice(Role::Bounty, &f).join(" ");
    assert!(bounty.contains("priorities") && bounty.contains("capacitor"));
    f.power_deployed = 9.0;
    let ax = advice(Role::Alien, &f).join(" ");
    assert!(!ax.contains("priorities") && ax.contains("AX effectiveness"));
    assert_eq!(metrics(&f).into_iter().find(|(k, _)| *k == "Deployed margin").unwrap().1, "+1.00 MW");
}
