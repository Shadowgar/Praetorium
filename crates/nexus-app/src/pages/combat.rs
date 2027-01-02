//! Combat: where a commander can fight legally near them, and how.
//!
//! "Fights near you" lists the wars and civil wars (elections on request) around the commander from the galaxy
//! database, nearest first: the game's own conflict list where a system's last report carried it (who fights whom,
//! what's at stake, the days each side has won), otherwise what the faction states say. "How to fight legally"
//! explains, in plain words, what the game counts as a crime and where killing isn't one. Nothing here goes online.

use crate::jobs::Slot;
use crate::theme::{display, pal, size};
use crate::widgets::{self, badge, card, card_tinted, cards, empty, footnote, icon_button, primary_button, section};
use egui::{Color32, RichText, Ui};
use egui_phosphor::regular as icon;
use nexus_galaxy::{ConflictHit, ConflictKind, ConflictQuery, ConflictScan, ConflictSide, ConflictStatus, GalaxyDb};
use nexus_journal::Timestamp;
use nexus_model::GameState;
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tab {
    #[default]
    Fights,
    Encounters,
    Guide,
}

/// How far to look.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Range {
    Ly25,
    Ly50,
    #[default]
    Ly100,
    Ly250,
    Anywhere,
}

impl Range {
    fn ly(self) -> Option<f64> {
        match self {
            Range::Ly25 => Some(25.0),
            Range::Ly50 => Some(50.0),
            Range::Ly100 => Some(100.0),
            Range::Ly250 => Some(250.0),
            Range::Anywhere => None,
        }
    }
}

/// How old a system's last report may be.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Fresh {
    Day,
    #[default]
    ThreeDays,
    Week,
}

impl Fresh {
    fn secs(self) -> i64 {
        match self {
            Fresh::Day => 86_400,
            Fresh::ThreeDays => 3 * 86_400,
            Fresh::Week => 7 * 86_400,
        }
    }

    fn words(self) -> &'static str {
        match self {
            Fresh::Day => "the last 24 hours",
            Fresh::ThreeDays => "the last 3 days",
            Fresh::Week => "the last 7 days",
        }
    }
}

/// The search choices, remembered with the window's state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct CombatPrefs {
    pub range: Range,
    pub fresh: Fresh,
    pub elections: bool,
}

impl CombatPrefs {
    fn id() -> egui::Id {
        egui::Id::new("combat-prefs")
    }

    fn load(ui: &Ui) -> CombatPrefs {
        ui.data_mut(|d| *d.get_persisted_mut_or_default::<CombatPrefs>(Self::id()))
    }

    fn store(self, ui: &Ui) {
        ui.data_mut(|d| d.insert_persisted(Self::id(), self));
    }
}

/// What the shown list answers.
#[derive(Debug, Clone, PartialEq)]
struct Asked {
    system: String,
    address: u64,
    pos: Option<[f64; 3]>,
    prefs: CombatPrefs,
}

pub struct CombatUi {
    pub claim_kind: Option<bool>,
    reveal_claims: bool,
    pub tab: Tab,
    scan: Slot<Result<ConflictScan, String>>,
    asked: Option<(Asked, Instant)>,
}

impl CombatUi {
    pub(crate) fn inspect_claims(&mut self, kind: Option<bool>) {
        self.tab = Tab::Encounters;
        self.claim_kind = kind;
        self.reveal_claims = true;
    }

    pub fn retire_commander_results(&mut self) {
        self.reveal_claims = false;
        self.claim_kind = None;
        self.scan = Slot::default();
        self.asked = None;
    }

    /// `tab` from the command line (`guide` opens How to fight legally).
    pub fn new(tab: Option<&str>) -> CombatUi {
        CombatUi { claim_kind: None, reveal_claims: false, tab: if tab == Some("guide") { Tab::Guide } else { Tab::Fights }, scan: Slot::default(), asked: None }
    }
}

/// What the page asks the app to do.
pub enum CombatAction {
    ReviewLoadout,
    /// Plot a route to this system (Navigation).
    PlotTo(String),
}

/// How often the list is asked again while the page is open: the live feed keeps adding reports.
const REFRESH: Duration = Duration::from_secs(60);

pub fn show(ui: &mut Ui, gs: &GameState, db: Option<&GalaxyDb>, feed: crate::market::EddnReception, st: &mut CombatUi) -> Option<CombatAction> {
    let reveal = std::mem::take(&mut st.reveal_claims);
    st.scan.tick_result();
    if let Some(t) = widgets::tabs(ui, st.tab, &[(Tab::Fights, "Fights near you"), (Tab::Encounters, "Session claims"), (Tab::Guide, "How to fight legally")]) {
        st.tab = t;
    }
    if st.tab == Tab::Encounters && ui.link("Review combat loadout in Fleet").on_hover_text("Keeps an open plan. Otherwise starts with the current ship, if recorded.").clicked() {
        return Some(CombatAction::ReviewLoadout);
    }
    ui.add_space(10.0);
    match st.tab {
        Tab::Fights => fights(ui, gs, db, feed, st),
        Tab::Encounters => {
            encounters(ui, gs, &mut st.claim_kind, reveal);
            None
        }
        Tab::Guide => {
            guide(ui, gs);
            None
        }
    }
}

use crate::widgets::credits;
use nexus_model::finance::Claims;

pub(crate) fn claim(c: &Claims) -> String {
    let recorded = if c.awarded > 0 {
        format!("{} awarded since last settlement", credits(c.awarded))
    } else {
        "No new award recorded".into()
    };
    let paid = if c.redeemed > 0 {
        format!(" · {} redeemed in records", credits(c.redeemed))
    } else {
        String::new()
    };
    format!(
        "{recorded}{paid}{}",
        if c.uncertain {
            " · residual unknown"
        } else {
            ""
        }
    )
}

#[derive(Debug, PartialEq)]
struct Encounter {
    at: Timestamp,
    bond: bool,
    redeemed: bool,
    amount: i64,
    ship: Option<u64>,
}

fn records(gs: &GameState, filter: Option<bool>) -> Vec<Encounter> {
    use nexus_model::history::{Deed, LedgerCategory};
    let awards = gs.session_deeds().filter_map(|d| {
        let Deed::Kill { reward, bond } = d.deed else { return None };
        Some(Encounter { at: d.ts, bond, redeemed: false, amount: reward, ship: d.ship })
    });
    let receipts = gs.session_ledger().filter_map(|e| {
        let bond = match e.category {
            LedgerCategory::Bounties => false,
            LedgerCategory::CombatBonds => true,
            _ => return None,
        };
        Some(Encounter { at: e.ts, bond, redeemed: true, amount: e.amount, ship: None })
    });
    let mut rows: Vec<_> = awards.chain(receipts).filter(|e| filter.is_none_or(|b| b == e.bond)).collect();
    rows.sort_by_key(|e| std::cmp::Reverse(e.at));
    rows
}

fn costs_and_contracts(ui: &mut Ui, gs: &GameState, now: Timestamp) {
    use nexus_model::{history::LedgerCategory as C, finance::Purpose};
    let mut amounts = [0i64; 6];
    let mut unknown = 0;
    for entry in gs.session_ledger() {
        let index = match entry.category {
            C::Repairs => 0,
            C::Ammo => 1,
            C::Rebuy => 2,
            C::Fines => 3,
            _ if entry.purpose == Purpose::DeliveryFee => 4,
            C::Missions if entry.amount > 0 => 5,
            _ => continue,
        };
        if entry.amount == 0 { unknown += 1; }
        if index == 5 || entry.amount < 0 {
            amounts[index] = amounts[index].saturating_add(entry.amount.saturating_abs());
        }
    }
    ui.collapsing("Session costs and mission receipts", |ui| {
        footnote(ui, "All activities in this session. No combat profit is inferred. Restock can include limpets and vehicles.");
        for (label, value) in ["Repairs", "Ammo and restock", "Rebuys", "Fines and bounties paid", "Delivery fees", "Mission payments"]
            .into_iter().zip(amounts)
        {
            ui.horizontal_wrapped(|ui| {
                ui.label(label);
                ui.strong(if value > 0 { credits(value) } else { "None recorded".into() });
            });
        }
        if unknown > 0 { ui.label(format!("{unknown} events without a confirmed amount")); }
    });
    let mut missions = gs.missions.active.values().filter(|m| m.is_massacre() && !m.redirected
        && m.expiry.is_none_or(|expiry| expiry > now)).peekable();
    if missions.peek().is_some() {
        ui.collapsing("Pending massacre rewards", |ui| {
            footnote(ui, "Local kill estimates can overlap. These offers are excluded from receipts until the journal reports completion.");
            for m in missions {
                let reward = m.reward.filter(|r| *r > 0).map_or_else(|| "Reward unknown".into(), credits);
                let expiry = m.expiry.map_or_else(|| "Deadline unknown".into(), |t| t.to_local_string("Due %d %b %H:%M"));
                ui.label(format!("{} · {} · {} · {reward} · {expiry}", m.title, m.faction, m.destination_system.as_deref().unwrap_or("Destination unknown")));
                if m.kills_remaining() == 0 { ui.label("Estimated target reached. Check the mission panel."); }
                else { ui.label(format!("Estimated remaining · {}", m.kills_remaining())); }
            }
        });
    }
}

