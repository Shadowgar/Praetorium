//! Recomputed from the selected system. Inspecting a row never counts as a scan.
use super::{Body, BodyKind, ExplorationUi, SystemScan, Ui, short_credits};

#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum Goal {
    #[default]
    Gain,
    Pace,
    Completion,
}

#[derive(Default)]
pub(super) struct Options {
    goal: Goal,
    speed: f64,
    mapping_minutes: f64,
    high_only: bool,
}

struct Target<'a> {
    body: &'a Body,
    gain: Option<i64>,
    distance: Option<f64>,
    minutes: Option<f64>,
}

impl Target<'_> {
    fn rate(&self) -> Option<f64> {
        Some(self.gain? as f64 / self.minutes?)
    }
}

fn queue<'a>(sys: &'a SystemScan, opts: &Options, high: i64) -> Vec<Target<'a>> {
    let mut rows = Vec::new();
    for body in sys.bodies.values() {
        if body.mapped || matches!(body.kind, BodyKind::Ring | BodyKind::BeltCluster) {
            continue;
        }
        let gain = if body.has_scan {
            if !body.is_mappable() || (opts.high_only && body.value.mapped < high) {
                continue;
            }
            let delta = body.value.mapped.saturating_sub(body.value.current);
            if delta <= 0 && opts.goal != Goal::Completion {
                continue;
            }
            (body.value.mapped > 0).then_some(delta.max(0))
        } else {
            None
        };
        let distance = Some(body.distance_ls).filter(|d| d.is_finite() && *d > 0.);
        let minutes = distance
            .filter(|_| body.has_scan && opts.speed > 0. && opts.mapping_minutes > 0.)
            .map(|ls| ls / opts.speed / 60. + opts.mapping_minutes)
            .filter(|m| m.is_finite() && *m > 0.);
        rows.push(Target {
            body,
            gain,
            distance,
            minutes,
        });
    }
    // Unknown inputs never produce a fabricated rate or a zero-distance shortcut.
    let distance = |t: &Target<'_>| t.distance.unwrap_or(f64::INFINITY);
    rows.sort_by(|a, b| {
        let gain = b.gain.cmp(&a.gain);
        let near = distance(a).total_cmp(&distance(b));
        let primary = match opts.goal {
            Goal::Gain => gain,
            Goal::Pace => b
                .rate()
                .unwrap_or(-1.)
                .total_cmp(&a.rate().unwrap_or(-1.))
                .then(gain),
            Goal::Completion => a.body.has_scan.cmp(&b.body.has_scan).then(near).then(gain),
        };
        primary.then(near).then(a.body.id.cmp(&b.body.id))
    });
    rows
}

fn discovery(flag: Option<bool>) -> &'static str {
    match flag {
        Some(true) => "yes",
        Some(false) => "no",
        None => "unknown",
    }
}

