//! BGS contributions per system/faction and Powerplay merits (OD Elite Tracker style).

use crate::theme::{display, pal};
use crate::widgets::{card, Comparison, credits, empty, facts, line_width, th};
use egui::{Color32, RichText, Ui};
use egui_phosphor::regular as icon;
use egui_plot::{Bar, BarChart, Plot};
use nexus_data::names::group_digits;
use nexus_journal::time::LocalDays;
use nexus_journal::Timestamp;
use nexus_model::bgs::{last_tick, BgsKind, FactionSummary, SystemSummary};
use nexus_model::GameState;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Period {
    #[default]
    SinceTick,
    Day,
    Week,
    All,
}

/// The BGS page's choices, kept in settings.json.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct BgsPrefs {
    pub period: Period,
    /// The hour (UTC) of the commander's BGS tick, for "Since last tick".
    pub tick_hour_utc: u32,
}

impl Default for BgsPrefs {
    fn default() -> Self {
        BgsPrefs { period: Period::SinceTick, tick_hour_utc: 13 }
    }
}

const COLUMNS: [BgsKind; 10] = [
    BgsKind::MissionInfluence,
    BgsKind::Bounty,
    BgsKind::CombatBond,
    BgsKind::Trade,
    BgsKind::Exploration,
    BgsKind::Exobiology,
    BgsKind::BlackMarket,
    BgsKind::MissionFailed,
    BgsKind::Murder,
    BgsKind::Crime,
];

/// Returns true when `st` changed (to be saved).
pub fn show(ui: &mut Ui, gs: &GameState, st: &mut BgsPrefs) -> bool {
    show_at(ui, gs, st, Timestamp::now())
}

fn show_at(ui: &mut Ui, gs: &GameState, st: &mut BgsPrefs, now: Timestamp) -> bool {
    let before = *st;
    let periods = [(Period::SinceTick, "Since last tick"), (Period::Day, "Last 24 h"), (Period::Week, "7 days"), (Period::All, "All time")];
    let width = periods.iter().map(|(_, t)| line_width(ui, t, display(crate::theme::size::CALLOUT)) + 22.0).sum();
    crate::widgets::measured_rows(ui, &[width, 172.0], |ui, i| {
        if i == 0 {
            crate::widgets::segmented(ui, &mut st.period, &periods);
        } else if st.period == Period::SinceTick {
            ui.horizontal(|ui| {
                ui.label(RichText::new("tick at").color(pal::dim()));
                ui.add(egui::DragValue::new(&mut st.tick_hour_utc).range(0..=23).suffix(":00 UTC"));
            });
        }
    });
    let changed = *st != before;
    let since = match st.period {
        Period::SinceTick => last_tick(now, st.tick_hour_utc),
        Period::Day => Timestamp(now.0 - 86_400),
        Period::Week => Timestamp(now.0 - 7 * 86_400),
        Period::All => Timestamp(1),
    };
    let first = gs.bgs.actions.iter().map(|a| a.ts).chain(gs.bgs.merits.iter().map(|m| m.ts)).filter(|t| t.0 > 0 && *t <= now).min();
    ui.label(RichText::new(counting(st.period, since, first)).small().color(pal::dim()));
    ui.add_space(6.0);

    powerplay(ui, gs, since, now);
    if gs.location.hyperspace {
        crate::widgets::footnote(ui, "Local faction report unavailable during hyperspace travel.");
    } else if !gs.location.system.trim().is_empty() {
        system_report(ui, gs, now);
    } else {
        crate::widgets::footnote(ui, "Local faction report unavailable · system unknown");
    }

    let summary = gs.bgs.summary_between(since, now);
    if summary.is_empty() {
        empty(ui, icon::SCALES, "No BGS activity in this period", "Missions, bounties, bonds, trade and data sales are attributed to the factions they affect, and Powerplay merits to the system you were in.");
        return changed;
    }
    crate::widgets::footnote(ui, "Activity by system · counts in parentheses · — means no record");
    for sys in &summary {
        let title = if sys.system.is_empty() { "Unknown system" } else { sys.system.as_str() };
        card(ui, "", |ui| {
            // Compact read-only rows. Keep interactive controls at the normal target size.
            ui.spacing_mut().item_spacing.y = 3.0;
            ui.spacing_mut().interact_size.y = 19.0;
            ui.horizontal_wrapped(|ui| {
                ui.add(egui::Label::new(RichText::new(title).font(display(crate::theme::size::HEADLINE))).wrap());
                merits_here(ui, sys.merits);
            });
            if sys.factions.is_empty() {
                ui.label(RichText::new("No faction activity recorded here in this period.").color(pal::dim()));
                return;
            }
            factions(ui, sys);
        });
        ui.add_space(6.0);
    }
    changed
}

