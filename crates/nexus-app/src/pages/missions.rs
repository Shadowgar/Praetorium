use crate::pages::where_to_get::{Goto, Sources, WhereToGet};
use crate::theme::{display, pal, size};
use crate::widgets::{badge, bar, button, card, Comparison, credits, facts, line_width, th, duration, empty, footnote};
use egui::{Color32, RichText, Ui};
use egui_phosphor::regular as icon;
use nexus_journal::Timestamp;
use nexus_model::missions::{Mission, MissionOutcome, MissionRecord};
use nexus_model::GameState;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The Missions page's state: "where to get it" for the goods your missions ask for, and how to take back a Clear just
/// made.
#[derive(Default)]
pub struct MissionsUi {
    wing: wing::Checklist,
    get: WhereToGet,
    undo: Option<Undo>,
}

/// How to take back a Clear: whose history it was (as [`commander_key`] names them), and where it had been cleared up
/// to before (None: nowhere).
#[derive(Debug, Clone, PartialEq)]
struct Undo {
    cmdr: String,
    before: Option<Timestamp>,
    through: Timestamp,
}

/// What the Missions page keeps in settings.json.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MissionsPrefs {
    /// How far each commander cleared their recent history (by FID, or by name where the journals give none): when the
    /// last mission it held then ended. The list leaves out the missions that ended then or before. The history is read
    /// from the journals again at every start, so this is what keeps them out of it; the journals aren't touched.
    pub cleared: BTreeMap<String, Timestamp>,
}

impl MissionsPrefs {
    /// Where `cmdr`'s history was cleared up to (None: it never was, or it's shown again).
    pub fn cleared(&self, cmdr: &str) -> Option<Timestamp> {
        self.cleared.get(cmdr).copied()
    }

    /// Clears `cmdr`'s history: every mission in `history` is left out of the list from now on, and one that ends
    /// later shows. Returns how to take it back, or None when there was nothing to clear.
    fn clear(&mut self, cmdr: &str, history: &[MissionRecord]) -> Option<Undo> {
        let newest = history.iter().map(|r| r.ts).max()?;
        let before = self.cleared(cmdr);
        if before.is_some_and(|b| b >= newest) {
            return None;
        }
        self.cleared.insert(cmdr.to_string(), newest);
        Some(Undo { cmdr: cmdr.to_string(), before, through: newest })
    }

    /// Takes back a Clear: the history is hidden up to where it was before.
    fn undo(&mut self, u: &Undo) {
        if self.cleared(&u.cmdr) != Some(u.through) { return; }
        match u.before {
            Some(t) => {
                self.cleared.insert(u.cmdr.clone(), t);
            }
            None => {
                self.cleared.remove(&u.cmdr);
            }
        }
    }

    /// Shows all of `cmdr`'s history again.
    fn show_all(&mut self, cmdr: &str) {
        self.cleared.remove(cmdr);
    }
}

/// Whose settings these are, as the model tells its commanders apart: the FID, or the name in journals that give none.
fn commander_key(gs: &GameState) -> &str {
    if gs.cmdr.fid.is_empty() { &gs.cmdr.name } else { &gs.cmdr.fid }
}

/// The missions the recent history lists, oldest first: those that ended after it was last cleared.
fn shown(history: &[MissionRecord], cleared: Option<Timestamp>) -> impl Iterator<Item = &MissionRecord> {
    history.iter().filter(move |r| cleared.is_none_or(|c| r.ts > c))
}

/// Returns true when `prefs` changed (to be saved), and what a "where to get it" panel asks the Market page to open.
mod wing;