/// Rows are newest first. Exclude isolated kills and long gaps from the
/// observed cadence, and keep the entire recorded wall interval separately.
fn pace(rows: &[Encounter], start: Timestamp, end: Timestamp, gap: i64) -> (u64, i64, u64, i64) {
    let mut previous: Option<Timestamp> = None;
    let (mut count, mut intervals, mut seconds) = (0, 0, 0i64);
    for row in rows.iter().filter(|r| !r.redeemed && r.at >= start && r.at <= end) {
        count += 1;
        if let Some(later) = previous {
            let elapsed = later.secs_since(row.at);
            if elapsed > 0 && elapsed <= gap {
                intervals += 1;
                seconds = seconds.saturating_add(elapsed);
            }
        }
        previous = Some(row.at);
    }
    (count, end.secs_since(start).max(0), intervals, seconds)
}

fn pacing(ui: &mut Ui, gs: &GameState, rows: &[Encounter]) {
    ui.collapsing("Encounter pace and planning assumptions", |ui| {
        let id = ui.id().with((&gs.cmdr.fid, gs.session.start));
        let (mut gap, mut travel, mut collection) = ui.data_mut(|data| data.get_temp::<(i64, i64, i64)>(id)).unwrap_or((5, 0, 0));
        ui.horizontal_wrapped(|ui| {
            ui.label("Count gaps up to");
            ui.add(egui::DragValue::new(&mut gap).range(1..=60).suffix(" min"));
        });
        let (n, wall, intervals, active) = pace(rows, gs.session.start, gs.session.end.unwrap_or(gs.last_event), gap * 60);
        if wall > 0 {
            ui.label(format!("{n} encounters · {:.1} recorded minutes · {:.1} per wall hour", wall as f64 / 60.0, n as f64 * 3600.0 / wall as f64));
        }
        if active > 0 {
            ui.label(format!("{intervals} short gaps · {:.1} estimated active minutes · {:.1} intervals per active hour",
                active as f64 / 60.0, intervals as f64 * 3600.0 / active as f64));
            ui.horizontal_wrapped(|ui| {
                ui.label("Travel");
                ui.add(egui::DragValue::new(&mut travel).range(0..=1440).suffix(" min"));
                ui.label("Collection and turn-in");
                ui.add(egui::DragValue::new(&mut collection).range(0..=1440).suffix(" min"));
            });
            for stack in gs.missions.massacre_stacks_at(gs.session.end.unwrap_or_else(Timestamp::now)) {
                if stack.kills_remaining <= 0 { continue; }
                let minutes = |seconds: i64, events: u64| seconds as f64 * stack.kills_remaining as f64 / (60.0 * events as f64) + (travel + collection) as f64;
                let a = minutes(active, intervals);
                let b = minutes(wall, n);
                ui.label(format!("{} · {:.0}–{:.0} min for {} eligible kills at these two rates", stack.target_faction, a.min(b), a.max(b), stack.kills_remaining));
            }
        } else {
            ui.label("Two distinct encounter times inside the gap limit are needed for active pace.");
        }
        footnote(ui, "Uses the selected award types through the last journal observation. The estimate assumes each future kill qualifies. Travel and collection start at zero. Check target eligibility and deadlines in Missions.");
        ui.data_mut(|data| data.insert_temp(id, (gap, travel, collection)));
    });
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct TargetScan {
    pub at: Timestamp,
    pub title: String,
    pub legal: String,
    pub stage: String,
    pub faction: Option<String>,
    pub mission: Option<String>,
    pub shields: Option<bool>,
}

pub(crate) fn target_scan(gs: &GameState, now: Timestamp) -> Option<TargetScan> {
    use nexus_journal::companion::{flags, ReportedVehicle};
    let (at, scan) = gs.ship_target.as_ref()?;
    let system = crate::station::departure(gs)?;
    if !scan.target_locked || !gs.in_own_main_ship() || !gs.journal_arrival_in_session
        || *at < gs.location.last_arrival.max(gs.session.start) || at.is_zero()
        || !(0..=crate::core::cockpit::RECENT_SECONDS).contains(&now.secs_since(*at))
    { return None; }
    let faction = scan.faction.clone().filter(|s| !s.trim().is_empty());
    let mission = faction.as_ref().and_then(|target| {
        let mut related = gs.missions.active.values().filter(|m| m.is_massacre() && !m.details_unknown
            && !m.redirected && m.accepted <= *at && m.expiry.is_some_and(|t| t > now)
            && !m.faction.trim().is_empty() && m.target_faction.as_ref() == Some(target)
            && m.destination_system.as_deref().is_some_and(|s| s.eq_ignore_ascii_case(system))
            && m.target.as_ref().is_none_or(|pilot| Some(pilot) == scan.pilot_name.as_ref()));
        let m = related.next()?;
        if related.next().is_some() { return Some("Several possible missions · verify in Missions".into()); }
        Some(if m.target_reached() { "Estimated count reached · verify hand-in".into() }
            else { format!("Possible mission · {} kills left by estimate", m.kills_remaining()) })
    });
    let shields = gs.status.as_ref().filter(|s| s.reported_vehicle() == ReportedVehicle::MainShip
        && s.timestamp >= gs.location.last_arrival.max(gs.session.start) && s.timestamp > gs.fleet.measurements.since
        && (0..=crate::core::cockpit::RECENT_SECONDS).contains(&now.secs_since(s.timestamp)))
        .map(|s| s.has(flags::SHIELDS_UP));
    let title = scan.ship_localised.as_ref().or(scan.ship.as_ref()).filter(|s| !s.trim().is_empty())
        .cloned().unwrap_or_else(|| "Ship unknown".into());
    Some(TargetScan {
        at: *at, title, faction, mission, shields,
        legal: scan.legal_status.clone().filter(|s| !s.is_empty()).unwrap_or_else(|| "Legal status unknown".into()),
        stage: scan.scan_stage.map_or_else(|| "Stage unknown".into(), |s| format!("Scan stage {s}")),
    })
}

fn encounters(ui: &mut Ui, gs: &GameState, filter: &mut Option<bool>, reveal: bool) {
    let area = egui::ScrollArea::vertical().id_salt(("combat-claims", gs.session.start, *filter));
    let area = if reveal { area.vertical_scroll_offset(0.) } else { area };
    area.show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            for (value, label) in [(None, "All claims"), (Some(false), "Bounties"), (Some(true), "Combat bonds")] {
                ui.selectable_value(filter, value, label);
            }
        });
        if gs.session.start.is_zero() { ui.label("Waiting for a journal session."); return; }
        if let Some(target) = target_scan(gs, Timestamp::now()) {
            card(ui, "Latest target scan", |ui| {
                ui.label(format!("{} · {} · {} · {}", target.at.to_local_string("%H:%M:%S"), target.title, target.stage, target.legal));
                if let Some(faction) = target.faction { ui.label(faction); }
                if let Some(progress) = target.mission { ui.label(progress); }
                footnote(ui, "Verify the current target and legal status in game. A scan does not confirm mission credit.");
            });
        } else { footnote(ui, "No recent confirmed target lock."); }
        for (bond, label, data) in [(false, "Bounties", &gs.financial.session_bounties), (true, "Combat bonds", &gs.financial.session_bonds)] {
            if filter.is_none_or(|v| v == bond) {
                card(ui, label, |ui| { ui.label(claim(data)); });
            }
        }
        footnote(ui, "Awards record encounters. Only redeemed vouchers count as cash. A redemption may cover several factions or earlier sessions. Verify claims and contract progress in game.");
        if *filter != Some(false) && !gs.financial.conflict_awards.is_empty() {
            ui.collapsing("Bond factions this session", |ui| {
                for award in gs.financial.conflict_awards.iter().rev() {
                    ui.label(format!("{} · {} · {} against {} · {}", award.at.to_local_string("%H:%M:%S"),
                        award.system, award.issuer, award.victim, credits(award.reward)));
                }
                footnote(ui, "Only awards with confirmed system and both factions appear here. See the local faction report for conflicts.");
            });
        }
        costs_and_contracts(ui, gs, gs.session.end.unwrap_or_else(Timestamp::now));
        let rows = records(gs, *filter);
        pacing(ui, gs, &rows);
        if rows.is_empty() { ui.label("No matching events recorded in this session."); }
        for row in rows {
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                ui.label(row.at.to_local_string("%d %b %H:%M:%S"));
                ui.strong(if row.bond { "Combat bond" } else { "Bounty" });
                ui.label(if row.redeemed { "Redeemed" } else { "Awarded" });
                ui.label(if row.amount > 0 { credits(row.amount) } else { "Amount unconfirmed".into() });
                if let Some(ship) = row.ship { ui.label(format!("Ship {ship}")); }
            });
        }
    });
}