fn reported(text: &str) -> &str {
    if text.trim().is_empty() { "Unknown" } else { text }
}

fn report_age(observed: Timestamp, now: Timestamp) -> String {
    if observed.is_zero() || observed > now {
        return "Observation age unknown".into();
    }
    let mins = now.0.saturating_sub(observed.0) / 60;
    let age = match mins {
        0 => "less than a minute ago".into(),
        1..60 => format!("{mins} min ago"),
        60..1440 => format!("{} h ago", mins / 60),
        _ => format!("{} d ago", mins / 1440),
    };
    format!("Recorded {} · {age}", observed.to_local_string("%d %b %Y %H:%M"))
}

fn system_report(ui: &mut Ui, gs: &GameState, now: Timestamp) {
    let location = &gs.location;
    let info = &location.info;
    card(ui, "", |ui| {
        ui.add(egui::Label::new(RichText::new(format!("{} · Faction report", location.system))
            .font(display(crate::theme::size::HEADLINE))).wrap());
        if location.system_address == 0 || crate::station::departure(gs).is_none()
            || info.updated < gs.session.start || info.updated < location.last_arrival
        {
            crate::widgets::footnote(ui, "Awaiting a faction report for the current system.");
            return;
        }
        crate::widgets::footnote(ui, &report_age(info.updated, now));
        crate::widgets::footnote(ui, "Journal snapshot · independent of the activity period. Influence changes are unverified.");
        let control = info.controlling_faction.as_deref().unwrap_or_default();
        ui.label(format!("Controlling faction · {} · {}", reported(control),
            reported(info.controlling_faction_state.as_deref().unwrap_or_default())));
        if info.factions.is_empty() {
            crate::widgets::footnote(ui, "No faction readings recorded.");
        } else {
            let scope = ui.id().with(("local-faction", &gs.cmdr.fid, &gs.cmdr.name,
                gs.session.start.0, location.system_address, &location.system));
            let unique = |name: &str| !name.trim().is_empty()
                && info.factions.iter().filter(|f| f.name.eq_ignore_ascii_case(name)).count() == 1;
            let mut choice = ui.data(|d| d.get_temp::<String>(scope)).filter(|name| unique(name));
            if choice.is_none() && unique(control) {
                choice = Some(control.to_owned());
            }
            ui.horizontal_wrapped(|ui| {
                for faction in &info.factions {
                    let name = faction.name.as_str();
                    let selected = choice.as_ref().is_some_and(|value| name.eq_ignore_ascii_case(value));
                    if ui.add_enabled(unique(name), egui::Button::new(reported(name)).wrap().selected(selected)).clicked() {
                        choice = Some(name.to_owned());
                    }
                }
            });
            if let Some(name) = choice {
                let selected = info.factions.iter().find(|f| f.name.eq_ignore_ascii_case(&name));
                ui.data_mut(|d| d.insert_temp(scope, name));
                if let Some(f) = selected {
                    // The journal decoder defaults a missing influence to zero.
                    let influence = if f.influence > 0. && f.influence <= 1. {
                        format!("{:.1}%", f.influence * 100.)
                    } else { "Unknown".into() };
                    ui.label(format!("{} · Influence {influence}", f.name));
                    ui.label(format!("State · {}   Government · {}   Allegiance · {}",
                        reported(&f.state), reported(&f.government), reported(&f.allegiance)));
                    for (title, states) in [("Active", &f.active_states), ("Pending", &f.pending_states),
                        ("Recovering", &f.recovering_states)] {
                        if !states.is_empty() { ui.label(format!("{title} · {}", states.join(", "))); }
                    }
                }
            } else {
                ui.data_mut(|d| d.remove::<String>(scope));
                crate::widgets::footnote(ui, "Select a faction with a unique recorded name.");
            }
        }
        if info.conflicts.is_empty() {
            crate::widgets::footnote(ui, "No conflict records in this report.");
        }
        for conflict in &info.conflicts {
            ui.separator();
            ui.label(format!("{} · {}", reported(&conflict.war_type), reported(&conflict.status)));
            let first = &conflict.faction1.name;
            let second = &conflict.faction2.name;
            let pair = if first < second { (first, second) } else { (second, first) };
            let scope = ui.id().with(("campaign", &gs.cmdr.fid, &gs.cmdr.name, gs.session.start.0,
                location.system_address, &conflict.war_type, pair));
            let mut choice = ui.data(|d| d.get_temp::<String>(scope));
            for (side, opponent) in [(&conflict.faction1, second), (&conflict.faction2, first)] {
                let wins = if side.won_days > 0 { side.won_days.to_string() } else { "Unverified".into() };
                ui.label(format!("{} · Stake {} · Days won {wins}", reported(&side.name), reported(&side.stake)));
                if side.name.trim().is_empty() || opponent.trim().is_empty() || side.name.eq_ignore_ascii_case(opponent) {
                    continue;
                }
                let tracked = choice.as_ref() == Some(&side.name);
                let action = if tracked { "Stop tracking" } else { "Track" };
                if ui.selectable_label(tracked, format!("{action} {}", side.name)).clicked() {
                    choice = (!tracked).then(|| side.name.clone());
                }
            }
            if let Some(issuer) = choice {
                let opponent = if &issuer == first { second } else { first };
                ui.data_mut(|d| d.insert_temp(scope, issuer.clone()));
                let mut total = 0i64;
                let mut count = 0;
                for award in &gs.financial.conflict_awards {
                    if award.address == location.system_address && award.system.eq_ignore_ascii_case(&location.system)
                        && award.issuer.eq_ignore_ascii_case(&issuer) && award.victim.eq_ignore_ascii_case(opponent)
                        && award.at <= now
                    {
                        total = total.saturating_add(award.reward);
                        count += 1;
                    }
                }
                ui.label(format!("{issuer} · Matching awards this session · {count} · {}", credits(total)));
                for m in gs.missions.active.values().filter(|m| m.is_massacre() && !m.redirected && !m.details_unknown
                    && m.accepted <= now && m.expiry.is_some_and(|t| t > now) && m.faction.eq_ignore_ascii_case(&issuer)
                    && m.destination_system.as_deref().is_some_and(|s| s.eq_ignore_ascii_case(&location.system))
                    && m.target_faction.as_ref().is_some_and(|s| s.eq_ignore_ascii_case(opponent)))
                {
                    ui.label(format!("Possible contract · {} · {} remaining by estimate", m.title, m.kills_remaining()));
                }
                crate::widgets::footnote(ui, "Tracking is local. Matching awards do not establish zone participation, mission credit or influence on the reported result.");
            } else {
                ui.data_mut(|d| d.remove::<String>(scope));
            }
        }
    });
}