pub fn show(ui: &mut Ui, gs: &GameState, st: &mut MissionsUi, prefs: &mut MissionsPrefs, src: &Sources) -> (bool, Option<Goto>) {
    let now = Timestamp::now();
    wing::show(ui, gs, now, &mut st.wing);
    let stacks = gs.missions.massacre_stacks_at(now);
    if !stacks.is_empty() {
        for s in &stacks {
            card(ui, "", |ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                ui.spacing_mut().interact_size.y = 20.0;
                ui.label(RichText::new(format!("Massacre stack — {}", s.target_faction)).font(display(size::HEADLINE)));
                let mut totals = vec![
                    ("Kills remaining", format!("{} / {}", s.kills_remaining, s.kills_total), pal::accent()),
                    ("Missions", s.missions.to_string(), pal::text()),
                    ("Known offers", credits(s.total_reward), pal::gold()),
                ];
                if let Some(sys) = &s.target_system {
                    totals.push(("Target system", sys.clone(), pal::cyan()));
                }
                if let Some(pilot) = &s.target_pilot {
                    totals.push(("Target pilot", pilot.clone(), pal::cyan()));
                }
                facts(ui, &totals);
                let done = (s.kills_total - s.kills_remaining) as f32 / s.kills_total.max(1) as f32;
                bar(ui, done, pal::accent(), 10.0, None);
                ui.add_space(4.0);
                let table = Comparison::new(ui, &["Issuing faction", "Missions", "Progress", "Known offers"], &[174.0, 80.0, 125.0, 150.0]);
                if !table.stacked {
                    table.header(ui, |ui, i| th(ui, table.labels[i]));
                }
                for g in &s.givers {
                    table.row(ui, |ui, i| {
                        match i {
                            0 => ui.label(&g.faction),
                            1 => ui.label(g.missions.to_string()),
                            2 => ui.label(RichText::new(format!("{}/{} kills", g.kills_done, g.kills_needed))
                                .color(if g.kills_done >= g.kills_needed { pal::good() } else { pal::text() })),
                            _ => ui.label(RichText::new(credits(g.reward)).color(pal::gold())),
                        };
                    });
                }
                if s.missing_rewards > 0 {
                    footnote(ui, "Some offers are unknown and excluded from the totals.");
                }
                if s.missing_deadlines > 0 || s.target_system.is_none() {
                    footnote(ui, "Some deadlines or destinations are unknown. Verify eligibility in the game.");
                }
                ui.label(RichText::new("Estimated progress counts a matching kill for the oldest eligible mission per issuer. Verify completion in the game.").small().color(pal::dim()));
            });
            ui.add_space(8.0);
        }
    }

    card(ui, &format!("Active missions ({})", gs.missions.active.len()), |ui| {
        if gs.missions.active.is_empty() {
            empty(ui, icon::TARGET, "No active missions", "");
            return;
        }
        ui.spacing_mut().item_spacing.y = 4.0;
        ui.spacing_mut().interact_size.y = 20.0;
        let mut list: Vec<_> = gs.missions.active.values().collect();
        list.sort_by_key(|m| m.expiry.map(|e| e.0).unwrap_or(i64::MAX));
        let reward = |m: &Mission| m.reward.map(credits).unwrap_or_else(|| "Unknown".into());
        let expires = |m: &Mission| {
            m.seconds_left(now).map(|left| {
                let col = if left < 3600 { pal::bad() } else if left < 6 * 3600 { pal::warn() } else { pal::dim() };
                (if left > 0 { duration(left) } else { "expired".into() }, col)
            })
        };
        // What Progress says, in its colour (None: the usual text colour); a redirected mission's is a badge.
        let progress = |m: &Mission| -> Option<(String, Option<Color32>)> {
            if m.redirected {
                Some(("Redirected · verify".into(), None))
            } else if let Some(k) = m.kill_count {
                Some((format!("{}/{} kills", m.kills.min(k), k), None))
            } else if m.cargo_total > 0 {
                Some((format!("{}/{} delivered", m.cargo_delivered, m.cargo_total), None))
            } else if let Some(c) = &m.commodity {
                Some((format!("{} {c}", m.count.map_or_else(|| "Unknown quantity".into(), |n| n.to_string())), Some(pal::dim())))
            } else {
                m.passenger_count.map(|p| (format!("{p} passengers · {}",m.passenger_risk()), Some(if m.passenger_wanted==Some(false){pal::dim()}else{pal::warn()})))
            }
        };
        // The dispatcher scrolls this entire page, including goods and history.
        let body = egui::TextStyle::Body.resolve(ui.style());
        let width = |t: &str| line_width(ui, t, body.clone()) + 6.0;
        let mut widths = [158.0_f32, 144.0, 88.0, 130.0, 140.0, 126.0];
        for m in &list {
            if let Some((text,_))=progress(m){widths[1]=widths[1].max(width(&text));}
            widths[2] = widths[2].max(expires(m).map_or(0.0, |(t, _)| width(&t)));
            widths[5] = widths[5].max(width(&reward(m)));
        }
        widths[1] = widths[1].max(crate::widgets::badge_size(ui, "Redirected · verify").x + 2.0);
        let table = Comparison::new(ui, &["Mission", "Progress", "Expires", "Faction", "Destination", "Offered"], &widths);
        if !table.stacked {
            table.header(ui, |ui, i| th(ui, table.labels[i]));
        }
        for m in list {
            table.row(ui, |ui, i| match i {
                0 => {
                    ui.horizontal_wrapped(|ui| {
                        ui.add(egui::Label::new(RichText::new(&m.title).strong()).wrap()).on_hover_text(&m.title);
                        if m.wing {
                            badge(ui, "wing", pal::cyan());
                        }
                    });
                    if m.details_unknown {
                        ui.label(RichText::new("Details unavailable").color(pal::dim()));
                    }
                    if let Some(target) = m.target.as_ref().or(m.target_faction.as_ref()) {
                        ui.label(RichText::new(format!("Target · {target}")).small().color(pal::dim()));
                    }
                }
                1 => match progress(m) {
                    Some((t, _)) if m.redirected => {
                        badge(ui, &t, pal::warn());
                        if let Some(count) = m.passenger_count {
                            ui.add(egui::Label::new(RichText::new(format!("{count} passengers · {}", m.passenger_risk()))
                                .color(if m.passenger_wanted == Some(false) { pal::dim() } else { pal::warn() })).wrap());
                        }
                    }
                    Some((t, color)) => {
                        ui.label(RichText::new(t).color(color.unwrap_or_else(pal::text)));
                        if m.target_reached() {
                            ui.label(RichText::new("Target count reached · verify").color(pal::warn()));
                        }
                    }
                    None => { ui.label(RichText::new("—").color(pal::dim())); }
                },
                2 => {
                    let (t, color) = expires(m).unwrap_or_else(|| ("—".into(), pal::dim()));
                    ui.label(RichText::new(t).color(color));
                }
                3 => { ui.label(RichText::new(&m.faction).color(pal::dim())).on_hover_text(&m.faction); }
                4 => {
                    let destination = m.destination_label();
                    ui.add(egui::Label::new(&destination).wrap()).on_hover_text(destination);
                }
                _ => { ui.label(RichText::new(reward(m)).color(pal::gold())); }
            });
        }
    });
    let goto = goods(ui, gs, st, src, now);
    ui.add_space(8.0);
    let changed = history(ui, gs, st, prefs);
    (changed, goto)
}

