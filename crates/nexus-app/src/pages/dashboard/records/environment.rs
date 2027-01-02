//! Contextual Environment reads the actual location and activity, independently
//! of the intelligence pin and the board's choice of rectangles.
use super::*;
use facts::Activity::{self, *};
use nexus_journal::companion::Status;
use nexus_model::{
    exploration::{Body, SystemScan},
    location::StationInfo,
};
use system::{line_at, note};

const UNKNOWN_VALUE: &str = "Unknown";
const CHECK: &str = "Unverified";
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Tone {
    Normal,
    Good,
    Warn,
    Blue,
    Muted,
}
use Tone::*;
impl Tone {
    fn color(self, c: Colors) -> Color32 {
        match self {
            Normal => c.text,
            Good => c.green,
            Warn => c.warn,
            Blue => c.blue,
            Muted => c.muted,
        }
    }
}
#[derive(Clone)]
struct Field {
    key: &'static str,
    value: String,
    tone: Tone,
}
fn field(key: &'static str, value: impl Into<String>, tone: Tone) -> Field {
    let value = value.into();
    if value.trim().is_empty() {
        return Field {
            key,
            value: UNKNOWN_VALUE.into(),
            tone: Muted,
        };
    }
    Field { key, value, tone }
}
fn unknown(key: &'static str) -> Field {
    field(key, UNKNOWN_VALUE, Muted)
}
fn check(key: &'static str) -> Field {
    field(key, CHECK, Warn)
}
fn measured(key: &'static str, n: Option<f64>, unit: &str, places: usize) -> Field {
    n.filter(|v| v.is_finite() && *v >= 0.).map_or_else(
        || unknown(key),
        |v| field(key, format!("{v:.places$} {unit}"), Normal),
    )
}
struct Spec {
    title: &'static str,
    icon: &'static str,
    lead: &'static str,
    note: &'static str,
    source: &'static str,
    next: &'static str,
}
fn spec(mode: Activity) -> Spec {
    let (title, icon, lead, note, source, next) = match mode {
        Docked => (
            "Station facilities",
            "layers",
            "Local service directory",
            "Station records · verify before use",
            "Station service and pad records describe this stop. A listed facility may be unavailable and a recorded pad does not establish ship compatibility.",
            "Inspect station facilities before choosing a mission.",
        ),
        Redemption => (
            "Redemption facilities",
            "layers",
            "Required service availability",
            "Redemption service must be verified",
            "Station services are separate from sale events and proceeds.",
            "Confirm the relevant redemption service before relying on this stop.",
        ),
        Trade => (
            "Station & delivery access",
            "layers",
            "Facilities and delivery constraints",
            "Verify access at both endpoints",
            "The local market file must match this docking. Inventory and prices cannot establish delivery access.",
            "Confirm pad and market access for the chosen delivery station.",
        ),
        Travel => (
            "Flight environment",
            "globe",
            "Arrival context",
            "Local traffic and arrival hazards unverified",
            "Location, destination and signal observations have different scopes. A system jump target does not establish a local body target or traffic.",
            "Check the local target and its approach conditions before arrival.",
        ),
        Survey => (
            "System environment",
            "globe",
            "Physical context · survey candidate",
            "Scan evidence · no landing guarantee",
            "Recorded scans describe a body. Physical properties alone do not establish landing suitability.",
            "Inspect body conditions before choosing a surface destination.",
        ),
        Sampling => (
            "Surface environment",
            "globe",
            "Local planetary conditions",
            "Surface records · suit status unverified",
            "Body scans and scoped surface positions do not establish suit condition, terrain safety or colony locations.",
            "Review surface conditions. Sampling progress remains in Activity intelligence.",
        ),
        Mining => (
            "Ring environment",
            "pick",
            "Resource site characteristics",
            "Yield unverified · check site evidence",
            "Ring scans, mapped signals and prospecting records are distinct. A recorded hotspot is not a selected site.",
            "Establish the ring and resource evidence before relying on any yield. Held cargo does not identify a site.",
        ),
        Combat => (
            "Local encounter environment",
            "shield",
            "Environmental and legal context",
            "No target or tactical inference",
            "Journal location, faction and observed legal records provide local context. Urgent warnings remain in Operational Watch.",
            "Review the local context. Authority presence, target intent and legal permission remain unverified.",
        ),
        Degraded => (
            "Environmental coverage",
            "eye",
            "No current environmental record",
            "No current environmental recommendations",
            "A previous location cannot establish present local conditions.",
            "Restore permitted local observations before relying on environmental details.",
        ),
    };
    Spec {
        title,
        icon,
        lead,
        note,
        source,
        next,
    }
}
pub(in crate::pages::dashboard) struct View<'a> {
    g: &'a GameState,
    mode: Activity,
    spec: Spec,
    pub(super) identity: Id,
    replay: bool,
    scan_warning: Option<&'static str>,
    subject: String,
    status: &'static str,
    summary: Vec<Field>,
    rows: Vec<Field>,
    body: Option<&'a Body>,
    station: Option<&'a StationInfo>,
    scan: Option<&'a SystemScan>,
    observed: Timestamp,
    telemetry: Option<&'a Status>,
}
use crate::station::station_time;

fn matched_body<'a>(g: &GameState, scan: Option<&'a SystemScan>, survey: bool) -> Option<&'a Body> {
    let l = &g.location;
    let s = scan?;
    if let Some(id) = l.body_id {
        let b = s.bodies.get(&id)?;
        return (b.id == id
            && l.body
                .as_ref()
                .is_none_or(|name| name.eq_ignore_ascii_case(&b.name)))
        .then_some(b);
    }
    if let Some(name) = l.body.as_ref() {
        if name.trim().is_empty() {
            return None;
        }
        let mut matches = s.bodies.values().filter(|b| b.name.eq_ignore_ascii_case(name));
        let body = matches.next()?;
        return matches.next().is_none().then_some(body);
    }
    if !survey || l.landed || l.in_srv || l.on_foot {
        return None;
    }
    // A candidate must have been scanned during this visit. Never use it as the surface location.
    s.bodies
        .values()
        .filter(|b| b.has_scan && b.scanned >= l.last_arrival && b.planet_class.is_some())
        .max_by_key(|b| b.scanned)
}
fn site_match(g: &GameState) -> bool {
    let l = &g.location;
    g.mining.session.as_ref().is_some_and(|s| {
        s.system.eq_ignore_ascii_case(&l.system)
            && s.start >= l.last_arrival
            && s.last_activity >= s.start
            && s.body
                .as_deref()
                .zip(l.body.as_deref())
                .is_some_and(|(a, b)| !a.is_empty() && a.eq_ignore_ascii_case(b))
    })
}
fn ring_class(raw: &str) -> String {
    nexus_data::names::split_camel(raw.trim_start_matches("eRingClass_"))
}

