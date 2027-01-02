use super::*;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Role {
    Mining,
    Hauling,
    Exploration,
    Exobiology,
    Combat,
    Multirole,
}
impl Role {
    pub(super) fn parse(q: &str) -> Option<Self> {
        if q.contains("multirole") || q.contains("multi-role") {
            Some(Self::Multirole)
        } else if q.contains("exobiolog") {
            Some(Self::Exobiology)
        } else if q.contains("explor") {
            Some(Self::Exploration)
        } else if q.contains("mining") {
            Some(Self::Mining)
        } else if q.contains("haul") || q.contains("cargo") {
            Some(Self::Hauling)
        } else if q.contains("combat") {
            Some(Self::Combat)
        } else {
            None
        }
    }
    pub(super) fn tools(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Self::Mining => &[
                ("mining laser", "hpt_mininglaser"),
                ("refinery", "int_refinery"),
                ("prospector", "int_dronecontrol_prospector"),
                ("collector", "int_dronecontrol_collection"),
            ],
            Self::Exploration | Self::Exobiology => &[
                ("surface scanner", "int_detailedsurfacescanner"),
                ("fuel scoop", "int_fuelscoop"),
            ],
            Self::Hauling => &[("cargo rack", "int_cargorack")],
            Self::Combat => &[
                ("shield", "int_shieldgenerator"),
                ("pulse laser", "hpt_pulselaser"),
            ],
            Self::Multirole => &[
                ("shield", "int_shieldgenerator"),
                ("fuel scoop", "int_fuelscoop"),
                ("cargo rack", "int_cargorack"),
            ],
        }
    }
    pub(super) fn briefing(self) -> &'static str {
        match self {
            Self::Mining => "Laser mining · check limpets and sustained draw.",
            Self::Exobiology => "Verify Artemis suit, landing footprint and surface gravity.",
            Self::Exploration => "Check scoop rate and repair supplies before departure.",
            Self::Hauling => "Keep existing cargo. Check laden range and pad at both ends.",
            Self::Combat => "Check weapon draw, resistances and boost before engagement.",
            Self::Multirole => "Keep a shield, cargo space and refuelling capability.",
        }
    }
    pub(super) fn recipe(
        self,
        q: &str,
        plan: &Plan,
    ) -> Result<
        (
            String,
            &'static eng::Blueprint,
            Option<&'static eng::Experimental>,
        ),
        String,
    > {
        let drive = match self {
            Self::Mining | Self::Combat => false,
            _ => true,
        };
        let choices = [
            ("PowerDistributor", "PowerDistributor_HighFrequency"),
            ("FrameShiftDrive", "FSD_LongRange"),
        ];
        let mut matches = vec![];
        for m in &plan.fitted {
            for bp in eng::blueprints_for_module(&m.item) {
                if !bp.name.is_empty() && q.contains(&bp.name.to_lowercase())
                    || !bp.symbol.is_empty() && q.contains(&bp.symbol.to_lowercase())
                {
                    matches.push((m.slot.clone(), bp));
                }
            }
        }
        if matches.len() > 1 && matches.iter().any(|(slot, _)| q.contains(&slot.to_lowercase())) {
            matches.retain(|(slot, _)| q.contains(&slot.to_lowercase()));
        }
        if matches.len() > 1 {
            return Err("Choose one engineering blueprint for this order.".into());
        }
        let (slot, default) = choices[usize::from(drive)];
        let (slot, bp) = if let Some(pair) = matches.pop() {
            pair
        } else {
            let m = plan.module_in(slot).ok_or("Refresh core equipment in Loadout.")?;
            (
                slot.to_owned(),
                eng::blueprint_for(&m.item, default).ok_or("No compatible blueprint for this fit.")?,
            )
        };
        let m = plan.module_in(&slot).unwrap();
        let requested = eng::experimentals_for(&m.item)
            .into_iter()
            .find(|e| q.contains(&e.name.to_lowercase()));
        if requested.is_none()
            && eng::experimentals()
                .iter()
                .any(|e| !e.name.is_empty() && q.contains(&e.name.to_lowercase()))
        {
            return Err("The named experimental effect is incompatible with this target.".into());
        }
        let effect = if let Some(e) = requested {
            Some(e)
        } else if bp.is("PowerDistributor_HighFrequency") && !q.contains("no experimental") {
            Some(eng::experimental("special_powerdistributor_fast").ok_or("Missing effect recipe.")?)
        } else {
            m.experimental.as_deref().and_then(eng::experimental)
        };
        if bp.max_grade() < 5 || !bp.merc_coins.is_empty() {
            return Err("Choose a supported G5 workshop blueprint.".into());
        }
        Ok((slot, bp, effect))
    }
}

pub(super) fn named_target(q: &str, ship: &nexus_model::fleet::Ship) -> bool {
    let Some((_, tail)) = q.split_once("my ") else {
        return true;
    };
    let Some((name, _)) = tail.split_once(" for ") else {
        return true;
    };
    let norm = |s: &str| s.to_ascii_lowercase().replace('-', " ");
    let target = norm(name.trim());
    ["ship", "current ship", "active ship"].contains(&target.as_str())
        || norm(&ship.name) == target
        || norm(&nexus_data::ships::ship_name(&ship.ship_type))
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .starts_with(&(target.clone() + " "))
        || norm(&nexus_data::ships::ship_name(&ship.ship_type)) == target
}