/// The most missions the recent history lists, newest first.
const HISTORY_ROWS: usize = 40;

const CLEAR_TIP: &str = "Hide these missions from this list, so it starts fresh. Only from this list: the game, its journals and every other page of Praetorium still have them, and you can show them again.";
const SHOW_AGAIN_TIP: &str = "Bring back every mission you cleared from this list";

/// The recent mission history, with Clear, Undo and Show them again. Returns true when `prefs` changed (to be saved).
fn history(ui: &mut Ui, gs: &GameState, st: &mut MissionsUi, prefs: &mut MissionsPrefs) -> bool {
    let cmdr = commander_key(gs);
    let all = &gs.missions.history;
    let cleared = prefs.cleared(cmdr);
    let list: Vec<&MissionRecord> = shown(all, cleared).collect();
    let hidden = all.len() - list.len();
    // Undo is for a Clear just made: until a mission ends after it, and for the commander who made it.
    if !list.is_empty() || st.undo.as_ref().is_some_and(|u| u.cmdr != cmdr || Some(u.through) != cleared) {
        st.undo = None;
    }
    let (mut clear, mut undo, mut show_all) = (false, false, false);
    card(ui, "", |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Recent mission history").font(display(size::HEADLINE)));
            if !list.is_empty() && button(ui, "Clear").on_hover_text(CLEAR_TIP).clicked() {
                clear = true;
            }
        });
        // Reported by other developers and on Frontier's forums: the wingmate who handed the mission in gets the
        // MissionCompleted line, the others get none (docs/research/journal.md §5.6).
        let shared = "A mission a wingmate shared and handed in isn't counted: the game writes nothing about it in your journal.";
        if all.is_empty() {
            ui.label(RichText::new("None recorded.").color(pal::dim()));
            footnote(ui, shared);
            return;
        }
        let note = hidden_note(hidden);
        if list.is_empty() {
            empty(ui, icon::CHECK_CIRCLE, "History cleared", "Missions you complete, fail or abandon from now on show here.");
            ui.vertical_centered(|ui| match &st.undo {
                Some(u) => {
                    undo = button(ui, "Undo").on_hover_text("Bring back the missions you just cleared").clicked();
                    // An earlier Clear hid more than Undo brings back.
                    if u.before.is_some() {
                        ui.add_space(6.0);
                        show_all = button(ui, "Show them again").on_hover_text(SHOW_AGAIN_TIP).clicked();
                    }
                }
                None => show_all = button(ui, "Show them again").on_hover_text(SHOW_AGAIN_TIP).clicked(),
            });
            ui.add_space(12.0);
            footnote(ui, &note);
            footnote(ui, shared);
            return;
        }
        ui.spacing_mut().item_spacing.y = 4.0;
        let table = Comparison::new(ui, &["Ended", "Outcome", "Journal payment", "Mission"], &[124.0, 108.0, 170.0, 190.0]);
        if !table.stacked {
            table.header(ui, |ui, i| th(ui, table.labels[i]));
        }
        for r in list.iter().rev().take(HISTORY_ROWS) {
            table.row(ui, |ui, i| match i {
                0 => { ui.label(RichText::new(r.ts.to_local_string("%d %b %H:%M")).color(pal::dim())); }
                1 => {
                    let (t, c) = match r.outcome {
                        MissionOutcome::Completed => ("completed", pal::good()),
                        MissionOutcome::Failed => ("failed", pal::bad()),
                        MissionOutcome::Abandoned => ("abandoned", pal::warn()),
                    };
                    badge(ui, t, c);
                }
                2 => {
                    let (paid, col) = paid(r);
                    ui.label(RichText::new(paid).font(display(14.0)).color(col));
                }
                _ => { ui.label(&r.title).on_hover_text(&r.title); }
            });
        }
        if list.len() > HISTORY_ROWS {
            footnote(ui, &format!("The newest {HISTORY_ROWS} of {}.", nexus_data::names::group_digits(list.len() as i64)));
        }
        if hidden > 0 {
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(&note).size(size::FOOTNOTE).color(pal::dim()));
                show_all = button(ui, "Show them again").on_hover_text(SHOW_AGAIN_TIP).clicked();
            });
        }
        footnote(ui, shared);
    });
    let mut changed = false;
    if clear && let Some(u) = prefs.clear(cmdr, all) {
        st.undo = Some(u);
        changed = true;
    }
    if undo && let Some(u) = st.undo.take() {
        prefs.undo(&u);
        changed = true;
    }
    if show_all {
        prefs.show_all(cmdr);
        st.undo = None;
        changed = true;
    }
    changed
}