impl<'a> View<'a> {
    pub(in crate::pages::dashboard) fn new(
        g: &'a GameState,
        sys: &system::View<'a>,
        mode: Activity,
        live: bool,
        replay: bool,
        source: &'a Source,
    ) -> Self {
        let l = &g.location;
        let covered = (live || replay)
            && !g.game_stopped()
            && !g.at_main_menu
            && !g.session.start.is_zero()
            && g.session.active()
            && g.journal_arrival_in_session
            && l.last_arrival >= g.session.start
            && l.system_address != 0
            && !l.system.trim().is_empty();
        let local = covered && !l.hyperspace;
        let scan = sys
            .scan
            .filter(|s| local && s.name.eq_ignore_ascii_case(&l.system));
        let station = sys
            .station
            .filter(|s| local && station_time(g, s).is_some());
        let telemetry =
            monitor::observed_status(source).filter(|s| local && s.timestamp >= l.last_arrival);
        let body = matched_body(g, scan, mode == Survey);
        let mode = match mode {
            _ if !covered => Degraded,
            _ if l.hyperspace => Travel,
            Combat if telemetry.is_none() => Degraded,
            Docked | Redemption | Trade if station.is_none() => Degraded,
            Mining if !site_match(g) => Degraded,
            Sampling
                if l.body_id.is_none()
                    || l.body.as_deref().is_none_or(str::is_empty)
                    || g.exobio.current.as_ref().is_some_and(|s| {
                        s.system_address != l.system_address
                            || Some(s.body_id) != l.body_id
                            || s.observed_at < l.last_arrival
                    }) =>
            {
                Degraded
            }
            Survey
                if body.is_none() && l.body.is_none() && !l.landed && !l.on_foot && !l.in_srv =>
            {
                Degraded
            }
            _ => mode,
        };
        let identity = Id::new((
            &g.cmdr.fid,
            &g.cmdr.name,
            g.session.start.0,
            l.system_address,
            l.last_arrival.0,
            (l.body_id, body.map(|b| b.id)),
            &l.body,
            station.map(|s| (s.market_id, &s.name)),
            mode as u8,
            replay,
        ));
        let mut v = Self {
            g,
            mode,
            spec: spec(mode),
            identity,
            replay,
            scan_warning: None,
            subject: String::new(),
            status: "",
            summary: Vec::new(),
            rows: Vec::new(),
            body,
            station,
            scan,
            observed: l.last_arrival,
            telemetry,
        };
        match mode {
            Docked | Trade | Redemption => {
                if let Some(s) = station {
                    v.facilities(s)
                }
            }
            Travel => v.flight(),
            Sampling | Survey => v.planet(),
            Mining => v.mining(),
            Combat => v.encounter(),
            Degraded => {
                v.subject = "Local conditions unverified".into();
                v.status = "Retained";
                v.rows = vec![
                    check("Current location"),
                    check("Service availability"),
                    check("Body / site conditions"),
                    unknown("Observation age"),
                ];
            }
        }
        v
    }
    pub(in crate::pages::dashboard) fn visible(&self) -> bool {
        self.mode != Degraded
    }
    fn scope(&self) -> &'static str {
        if !self.visible() {
            "Retained only"
        } else if self.replay {
            "Replay"
        } else if self.g.location.hyperspace {
            "Transit · last system"
        } else {
            "Local journal"
        }
    }
    pub(in crate::pages::dashboard) fn accepted_stop(&mut self, stop: &crate::station::Brief) {
        if self.mode == Trade {
            self.summary[1] = field("Destination pad", &stop.pad, if stop.warning { Warn } else { Normal });
            self.rows.retain(|f| !matches!(f.key, "Destination station" | "Destination pad"));
        }
        self.rows.insert(0, field("Accepted stop", &stop.target, Blue));
        self.rows.insert(1, field("Access", &stop.access, if stop.warning { Warn } else { Normal }));
        self.rows.insert(2, field("Destination pad", &stop.pad, Normal));
    }

    fn facilities(&mut self, s: &StationInfo) {
        self.subject = s.display_name().to_owned();
        self.status = "Docked";
        self.observed = station_time(self.g, s).unwrap_or_default();
        let service = |label, code| {
            if s.has_service(code) {
                field(label, "Recorded", Good)
            } else {
                check(label)
            }
        };
        let pair = |label, a, b, first, second| match (s.has_service(a), s.has_service(b)) {
            (true, true) => field(label, "Both recorded", Good),
            (true, false) => field(label, first, Warn),
            (false, true) => field(label, second, Warn),
            _ => check(label),
        };
        let fuel = pair(
            "Refuel & repair",
            "refuel",
            "repair",
            "Refuel reported",
            "Repair reported",
        );
        let restock = service("Restock", "rearm");
        let market = facts::local_market(self.g).filter(|m| {
            m.timestamp >= self.observed
                && (m.station_name.is_empty()
                    || [&s.name, &s.journal_name]
                        .iter()
                        .any(|n| n.eq_ignore_ascii_case(&m.station_name)))
        });
        let commodity = if market.is_some() {
            field("Market", "File matched", Good)
        } else {
            service("Market", "commodities")
        };
        let vista = service("Vista Genomics", "vistagenomics");
        let maps = service("Cartographics", "exploration");
        self.summary = match self.mode {
            Redemption => vec![vista.clone(), maps.clone(), fuel.clone(), restock.clone()],
            Trade => vec![
                field("Current market", &commodity.value, commodity.tone),
                check("Destination pad"),
                fuel.clone(),
                restock.clone(),
            ],
            _ => vec![
                fuel.clone(),
                restock.clone(),
                commodity.clone(),
                vista.clone(),
            ],
        };
        let pads = s.pads.as_ref().map_or_else(
            || check("Landing-pad record"),
            |p| {
                let count = |n: u32| if n > 0 { n.to_string() } else { "?".into() };
                field(
                    "Landing-pad record",
                    format!(
                        "L {} · M {} · S {} · verify fit",
                        count(p.large),
                        count(p.medium),
                        count(p.small)
                    ),
                    Warn,
                )
            },
        );
        self.rows = vec![
            fuel,
            restock,
            field("Commodity market", commodity.value, commodity.tone),
            vista,
            field("Universal Cartographics", maps.value, maps.tone),
            pair(
                "Outfitting / shipyard",
                "outfitting",
                "shipyard",
                "Outfitting reported",
                "Shipyard reported",
            ),
            pads,
            field("Current ship fit", crate::station::journal_pad(self.g, s), Normal),
            service("Shipyard", "shipyard"),
            service("Outfitting", "outfitting"),
            field("Docked system", &s.system, Normal),
        ];
        if self.mode == Trade {
            self.rows
                .extend([check("Destination station"), check("Destination pad")]);
        }
        self.rows.push(field("Station type", &s.station_type, Normal));
        if let Some(m) = market {
            self.rows.push(field(
                "Local market file",
                format!("{} · {}", m.market_id, stamp(m.timestamp)),
                Blue,
            ));
        }
        self.rows
            .push(field("Reported services", s.services.join(" · "), Normal));
    }
    fn flight(&mut self) {
        let l = &self.g.location;
        self.subject = if l.hyperspace {
            "Hyperspace transit"
        } else {
            "In-system transit"
        }
        .into();
        self.status = if l.hyperspace {
            "In transit"
        } else if l.supercruise {
            "Supercruise"
        } else {
            "Normal space"
        };
        let target = self
            .telemetry
            .and_then(|st| st.destination.as_ref())
            .filter(|d| d.system == l.system_address);
        let target_name = target
            .map(|d| d.name_localised.as_deref().unwrap_or(&d.name))
            .filter(|n| !n.is_empty());
        let b = target
            .and_then(|d| self.scan?.bodies.get(&d.body))
            .filter(|b| b.has_scan && target_name.is_some_and(|n| n.eq_ignore_ascii_case(&b.name)));
        let distance = measured(
            "Arrival distance",
            b.map(|b| b.distance_ls).filter(|n| *n > 0.),
            "ls",
            1,
        );
        // A system signal is not a proximity measurement.
        let station = self.g.departure.as_deref().filter(|_| !l.supercruise && !l.docked);
        self.summary = vec![
            field(
                "Current target body",
                b.map_or(UNKNOWN_VALUE, |b| b.short_name(&l.system)),
                Normal,
            ),
            field(
                "Departure station",
                station.unwrap_or("Not confirmed"),
                Muted,
            ),
            distance.clone(),
            field("Local traffic", "Not observed", Muted),
        ];
        self.rows = vec![
            field(
                "Body or station target",
                target_name.unwrap_or("Not confirmed"),
                Normal,
            ),
            unknown("Distance to local target"),
            field("From system arrival", distance.value, distance.tone),
            check("Local station facilities"),
            field("Traffic / signals", "Traffic unverified", Muted),
            check("Arrival hazards"),
        ];
        if let Some(s) = self.scan {
            for signal in s.signals.iter().filter(|r| r.ts >= l.last_arrival) {
                self.rows.push(field(
                    "Recorded signal",
                    format!("{} · {}", signal.name, stamp(signal.ts)),
                    Normal,
                ));
            }
        }
        if let Some((to, class)) = self.g.jumping_to() {
            self.rows.push(field(
                "Hyperspace destination",
                format!("{to} · {}", known(class)),
                Blue,
            ));
        }
    }
    fn coordinates(&self) -> Field {
        let l = &self.g.location;
        let body_name = l.body.as_deref();
        let st = self.telemetry.filter(|s| {
            s.body_name
                .as_deref()
                .zip(body_name)
                .is_some_and(|(a, b)| a.eq_ignore_ascii_case(b))
        });
        let ship = self
            .g
            .mining
            .here
            .as_ref()
            .filter(|h| {
                h.key.system_address == l.system_address
                    && Some(h.key.body_id) == l.body_id
                    && l.landed
            })
            .and_then(|h| h.ship);
        let sample = self
            .g
            .exobio
            .current
            .as_ref()
            .filter(|s| s.system_address == l.system_address && Some(s.body_id) == l.body_id)
            .and_then(|s| s.points.last())
            .filter(|p| p.ts >= l.last_arrival);
        let point = st
            .and_then(Status::lat_lon)
            .map(|p| ("Status", p))
            .or_else(|| ship.map(|p| ("Touchdown", p)))
            .or_else(|| sample.map(|s| ("Sample", (s.lat, s.lon))));
        if let Some((source, (lat, lon))) = point
            && lat.abs() <= 90.
            && lon.abs() <= 180.
        {
            let mut text = format!("{source} · {lat:.4}° · {lon:.4}°");
            if source == "Status"
                && let Some(z) = st.and_then(|s| s.altitude).filter(|n| n.is_finite())
            {
                text += &format!(" · {z:.0} m")
            }
            return field("Coordinates / elevation", text, Normal);
        }
        unknown("Coordinates / elevation")
    }
    fn planet(&mut self) {
        let l = &self.g.location;
        let sampling = self.mode == Sampling;
        let scan = self.body.filter(|b| b.has_scan);
        if let Some(b) = scan {
            self.observed = b.scanned;
            if b.scanned.is_zero() || l.last_arrival.is_zero() {
                self.scan_warning = Some("Scan age unknown");
                self.spec.note = "Scan age unknown · verify local conditions";
            } else if b.scanned < l.last_arrival {
                self.scan_warning = Some("Earlier scan");
                self.spec.note = "Earlier scan · verify local conditions";
            }
        }
        let name = self
            .body
            .map(|b| b.short_name(&l.system))
            .or(l.body.as_deref())
            .filter(|n| !n.is_empty());
        self.subject = match name {
            Some(n) if sampling => format!("Body {n}"),
            Some(n) if l.body_id.is_none() => format!("Candidate body {n}"),
            Some(n) => format!("Body {n}"),
            None => "Body unverified".into(),
        };
        self.status = if sampling {
            if l.on_foot || l.in_srv || l.landed {
                "Surface"
            } else {
                "Sampling"
            }
        } else {
            "Survey"
        };
        let class = field(
            if sampling {
                "Surface type"
            } else {
                "Body class"
            },
            scan.and_then(|b| b.planet_class.as_deref()).unwrap_or(""),
            Normal,
        );
        let atmosphere = field(
            "Atmosphere",
            scan.and_then(|b| {
                b.atmosphere
                    .as_deref()
                    .filter(|s| !s.is_empty())
                    .or(b.atmosphere_type.as_deref())
            })
            .unwrap_or(""),
            Blue,
        );
        let gravity = measured("Gravity", scan.and_then(Body::gravity_g), "g", 2);
        let temp = measured("Temperature", scan.and_then(|b| b.temperature_k), "K", 0);
        self.summary = vec![class, atmosphere, gravity, temp];
        self.rows = self.summary.clone();
        for (f, k) in self.rows.iter_mut().zip(if sampling {
            ["Body type", "Atmosphere", "Gravity", "Temperature"]
        } else {
            [
                "Body classification",
                "Atmospheric description",
                "Surface gravity",
                "Surface temperature",
            ]
        }) {
            f.key = k;
        }
        if sampling {
            let coords = self.coordinates();
            self.summary.extend([
                unknown("Suit environment"),
                field(
                    match coords.value.split(" · ").next() {
                        Some("Status") => "Status coordinates",
                        Some("Touchdown") => "Touchdown position",
                        Some("Sample") => "Last sample position",
                        _ => "Local coordinates",
                    },
                    coords.value.split_once(" · ")
                        .map(|(_, pair)| pair.split(" · ").take(2).collect::<Vec<_>>().join(" · "))
                        .unwrap_or_else(|| coords.value.clone()),
                    coords.tone,
                ),
            ]);
            self.rows.extend([
                coords,
                unknown("Suit oxygen / energy"),
                check("Terrain / hazards"),
            ]);
        } else {
            let composition = scan
                .map(|b| {
                    b.atmosphere_composition
                        .iter()
                        .filter(|(_, p)| p.is_finite())
                        .map(|(gas, p)| format!("{gas} {p:.1}%"))
                        .collect::<Vec<_>>()
                        .join(" · ")
                })
                .unwrap_or_default();
            self.rows.extend([
                field("Atmospheric composition", composition, Normal),
                check("Landing suitability"),
                self.coordinates(),
            ]);
        }
        if let Some(b) = scan {
            self.rows.push(field(
                "Body scan",
                format!("{} · {}", b.name, stamp(b.scanned)),
                Muted,
            ));
            for r in &b.rings {
                self.rows.push(field(
                    "Ring record",
                    format!("{} · {}", r.name, known(&ring_class(&r.class))),
                    Normal,
                ));
            }
        }
    }
    fn mining(&mut self) {
        let l = &self.g.location;
        let name = l.body.as_deref().unwrap_or_default();
        let ring = self.scan.and_then(|s| {
            s.bodies.values().filter(|b| b.has_scan).find_map(|b| {
                b.rings
                    .iter()
                    .find(|r| r.name.eq_ignore_ascii_case(name))
                    .map(|r| (b, r))
            })
        });
        self.subject = name.into();
        self.status = "Mining";
        let composition = field(
            "Ring composition",
            ring.map(|(_, r)| ring_class(&r.class)).unwrap_or_default(),
            Normal,
        );
        let reserves = field(
            "Reserve level",
            ring.and_then(|(b, _)| b.reserve_level.as_deref())
                .unwrap_or("")
                .trim_end_matches("Resources"),
            Normal,
        );
        let prospect = self.g.mining.session.as_ref().and_then(|s| {
            s.prospects
                .last()
                .filter(|p| p.ts >= s.start && p.ts <= s.last_activity)
        });
        let contents = prospect
            .map(|p| {
                p.materials
                    .iter()
                    .filter(|(_, n)| n.is_finite() && *n > 0.)
                    .map(|(name, n)| format!("{name} {n:.1}%"))
                    .collect::<Vec<_>>()
                    .join(" · ")
            })
            .unwrap_or_default();
        let source = ring.map(|(_, r)| crate::pages::mining::signal_source(r)).unwrap_or("Signals");
        let signals = ring
            .map(|(_, r)| {
                r.signals
                    .iter()
                    .filter(|(_, n)| *n > 0)
                    .map(|(name, n)| format!("{name} × {n}"))
                    .collect::<Vec<_>>()
                    .join(" · ")
            })
            .unwrap_or_default();
        self.summary = vec![
            composition.clone(),
            reserves.clone(),
            if signals.is_empty() {
                check("Hotspot")
            } else {
                field("Ring signals", source, Blue)
            },
            if contents.is_empty() {
                check("Resource evidence")
            } else {
                field("Resource evidence", "Prospected", Blue)
            },
        ];
        self.rows = vec![
            field(
                "Ring identity",
                ring.map_or(CHECK, |(_, r)| r.name.as_str()),
                Blue,
            ),
            composition,
            reserves,
            check("Hotspot identity"),
            field("Prospected composition", contents, Normal),
            check("Local hazards"),
        ];
        if let Some((b, _)) = ring {
            self.rows.push(field("Ring scan", stamp(b.scanned), Muted));
        }
        if !signals.is_empty() {
            self.rows.push(field(source, signals, Normal));
            if let Some((at, _)) = ring.and_then(|(_, r)| r.observation) {
                self.rows.push(field("Signal report", stamp(at), Muted));
            }
        }
        if let Some(p) = prospect {
            self.observed = p.ts;
            self.rows.push(field(
                "Prospect record",
                format!("{} · {}", known(&p.content), stamp(p.ts)),
                Muted,
            ));
        }
    }
    fn encounter(&mut self) {
        let l = &self.g.location;
        let region = if l.supercruise {
            "Supercruise"
        } else {
            "Normal space"
        };
        self.subject = format!("{} · {region}", l.system);
        self.status = "Local context";
        let legal = self
            .telemetry
            .and_then(|s| s.legal_state.as_deref())
            .filter(|s| !s.is_empty());
        let site = self.scan.and_then(|s| {
            s.signals
                .iter()
                .find(|r| r.ts >= l.last_arrival && l.body.as_deref() == Some(&r.name))
        });
        let status = legal.map_or_else(
            || check("Legal status"),
            |value| field("Legal status", value, Normal),
        );
        self.summary = vec![
            field("Local authority", "Not observed", Muted),
            unknown("Target identity"),
            field("Signal / site", site.map_or(CHECK, |r| &r.name), Muted),
            status.clone(),
        ];
        self.rows = vec![
            field("Current region", region, Blue),
            field("Encounter / signal", site.map_or(CHECK, |r| &r.name), Muted),
            field("Local authority presence", "Not observed", Muted),
            unknown("Target identity"),
            field("Legal context", status.value, status.tone),
            check("Nearby station access"),
        ];
        if l.info.updated >= l.last_arrival
            && let Some(f) = &l.info.controlling_faction
        {
            self.rows.push(field("Controlling faction", f, Normal));
        }
        if let Some(st) = self.telemetry {
            self.observed = st.timestamp;
            self.rows
                .push(field("Status observation", stamp(st.timestamp), Muted));
        }
    }
}

