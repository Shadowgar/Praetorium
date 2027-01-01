use crate::widgets::{credits, duration};
use egui::Ui;
use nexus_journal::Timestamp;
use nexus_model::GameState;

#[derive(Default)]
struct Receipts {
    seconds: i64,
    charts: i64,
    biology: i64,
    bonuses: i64,
    rewarded: usize,
    listed: usize,
    incomplete: usize,
}

impl Receipts {
    fn read(gs: &GameState) -> Option<Self> {
        let start = gs.session.start;
        let end = gs.session.end.unwrap_or(gs.last_event);
        if start <= Timestamp::ZERO || end < start {
            return None;
        }
        let within = |t: Timestamp| (start..=end).contains(&t);
        let mut out = Self {
            seconds: end.0 - start.0,
            ..Default::default()
        };
        for sale in gs.exploration.sales.iter().rev().filter(|s| within(s.ts)) {
            if sale.earnings <= 0 {
                out.incomplete += 1;
                continue;
            }
            out.charts = out.charts.checked_add(sale.earnings)?;
        }
        for &(_, total) in gs.exobio.sales.iter().filter(|s| within(s.0)) {
            if total <= 0 {
                out.incomplete += 1;
                continue;
            }
            out.biology = out.biology.checked_add(total)?;
        }
        for receipt in gs
            .exobio
            .receipts
            .iter()
            .filter(|s| within(s.at) && s.total > 0)
        {
            for row in receipt.samples.iter() {
                out.listed += 1;
                if row.bonus > 0 {
                    out.bonuses = out.bonuses.checked_add(row.bonus)?;
                    out.rewarded += 1;
                }
            }
        }
        out.incomplete += gs
            .exobio
            .unlisted_sales
            .iter()
            .filter(|t| within(**t))
            .count();
        Some(out)
    }
    fn hourly(&self, total: i64) -> Option<i64> {
        if self.seconds <= 0 || total <= 0 {
            return None;
        }
        i64::try_from(i128::from(total) * 3600 / i128::from(self.seconds)).ok()
    }
}

pub(in crate::pages) fn survey_receipts(ui: &mut Ui, gs: &GameState) {
    ui.collapsing("Survey earnings and data at risk",|ui|{
        if let Some(r)=Receipts::read(gs){
            ui.strong(format!("Recorded session · {}",duration(r.seconds)));
            for (name,amount) in [("Cartography",r.charts),("Vista Genomics",r.biology)]{
                if amount==0 {ui.label(format!("{name} · no priced receipts"));continue;}
                let rate=r.hourly(amount).map_or_else(||"elapsed rate unavailable".into(),|n|format!("{}/h",credits(n)));
                ui.label(format!("{name} · {} paid · {rate}",credits(amount)));
            }
            if r.listed>0 {ui.label(format!("Vista bonuses included · {} on {} of {} listed samples",credits(r.bonuses),r.rewarded,r.listed));}
            if r.incomplete>0 {ui.label(format!("{} incomplete sales excluded",r.incomplete));}
            ui.small(format!("Gross receipts since login through the last recorded event or session end. Includes data gathered earlier and time spent on other activities. All session operating costs · {}.",credits(gs.cash_flow().operating())));
        } else {ui.label("Session receipts unavailable");}
        ui.separator();
        ui.strong("Unsold estimates · excluded from receipts");
        let charts=gs.exploration.unsold_value();
        if charts<=0 && gs.exploration.unsold().next().is_some(){ui.label("Cartography value unknown");}
        else {ui.label(format!("Cartography · {}",credits(charts)));}
        if gs.exobio.doubtful_sales().next().is_some() || gs.exobio.unsold.iter().any(|s|s.value<=0){
            ui.label("Vista holdings uncertain. Check unlisted sales and sample values.");
        }else{
            let base=gs.exobio.unsold.iter().map(|s|s.value).sum();
            ui.label(format!("Vista · {} base · {} with expected bonuses",credits(base),credits(gs.exobio.unsold_value())));
        }
    });
}

#[test]
fn survey_rates_exclude_prior_sales_unsold_estimates_and_duplicate_bonuses() {
    use nexus_model::exploration::DataSale;
    let mut gs = GameState::default();
    assert!(Receipts::read(&gs).is_none());
    gs.session.start = Timestamp(100);
    gs.session.end = Some(Timestamp(1900));
    gs.last_event = Timestamp(2000);
    for t in [99, 100, 1900, 1901] {
        gs.exploration.sales.push(DataSale {
            ts: Timestamp(t),
            systems: 1,
            earnings: 500,
        });
    }
    gs.exobio.on_sell(
        &serde_json::from_str(r#"{"BioData":[{"Value":100,"Bonus":400}]}"#).unwrap(),
        Timestamp(110),
    );
    gs.exobio.unlisted_sales.push(Timestamp(120));
    let r = Receipts::read(&gs).unwrap();
    assert_eq!(
        (r.charts, r.biology, r.bonuses, r.incomplete),
        (1000, 500, 400, 1)
    );
    assert_eq!(r.hourly(r.charts + r.biology), Some(3000));
    gs.session.end = Some(gs.session.start);
    assert_eq!(Receipts::read(&gs).unwrap().hourly(500), None);
}