/// What the list says about the missions it leaves out, `hidden` of them, since it was cleared.
fn hidden_note(hidden: usize) -> String {
    let (missions, are, them) = if hidden == 1 { ("mission", "is", "it") } else { ("missions", "are", "them") };
    format!(
        "{} {missions} you cleared {are} hidden from this list only: the game, its journals and every other page of Praetorium still have {them}.",
        nexus_data::names::group_digits(hidden as i64),
    )
}

/// What a mission in the history paid, in its colour: a completed one's reward; a failed or abandoned one paid
/// nothing, so it says that, or the fine it cost (`MissionRecord::reward` holds a fine as a negative amount), rather
/// than a reward of "0 Cr".
fn paid(r: &MissionRecord) -> (String, Color32) {
    match r.outcome {
        // The model maps an absent MissionCompleted reward to zero.
        MissionOutcome::Completed if r.reward == 0 => ("0 Cr or unreported".into(), pal::dim()),
        MissionOutcome::Completed => (credits(r.reward), pal::gold()),
        _ if r.reward < 0 => (format!("fined {} Cr", nexus_data::names::group_unsigned(r.reward.unsigned_abs())), pal::bad()),
        _ => ("no reward".into(), pal::dim()),
    }
}

/// A commodity your missions ask you to bring: how many tonnes are still to go, and for which missions.
struct Goods<'a> {
    /// The journal's symbol (`$HydrogenFuel_Name;`): what the pin and the lookups go by, whatever the game's language.
    symbol: &'a str,
    /// Its name as the missions give it, in the game's language.
    name: String,
    tonnes: i64,
    missions: Vec<&'a str>,
}