#[test]
fn encounter_records_bound_sessions_and_do_not_assign_receipts_to_kills() {
    use nexus_model::history::{Deed, DeedRecord, LedgerEntry, LedgerCategory};
    let mut gs = GameState::default();
    gs.session.start = Timestamp(5);
    gs.session.end = Some(Timestamp(10));
    for t in [4, 5, 7, 11] {
        gs.history.deeds.push(DeedRecord { ts: Timestamp(t), deed: Deed::Kill { reward: 100, bond: t == 7 }, ship: Some(8) });
    }
    gs.history.ledger.push(LedgerEntry { ts: Timestamp(10), ship: Some(9), category: LedgerCategory::Bounties,
        amount: 450, note: String::new(), purpose: Default::default() });
    let bounty = records(&gs, Some(false));
    assert_eq!(bounty.len(), 2);
    assert!(bounty[0].redeemed && bounty[0].ship.is_none() && bounty[0].amount == 450);
    assert_eq!(bounty[1].ship, Some(8));
    assert_eq!(records(&gs, Some(true)).len(), 1);
    let all = records(&gs, None);
    assert_eq!(all.len(), 3);
    assert_eq!(pace(&all, Timestamp(5), Timestamp(10), 2), (2, 5, 1, 2));
    assert_eq!(pace(&all, Timestamp(5), Timestamp(10), 1), (2, 5, 0, 0));
}

fn fights(ui: &mut Ui, gs: &GameState, db: Option<&GalaxyDb>, feed: crate::market::EddnReception, st: &mut CombatUi) -> Option<CombatAction> {
    let mut action = None;
    here(ui, gs);
    footnote(ui, feed.label());

    let mut prefs = CombatPrefs::load(ui);
    let before = prefs;
    filters(ui, &mut prefs);
    if prefs != before {
        prefs.store(ui);
    }

    if crate::station::departure(gs).is_none() {
        st.retire_commander_results();
        footnote(ui, if gs.location.hyperspace {
            "In transit · nearby conflict search resumes after arrival."
        } else {
            "Nearby conflict search resumes when the journal confirms your system."
        });
        return None;
    }
    let Some(db) = db else {
        st.retire_commander_results();
        empty(ui, icon::DATABASE, "The galaxy database isn't open", "Wars are looked up in Praetorium's galaxy database, which couldn't be opened. Market › Database says why.");
        return action;
    };
    let asked = Asked { system: gs.location.system.clone(), address: gs.location.system_address, pos: crate::station::departure_pos(gs), prefs };
    if st.asked.as_ref().is_some_and(|(a, _)| *a != asked) {
        st.retire_commander_results();
    }
    let failed = matches!(&st.scan.last, Some(Err(_)));
    let retry = failed && widgets::button(ui, "Retry search").clicked();
    let stale = st.asked.is_none() || retry || (!failed && st.asked.as_ref().is_some_and(|(_, at)| at.elapsed() >= REFRESH));
    if stale && !st.scan.busy() && !asked.system.is_empty() {
        let (db, system, address, pos) = (db.clone(), asked.system.clone(), asked.address, asked.pos);
        // A previous scan can be outside the selected age window during refresh.
        st.scan.last = None;
        st.scan.run(ui.ctx(), move || {
            let origin = match pos {
                Some(p) => Some(p),
                None if address != 0 => db.system_by_id(address).map_err(|e| e.to_string())?
                    .filter(|s| s.name.eq_ignore_ascii_case(&system))
                    .and_then(|s| s.pos),
                None => None,
            }.ok_or_else(|| format!("Praetorium doesn't know where {system} is yet."))?;
            let q = ConflictQuery { origin, max_distance_ly: prefs.range.ly(), since_unix: Timestamp::now().0 - prefs.fresh.secs(), elections: prefs.elections, limit: 60 };
            db.conflicts_near(&q).map_err(|e| e.to_string())
        });
        st.asked = Some((asked, Instant::now()));
    }
    ui.ctx().request_repaint_after(REFRESH);

    ui.add_space(6.0);
    match &st.scan.last {
        None if gs.location.system.is_empty() => empty(ui, icon::CROSSHAIR, "Where are you?", "Praetorium finds the fights nearest to you once the game says where you are: start the game, or jump once."),
        None => {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(RichText::new("Looking for wars near you…").color(pal::dim()));
            });
        }
        Some(Err(e)) => empty(ui, icon::WARNING, "Couldn't look for wars", e),
        Some(Ok(scan)) => {
            if let Some(a) = list(ui, gs, scan, prefs) {
                action = Some(a);
            }
        }
    }
    action
}

/// The bar of search choices.
fn filters(ui: &mut Ui, prefs: &mut CombatPrefs) {
    let range = [(Range::Ly25, "25 ly"), (Range::Ly50, "50 ly"), (Range::Ly100, "100 ly"), (Range::Ly250, "250 ly"), (Range::Anywhere, "Anywhere")];
    let ages = [(Fresh::Day, "24 h"), (Fresh::ThreeDays, "3 days"), (Fresh::Week, "7 days")];
    let segment = |s: &str| widgets::line_width(ui, s, display(size::CALLOUT)) + 22.0;
    let widths = [range.iter().map(|(_, t)| segment(t)).sum(), ages.iter().map(|(_, t)| segment(t)).sum(), segment("Elections") + 54.0];
    widgets::measured_rows(ui, &widths, |ui, i| match i {
        0 => {
            widgets::th(ui, "Within");
            widgets::segmented(ui, &mut prefs.range, &range);
        }
        1 => {
            widgets::th(ui, "Reported in");
            widgets::segmented(ui, &mut prefs.fresh, &ages);
        }
        _ => {
            widgets::th(ui, "Include");
            widgets::toggle(ui, &mut prefs.elections, "Elections")
                .on_hover_text("Elections have no conflict zones: they're won with missions, trade and other peaceful work for a faction. Off, the list shows only wars and civil wars, the fights.");
        }
    });
}

