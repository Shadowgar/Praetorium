//! Presentation only. Snapshot the visible evidence so live refreshes cannot retarget inspection.
use super::*;
use crate::objectives::opportunities::Opportunity;
use facts::Activity::{self, *};

pub(in crate::pages::dashboard) fn action(mode: Activity) -> &'static str {
    match mode {
        Docked => "Inspect comparison",
        Travel => "Inspect arrival plan",
        Survey => "Inspect survey",
        Sampling => "Inspect biology",
        Trade => "Inspect sell plan",
        Mining => "Inspect mining",
        Combat => "Inspect evidence",
        Redemption => "Inspect settlement",
        Degraded => "Inspect connections",
    }
}

pub(in crate::pages::dashboard) fn glyph(mode: Activity) -> &'static str {
    match mode {
        Docked => icon::CHART_LINE_UP,
        Travel => icon::PATH,
        Survey => icon::GLOBE,
        Sampling => icon::LEAF,
        Trade => icon::CUBE,
        Mining => icon::HAMMER,
        Combat => icon::SHIELD,
        Redemption => icon::WALLET,
        Degraded => icon::BROADCAST,
    }
}

pub(in crate::pages::dashboard) fn card_frame(
    ui: &mut Ui,
    rect: Rect,
    c: Colors,
    mode: Activity,
    title: &str,
    pinned: bool,
) -> (Ui, bool, bool) {
    let response = ui
        .interact(rect, ui.id().with("dashboard-activity"), egui::Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, true, format!("{title} details"))
    });
    let edge = if response.has_focus() {
        c.focus
    } else if response.hovered() {
        c.accent
    } else {
        c.border
    };
    let mut open = response.clicked();
    let mut pin = false;
    ui.painter().rect(
        rect,
        6,
        c.panel,
        Stroke::new(1., edge),
        egui::StrokeKind::Inside,
    );
    let mut body = child(ui, rect.shrink2(vec2(11., 1.)));
    let (_, strip) = body.allocate_space(vec2(body.available_width(), 29.));
    body.painter().hline(
        rect.x_range().shrink(1.),
        strip.bottom(),
        Stroke::new(1., c.rule),
    );
    body.painter().text(
        strip.left_center(),
        egui::Align2::LEFT_CENTER,
        glyph(mode),
        display(16.),
        c.accent,
    );
    system::line_at(
        &body,
        strip.left_center() + vec2(22., 0.),
        strip.width() - 151.,
        title,
        bold(12.),
        c.text,
    );
    let mut bar = child(ui, strip.shrink2(vec2(0., 4.)));
    bar.with_layout(Layout::right_to_left(Align::Center), |ui| {
        ui.spacing_mut().interact_size.y = 20.;
        ui.spacing_mut().button_padding = vec2(6., 2.);
        ui.visuals_mut().widgets.inactive.corner_radius = egui::CornerRadius::same(3);
        open |= ui
            .add(
                egui::Button::new(RichText::new("Full view ↗").size(11.).color(c.muted))
                    .frame(false),
            )
            .clicked();
        pin = ui
            .button(RichText::new(if pinned { "Unpin" } else { "Pin" }).size(11.))
            .clicked();
    });
    body.add_space(6.);
    (body, open, pin)
}

fn heading(mode: Activity) -> &'static str {
    match mode {
        Docked => "Income opportunities",
        Travel => "Arrival checklist",
        Survey => "FSS coverage",
        Sampling => "Genetic collection",
        Trade => "Demand vs cargo",
        Mining => "Cargo composition",
        Combat => "Encounter evidence",
        Redemption => "Held data & receipts",
        Degraded => "Research coverage",
    }
}

fn limit(mode: Activity) -> &'static str {
    match mode {
        Docked => {
            "Compare supported rates in Objectives. Missing costs or time leave net income unverified."
        }
        Travel => "A planned stop does not verify arrival. Check the journal before continuing.",
        Survey => "Mapping gains are estimates. Check body details and coverage in Exploration.",
        Sampling => "Signal counts do not confirm species, sampling or first footfall.",
        Trade => "Recorded demand can change. Price alone does not establish net proceeds.",
        Mining => "Refined quantities can differ from cargo still on board.",
        Combat => "Encounter events do not establish contract progress or current safety.",
        Redemption => "Held estimates, sale receipts and mission attribution are separate records.",
        Degraded => "Check the journal folder in Settings and permissions in Accounts & sync.",
    }
}

pub(in crate::pages::dashboard) fn title(mode: Activity, width: f32) -> &'static str {
    if width < 325. {
        return mode.title();
    }
    match mode {
        Docked => "OPPORTUNITY COMPARISON",
        Survey => "SURVEY PRIORITIES",
        Sampling => "BIOLOGICAL COLLECTION",
        Trade => "CARGO & MARKET DECISION",
        Mining => "MINING OPERATIONS",
        Redemption => "REDEMPTION & SETTLEMENT",
        Travel => "ARRIVAL INTELLIGENCE",
        Combat => "COMBAT STATUS",
        Degraded => "RESEARCH COVERAGE",
    }
}

fn track(ui: &mut Ui, c: Colors, parts: &[(f32, Color32)], height: f32) {
    let (_, r) = ui.allocate_space(vec2(ui.available_width(), height));
    ui.painter().rect_filled(r, 3, c.divider);
    let mut x = r.left();
    for &(fraction, tone) in parts {
        let end = (x + fraction * r.width()).clamp(x, r.right());
        if end > x {
            ui.painter().rect_filled(
                Rect::from_min_max(pos2(x, r.top()), pos2(end, r.bottom())),
                2,
                tone,
            );
        }
        x = end;
    }
}

fn palette(c: Colors, i: usize) -> Color32 {
    [c.accent, c.blue, c.green, c.muted][i % 4]
}

fn samples(ui: &Ui, c: Colors, r: Rect, stage: usize) {
    for i in 0..3 {
        let center = r.right_center() - vec2(14. + (2 - i) as f32 * 29., 0.);
        let done = i < stage;
        let tone = if done {
            c.green
        } else if i == stage && stage > 0 {
            c.accent
        } else {
            c.muted
        };
        ui.painter().circle(
            center,
            10.,
            if done {
                tone.gamma_multiply(0.16)
            } else {
                c.secondary
            },
            Stroke::new(1., tone),
        );
        ui.painter().text(
            center,
            egui::Align2::CENTER_CENTER,
            if done {
                "✓".into()
            } else {
                (i + 1).to_string()
            },
            bold(12.),
            tone,
        );
    }
}

fn planet(ui: &Ui, c: Colors, r: Rect) {
    let center = r.left_center() + vec2(13., 0.);
    ui.painter().circle_filled(center, 12., c.rule);
    for i in 0..10 {
        let f = i as f32 / 10.;
        ui.painter().circle_filled(
            center - vec2(4., 4.) * f,
            11. - 7. * f,
            c.muted.gamma_multiply(0.23),
        );
    }
    ui.painter()
        .circle_stroke(center, 12., Stroke::new(1., c.muted));
}

#[derive(Clone, Default)]
enum Graphic {
    #[default]
    Plain,
    Planet,
    Step(usize),
    Samples(usize),
    UnknownSamples,
    Bar(f32, Option<f32>),
    Swatch(usize),
}
#[derive(Clone, Default)]
struct Item {
    name: String,
    sub: String,
    value: String,
    state: String,
    evidence: String,
    graphic: Graphic,
    key: Option<String>,
    workspace: Option<Page>,
    review: Option<crate::objectives::opportunities::ReviewTarget>,
    origin: Option<Id>,
    buyer: Option<Id>,
    body: Option<(u64, u32)>,
    market: Option<(u64, String)>,
    resource: Option<String>,
    sample: Option<crate::pages::exobio::SampleReview>,
    sale: Option<(nexus_journal::Timestamp, i64)>,
    bond: Option<bool>,
    ambiguous: bool,
    caution: bool,
}
impl Item {
    fn new(
        name: impl Into<String>,
        sub: impl Into<String>,
        value: impl Into<String>,
        state: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            sub: sub.into(),
            value: value.into(),
            state: state.into(),
            ..Default::default()
        }
    }
    fn origin(mut self, source: impl egui::AsId) -> Self {
        self.origin = Some(Id::new(source));
        self
    }
    fn sample(mut self, selection: crate::pages::exobio::SampleReview) -> Self {
        self.sample = Some(selection);
        self
    }
    fn resource(mut self, symbol: &str) -> Self {
        self.resource = (!symbol.trim().is_empty()).then(|| symbol.to_owned());
        self
    }
    fn body(mut self, system: u64, body: u32) -> Self {
        self.body = (system != 0).then_some((system, body));
        self
    }
    fn workspace(mut self, page: Page) -> Self {
        self.workspace = Some(page);
        self
    }
    fn graphic(mut self, g: Graphic) -> Self {
        self.graphic = g;
        self
    }
    fn evidence(mut self, e: impl Into<String>) -> Self {
        self.evidence = e.into();
        self
    }
    fn caution(mut self) -> Self {
        self.caution = true;
        self
    }
}
#[derive(Clone)]
pub(in crate::pages::dashboard) struct Instrument {
    pub(in crate::pages::dashboard) mode: Activity,
    pub(in crate::pages::dashboard) identity: Id,
    summary: String,
    source: String,
    context: String,
    aside: String,
    scope: String,
    items: Vec<Item>,
    records: Vec<String>,
    segments: Vec<(f32, usize, String)>,
    axis: Option<(String, String)>,
    receipt: bool,
    demand_scale: f32,
    note: String,
}
type Evaluation = (String, String, String);
impl Instrument {
    pub(in crate::pages::dashboard) fn priority(mut self, commitment: Option<&str>) -> Self {
        if let Some(text) = commitment {
            if self.records.first().is_none_or(|r| r != text) { self.records.insert(0, text.into()); }
            if self.mode == Docked {
                self.summary = "Objective priority".into();
                self.source = "Mission journal".into();
                self.aside.clear();
                self.note.clear();
                self.items.retain(|item| item.name != text);
                self.items.insert(0, Item::new("Next action", text, "", "Review in Objectives"));
            } else if !matches!(self.mode, Combat | Degraded) {
                self.note = format!("{text} {}", self.note);
            }
        }
        self
    }