impl View<'_> {
    fn status_tone(&self, c: Colors) -> Color32 {
        if !self.visible() || self.replay || self.g.location.hyperspace || self.scan_warning.is_some() {
            c.warn
        } else if self.station.is_some() {
            c.green
        } else {
            c.blue
        }
    }
    fn tag(&self, ui: &Ui, c: Colors, edge: f32, y: f32) -> f32 {
        let tone = self.status_tone(c);
        // The footer can disappear on short cards. Never present replay as live.
        let combined;
        let label = if let Some(warning) = self.scan_warning {
            if self.replay || self.g.location.hyperspace {
                let scope = if self.replay { "Replay" } else { "Transit" };
                combined = format!("{scope} · {warning}");
                combined.as_str()
            } else {
                warning
            }
        } else if self.visible() && self.replay {
            "Replay"
        } else if self.visible() && self.g.location.hyperspace {
            "Transit"
        } else {
            self.status
        };
        let w = widgets::line_width(ui, label, bold(10.)) + 12.;
        let rect = Rect::from_min_size(pos2(edge - w, y - 8.), vec2(w, 16.));
        ui.painter().rect(
            rect,
            4.,
            tone.gamma_multiply(0.10),
            Stroke::new(1., tone.gamma_multiply(0.45)),
            egui::StrokeKind::Inside,
        );
        tracked(
            ui,
            rect.left_center() + vec2(6., 0.),
            label,
            bold(10.),
            0.,
            tone,
        );
        w
    }
    pub(in crate::pages::dashboard) fn card(&self, ui: &mut Ui, r: Rect, c: Colors) -> bool {
        let h = r.height();
        let small = h < 148.;
        let pad = if small { 7. } else { 10. };
        let width = r.width() - pad * 2.;
        let x = r.left() + pad;
        let edge = r.right() - pad;
        let head = if small { 22. } else { 29. };
        let name = format!(
            "{} · {} · {} · {} · {} · {} · Environment details",
            self.spec.title,
            self.subject,
            self.status,
            self.scope(),
            self.summary
                .iter()
                .map(|f| format!("{} {}", f.key, f.value))
                .collect::<Vec<_>>()
                .join(" · "),
            self.spec.note
        );
        let res = ui
            .interact(r, ui.id().with("Environment"), egui::Sense::click())
            .on_hover_text(&name)
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        res.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &name));
        ui.painter().rect(
            r,
            6.,
            c.panel,
            Stroke::new(1., if res.hovered() { c.accent } else { c.border }),
            egui::StrokeKind::Inside,
        );
        focus(ui, &res, c);
        let mut tile = child(ui, r);
        tile.set_clip_rect(ui.clip_rect().intersect(r));
        let ui = &tile;
        let y = r.top() + head / 2.;
        icons::paint(ui, self.spec.icon, pos2(x + 8., y), 15., c.accent);
        let title = self.spec.title.to_uppercase();
        let font = if width < 240. {
            9.
        } else if small {
            10.
        } else {
            11.
        };
        let title_w = widgets::line_width(ui, &title, bold(font)) + title.len() as f32 * 0.36 + 25.;
        let label = if width - title_w >= widgets::line_width(ui, "Environment details", FontId::proportional(10.)) + 21. {
            "Environment details"
        } else {
            "Details"
        };
        let button_w = widgets::line_width(ui, label, FontId::proportional(10.)) + 21.;
        let has_button = width - title_w >= button_w;
        let mut opened = res.clicked();
        if has_button {
            let rect =
                Rect::from_center_size(pos2(edge - button_w / 2., y), vec2(button_w, head - 1.));
            let button = hit(
                ui,
                rect,
                "environment-details",
                "Environment details",
                None,
                true,
            );
            if button.hovered() {
                ui.painter().rect_filled(rect, 3., c.hover);
            }
            focus(ui, &button, c);
            tracked(
                ui,
                rect.left_center() + vec2(3., 0.),
                label,
                FontId::proportional(10.),
                0.,
                c.muted,
            );
            icons::paint(ui, "expand", pos2(edge - 7., y), 11., c.muted);
            opened |= button.clicked();
        }
        if title_w <= width {
            tracked(ui, pos2(x + 21., y), &title, bold(font), 0.35, c.text);
        } else {
            line_at(
                ui,
                pos2(x + 21., y),
                width - 21.,
                &title,
                bold(font),
                c.text,
            );
        }
        ui.painter()
            .hline(r.x_range(), r.top() + head, Stroke::new(1., c.border));
        let top = r.top() + head + if small { 11. } else { 15. };
        let tw = self.tag(ui, c, edge, top);
        let mut subject_width = (width - tw - 6.).max(1.);
        let font = bold(if small { 12. } else { 13. });
        let mut start = top + if small { 11. } else { 15. };
        let bottom = r.bottom() - 4.;
        // Spend spare height on long names without losing a row of readings.
        let room = bottom - start;
        let reserve = if room >= 94. && self.summary.len() > 4 {
            94.
        } else if room >= 50. {
            50.
        } else {
            23.
        };
        // Long replay/scan warnings must not squeeze the body name into a sliver.
        let stack = subject_width < 83. && room >= 32.
            && widgets::line_width(ui, &self.subject, font.clone()) > subject_width;
        let top = if stack {
            subject_width = width;
            start += 18.;
            top + 18.
        } else { top };
        if bottom - start >= reserve + 18. && widgets::line_width(ui, &self.subject, font.clone()) > subject_width {
            let mut job = egui::text::LayoutJob::simple(self.subject.clone(), font, c.text, subject_width);
            job.wrap.max_rows = 2;
            let name = ui.painter().layout_job(job);
            ui.painter().galley(pos2(x, top - 7.), name, c.text);
            start += 18.;
        } else {
            line_at(ui, pos2(x, top), subject_width, &self.subject, font, c.text);
        }
        let remaining = bottom - start;
        if remaining < 23. {
            // A short card can still expose a complete, scoped reading on one line.
            if remaining >= 14. && let Some(field) = self.summary.first() {
                let text = format!("{} · {}", field.key, field.value);
                let used = widgets::line_width(ui, &text, bold(11.)) + 10.;
                line_at(ui, pos2(x, start + 7.), width, &text, bold(11.), field.tone.color(c));
                if let Some(second) = self.summary.get(1) {
                    let pair = format!("{} · {}", second.key, second.value);
                    if used + widgets::line_width(ui, &pair, bold(11.)) <= width {
                        line_at(ui, pos2(x + used, start + 7.), width - used, &pair, bold(11.), second.tone.color(c));
                    }
                }
            }
            return opened;
        }
        let rows = if remaining >= 94. && self.summary.len() > 4 {
            3
        } else if remaining >= 48. && self.summary.len() > 2 {
            2
        } else {
            1
        };
        let show_source = remaining >= rows as f32 * 26. + 15.;
        let step = ((remaining - if show_source { 15. } else { 0. }) / rows as f32).clamp(23., 35.);
        let col = (width - 9.) / 2.;
        for (i, f) in self.summary.iter().take(rows * 2).enumerate() {
            let x = x + (i % 2) as f32 * (col + 9.);
            let y = start + (i / 2) as f32 * step;
            line_at(
                ui,
                pos2(x, y + 5.),
                col,
                &f.key.to_uppercase(),
                FontId::proportional(if col < 114. { 8.5 } else { 9. }),
                c.dim,
            );
            line_at(
                ui,
                pos2(x, y + step.min(30.) - 6.),
                col,
                &f.value,
                bold(if col < 114. || step < 28. { 11. } else { 12. }),
                f.tone.color(c),
            );
        }
        if show_source {
            let y = start + step * rows as f32 + 7.;
            let access = self.rows.iter().find(|f| f.key == "Access");
            let warning = self.summary.iter().any(|f| f.tone == Warn) || self.replay
                || access.is_some_and(|f| f.tone == Warn);
            ui.painter().circle_filled(
                pos2(x + 3., y),
                2.5,
                if warning { c.warn } else { c.green },
            );
            let text = access.map_or_else(
                || format!("{} · {}", self.scope(), self.spec.note),
                |f| format!("{} · {}", self.scope(), f.value),
            );
            line_at(
                ui,
                pos2(x + 11., y),
                width - 11.,
                &text,
                FontId::proportional(10.),
                c.muted,
            );
        }
        opened
    }
    fn summary_band(&self, ui: &mut Ui, l: LayoutSpec) {
        let c = l.0;
        let w = ui.available_width();
        let narrow = w < 600.;
        let right = if narrow { 0. } else { (w * 0.36).min(375.) };
        let width = w - right - 70.;
        let label = format!("{} · {}", self.spec.title, self.scope()).to_uppercase();
        let layout = |text: &str, font, color, w| ui.painter().layout(text.into(), font, color, w);
        let title = layout(&label, bold(9.), c.dim, width);
        let subject = layout(&self.subject, bold(18.), c.text, width);
        let lead = layout(self.spec.lead, FontId::proportional(11.), c.muted, width);
        let meta = layout(
            self.spec.note,
            FontId::proportional(11.),
            c.muted,
            if narrow { w } else { right },
        );
        let main = title.size().y + subject.size().y + lead.size().y + 5.;
        let height = main.max(51.);
        let info = meta.size().y + 21.;
        let (_, r) = ui.allocate_space(vec2(
            w,
            if narrow {
                height + info + 6.
            } else {
                height.max(info)
            },
        ));
        describe(
            ui,
            r,
            &format!(
                "{label} · {} · {} · {} · {}",
                self.subject, self.spec.lead, self.status, self.spec.note
            ),
        );
        let center = pos2(r.left() + 25., r.top() + height / 2.);
        ui.painter().rect(
            Rect::from_center_size(center, Vec2::splat(50.)),
            6.,
            c.selected,
            Stroke::new(1., c.accent.gamma_multiply(0.45)),
            egui::StrokeKind::Inside,
        );
        icons::paint(ui, self.spec.icon, center, 28., c.accent);
        let mut at = r.left_top() + vec2(64., (height - main) / 2.);
        for g in [title, subject, lead] {
            let dy = g.size().y + 2.;
            ui.painter().galley(at, g, c.text);
            at.y += dy;
        }
        let y = r.top()
            + if narrow {
                height + 5.
            } else {
                (height - info).max(0.) / 2.
            };
        self.tag(ui, c, r.right(), y + 8.);
        ui.painter()
            .galley(pos2(r.right() - meta.size().x, y + 21.), meta, c.muted);
        ui.add_space(12.);
        l.rule(ui);
        ui.add_space(12.);
    }
    fn local_rows(&self, ui: &mut Ui, l: LayoutSpec) {
        let c = l.0;
        for (i, row) in self.rows.iter().enumerate() {
            if i > 0 {
                l.rule(ui);
            }
            let w = ui.available_width();
            let key =
                ui.painter()
                    .layout(row.key.into(), FontId::proportional(12.), c.muted, w * 0.47);
            let value = ui.painter().layout(
                row.value.clone(),
                bold(12.),
                row.tone.color(c),
                w - key.size().x - 12.,
            );
            let h = key.size().y.max(value.size().y) + 16.;
            let (_, r) = ui.allocate_space(vec2(w, h));
            describe(ui, r, &format!("{} · {}", row.key, row.value));
            ui.painter()
                .galley(r.left_center() - vec2(0., key.size().y / 2.), key, c.muted);
            ui.painter().galley(
                r.right_center() - vec2(value.size().x, value.size().y / 2.),
                value,
                c.text,
            );
        }
    }
    pub(super) fn workspace(&self) -> Page {
        if self.mode == Redemption {
            Page::Exobiology
        } else {
            self.mode.page()
        }
    }
    fn location_records(&self, ui: &mut Ui, c: Colors, media: &Catalogue) {
        let g = self.g;
        let l = &g.location;
        if let Some(t) = &l.fsd_target {
            note(
                ui,
                c,
                format!(
                    "Recorded FSD target · {} · {}{}",
                    t.name,
                    known(&t.star_class),
                    t.remaining_jumps
                        .map_or(String::new(), |n| format!(" · {n} jumps left"))
                ),
            );
        }
        let route = route::journal(g);
        if let Some(end) = route.last() {
            note(
                ui,
                c,
                format!(
                    "Recorded route · {} jumps to {}",
                    route.len(),
                    end.star_system
                ),
            );
        }
        if let Some(pos) = l.star_pos {
            let d = nexus_model::location::distance(pos, [0.; 3]);
            if d.is_finite() {
                note(ui, c, format!("From Sol · {d:.1} ly"));
            }
        }
        if let Some(name) = l.body.as_deref().filter(|_| !l.hyperspace) {
            note(ui, c, format!("Recorded body · {name}"));
        }
        if let Some(st) = self.station
            && let Some(texture) = media.image(Subject::StationClass, &st.station_type)
        {
            media_tile(ui, texture, 62., "Representative station class");
        }
        if let Some(s) = self.scan {
            let candidate = self.body.or_else(|| {
                s.bodies
                    .values()
                    .filter(|b| b.has_scan && b.planet_class.is_some())
                    .max_by_key(|b| (b.mapped, b.value.mapped))
            });
            if let Some(b) = candidate
                && let Some(class) = &b.planet_class
            {
                note(
                    ui,
                    c,
                    format!(
                        "Catalog · {} · {}{}",
                        b.name,
                        class,
                        if b.mapped { " · Mapped" } else { "" }
                    ),
                );
                if let Some(texture) = media.image(Subject::BodyClass, class) {
                    media_tile(ui, texture, 62., "Representative body class");
                }
            }
            system_readings(ui, Some(s));
            let (total, gain) = mapping_estimate(s);
            note(
                ui,
                c,
                format!(
                    "Estimated mapped total {} · potential increase {}",
                    credits(total),
                    credits(gain)
                ),
            );
        }
    }
}
pub(in crate::pages::dashboard) struct Panel<'v, 'a> {
    pub(in crate::pages::dashboard) view: &'v View<'a>,
    pub(in crate::pages::dashboard) system: &'v system::View<'a>,
    pub(in crate::pages::dashboard) selection: &'v mut system::Selection,
    pub(in crate::pages::dashboard) media: &'v Catalogue,
}
impl Panel<'_, '_> {
    pub(super) fn inspect(
        self,
        ui: &mut Ui,
        l: LayoutSpec,
        next: &mut Section,
        dest: &mut Option<Action>,
        footer: bool,
    ) {
        let v = self.view;
        let c = l.0;
        v.summary_band(ui, l);
        system::grid(ui, 2, |ui, i| {
            if i == 0 {
                l.group(ui, "Local environmental records", |ui| v.local_rows(ui, l));
            } else {
                l.group(ui, "Relevance to the current activity", |ui| {
                    let location = if v.visible() {
                        v.g.location.system.clone()
                    } else {
                        CHECK.into()
                    };
                    let situation = if v.visible() {
                        self.system.situation()
                    } else {
                        CHECK.into()
                    };
                    l.facts(
                        ui,
                        &[
                            ("Situation", situation),
                            ("Activity", v.mode.label().into()),
                            ("Location", location),
                            ("Scope", v.scope().into()),
                        ],
                    );
                    ui.add_space(8.);
                    note(ui, c, v.spec.next);
                    ui.add_space(10.);
                    if v.visible() {
                        ui.spacing_mut().item_spacing = vec2(7., 6.);
                        ui.horizontal_wrapped(|ui| {
                            if action(ui, c, "Full system overview ↗") {
                                self.selection
                                    .open_record(self.system, 0, v.body.map(|b| b.id));
                                *next = Section::System;
                            }
                            if action(ui, c, "Activity intelligence ↗") {
                                *next = Section::Current;
                            }
                        });
                        ui.horizontal_wrapped(|ui| {
                            for (label, tab) in [
                                ("Stars & bodies", 1),
                                ("Factions & conflicts", 3),
                                ("Signals", 4),
                            ] {
                                if action(ui, c, label) {
                                    self.selection.open_record(
                                        self.system,
                                        tab,
                                        v.body.map(|b| b.id),
                                    );
                                    *next = Section::System;
                                }
                            }
                        });
                    }
                });
            }
        });
        ui.add_space(10.);
        l.group(ui, "Evidence & limits", |ui| {
            note(ui, c, v.spec.source);
            ui.add_space(6.);
            note(
                ui,
                c,
                format!(
                    "{} · {} · {}. Missing records do not establish absence. No provider lookup or game command.",
                    v.scope(),
                    if v.visible() { "Observation" } else { "Last arrival" },
                    stamp(v.observed)
                ),
            );
            if v.visible() {
                ui.add_space(6.);
                ui.push_id(v.identity, |ui| {
                    ui.collapsing("Location & survey records", |ui| v.location_records(ui, c, self.media));
                });
            }
        });
        if !footer {
            ui.add_space(10.);
            ui.spacing_mut().item_spacing = vec2(7., 6.);
            ui.horizontal_wrapped(|ui| links(ui, c, v.workspace(), dest));
        }
    }
}