/// The list of fights, then what it's based on.
fn list(ui: &mut Ui, gs: &GameState, scan: &ConflictScan, prefs: CombatPrefs) -> Option<CombatAction> {
    let mut action = None;
    // The current system is shown above, from the journal, unless someone has reported it since you arrived.
    let journal = gs.location.info.updated.0;
    let local = |hit: &ConflictHit| {
        if hit.system_id64 != 0 && gs.location.system_address != 0 {
            hit.system_id64 == gs.location.system_address
        } else {
            !hit.system.trim().is_empty() && hit.system.eq_ignore_ascii_case(&gs.location.system)
        }
    };
    let hits: Vec<&ConflictHit> = scan.hits.iter().filter(|h| !local(h) || h.updated_unix > journal).collect();
    let here = scan.hits.len() > hits.len();
    let within = match prefs.range.ly() {
        Some(ly) => format!("within {ly:.0} ly"),
        None => "anywhere".to_string(),
    };
    if hits.is_empty() {
        let other = if here { " other" } else { "" };
        let what = if prefs.elections { format!("No{other} wars, civil wars or elections") } else { format!("No{other} wars or civil wars") };
        // The current system, at war, is among those reported.
        let reported = scan.systems_reported.saturating_sub(usize::from(here));
        let hint = if reported == 0 {
            format!(
                "No{other} populated system {within} has been reported in {}. Try looking further or allowing older reports.",
                prefs.fresh.words()
            )
        } else {
            format!(
                "None of the{other} {} populated systems reported {within} in {} has {}. Look further, or allow older reports: a war lasts days, so a report from yesterday is still worth a look.",
                nexus_data::names::group_digits(reported as i64),
                prefs.fresh.words(),
                if prefs.elections { "a war or an election" } else { "a war" }
            )
        };
        let heading = if reported == 0 { format!("No{other} system reports {within}") } else { format!("{what} reported {within}") };
        empty(ui, icon::CROSSHAIR, &heading, &hint);
    } else {
        let systems = {
            let mut ids: Vec<u64> = hits.iter().map(|h| h.system_id64).collect();
            ids.dedup();
            ids.len()
        };
        let (one, many) = if prefs.elections { ("conflict", "conflicts") } else { ("fight", "fights") };
        // Found in all, without the current system's (shown above).
        let total = scan.total - (scan.hits.len() - hits.len());
        let title = if total > hits.len() {
            format!("The {} nearest of {} {many} {within}", hits.len(), nexus_data::names::group_digits(total as i64))
        } else {
            format!("{} {} in {} {} {within}, nearest first", hits.len(), if hits.len() == 1 { one } else { many }, systems, if systems == 1 { "system" } else { "systems" })
        };
        section(ui, &title);
        cards(ui, 2, 430.0, |c| {
            for hit in &hits {
                c.add(|ui| {
                    if let Some(a) = fight_card(ui, hit, if local(hit) { Report::LocalDatabase } else { Report::Nearby }) {
                        action = Some(a);
                    }
                });
            }
        });
    }
    ui.add_space(10.0);
    let note = format!(
        "From the reports of players' game clients that Praetorium receives from EDDN while it runs, and your own journal: {} populated systems {within} reported in {}. \
         A system nobody has visited since a war began, or since it ended, shows its last report, so check the system in the game's galaxy map before a long trip. \
         Days won, sides and stakes come from the game's own list of a system's conflicts; where Praetorium has only the factions' states (reports stored by an \
         earlier version, a Spansh dump), the card says the score isn't reported.",
        nexus_data::names::group_digits(scan.systems_reported as i64),
        prefs.fresh.words()
    );
    footnote(ui, &note);
    action
}

fn kind_tip(k: ConflictKind) -> &'static str {
    match k {
        ConflictKind::War => "Two factions fight over the system's assets (at least one of them came from another system), in conflict zones in space and at settlements.",
        ConflictKind::CivilWar => "Two of the system's own factions fight over its assets, in conflict zones in space and at settlements.",
        ConflictKind::Election => "No fighting and no conflict zones: an election is won with missions, trade, exploration data and other peaceful work.",
    }
}

/// The colour of a kind of conflict.
fn kind_color(k: ConflictKind) -> Color32 {
    match k {
        ConflictKind::War => pal::bad(),
        ConflictKind::CivilWar => pal::warn(),
        ConflictKind::Election => pal::blue(),
    }
}

/// A conflict's status badge: words, colour and what it means.
fn status_badge(status: ConflictStatus) -> (&'static str, Color32, &'static str) {
    match status {
        ConflictStatus::Active => ("Active", pal::good(), "Being fought now: each day goes to the side that did more for itself."),
        ConflictStatus::Pending => (
            "Pending",
            pal::warn(),
            "Declared, not started: the fighting begins after a short wait. Frontier doesn't say how long; players report one to three days.",
        ),
        ConflictStatus::Ended => ("Ended", pal::faint(), "Over: the factions are recovering from it, and its conflict zones are gone."),
    }
}

/// How a conflict is decided, for the days-won dots.
const DAYS_TIP: &str = "A conflict lasts up to seven days. Each day goes to the side that did more for itself (conflict zones won, bonds, missions), and it ends early once the other side can no longer catch up: usually when one side has won four days. Even days won at the end is a draw.";

/// One fight: what, where, who, the score, and a route there.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Report {
    Journal,
    LocalDatabase,
    Nearby,
}

fn fight_card(ui: &mut Ui, hit: &ConflictHit, report: Report) -> Option<CombatAction> {
    let mut action = None;
    widgets::card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            badge(ui, hit.kind.label(), kind_color(hit.kind)).on_hover_text(kind_tip(hit.kind));
            let (text, color, tip) = status_badge(hit.status);
            badge(ui, text, color).on_hover_text(tip);
            if report != Report::Nearby {
                let label = if report == Report::Journal { "You're here · Journal" } else { "Current system · Database" };
                ui.label(RichText::new(label).font(display(size::CALLOUT)).color(pal::accent()));
            } else {
                ui.label(RichText::new(format!("{:.1} ly", hit.distance_ly)).font(display(size::CALLOUT)).color(pal::text()));
            }
        });
        ui.add_space(2.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            ui.add(egui::Label::new(RichText::new(&hit.system).font(display(size::TITLE3)).color(pal::text())).wrap());
            if icon_button(ui, icon::COPY, "Copy the system's name").clicked() {
                ui.ctx().copy_text(hit.system.clone());
            }
        });
        let mut about: Vec<String> = Vec::new();
        if let Some(g) = &hit.government {
            about.push(g.clone());
        }
        if let Some(s) = &hit.security {
            about.push(match s.as_str() {
                "Low" | "Medium" | "High" => format!("{s} Security"),
                _ => s.clone(),
            });
        }
        let when = widgets::ago(Timestamp(hit.updated_unix));
        about.push(if report == Report::Journal { format!("as of your arrival, {when}") } else { format!("Database · reported {when}") });
        ui.label(RichText::new(about.join(" · ")).size(size::FOOTNOTE).color(pal::dim()));
        ui.add_space(6.0);
        sides(ui, hit);
        if report == Report::Nearby && !hit.system.trim().is_empty() {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if primary_button(ui, &format!("{}  Plot route", icon::NAVIGATION_ARROW)).on_hover_text("Plan the route on the Navigation page").clicked() {
                    action = Some(CombatAction::PlotTo(hit.system.clone()));
                }
            });
        }
    });
    action
}

/// Who fights whom: each side with its days won as dots (four usually decide it), and what it stands to lose.
fn sides(ui: &mut Ui, hit: &ConflictHit) {
    if !hit.detailed {
        let names: Vec<&str> = hit.sides.iter().map(|s| s.faction.as_str()).collect();
        let who = match names.as_slice() {
            [] => "Factions not reported".to_string(),
            [one] => format!("{one} (the other side wasn't reported)"),
            [a, b] => format!("{a}  vs  {b}"),
            many => format!("{} (who fights whom wasn't reported)", many.join(", ")),
        };
        ui.add(egui::Label::new(RichText::new(who).size(size::BODY).color(pal::text())).wrap());
        ui.label(RichText::new("Score not reported").size(size::FOOTNOTE).color(pal::faint())).on_hover_text(
            "Praetorium has only the factions' states for this system (a report stored by an earlier version, a Spansh dump, or a sender that left \
             the game's list of conflicts out): which factions are at war is known, not the days each has won or what's at stake. The next report \
             from someone there fills it in.",
        );
        return;
    }
    let lead = hit.sides.iter().filter_map(|s| s.won_days).max().unwrap_or(0);
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        // Rows as tall as their text (egui makes a row at least as tall as a button).
        ui.spacing_mut().interact_size.y = 16.0;
        for (i, s) in hit.sides.iter().enumerate() {
            if i > 0 {
                ui.add_space(6.0);
            }
            side(ui, hit.kind, s, lead);
        }
    });
}

