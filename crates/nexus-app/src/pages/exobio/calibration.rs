//! Local replay evaluation. Incomplete bodies are not negative examples.
use super::{GameState, Ui};

#[derive(Default)]
struct Score {
    bodies: usize,
    actual: usize,
    recalled: usize,
    top3: usize,
    bins: [(usize, usize, f64); 4],
}

impl Score {
    fn add(&mut self, ranked: &[(String, f32)], actual: &[&str]) {
        self.bodies += 1;
        self.actual += actual.len();
        for name in actual {
            if let Some(rank) = ranked
                .iter()
                .position(|(n, _)| n.eq_ignore_ascii_case(name))
            {
                self.recalled += 1;
                self.top3 += usize::from(rank < 3);
            }
        }
        for (name, p) in ranked {
            if !(0.0..=1.0).contains(p) {
                continue;
            }
            let bin = &mut self.bins[((*p * 4.) as usize).min(3)];
            bin.0 += 1;
            bin.1 += usize::from(actual.iter().any(|a| a.eq_ignore_ascii_case(name)));
            bin.2 += f64::from(*p);
        }
    }
}

pub(super) fn show(ui: &mut Ui, gs: &GameState) {
    ui.collapsing("Species prediction history", |ui| {
        ui.small("Current rules replayed before the first sample. Only bodies with every biological signal analysed and identifiable species count. Results describe sampled bodies only. Bonuses and sales are separate.");
        let mut outcomes = [[0usize; 2]; 2];
        let mut sold = 0;
        let mut proceeds = 0i64;
        let end = gs.session.end.unwrap_or(gs.last_event);
        for receipt in &gs.exobio.receipts {
            for (totals,row) in outcomes.iter_mut().zip(receipt.bonus_outcomes) {
                for (total,n) in totals.iter_mut().zip(row) { *total += n; }
            }
            sold += receipt.samples.len();
            if receipt.at >= gs.session.start && receipt.at <= end { proceeds += receipt.total; }
        }
        let [[ordinary,surprise],[miss,hit]] = outcomes;
        if sold > 0 {
            ui.strong("First-logged bonuses · itemized sales");
            ui.label(format!("Expected · {hit} paid, {miss} unpaid. Not expected · {surprise} paid, {ordinary} unpaid. {} rows excluded without unique evidence.",sold-ordinary-surprise-miss-hit));
        }
        let seconds = end.secs_since(gs.session.start);
        if !gs.session.start.is_zero() && seconds > 0 && proceeds > 0 {
            ui.label(format!("Vista cash received · {:.0} Cr/h over {:.1} journal hours this session. Includes earlier samples sold now.",proceeds as f64*3600./seconds as f64,seconds as f64/3600.));
        }
        let mut cases = Vec::new();
        for system in gs.exploration.systems.values() {
            for body in system.bodies.values() {
                let Some(snapshot) = &body.before_sampling else { continue };
                if body.bio_signals == 0 || !body.bio_done() { continue; }
                let Some(mut actual) = body.organics.iter().filter(|o| o.analysed)
                    .map(|o| nexus_data::exobio::species(&o.species_symbol).map(|s| s.name))
                    .collect::<Option<Vec<_>>>() else { continue };
                actual.sort_unstable();
                actual.dedup();
                if !actual.is_empty() { cases.push((snapshot, actual)); }
            }
        }
        if cases.is_empty() { ui.label("No complete bodies with earlier predictions."); return; }
        cases.sort_by_key(|(s,_)| s.at);
        let cutoff = cases[cases.len()*4/5].0.at;
        for (label, recent) in [("Earlier",false), ("Latest observations",true)] {
            for dss in [false,true] {
                let mut score = Score::default();
                for (s,actual) in &cases {
                    if (s.at >= cutoff) == recent && s.dss == dss { score.add(&s.ranked, actual); }
                }
                if score.bodies == 0 { continue; }
                ui.strong(format!("{label} · {} · {} bodies · {}/{} species predicted · {} in top three",
                    if dss {"DSS genera"} else {"Without DSS genera"},score.bodies,score.recalled,score.actual,score.top3));
                for (i,(n,hits,sum)) in score.bins.iter().copied().enumerate() {
                    if n>0 {ui.label(format!("{}–{}% · mean prediction {:.1}% · observed {hits}/{n} ({:.1}%)", i*25,i*25+25,100.*sum/n as f64,100.*hits as f64/n as f64));}
                }
            }
        }
        ui.small(format!("Latest group begins {} · approximately the newest fifth, keeping ties together.", cutoff.to_iso()));
    });
}

#[test]
fn calibration_counts_misses_and_top_three_separately() {
    let mut s = Score::default();
    s.add(
        &[
            ("A".into(), 1.),
            ("B".into(), 0.8),
            ("C".into(), 0.5),
            ("D".into(), 0.1),
        ],
        &["A", "D", "E"],
    );
    assert_eq!((s.actual, s.recalled, s.top3), (3, 2, 1));
    assert_eq!((s.bins[3].0, s.bins[3].1, s.bins[0].1), (2, 1, 1));
}
