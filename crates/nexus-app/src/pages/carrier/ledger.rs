//! Local session annotations kept separate from journal evidence.
use super::{Carrier, CarrierKind, GameState, Timestamp, Ui};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
enum Phase {
    #[default]
    Planned,
    Funded,
    Loading,
    Loaded,
    Transit,
    Unloading,
    Closed,
    Cancelled,
}

impl Phase {
    fn options(self) -> &'static [(Self, &'static str)] {
        use Phase::*;
        match self {
            Planned => &[(Funded, "Funded")],
            Funded => &[(Loading, "Loading")],
            Loading => &[(Loaded, "Loaded")],
            Loaded => &[(Transit, "In transit"), (Unloading, "Unload locally")],
            Transit => &[(Unloading, "Unloading")],
            Unloading => &[(Closed, "Closed")],
            Closed | Cancelled => &[],
        }
    }
}

#[derive(Clone, Default)]
struct Operation {
    description: String,
    stages: Vec<(Timestamp, Phase)>,
}

impl Operation {
    fn phase(&self) -> Phase {
        self.stages.last().map(|s| s.1).unwrap_or_default()
    }
}

pub(super) fn panel(ui: &mut Ui, gs: &GameState, kind: CarrierKind, c: &Carrier, now: Timestamp) {
    let Some(market) = c.id.filter(|id| *id != 0) else {
        return;
    };
    let id = ui.id().with((
        "operations",
        &gs.cmdr.fid,
        &gs.cmdr.name,
        gs.session.start.0,
        kind.label(),
        market,
    ));
    let mut log = ui
        .data(|d| d.get_temp::<Vec<Operation>>(id))
        .unwrap_or_default();
    let mut draft = ui
        .data(|d| d.get_temp::<String>(id.with("draft")))
        .unwrap_or_default();
    ui.push_id(id, |ui| ui.collapsing("Carrier operations · this session", |ui| {
        ui.strong("Journal evidence");
        let mut any = false;
        for row in gs.financial.carrier_movements.iter().rev().filter(|m| m.market_id == market) {
            any = true;
            let direction = if row.tonnes > 0 { "To carrier" } else { "To ship" };
            let name = nexus_data::commodities::display_name(&row.symbol);
            ui.label(format!("{} · {direction} · {} t {name}", row.at.to_local_string("%H:%M:%S"), row.tonnes.abs()));
            ui.small(row.purchase_cost.map_or_else(|| "Basis unknown".into(), |cost| format!("Purchase basis {} · no new expense", crate::widgets::credits(cost))));
        }
        if !any { ui.label("No confirmed transfers at this carrier."); }
        if let Some(jump) = &c.pending_jump { ui.label(format!("Scheduled · {} · arrival unconfirmed", jump.system)); }
        for jump in c.jumps.iter().rev().filter(|j| j.ts >= gs.session.start) {
            ui.label(format!("{} · confirmed jump · {}",jump.ts.to_local_string("%H:%M:%S"),jump.system));
        }
        if !c.stats_updated.is_zero() {
            ui.label(format!("{} · reported total cargo {} t",c.stats_updated.to_local_string("%d %b %H:%M"),c.space.cargo));
        }
        ui.small("Transfers are not fills or payments. Total stock includes other activity. Check the current manifest and orders before assigning progress.");
        ui.separator();
        ui.strong("Manual progress");
        ui.small("Temporary notes for this session. Stage changes reflect your report only.");
        ui.horizontal_wrapped(|ui| {
            ui.add(egui::TextEdit::singleline(&mut draft).hint_text("Commodity, tonnes and destination").desired_width(260.).char_limit(140));
            if ui.add_enabled(!draft.trim().is_empty(),egui::Button::new("Start plan")).clicked() {
                log.push(Operation { description: std::mem::take(&mut draft), stages: vec![(now, Phase::Planned)] });
            }
        });
        for (index,op) in log.iter_mut().enumerate().rev() {
            ui.push_id(index, |ui| {
                ui.separator();
                ui.strong(&op.description);
                let phase = op.phase();
                for (at,step) in &op.stages { ui.label(format!("{} · {step:?}",at.to_local_string("%H:%M:%S"))); }
                ui.horizontal_wrapped(|ui| {
                    for &(next,label) in phase.options() {
                        if ui.button(label).clicked() { op.stages.push((now,next)); }
                    }
                    if !phase.options().is_empty() && ui.button("Cancel plan").clicked() { op.stages.push((now,Phase::Cancelled)); }
                    if op.stages.len()>1 && ui.button("Undo last stage").clicked() { op.stages.pop(); }
                });
            });
        }
    }));
    ui.data_mut(|d| {
        d.insert_temp(id, log);
        d.insert_temp(id.with("draft"), draft);
    });
}

#[test]
fn carrier_operation_stages_allow_local_offload_and_stop_at_closure() {
    assert!(
        Phase::Loaded
            .options()
            .iter()
            .any(|s| s.0 == Phase::Unloading)
    );
    assert!(
        Phase::Transit
            .options()
            .iter()
            .all(|s| s.0 != Phase::Closed)
    );
    assert!(Phase::Cancelled.options().is_empty() && Phase::Closed.options().is_empty());
}