    pub(in crate::pages::dashboard) fn comparison(mut self, plan: Option<&crate::objectives::plan::PlanProposal>, buyers: &[crate::finder::Buyer]) -> Self {
        if self.mode == Docked && let Some(mission) = plan.and_then(|p| p.mission.as_ref()) {
            // Ranked offers can also have an evaluation that changes independently.
            let evaluations = mission.candidate_records();
            for item in &mut self.items {
                if let Some(key) = &item.key {
                    let mut matches = evaluations.iter().filter(|record| &record.0 == key);
                    let evaluation = matches.next();
                    item.ambiguous |= matches.next().is_some();
                    item.origin = Some(Id::new((item.origin, evaluation)));
                }
                if let Some(title) = item.key.as_deref().and_then(|id| mission.cargo_title(id)) {
                    item.name = title;
                }
            }
            let rates: Vec<_> = self.items.iter().map(|item| mission.hourly(item.key.as_deref()?)).collect();
            if let Some(&(basis, _)) = rates.iter().flatten().next() {
                let comparable = rates.iter().flatten().all(|r| r.0 == basis) && self.axis.is_none();
                let max = rates.iter().flatten().map(|r| r.1[1]).max().unwrap_or(0);
                self.aside = "Estimates before operating costs".into();
                self.note = "Gross receipts and commodity margins use different bases. Net earnings require actual costs.".into();
                if comparable && max > 0 {
                    self.context = format!("{basis} · Cr/h · marker at lower estimate");
                    self.axis = Some((nexus_data::names::group_unsigned(max / 2), nexus_data::names::group_unsigned(max)));
                }
                for (item, rate) in self.items.iter_mut().zip(rates) {
                    if let Some((kind, [lo, hi])) = rate {
                        item.evidence.push_str(&format!("\n{} · {kind} estimate {lo}–{hi} Cr/h before operating costs",item.value));
                        item.value = format!("{kind} · {}–{} Cr/h",
                            nexus_data::names::group_unsigned(lo), nexus_data::names::group_unsigned(hi));
                        if comparable && max > 0 {
                            item.graphic = Graphic::Bar(hi as f32 / max as f32, Some(lo as f32 / max as f32));
                        }
                    }
                }
            }
        }
        if self.mode == Trade && !buyers.is_empty() {
            let max = buyers.iter().map(|b| b.held.max(b.quote.quantity) as f32)
                .fold(self.demand_scale, f32::max);
            let mut local = std::mem::take(&mut self.items);
            for record in &mut local {
                if let Graphic::Bar(value, marker) = &mut record.graphic {
                    let factor = self.demand_scale / max;
                    *value *= factor;
                    *marker = marker.map(|n| n * factor);
                }
                record.sub = format!("Local · {}", record.sub);
            }
            self.demand_scale = max;
            self.axis = Some((format!("{} t", max / 2.), format!("{max} t")));
            self.source = "Reported buyers · local cargo".into();
            self.note = "Up to three buyers per good by unit price. Check access and demand. Travel time and net proceeds unknown.".into();
            self.items = buyers.iter().map(|b| {
                let q = &b.quote;
                let distance = q.distance_ly.map_or_else(|| "Distance unknown".into(), |d| format!("{d:.1} ly"));
                let mut item = Item::new(format!("{} · {}", b.good, q.station), format!("{} · {} Cr/t · {} min ago", q.system, q.price, b.age / 60),
                    format!("{} t", q.quantity), if q.quantity < b.held { "Partial" } else { "Full quantity" })
                    .evidence(format!("{} · {distance} · market {} · pad {} · {} · {} t held · estimated gross {} Cr · quoted at Unix {}",
                        q.system, q.market_id, q.max_pad.unwrap_or('?'), if q.is_carrier { "Carrier reported open" } else { "Verify docking" }, b.held, b.gross, q.updated_unix));
                // The age label changes each minute. Identify the underlying offer and stock instead.
                item.buyer = Some(Id::new((&b.symbol, q.system_id64, &q.system, q.market_id, q.updated_unix,
                    q.price, q.quantity, b.held, q.is_planetary, &q.carrier_access)));
                item.market = (q.market_id != 0).then(|| (q.market_id, b.good.clone()));
                item.caution = q.quantity < b.held;
                item.graphic = Graphic::Bar(q.quantity as f32 / max, Some(b.held as f32 / max));
                item
            }).chain(local).collect();
        }
        self
    }

    pub(in crate::pages::dashboard) fn retained(&self, gs: &GameState) -> Self {
        let mut snapshot = self.clone();
        let stamp = stamp(gs.last_event);
        snapshot.source = format!("Retained · {stamp}");
        snapshot.scope = format!(
            "Retained · {} · journal {stamp} · {}",
            crate::station::departure(gs).unwrap_or("Location unconfirmed"), self.scope
        );
        snapshot
    }

