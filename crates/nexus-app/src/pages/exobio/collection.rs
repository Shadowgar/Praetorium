//! Personal analysis goals are separate from financial accounting and prediction.
use super::{GameState, Ui, credits, footnote, untouched};
use nexus_data::exobio::{self, Species};
use std::collections::BTreeSet;

#[derive(Default)]
pub(super) struct Study {
    query: String,
    missing: bool,
    tracked_only: bool,
    goals: BTreeSet<&'static str>,
    expanded: Option<&'static str>,
}

fn analysed(gs: &GameState) -> BTreeSet<&'static str> {
    let mut records = BTreeSet::new();
    for (_, _, symbol, variant) in gs.exobio.latest_analysis.keys() {
        let Some(s) = exobio::species(symbol) else { continue };
        records.insert(s.codex);
        if let Some((parent, v)) = variant.as_deref().and_then(exobio::variant_by_codex)
            && parent.codex == s.codex && v.in_codex
        {
            records.insert(v.codex);
        }
    }
    records
}

fn track(ui: &mut Ui, goals: &mut BTreeSet<&'static str>, id: &'static str) {
    let mut tracked = goals.contains(id);
    if ui.checkbox(&mut tracked, "Track").changed() {
        if tracked { goals.insert(id); } else { goals.remove(id); }
    }
}

fn visible(s: &Species, study: &Study, seen: &BTreeSet<&str>, query: &str) -> bool {
    let wanted = |id: &str| (!study.tracked_only || study.goals.contains(id)) && (!study.missing || !seen.contains(id));
    let species_match = query.is_empty() || s.name.to_lowercase().contains(query);
    (species_match && wanted(s.codex)) || s.variants.iter().any(|v| v.in_codex && wanted(v.codex)
        && (species_match || v.colour.to_lowercase().contains(query)))
}

pub(super) fn show(ui: &mut Ui, gs: &GameState, study: &mut Study) -> Option<usize> {
    let seen = analysed(gs);
    let bio = &gs.exobio;
    ui.horizontal_wrapped(|ui| {
        ui.strong(format!("{} of {} goals analysed", study.goals.intersection(&seen).count(), study.goals.len()));
        ui.label(format!("{} listed · {} recorded proceeds", bio.unsold.len(), credits(bio.sold_total)));
    });
    if bio.listed_at_death > 0 {
        ui.label(format!("{} analyses listed at death · {} may already have sold without itemization", bio.listed_at_death, bio.uncertain_at_death));
    }
    footnote(ui, "Completed journal analyses count even after a sale or death. Missing means absent from this history. Goals last until exit or commander change.");
    ui.horizontal_wrapped(|ui| {
        ui.add(egui::TextEdit::singleline(&mut study.query).hint_text("Species or colour").desired_width(170.0));
        ui.checkbox(&mut study.missing, "Missing only");
        ui.checkbox(&mut study.tracked_only, "Tracked only");
    });
    let query = study.query.trim().to_lowercase();
    let mut rows: Vec<_> = exobio::all_species().iter().filter(|s| !s.codex.is_empty() && visible(s, study, &seen, &query)).collect();
    rows.sort_by_key(|s| s.name);
    let mut target = None;
    egui::ScrollArea::vertical().id_salt("bio-collection").show(ui, |ui| {
        if rows.is_empty() { ui.label("No matching goals or species. Clear the filters to browse."); }
        for s in rows {
            ui.push_id(s.codex, |ui| {
                let open = study.expanded == Some(s.codex);
                ui.horizontal_wrapped(|ui| {
                    if ui.selectable_label(open, s.name).clicked() { study.expanded = (!open).then_some(s.codex); }
                    ui.label(if seen.contains(s.codex) { "Analysed" } else { "Missing" });
                    track(ui, &mut study.goals, s.codex);
                });
                if open {
                    if let Some(index) = untouched::targets().iter().position(|t| t.codex == s.codex)
                        && ui.button("Prepare species search").clicked() { target = Some(index); }
                    for v in s.variants.iter().filter(|v| v.in_codex && !v.codex.is_empty()) {
                        ui.push_id(v.codex, |ui| ui.horizontal_wrapped(|ui| {
                            ui.label(format!("{} · {}", v.colour, v.key));
                            ui.label(if seen.contains(v.codex) { "Analysed" } else { "Missing" });
                            track(ui, &mut study.goals, v.codex);
                        }));
                    }
                    ui.separator();
                }
            });
        }
    });
    target
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn collection_counts_only_confirmed_species_and_matching_variants() {
        let mut gs = GameState::default();
        let (s, v) = exobio::all_species().iter().find_map(|s| s.variants.iter().find(|v| v.in_codex).map(|v| (s, v))).unwrap();
        let mut study = Study { tracked_only: true, missing: true, ..Default::default() };
        study.goals.insert(v.codex);
        assert!(visible(s, &study, &analysed(&gs), ""));
        gs.exobio.latest_analysis.insert((1, 2, s.codex.into(), None), nexus_journal::Timestamp(1));
        assert!(visible(s, &study, &analysed(&gs), ""));
        gs.exobio.latest_analysis.insert((1, 2, s.codex.into(), Some(v.codex.into())), nexus_journal::Timestamp(2));
        gs.exobio.on_death();
        let seen = analysed(&gs);
        assert!(seen.contains(s.codex) && seen.contains(v.codex));
        assert!(!visible(s, &study, &seen, ""));
    }
}
