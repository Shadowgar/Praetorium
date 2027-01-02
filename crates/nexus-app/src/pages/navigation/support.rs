use super::{GameState, NavUi, Timestamp, Ui, departure, departure_pos, exchange, refill};
use std::collections::HashSet;

const HEADER: &str = "source,station,system,id64,x,y,z,pad,access,services,observed_utc";
const SERVICES: [&str; 5] = ["refuel", "repair", "rearm", "cartography", "vista"];

#[derive(Clone, Debug)]
struct Record {
    source: String,
    station: String,
    system: String,
    address: u64,
    pos: [f64; 3],
    pad: char,
    access: String,
    services: Vec<String>,
    observed: Timestamp,
}
impl Record {
    fn reason(&self, now: Timestamp, limit: i64, pad: Option<char>) -> Option<&'static str> {
        if self.observed > now {
            return Some("Future report");
        }
        if now.secs_since(self.observed) >= limit * 3600 {
            return Some("Stale · last known only");
        }
        if self.access != "open" {
            return Some("Public access unconfirmed");
        }
        let Some(ship) = pad else {
            return Some("Ship pad unconfirmed");
        };
        if !matches!(
            (ship, self.pad),
            ('S', 'S' | 'M' | 'L') | ('M', 'M' | 'L') | ('L', 'L')
        ) {
            return Some("Pad too small");
        }
        None
    }
}
fn read(csv: &str) -> Result<Vec<Record>, String> {
    if csv.len() > 128 * 1024 {
        return Err("List exceeds 128 KiB.".into());
    }
    let mut lines = csv.lines();
    if lines.next() != Some(HEADER) {
        return Err("Check the support list header.".into());
    }
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for (i, line) in lines.enumerate() {
        if i >= 512 {
            return Err("Maximum 512 support sites.".into());
        }
        let fail = || {
            format!(
                "Check row {} for invalid fields, repeated site or inconsistent system position.",
                i + 2
            )
        };
        let fields: Vec<_> = line.split(',').map(str::trim).collect();
        let &[
            source,
            station,
            system,
            id,
            x,
            y,
            z,
            pad,
            access,
            services,
            at,
        ] = fields.as_slice()
        else {
            return Err(fail());
        };
        let address = id.parse::<u64>().map_err(|_| fail())?;
        let coord = |s: &str| s.parse::<f64>().map_err(|_| fail());
        let pos = [coord(x)?, coord(y)?, coord(z)?];
        let observed = Timestamp::parse(at)
            .filter(|t| t.0 > 0 && t.to_iso() == at)
            .ok_or_else(fail)?;
        let services: Vec<_> = services.split('|').map(str::to_lowercase).collect();
        if source.is_empty()
            || source.len() > 96
            || station.is_empty()
            || station.len() > 96
            || !exchange::valid_name(system)
            || !nexus_uplink::geo::star_pos_matches_address(address, pos)
            || !matches!(pad, "S" | "M" | "L")
            || !matches!(access, "open" | "restricted" | "unknown")
            || !services.iter().all(|s| SERVICES.contains(&s.as_str()))
            || !seen.insert((address, station.to_lowercase()))
        {
            return Err(fail());
        }
        out.push(Record {
            source: source.into(),
            station: station.into(),
            system: system.into(),
            address,
            pos,
            pad: pad.chars().next().unwrap(),
            access: access.into(),
            services,
            observed,
        });
    }
    if out.is_empty() {
        return Err("Supply at least one support site.".into());
    }
    Ok(out)
}

#[derive(Clone, Default)]
struct Search {
    csv: String,
    records: Vec<Record>,
    error: Option<String>,
    service: usize,
    query: String,
    age: i64,
    verified: Option<(usize, u64, usize)>,
}