/// Keep the score, participant and stake together even on a single narrow card.
fn side(ui: &mut Ui, kind: ConflictKind, s: &ConflictSide, lead: u32) {
    ui.separator();
    widgets::measured_rows(ui, &[98.0, 180.0], |ui, i| {
        if i == 1 {
            ui.label(RichText::new(&s.faction).font(display(size::BODY))).on_hover_text(faction_tip(s));
            if let Some(stake) = &s.stake {
                ui.label(RichText::new(format!("stands to lose {stake}")).size(size::FOOTNOTE).color(pal::dim())).on_hover_text(stake);
            }
            return;
        }
        let Some(won) = s.won_days else {
            ui.label(RichText::new("Score not reported").small().color(pal::dim())).on_hover_text(DAYS_TIP);
            return;
        };
        let tint = if won > 0 && won == lead { kind_color(kind) } else { pal::dim() };
        let score = format!("{won} {} won", if won == 1 { "day" } else { "days" });
        ui.label(RichText::new(&score).font(display(size::FOOTNOTE)).color(tint)).on_hover_text(DAYS_TIP);
        let (rect, resp) = ui.allocate_exact_size(egui::vec2(49.0, 14.0), egui::Sense::hover());
        for d in 0..4u32 {
            let c = egui::pos2(rect.left() + 5.0 + d as f32 * 13.0, rect.center().y);
            if d < won {
                ui.painter().circle_filled(c, 4.5, tint);
            } else {
                ui.painter().circle_stroke(c, 4.0, egui::Stroke::new(1.0, pal::faint()));
            }
        }
        resp.on_hover_text(format!("{score}. {DAYS_TIP}"));
    });
}

fn faction_tip(s: &ConflictSide) -> String {
    let mut lines = vec![s.faction.clone()];
    let about: Vec<&str> = [s.allegiance.as_deref(), s.government.as_deref()].into_iter().flatten().collect();
    if !about.is_empty() {
        lines.push(about.join(" · "));
    }
    if let Some(i) = s.influence {
        lines.push(format!("{:.1} % influence", i * 100.0));
    }
    if let Some(w) = s.won_days {
        lines.push(format!("{w} {} won", if w == 1 { "day" } else { "days" }));
    }
    lines.join("\n")
}

/// The current system, from the journal: its conflicts, the combat signals logged since arriving, and what kind of
/// place it is.
fn here(ui: &mut Ui, gs: &GameState) {
    let loc = &gs.location;
    if loc.system.is_empty() || loc.hyperspace {
        return;
    }
    let info = &loc.info;
    let conflicts: Vec<ConflictHit> = info
        .conflicts
        .iter()
        .filter_map(|c| {
            let kind = ConflictKind::parse(&c.war_type)?;
            let side = |s: &nexus_journal::events::ConflictSide| {
                let f = info.factions.iter().find(|f| f.name == s.name);
                ConflictSide {
                    faction: s.name.clone(),
                    stake: Some(nexus_data::names::clean_station_name(&s.stake)).filter(|x| !x.is_empty()),
                    won_days: Some(s.won_days),
                    influence: f.map(|f| f.influence),
                    allegiance: f.map(|f| f.allegiance.clone()).filter(|a| !a.is_empty()),
                    government: f.map(|f| f.government.clone()).filter(|g| !g.is_empty()),
                }
            };
            Some(ConflictHit {
                system: loc.system.clone(),
                system_id64: loc.system_address,
                pos: loc.star_pos.unwrap_or_default(),
                distance_ly: 0.0,
                kind,
                status: ConflictStatus::parse(&c.status),
                sides: vec![side(&c.faction1), side(&c.faction2)],
                detailed: true,
                updated_unix: info.updated.0,
                government: Some(info.government.clone()).filter(|g| !g.is_empty()),
                // The journal's security is a whole localised phrase ("Medium Security"), unlike the database's level.
                security: None,
                allegiance: Some(info.allegiance.clone()).filter(|a| !a.is_empty()),
                population: Some(info.population),
                controlling_faction: info.controlling_faction.clone(),
            })
        })
        .collect();
    let signals = combat_signals(gs);
    // The controlling faction's government is an English word in every client language; the system's is localised.
    let controlling = info.controlling_faction.as_ref().and_then(|c| info.factions.iter().find(|f| &f.name == c));
    let criminal = controlling.map_or_else(
        || criminal_government(&info.government),
        |f| criminal_government(&f.government),
    ) && info.population > 0;
    if conflicts.is_empty() && signals.is_empty() && !criminal && gs.legal_state.as_deref().is_none_or(|l| l == "Clean") {
        return;
    }
    let fighting = conflicts.iter().any(|c| c.kind.is_fight() && c.status == ConflictStatus::Active);
    let coming = !fighting && conflicts.iter().any(|c| c.kind.is_fight() && c.status == ConflictStatus::Pending);
    let (tint, glyph, title) = if fighting {
        (pal::bad(), icon::SWORD, format!("{} is at war", loc.system))
    } else if coming {
        (pal::warn(), icon::SWORD, format!("War is coming to {}", loc.system))
    } else if criminal {
        (pal::warn(), icon::SKULL, format!("Criminal government in {}", loc.system))
    } else {
        (pal::accent(), icon::MAP_PIN, format!("Here: {}", loc.system))
    };
    card(ui, "", |ui| {
        ui.label(RichText::new(format!("{glyph}  {title}")).font(display(size::HEADLINE)).color(tint));
        if let Some(l) = gs.legal_state.as_deref().filter(|l| *l != "Clean") {
            last_reported_legal_status(ui, l);
            ui.add_space(4.0);
        }
        if criminal {
            ui.add(egui::Label::new(RichText::new(CRIMINAL_HERE).size(size::CALLOUT).color(pal::text())).wrap());
            ui.add_space(4.0);
        }
        if !signals.is_empty() {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                ui.label(RichText::new("Seen in your scans here:").size(size::CALLOUT).color(pal::dim()));
                for label in &signals {
                    badge(ui, label, pal::accent());
                }
            });
            ui.add_space(4.0);
        }
        let say = if fighting {
            Some((CONFLICT_HERE, pal::text()))
        } else if coming {
            Some((COMING_HERE, pal::text()))
        } else if !conflicts.is_empty() {
            Some(("No fighting here now: see below.", pal::dim()))
        } else {
            None
        };
        if let Some((text, color)) = say {
            ui.add(egui::Label::new(RichText::new(text).size(size::CALLOUT).color(color)).wrap());
        }
    });
    if !conflicts.is_empty() {
        ui.add_space(widgets::GAP);
        cards(ui, 2, 430.0, |c| {
            for hit in &conflicts {
                c.add(|ui| {
                    fight_card(ui, hit, Report::Journal);
                });
            }
        });
    }
    ui.add_space(10.0);
}

const CONFLICT_HERE: &str = "Conflict zones show in your navigation panel while you're in supercruise. When you drop into one, choose \
     a side in the Comms panel before you fire; then shoot only the other side's ships.";
const COMING_HERE: &str = "A war here is declared but hasn't started: its conflict zones appear once it does. Frontier doesn't say how \
     long that takes; players report one to three days.";
fn criminal_government(government: &str) -> bool {
    ["Criminal", "Anarchy"].iter().any(|label| government.eq_ignore_ascii_case(label))
}

const CRIMINAL_HERE: &str = "Criminal factions enforce their own laws with fines, bounties and enforcers. Older reports can call this government Anarchy.";

/// The kinds of combat site logged here since the last arrival. (The exploration record keeps one signal per name,
/// and zones of one intensity share theirs, so how many there are isn't known.)
fn combat_signals(gs: &GameState) -> Vec<String> {
    let Some(sys) = gs.exploration.current_system() else { return Vec::new() };
    if gs.location.hyperspace || sys.address == 0 || sys.address != gs.location.system_address
        || (!sys.name.is_empty() && !sys.name.eq_ignore_ascii_case(&gs.location.system))
    {
        return Vec::new();
    }
    // Odyssey writes a system's signals just before the jump that reaches it.
    let since = Timestamp(gs.location.last_arrival.0.saturating_sub(120));
    let mut out: Vec<String> = Vec::new();
    for s in sys.signals.iter().filter(|s| s.ts >= since) {
        // The key starts with the journal's own name for the signal: its symbol, the same in every game language.
        let symbol = s.key.split('|').next().unwrap_or_default();
        if let Some(label) = combat_site(symbol, &s.name, s.kind.as_deref())
            && !out.contains(&label)
        {
            out.push(label);
        }
    }
    out
}