    pub(in crate::pages::dashboard) fn new(
        mode: Activity,
        identity: Id,
        scope: String,
        rows: &[String],
        gs: Option<&GameState>,
        offers: &[&Opportunity],
        evaluated: &[Evaluation],
        warnings: &[&str],
    ) -> Self {
        let mut v = Self {
            mode,
            identity,
            scope,
            summary: mode.title().into(),
            source: "Recorded evidence".into(),
            context: heading(mode).into(),
            aside: String::new(),
            items: Vec::new(),
            records: rows.to_vec(),
            segments: Vec::new(),
            axis: None,
            receipt: false,
            demand_scale: 0.,
            note: limit(mode).into(),
        };
        if let Some(gs) = gs {
            v.populate(gs, offers, evaluated, warnings);
        }
        if v.items.is_empty() {
            v.items = v
                .records
                .iter()
                .map(|r| {
                    Item::new(
                        r,
                        "",
                        "",
                        if gs.is_some() { "Recorded" } else { "Snapshot" },
                    )
                })
                .collect();
        }
        if gs.is_none() {
            v.source = "Retained records".into();
            v.summary = v.records.first().cloned().unwrap_or_default();
        }
        v
    }
    fn populate(
        &mut self,
        gs: &GameState,
        offers: &[&Opportunity],
        evaluated: &[Evaluation],
        warnings: &[&str],
    ) {
        let rows = &self.records;
        let at = |i: usize| rows.get(i).cloned().unwrap_or_default();
        let cargo = &gs.inventory.cargo;
        if matches!(self.mode, Mining | Trade) && cargo.transfer_pending() {
            self.summary = "Cargo transfer recorded".into();
            self.source = "Journal".into();
            self.note = "Waiting for an updated manifest before estimating space or proceeds.".into();
            self.aside = "Hold unconfirmed".into();
            return;
        }
        match self.mode {
            Docked => {
                self.summary = "Candidate comparison".into();
                self.source = "Net rate unverified".into();
                self.note="Current gains exclude travel, preparation and sale time. Verify readiness in Alternatives.".into();
                self.aside = "No hourly range available".into();
                for o in offers {
                    let mut item =
                        Item::new(o.short_action(), &o.destination, &o.outcome, &o.requires)
                            .origin((o.short_action(), &o.action, &o.evidence, &o.destination, &o.outcome, &o.requires))
                            .evidence(format!("{}\n{}", o.action, o.evidence));
                    use crate::objectives::opportunities::Activity as Kind;
                    item.workspace = Some(match o.activity {
                        Kind::Map | Kind::Survey => Page::Exploration,
                        Kind::Redeem if matches!(o.target, Some(crate::objectives::opportunities::ReviewTarget::Outlet {
                            vista: false, cartography: true, ..
                        })) => Page::Exploration,
                        Kind::Sample | Kind::Redeem => Page::Exobiology,
                        Kind::Travel => Page::Navigation,
                        Kind::Trade => Page::Market,
                        Kind::Mining => Page::Mining,
                        Kind::Service | Kind::Prepare => Page::Fleet,
                        Kind::Replace => Page::Objectives,
                    });
                    item.review = o.target.clone();
                    if let Some(crate::objectives::opportunities::ReviewTarget::Body(address, id)) = &item.review {
                        item.ambiguous = crate::station::departure(gs).is_none()
                            || matching_scan(gs).is_none_or(|sys| sys.address != *address || !sys.bodies.contains_key(id));
                    }
                    item.key = Some(o.id.clone());
                    self.items.push(item);
                }
                // The existing mission key identifies the mapped body. Use its structured scan only
                // when the proposal still names that system and body. Never parse a credit label.
                let system = matching_scan(gs);
                let gains: Vec<_> = evaluated
                    .iter()
                    .map(|(key, _, _)| {
                        let sys = system?;
                        let b = sys
                            .bodies
                            .values()
                            .find(|b| format!("map/{}/{}", sys.address, b.id) == *key)?;
                        (b.has_scan && b.is_mappable() && !b.mapped && b.value.mapped > b.value.current)
                            .then(|| b.value.mapped.saturating_sub(b.value.current))
                    })
                    .collect();
                let max = gains.iter().flatten().copied().max().unwrap_or(0);
                if max > 0 {
                    self.context = "Current mapping gain · estimate".into();
                    self.aside = "Scan evidence · not ranking".into();
                    self.axis = Some((short_credits(max / 2), short_credits(max)));
                }
                for ((key, title, text), gain) in evaluated.iter().zip(gains) {
                    let (name, state) = title.rsplit_once(" · ").unwrap_or((title, "Unverified"));
                    let mut item = Item::new(
                        name,
                        if gain.is_some() {
                            "Exploration · Mapping"
                        } else {
                            "Evaluated candidate"
                        },
                        gain.map_or_else(|| "Rate unknown".into(), credits),
                        state,
                    )
                    .origin(("evaluated", key, title, text))
                    .evidence(text);
                    item.workspace = match key.split('/').next() {
                        Some("map") => Some(Page::Exploration),
                        Some("sample" | "redeem") => Some(Page::Exobiology),
                        _ => None,
                    };
                    if key.starts_with("map/") || key.starts_with("sample/") {
                        item.body = system.and_then(|sys| {
                            if let Some(sample) = gs.exobio.current.as_ref()
                                && sample.system_address == sys.address && sys.bodies.contains_key(&sample.body_id)
                                && format!("sample/{}/{}/{}", sys.address, sample.body_id, sample.started.0) == *key
                            {
                                return Some((sys.address, sample.body_id));
                            }
                            sys.bodies.values().find(|b| b.has_scan && format!("map/{}/{}", sys.address, b.id) == *key)
                                .map(|b| (sys.address, b.id))
                        });
                        item.ambiguous = item.body.is_none() || crate::station::departure(gs).is_none();
                    }
                    item.key = Some(key.clone());
                    if let Some(n) = gain {
                        item.graphic = Graphic::Bar(n as f32 / max as f32, None);
                    }
                    self.items.push(item);
                }
            }
            Travel => {
                self.summary = at(0);
                if gs.approaching().is_none() {
                    let Some(system) = crate::station::departure(gs) else {
                        self.source = "Journal".into();
                        self.aside = "Awaiting arrival".into();
                        self.note = "Waiting for the journal to confirm your system.".into();
                        return;
                    };
                    self.summary = "Local flight".into();
                    self.source = "Journal".into();
                    self.aside = "No active destination".into();
                    self.note = "Choose a destination in Navigation to see arrival checks.".into();
                    self.items.push(Item::new("Current system", system, "", "Journal"));
                    if let Some(station) = &gs.departure {
                        self.items.push(Item::new("Departed from", station, "", "Undocked"));
                    }
                    if !gs.session.start.is_zero() {
                        self.items.push(Item::new("Session distance", format!("{:.1} ly", gs.session.distance_ly),
                            format!("{} jumps", gs.session.jumps), "Journal"));
                    }
                    self.records = self.items.iter().map(|i| format!("{} · {} {}", i.name, i.sub, i.value)).collect();
                    return;
                }
                self.source = "Route context".into();
                self.note =
                    "Confirm arrival in the journal. Navigation owns the route sequence.".into();
                self.aside = "Arrival unverified".into();
                if let Some((system, _, phase)) = gs.approaching() {
                    for (i, (name, value)) in [
                        ("Check destination star", "On approach"),
                        ("Verify fuel options", "On arrival"),
                        ("Confirm station services", "Before docking"),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        self.items.push(
                            Item::new(name, at(i + 1), value, "Unverified")
                                .graphic(Graphic::Step(i + 1))
                                .evidence(format!("{phase} · {system}")),
                        );
                    }
                }
            }
            Survey => {
                self.summary = format!("Candidate bodies · {}", at(0));
                self.source = "Signal evidence".into();
                self.aside = at(0);
                if let Some(sys) = matching_scan(gs) {
                    if let Some(total) = sys.fss_body_count.filter(|n| *n > 0) {
                        self.segments.push((
                            sys.scanned_bodies() as f32 / total as f32,
                            2,
                            String::new(),
                        ));
                    }
                    // Keep the scan identity even when two bodies share a display label.
                    for (b, gain) in mapping_targets(sys) {
                        let mut traits = vec![
                            b.planet_class
                                .as_deref()
                                .or(b.star_type.as_deref())
                                .unwrap_or("Class unknown"),
                        ];
                        if b.landable {
                            traits.push("Landable");
                        }
                        if let Some(a) = b.atmosphere.as_deref().filter(|a| !a.is_empty()) {
                            traits.push(a);
                        }
                        let signals = if b.bio_signals > 0 {
                            format!("{} bio", b.bio_signals)
                        } else {
                            "Signals unverified".into()
                        };
                        self.items.push(
                            Item::new(b.short_name(&sys.name), traits.join(" · "), signals, "Map")
                                .body(sys.address, b.id)
                                .graphic(Graphic::Planet)
                                .evidence(format!(
                                    "{} ({}) · Body {} · est. +{} from mapping",
                                    sys.name, sys.address, b.id, credits(gain)
                                )),
                        );
                    }
                    self.note = format!("{} · {}. Mapping gains are estimates.", at(1), at(2));
                }
            }
            Sampling => {
                self.source = "Journal evidence".into();
                self.summary = "Biological records".into();
                let held = &gs.exobio.unsold;
                let active = gs.exobio.current.as_ref().filter(|_| facts::sampling_here(gs));
                self.note = "Full view lists all unsold records by body. Genus detections alone cannot confirm samples.".into();
                if let Some(s) = &gs.exobio.current {
                    self.summary = if active.is_some() {
                        format!("Body {}", s.body_name)
                    } else {
                        format!("Recorded body {} · current location unverified", s.body_name)
                    };
                    self.items.push(
                        Item::new(&s.species, &s.genus, format!("{} / 3", s.stage),
                            if active.is_some() { "Sampling" } else { "Recorded" })
                            .origin((s.system_address, s.body_id, &s.species_symbol, &s.variant, s.started.0, s.observed_at.0))
                            .body(s.system_address, s.body_id)
                            .sample(crate::pages::exobio::SampleReview::chain(s))
                            .graphic(Graphic::Samples(s.stage as usize))
                            .evidence(format!(
                                "{} · system {} / body {} · {}\n{}",
                                s.body_name, s.system_address, s.body_id, stamp(s.observed_at),
                                s.colony_range_m.map_or_else(
                                    || "Separation unknown".into(),
                                    |m| format!("Required separation · {m} m")
                                )
                            )),
                    );
                }
                let mut completed = 0;
                for b in held.iter().rev().filter(|b| {
                    active.is_some_and(|s| {
                        s.system_address == b.system_address && s.body_id == b.body_id
                    })
                }) {
                    completed += 1;
                    self.items.push(
                        Item::new(&b.species, &b.genus, "3 / 3", "Complete · held")
                            .origin((b.system_address, b.body_id, &b.species_symbol, &b.variant_symbol, b.ts.0))
                            .body(b.system_address, b.body_id)
                            .sample(crate::pages::exobio::SampleReview::held(b))
                            .graphic(Graphic::Samples(3))
                            .evidence(format!("{} · system {} / body {} · {} · Base {}",
                                b.body_name, b.system_address, b.body_id, stamp(b.ts), credits(b.value))),
                    );
                }
                if completed > 0 {
                    self.aside = format!("{completed} complete here · {} held overall", held.len());
                } else {
                    self.aside = format!("Body total unknown · {} held overall", held.len());
                }
                if gs.exobio.current.is_none() {
                    self.items.push(
                        Item::new(
                            "Active collection",
                            "Body unverified",
                            "Unknown",
                            "Check holdings",
                        )
                        .caution(),
                    );
                }
                if let Some(s) = active
                    && s.system_address == gs.location.system_address
                    && let Some(body) = matching_scan(gs)
                        .filter(|sys| sys.address == s.system_address)
                        .and_then(|sys| sys.bodies.get(&s.body_id))
                {
                    for genus in &body.genuses {
                        if *genus != s.genus
                            && !gs.exobio.unsold.iter().any(|r| {
                                r.system_address == s.system_address
                                    && r.body_id == s.body_id
                                    && r.genus == *genus
                            })
                        {
                            self.items.push(
                                Item::new(
                                    genus,
                                    "Genus detected",
                                    "Unknown",
                                    "Sampling unverified",
                                )
                                .body(s.system_address, s.body_id)
                                .sample(crate::pages::exobio::SampleReview::Genus(genus.clone()))
                                .graphic(Graphic::UnknownSamples)
                                .caution()
                                .evidence(
                                    "DSS genus only · No matched collection record on this body.",
                                ),
                            );
                        }
                    }
                }
            }
            Trade => {
                self.summary = format!("{} t carried · Local quote coverage", cargo.total());
                self.source = "Quote age matters".into();
                self.context = "Demand by commodity".into();
                self.aside = "Marker = tonnes held per item".into();
                let market = facts::local_market(gs);
                let quote = |symbol: &str| {
                    market
                        .and_then(|m| crate::station::offer(m, symbol))
                };
                let max = cargo
                    .items
                    .iter()
                    .map(|i| {
                        (i.count as f32)
                            .max(quote(&i.symbol).and_then(|q| q.demand).unwrap_or(0) as f32)
                    })
                    .fold(0f32, f32::max);
                self.demand_scale = max;
                if max > 0. {
                    self.axis = Some((format!("{} t", max / 2.), format!("{max} t")));
                }
                for i in &cargo.items {
                    let q = quote(&i.symbol);
                    let price = q.filter(|q| q.sell_price > 0).map_or_else(
                        || "Price unknown".into(),
                        |q| format!("{} / t", credits(q.sell_price)),
                    );
                    let mut item = Item::new(
                        market.map_or("Buyer unverified", |m| m.station_name.as_str()),
                        format!("{} · {} t carried · {price}", i.name, i.count),
                        "Unknown",
                        "Demand unverified",
                    )
                    .origin((&i.symbol, market.map(|m| (m.market_id, m.timestamp.0)), cargo.updated.0))
                    .evidence(format!("{}\n{}", at(0), at(1)));
                    item.market = market.filter(|m| m.market_id != 0).map(|m| (m.market_id, i.name.clone()));
                    if let Some(n) = q.and_then(|q| q.demand).filter(|n| *n >= 0)
                        && max > 0.
                    {
                        item.value = format!("{n} t");
                        item.caution = (n as f32) < i.count as f32;
                        item.state = if n == 0 {
                            "No demand"
                        } else if item.caution {
                            "Partial quantity"
                        } else {
                            "Covers quantity"
                        }
                        .into();
                        item.graphic = Graphic::Bar(n as f32 / max, Some(i.count as f32 / max));
                    } else {
                        item.caution = true;
                    }
                    self.items.push(item);
                }
                self.note="Only matched local quotes are shown. Verify demand, access and price before selling.".into();
            }
            Mining => {
                self.summary = "Inventory and collection constraints".into();
                self.source = "Local inventory".into();
                let cap = gs
                    .fleet
                    .measurements
                    .cargo_capacity
                    .filter(|n| *n > 0 && !cargo.updated.is_zero());
                if let Some(n) = cap {
                    self.context = format!("Cargo composition · {} / {n} t", cargo.total());
                    self.aside = if cargo.total() <= i64::from(n) {
                        format!("{} t free", i64::from(n) - cargo.total())
                    } else {
                        "Capacity conflict".into()
                    };
                } else {
                    self.aside = "Capacity unverified".into();
                }
                for (j, i) in cargo.items.iter().enumerate() {
                    if let Some(n) = cap {
                        self.segments.push((
                            i.count as f32 / n as f32,
                            j,
                            format!("{} {} t", i.name, i.count),
                        ));
                    }
                    let symbol = nexus_journal::companion::commodity_symbol(&i.symbol);
                    let extraction = gs.mining.session.as_ref().map(|m| ("Active session", m))
                        .or_else(|| gs.mining.history.last().map(|m| ("Last recorded session", m)))
                        .and_then(|(scope, m)| {
                            let tonnes = m.by_symbol.get(&symbol)?;
                            Some(format!("{scope} · {} · {} · {tonnes} t refined\nRefining does not establish the origin of held cargo.",
                                m.system, stamp(m.last_activity)))
                        })
                        .unwrap_or_else(|| "No matching refinement in the displayed session.".into());
                    self.items.push(
                        Item::new(&i.name, "Recorded cargo", format!("{} t", i.count), "Held")
                            .resource(&symbol)
                            .origin((&symbol, cargo.updated.0, i.mission_id, i.stolen))
                            .graphic(Graphic::Swatch(j))
                            .evidence(format!("Cargo · {}\n{extraction}", stamp(cargo.updated))),
                    );
                }
                self.items.push(
                    Item::new(
                        "Refinery bins",
                        "Bin levels unavailable",
                        "Unknown",
                        "Verify",
                    )
                    .caution()
                    .evidence("Refining history cannot establish current bin levels."),
                );
            }
            Combat => {
                self.summary = "Evidence and current limitations".into();
                self.source = "Cockpit evidence".into();
                self.aside = "Contract progress unverified".into();
                for &warning in warnings {
                    self.items.push(
                        Item::new(warning, "Cockpit warning", "Reported", "Status")
                            .caution()
                            .evidence(at(0)),
                    );
                }
                if let Some(target) = crate::pages::combat::target_scan(gs, nexus_journal::Timestamp::now()) {
                    self.items.push(Item::new("Target scan", &target.title, &target.legal, &target.stage)
                        .origin((target.at, &target.faction))
                        .workspace(Page::Combat)
                        .evidence(format!("{} · {} · {}", target.at.to_local_string("%H:%M:%S"), target.faction.as_deref().unwrap_or("Faction unknown"),
                            target.mission.as_deref().unwrap_or("Mission attribution unknown"))));
                }
                if !gs.session.start.is_zero() {
                    for (bond, label, claim) in [(false, "Bounties", &gs.financial.session_bounties), (true, "Combat bonds", &gs.financial.session_bonds)] {
                        let mut row = Item::new(label, "Awards since settlement",
                            if claim.awarded > 0 { credits(claim.awarded) } else { "None recorded".into() }, "Journal")
                            .workspace(Page::Combat).evidence(crate::pages::combat::claim(claim))
                            .origin((gs.session.start, bond, claim.awarded, claim.redeemed, claim.last_settlement));
                        row.bond = Some(bond);
                        self.items.push(row);
                    }
                }
                self.items.push(
                    Item::new(
                        "Vouchers / contracts",
                        "Attribution unverified",
                        "Unknown",
                        "Verify",
                    )
                    .caution()
                    .evidence("Check Combat for recorded encounters and claims."),
                );
                self.note = "Hull and shields remain in Active ship. No target identity or payout inferred.".into();
            }
            Redemption => {
                self.summary = "Holdings and sale receipts".into();
                self.source = "Base estimates".into();
                self.aside = "Not realized".into();
                let bio = gs.objective_sample_estimate();
                let maps = gs.exploration.unsold_value();
                if let Some(b) = bio
                    && let Some(total) = maps.checked_add(b)
                    && total > 0
                    && maps >= 0
                    && b >= 0
                {
                    self.context = format!("{} held estimate", short_credits(total));
                    self.segments = vec![
                        (
                            b as f32 / total as f32,
                            0,
                            format!("Biology {}", short_credits(b)),
                        ),
                        (
                            maps as f32 / total as f32,
                            1,
                            format!("Cartography {}", short_credits(maps)),
                        ),
                    ];
                }
                self.receipt = !gs.exobio.sales.is_empty() || !gs.exploration.sales.is_empty();
                self.items.push(
                    Item::new(
                        "Biological data",
                        "Completed sample sets",
                        bio.map_or_else(|| "Unknown".into(), credits),
                        "Held estimate",
                    )
                    .workspace(Page::Exobiology)
                    .evidence(at(1)),
                );
                self.items.push(
                    Item::new(
                        "Cartographic data",
                        "Recorded systems",
                        credits(maps),
                        "Held estimate",
                    )
                    .workspace(Page::Exploration)
                    .evidence(at(0)),
                );
                self.items.push(
                    Item::new(
                        "Conditional bonus",
                        "Eligibility unconfirmed",
                        "Unknown",
                        "Excluded",
                    )
                    .caution(),
                );
                for (page, row, details, at, amount) in facts::receipts(gs) {
                    let details = details.map(|s| format!("\n{s}")).unwrap_or_default();
                    let mut item = Item::new("Sale receipt", &row, "Confirmed", "Journal")
                        .workspace(page)
                        .evidence(format!("{row}{details}\nSale recorded · Mission attribution unverified"));
                    item.sale = Some((at, amount));
                    item.ambiguous = at.is_zero() || match page {
                        Page::Exploration => gs.exploration.sales.iter().filter(|s| (s.ts, s.earnings) == (at, amount)).take(2).count() != 1,
                        _ => gs.exobio.sales.iter().filter(|s| **s == (at, amount)).take(2).count() != 1,
                    };
                    self.items.push(item);
                }
            }
            Degraded => {
                self.summary = "Local evidence · Verify coverage".into();
                self.source = "Degraded operation".into();
                self.aside = "Live coverage unverified".into();
                self.note =
                    "Local records only. Verify service permissions in Accounts & sync.".into();
                let system = matching_scan(gs);
                let mut profession = |page: Page, name: &str,
                                      missing: &str,
                                      observation: Option<String>,
                                      next: &str| {
                    let status = if observation.is_some() {
                        "Recorded"
                    } else {
                        "Unknown"
                    };
                    self.items.push(Item::new(name, observation.unwrap_or_else(|| missing.into()), status, next)
                        .workspace(page)
                        .evidence("Local observations cannot establish live research coverage. See Source diagnostics below.")
                        .caution());
                };
                profession(
                    Page::Exobiology, "Exobiology",
                    "Discovery coverage unavailable",
                    system
                        .map(|sys| sys.bodies.values().filter(|b| b.bio_signals > 0).count())
                        .filter(|n| *n > 0)
                        .map(|n| format!("Bodies with biological signals · {n}")),
                    "Check signals",
                );
                profession(
                    Page::Exploration, "Exploration",
                    "Current survey unverified",
                    system
                        .map(|sys| sys.scanned_bodies())
                        .filter(|n| *n > 0)
                        .map(|n| format!("Scanned bodies · {n}")),
                    "Verify survey",
                );
                profession(
                    Page::Market, "Trading",
                    "Quote freshness unverified",
                    facts::local_market(gs)
                        .filter(|m| !m.items.is_empty())
                        .map(|m| format!("Local market · {}", stamp(m.timestamp))),
                    "Verify prices",
                );
                profession(
                    Page::Mining, "Mining",
                    "Readiness unavailable",
                    system
                        .map(|sys| {
                            sys.bodies
                                .values()
                                .filter(|b| b.mining_locations > 0)
                                .count()
                        })
                        .filter(|n| *n > 0)
                        .map(|n| format!("Bodies with mining locations · {n}")),
                    "Check sites",
                );
            }
        }
    }