pub(super) fn links(ui: &mut Ui, c: Colors, primary: Page, dest: &mut Option<Action>) {
    if action(ui, c, &format!("Open {} workspace →", primary.label())) {
        *dest = Some(Action::Open(primary));
    }
    for page in [
        Page::Exploration,
        Page::Exobiology,
        Page::Bgs,
        Page::Market,
        Page::Navigation,
    ] {
        if page != primary && link(ui, page.label()).clicked() {
            *dest = Some(Action::Open(page));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interaction::Screen;
    use nexus_journal::{
        companion::{MarketFile, StatusDestination},
        events::LandingPads,
    };
    use nexus_model::{
        exploration::RingInfo,
        mining::{MiningSession, ProspectResult},
    };
    use std::sync::Arc;
    fn game() -> GameState {
        let mut g = GameState::default();
        g.session.start = Timestamp(10);
        g.location.last_arrival = Timestamp(12);
        g.journal_arrival_in_session = true;
        g.location.system_address = 17;
        g.location.system = "Fixture".into();
        g.location.body = Some("Fixture 2 A".into());
        g.location.body_id = Some(2);
        g.exploration.current = Some(17);
        let s = g.exploration.system_mut(17, "Fixture", Timestamp(12));
        s.body_mut(1, "Fixture 1");
        let b = s.body_mut(2, "Fixture 2 A");
        b.has_scan = true;
        b.planet_class = Some("Rocky body".into());
        b.gravity_ms2 = Some(3.2);
        b.temperature_k = Some(205.);
        b.scanned = Timestamp(13);
        b.distance_ls = 212.;
        g
    }
    fn view(g: &GameState, mode: Activity) -> View<'_> {
        View::new(
            g,
            &system::View::new(g, true, false, false),
            mode,
            true,
            false,
            &Source::Offline,
        )
    }
    #[test]
    fn compact_planet_qualifies_prior_and_undated_scans() {
        let mut g = game();
        let mut screen = Screen::new(230., 82.);
        for (ts, replay, expected) in [(8, false, "Earlier scan"), (8, true, "Replay · Earlier scan"),
            (0, false, "Scan age unknown"), (0, true, "Replay · Scan age unknown")] {
            g.exploration.system_mut(17, "Fixture", Timestamp(12))
                .body_mut(2, "Fixture 2 A").scanned = Timestamp(ts);
            let v = View::new(&g, &system::View::new(&g, true, false, false),
                Survey, true, replay, &Source::Offline);
            screen.settle(|ui| {
                let c = Colors::new(egui::Theme::Light, Default::default(), false);
                assert_eq!(v.status_tone(c), c.warn);
                v.card(ui, ui.available_rect_before_wrap(), c);
            });
            screen.whole(expected);
        }
    }

    #[test]
    fn compact_scan_warning_leaves_room_for_subject_and_reading() {
        let g = game();
        let mut v = view(&g, Survey);
        v.scan_warning = Some("Scan age unknown");
        v.replay = true;
        v.subject = "Body Fixture 2 A".into();
        for theme in [egui::Theme::Light, egui::Theme::Dark] {
            let mut screen = Screen::new(208., 136.);
            screen.settle(|ui| {
                v.card(ui, ui.available_rect_before_wrap(), Colors::new(theme, Default::default(), false));
            });
            let subject = screen.rect(&v.subject);
            assert!(subject.top() > screen.rect("Replay · Scan age unknown").bottom());
            assert!(subject.bottom() < screen.rect(&v.summary[0].key.to_uppercase()).top());
        }
    }

    #[test]
    fn m1_replay_scope_survives_short_light_tiles() {
        let g = game();
        let v = View::new(&g, &system::View::new(&g, true, false, false),
            Survey, true, true, &Source::Offline);
        let mut screen = Screen::new(230., 82.);
        for (accent, _) in crate::theme::Accent::OPTIONS {
            crate::theme::apply(&screen.ctx, crate::theme::Appearance {
                theme: egui::ThemePreference::Light, accent, ..Default::default()
            });
            screen.settle(|ui| {
                let _palette = crate::theme::for_draw(ui.ctx().theme(), accent);
                let c = crate::theme::workspace_colors();
                assert_eq!(c.panel, Color32::WHITE);
                v.card(ui, ui.available_rect_before_wrap(), c);
            });
            screen.whole("Replay");
        }
    }

    #[test]
    fn narrow_environment_wraps_subject_above_readings() {
        let g = game();
        let mut v = view(&g, Survey);
        v.subject = "Survey sector AB-C 12 planet A 4".into();
        let mut screen = Screen::new(230., 195.);
        screen.settle(|ui| {
            let c = Colors::new(ui.ctx().theme(), Default::default(), false);
            v.card(ui, ui.available_rect_before_wrap(), c);
        });
        let name = screen.rect(&v.subject);
        assert!(name.height() > 18.);
        assert!(name.bottom() < screen.rect(&v.summary[0].key.to_uppercase()).top());
    }

    #[test]
    fn m1_short_environment_retains_first_scoped_reading() {
        let mut g = game();
        assert!(view(&g, Trade).summary.is_empty());
        g.location.docked = true;
        let mut station = StationInfo::default();
        station.name = "Port".into();
        station.system = "Fixture".into();
        station.system_address = 17;
        station.market_id = 42;
        g.location.station = Some(station);
        let v = view(&g, Trade);
        let mut screen = Screen::new(330., 69.);
        screen.settle(|ui| {
            let c = Colors::new(ui.ctx().theme(), Default::default(), false);
            v.card(ui, ui.available_rect_before_wrap(), c);
        });
        let first = &v.summary[0];
        screen.whole(&format!("{} · {}", first.key, first.value));
        screen.size.x = 440.;
        screen.settle(|ui| {
            let c = Colors::new(ui.ctx().theme(), Default::default(), false);
            v.card(ui, ui.available_rect_before_wrap(), c);
        });
        screen.whole(&format!("Destination pad · {}", v.summary[1].value));
    }

    fn status(st: Status) -> Source {
        Source::Reading {
            received: st.timestamp,
            data: Arc::new(st),
            retained: None,
            process: Some(true),
        }
    }
    #[test]
    fn facility_identity_market_and_services() {
        let mut g = game();
        let l = &mut g.location;
        l.docked = true;
        let mut s = StationInfo::default();
        s.name = "Port".into();
        s.system = "Fixture".into();
        s.system_address = 17;
        s.market_id = 42;
        s.services = vec![
            "refuel".into(),
            "repair".into(),
            "exploration".into(),
            "Other service".into(),
        ];
        s.pads = Some(LandingPads {
            large: 2,
            ..Default::default()
        });
        l.station = Some(s);
        g.market = Some(Arc::new(MarketFile {
            star_system: "Fixture".into(),
            station_name: "Port".into(),
            market_id: 42,
            timestamp: Timestamp(14),
            ..Default::default()
        }));
        let docked = view(&g, Docked);
        assert_eq!(docked.summary[0].tone, Good);
        assert!(
            docked
                .rows
                .iter()
                .any(|f| f.value.contains("Other service"))
        );
        assert!(docked.rows.iter().any(|f| f.value.contains("L 2 · M ?")));
        let redeem = view(&g, Redemption);
        assert_eq!(redeem.summary[0].tone, Warn);
        assert_eq!(redeem.summary[1].tone, Good);
        let trade = view(&g, Trade);
        assert_eq!(trade.summary[0].value, "File matched");
        assert_eq!(trade.summary[1].tone, Warn);
        let file = Arc::make_mut(g.market.as_mut().unwrap());
        file.timestamp = Timestamp(9);
        assert_eq!(view(&g, Trade).summary[0].tone, Warn);
        let file = Arc::make_mut(g.market.as_mut().unwrap());
        file.timestamp = Timestamp(13);
        file.station_name = "Other".into();
        assert_eq!(view(&g, Trade).summary[0].tone, Warn);
        g.location.station.as_mut().unwrap().system_address = 18;
        assert!(!view(&g, Docked).visible());
        g.location.station.as_mut().unwrap().system_address = 17;
        g.location.docked = false;
        assert!(!view(&g, Docked).visible());
    }
    #[test]
    fn scope_beats_danger_and_old_body_records() {
        let mut g = game();
        let source = status(Status {
            timestamp: Timestamp(15),
            legal_state: Some("Clean".into()),
            ..Default::default()
        });
        let combat = |g: &GameState, live, replay| {
            let sys = system::View::new(g, live, replay, false);
            let v = View::new(g, &sys, Combat, live, replay, &source);
            (
                v.visible(),
                v.scope(),
                v.rows.iter().any(|r| r.value == "Clean"),
            )
        };
        assert_eq!(combat(&g, true, false), (true, "Local journal", true));
        assert_eq!(combat(&g, false, false), (false, "Retained only", false));
        assert_eq!(combat(&g, false, true), (true, "Replay", true));
        g.game_closed = true;
        assert!(!combat(&g, true, false).0);
        g.game_closed = false;
        g.location.last_arrival = Timestamp(16);
        assert!(!combat(&g, true, false).0);
        g.location.body = Some("Other".into());
        assert!(view(&g, Sampling).body.is_none());
        g.location.body = Some("Fixture 2 A".into());
        g.location.system_address = 99;
        assert!(view(&g, Survey).body.is_none());
        g.location.system_address = 0;
        assert!(!view(&g, Travel).visible());
    }
    #[test]
    fn ambiguous_surface_labels_require_a_body_id() {
        let mut g = game();
        g.location.body_id = None;
        g.location.body = Some("Duplicate".into());
        let scan = g.exploration.system_mut(17, "Fixture", Timestamp(10));
        scan.body_mut(61, "Duplicate");
        scan.body_mut(62, "Duplicate");
        assert!(matched_body(&g, matching_scan(&g), true).is_none());
        g.location.body_id = Some(62);
        assert_eq!(matched_body(&g, matching_scan(&g), true).unwrap().id, 62);
    }

    #[test]
    fn scoped_scan_surface_and_flight() {
        let mut g = game();
        let v = view(&g, Survey);
        assert_eq!(v.summary[0].value, "Rocky body");
        assert_eq!(v.summary[2].value, "0.33 g");
        let st = Status {
            timestamp: Timestamp(15),
            body_name: g.location.body.clone(),
            latitude: Some(0.),
            longitude: Some(32.),
            destination: Some(StatusDestination {
                system: 17,
                body: 2,
                name: "Fixture 2 A".into(),
                ..Default::default()
            }),
            ..Default::default()
        };
        let source = status(st.clone());
        let sys = system::View::new(&g, true, false, false);
        let sample = View::new(&g, &sys, Sampling, true, false, &source);
        assert!(sample.coordinates().value.starts_with("Status"));
        assert_eq!(sample.summary[5].key, "Status coordinates");
        assert_eq!(sample.summary[5].value, "0.0000° · 32.0000°");
        assert_eq!(sample.summary[4].value, UNKNOWN_VALUE);
        let travel = View::new(&g, &sys, Travel, true, false, &source);
        assert_eq!(travel.summary[2].value, "212.0 ls");
        let mut other = st;
        other.body_name = Some("Other".into());
        other.destination.as_mut().unwrap().system = 99;
        let unrelated = status(other);
        assert_eq!(
            View::new(&g, &sys, Travel, true, false, &unrelated).summary[2].value,
            UNKNOWN_VALUE
        );
        assert_eq!(
            View::new(&g, &sys, Sampling, true, false, &unrelated)
                .coordinates()
                .value,
            UNKNOWN_VALUE
        );
        g.location.hyperspace = true;
        let v = view(&g, Travel);
        assert!(v.scan.is_none() && v.body.is_none());
    }
    #[test]
    fn mining_requires_same_site_and_visit() {
        let mut g = game();
        g.location.body = Some("Fixture 2 A Ring".into());
        let b = g
            .exploration
            .system_mut(17, "Fixture", Timestamp(12))
            .body_mut(2, "Fixture 2 A");
        b.reserve_level = Some("PristineResources".into());
        b.rings.push(RingInfo {
            name: "Fixture 2 A Ring".into(),
            class: "eRingClass_MetalRich".into(),
            signals: vec![("Platinum".into(), 1)],
            ..Default::default()
        });
        g.mining.session = Some(MiningSession {
            system: "Fixture".into(),
            body: g.location.body.clone(),
            start: Timestamp(14),
            last_activity: Timestamp(15),
            prospects: vec![ProspectResult {
                ts: Timestamp(15),
                materials: vec![("Platinum".into(), 21.)],
                ..Default::default()
            }],
            ..Default::default()
        });
        let v = view(&g, Mining);
        assert_eq!(v.summary[0].value, "Metal Rich");
        assert_eq!(v.summary[1].value, "Pristine");
        assert!(v.rows.iter().any(|f| f.value == "Platinum 21.0%"));
        g.location.body = Some("Other ring".into());
        assert!(!view(&g, Mining).visible());
        g.location.body = Some("Fixture 2 A Ring".into());
        g.location.last_arrival = Timestamp(16);
        assert!(!view(&g, Mining).visible());
    }
    #[test]
    fn environment_record_actions_and_expansion() {
        let g = game();
        let sys = system::View::new(&g, true, false, true);
        let v = view(&g, Survey);
        let mut screen = Screen::new(1440., 1020.);
        let media = Catalogue::load(&screen.ctx);
        let services = Connections::default();
        let records = Records {
            gs: Some(&g),
            hidden_depots: &[],
            objective: None,
            mission: None,
            live: true,
            status: "",
            observed: false,
            services: &services,
            watch: Some(("No current alert", Color32::GRAY)),
            activity: None,
        };
        let mut expanded = false;
        let mut state = system::Selection::default();
        let wide = std::cell::Cell::new(false);
        let opened = std::cell::Cell::new(None);
        let nav = std::cell::Cell::new(None);
        let closed = std::cell::Cell::new(false);
        let mut draw = |ui: &mut Ui| {
            let mut next = Section::Environment;
            let mut dest = None;
            let close = records.show(
                ui.ctx(),
                &mut next,
                &mut expanded,
                &mut dest,
                None,
                None,
                Some(Panel {
                    view: &v,
                    system: &sys,
                    selection: &mut state,
                    media: &media,
                }),
                None,
            );
            if close {
                closed.set(true)
            }
            if next != Section::Environment {
                opened.set(Some((next, state.tab)))
            }
            if let Some(Action::Open(p)) = dest {
                nav.set(Some(p))
            }
            wide.set(expanded);
        };
        screen.settle(&mut draw);
        let y = screen.rect("Contextual environment").center().y + 10.;
        screen.click_at(pos2(720. + 599. - 69., y), &mut draw);
        assert!(wide.get());
        let y = screen.rect("Contextual environment").center().y + 10.;
        screen.click_at(pos2(720. + 695. - 69., y), &mut draw);
        assert!(!wide.get());
        for (label, tab) in [
            ("Full system overview", 0),
            ("Stars & bodies", 1),
            ("Factions & conflicts", 3),
            ("Signals", 4),
        ] {
            screen.click(label, &mut draw);
            assert!(opened.take() == Some((Section::System, tab)), "{label}");
        }
        screen.click("Activity intelligence", &mut draw);
        assert!(opened.take().is_some_and(|a| a.0 == Section::Current));
        screen.click("Open Exploration workspace", &mut draw);
        assert!(nav.take() == Some(Page::Exploration));
        for page in [Page::Market, Page::Navigation] {
            screen.click(page.label(), &mut draw);
            assert!(nav.take() == Some(page));
        }
        screen.click("Close", &mut draw);
        assert!(closed.get());
    }
}
