//! Constrained clipboard interchange for remaining system stops. No objectives or commands.
use super::{GameState, NavUi, PlannedRoute, Ui, Waypoint, active_route, pal};
use std::collections::{HashMap, HashSet};

const HEADER: &str = "praetorium-expedition-v1,system,id64,x,y,z";
const LIMIT: usize = 128 * 1024;
const STOPS: usize = 512;

#[derive(Default)]
pub(super) struct Exchange {
    input: String,
    preview: Option<Vec<Stop>>,
    error: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
struct Stop {
    name: String,
    address: Option<u64>,
    pos: Option<[f64; 3]>,
    local: bool,
}

pub(super) fn valid_name(s: &str) -> bool {
    !s.is_empty() && s.len() <= 100 && s == s.trim()
        && !s.starts_with(['=', '+', '-', '@'])
        && s.chars().all(|c| c.is_alphanumeric() || " .-'()+_/".contains(c))
}

fn parse(data: &str) -> Result<Vec<Stop>, String> {
    if data.len() > LIMIT { return Err("CSV exceeds 128 KiB.".into()); }
    let mut lines = data.trim_start_matches('\u{feff}').lines();
    if lines.next() != Some(HEADER) { return Err(format!("Expected header {HEADER}")); }
    let mut stops = Vec::new();
    let mut names = HashSet::new();
    let mut ids = HashSet::new();
    for (i, line) in lines.enumerate() {
        if stops.len() >= STOPS { return Err("At most 512 system stops.".into()); }
        let error = |why: &str| format!("Row {} · {why}", i + 2);
        let mut cols = line.split(',');
        let [Some("stop"), Some(name), Some(id), Some(x), Some(y), Some(z), None] = std::array::from_fn(|_| cols.next())
            else { return Err(error("Expected stop,system,id64,x,y,z")); };
        if !valid_name(name) { return Err(error("Unsupported system name or spreadsheet formula.")); }
        if !names.insert(name.to_ascii_lowercase()) { return Err(error("Duplicate system.")); }
        let address = if id.is_empty() { None } else {
            let id = id.parse::<u64>().ok().filter(|id| *id > 0).ok_or_else(|| error("Invalid system address."))?;
            if !ids.insert(id) { return Err(error("Duplicate address.")); }
            Some(id)
        };
        let coord = |s: &str| s.parse::<f64>().ok().filter(|v| v.abs() <= 100000.0)
            .ok_or_else(|| error("Supply three finite galactic coordinates or leave all three blank."));
        let pos = if [x,y,z] == [""; 3] { None } else { Some([coord(x)?, coord(y)?, coord(z)?]) };
        stops.push(Stop { name: name.into(), address, pos, local: false });
    }
    if stops.is_empty() { return Err("No system stops.".into()); }
    Ok(stops)
}

fn resolve(gs: &GameState, stops: &mut [Stop]) -> Result<(), String> {
    let names: HashMap<_, _> = stops.iter().enumerate().map(|(i, s)| (s.name.to_ascii_lowercase(), i)).collect();
    let mut ids: HashMap<_, _> = stops.iter().enumerate().filter_map(|(i, s)| Some((s.address?, i))).collect();
    let mut check = |name: &str, id: u64, pos: Option<[f64; 3]>| -> Result<(), String> {
        if id == 0 || name.is_empty() { return Ok(()); }
        let index = names.get(&name.to_ascii_lowercase()).copied();
        if ids.get(&id).is_some_and(|&i| Some(i) != index) {
            return Err(format!("Address {id} belongs to another journal system."));
        }
        let Some(i) = index else { return Ok(()) };
        let stop = &mut stops[i];
        if stop.address.is_some_and(|a| a != id) { return Err(format!("{name} · conflicting journal addresses.")); }
        if let Some(p) = pos.filter(|p| p.iter().all(|v| v.is_finite())) {
            if stop.pos.is_some_and(|other| nexus_model::location::distance(other, p) > 0.01) {
                return Err(format!("{name} · coordinates disagree with the journal."));
            }
            stop.pos = Some(p);
        }
        ids.insert(id, i);
        stop.address = Some(id);
        stop.local = true;
        Ok(())
    };
    for s in gs.exploration.systems.values() { check(&s.name, s.address, s.star_pos)?; }
    for j in &gs.history.jumps { check(&j.system, j.address, j.pos)?; }
    for h in gs.route_remaining() { check(&h.star_system, h.system_address, None)?; }
    if let Some(name) = crate::station::departure(gs) { check(name, gs.location.system_address, crate::station::departure_pos(gs))?; }
    Ok(())
}

fn review(gs: &GameState, data: &str) -> Result<Vec<Stop>, String> {
    let mut stops = parse(data)?;
    resolve(gs, &mut stops)?;
    Ok(stops)
}

fn export(gs: &GameState, planned: Option<&PlannedRoute>) -> Result<String, String> {
    let active = planned.filter(|p| !p.complete());
    let route = active_route(gs, planned);
    if route.len() > STOPS { return Err("More than 512 remaining systems.".into()); }
    let mut data = HEADER.to_string();
    for (i, w) in route.iter().enumerate() {
        if !valid_name(&w.system) { return Err("A system name cannot be represented safely.".into()); }
        let id = active.and_then(|p| p.addresses.get(p.original_index(i))).copied().flatten();
        let xyz = w.pos.map_or_else(|| ",,".into(), |[x,y,z]| format!("{x},{y},{z}"));
        data.push_str(&format!("\nstop,{},{},{xyz}", w.system, id.map_or_else(String::new, |id| id.to_string())));
    }
    let resolved = review(gs, &data)?;
    let mut out = HEADER.to_owned();
    for stop in resolved {
        let id = stop.address.map_or_else(String::new, |id| id.to_string());
        let xyz = stop.pos.map_or_else(|| ",,".into(), |[x,y,z]| format!("{x},{y},{z}"));
        out.push_str(&format!("\nstop,{},{id},{xyz}", stop.name));
    }
    if out.len() > LIMIT { return Err("CSV exceeds 128 KiB.".into()); }
    Ok(out)
}

fn tour(stops: &[Stop]) -> PlannedRoute {
    let waypoints = stops.iter().map(|s| Waypoint {
        system: s.name.clone(), pos: s.pos, star_class: None, jumps: 0,
        neutron: false, refuel: false, scoopable: None, value: None,
        note: if s.local { "CSV · journal match" } else { "CSV · unverified" }.into(),
    }).collect();
    let mut route = PlannedRoute::new("Tour", "Expedition CSV v1 · system stops only".into(), String::new(), waypoints);
    route.addresses = stops.iter().map(|s| s.address).collect();
    route
}

pub(super) fn show(ui: &mut Ui, gs: &GameState, nav: &mut NavUi) {
    ui.collapsing("Expedition CSV · review or export", |ui| {
        ui.label("Remaining systems only. No ship routing, fuel, body tasks or personal notes. Keep ID64 as text in spreadsheets.");
        ui.monospace(HEADER);
        ui.monospace("stop,Sol,10477373803,0,0,0");
        let state = &mut nav.exchange;
        if ui.add(egui::TextEdit::multiline(&mut state.input).desired_width(f32::INFINITY)
            .desired_rows(4).char_limit(LIMIT + 1).hint_text("Paste v1 CSV here · 512 stops maximum")).changed() {
            state.preview = None;
            state.error = None;
        }
        ui.horizontal_wrapped(|ui| {
            if ui.button("Review stops").clicked() {
                state.error = None;
                match review(gs, &state.input) {
                    Ok(stops) => state.preview = Some(stops),
                    Err(reason) => { state.preview = None; state.error = Some(reason); }
                }
            }
            if ui.add_enabled(!crate::launch::local_only(), egui::Button::new("Copy remaining stops as CSV")).clicked() {
                match export(gs, nav.planned.as_ref()) {
                    Ok(data) => { state.error = None; ui.ctx().copy_text(data); }
                    Err(reason) => state.error = Some(reason),
                }
            }
            if ui.button("Clear preview and text").clicked() { *state = Exchange::default(); }
        });
        if let Some(reason) = &state.error { ui.colored_label(pal::warn(), reason); }
        let Some(stops) = state.preview.as_ref() else { return };
        let unknown = stops.iter().filter(|s| !s.local).count();
        ui.label(format!("{} stops · {unknown} without journal identity confirmation", stops.len()));
        egui::ScrollArea::vertical().id_salt("csv-stops").max_height(180.0).show(ui, |ui| {
            for (i, stop) in stops.iter().enumerate() {
                let id = stop.address.map_or_else(|| "Name only".into(), |id| format!("ID64 {id}"));
                let pos = stop.pos.map_or_else(|| "Coordinates unknown".into(), |[x,y,z]| format!("{x}, {y}, {z}"));
                let source = if stop.local { "Journal match" } else { "Unverified" };
                ui.label(format!("{}. {} · {id} · {pos} · {source}", i + 1, stop.name));
            }
        });
        let blocked = nav.refill.resume.is_some() || nav.refill.preparing.is_some() || nav.workshop.is_some();
        if blocked { ui.label("Finish the refill or workshop route before replacing the itinerary."); }
        let label = if nav.planned.is_some() { "Replace companion route with reviewed tour" } else { "Follow reviewed tour" };
        if ui.add_enabled(!blocked, egui::Button::new(label)).clicked() {
            if review(gs, &state.input).as_ref().ok() != Some(stops) {
                state.preview = None;
                state.error = Some("Journal evidence changed. Review the stops again.".into());
                return;
            }
            let mut route = tour(stops);
            route.advance_for(gs);
            *state = Exchange::default();
            nav.retire_pending_plot();
            nav.set_planned(Some(route));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use nexus_journal::Timestamp;

    #[test]
    fn csv_rejects_conflicts_unsafe_cells_and_unbounded_input() {
        for row in ["", "stop,=SUM(),1,,,", "stop,A,1,,,\nstop,a,2,,,", "stop,A,1,,,\nstop,B,1,,,",
            "stop,A,1,NaN,0,0", "stop,A,1,0,0,", "stop,A,1,0,0,0,command", "stop,A,0,,,"] {
            assert!(parse(&format!("{HEADER}\n{row}")).is_err(), "{row}");
        }
        assert!(parse(&"a".repeat(LIMIT+1)).is_err());
        assert!(parse(&format!("{HEADER}{}", (0..=STOPS).map(|i| format!("\nstop,A{i},,,,")).collect::<String>())).is_err());
        let mut gs = GameState::default();
        gs.exploration.system_mut(4, "Alpha", Timestamp(1)).star_pos = Some([2.0; 3]);
        for line in ["stop,Alpha,5,,,", "stop,Beta,4,,,", "stop,Alpha,4,3,3,3"] {
            assert!(review(&gs, &format!("{HEADER}\n{line}")).is_err());
        }
    }

    #[test]
    fn csv_retains_exact_addresses_and_only_exports_outstanding_stops() {
        let mut gs = GameState::default();
        gs.exploration.system_mut(4, "Alpha", Timestamp(1)).star_pos = Some([2.0; 3]);
        let stops = review(&gs, &format!("{HEADER}\r\nstop,Alpha,,,,\r\nstop,Beta,9007199254740993,,,")).unwrap();
        assert_eq!(stops[0].address, Some(4));
        assert!(stops[0].local && !stops[1].local);
        let mut p = tour(&stops);
        assert_eq!(review(&gs, &export(&gs, Some(&p)).unwrap()).unwrap(), stops);
        p.arrive("Beta", 9);
        assert_eq!(p.remaining().len(), 2);
        p.arrive("Beta", 9007199254740993);
        assert_eq!(review(&gs, &export(&gs, Some(&p)).unwrap()).unwrap(), stops[..1]);
        p.arrive("Alpha", 4);
        assert!(p.complete());
    }

    #[test]
    fn csv_keeps_missing_journal_positions_blank() {
        let mut gs = GameState::default();
        gs.nav_route.push(nexus_journal::companion::RouteHop { star_system: "X".into(), system_address: 3, star_class: "K".into(), star_pos: [0.0; 3] });
        gs.route_missing_positions.push(0);
        assert_eq!(export(&gs, None).unwrap(), format!("{HEADER}\nstop,X,3,,,"));
    }
}