    pub(in crate::pages::dashboard) fn height(&self) -> f32 {
        let chart = if self.axis.is_some() {
            17.
        } else if self.segments.is_empty() {
            0.
        } else if self.mode == Survey {
            9.
        } else {
            31.
        };
        (match self.mode {
            Combat => 174.,
            Travel => 160.,
            Docked | Trade => 160.,
            Sampling => 164.,
            Degraded => 158.,
            _ => 174.,
        }) + chart
            + self
                .items
                .iter()
                .map(|r| {
                    if matches!(r.graphic, Graphic::Bar(..)) {
                        46.
                    } else {
                        38.
                    }
                })
                .sum::<f32>()
            + if self.mode == Redemption { 28. } else { 0. }
            + if self.mode == Docked { self.items.len() as f32 * 13. } else { 0. }
    }
    fn columns(&self) -> [&'static str; 3] {
        match self.mode {
            Docked => ["Candidate", "Estimate / outcome", "Readiness"],
            Travel => ["Arrival task", "Priority", "Evidence"],
            Survey => ["Body / evidence", "Bio signals", "Next"],
            Sampling => ["Species / genus", "Samples", "State"],
            Trade => ["Buyer / quote", "Demand", "Coverage"],
            Mining => ["Resource", "Quantity", "State"],
            Combat => ["Observation", "Value", "Source"],
            Redemption => ["Data type", "Value", "Status"],
            Degraded => ["Profession", "Coverage", "Next"],
        }
    }
    fn guidance(&self) -> [(&'static str, &'static str); 2] {
        match self.mode {
            Docked => [
                (
                    "Comparison basis",
                    "Compare the same units. Mapping gains exclude travel, preparation and sale time.",
                ),
                (
                    "Recommendation limits",
                    "Check equipment and readiness in Alternatives before making a decision.",
                ),
            ],
            Travel => [
                (
                    "Route scope",
                    "Navigation holds the plotted sequence and remaining legs.",
                ),
                (
                    "Arrival requirement",
                    "Verify the destination in the journal before relying on local services.",
                ),
            ],
            Survey => [
                (
                    "Body eligibility",
                    "Landability and signal count alone do not establish safe access or species.",
                ),
                (
                    "Coverage",
                    "The scan bar compares reported scans with the recorded body count.",
                ),
            ],
            Sampling => [
                (
                    "Sample evidence",
                    "A partial chain does not count as a completed sample set.",
                ),
                (
                    "Attribution",
                    "Separate recorded collection, held biological data and sale receipts.",
                ),
            ],
            Trade => [
                (
                    "Quote limitations",
                    "Recorded demand and price can change before arrival.",
                ),
                (
                    "Required checks",
                    "Confirm docking access, quantity coverage and costs before selling.",
                ),
            ],
            Mining => [
                (
                    "Readiness",
                    "Verify capacity, consumables and equipment before extraction.",
                ),
                (
                    "Economics",
                    "Refining records do not establish an extraction rate or sale income.",
                ),
            ],
            Combat => [
                (
                    "Observed danger",
                    "A cockpit warning does not identify a target or establish a kill.",
                ),
                (
                    "Completion evidence",
                    "Contract, voucher and payout events require separate attribution.",
                ),
            ],
            Redemption => [
                (
                    "Settlement requirement",
                    "Only confirmed sale events establish proceeds. Keep held estimates separate.",
                ),
                (
                    "After settlement",
                    "Check actual receipts before attributing a sale to an objective.",
                ),
            ],
            Degraded => [
                (
                    "Safe fallback",
                    "Check the journal folder and game session in Settings.",
                ),
                (
                    "Scope",
                    "Verify permitted services in Accounts & sync. Missing evidence cannot establish an empty result.",
                ),
            ],
        }
    }
    fn pair(ui: &mut Ui, c: Colors, left: &str, right: &str, size: f32) {
        let (_, r) = ui.allocate_space(vec2(ui.available_width(), size + 4.));
        let w = (widgets::line_width(ui, right, display(size - 1.)) + 4.).min(r.width() * 0.46);
        system::line_at(
            ui,
            r.left_center(),
            r.width() - w - 4.,
            left,
            bold(size),
            c.text,
        );
        let mut job = egui::text::LayoutJob::simple(right.to_owned(), display(size - 1.), c.muted, w);
        job.wrap.max_rows = 1;
        let text = ui.painter().layout_job(job);
        let origin = r.right_center() - vec2(text.size().x, text.size().y * 0.5);
        if text.elided {
            ui.interact(Rect::from_min_size(origin, text.size()), ui.auto_id_with("aside"), egui::Sense::hover())
                .on_hover_text(right);
        }
        ui.painter().galley(origin, text, c.muted);
    }
    pub(in crate::pages::dashboard) fn draw(
        &self,
        ui: &mut Ui,
        c: Colors,
        selected: Option<usize>,
    ) -> Option<usize> {
        let full = selected.is_some();
        if !full {
            ui.spacing_mut().interact_size.y = 22.;
        }
        if !full && ui.available_height() < 51. {
            if ui.available_height() >= 16. {
                line(ui, &self.summary, 11.5, c.text);
            }
            return None;
        }
        ui.spacing_mut().item_spacing.y = if full { 6. } else { 2. };
        if !full && ui.available_height() > 72. {
            Self::pair(ui, c, &self.summary, &self.source, 12.5);
        }
        if full || ui.available_height() > 50. {
            Self::pair(
                ui,
                c,
                &self.context,
                &self.aside,
                if full { 13. } else { 11.5 },
            );
        }
        if full || ui.available_height() > 70. {
            if !self.segments.is_empty() {
                track(
                    ui,
                    c,
                    &self
                        .segments
                        .iter()
                        .map(|(v, j, _)| (*v, palette(c, *j)))
                        .collect::<Vec<_>>(),
                    if self.mode == Survey && !full { 4. } else { 9. },
                );
                if self.mode != Survey {
                    ui.horizontal_wrapped(|ui| {
                        for (_, i, label) in &self.segments {
                            ui.label(RichText::new("■").color(palette(c, *i)).size(10.));
                            ui.label(RichText::new(label).color(c.muted).size(10.5));
                        }
                    });
                }
            }
            if let Some((middle, end)) = &self.axis {
                let (_, r) = ui.allocate_space(vec2(ui.available_width(), 14.));
                for (p, a, t) in [
                    (
                        r.left_center(),
                        egui::Align2::LEFT_CENTER,
                        if self.mode == Trade { "0 t" } else { "0 Cr" },
                    ),
                    (r.center(), egui::Align2::CENTER_CENTER, middle.as_str()),
                    (r.right_center(), egui::Align2::RIGHT_CENTER, end.as_str()),
                ] {
                    ui.painter().text(p, a, t, display(10.), c.muted);
                }
            }
        }
        let mut choice = None;
        for (i, item) in self.items.iter().enumerate() {
            let bar = matches!(item.graphic, Graphic::Bar(..));
            // Measure the actual offer before reserving its hit target and bar.
            // The full inspector can grow freely. The board admits only whole rows.
            let offer = (self.mode == Docked).then(|| {
                let width = (ui.available_width() - if full { 20. } else { 12. }).max(1.);
                let size = if full { 14. } else { 11.8 };
                let title = ui.painter().layout(item.name.clone(), bold(size), c.text, width);
                let amount = ui.painter().layout(item.value.clone(), bold(size - 0.5),
                    if item.caution { c.warn } else { c.text }, width);
                let stacked = title.size().x + amount.size().x + 8. > width;
                let header = if stacked { title.size().y + amount.size().y }
                    else { title.size().y.max(amount.size().y) };
                let mut description = item.sub.clone();
                if !item.state.is_empty() {
                    if !description.is_empty() { description.push_str(" · "); }
                    description.push_str(&item.state);
                }
                let text = ui.painter().layout(description, display(if full { 12. } else { 10.5 }), c.muted, width);
                let height = header + text.size().y + if full { 18. } else { 8. }
                    + if bar { if full { 16. } else { 8. } } else { 0. };
                (title, amount, text, stacked, header, height.ceil())
            });
            let h = if let Some(row) = &offer {
                row.5
            } else if full {
                if bar {
                    94.
                } else if self.mode == Combat {
                    57.
                } else if self.items.len() > 4 {
                    62.
                } else {
                    76.
                }
            } else if bar {
                44.
            } else {
                36.
            };
            if !full && ui.available_height() < h + if i == 0 { 0. } else { 26. } {
                break;
            }
            let (r, res) =
                ui.allocate_exact_size(vec2(ui.available_width(), h), egui::Sense::click());
            let detail = || {
                format!(
                    "{} · {}\n{} {}\n{}",
                    item.name, item.sub, item.value, item.state, item.evidence
                )
            };
            res.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, detail()));
            if res.clicked() {
                choice = Some(i);
            }
            let active = selected == Some(i);
            let p = ui.painter();
            if full || res.hovered() || res.has_focus() {
                p.rect(
                    r,
                    4,
                    if active {
                        c.selected
                    } else if res.hovered() {
                        c.hover
                    } else {
                        c.secondary
                    },
                    Stroke::new(
                        1.,
                        if res.has_focus() {
                            c.focus
                        } else if active {
                            c.accent
                        } else {
                            c.rule
                        },
                    ),
                    egui::StrokeKind::Inside,
                );
            } else {
                p.hline(r.x_range(), r.bottom(), Stroke::new(1., c.rule));
            }
            let res = res.on_hover_cursor(egui::CursorIcon::PointingHand);
            if !full {
                res.on_hover_text(detail());
            }
            let mut inner = r.shrink2(vec2(if full { 10. } else { 6. }, 0.));
            if let Some((title, amount, text, stacked, header, _)) = offer {
                let at = inner.left_top() + vec2(0., if full { 8. } else { 3. });
                let value_at = if stacked { at + vec2(0., title.size().y) }
                    else { pos2(inner.right() - amount.size().x, at.y) };
                p.galley(at, title, c.text);
                p.galley(value_at, amount, c.text);
                p.galley(at + vec2(0., header + 1.), text, c.muted);
                if !bar { continue; }
            }
            let y = r.top() + if full { 19. } else { 10. };
            let mut value = item.value.as_str();
            match item.graphic {
                Graphic::Step(n) => {
                    let center = pos2(inner.left() + 10., y + 6.);
                    p.circle_stroke(center, 10., Stroke::new(1., c.divider));
                    p.text(center, egui::Align2::CENTER_CENTER, n, display(11.), c.blue);
                    inner.min.x += 30.;
                }
                Graphic::Planet => {
                    planet(ui, c, inner.translate(vec2(0., y + 6. - inner.center().y)));
                    inner.min.x += 35.;
                }
                Graphic::Samples(n) if inner.width() > 230. => {
                    samples(
                        ui,
                        c,
                        inner.translate(vec2(0., y + 6. - inner.center().y)),
                        n,
                    );
                    inner.max.x -= 88.;
                    value = "";
                }
                Graphic::Swatch(j) => {
                    p.rect_filled(
                        Rect::from_center_size(pos2(inner.left() + 4., y), vec2(8., 8.)),
                        2,
                        palette(c, j),
                    );
                    inner.min.x += 14.;
                }
                Graphic::UnknownSamples if inner.width() > 230. => {
                    for i in 0..3 {
                        let at = pos2(inner.right() - 14. - i as f32 * 29., y + 6.);
                        p.circle_stroke(at, 10., Stroke::new(1., c.divider));
                        p.text(at, egui::Align2::CENTER_CENTER, "?", display(11.), c.muted);
                    }
                    inner.max.x -= 88.;
                    value = "";
                }
                Graphic::Bar(fraction, marker) => {
                    let by = if self.mode == Docked {
                        r.bottom() - if full { 16. } else { 8. }
                    } else { r.top() + if full { 49. } else { 36. } };
                    let mut rail = Rect::from_min_size(
                        pos2(inner.left(), by),
                        vec2(inner.width(), if full { 10. } else { 4. }),
                    );
                    p.rect_filled(rail, 3, c.divider);
                    rail.max.x = rail.left() + rail.width() * fraction;
                    p.rect_filled(
                        rail,
                        3,
                        if marker.is_some() {
                            if item.caution { c.warn } else { c.green }
                        } else {
                            c.blue
                        },
                    );
                    if let Some(x) = marker {
                        p.vline(
                            inner.left() + x * inner.width(),
                            rail.y_range().expand(1.),
                            Stroke::new(2., c.text),
                        );
                    }
                }
                _ => {}
            }
            if self.mode == Docked { continue; }
            let size = if full { 14. } else { 11.8 };
            let v =
                (widgets::line_width(ui, value, bold(size - 0.5)) + 3.).min(inner.width() * 0.48);
            let tone = if item.caution {
                c.warn
            } else if self.mode == Travel {
                c.blue
            } else {
                c.text
            };
            system::line_at(
                ui,
                pos2(inner.left(), y),
                inner.width() - v - 4.,
                &item.name,
                bold(size),
                c.text,
            );
            system::line_at(
                ui,
                pos2(inner.right() - v, y),
                v,
                value,
                bold(size - 0.5),
                tone,
            );
            let sub = if full || item.state.is_empty() || self.mode == Travel {
                item.sub.clone()
            } else if item.sub.is_empty() {
                item.state.clone()
            } else {
                format!("{} · {}", item.sub, item.state)
            };
            system::line_at(
                ui,
                pos2(inner.left(), y + if full { 17. } else { 13. }),
                inner.width(),
                &sub,
                display(if full { 12. } else { 10.5 }),
                c.muted,
            );
            if full && self.mode != Combat {
                system::line_at(
                    ui,
                    pos2(inner.left(), r.bottom() - 15.),
                    inner.width(),
                    &item.state,
                    display(12.),
                    c.muted,
                );
            }
        }
        if self.mode == Redemption && (full || ui.available_height() > 45.) {
            ui.columns(3, |cols| {
                for (col, (label, tone)) in cols.iter_mut().zip([
                    ("Held", c.accent),
                    ("Receipt", if self.receipt { c.green } else { c.muted }),
                    ("Reconciliation unknown", c.muted),
                ]) {
                    let (_, r) = col.allocate_space(vec2(col.available_width(), 23.));
                    col.painter()
                        .hline(r.x_range(), r.top() + 2., Stroke::new(2., tone));
                    system::line_at(
                        col,
                        r.left_center() + vec2(0., 3.),
                        r.width(),
                        label,
                        display(10.),
                        tone,
                    );
                }
            });
        }
        if !full && ui.available_height() > (if self.mode == Travel { 36. } else { 65. }) {
            wrapped(ui, &self.note, 10.5, 2, c.muted);
        }
        choice
    }
    fn panel(ui: &mut Ui, c: Colors, title: &str, draw: impl FnOnce(&mut Ui)) {
        Frame::new().inner_margin(12).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 4.;
            ui.label(
                RichText::new(title.to_uppercase())
                    .font(bold(11.))
                    .color(c.text),
            );
            ui.add_space(5.);
            draw(ui);
        });
    }

    // A recorded row can survive reordering, never key reuse or a change of activity.
    fn current<'a>(&self, item: &Item, live: &'a Self) -> Option<&'a Item> {
        if item.ambiguous || self.identity != live.identity || self.mode != live.mode {
            return None;
        }
        if let Some(key) = &item.key {
            let unique = |view: &Self| view.items.iter().filter(|r| r.key.as_ref() == Some(key)).count() == 1;
            if key.trim().is_empty() || !unique(self) || !unique(live) {
                return None;
            }
        }
        if item.buyer.is_some() {
            let unique = |view: &Self| view.items.iter().filter(|r| r.buyer == item.buyer).count() == 1;
            if !unique(self) || !unique(live) {
                return None;
            }
        }
        live.items.iter().find(|r| {
            !r.ambiguous && r.origin == item.origin && r.key == item.key
                && r.workspace == item.workspace && r.review == item.review && r.name == item.name
                && r.sample == item.sample && r.bond == item.bond && r.sale == item.sale && r.body == item.body && r.market == item.market && r.resource == item.resource
                && r.buyer == item.buyer && (item.buyer.is_some() || r.sub == item.sub)
                && r.value == item.value && r.state == item.state && r.evidence == item.evidence
        })
    }

    // Alternatives can contain evaluations absent from the ranked instrument. No row is
    // selected until the user chooses one if the reviewed candidate cannot be recovered.
    pub(in crate::pages::dashboard) fn activity_row(&self, choice: Option<(&str, bool)>) -> usize {
        let Some((key, valid)) = choice.filter(|_| self.mode == Docked) else { return 0 };
        let mut rows = self.items.iter().enumerate().filter(|(_, row)| row.key.as_deref() == Some(key));
        match (rows.next(), rows.next()) {
            (Some((index, row)), None) if valid && !key.trim().is_empty() && !row.ambiguous => index,
            _ => usize::MAX,
        }
    }

    pub(in crate::pages::dashboard) fn destination(&self, index: usize, live: &Self) -> Option<Page> {
        let item = self.items.get(index)?;
        Some(self.current(item, live)?.workspace.unwrap_or_else(|| self.mode.page()))
    }

    /// Carry structured identifiers from the reviewed row. The displayed label can
    /// be shortened or shared by several bodies, stations or commodities.
    pub(in crate::pages::dashboard) fn handoff(&self, index: usize, live: &Self) -> Option<Action> {
        let current = self.current(self.items.get(index)?, live)?;
        let page = current.workspace.unwrap_or_else(|| self.mode.page());
        use crate::objectives::opportunities::ReviewTarget;
        if let Some(target) = &current.review {
            return match (page, target) {
                (Page::Navigation, ReviewTarget::System(name)) if !name.trim().is_empty() =>
                    Some(Action::ReviewDestination(name.clone())),
                (Page::Exploration | Page::Exobiology | Page::Fleet, ReviewTarget::Outlet { market, vista, cartography })
                    if *market != 0 => Some(Action::Outlet(page, *market,
                        format!("{} · {} · {} · {}", current.sub, current.evidence, current.value, current.state),
                        *vista && *cartography)),
                (Page::Market, ReviewTarget::Good(id, good)) if *id != 0 && !good.trim().is_empty() =>
                    Some(Action::MarketGood(*id, good.clone())),
                (Page::Mining, ReviewTarget::Ring { address, system, ring, commodity })
                    if *address != 0 && [system, ring, commodity].iter().all(|s| !s.trim().is_empty()) =>
                    Some(Action::ReviewRing(*address, system.clone(), ring.clone(), commodity.clone())),
                (Page::Exploration, ReviewTarget::Body(a, b)) => Some(Action::SurveyBody(*a, *b)),
                (Page::Exobiology, ReviewTarget::Body(a, b)) => Some(Action::SampleBody(*a, *b)),
                _ => None,
            };
        }
        if let (Some((address, id)), Some(selection)) = (current.body, &current.sample) {
            return Some(Action::SampleRecord(address, id, selection.clone()));
        }
        if self.mode == Combat { return Some(Action::CombatClaims(current.bond)); }
        if let Some((at, amount)) = current.sale {
            return Some(Action::Receipt(page, at, amount));
        }
        if self.mode == Redemption && current.workspace.is_some() {
            return Some(Action::Holdings(page));
        }
        Some(match (page, current.body, &current.market) {
            (Page::Exploration, Some((address, id)), _) => Action::SurveyBody(address, id),
            (Page::Exobiology, Some((address, id)), _) => Action::SampleBody(address, id),
            (Page::Market, _, Some((id, good))) => Action::MarketGood(*id, good.clone()),
            (Page::Mining, _, _) => current.resource.clone().map_or(Action::Open(page), Action::Resource),
            _ => Action::Open(page),
        })
    }

    pub(in crate::pages::dashboard) fn inspect(
        &self,
        ui: &mut Ui,
        c: Colors,
        index: &mut usize,
        live: &Self,
    ) -> Option<String> {
        let l = LayoutSpec(c);
        let mut open = None;
        if *index != usize::MAX {
            *index = (*index).min(self.items.len().saturating_sub(1));
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.y = 1.;
            let (_, r) = ui.allocate_space(vec2(48., 48.));
            ui.painter().rect(
                r,
                6,
                c.selected,
                Stroke::new(1., c.rule),
                egui::StrokeKind::Inside,
            );
            ui.painter().text(
                r.center(),
                egui::Align2::CENTER_CENTER,
                glyph(self.mode),
                display(24.),
                c.accent,
            );
            ui.vertical(|ui| {
                ui.set_max_width((ui.available_width() - 4.).max(1.));
                caption(
                    ui,
                    format!(
                        "{}  ·  ACTIVITY INTELLIGENCE",
                        self.mode.label().to_uppercase()
                    ),
                );
                ui.label(RichText::new(&self.summary).font(bold(18.)).color(c.text));
                caption(ui, &self.scope);
            });
        });
        ui.add_space(4.);
        ui.separator();
        ui.add_space(5.);
        let keys = self.columns();
        let mut column = |ui: &mut Ui, left: bool| {
            if left {
                Self::panel(ui, c, "Activity instrument", |ui| {
                    if let Some(n) = self.draw(ui, c, Some(*index)) {
                        *index = n;
                    }
                });
            } else {
                Self::panel(ui, c, "Selected evidence", |ui| {
                    if *index == usize::MAX {
                        ui.colored_label(c.warn, "The reviewed candidate is unavailable here. Select a current record.");
                        return;
                    }
                    if let Some(item) = self.items.get(*index) {
                        let Some(item) = self.current(item, live) else {
                            ui.colored_label(c.warn, "Recorded selection changed or unavailable · Reopen to refresh");
                            return;
                        };
                        ui.label(RichText::new(&item.name).font(bold(18.)).color(c.text));
                        if !item.sub.is_empty() {
                            system::note(ui, c, &item.sub);
                        }
                        ui.add_space(5.);
                        for pairs in [
                            [
                                (keys[1], item.value.as_str()),
                                (keys[2], item.state.as_str()),
                            ],
                            [
                                ("Evidence", self.source.as_str()),
                                ("Live verification", "Unverified"),
                            ],
                        ] {
                            ui.columns(2, |cols| {
                                for (col, (label, value)) in cols.iter_mut().zip(pairs) {
                                    col.spacing_mut().item_spacing.y = 2.;
                                    col.label(
                                        RichText::new(label.to_uppercase())
                                            .size(10.)
                                            .color(c.muted),
                                    );
                                    col.label(RichText::new(value).font(bold(13.)).color(c.text));
                                }
                            });
                            ui.add_space(4.);
                        }
                        if !item.evidence.is_empty() {
                            ui.add_space(6.);
                            system::note(ui, c, &item.evidence);
                        }
                        if let Some(key) = &item.key {
                            if ui.button("Open in Alternatives ↗").clicked() {
                                open = Some(key.clone());
                            }
                        }
                    }
                    for (title, body) in self.guidance() {
                        ui.add_space(2.);
                        ui.separator();
                        ui.label(RichText::new(title).font(bold(13.)));
                        system::note(ui, c, body);
                    }
                });
            }
        };
        if ui.available_width() > 680. {
            let width = ui.available_width();
            let panels = ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 12.;
                let split = (width - 12.) * 0.55;
                for (left, w) in [(true, split), (false, width - 12. - split)] {
                    ui.allocate_ui_with_layout(vec2(w, 0.), Layout::top_down(Align::Min), |ui| {
                        ui.set_width(w);
                        column(ui, left);
                    });
                }
            });
            let r = panels.response.rect;
            let split = r.left() + (width - 12.) * 0.55;
            for rect in [
                Rect::from_min_max(r.min, pos2(split, r.bottom())),
                Rect::from_min_max(pos2(split + 12., r.top()), r.max),
            ] {
                ui.painter().rect_stroke(
                    rect,
                    5,
                    Stroke::new(1., c.divider),
                    egui::StrokeKind::Inside,
                );
            }
        } else {
            column(ui, true);
            column(ui, false);
        }
        ui.add_space(9.);
        l.group(ui, "Complete underlying records", |ui| {
            ui.columns(3, |cols| {
                for (col, key) in cols.iter_mut().zip(keys) {
                    caption(col, key.to_uppercase());
                }
            });
            for (n, item) in self.items.iter().enumerate() {
                ui.separator();
                ui.columns(3, |cols| {
                    if cols[0].selectable_label(n == *index, &item.name).clicked() {
                        *index = n;
                        cols[0].ctx().request_discard("Refresh selected evidence and workspace together");
                    }
                    if !item.sub.is_empty() {
                        caption(&mut cols[0], &item.sub);
                    }
                    cols[1].label(&item.value);
                    cols[2].label(&item.state);
                });
            }
        });
        ui.add_space(10.);
        l.group(ui, "Decision context", |ui| {
            ui.label(&self.scope);
            system::note(ui, c, &self.note);
        });
        let evidence = |ui: &mut Ui| {
            for row in &self.records {
                ui.label(row);
            }
        };
        match self.mode {
            Sampling => l.group(ui, "All unsold holdings and sampling evidence", evidence),
            Degraded => l.group(ui, "Source diagnostics", evidence),
            _ => {
                ui.collapsing("Supporting evidence", evidence);
            }
        }
        open
    }
}

