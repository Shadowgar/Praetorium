//! Read-only comparisons of routes with the same departure and final system.
use super::{
    FlightProfile, GameState, NavUi, Ui, Waypoint, active_route, departure_pos, fuel_evidence,
};
use nexus_model::location::distance;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Default)]
struct Options {
    goal: usize,
    scan: u32,
    pace: u32,
    saved: Option<(String, Vec<Waypoint>, FlightProfile, [f64; 3])>,
}

#[derive(Debug, Default, PartialEq)]
struct Score {
    jumps: u64,
    minutes: u64,
    distance: f64,
    unknown: usize,
    gap: usize,
    special: usize,
    new_systems: usize,
    targets: usize,
    gain: i64,
    partial: bool,
}

impl Score {
    fn rate(&self) -> Option<i64> {
        if self.partial || self.minutes == 0 || self.gain == 0 {
            return None;
        }
        i64::try_from(i128::from(self.gain) * 60 / i128::from(self.minutes)).ok()
    }
    fn rank(&self, goal: usize) -> Option<i64> {
        match goal {
            0 => Some(-(self.minutes as i64)),
            1 if self.unknown == 0 => Some(-(self.gap as i64)),
            2 => Some(self.new_systems as i64),
            3 => Some(self.special as i64),
            4 => self.rate(),
            _ => None,
        }
    }
}

fn comparable(a: &[Waypoint], b: &[Waypoint]) -> bool {
    let (Some(a), Some(b)) = (a.last(), b.last()) else {
        return false;
    };
    a.system.eq_ignore_ascii_case(&b.system)
        && a.pos.zip(b.pos).is_some_and(|(a, b)| distance(a, b) < 0.1)
}

fn evaluate(
    gs: &GameState,
    origin: [f64; 3],
    route: &[Waypoint],
    options: &Options,
) -> Option<Score> {
    if route.is_empty() || options.pace == 0 {
        return None;
    }
    let fuel = fuel_evidence(route);
    let mut s = Score {
        gap: fuel.longest_non_scoopable,
        unknown: fuel.unknown,
        ..Default::default()
    };
    let mut previous = origin;
    let mut seen = HashSet::new();
    let mut names: HashMap<_, Vec<_>> = route
        .iter()
        .map(|w| (w.system.to_ascii_lowercase(), Vec::new()))
        .collect();
    for visit in gs.history.visited.values() {
        if let Some(found) = names.get_mut(&visit.name.to_ascii_lowercase()) {
            found.push(visit.pos);
        }
    }
    let mut scans = HashMap::new();
    for sys in gs.exploration.systems.values() {
        let name = sys.name.to_ascii_lowercase();
        if names.contains_key(&name) {
            scans
                .entry(name)
                .and_modify(|s| *s = None)
                .or_insert(Some(sys));
        }
    }
    for w in route {
        let pos = w.pos?;
        let leg = distance(previous, pos);
        if !leg.is_finite() || (leg > 0. && w.jumps == 0) {
            return None;
        }
        previous = pos;
        s.distance += leg;
        s.jumps += u64::from(w.jumps);
        if w.jumps > 1 {
            s.unknown += w.jumps as usize - 1;
        }
        let name = w.system.to_ascii_lowercase();
        if !seen.insert(name.clone()) {
            continue;
        }
        if names.get(&name)?.is_empty() {
            s.new_systems += 1;
        }
        if w.neutron
            || matches!(
                w.star_class.as_deref(),
                Some("H" | "SupermassiveBlackHole" | "N" | "W" | "WN" | "WC" | "WO")
            )
        {
            s.special += 1;
        }
        let Some(sys) = scans
            .get(&name)
            .copied()
            .flatten()
            .filter(|scan| scan.star_pos.is_some_and(|p| distance(p, pos) < 0.1))
        else {
            s.partial = true;
            continue;
        };
        if !sys.all_bodies_found {
            s.partial = true;
        }
        for b in sys
            .bodies
            .values()
            .filter(|b| b.has_scan && !b.mapped && b.is_mappable())
        {
            let gain = b.value.mapped.saturating_sub(b.value.current);
            if gain > 0 {
                s.targets += 1;
                s.gain = s.gain.checked_add(gain)?;
            }
        }
    }
    s.minutes = s
        .jumps
        .checked_mul(u64::from(options.pace))?
        .checked_add((s.targets as u64) * u64::from(options.scan))?;
    Some(s)
}