/// What the active missions ask you to bring, one entry per commodity: not a delivery's or a smuggling run's cargo,
/// which the mission hands you, nor a mission that's ready to hand in.
fn wanted_goods(gs: &GameState, now: Timestamp) -> Vec<Goods<'_>> {
    fn text(s: Option<&str>) -> Option<&str> {
        s.map(str::trim).filter(|s| !s.is_empty())
    }
    let mut out: Vec<Goods> = Vec::new();
    for m in gs.missions.active.values() {
        let Some(symbol) = text(m.commodity_symbol.as_deref()).or(text(m.commodity.as_deref())) else { continue };
        let kind = m.name.to_ascii_lowercase();
        if kind.contains("delivery") || kind.contains("smuggle") || m.redirected || m.expiry.is_some_and(|at| at <= now) {
            continue;
        }
        let tonnes = m.count.unwrap_or(m.cargo_total).saturating_sub(m.cargo_delivered.max(0)).max(0);
        if tonnes == 0 {
            continue;
        }
        match out.iter_mut().find(|g| g.symbol.eq_ignore_ascii_case(symbol)) {
            Some(g) => {
                g.tonnes = g.tonnes.saturating_add(tonnes);
                g.missions.push(&m.title);
            }
            None => {
                // The game's name for it; without one (it gave only the symbol), the commodity's English name.
                let name = text(m.commodity.as_deref()).filter(|n| *n != symbol).map_or_else(|| nexus_data::commodities::display_name(symbol), str::to_string);
                out.push(Goods { symbol, name, tonnes, missions: vec![&m.title] });
            }
        }
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

/// The goods your missions ask for, each with where to get it. Returns what its panel asks the Market page to open.
fn goods(ui: &mut Ui, gs: &GameState, st: &mut MissionsUi, src: &Sources, now: Timestamp) -> Option<Goto> {
    let list = wanted_goods(gs, now);
    if !list.iter().any(|w| st.get.is_open(w.symbol)) {
        st.get = WhereToGet::default();
    }
    if list.is_empty() {
        return None;
    }
    let mut goto = None;
    ui.add_space(8.0);
    card(ui, "Goods your missions ask for", |ui| {
        crate::widgets::group(ui, |g| {
            for w in &list {
                g.row(&w.name, &w.missions.join(" · "), |ui| {
                    st.get.button(ui, w.symbol);
                    ui.label(RichText::new(format!("{} t", nexus_data::names::group_digits(w.tonnes))).color(pal::warn()));
                });
                if st.get.is_open(w.symbol) {
                    g.content(|ui| goto = st.get.panel(ui, gs, src, w.symbol));
                }
            }
        });
        crate::widgets::footnote(ui, "What your missions ask you to source, mine or donate. Check acquisition rules before buying. Mining shows outstanding mining contracts and unassigned cargo. Delivery cargo is excluded.");
    });
    goto
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_missions_show_no_reward() {
        let record = |outcome, reward| MissionRecord { id: 1, title: "Deliver 40 units of Tritium".into(), faction: String::new(), outcome, reward, ts: Timestamp(0) };
        assert_eq!(paid(&record(MissionOutcome::Completed, 18_500_000)).0, "18,500,000 Cr");
        assert_eq!(paid(&record(MissionOutcome::Failed, 0)).0, "no reward");
        assert_eq!(paid(&record(MissionOutcome::Abandoned, 0)).0, "no reward");
        // The model keeps MissionFailed's Fine as a negative reward.
        assert_eq!(paid(&record(MissionOutcome::Failed, -50_000)), ("fined 50,000 Cr".to_string(), pal::bad()));
    }

    /// A German client's missions: the goods go by the journal's symbol (two missions for one good are one entry),
    /// show the game's name, and the lookup finds the commodity; a delivery's cargo isn't asked for.
    #[test]
    fn goods_go_by_symbol() {
        let mut gs = GameState::default();
        let mission = |id: u64, name: &str, symbol: &str, local: &str, count: i64| Mission {
            id,
            name: name.into(),
            title: format!("Mission {id}"),
            commodity: Some(local.into()),
            commodity_symbol: Some(symbol.into()),
            count: Some(count),
            ..Default::default()
        };
        gs.missions.active.insert(1, mission(1, "Mission_Collect_Industry", "$HydrogenFuel_Name;", "Wasserstoff-Treibstoff", 12));
        gs.missions.active.insert(2, mission(2, "Mission_Mining_Boom", "$HydrogenFuel_Name;", "Wasserstoff-Treibstoff", 8));
        gs.missions.active.insert(3, mission(3, "Mission_Delivery", "$Gold_Name;", "Gold", 20));
        gs.missions.active.get_mut(&1).unwrap().expiry = Some(Timestamp(100));
        assert_eq!(wanted_goods(&gs, Timestamp(100))[0].tonnes, 8);
        gs.missions.active.get_mut(&2).unwrap().redirected = true;
        assert!(wanted_goods(&gs, Timestamp(100)).is_empty());
        gs.missions.active.get_mut(&2).unwrap().redirected = false;
        let goods = wanted_goods(&gs, Timestamp(99));
        assert_eq!(goods.len(), 1, "the delivery's gold comes with the mission");
        assert_eq!((goods[0].name.as_str(), goods[0].tonnes, goods[0].missions.len()), ("Wasserstoff-Treibstoff", 20, 2));
        assert_eq!(nexus_data::commodities::commodity(goods[0].symbol).map(|c| c.name.as_str()), Some("Hydrogen Fuel"));
    }

    fn ended(id: u64, ts: i64, outcome: MissionOutcome) -> MissionRecord {
        MissionRecord { id, title: format!("Mission {id}"), faction: String::new(), outcome, reward: 100_000, ts: Timestamp(ts) }
    }

    /// The missions the list shows, by id.
    fn listed(history: &[MissionRecord], cleared: Option<Timestamp>) -> Vec<u64> {
        shown(history, cleared).map(|r| r.id).collect()
    }

    /// Clear hides every mission the history holds, two handed in in the same second too, and a mission that ends
    /// afterwards shows.
    #[test]
    fn clearing_hides_the_history_so_far() {
        let mut history = vec![ended(1, 100, MissionOutcome::Completed), ended(2, 200, MissionOutcome::Failed), ended(3, 200, MissionOutcome::Abandoned)];
        let mut prefs = MissionsPrefs::default();
        assert_eq!(listed(&history, prefs.cleared("F1")), [1, 2, 3]);
        let undo = prefs.clear("F1", &history).expect("missions to clear");
        assert_eq!(undo, Undo { cmdr: "F1".into(), before: None, through: Timestamp(200) });
        assert!(listed(&history, prefs.cleared("F1")).is_empty());
        assert_eq!(prefs.clear("F1", &history), None, "nothing new to clear");
        assert_eq!(MissionsPrefs::default().clear("F1", &[]), None, "nor in an empty history");
        history.push(ended(4, 201, MissionOutcome::Completed));
        assert_eq!(listed(&history, prefs.cleared("F1")), [4]);
    }

    /// Undo takes back only the last Clear; Show them again brings back the whole history.
    #[test]
    fn stale_undo_preserves_a_later_history_cutoff() {
        let mut prefs = MissionsPrefs::default();
        let undo = prefs.clear("F1", &[ended(1, 100, MissionOutcome::Completed)]).unwrap();
        prefs.clear("F1", &[ended(2, 200, MissionOutcome::Completed)]).unwrap();
        prefs.undo(&undo);
        assert_eq!(prefs.cleared("F1"), Some(Timestamp(200)));
    }

    #[test]
    fn undo_and_show_them_again() {
        let mut history = vec![ended(1, 100, MissionOutcome::Completed)];
        let mut prefs = MissionsPrefs::default();
        prefs.clear("F1", &history).expect("missions to clear");
        history.push(ended(2, 200, MissionOutcome::Completed));
        let undo = prefs.clear("F1", &history).expect("a new mission to clear");
        assert_eq!(undo.before, Some(Timestamp(100)));
        assert!(listed(&history, prefs.cleared("F1")).is_empty());
        prefs.undo(&undo);
        assert_eq!(listed(&history, prefs.cleared("F1")), [2]);
        prefs.show_all("F1");
        assert_eq!(listed(&history, prefs.cleared("F1")), [1, 2]);
        assert!(prefs.cleared.is_empty(), "nothing left to keep in settings.json");
    }

    /// Each commander's history is cleared on its own (by FID; by name in journals that give none), and it stays cleared
    /// after a restart: settings.json keeps how far, and the history read again from the journals is hidden up to there.
    #[test]
    fn cleared_per_commander_and_kept() {
        let mut alpha = GameState::default();
        alpha.cmdr.fid = "F1".into();
        alpha.cmdr.name = "Alpha".into();
        let mut legacy = GameState::default();
        legacy.cmdr.name = "Legacy".into();
        assert_eq!((commander_key(&alpha), commander_key(&legacy)), ("F1", "Legacy"));
        let history = vec![ended(1, 100, MissionOutcome::Completed), ended(2, 200, MissionOutcome::Completed)];
        let mut prefs = MissionsPrefs::default();
        prefs.clear(commander_key(&alpha), &history);
        prefs.clear(commander_key(&legacy), &history[..1]);
        let saved = serde_json::to_string(&prefs).expect("saved");
        assert!(saved.contains(r#""F1":"1970-01-01T00:03:20Z""#), "{saved}");
        let back: MissionsPrefs = serde_json::from_str(&saved).expect("read back");
        assert_eq!(back, prefs);
        // The next start reads the history from the journals again.
        let replayed = history.clone();
        assert!(listed(&replayed, back.cleared("F1")).is_empty());
        assert_eq!(listed(&replayed, back.cleared("Legacy")), [2]);
        assert_eq!(listed(&replayed, back.cleared("F2")), [1, 2], "another commander's history is untouched");
    }

    #[test]
    fn says_what_is_hidden() {
        assert_eq!(hidden_note(1), "1 mission you cleared is hidden from this list only: the game, its journals and every other page of Praetorium still have it.");
        assert_eq!(hidden_note(1_234), "1,234 missions you cleared are hidden from this list only: the game, its journals and every other page of Praetorium still have them.");
    }

    /// The history card drawn headless, as the app draws it, with its buttons found by label and clicked.
    struct Card {
        ctx: egui::Context,
        gs: GameState,
        st: MissionsUi,
        prefs: MissionsPrefs,
        /// The buttons of the last drawing: label and centre.
        buttons: Vec<(String, egui::Pos2)>,
    }

    impl Card {
        fn new(history: Vec<MissionRecord>) -> Card {
            let ctx = egui::Context::default();
            crate::theme::install(&ctx);
            ctx.enable_accesskit();
            let mut gs = GameState::default();
            gs.cmdr.fid = "F1".into();
            gs.missions.history = history;
            let mut card = Card { ctx, gs, st: MissionsUi::default(), prefs: MissionsPrefs::default(), buttons: Vec::new() };
            card.draw(Vec::new());
            card
        }

        /// Draws the card once with `events`; returns whether the settings changed.
        fn draw(&mut self, events: Vec<egui::Event>) -> bool {
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1200.0, 900.0))), events, ..Default::default() };
            let Card { ctx, gs, st, prefs, .. } = self;
            let mut changed = false;
            // A pass egui runs again (a new grid's sizing) has no input: what the first one did counts.
            let mut out = ctx.run_ui(input, |ui| changed |= history(ui, gs, st, prefs));
            // Nothing is painted here: the font atlas egui would upload is dropped.
            out.textures_delta.clear();
            let nodes = out.platform_output.accesskit_update.map(|u| u.nodes).unwrap_or_default();
            self.buttons = nodes
                .iter()
                .filter(|(_, n)| n.role() == egui::accesskit::Role::Button)
                .filter_map(|(_, n)| Some((n.label()?.to_string(), n.bounds()?)))
                .map(|(label, b)| (label, egui::pos2(((b.x0 + b.x1) / 2.0) as f32, ((b.y0 + b.y1) / 2.0) as f32)))
                .collect();
            changed
        }

        /// The buttons' labels, in alphabetical order.
        fn buttons(&self) -> Vec<&str> {
            let mut labels: Vec<&str> = self.buttons.iter().map(|(l, _)| l.as_str()).collect();
            labels.sort_unstable();
            labels
        }

        /// Clicks the button labelled `label` and draws the card again; returns whether the settings changed.
        fn click(&mut self, label: &str) -> bool {
            let pos = self.buttons.iter().find(|(l, _)| l == label).unwrap_or_else(|| panic!("no {label} button in {:?}", self.buttons)).1;
            let button = |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::default() };
            let pressed = self.draw(vec![egui::Event::PointerMoved(pos), button(true)]);
            let released = self.draw(vec![button(false)]);
            self.draw(Vec::new());
            pressed || released
        }

        fn listed(&self) -> Vec<u64> {
            listed(&self.gs.missions.history, self.prefs.cleared(commander_key(&self.gs)))
        }
    }

    /// The card clicked through: Clear empties it and offers Undo, which takes back that Clear only; a mission that ends
    /// afterwards or another commander ends the Undo; Show them again brings back everything, also after a restart.
    #[test]
    fn the_card_clicked_through() {
        let mut card = Card::new(vec![ended(1, 100, MissionOutcome::Completed), ended(2, 200, MissionOutcome::Failed)]);
        assert_eq!(card.buttons(), ["Clear"]);
        assert!(card.click("Clear"), "to be saved");
        assert_eq!(card.prefs.cleared("F1"), Some(Timestamp(200)));
        assert_eq!(card.buttons(), ["Undo"], "nothing was hidden before: Undo brings it all back");
        assert!(card.click("Undo"));
        assert!(card.prefs.cleared.is_empty());
        assert_eq!(card.buttons(), ["Clear"]);
        // Cleared, then a mission ends: it shows, with Show them again for the cleared ones, and Undo is gone.
        card.click("Clear");
        card.gs.missions.history.push(ended(3, 300, MissionOutcome::Completed));
        card.draw(Vec::new());
        assert_eq!(card.buttons(), ["Clear", "Show them again"]);
        // Cleared again: Undo brings back that mission alone, Show them again all three.
        assert!(card.click("Clear"));
        assert_eq!(card.buttons(), ["Show them again", "Undo"]);
        card.click("Undo");
        assert_eq!(card.listed(), [3]);
        assert!(card.click("Show them again"));
        assert_eq!(card.listed(), [1, 2, 3]);
        // Another commander, whose history was cleared too: the Undo isn't theirs, and it doesn't come back.
        card.click("Clear");
        card.prefs.cleared.insert("F2".into(), Timestamp(300));
        card.gs.cmdr.fid = "F2".into();
        card.draw(Vec::new());
        assert_eq!(card.buttons(), ["Show them again"]);
        card.gs.cmdr.fid = "F1".into();
        card.draw(Vec::new());
        assert_eq!(card.buttons(), ["Show them again"]);
        // Praetorium starts again: settings.json kept how far.
        card.st = MissionsUi::default();
        card.draw(Vec::new());
        assert!(card.listed().is_empty());
        assert_eq!(card.buttons(), ["Show them again"]);
        assert!(card.click("Show them again"));
        assert_eq!((card.prefs.cleared("F1"), card.prefs.cleared("F2")), (None, Some(Timestamp(300))));
        assert_eq!(card.buttons(), ["Clear"]);
    }
}