#[cfg(test)]
mod targeted_review {
    use super::*;

    fn view(gs: &GameState, mode: Activity) -> Instrument {
        let rows = facts::intelligence(gs, mode, &[], &Source::Offline, &Connections::default());
        Instrument::new(
            mode,
            Id::new("07R2"),
            String::new(),
            &rows,
            Some(gs),
            &[],
            &[],
            &[],
        )
    }

    #[test]
    fn survey_selection_uses_scan_identity_instead_of_short_labels() {
        use nexus_model::exploration::BodyKind;
        let mut gs = GameState::default();
        gs.location.system_address = 42;
        gs.location.system = "Sol".into();
        gs.exploration.enter_system(42, "Sol", None, nexus_journal::Timestamp(1));
        let sys = gs.exploration.systems.get_mut(&42).unwrap();
        for (id, gain) in [(1, 120), (2, 240), (3, 360)] {
            let body = sys.body_mut(id, "Sol A");
            body.has_scan = true;
            body.kind = if id == 3 { BodyKind::Unknown } else { BodyKind::Planet };
            body.value.mapped = gain;
            body.value.current = 0;
            body.planet_class = Some(format!("Class {id}"));
        }
        let survey = view(&gs, Survey);
        assert_eq!(survey.items.len(), 2);
        assert!(survey.items[0].sub.contains("Class 2"));
        assert!(survey.items[0].evidence.contains("Body 2"));
        assert!(survey.items[1].sub.contains("Class 1"));
        gs.exploration.systems.get_mut(&42).unwrap().body_mut(2, "Sol A").mapped = true;
        let refreshed = view(&gs, Survey);
        assert!(matches!(survey.handoff(1, &refreshed), Some(Action::SurveyBody(42, 1))));
        assert!(survey.handoff(0, &refreshed).is_none());
        assert_eq!(survey.destination(0, &refreshed), None);
        assert_eq!(survey.destination(1, &refreshed), Some(Page::Exploration));
        gs.location.system = "Another system".into();
        assert_eq!(survey.destination(1, &view(&gs, Survey)), None);
        gs.location.system = "Sol".into();
        gs.location.system_address = 99;
        assert_eq!(survey.destination(1, &view(&gs, Survey)), None);
    }

