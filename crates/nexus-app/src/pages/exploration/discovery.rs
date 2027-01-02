//! Search the plot against personal journal coverage. No provider or gameplay actions.
use super::{GameState, Ui};
use nexus_model::location::distance;
use std::collections::{HashMap, HashSet};

type Point = [f64; 3];

#[derive(Default)]
pub(super) struct Search {
    class: String,
    rows: Vec<Lead>,
    revision: Option<u64>,
    // First exposure per system survives repeat searches within this commander view.
    offered: HashMap<u64, (String, bool)>,
}

struct Lead {
    name: String,
    address: u64,
    class: String,
    reports: usize,
    complete: usize,
    corridor: Option<f64>,
    prior: (usize, usize),
}

fn clearance(p: Point, a: Point, b: Point) -> f64 {
    let d: Point = std::array::from_fn(|i| b[i] - a[i]);
    let length2: f64 = d.iter().map(|x| x * x).sum();
    if length2 == 0.0 {
        return distance(p, a);
    }
    let t = ((0..3).map(|i| (p[i] - a[i]) * d[i]).sum::<f64>() / length2).clamp(0., 1.);
    distance(p, std::array::from_fn(|i| a[i] + t * d[i]))
}

fn corridors(gs: &GameState) -> Vec<(Point, Point)> {
    let mut legs = HashMap::new();
    for pair in gs.history.jumps.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        let (Some(start), Some(end)) = (a.pos, b.pos) else {
            continue;
        };
        if a.address == 0
            || b.address == 0
            || a.address == b.address
            || b.carrier
            || b.dist <= 0.
            || (distance(start, end) - b.dist).abs() > 0.1
        {
            continue;
        }
        let key = (a.address.min(b.address), a.address.max(b.address));
        legs.entry(key).or_insert((start, end, 0usize)).2 += 1;
    }
    legs.into_values()
        .filter(|l| l.2 >= 2)
        .map(|(a, b, _)| (a, b))
        .collect()
}

fn observations(s: &super::SystemScan) -> (usize, usize) {
    let mut tally = (0, 0);
    for b in s.bodies.values().filter(|b| b.has_scan) {
        if let Some(discovered) = b.was_discovered {
            tally.0 += usize::from(!discovered);
            tally.1 += 1;
        }
    }
    tally
}