pub(super) fn panel(ui: &mut Ui, gs: &GameState, nav: &NavUi) {
    if nav
        .planned
        .as_ref()
        .is_some_and(|p| p.carrier().is_some() && !p.complete())
    {
        return;
    }
    ui.collapsing("Compare route objectives",|ui|{
        let Some(origin)=departure_pos(gs) else{ui.label("Confirm departure coordinates in the journal.");return;};
        let current=active_route(gs,nav.planned.as_ref());
        if current.is_empty(){ui.label("Load a ship route to begin.");return;}
        let kind=nav.planned.as_ref().filter(|p|!p.complete()).map_or("In-game",|p|p.kind);
        let key=ui.id().with((&gs.cmdr.fid,&gs.cmdr.name,gs.session.start,gs.aboard()));
        let mut options=ui.data(|d|d.get_temp::<Options>(key)).unwrap_or_else(||Options{pace:2,scan:5,..Default::default()});
        ui.horizontal_wrapped(|ui|{
            for (i,title) in ["Fastest","Fuel stops","Scientific novelty","Sightseeing","Mapping Cr/h"].iter().enumerate(){
                ui.selectable_value(&mut options.goal,i,*title);
            }
        });
        ui.horizontal_wrapped(|ui|{
            ui.label("Minutes per jump");
            ui.add(egui::DragValue::new(&mut options.pace).range(1..=60));
            ui.label("Approach and map per target");
            ui.add(egui::DragValue::new(&mut options.scan).range(1..=180).suffix(" min"));
        });
        let profile=FlightProfile::read(gs);
        ui.horizontal_wrapped(|ui|{
            if ui.button("Keep current route for comparison").clicked(){
                options.saved=Some((kind.into(),current.clone(),profile,origin));
            }
            if options.saved.is_some() && ui.button("Clear comparison").clicked(){options.saved=None;}
        });
        let journal=active_route(gs,None);
        let mut rows=vec![(format!("Active · {kind}"),current.as_slice())];
        if kind!="In-game" && comparable(&current,&journal){rows.push(("In-game".into(),journal.as_slice()));}
        if let Some((label,stops,ship,start))=&options.saved{
            if *ship==profile && *start==origin && comparable(&current,stops){rows.push((format!("Saved · {label}"),stops.as_slice()));}
            else{ui.label("Saved comparison needs the same departure, destination and ship profile.");}
        }
        let mut scores=Vec::new();
        for (label,stops) in &rows{
            ui.separator();
            ui.strong(label);
            let Some(score)=evaluate(gs,origin,stops,&options) else{ui.label("Missing jump or position evidence.");continue;};
            ui.label(format!("{} jumps · {:.1} ly · {} min including {} known mapping targets",score.jumps,score.distance,score.minutes,score.targets));
            ui.label(format!("{} systems without matched visits · {} unusual stars · longest known non-scoopable run {} · {} unknown hops",score.new_systems,score.special,score.gap,score.unknown));
            ui.label(format!("Potential mapping gain {} · {}",crate::widgets::credits(score.gain),score.rate().map_or_else(||"Rate unavailable".into(),|n|format!("{}/h",crate::widgets::credits(n)))));
            let rank=if options.goal==3 && score.unknown>0{None}else{score.rank(options.goal)};
            if let Some(rank)=rank{scores.push((rank,label));}
        }
        if rows.len()<2 {ui.small("Keep a route, then review another to the same destination. A matching in-game plot appears automatically.");}
        else if scores.len()!=rows.len(){ui.label("Insufficient evidence to rank every route for this objective.");}
        else{
            scores.sort_by_key(|(rank,_)|std::cmp::Reverse(*rank));
            if scores[0].0==scores[1].0{ui.strong("Leading routes tied");}else{ui.strong(format!("Leading estimate · {}",scores[0].1));}
        }
        ui.small(["Shortest estimated time using the entered pace and known mapping stops.",
        "Shortest run of non-scoopable stars. Check scoop, fuel, heat and range separately.",
        "Most systems without a personal visit match. Discovery status and scientific interest are unknown.",
        "Most recorded neutron stars, black holes and Wolf-Rayet stars.",
        "Highest estimated incremental mapping value per hour for fully surveyed systems. Excludes payout, costs and return."][options.goal]);
        ui.small("Session comparison only. Unrecorded scans, detours and delays are excluded. Selecting a goal leaves navigation unchanged.");
        ui.data_mut(|d|d.insert_temp(key,options));
    });
}

#[test]
fn route_objectives_compare_matching_endpoints_without_inventing_missing_signals() {
    let mut gs = GameState::default();
    let mut leg = Waypoint {
        system: "A".into(),
        pos: Some([10., 0., 0.]),
        star_class: Some("N".into()),
        jumps: 1,
        neutron: true,
        refuel: false,
        scoopable: Some(false),
        value: None,
        note: String::new(),
    };
    let opts = Options {
        pace: 2,
        scan: 4,
        ..Default::default()
    };
    let score = |gs: &GameState, leg: &Waypoint| {
        evaluate(gs, [0.; 3], std::slice::from_ref(leg), &opts).unwrap()
    };
    let first = score(&gs, &leg);
    assert_eq!(
        (
            first.rank(0),
            first.rank(1),
            first.rank(2),
            first.rank(3),
            first.rank(4)
        ),
        (Some(-2), Some(-1), Some(1), Some(1), None)
    );
    let sys = gs.exploration.system_mut(10, "A", super::Timestamp(1));
    sys.star_pos = leg.pos;
    sys.all_bodies_found = true;
    let b = sys.body_mut(2, "A 2");
    b.kind = nexus_model::exploration::BodyKind::Planet;
    b.has_scan = true;
    b.value.current = 100;
    b.value.mapped = 600;
    assert_eq!(score(&gs, &leg).rank(4), Some(5000));
    let original = leg.clone();
    leg.jumps = 3;
    assert!(comparable(&[original.clone()], &[leg.clone()]));
    assert_eq!(score(&gs, &leg).rank(1), None);
    leg.pos = Some([20., 0., 0.]);
    assert!(!comparable(&[original], &[leg]));
}