    #[test]
    fn docked_body_review_needs_current_system_and_keeps_exact_id() {
        use crate::objectives::opportunities::{Activity as Kind, ReviewTarget};
        let mut gs = GameState::default();
        gs.location.system_address = 42;
        gs.location.system = "Sol".into();
        gs.journal_arrival_in_session = true;
        gs.exploration.enter_system(42, "Sol", None, nexus_journal::Timestamp(1));
        gs.exploration.systems.get_mut(&42).unwrap().body_mut(7, "Sol A").has_scan = true;
        let offer = Opportunity { target: Some(ReviewTarget::Body(42,7)), activity: Kind::Map,
            id: "map/42/7".into(), destination: "Sol A".into(), action: "Review".into(),
            outcome: "Unknown".into(), requires: "Verify".into(), evidence: "Journal".into() };
        let build = |gs: &GameState| Instrument::new(Docked, Id::new("review"), String::new(), &[], Some(gs),
            &[&offer], &[], &[]);
        let shown = build(&gs);
        assert!(matches!(shown.handoff(0, &shown), Some(Action::SurveyBody(42,7))));
        gs.location.hyperspace = true;
        assert!(shown.handoff(0, &build(&gs)).is_none());
    }

    #[test]
    fn specialist_handoffs_follow_unique_unchanged_records() {
        use crate::objectives::opportunities::Activity as Kind;
        let gs = GameState::default();
        let offer = |activity, id: &str| Opportunity {
            target: None,
            activity, id: id.into(), destination: id.into(), action: "Review".into(),
            outcome: "Unknown".into(), requires: "Verify".into(), evidence: format!("Evidence for {id}"),
        };
        let map = offer(Kind::Map, "map/1/2");
        let sample = offer(Kind::Sample, "sample/1/3/4");
        let build = |offers: &[&Opportunity]| Instrument::new(
            Docked, Id::new("review"), String::new(), &[], Some(&gs), offers, &[], &[],
        );
        use crate::objectives::opportunities::ReviewTarget;
        let mut outlet = offer(Kind::Redeem, "station");
        outlet.target = Some(ReviewTarget::Outlet { market: 44, vista: false, cartography: true });
        let carto = build(&[&outlet]);
        assert!(matches!(carto.handoff(0, &carto), Some(Action::Outlet(Page::Exploration, 44, text, false)) if text.contains("station")));
        outlet.target = Some(ReviewTarget::Outlet { market: 44, vista: true, cartography: true });
        let dual = build(&[&outlet]);
        assert!(carto.handoff(0, &dual).is_none());
        assert!(matches!(dual.handoff(0, &dual), Some(Action::Outlet(Page::Exobiology, 44, _, true))));
        outlet.activity = Kind::Service;
        outlet.target = Some(ReviewTarget::Outlet { market: 22, vista: false, cartography: false });
        let service = build(&[&outlet]);
        assert!(matches!(service.handoff(0, &service), Some(Action::Outlet(Page::Fleet, 22, _, false))));
        let mut trade = offer(Kind::Trade, "same display");
        trade.target = Some(ReviewTarget::Good(32, "Gold".into()));
        let shown = build(&[&trade]);
        assert!(matches!(shown.handoff(0, &shown), Some(Action::MarketGood(32, good)) if good == "Gold"));
        trade.target = Some(ReviewTarget::Good(33, "Gold".into()));
        assert!(shown.handoff(0, &build(&[&trade])).is_none());
        let mut travel = offer(Kind::Travel, "remote");
        travel.target = Some(ReviewTarget::System("Alpha".into()));
        let review = build(&[&travel]);
        assert!(matches!(review.handoff(0, &review), Some(Action::ReviewDestination(s)) if s == "Alpha"));
        let snapshot = build(&[&map, &sample]);
        let current = build(&[&sample, &map]);
        let choice = Some((sample.id.as_str(), true));
        assert_eq!(snapshot.activity_row(choice), 1);
        assert_eq!(current.activity_row(choice), 0);
        let priority = current.clone().priority(Some("Current mission"));
        assert_eq!(priority.activity_row(choice), 1);
        assert_eq!(priority.destination(priority.activity_row(choice), &priority), Some(Page::Exobiology));
        assert_eq!(current.activity_row(Some((&sample.id, false))), usize::MAX);
        assert_eq!(build(&[&map]).activity_row(choice), usize::MAX);
        assert_eq!(build(&[&sample, &sample]).activity_row(choice), usize::MAX);
        assert_eq!(snapshot.destination(0, &current), Some(Page::Exploration));
        assert_eq!(snapshot.destination(1, &current), Some(Page::Exobiology));
        assert_eq!(snapshot.destination(2, &current), None);
        assert_eq!(snapshot.destination(1, &build(&[&map])), None);
        assert_eq!(snapshot.destination(1, &build(&[&sample, &sample])), None);
        let mut changed = sample.clone();
        changed.evidence = "New observations".into();
        assert_eq!(snapshot.destination(1, &build(&[&changed])), None);
        changed = sample.clone();
        changed.destination = "Another body".into();
        assert_eq!(snapshot.destination(1, &build(&[&changed])), None);
        let mut duplicate_evaluation = current.clone();
        duplicate_evaluation.items[0].ambiguous = true;
        assert_eq!(snapshot.destination(1, &duplicate_evaluation), None);
        let mut other = current.clone();
        other.identity = Id::new("another commander");
        assert_eq!(snapshot.destination(0, &other), None);
        assert_eq!(snapshot.destination(0, &view(&gs, Degraded)), None);
        let held = view(&gs, Redemption);
        assert_eq!(held.destination(0, &held), Some(Page::Exobiology));
        assert_eq!(held.destination(1, &held), Some(Page::Exploration));
    }