/// What a signal is, for a fighter: conflict zones, extraction sites, nav beacons. `symbol` is the journal's own name
/// for it (`$Warzone_PointRace_High:#index=1;`), the same in every game language; `name` the name the game showed, in
/// its language; `kind` its `SignalType`. The symbol decides, with the intensity or grade; the name only when the
/// symbol isn't one known here, and the type last.
pub(crate) fn combat_site(symbol: &str, name: &str, kind: Option<&str>) -> Option<String> {
    site_named(symbol).or_else(|| site_named(name)).or_else(|| match kind.unwrap_or_default() {
        // A game in another language names it in that language, and its symbol may be new; its type still says.
        "Combat" => Some("Conflict zone".into()),
        "ResourceExtraction" => Some("Extraction site".into()),
        "NavBeacon" => Some("Nav beacon".into()),
        _ => None,
    })
}

/// A combat site by its symbol or its English name.
fn site_named(name: &str) -> Option<String> {
    let n = name.to_ascii_lowercase();
    if n.contains("warzone_powerplay") || n.contains("power conflict zone") {
        return Some("Powerplay conflict zone".into());
    }
    if n.contains("warzone_tg") || n.contains("ax conflict zone") {
        return Some("AX conflict zone".into());
    }
    if n.contains("warzone") || n.contains("conflict zone") {
        let intensity = if n.contains("high") { " (high)" } else if n.contains("med") { " (medium)" } else if n.contains("low") { " (low)" } else { "" };
        return Some(format!("Conflict zone{intensity}"));
    }
    if n.contains("resource extraction") || n.contains("scenario14_") || n.contains("scenario77_") || n.contains("scenario78_") || n.contains("scenario79_") {
        let grade = if n.contains("hazardous") || n.contains("scenario79_") {
            " (hazardous)"
        } else if n.contains("[high]") || n.contains("scenario78_") {
            " (high)"
        } else if n.contains("[low]") || n.contains("scenario77_") {
            " (low)"
        } else {
            ""
        };
        return Some(format!("Extraction site{grade}"));
    }
    if n.contains("compromised") || n.contains("scenario80_") {
        return Some("Compromised nav beacon".into());
    }
    if n.contains("nav beacon") || n.contains("scenario42_") {
        return Some("Nav beacon".into());
    }
    None
}

/// Status.json's `LegalState`, in words.
fn legal_state_label(l: &str) -> String {
    match l {
        "IllegalCargo" => "Illegal cargo".into(),
        "PassengerWanted" => "Wanted passenger".into(),
        other => other.into(),
    }
}

fn last_reported_legal_status(ui: &mut Ui, state: &str) {
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new("Last legal status reported by the game").size(size::CALLOUT).color(pal::dim()));
        badge(ui, &legal_state_label(state), if state == "Clean" { pal::good() } else { pal::bad() });
        let meaning = legal_state_meaning(state);
        if !meaning.is_empty() {
            ui.label(RichText::new(meaning).size(size::CALLOUT).color(pal::dim()));
        }
    });
}

fn legal_state_meaning(l: &str) -> &'static str {
    match l {
        "Speeding" => "The game reported speeding near a station.",
        "IllegalCargo" => "The game reported illicit cargo.",
        "PassengerWanted" => "The game reported a wanted passenger.",
        _ => "",
    }
}

// ---------------------------------------------------------------------------------------------
// How to fight legally under Frontier's Law & Disorder update (4.5.0.0).

/// One topic of the guide: a tinted heading, what it comes down to, and the points that matter.
struct Topic {
    icon: &'static str,
    tint: fn() -> Color32,
    title: &'static str,
    lead: &'static str,
    points: &'static [&'static str],
}

const SHORT: &[&str] = &[
    "Check a target's legal status in the game. A completed basic targeted scan shows legal status. The game can also expose unconfirmed bounties before that scan.",
    "A criminal government can enforce laws. Un-Policed systems have no organized security response.",
    "Redeem bounty vouchers at any Administrative Contact. The contact for paying your own debt depends on its crime tier.",
];

const WHERE: &[Topic] = &[
    Topic {
        icon: icon::SWORD,
        tint: pal::bad,
        title: "Conflict zones",
        lead: "Wars and civil wars are fought in them: Fights near you lists the nearest. Join a side, and the other side's ships are fair game.",
        points: &[
            "They show in your navigation panel while you're in supercruise within about 1,000 ls: Conflict Zone, at low, medium or high intensity. High intensity has the toughest ships, sometimes a capital ship.",
            "When you drop in, choose a side in the Comms panel. Don't fire before that: until you've joined, the ships there aren't legal targets.",
            "Once you've joined, nothing you destroy there adds notoriety. Keep off your own side's ships: they're allies, not targets.",
            "Combat bonds have their own redemption rules. Check the bond's issuing contact in the game.",
            "On foot: sign up at the Frontline Solutions desk in a port of that system (pick the settlement and the side, then ride the dropship), or land near the settlement and accept the prompt in the Comms panel.",
        ],
    },
    Topic {
        icon: icon::CROSSHAIR,
        tint: pal::accent,
        title: "Wanted ships",
        lead: "Pirates gather at resource extraction sites and nav beacons. Check the target's legal status before engaging.",
        points: &[
            "Extraction sites come as low, normal, high and hazardous; the higher, the more ships. System security helps, except at hazardous sites and compromised nav beacons.",
            "The Kill Warrant Scanner was removed. Bounty vouchers are awarded on destruction even without a scan.",
            "Redeem bounty vouchers at any Administrative Contact in station or fleet carrier services. The issuing faction need not be present and there is no local redemption bonus.",
        ],
    },
    Topic {
        icon: icon::SKULL,
        tint: pal::warn,
        title: "Criminal governments and security",
        lead: "Inhabited systems formerly governed by Anarchy factions can be Criminal. Their factions issue fines and bounties and deploy enforcers.",
        points: &[
            "Low, Medium and High Criminal describe enforcer response. Low, Medium and High Security describe lawful policing. Un-Policed systems have no organized security response.",
            "A criminal system's government and security level do not establish your legal status there. Check the jurisdiction in the game.",
        ],
    },
    Topic {
        icon: icon::ALIEN,
        tint: pal::teal,
        title: "Thargoids",
        lead: "Thargoids belong to no faction: each kill pays a combat bond.",
        points: &[
            "You need anti-xeno weapons and a ship built for it; ordinary weapons barely scratch them.",
            "The Thargoid war ended when the last Titan fell in December 3310 (2024). In 2025 Thargoids still held parts of the Pleiades, Witch Head, Coalsack and California nebulae.",
        ],
    },
    Topic {
        icon: icon::CROWN,
        tint: pal::purple,
        title: "Powerplay",
        lead: "The faction involved and the system's controlling Power both matter.",
        points: &[
            "A faction and a Power can treat the same crime differently. The crime system, faction presence, controlling Power and your pledge can affect where the debt applies.",
            "The PvP exception for opposing pledges applies in a system controlled by either player's Power.",
        ],
    },
    Topic {
        icon: icon::TARGET,
        tint: pal::blue,
        title: "Combat missions",
        lead: "Massacre and assassination missions name your targets. Read the details before you accept.",
        points: &[
            "Verify Wanted status and mission eligibility in the game. Missions estimates progress by issuer, target faction, system and named pilot.",
            "Read the mission terms and the in-game target status. Law & Disorder suppresses crimes for lawful massacre and assassination missions.",
            "Massacre missions for a side in a war are done in that war's conflict zones.",
        ],
    },
    Topic {
        icon: icon::USERS_THREE,
        tint: pal::indigo,
        title: "Operations",
        lead: "Squad fights for up to four, started from your ship's panel while docked: Mercenary or Powerplay operations.",
        points: &[
            "Your bounties, fines and bonds are set aside before you go in, and nothing you do there adds notoriety.",
            "They pay credits, materials and Merc Coins, and in Powerplay mode merits for pledged commanders.",
        ],
    },
];