/// A system's factions: a table when it fits the card, and when it doesn't, each faction with its activity on the
/// lines under its name (the table, with a column for every kind of activity, ran past a 1,000-pixel window). Only
/// the kinds of activity the system saw in the period get a column.
fn factions(ui: &mut Ui, sys: &SystemSummary) {
    let kinds: Vec<BgsKind> = COLUMNS.into_iter().filter(|k| sys.factions.iter().any(|f| cell(f, *k).is_some())).collect();
    let mut labels = vec!["Faction"];
    let mut widths = vec![180.0];
    for &k in &kinds {
        labels.push(k.label());
        let amounts = sys.factions.iter().filter_map(|f| cell(f, k));
        widths.push(amounts.map(|(t, _)| line_width(ui, &t, display(14.0))).fold(80.0, f32::max));
    }
    let table = Comparison::new(ui, &labels, &widths);
    if !table.stacked {
        table.header(ui, |ui, i| th(ui, labels[i]));
    }
    for f in &sys.factions {
        let name = if f.faction.is_empty() { "Unknown faction" } else { &f.faction };
        if table.stacked {
            ui.separator();
            ui.label(RichText::new(name).strong());
            let entries: Vec<_> = kinds.iter().filter_map(|&k| cell(f, k).map(|(t, c)| (k.label(), t, c))).collect();
            facts(ui, &entries);
        } else {
            table.row(ui, |ui, i| {
                if i == 0 {
                    ui.label(name);
                } else {
                    let (text, color) = cell(f, kinds[i - 1]).unwrap_or_else(|| ("—".into(), pal::dim()));
                    ui.label(RichText::new(text).font(display(14.0)).color(color));
                }
            });
        }
    }
}