#[cfg(test)]
#[test]
fn design_02b_04_mission_queue_and_history() {
    let mut gs = GameState::default();
    gs.cmdr.fid = "Test".into();
    for id in 1..=20 {
        gs.missions.active.insert(id, Mission {
            id, title: format!("Contract {id:02}"), faction: "Cooperative".into(),
            reward: Some(1234567), expiry: Some(Timestamp(id as i64)), redirected: id == 2,
            passenger_count: Some(6), ..Default::default()
        });
    }
    for id in 1..=42 {
        gs.missions.history.push(MissionRecord {
            id, title: format!("Record {id:02}"), faction: "Cooperative".into(),
            outcome: MissionOutcome::Completed, reward: 95231, ts: Timestamp(id as i64),
        });
    }
    let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
    let spansh = nexus_spansh::Spansh::gen2(true, 1);
    let src = Sources { db: None, spansh: &spansh, rt: rt.handle() };
    let (mut state, mut prefs) = (MissionsUi::default(), MissionsPrefs::default());
    let mut screen = crate::interaction::Screen::new(490.0, 355.0);
    let mut draw = |ui: &mut Ui| {
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            show(ui, &gs, &mut state, &mut prefs, &src);
        });
    };
    screen.settle(&mut draw);
    for label in ["6 passengers", "expired", "1,234,567 Cr", "Redirected · verify", "Contract 20", "Clear", "95,231 Cr", "Record 03", "newest 40 of 42"] {
        for _ in 0..65 {
            if screen.find(label).is_some() { break; }
            screen.scroll(240.0, 150.0, -182.0, &mut draw);
        }
        screen.rect(label);
    }
    assert!(screen.find("Record 02").is_none());
    for _ in 0..60 {
        if screen.find("Clear").is_some() { break; }
        screen.scroll(240.0, 150.0, 180.0, &mut draw);
    }
    screen.click("Clear", &mut draw);
    // Clear can be at the lower edge. The cleared state places Undo below its notice.
    for _ in 0..5 {
        if screen.find("Undo").is_some() { break; }
        screen.scroll(240.0, 150.0, -110.0, &mut draw);
    }
    screen.click("Undo", &mut draw);
    for _ in 0..5 {
        if screen.find("Clear").is_some() { break; }
        screen.scroll(240.0, 150.0, 110.0, &mut draw);
    }
    screen.rect("Clear");
    screen.scroll(240.0, 150.0, 20000.0, &mut draw);
    screen.rect("Contract 01");
    assert_eq!(prefs.cleared("Test"), None);
    assert_eq!(gs.missions.history.len(), 42);
}

