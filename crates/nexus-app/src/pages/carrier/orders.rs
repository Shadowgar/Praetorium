use super::{Carrier, CarrierKind, Timestamp, Ui, bulk, route_system};
use nexus_model::carrier::TradeOrder;

fn distinct(a: &Carrier, b: &Carrier) -> bool {
    matches!((a.id,b.id), (Some(x),Some(y)) if x > 0 && y > 0 && x != y)
        && (a.callsign.trim().is_empty()
            || !a.callsign.trim().eq_ignore_ascii_case(b.callsign.trim()))
}

pub(super) fn compare(ui: &mut Ui, live: &[(CarrierKind, &Carrier)], now: Timestamp) {
    ui.collapsing("Compare carrier snapshots", |ui| {
        if !distinct(live[0].1, live[1].1) {
            ui.label("Carrier identities overlap or are incomplete. Refresh Carrier Management before comparing.");
            return;
        }
        ui.small("Current commander only. Squadron assets are shared. Other members’ orders and jump plans may be missing.");
        for &(kind, c) in live {
            ui.separator();
            ui.strong(format!("{} · {} · {}", kind.label(), c.callsign, route_system(c, now).unwrap_or("Position uncertain")));
            let observed = |t:Timestamp| t > Timestamp::ZERO && t <= now;
            if observed(c.stats_updated) && c.space.total_capacity > 0 && c.space.cargo >= 0 && c.space.free_space >= 0
                && c.space.cargo.saturating_add(c.space.free_space) <= c.space.total_capacity {
                ui.label(format!("Cargo {} t · free {} t · {}",c.space.cargo,c.space.free_space,c.stats_updated.to_iso()));
            } else {ui.label("Space unknown");}
            if let Some(bank)=bulk::available(c).filter(|_| observed(c.balance_updated)) {
                ui.label(format!("Available {} · {}",crate::widgets::credits(bank),c.balance_updated.to_iso()));
            } else {ui.label("Available funds unconfirmed");}
            if observed(c.fuel_updated) && c.fuel >= 0 {
                ui.label(format!("Fuel {} t · {}",c.fuel,c.fuel_updated.to_iso()));
            } else {ui.label("Fuel unknown");}
            ui.label(if c.pending_decommission || c.decommission.is_some() {"Decommission recorded"}
                else if c.jump_timer(now).is_some() || c.pending_jump.is_some() {"Check jump schedule and cooldown"}
                else {"No jump timer recorded · verify access and range"});
        }
    });
}

#[derive(Default, Clone, PartialEq)]
struct Offer {
    station: String,
    pad: String,
    tonnes: i64,
    price: i64,
}

fn draft(c: &Carrier, o: &TradeOrder, d: &Offer, now: Timestamp) -> Result<String, &'static str> {
    let Some(system) = route_system(c, now) else {
        return Err("Confirm carrier position first.");
    };
    if c.callsign.trim().is_empty()
        || o.commodity.trim().is_empty()
        || c.pending_jump.is_some()
        || [c.located, o.updated]
            .iter()
            .any(|t| *t <= Timestamp::ZERO || *t > now)
    {
        return Err("Check carrier identity, schedule, position and dated order.");
    }
    let price = o.price.filter(|p| *p > 0).ok_or("Order price unknown.")?;
    let (direction, limit, payout) = match (o.purchase.unwrap_or(0), o.sale.unwrap_or(0)) {
        (n, 0) if n > 0 => ("Loading", n, price.saturating_sub(d.price)),
        (0, n) if n > 0 => ("Unloading", n, d.price.saturating_sub(price)),
        _ => return Err("Order direction or quantity unclear."),
    };
    if d.station.trim().is_empty()
        || d.pad.is_empty()
        || d.price <= 0
        || payout <= 0
        || !(1..=limit).contains(&d.tonnes)
    {
        return Err(
            "Set the station, pad, positive spread and confirmed tonnes within the recorded order.",
        );
    }
    let market = if o.black_market {
        "Black market"
    } else {
        "Market"
    };
    Ok(format!(
        "{direction} · {} t {} · {} in {system} ↔ {} ({} pad) · {market} · carrier {price} Cr/t · station {} Cr/t · gross {payout} Cr/t · order {} · position {}",
        d.tonnes,
        o.commodity,
        c.callsign,
        d.station.trim(),
        d.pad,
        d.price,
        o.updated.to_iso(),
        c.located.to_iso()
    ))
}

pub(super) fn announcement(ui: &mut Ui, c: &Carrier, o: &TradeOrder, now: Timestamp) {
    ui.collapsing("Review trade announcement", |ui| {
        let key=ui.id().with((&c.callsign,c.located,o.price,o.purchase,o.sale));
        let mut d=ui.data(|m|m.get_temp::<Offer>(key)).unwrap_or_default();
        ui.small("Enter the other station in this system. Verify both markets, access and remaining quantity in game. Recorded orders omit fills.");
        ui.add(egui::TextEdit::singleline(&mut d.station).hint_text("Station").char_limit(80));
        ui.horizontal_wrapped(|ui|{
            ui.label("Largest pad");
            for pad in ["S","M","L"] {ui.selectable_value(&mut d.pad,pad.into(),pad);}
        });
        bulk::number(ui,"Station Cr/t",&mut d.price,1_000_000_000);
        bulk::number(ui,"Confirmed tonnes",&mut d.tonnes,1_000_000);
        match draft(c,o,&d,now) {
            Err(reason)=>{ui.label(reason);}
            Ok(text)=>{
                ui.label(&text);
                if ui.button("Confirm details and copy").clicked() {
                    ui.ctx().copy_text(format!("{text} · manually confirmed {}",now.to_iso()));
                }
            }
        }
        ui.data_mut(|m|m.insert_temp(key,d));
    });
}

#[test]
fn carrier_order_review_keeps_assets_and_directions_separate() {
    let mut c = Carrier::default();
    c.id = Some(1);
    c.callsign = "AAA-123".into();
    c.located = Timestamp(20);
    c.system = Some("Sol".into());
    let mut other = c.clone();
    other.id = Some(2);
    assert!(!distinct(&c, &other));
    other.callsign = "BBB-123".into();
    assert!(distinct(&c, &other));
    let mut o = TradeOrder {
        commodity: "Gold".into(),
        purchase: Some(10),
        sale: None,
        price: Some(500),
        black_market: false,
        updated: Timestamp(25),
    };
    let mut d = Offer {
        station: "Galileo".into(),
        pad: "L".into(),
        tonnes: 8,
        price: 400,
    };
    let now = Timestamp(30);
    let text = draft(&c, &o, &d, now).unwrap();
    for part in [
        "Loading",
        "8 t Gold",
        "AAA-123 in Sol",
        "Galileo (L pad)",
        "gross 100 Cr/t",
        &o.updated.to_iso(),
        &c.located.to_iso(),
    ] {
        assert!(text.contains(part));
    }
    o.sale = o.purchase.take();
    assert!(draft(&c, &o, &d, now).is_err());
    d.price = 650;
    assert!(draft(&c, &o, &d, now).unwrap().contains("gross 150 Cr/t"));
    assert!(draft(&c, &o, &d, Timestamp(24)).is_err());
    d.tonnes = 11;
    assert!(draft(&c, &o, &d, now).is_err());
}