/// What a faction's entry for `k` says, in its colour; None when it had none of that kind.
fn cell(f: &FactionSummary, k: BgsKind) -> Option<(String, Color32)> {
    let (_, amount, n) = f.kinds.iter().find(|(kind, _, _)| *kind == k)?;
    let text = match k {
        BgsKind::MissionInfluence => format!("{}{amount} ({n})", if *amount >= 0 { "+" } else { "" }),
        BgsKind::MissionFailed | BgsKind::Murder | BgsKind::Crime => n.to_string(),
        _ => format!("{} ({n})", credits(*amount)),
    };
    Some((text, if *amount < 0 || !k.positive() { pal::bad() } else if *amount == 0 { pal::text() } else { pal::good() }))
}

/// What the period counts, under its buttons. "All time" has no start of its own (the Unix epoch it counts from read
/// "01 Jan 02:00"): it counts every journal, and `first` is the oldest activity in them.
fn counting(period: Period, since: Timestamp, first: Option<Timestamp>) -> String {
    match (period, first) {
        (Period::All, Some(first)) => format!("Counting all your journals (first activity {})", first.to_local_string("%d %b %Y")),
        (Period::All, None) => "Counting all your journals".into(),
        _ => format!("Counting from {}", since.to_local_string("%d %b %H:%M")),
    }
}

/// Merits are attributed at award time, even when the commander later leaves the power.
fn merits_here(ui: &mut Ui, merits: i64) {
    if merits == 0 {
        return;
    }
    ui.label(RichText::new(format!("{} {} merits", icon::CROWN, group_digits(merits))).font(display(14.0)).color(pal::purple()))
        .on_hover_text("Powerplay merits the game awarded while you were in this system. The journal doesn't say which system an award counts for, so Praetorium places it where you were.");
}