#[cfg(test)]
#[test]
fn redirected_passengers_keep_risk_and_partial_destination_visible() {
    let mut gs = GameState::default();
    gs.missions.active.insert(9, Mission {
        id: 9, title: "Passenger diversion".into(), redirected: true,
        passenger_count: Some(4), passenger_wanted: Some(true),
        destination_station: Some("Vista Port".into()), ..Default::default()
    });
    let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
    let spansh = nexus_spansh::Spansh::gen2(true, 1);
    let src = Sources { db: None, spansh: &spansh, rt: rt.handle() };
    let mut screen = crate::interaction::Screen::new(490., 850.);
    let mut state = MissionsUi::default();
    let mut prefs = MissionsPrefs::default();
    screen.settle(|ui| { show(ui, &gs, &mut state, &mut prefs, &src); });
    screen.rect("Redirected · verify");
    screen.rect("wanted yes");
    screen.rect("Vista Port · system unknown");
}

#[cfg(test)]
#[test]
fn design_02b_04_issuers_and_sourcing() {
    let mut gs = GameState::default();
    gs.location.star_pos = Some([0.0; 3]);
    for (id, issuer, count, kills) in [(1, "Union", 8, 8), (2, "Union", 6, 0), (3, "League", 11, 8)] {
        gs.missions.active.insert(id, Mission {
            id, name: "Mission_MassacreWing".into(), title: "Wing mission".into(), faction: issuer.into(),
            target_faction: Some("Raiders".into()), kill_count: Some(count), kills, wing: true, ..Default::default()
        });
    }
    let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
    let spansh = nexus_spansh::Spansh::gen2(true, 1);
    let src = Sources { db: None, spansh: &spansh, rt: rt.handle() };
    let (mut state, mut prefs) = (MissionsUi::default(), MissionsPrefs::default());
    let mut screen = crate::interaction::Screen::new(1200.0, 620.0);
    screen.settle(|ui| { show(ui, &gs, &mut state, &mut prefs, &src); });
    for label in ["6 / 14", "8/14 kills", "8/11 kills", "Target count reached · verify", "wing", "Some offers are unknown"] {
        screen.rect(label);
    }
    gs.missions.active.get_mut(&2).unwrap().expiry = Some(Timestamp(1));
    screen.settle(|ui| { show(ui, &gs, &mut state, &mut prefs, &src); });
    assert!(screen.find("8/14 kills").is_none());
    screen.rect("expired");
    gs.missions.active.clear();
    gs.missions.active.insert(4, Mission {
        id: 4, name: "Mission_Collect".into(), title: "Supply gold".into(),
        commodity_symbol: Some("gold".into()), commodity: Some("Gold".into()),
        count: Some(24), cargo_delivered: 3, cargo_total: 24, ..Default::default()
    });
    let mut goto = None;
    let mut draw = |ui: &mut Ui| {
        if let (_, Some(action)) = show(ui, &gs, &mut state, &mut prefs, &src) {
            goto = Some(action);
        }
    };
    screen.settle(&mut draw);
    screen.whole("3/24 delivered");
    screen.whole("21 t");
    screen.click(icon::MAP_PIN, &mut draw);
    screen.click("Where to buy it", &mut draw);
    assert_eq!(goto, Some(Goto::Commodity("Gold".into())));
    let mut r = MissionRecord { id: 5, ts: Timestamp::ZERO, title: String::new(), faction: String::new(), outcome: MissionOutcome::Completed, reward: 0 };
    assert_eq!(paid(&r).0, "0 Cr or unreported");
    r.reward = 456789;
    assert_eq!(paid(&r).0, "456,789 Cr");
}