    #[test]
    fn docked_rows_keep_long_readiness_and_amounts_inside_separate_targets() {
        let mut instrument = view(&GameState::default(), Docked);
        let amount = "Estimated cartographic value 12,345 Cr before fees";
        let readiness = "Check the live pickup quote and hold, then sell the same cargo at the named station.";
        instrument.items = vec![
            Item::new("Redeem", "Station one", amount, "Verify docking access"),
            Item::new("Trade cargo", "Station two", "Margin · 100–200 Cr/h", readiness)
                .graphic(Graphic::Bar(1., Some(0.5))),
            Item::new("Third record", "Station three", "Unknown", "No verified quote"),
        ];
        for width in [240., 510.] {
            let mut screen = crate::interaction::Screen::new(width, 540.);
            let mut choice = None;
            let mut draw = |ui: &mut Ui| {
                let c = Colors::new(ui.ctx().theme(), Default::default(), false);
                if let Some(i) = instrument.draw(ui, c, None) { choice = Some(i); }
            };
            screen.settle(&mut draw);
            assert!(screen.rect(amount).bottom() < screen.rect("Station one").top());
            assert!(screen.rect(readiness).bottom() < screen.rect("Third record").top());
            screen.click(readiness, &mut draw);
            assert_eq!(choice, Some(1));
        }
    }

    #[test]
    fn sampling_keeps_other_bodies_in_holdings_only() {
        let mut gs = GameState::default();
        for (system_address, body, species, scan_type) in [
            (11, 1, "First", "Analyse"),
            (22, 2, "Other", "Analyse"),
            (11, 2, "Second", "Analyse"),
            (11, 2, "Active", "Sample"),
        ] {
            let scan = nexus_journal::events::ScanOrganic {
                system_address,
                body,
                species: species.into(),
                species_localised: Some(species.into()),
                scan_type: scan_type.into(),
                ..Default::default()
            };
            gs.exobio
                .on_scan_organic(&scan, Default::default(), None, "Same", "Same name", false);
        }
        gs.location.system_address = 11;
        gs.location.body_id = Some(2);
        let v = view(&gs, Sampling);
        assert_eq!(v.items.len(), 2);
        assert_eq!(v.items[0].value, "2 / 3");
        assert_eq!(v.items[1].name, "Second");
        assert!(matches!(v.handoff(1, &v), Some(Action::SampleRecord(11, 2, crate::pages::exobio::SampleReview::Held(..)))));
        assert!(matches!(v.handoff(0, &v), Some(Action::SampleRecord(11, 2, crate::pages::exobio::SampleReview::Chain(..)))));
        assert_eq!(v.aside, "1 complete here · 3 held overall");
        for key in ["11 / body 1", "22 / body 2", "11 / body 2"] {
            assert!(v.records.iter().any(|r| r.contains(key)));
        }
        gs.location.body_id = Some(1);
        let away = view(&gs, Sampling);
        assert_eq!(away.items.len(), 1);
        assert_eq!(away.items[0].state, "Recorded");
        assert!(!away.aside.contains("complete here"));
        assert!(v.destination(0, &away).is_none() && v.destination(1, &away).is_none());
        gs.location.body_id = Some(2);
        gs.exobio.current.as_mut().unwrap().system_address = 0;
        assert_eq!(view(&gs, Sampling).items.len(), 1);
        gs.exobio.current = None;
        assert_eq!(view(&gs, Sampling).items[0].value, "Unknown");
    }