fn powerplay(ui: &mut Ui, gs: &GameState, since: Timestamp, now: Timestamp) {
    card(ui, "Powerplay", |ui| {
        let awards = gs.bgs.merits.iter().filter(|m| m.ts.0 > 0 && m.ts <= now);
        let period = awards.clone().filter(|m| m.ts >= since).map(|m| m.gained).sum::<i64>();
        ui.spacing_mut().item_spacing.y = 4.0;
        if let Some(pp) = &gs.cmdr.powerplay {
            facts(ui, &[
                ("Merits this period", group_digits(period), pal::accent()),
                ("Power", pp.power.clone(), pal::purple()),
                ("Rank", pp.rank.to_string(), pal::text()),
                ("Total merits", group_digits(pp.merits), pal::gold()),
                ("Pledged", crate::widgets::duration(pp.time_pledged_secs), pal::dim()),
            ]);
        } else {
            let status = if gs.cmdr.powerplay_observed { "Not pledged to a power." } else { "Powerplay affiliation unknown." };
            ui.label(RichText::new(status).color(pal::dim()));
            if awards.clone().next().is_some() {
                facts(ui, &[("Merits this period", group_digits(period), pal::accent())]);
            }
        }
        if awards.clone().nth(1).is_some() {
            crate::widgets::section(ui, "Daily merits · all recorded days · local time");
            // Days are the commander's calendar days (local time), for the bars, the axis and the tooltip alike.
            let mut calendar = LocalDays::default();
            let mut per_day: std::collections::BTreeMap<i64, i64> = Default::default();
            for m in awards {
                *per_day.entry(calendar.day(m.ts)).or_default() += m.gained;
            }
            // Whole days, so their dates are on the axis however few there are.
            let first = per_day.keys().next().copied().unwrap_or_default();
            let last = per_day.keys().next_back().copied().unwrap_or_default();
            let bars: Vec<Bar> = per_day.iter().map(|(d, m)| Bar::new(*d as f64 + 0.5, *m as f64).width(0.8).fill(pal::purple())).collect();
            let plot = Plot::new("merits")
                .show_background(false)
                .show_grid([false, true])
                .height(140.0)
                .allow_scroll(false)
                .allow_drag(false)
                .allow_zoom(false)
                .include_x(first as f64)
                .include_x(last as f64 + 1.0)
                .include_y(0.0)
                .x_axis_formatter(crate::widgets::day_axis)
                .y_grid_spacer(crate::widgets::round_marks(1.0))
                .y_axis_formatter(|m, _| group_digits(m.value.round() as i64))
                .show(ui, |p| p.bar_chart(BarChart::new("merits", bars).element_formatter(Box::new(|_, _| String::new()))));
            crate::widgets::bar_tooltip(&plot, |day| {
                let date = LocalDays::label(day, "%d %b");
                Some(match per_day.get(&day) {
                    Some(m) => format!("{date}\n{} merits", group_digits(*m)),
                    None => format!("{date}\nno merits"),
                })
            });
        }
        if gs.bgs.merits_since(since) != 0 {
            crate::widgets::footnote(ui, "Each system below shows the merits you earned there. The journal doesn't say which system a merit award counts for, so it's placed in the system you were in when the game awarded it.");
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_time_counts_every_journal() {
        // "All time" counts from the Unix epoch, which in local time read "01 Jan 02:00" (or 31 Dec, west of UTC).
        let first = Timestamp::parse("2025-03-14T12:00:00Z").unwrap();
        let all = counting(Period::All, Timestamp::ZERO, Some(first));
        assert_eq!(all, format!("Counting all your journals (first activity {})", first.to_local_string("%d %b %Y")));
        assert!(all.ends_with("2025)"), "{all}");
        assert_eq!(counting(Period::All, Timestamp::ZERO, None), "Counting all your journals");
        // The other periods start at their own time.
        let tick = Timestamp::parse("2026-11-03T13:00:00Z").unwrap();
        assert_eq!(counting(Period::SinceTick, tick, Some(first)), format!("Counting from {}", tick.to_local_string("%d %b %H:%M")));
    }
}

#[cfg(test)]
#[test]
fn conflict_tracking_requires_both_factions_and_current_system() {
    use nexus_journal::events::{Conflict, ConflictSide};
    use nexus_model::finance::ConflictAward;
    let mut gs = GameState::default();
    gs.journal_arrival_in_session = true;
    gs.location.system_address = 42;
    gs.location.system = "Sol".into();
    gs.location.info.updated = Timestamp(60);
    gs.location.info.conflicts.push(Conflict {
        faction1: ConflictSide { name: "Red".into(), ..Default::default() },
        faction2: ConflictSide { name: "Blue".into(), ..Default::default() },
        ..Default::default()
    });
    for (address, victim) in [(42, "Blue"), (42, "Green"), (99, "Blue")] {
        gs.financial.conflict_awards.push(ConflictAward { at: Timestamp(65), address,
            system: "Sol".into(), issuer: "Red".into(), victim: victim.into(), reward: 100 });
    }
    let mut screen = crate::interaction::Screen::new(490., 720.);
    let mut draw = |ui: &mut Ui| system_report(ui, &gs, Timestamp(180));
    screen.settle(&mut draw);
    screen.click("Track Red", &mut draw);
    screen.rect("Matching awards this session · 1");
    gs.location.hyperspace = true;
    screen.settle(|ui| system_report(ui, &gs, Timestamp(180)));
    assert!(screen.find("matching bond awards").is_none());
}

#[test]
fn local_report_retains_unique_faction_until_the_system_changes() {
    use nexus_model::location::FactionSummary;
    let mut gs = GameState::default();
    gs.journal_arrival_in_session = true;
    gs.location.system_address = 1;
    gs.location.system = "Fixture".into();
    gs.location.info.updated = Timestamp(60);
    gs.location.info.controlling_faction = Some("West".into());
    gs.location.info.factions = vec![
        FactionSummary { name: "West".into(), ..Default::default() },
        FactionSummary { name: "East".into(), influence: 0.42, ..Default::default() },
    ];
    let mut screen = crate::interaction::Screen::new(490., 720.);
    let mut draw = |ui: &mut Ui| system_report(ui, &gs, Timestamp(180));
    screen.settle(&mut draw);
    screen.rect("Influence Unknown");
    screen.rect("2 min ago");
    screen.click("East", &mut draw);
    screen.rect("Influence 42.0%");
    gs.location.info.factions.reverse();
    screen.settle(|ui| system_report(ui, &gs, Timestamp(180)));
    screen.rect("Influence 42.0%");
    gs.location.system_address = 2;
    screen.settle(|ui| system_report(ui, &gs, Timestamp(30)));
    screen.rect("Observation age unknown");
    screen.rect("Influence Unknown");
    assert!(screen.find("Influence 42.0%").is_none());
}

#[cfg(test)]
#[test]
fn design_02b_04_periods_and_activity() {
    use nexus_model::bgs::BgsAction;
    let mut gs = GameState::default();
    gs.cmdr.powerplay_observed = true;
    let now = Timestamp::parse("2026-12-12T20:00:00Z").unwrap();
    let tick = last_tick(now, 13);
    for (i, ts) in [Timestamp(now.0 - 7 * 86400 - 1), Timestamp(now.0 - 7 * 86400), Timestamp(now.0 - 86400), tick, now].into_iter().enumerate() {
        gs.bgs.actions.push(BgsAction {
            ts, system_address: 42, system: String::new(), faction: format!("Group {i}"),
            kind: BgsKind::Trade, amount: -123456789,
        });
    }
    let mut st = BgsPrefs::default();
    let mut screen = crate::interaction::Screen::new(490.0, 460.0);
    let mut draw = |ui: &mut Ui| {
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| { show_at(ui, &gs, &mut st, now); });
    };
    screen.settle(&mut draw);
    screen.rect("Unknown system");
    screen.rect("Not pledged");
    screen.rect("Group 3");
    assert!(screen.find("Group 2").is_none());
    screen.whole("-123,456,789 Cr (1)");
    screen.click("13", &mut draw);
    screen.frame(vec![egui::Event::Text("14".into())], &mut draw);
    screen.key(egui::Key::Enter, &mut draw);
    screen.rect("14");
    screen.rect("Group 4");
    assert!(screen.find("Group 3").is_none());
    for (period, first) in [("All time", "Group 0"), ("7 days", "Group 1"), ("Last 24 h", "Group 2"), ("Since last tick", "Group 4")] {
        screen.click(period, &mut draw);
        screen.rect(first);
        if let Some(previous) = match period {
            "7 days" => Some("Group 0"),
            "Last 24 h" => Some("Group 1"),
            "Since last tick" => Some("Group 3"),
            _ => None,
        } {
            assert!(screen.find(previous).is_none());
        }
    }
    screen.click("7 days", &mut draw);
    let saved: BgsPrefs = serde_json::from_str(&serde_json::to_string(&st).unwrap()).unwrap();
    assert_eq!(saved, BgsPrefs { period: Period::Week, tick_hour_utc: 14 });
    assert_eq!(gs.bgs.summary(tick)[0].factions.len(), 2);
    let system = "A very long system designation in a remote region of the galaxy";
    gs.bgs.actions.clear();
    for id in 1..=30 {
        for amount in [2, -2] {
            gs.bgs.actions.push(BgsAction {
                ts: now, system_address: 1, system: system.into(),
                faction: format!("Regional cooperative for science and exploration number {id:02}"),
                kind: BgsKind::MissionInfluence, amount,
            });
        }
    }
    let mut draw = |ui: &mut Ui| {
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| { show_at(ui, &gs, &mut st, now); });
    };
    screen.settle(&mut draw);
    screen.rect(system);
    screen.scroll(230.0, 180.0, -12000.0, &mut draw);
    screen.rect("number 30");
    screen.rect("+0 (2)");
    screen.scroll(230.0, 180.0, 12000.0, &mut draw);
    screen.rect("Since last tick");
}

#[cfg(test)]
#[test]
fn design_02b_04_merit_chart() {
    let mut gs = GameState::default();
    let mut st = BgsPrefs::default();
    let mut screen = crate::interaction::Screen::new(850.0, 560.0);
    screen.settle(|ui| { show(ui, &gs, &mut st); });
    screen.rect("Powerplay affiliation unknown");
    gs.cmdr.powerplay = Some(nexus_model::commander::PowerplayStatus {
        power: "Aisling Duval".into(), rank: 9, merits: 98765, time_pledged_secs: 86400, ..Default::default()
    });
    let now = Timestamp::parse("2026-12-12T20:00:00Z").unwrap();
    for (days, gained) in [(2, 312), (0, 726), (0, 4)] {
        gs.bgs.merits.push(nexus_model::bgs::MeritAward {
            ts: Timestamp(now.0 - days * 86400), gained, total: 98765, system_address: 1, system: "Sol".into(),
        });
    }
    let mut draw = |ui: &mut Ui| { show_at(ui, &gs, &mut st, now); };
    screen.settle(&mut draw);
    screen.whole("98,765");
    screen.whole("730");
    let y = screen.rect("Daily merits").bottom() + 55.0;
    for (x, label) in [(190.0, "312 merits"), (440.0, "no merits"), (680.0, "730 merits")] {
        screen.frame(vec![egui::Event::PointerMoved(egui::pos2(x, y))], &mut draw);
        screen.settle(&mut draw);
        assert!(screen.labels().iter().any(|t| t.contains(&format!("\n{label}"))), "{:?}", screen.labels());
    }
    gs.cmdr.powerplay = None;
    gs.cmdr.powerplay_observed = true;
    gs.bgs.merits.last_mut().unwrap().ts = Timestamp(now.0 + 1);
    screen.settle(|ui| { show_at(ui, &gs, &mut st, now); });
    screen.rect("Not pledged");
    screen.whole("726");
    screen.rect("Daily merits");
    assert!(screen.find("98,765").is_none());
}