fn search(gs: &GameState) -> Vec<Lead> {
    let legs = corridors(gs);
    let mut history = HashMap::<String, (usize, usize)>::new();
    let mut surveys = Vec::new();
    for s in gs.exploration.systems.values() {
        if s.scanned_bodies() == 0 {
            continue;
        }
        if let Some(p) = s.star_pos {
            surveys.push((p, s.all_bodies_found));
        }
        if let Some(class) = s
            .bodies
            .values()
            .find(|b| b.has_scan && b.distance_ls == 0.0 && b.star_type.is_some())
            .and_then(|b| b.star_type.as_ref())
        {
            let (new, total) = observations(s);
            let entry = history.entry(class.to_ascii_uppercase()).or_default();
            entry.0 += new;
            entry.1 += total;
        }
    }
    let hops = gs.route_remaining();
    let offset = gs
        .route_record
        .as_ref()
        .map_or(gs.nav_route.len(), |r| r.route.len())
        .saturating_sub(hops.len());
    let mut seen = HashSet::new();
    let mut rows = Vec::new();
    for (i, h) in hops.iter().take(128).enumerate() {
        let p = h.star_pos;
        if h.system_address == 0
            || gs.route_missing_positions.contains(&(offset + i))
            || !p.iter().all(|v| v.is_finite())
            || gs.history.visited.contains_key(&h.system_address)
            || gs.exploration.systems.contains_key(&h.system_address)
            || !seen.insert(h.system_address)
        {
            continue;
        }
        let mut reports = 0;
        let mut complete = 0;
        for &(q, done) in &surveys {
            if distance(p, q) <= 50.0 {
                reports += 1;
                complete += usize::from(done);
            }
        }
        let corridor = legs
            .iter()
            .map(|&(a, b)| clearance(p, a, b))
            .min_by(f64::total_cmp);
        let class = h.star_class.to_ascii_uppercase();
        let prior = history.get(&class).copied().unwrap_or_default();
        rows.push(Lead {
            name: h.star_system.clone(),
            address: h.system_address,
            class,
            reports,
            complete,
            corridor,
            prior,
        });
    }
    rows.sort_by(|a, b| {
        (a.reports, a.complete)
            .cmp(&(b.reports, b.complete))
            .then_with(|| {
                b.corridor
                    .partial_cmp(&a.corridor)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
    });
    rows
}

impl Search {
    fn record(&mut self) {
        for row in &self.rows {
            self.offered
                .entry(row.address)
                .or_insert_with(|| (row.class.clone(), row.reports == 0));
        }
    }

    fn outcomes(&self, gs: &GameState, sparse: bool) -> (usize, usize, usize) {
        let mut counts = (0, 0, 0);
        for (address, (class, gap)) in &self.offered {
            if sparse != *gap
                || (!self.class.trim().is_empty() && !class.eq_ignore_ascii_case(self.class.trim()))
            {
                continue;
            }
            counts.0 += 1;
            if let Some(system) = gs.exploration.systems.get(address) {
                let (hits, known) = observations(system);
                if known > 0 {
                    counts.1 += 1;
                    counts.2 += usize::from(hits > 0);
                }
            }
        }
        counts
    }

    pub(super) fn show(&mut self, ui: &mut Ui, gs: &GameState) {
        ui.collapsing("Discovery opportunities on the in-game plot", |ui| {
            ui.label("Search up to 128 upcoming hops. Fewest personal surveys within 50 ly first, then fewer complete surveys and greater distance from legs flown twice or more. Local gaps do not imply undiscovered systems.");
            ui.horizontal_wrapped(|ui|{
                if ui.button("Search plot").clicked(){
                    self.rows = search(gs);
                    self.record();
                    self.revision = Some(gs.nav_route_revision);
                }
                ui.label("Star class");
                ui.add(egui::TextEdit::singleline(&mut self.class).desired_width(65.).hint_text("All"));
            });
            let Some(revision) = self.revision else {return};
            if revision != gs.nav_route_revision { ui.label("Plot changed. Search again for current targets. Previous results below."); }
            for sparse in [true,false] {
                let (all,known,hits) = self.outcomes(gs,sparse);
                if all > 0 {
                    ui.small(format!("First search per system this session · {} · {hits}/{known} checked systems with a previously undiscovered body · {} awaiting evidence",
                        if sparse {"No nearby surveys"} else {"Nearby surveys"},all-known));
                }
            }
            let mut shown = 0;
            let mut checked = 0;
            let mut found = 0;
            for row in self.rows.iter().filter(|r| self.class.trim().is_empty() || r.class.eq_ignore_ascii_case(self.class.trim())) {
                shown+=1;
                let (new,total) = gs.exploration.systems.get(&row.address).map(observations).unwrap_or_default();
                if total>0 {checked+=1;found+=usize::from(new>0);}
                ui.horizontal_wrapped(|ui|{
                    ui.strong(&row.name);
                    if ui.button("Copy system").clicked(){ui.ctx().copy_text(row.name.clone());}
                    ui.label(format!("Class {} · {} nearby surveys, {} complete · {}", if row.class.is_empty() {"unknown"} else {&row.class},row.reports,row.complete,
                        row.corridor.map_or_else(||"No repeated leg recorded".into(),|d|format!("{d:.1} ly from repeated leg"))));
                });
                let (hits,known) = row.prior;
                if known>0 {ui.small(format!("Prior scans in this star class · {hits} of {known} bodies flagged previously undiscovered"));}
                if total>0 {ui.label(format!("Observed since search · {new} of {total} bodies previously undiscovered"));}
            }
            if shown==0 {ui.label("No matching unvisited targets with known positions. Check the plot and star filter.");}
            else {ui.label(format!("Search snapshot · {shown} targets · {checked} with discovery evidence · {found} with a new body"));}
        });
    }
}

#[test]
fn search_ranks_sparse_plot_and_checks_later_discovery_flags() {
    use nexus_journal::{Timestamp, companion::RouteHop};
    let mut gs = GameState::default();
    assert_eq!(clearance([5., 3., 0.], [0.; 3], [10., 0., 0.]), 3.);
    for id in 1..=3 {
        gs.nav_route.push(RouteHop {
            system_address: id,
            star_system: format!("S{id}"),
            star_class: "K".into(),
            star_pos: [id as f64 * 40., 0., 0.],
        });
    }
    gs.exploration
        .enter_system(1, "S1", Some([40., 0., 0.]), Timestamp(1));
    let star = gs
        .exploration
        .systems
        .get_mut(&1)
        .unwrap()
        .body_mut(0, "S1");
    star.kind = super::BodyKind::Star;
    star.has_scan = true;
    star.star_type = Some("K".into());
    star.distance_ls = 0.;
    star.was_discovered = Some(true);
    let rows = search(&gs);
    assert_eq!(rows.len(), 2);
    assert_eq!(
        (rows[0].address, rows[0].reports, rows[0].prior),
        (3, 0, (0, 1))
    );
    let mut view = Search {
        rows,
        ..Default::default()
    };
    view.record();
    view.record();
    assert_eq!(view.outcomes(&gs, true), (1, 0, 0));
    gs.exploration.enter_system(3, "S3", None, Timestamp(2));
    let s = gs.exploration.systems.get_mut(&3).unwrap();
    s.body_mut(0, "S3").has_scan = true;
    assert_eq!(observations(s), (0, 0));
    s.body_mut(0, "S3").was_discovered = Some(false);
    assert_eq!(observations(s), (1, 1));
    view.rows = search(&gs);
    view.record();
    assert_eq!(view.outcomes(&gs, true), (1, 1, 1));
    assert_eq!(view.outcomes(&gs, false), (1, 0, 0));
}