const FIRST: &[&str] = &[
    "Pick an active war in Fights near you and press Plot route; low intensity zones are the place to start.",
    "In the system, open the navigation panel in supercruise and drop into a Conflict Zone.",
    "Choose a side in the Comms panel as soon as you arrive. Before each kill, check the target's faction: only the other side.",
    "Check the issuing contact for your combat bonds before you leave.",
];

const TROUBLE: &[Topic] = &[
    Topic {
        icon: icon::GAVEL,
        tint: pal::bad,
        title: "Crime tiers and confirmation",
        lead: "An unconfirmed bounty can bring a response immediately. Escaping without a confirming scan can clear it.",
        points: &[
            "Authority scans can confirm crimes. Death, offences in a no-fire zone and some offences against authorities can confirm them directly.",
            "Tier 0 is Clean. Tier 1 is fines. Tier 2 requires payment when scanned. Tier 3 requires surrender or leads to an attack. Tiers 4 and 5 trigger combat, with significant reinforcements at tier 5.",
            "Faction, Power and Pilots' Federation status can differ. Use your in-game cockpit and map to check each jurisdiction.",
        ],
    },
    Topic {
        icon: icon::SIREN,
        tint: pal::warn,
        title: "Ship notoriety",
        lead: "Confirmed crimes can add notoriety to the ship.",
        points: &[
            "Notoriety draws attention and increases scan risk. It decays while playing only with the squadron Crime Decay perk.",
            "A Record Cleaner can clean the ship for a fee. Check the game's HUD for your ship's reading.",
        ],
    },
    Topic {
        icon: icon::LOCK,
        tint: pal::bad,
        title: "Paying criminal debt",
        lead: "Interstellar Factors was removed. Administrative Contacts handle tiers 1–2 and tier 3 surrender leads to prison.",
        points: &[
            "Tier 3 surrender is available through authorities or an Administrative Contact. For tiers 4–5, use the Record Cleaner filter on the game's Galaxy Map. Only some Medium and High Criminal systems have one.",
            "A Pilots' Federation bounty is paid at prison release or at a Record Cleaner in a High Criminal system. Clearing a ship's notoriety is a separate service.",
        ],
    },
    Topic {
        icon: icon::USERS,
        tint: pal::pink,
        title: "Other players",
        lead: "PvP crime normally creates an immediate Pilots' Federation bounty.",
        points: &[
            "Exceptions include the victim disabling crime reporting, an uninhabited system, and opposing pledges in a system controlled by either player's Power.",
        ],
    },
];

fn bullets(ui: &mut Ui, points: &[&str], color: Color32) {
    for p in points {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            ui.label(RichText::new("•").size(size::CALLOUT).color(pal::faint()));
            ui.add(egui::Label::new(RichText::new(*p).size(size::CALLOUT).color(color)).wrap());
        });
    }
}

fn topic(ui: &mut Ui, t: &Topic) {
    card_tinted(ui, t.icon, t.title, (t.tint)(), |ui| {
        ui.add(egui::Label::new(RichText::new(t.lead).font(display(size::BODY)).color(pal::text())).wrap());
        ui.add_space(4.0);
        bullets(ui, t.points, pal::dim());
    });
}

fn guide(ui: &mut Ui, gs: &GameState) {
    footnote(ui, "Law & Disorder (4.5). The in-game cockpit and Galaxy Map show your current crime tiers, jurisdictions and ship notoriety.");
    ui.add_space(widgets::GAP);
    card_tinted(ui, icon::SHIELD_CHECK, "The short version", pal::good(), |ui| bullets(ui, SHORT, pal::text()));
    if let Some(l) = gs.legal_state.as_deref() {
        ui.add_space(6.0);
        last_reported_legal_status(ui, l);
    }

    section(ui, "Where you can fight");
    cards(ui, 2, 400.0, |c| {
        for t in WHERE {
            c.add(|ui| topic(ui, t));
        }
    });

    section(ui, "Your first conflict zone");
    card(ui, "", |ui| {
        for (i, step) in FIRST.iter().enumerate() {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                let (rect, _) = ui.allocate_exact_size(egui::vec2(22.0, 22.0), egui::Sense::hover());
                ui.painter().circle_filled(rect.center(), 11.0, pal::accent_bg());
                ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, (i + 1).to_string(), display(size::FOOTNOTE), pal::accent());
                ui.add(egui::Label::new(RichText::new(*step).size(size::CALLOUT).color(pal::text())).wrap());
            });
            ui.add_space(2.0);
        }
    });

    section(ui, "Staying out of trouble");
    cards(ui, 2, 400.0, |c| {
        for t in TROUBLE {
            c.add(|ui| topic(ui, t));
        }
    });
    ui.add_space(10.0);
    footnote(
        ui,
        "As the game works in November 2026. Frontier doesn't document every detail: how long a war stays pending, and exactly which stations take a side's bonds, vary between reports, so the advice above takes the safe side.",
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combat_sites_from_signal_names() {
        // By symbol; the English name beside it says the same.
        let site = |symbol: &str, name: &str, kind: &str| combat_site(symbol, name, Some(kind));
        assert_eq!(site("$Warzone_PointRace_High:#index=2;", "Conflict Zone [High Intensity]", "Combat").as_deref(), Some("Conflict zone (high)"));
        assert_eq!(site("$Warzone_PointRace_Med:#index=1;", "Conflict Zone [Medium Intensity]", "Combat").as_deref(), Some("Conflict zone (medium)"));
        assert_eq!(site("$Warzone_PointRace_Low:#index=1;", "", "Combat").as_deref(), Some("Conflict zone (low)"));
        assert_eq!(site("$Warzone_Powerplay_Med:#index=1;", "Power Conflict Zone [Medium Intensity]", "Combat").as_deref(), Some("Powerplay conflict zone"));
        assert_eq!(site("$MULTIPLAYER_SCENARIO14_TITLE;", "Resource Extraction Site", "ResourceExtraction").as_deref(), Some("Extraction site"));
        assert_eq!(site("$MULTIPLAYER_SCENARIO78_TITLE;", "Resource Extraction Site [High]", "ResourceExtraction").as_deref(), Some("Extraction site (high)"));
        assert_eq!(site("$MULTIPLAYER_SCENARIO77_TITLE;", "", "ResourceExtraction").as_deref(), Some("Extraction site (low)"));
        assert_eq!(site("$MULTIPLAYER_SCENARIO42_TITLE;", "Nav Beacon", "NavBeacon").as_deref(), Some("Nav beacon"));
        assert_eq!(site("$MULTIPLAYER_SCENARIO80_TITLE;", "Compromised Nav Beacon", "NavBeacon").as_deref(), Some("Compromised nav beacon"));
        // A symbol not known here: the English name, then the type.
        assert_eq!(site("$New_Site;", "Conflict Zone [High Intensity]", "Combat").as_deref(), Some("Conflict zone (high)"));
        assert_eq!(site("", "Power Conflict Zone [Medium Intensity]", "Combat").as_deref(), Some("Powerplay conflict zone"));
        assert_eq!(site("$New_Site;", "Konfliktzone [Hohe Intensität]", "Combat").as_deref(), Some("Conflict zone"), "another language");
        assert_eq!(site("", "Resource Extraction Site [Hazardous]", "ResourceExtraction").as_deref(), Some("Extraction site (hazardous)"));
        assert_eq!(site("", "Nav Beacon", "NavBeacon").as_deref(), Some("Nav beacon"));
        assert_eq!(site("Leesti's History", "Leesti's History", "TouristBeacon"), None);
        assert_eq!(site("TCG BARBAROS KFK-L3V", "TCG BARBAROS KFK-L3V", "FleetCarrier"), None);
    }

    /// The combat sites logged since arriving in a system, from the game's journal lines for its signals: each one's
    /// symbol, the name the game shows for it, and its type.
    fn logged_here(signals: &[(&str, &str, &str)]) -> Vec<String> {
        use nexus_journal::{Event, EventCtx, raw::scan_line};
        let mut lines = vec![
            r#"{ "timestamp":"2026-11-01T10:00:00Z", "event":"Fileheader", "part":1, "language":"English/UK", "Odyssey":true, "gameversion":"4.4.1.1", "build":"r1 " }"#.to_string(),
            r#"{ "timestamp":"2026-11-01T10:00:00Z", "event":"Commander", "FID":"F1", "Name":"Tester" }"#.to_string(),
            r#"{ "timestamp":"2026-11-01T10:00:01Z", "event":"LoadGame", "FID":"F1", "Commander":"Tester", "Ship":"Anaconda", "ShipID":1, "GameMode":"Solo", "Credits":1000, "Loan":0 }"#.to_string(),
            r#"{ "timestamp":"2026-11-01T10:00:02Z", "event":"FSDJump", "StarSystem":"Alpha", "SystemAddress":1001, "StarPos":[0.0,0.0,0.0], "Population":1000, "JumpDist":10.0 }"#.to_string(),
        ];
        lines.extend(signals.iter().map(|(symbol, shown, kind)| {
            format!(r#"{{ "timestamp":"2026-11-01T10:00:03Z", "event":"FSSSignalDiscovered", "SystemAddress":1001, "SignalName":"{symbol}", "SignalName_Localised":"{shown}", "SignalType":"{kind}" }}"#)
        }));
        let mut m = nexus_model::Model::default();
        let mut quiet = nexus_model::Alerts::disabled();
        for line in &lines {
            let (ts, name) = scan_line(line).expect("line");
            let ev = Event::parse(name, line).expect("event");
            m.apply(&EventCtx { ts, name, line, live: false }, &ev, &mut quiet);
        }
        combat_signals(m.active().expect("commander"))
    }

    /// A conflict zone's intensity, an extraction site's grade and a compromised nav beacon come from the signal's
    /// symbol, which is the same in every game language: in another language the name shown says nothing readable.
    #[test]
    fn combat_sites_here_in_any_language() {
        let sites = |names: [&str; 5]| {
            logged_here(&[
                ("$Warzone_PointRace_High:#index=1;", names[0], "Combat"),
                ("$MULTIPLAYER_SCENARIO79_TITLE;", names[1], "ResourceExtraction"),
                ("$MULTIPLAYER_SCENARIO77_TITLE;", names[2], "ResourceExtraction"),
                ("$MULTIPLAYER_SCENARIO80_TITLE;", names[3], "NavBeacon"),
                ("$MULTIPLAYER_SCENARIO42_TITLE;", names[4], "NavBeacon"),
            ])
        };
        let want = ["Conflict zone (high)", "Extraction site (hazardous)", "Extraction site (low)", "Compromised nav beacon", "Nav beacon"];
        let english = ["Conflict Zone [High Intensity]", "Resource Extraction Site [Hazardous]", "Resource Extraction Site [Low]", "Compromised Nav Beacon", "Nav Beacon"];
        assert_eq!(sites(english), want);
        // Another language, made up here.
        assert_eq!(sites(["Kampfgebiet XX [3]", "Abbaugebiet XX [4]", "Abbaugebiet XX [1]", "Leuchtfeuer XX [!]", "Leuchtfeuer XX"]), want);
    }
}

#[cfg(test)]
#[test]
fn design_02b_04_filters_and_guide() {
    let mut gs = GameState::default();
    gs.location.system = "Sol".into();
    gs.journal_arrival_in_session = true;
    let mut st = CombatUi::new(None);
    let mut prefs = CombatPrefs::default();
    let mut screen = crate::interaction::Screen::new(490.0, 370.0);
    let mut draw = |ui: &mut Ui| {
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            show(ui, &gs, None, crate::market::EddnReception::DatabaseUnavailable, &mut st);
            prefs = CombatPrefs::load(ui);
        });
    };
    screen.settle(&mut draw);
    for label in ["Anywhere", "7 days", "Elections", "How to fight legally"] {
        screen.click(label, &mut draw);
    }
    screen.rect("The short version");
    screen.scroll(220.0, 160.0, -20000.0, &mut draw);
    screen.rect("As the game works in November");
    screen.scroll(220.0, 160.0, 20000.0, &mut draw);
    screen.click("Fights near you", &mut draw);
    screen.rect("The galaxy database isn't open");
    assert_eq!(prefs, CombatPrefs { range: Range::Anywhere, fresh: Fresh::Week, elections: true });
    assert_eq!(st.tab, Tab::Fights);
}