    #[test]
    fn mixed_cargo_uses_each_commodity_on_one_scale() {
        use nexus_journal::companion::{MarketFile, MarketItem};
        let mut gs = GameState::default();
        gs.location.docked = true;
        gs.location.system = "Colonia".into();
        gs.location.system_address = 1;
        let station = gs.location.station.get_or_insert_default();
        station.market_id = 123;
        station.name = "Port".into();
        station.system = "Colonia".into();
        station.system_address = 1;
        let mut market = MarketFile {
            timestamp: nexus_journal::Timestamp(100),
            market_id: 123,
            star_system: "Colonia".into(),
            ..Default::default()
        };
        for (symbol, count, demand) in [("gold", 6, 8), ("silver", 3, 2)] {
            gs.inventory
                .cargo
                .items
                .push(nexus_model::inventory::CargoEntry {
                    symbol: symbol.into(),
                    name: symbol.into(),
                    count,
                    ..Default::default()
                });
            market.items.push(MarketItem {
                name: format!("${symbol}_name;"),
                demand: Some(demand),
                ..Default::default()
            });
        }
        gs.market = Some(market.into());
        let v = view(&gs, Trade);
        assert!(v.summary.starts_with("9 t"));
        assert!(matches!(v.items[0].graphic, Graphic::Bar(1.0, Some(0.75))));
        assert!(matches!(
            v.items[1].graphic,
            Graphic::Bar(0.25, Some(0.375))
        ));
        assert!(v.items[1].caution);
        let buyer = crate::finder::Buyer {
            symbol: "gold".into(), good: "gold".into(), held: 6, gross: 600, age: 90,
            quote: nexus_galaxy::CommodityHit {
                system: "Nearby".into(), station: "Port".into(), market_id: 456,
                system_id64: None, pos: None, distance_ly: Some(15.), station_type: None,
                dist_ls: None, max_pad: Some('L'), price: 100, quantity: 16, updated_unix: 1234,
                is_carrier: false, is_planetary: false, carrier_access: None, commodity: None,
            },
        };
        let combined = v.clone().comparison(None, &[buyer.clone()]);
        let mut refreshed = buyer.clone();
        refreshed.age += 60;
        let live = v.clone().comparison(None, &[refreshed.clone()]);
        assert_eq!(combined.destination(0, &live), Some(Page::Market));
        assert!(matches!(combined.handoff(0, &live), Some(Action::MarketGood(456, good)) if good == "gold"));
        assert!(combined.current(&combined.items[0], &live).unwrap().sub.contains("2 min ago"));
        assert_eq!(combined.destination(0, &v), None);
        let duplicate = v.clone().comparison(None, &[buyer.clone(), refreshed.clone()]);
        assert_eq!(combined.destination(0, &duplicate), None);
        assert!(combined.handoff(0, &duplicate).is_none());
        refreshed.symbol = "different".into();
        assert_eq!(combined.destination(0, &v.clone().comparison(None, &[refreshed])), None);
        let mut repriced = buyer;
        repriced.quote.price += 1;
        assert_eq!(combined.destination(0, &v.comparison(None, &[repriced])), None);
        assert_eq!(combined.items.len(), 3);
        assert!(combined.items[0].name.contains("gold"));
        assert!(matches!(combined.items[0].graphic, Graphic::Bar(1., Some(0.375))));
        assert!(matches!(combined.items[1].graphic, Graphic::Bar(0.5, Some(0.375))));
        assert!(combined.items[0].evidence.contains("estimated gross 600 Cr"));
        assert!(combined.items[2].caution);
        std::sync::Arc::make_mut(gs.market.as_mut().unwrap()).items[0].demand = Some(0);
        assert_eq!(view(&gs, Trade).items[0].state, "No demand");
        std::sync::Arc::make_mut(gs.market.as_mut().unwrap()).items[0].demand = None;
        assert_eq!(view(&gs, Trade).items[0].state, "Demand unverified");
        assert_eq!(view(&gs, Degraded).items[2].value, "Recorded");
    }

    #[test]
    fn travel_distinguishes_retained_local_and_unknown_transit() {
        let mut gs = GameState::default();
        gs.location.system = "Retained Sol".into();
        gs.departure = Some("Old dock".into());
        let unconfirmed = view(&gs, Travel);
        assert_eq!(unconfirmed.summary, "Location unconfirmed");
        assert!(!unconfirmed.retained(&gs).scope.contains("Retained Sol"));
        assert!(!unconfirmed.records.join(" ").contains("Old dock"));
        gs.journal_arrival_in_session = true;
        assert_eq!(view(&gs, Travel).summary, "Local flight");
        gs.location.hyperspace = true;
        assert_eq!(view(&gs, Travel).summary, "In transit · destination unknown");
    }

    #[test]
    fn combat_claim_links_follow_session_and_settlement() {
        let mut gs = GameState::default();
        gs.session.start = nexus_journal::Timestamp(1);
        gs.financial.session_bonds.awarded = 500;
        let before = view(&gs, Combat);
        let i = before.items.iter().position(|r| r.bond == Some(true)).unwrap();
        assert!(matches!(before.handoff(i, &before), Some(Action::CombatClaims(Some(true)))));
        gs.financial.session_bonds.redeemed = 500;
        assert!(before.handoff(i, &view(&gs, Combat)).is_none());
    }

    #[test]
    fn receipts_follow_their_specialist_after_the_display_limit() {
        let mut gs = GameState::default();
        for n in 1..=6 {
            gs.exploration.sales.push(nexus_model::exploration::DataSale {
                ts: nexus_journal::Timestamp(n), systems: 1, earnings: 250,
            });
        }
        gs.exobio.sales.push((nexus_journal::Timestamp(6), 250));
        let snapshot = view(&gs, Redemption);
        assert_eq!(snapshot.items.len(), 9);
        assert_eq!(snapshot.destination(7, &snapshot), Some(Page::Exploration));
        assert_eq!(snapshot.destination(8, &snapshot), Some(Page::Exobiology));
        assert!(matches!(snapshot.handoff(0, &snapshot), Some(Action::Holdings(Page::Exobiology))));
        assert!(matches!(snapshot.handoff(1, &snapshot), Some(Action::Holdings(Page::Exploration))));
        assert!(matches!(snapshot.handoff(7, &snapshot), Some(Action::Receipt(Page::Exploration, nexus_journal::Timestamp(2), 250))));
        assert!(matches!(snapshot.handoff(8, &snapshot), Some(Action::Receipt(Page::Exobiology, nexus_journal::Timestamp(6), 250))));
        gs.exobio.sales.push((nexus_journal::Timestamp(6), 250));
        assert!(snapshot.handoff(8, &view(&gs, Redemption)).is_none());
        gs.exobio.sales.clear();
        assert_eq!(snapshot.destination(8, &view(&gs, Redemption)), None);
    }

    #[test]
    fn transferred_cargo_retires_buyers_and_resource_links_until_snapshot() {
        use nexus_journal::{Event, EventCtx, Timestamp};
        let mut gs = GameState::default();
        gs.inventory.cargo.adjust("gold", None, 3, None);
        let before = view(&gs, Mining);
        assert_eq!(crate::finder::sellable_hold(&gs).len(), 1);
        let feed = |gs: &mut GameState, name: &str, line: &str, ts| {
            gs.apply(&EventCtx { ts: Timestamp(ts), name, line, live: false },
                &Event::parse(name, line).unwrap(), &mut nexus_model::Alerts::default());
        };
        feed(&mut gs, "CargoTransfer", r#"{"Transfers":[{"Type":"Gold","Count":1,"Direction":"ToCarrier"}]}"#, 10);
        assert!(crate::finder::sellable_hold(&gs).is_empty());
        assert!(before.handoff(0, &view(&gs, Mining)).is_none());
        assert_eq!(view(&gs, Trade).aside, "Hold unconfirmed");
        feed(&mut gs, "Cargo", r#"{"Vessel":"Ship","Inventory":[{"Name":"Gold","Count":2}]}"#, 11);
        assert_eq!(crate::finder::sellable_hold(&gs)[0].2, 2);
    }

    #[test]
    fn selected_resource_uses_symbol_and_never_implies_refinery_levels() {
        let mut gs = GameState::default();
        for symbol in ["gold", "silver"] {
            gs.inventory.cargo.items.push(nexus_model::inventory::CargoEntry {
                name: "Same label".into(), symbol: symbol.into(), count: 2, ..Default::default()
            });
        }
        let mut prior = nexus_model::mining::MiningSession::default();
        prior.by_symbol.insert("silver".into(), 7);
        gs.mining.history.push(prior);
        let historical = view(&gs, Mining);
        assert!(!historical.items[0].evidence.contains("7 t refined"));
        assert!(historical.items[1].evidence.contains("Last recorded session"));
        assert!(historical.items[1].evidence.contains("7 t refined"));
        assert!(matches!(historical.handoff(1, &historical), Some(Action::Resource(s)) if s == "silver"));
        assert_eq!(historical.items[2].value, "Unknown");
        gs.mining.session = Some(Default::default());
        let current = view(&gs, Mining);
        assert!(!current.items[1].evidence.contains("7 t refined"));
        assert_eq!(historical.destination(1, &current), None);
    }

    #[test]
    fn local_flight_uses_departure_without_arrival_prompts() {
        let mut gs = GameState::default();
        gs.departure = Some("Origin".into());
        let v = view(&gs, Travel);
        assert!(v.items.iter().any(|i| i.sub == "Origin"));
        assert!(!v.records.iter().any(|r| r.contains("unverified")));
    }

    #[test]
    fn degraded_retains_diagnostics_without_asserting_live_coverage() {
        let gs = GameState::default();
        let v = view(&gs, Degraded);
        assert_eq!(
            v.items.iter().map(|i| i.name.as_str()).collect::<Vec<_>>(),
            ["Exobiology", "Exploration", "Trading", "Mining"]
        );
        for (index, page) in [Page::Exobiology, Page::Exploration, Page::Market, Page::Mining].into_iter().enumerate() {
            assert_eq!(v.destination(index, &v), Some(page));
        }
        assert!(v.items.iter().all(|i| i.value == "Unknown"));
        assert!(v.records.iter().any(|r| r.contains("Last event")));
    }
}