pub(super) fn panel(ui: &mut Ui, gs: &GameState, nav: &mut NavUi) {
    ui.collapsing("Deep-space support · manual list",|ui|{
        let key=ui.id().with((&gs.cmdr.fid,&gs.cmdr.name,gs.session.start));
        let mut state=ui.data(|d|d.get_temp::<Search>(key)).unwrap_or_else(||Search{age:24,..Default::default()});
        ui.small("Paste dated station or support carrier records you have permission to use. Include the header. Use unquoted fields, pad S/M/L, access open/restricted/unknown and ISO UTC time ending in Z.");
        ui.label(egui::RichText::new(HEADER).monospace());
        ui.small("Separate services with |. Supported services are refuel, repair, rearm, cartography and vista.");
        if ui.add(egui::TextEdit::multiline(&mut state.csv).desired_rows(3).desired_width(f32::INFINITY).char_limit(131073)).changed(){
            state.records.clear();state.error=None;state.verified=None;
        }
        ui.horizontal_wrapped(|ui|{
            if ui.button("Review support list").clicked(){
                state.verified=None;
                match read(&state.csv){Ok(rows)=>{state.records=rows;state.error=None;},Err(e)=>{state.error=Some(e);state.records.clear();}}
            }
            if ui.button("Clear list").clicked(){state=Search{age:24,..Default::default()};}
            if let Some(route)=nav.planned.as_mut().filter(|p|p.expedition_kind()){
                if !state.records.is_empty() && ui.button("Save list with expedition").clicked(){
                    route.support_csv=state.csv.clone();
                    route.expedition.revision=route.expedition.revision.wrapping_add(1);
                }
                if !route.support_csv.is_empty(){
                    if ui.button("Load last-known list").clicked(){
                        state.csv=route.support_csv.clone();
                        state.verified=None;
                        state.records.clear();
                        match read(&state.csv){Ok(rows)=>{state.records=rows;state.error=None;},Err(e)=>state.error=Some(e)}
                    }
                    if ui.button("Forget saved list").clicked(){
                        route.support_csv.clear();
                        route.expedition.revision=route.expedition.revision.wrapping_add(1);
                    }
                }
            }
        });
        if let Some(error)=&state.error{ui.label(error);}
        if !state.records.is_empty(){
            ui.horizontal_wrapped(|ui|{
                ui.add(egui::TextEdit::singleline(&mut state.query).hint_text("DSSA, station or system").char_limit(96));
                ui.label("Maximum age");
                ui.add(egui::DragValue::new(&mut state.age).range(1..=720).suffix(" h"));
            });
            ui.horizontal_wrapped(|ui|{
                for (i,label) in SERVICES.iter().enumerate(){
                    if ui.selectable_value(&mut state.service,i,*label).changed(){state.verified=None;}
                }
            });
            let origin=departure_pos(gs);
            let pad=gs.fleet.current().filter(|_|!gs.awaiting_loadout).and_then(|s|nexus_data::ships::known_pad_size(&s.ship_type));
            let now=Timestamp::now();
            let q=state.query.trim().to_lowercase();
            let mut results=state.records.iter().enumerate().filter(|(_,r)|r.services.iter().any(|v|v==SERVICES[state.service])
                && [&r.station,&r.system,&r.source].iter().any(|s|s.to_lowercase().contains(&q)))
                .map(|(i,r)|{
                    let conflict=gs.history.visited.get(&r.address).is_some_and(|v|!v.name.is_empty() && !v.name.eq_ignore_ascii_case(&r.system));
                    let reason=if conflict{Some("Journal identity conflict")}else{r.reason(now,state.age,pad)};
                    (i,r,reason,origin.map(|o|nexus_model::location::distance(o,r.pos)))
                }).collect::<Vec<_>>();
            results.sort_by(|a,b|a.2.is_some().cmp(&b.2.is_some()).then_with(||a.3.unwrap_or_default().total_cmp(&b.3.unwrap_or_default())));
            ui.label(format!("{} matching reports · verify current location, service and docking access before departure",results.len()));
            egui::ScrollArea::vertical().id_salt("support-results").max_height(260.).show(ui,|ui|{
                for (i,r,reason,dist) in results{
                    ui.push_id(i,|ui|{
                        ui.separator();
                        ui.strong(format!("{} · {} · {}",r.station,r.system,dist.map_or_else(||"Distance unknown".into(),|d|format!("{d:.1} ly"))));
                        ui.label(format!("{} · {} · {} pad · {} · {}",r.source,r.observed.to_iso(),r.pad,r.access,r.services.join(", ")));
                        if let Some(reason)=reason{ui.label(reason);return;}
                        let (Some(ship),Some(from),Some(_))=(gs.aboard(),departure(gs),dist) else{ui.label("Confirm ship and departure first.");return;};
                        if from.eq_ignore_ascii_case(&r.system){ui.label("Current system");return;}
                        if nav.workshop.is_some() || nav.refill.resume.is_some() || nav.refill.preparing.is_some() {ui.label("Finish the current detour or workshop first.");return;}
                        let check=(i,ship,state.service);
                        let mut verified=state.verified==Some(check);
                        if ui.checkbox(&mut verified,"I verified location, service and access").changed(){state.verified=verified.then_some(check);}
                        if ui.add_enabled(verified,egui::Button::new("Prepare support detour")).clicked(){
                            let reserve=nav.exact.reserve;
                            refill::prepare(nav,from,&r.system,reserve);
                            state.verified=None;
                        }
                    });
                }
            });
            ui.small("Preparing fills the Exact planner only. Check fuel and route before plotting.");
        }
        ui.data_mut(|d|d.insert_temp(key,state));
    });
}

#[test]
fn support_import_filters_pad_access_time_and_coordinates() {
    let row = "DSSA,Port,Sol,10477373803,0,0,0,M,open,repair|refuel,2026-12-01T00:00:00Z";
    let input = format!("{HEADER}\n{row}");
    let mut sites = read(&input).unwrap();
    let site = &mut sites[0];
    let now = Timestamp(site.observed.0 + 60);
    assert_eq!(site.reason(now, 1, Some('M')), None);
    assert_eq!(site.reason(now, 1, Some('L')), Some("Pad too small"));
    assert!(site.reason(now, 1, None).is_some());
    assert!(
        site.reason(Timestamp(site.observed.0 + 3600), 1, Some('S'))
            .is_some()
    );
    site.access = "restricted".into();
    assert!(site.reason(now, 1, Some('S')).is_some());
    assert!(read(&input.replace(",0,0,0,", ",8000,0,0,")).is_err());
    assert!(read(&format!("{input}\n{row}")).is_err());
}
