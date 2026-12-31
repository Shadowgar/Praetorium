//! Local, read-only scouting. Route names alone cannot establish a visit.
use super::{GameState, Node, Stop, Ui};
use crate::jobs::Slot;
use nexus_galaxy::GalaxyDb;
use nexus_journal::Timestamp;

fn date(at: Timestamp) -> String {
    if at.0 <= 0 || at > Timestamp::now() {
        "date unknown".into()
    } else {
        at.to_local_string("%d %b %Y %H:%M")
    }
}

pub(super) fn visits(g: &GameState, node: &Node) -> String {
    let id = node.id.address;
    let Some(v) = g
        .history
        .visited
        .get(&id)
        .filter(|v| id != 0 && v.visits > 0 && v.name.eq_ignore_ascii_case(&node.w.system))
    else {
        return "No matching journal visit verified".into();
    };
    format!("{} · last {}", v.visits, date(v.last))
}

fn survey(g: &GameState, node: &Node) -> Option<String> {
    let id = node.id.address;
    let system =
        g.exploration.systems.get(&id).filter(|s| {
            id != 0 && s.address == id && s.name.eq_ignore_ascii_case(&node.w.system)
        })?;
    let best = system
        .bodies
        .values()
        .filter(|b| b.has_scan && b.value.current > 0)
        .max_by_key(|b| (b.value.current, std::cmp::Reverse(b.id)));
    let detail = best.map_or_else(
        || "No valued scan recorded".into(),
        |b| {
            format!(
                "Highest recorded estimate · {} (#{}) · {} Cr · scanned {}",
                b.name,
                b.id,
                b.value.current,
                date(b.scanned)
            )
        },
    );
    Some(format!(
        "Journal · {} scanned · {detail}",
        system.scanned_bodies()
    ))
}

#[derive(Default)]
pub(super) struct Report {
    key: Option<(Stop, String)>,
    result: Slot<Result<String, String>>,
}

fn lookup(db: &GalaxyDb, address: u64, name: &str) -> Result<String, String> {
    let system = if address == 0 {
        db.system_by_name(name)
    } else {
        db.system_by_id(address)
    }
    .map_err(|_| "Local system lookup failed".to_owned())?;
    let Some(s) = system else {
        return Ok("No local catalog entry. Discovery status unknown.".into());
    };
    if s.id64 == 0 || (address != 0 && s.id64 != address) || !s.name.eq_ignore_ascii_case(name) {
        return Err("Catalog identity conflict. Check the waypoint.".into());
    }
    let rows = db
        .bodies_in_system(s.id64)
        .map_err(|_| "Local body lookup failed".to_owned())?;
    let scans = rows
        .iter()
        .filter(|b| b.system_id64 == s.id64 && b.scan_unix.is_some());
    let latest = scans
        .clone()
        .filter_map(|b| b.scan_unix)
        .max()
        .unwrap_or_default();
    let identity = if address == 0 {
        "Name match only"
    } else {
        "Address and name match"
    };
    let state = if s.updated_unix > 0 {
        format!("state dated {}", date(Timestamp(s.updated_unix)))
    } else {
        "state date unknown".into()
    };
    Ok(format!(
        "{identity} · local catalog #{} · {state} · {} body scans · newest {}. First discovery unverified.",
        s.id64,
        scans.count(),
        date(Timestamp(latest))
    ))
}

impl Report {
    fn bind(&mut self, node: &Node) {
        if self
            .key
            .as_ref()
            .is_none_or(|(id, name)| id != &node.id || name != &node.w.system)
        {
            self.key = Some((node.id, node.w.system.clone()));
            self.result = Slot::default();
        }
    }

    pub(super) fn show(&mut self, ui: &mut Ui, g: &GameState, node: &Node, db: Option<&GalaxyDb>) {
        self.bind(node);
        ui.separator();
        ui.strong("Pre-jump scouting");
        ui.label(survey(g, node).unwrap_or_else(|| "No matching journal survey verified.".into()));
        let Some(db) = db else {
            self.result = Slot::default();
            ui.small("Local catalog unavailable. Discovery status unknown.");
            return;
        };
        self.result.tick_result();
        if self.result.busy() {
            ui.label("Checking local catalog…");
            return;
        }
        match &self.result.last {
            Some(Ok(text)) => {
                ui.label(text);
            }
            Some(Err(reason)) => {
                ui.label(reason);
            }
            None => {
                ui.small("Catalog unchecked. Discovery status unknown.");
            }
        }
        if ui
            .button(if self.result.last.is_some() {
                "Check catalog again"
            } else {
                "Check local catalog"
            })
            .clicked()
        {
            let db = db.clone();
            let address = node.id.address;
            let name = node.w.system.clone();
            self.result
                .run(ui.ctx(), move || lookup(&db, address, &name));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages::navigation::Waypoint;

    fn node(address: u64, name: &str) -> Node {
        Node {
            id: Stop { index: 2, address },
            w: Waypoint {
                system: name.into(),
                star_class: None,
                pos: None,
                jumps: 1,
                neutron: false,
                refuel: false,
                scoopable: None,
                value: None,
                note: String::new(),
            },
            leg: None,
            origin: false,
        }
    }

    #[test]
    fn scouting_rejects_collisions_and_retires_a_replaced_stop() {
        let mut g = GameState::default();
        g.history.visit(41, "Target", None, Timestamp(1));
        g.exploration.enter_system(41, "Target", None, Timestamp(1));
        let body = g
            .exploration
            .systems
            .get_mut(&41)
            .unwrap()
            .body_mut(2, "Target A");
        body.has_scan = true;
        body.value.current = 400;
        let target = node(41, "Target");
        assert!(visits(&g, &target).contains("last"));
        assert!(survey(&g, &target).unwrap().contains("400 Cr"));
        for other in [node(0, "Target"), node(41, "Another"), node(99, "Target")] {
            assert!(visits(&g, &other).contains("No matching"));
            assert!(survey(&g, &other).is_none());
            let mut state = Report::default();
            state.bind(&target);
            state.result.last = Some(Ok("previous".into()));
            state.bind(&other);
            assert!(state.result.last.is_none());
        }
    }

    #[test]
    fn offline_catalog_absence_is_unknown_and_wrong_names_are_rejected() {
        let file = std::env::temp_dir().join(format!(
            "scout-{}-{}.db",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let db = GalaxyDb::open(&file).unwrap();
        assert!(lookup(&db, 41, "Target").unwrap().contains("unknown"));
        let event = serde_json::json!({"event":"Location", "timestamp":"2026-01-01T12:00:00Z",
            "SystemAddress":41, "StarSystem":"Target", "StarPos":[1.,2.,3.]});
        db.ingest_journal("Location", &event);
        db.flush().unwrap();
        assert!(
            lookup(&db, 41, "Target")
                .unwrap()
                .contains("Address and name match")
        );
        assert!(
            lookup(&db, 0, "Target")
                .unwrap()
                .contains("Name match only")
        );
        assert!(lookup(&db, 41, "Other").is_err());
        drop(db);
        let _ = std::fs::remove_file(file);
    }
}