#[test]
fn session_claims_offers_fleet_without_a_database() {
    let gs = GameState::default();
    let mut st = CombatUi::new(None);
    st.inspect_claims(Some(true));
    st.inspect_claims(None);
    assert!(st.claim_kind.is_none() && st.reveal_claims);
    let mut screen = crate::interaction::Screen::new(490., 370.);
    let mut opened = false;
    let mut draw = |ui: &mut Ui| {
        opened |= matches!(show(ui, &gs, None, crate::market::EddnReception::DatabaseUnavailable, &mut st),
            Some(CombatAction::ReviewLoadout));
    };
    screen.settle(&mut draw);
    screen.click("Review combat loadout in Fleet", &mut draw);
    assert!(opened && !st.reveal_claims);
}

#[cfg(test)]
#[test]
fn design_02b_04_reports_and_actions() {
    let mut gs = GameState::default();
    gs.location.system_address = 1;
    gs.location.info.updated = Timestamp(100);
    let mut scan = ConflictScan { hits: vec![], total: 0, systems_reported: 0 };
    let mut screen = crate::interaction::Screen::new(510.0, 450.0);
    let prefs = CombatPrefs::default();
    screen.settle(|ui| { list(ui, &gs, &scan, prefs); });
    screen.rect("No system reports");
    scan.systems_reported = 21;
    screen.settle(|ui| { list(ui, &gs, &scan, prefs); });
    screen.rect("No wars or civil wars reported");
    for id in 1..=21 {
        scan.hits.push(ConflictHit {
            system: format!("Sector {id:02}"), system_id64: id, pos: [0.0; 3], distance_ly: id as f64,
            kind: if id == 2 { ConflictKind::CivilWar } else { ConflictKind::War },
            status: if id == 2 { ConflictStatus::Pending } else { ConflictStatus::Active },
            sides: [Some(0), None].into_iter().enumerate().map(|(i, won_days)| ConflictSide {
                faction: format!("Cooperative {i}"), stake: Some("Galileo".into()), won_days,
                influence: None, allegiance: None, government: None,
            }).collect(),
            detailed: id != 21, updated_unix: 100, government: Some("Democracy".into()), security: None,
            allegiance: None, population: None, controlling_faction: None,
        });
    }
    scan.total = scan.hits.len();
    screen.settle(|ui| { fight_card(ui, &scan.hits[0], Report::Journal); });
    screen.rect("You're here · Journal");
    screen.rect("Active");
    assert!(screen.find("Plot route").is_none());
    let mut action = None;
    let mut draw = |ui: &mut Ui| {
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            if let Some(a) = list(ui, &gs, &scan, prefs) { action = Some(a); }
        });
    };
    screen.settle(&mut draw);
    assert!(screen.find("Sector 01").is_none());
    for label in ["Sector 02", "Civil war", "Pending", "Database · reported", "0 days won", "Score not reported", "stands to lose Galileo"] {
        screen.rect(label);
    }
    screen.click(icon::COPY, &mut draw);
    assert_eq!(screen.copied, ["Sector 02"]);
    screen.click("Plot route", &mut draw);
    screen.scroll(220.0, 160.0, -20000.0, &mut draw);
    screen.rect("Sector 21");
    screen.rect("Score not reported");
    screen.scroll(220.0, 160.0, 20000.0, &mut draw);
    screen.rect("Sector 02");
    assert!(matches!(action, Some(CombatAction::PlotTo(name)) if name == "Sector 02"));
    scan.hits.truncate(1);
    scan.total = 1;
    scan.hits[0].updated_unix = 101;
    screen.settle(|ui| { list(ui, &gs, &scan, prefs); });
    screen.rect("Current system · Database");
    assert!(screen.find("Plot route").is_none());
    gs.location.hyperspace = true;
    let mut st = CombatUi::new(None);
    st.scan.last = Some(Ok(scan));
    screen.settle(|ui| {
        show(ui, &gs, None, crate::market::EddnReception::DatabaseUnavailable, &mut st);
    });
    screen.rect("In transit");
    assert!(st.scan.last.is_none() && screen.find("Sector 01").is_none());
}