pub(super) fn show(ui: &mut Ui, sys: &SystemScan, st: &mut ExplorationUi, high: i64) {
    egui::CollapsingHeader::new("Survey priorities").id_salt(("survey-priorities", sys.address)).show(ui, |ui| {
        let opts = &mut st.priorities;
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut opts.goal, Goal::Gain, "Mapping gain");
            ui.selectable_value(&mut opts.goal, Goal::Pace, "Gain per minute");
            ui.selectable_value(&mut opts.goal, Goal::Completion, "Complete survey");
        });
        ui.checkbox(&mut opts.high_only, format!("Only map bodies worth at least {} after mapping", short_credits(high)));
        if opts.goal == Goal::Pace {
            ui.horizontal_wrapped(|ui| {
                ui.label("Average cruise speed");
                ui.add(egui::DragValue::new(&mut opts.speed).range(0.0..=2001.0).suffix(" c"));
                ui.label("Mapping per body");
                ui.add(egui::DragValue::new(&mut opts.mapping_minutes).speed(0.1).range(0.0..=1440.0).suffix(" min"));
            });
            ui.small("Enter both estimates. Each trip starts at the arrival star. Acceleration, detours and return travel are excluded.");
            if opts.speed <= 0. || opts.mapping_minutes <= 0. {
                ui.label("Time estimates unavailable. Ordered by mapping gain.");
            }
        }
        let rows = queue(sys, opts, high);
        if !sys.all_bodies_found {
            ui.label("FSS incomplete or unconfirmed. Check the scanner for unlisted bodies.");
        }
        if rows.is_empty() {
            ui.label("No outstanding targets for these filters.");
        }
        ui.small("Estimated gains assume efficient mapping. Prior discovery and mapping flags cannot guarantee a first bonus.");
        let mut selected = None;
        egui::ScrollArea::vertical().id_salt(("survey-targets", sys.address)).max_height(240.).show(ui, |ui| {
            for t in rows {
                let b = t.body;
                let task = if b.has_scan { "DSS" } else { "Check FSS" };
                let distance = t.distance.map_or_else(|| "Distance unknown".into(), |d| format!("{d:.0} ls"));
                let gain = t.gain.map_or_else(|| "Gain unknown".into(), |n| format!("+{}", short_credits(n)));
                let pace = if opts.goal != Goal::Pace { String::new() }
                    else if let (Some(rate), Some(minutes)) = (t.rate(), t.minutes) {
                        format!(" · {minutes:.1} min · {rate:.0} Cr/min")
                    } else { " · Time unknown".into() };
                let label = format!("{task} · {} (#{}) · {distance} · {gain}{pace}\nPreviously discovered {} · previously mapped {}",
                    b.name, b.id, discovery(b.was_discovered), discovery(b.was_mapped));
                ui.push_id(b.id, |ui| {
                    if ui.add(egui::Button::new(label).selected(st.selected_body == Some(b.id)).wrap()).clicked() {
                        selected = Some(b.id);
                    }
                });
            }
        });
        if let Some(id) = selected {
            st.selected_body = Some(id);
            st.reveal = true;
            st.query.clear();
            st.bio_only = false;
            st.terraformable = false;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use nexus_journal::{
        Timestamp,
        events::{SAAScanComplete, Scan},
    };
    use nexus_model::GameState;

    #[test]
    fn journal_progress_replaces_fss_with_dss_then_retires_the_mapped_body() {
        let mut gs = GameState::default();
        let survey = &mut gs.exploration;
        survey.enter_system(17, "Example", None, Timestamp(10));
        survey
            .systems
            .get_mut(&17)
            .unwrap()
            .body_mut(3, "Example 3");
        let options = Options::default();
        let before = queue(survey.current_system().unwrap(), &options, 0);
        assert_eq!(before.len(), 1);
        assert!(before[0].gain.is_none());
        survey.on_scan(
            &Scan {
                system_address: 17,
                body_id: 3,
                body_name: "Example 3".into(),
                star_system: "Example".into(),
                scan_type: "Detailed".into(),
                planet_class: Some("Earthlike body".into()),
                mass_em: Some(1.),
                distance_from_arrival_ls: 600.,
                ..Default::default()
            },
            Timestamp(11),
        );
        let scanned = queue(survey.current_system().unwrap(), &options, 0);
        assert!(scanned[0].gain.is_some_and(|v| v > 0));
        assert!(scanned[0].rate().is_none());
        assert!(survey.on_saa_complete(
            &SAAScanComplete {
                system_address: 17,
                body_id: 3,
                body_name: "Example 3".into(),
                probes_used: 5,
                efficiency_target: 6,
            },
            Timestamp(12)
        ));
        assert!(queue(survey.current_system().unwrap(), &options, 0).is_empty());
    }

    #[test]
    fn priorities_use_incremental_value_and_explicit_time_assumptions() {
        let mut gs = GameState::default();
        gs.exploration
            .enter_system(17, "Example", None, Timestamp(1));
        let sys = gs.exploration.systems.get_mut(&17).unwrap();
        for (id, distance, current, mapped) in
            [(1, 6000., 100, 500), (2, 60., 900, 1100), (3, 0., 1, 501)]
        {
            let body = sys.body_mut(id, "Equal label");
            body.kind = BodyKind::Planet;
            body.has_scan = true;
            body.distance_ls = distance;
            body.value.current = current;
            body.value.mapped = mapped;
        }
        let mut options = Options::default();
        let order = |o: &Options| {
            queue(sys, o, 600)
                .iter()
                .map(|t| t.body.id)
                .collect::<Vec<_>>()
        };
        assert_eq!(order(&options), [3, 1, 2]);
        options.goal = Goal::Pace;
        options.speed = 10.;
        assert_eq!(order(&options), [3, 1, 2]);
        options.mapping_minutes = 1.;
        assert_eq!(order(&options), [2, 1, 3]);
        assert!(queue(sys, &options, 600)[2].minutes.is_none());
        options.high_only = true;
        assert_eq!(order(&options), [2]);
        options.high_only = false;
        options.goal = Goal::Completion;
        assert_eq!(order(&options), [2, 1, 3]);
    }
}
