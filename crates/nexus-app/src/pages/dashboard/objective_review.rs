//! Debug-only replay records. Never inserted into the objective service.
use super::{Access, GoalStatus, Objective, Section};
use crate::objectives::{
    Author, Criterion, Draft, HistoryEntry, HistoryKind, Memory, Step,
    plan::{DisplayRevision, PlanProposal, fixture_input},
};
use nexus_model::Model;
use std::sync::Arc;

pub(crate) struct ObjectiveReview {
    scenario: String,
    revision: DisplayRevision,
    pub memory: Memory,
    pub plan: Option<Arc<PlanProposal>>,
}

impl ObjectiveReview {
    pub(crate) fn access(&self) -> Access {
        if self.memory.active.is_none() && !self.memory.objectives.is_empty() {
            Access::SavedReview
        } else {
            Access::Editable
        }
    }

    pub(crate) fn sync(
        slot: &mut Option<Self>,
        ctx: &egui::Context,
        tab: Option<&str>,
        model: &Model,
        screenshot: bool,
    ) {
        let key = tab.and_then(|s| s.strip_prefix("dashboard-r12-objective-"));
        let Some((scenario, detail)) = key.map(|s| s.split_once('-').unwrap_or((s, ""))) else {
            *slot = None;
            return;
        };
        // Interactive fixtures require the dedicated synthetic replay journals.
        // A fresh empty profile exercises the real Create flow for None.
        if !screenshot
            && (!detail.is_empty()
                || scenario == "none"
                || !model
                    .active()
                    .is_some_and(|gs| gs.cmdr.name == "Mara Voss (Fixture)" && gs.cmdr.fid == "F1"))
        {
            *slot = None;
            return;
        }
        if let Some(old) = slot.as_ref()
            && old.scenario == scenario
            && old.revision == fixture_input(&old.memory, 1, model, true).display_revision(1)
        {
            return;
        }
        *slot = Self::new(scenario, model);
        if slot.is_none() {
            return;
        }
        if !screenshot {
            ctx.data_mut(|d| d.insert_temp(egui::Id::new("objective-review-ready"), true));
        } else if let Some(index) = ["decision", "plan", "alternatives", "results", "lifecycle"]
            .iter()
            .position(|s| *s == detail)
        {
            ctx.data_mut(|d| {
                d.insert_temp(egui::Id::new("dashboard-details"), Section::Objective);
                d.insert_temp(egui::Id::new("objective-preview"), index);
            });
        }
    }

    fn new(scenario: &str, model: &Model) -> Option<Self> {
        let gs = model.active()?;
        let mut memory = Memory::default();
        let status = match scenario {
            "paused" => GoalStatus::Paused,
            "completed" => GoalStatus::Completed,
            "none" | "active" | "accepted" | "blocked" | "proposed" => GoalStatus::Running,
            _ => return None,
        };
        if scenario != "none" {
            let mut draft = Draft {
                title: "Fund an exploration expedition".into(),
                description: "exploration".into(),
                criterion: Criterion::CreditBalance(if status == GoalStatus::Completed {
                    100_000_000
                } else {
                    300_000_000
                }),
                ..Default::default()
            };
            if scenario == "active" {
                draft.steps.push(Step {
                    text: "Review the exploration loadout".into(),
                    milestone: false,
                    done: false,
                });
            }
            let progress = crate::objectives::evaluate(&draft.criterion, gs);
            let mut history = vec![HistoryEntry {
                at: gs.session.start,
                change: HistoryKind::Created,
            }];
            if let Some(p) = &progress {
                history.push(HistoryEntry {
                    at: p.observed_at.unwrap_or(gs.last_event),
                    change: HistoryKind::Progress(p.clone()),
                });
            }
            if status == GoalStatus::Running {
                memory.active = Some(1);
            } else {
                history.push(HistoryEntry {
                    at: gs.last_event,
                    change: HistoryKind::Status(status),
                });
            }
            memory.objectives.push(Objective {
                id: 1,
                author: Author::Commander,
                status,
                progress,
                draft,
                history,
            });
        }
        if matches!(scenario, "accepted" | "blocked") {
            crate::objectives::mission::populate_mission_fixture(
                &mut memory,
                scenario == "blocked",
            );
        }
        let input = fixture_input(&memory, 1, model, true);
        let plan = if scenario == "proposed" {
            Some(Arc::new(input.generate(1).ok()?))
        } else {
            None
        };
        Some(Self {
            scenario: scenario.into(),
            revision: input.display_revision(1),
            memory,
            plan,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::objectives::plan::mapping_fixture;

    #[test]
    fn interactive_scope_retains_proposal_and_inactive_status() {
        let (mut model, _) = mapping_fixture();
        let ctx = egui::Context::default();
        let mut slot = None;
        let tab = Some("dashboard-r12-objective-proposed");
        ObjectiveReview::sync(&mut slot, &ctx, tab, &model, false);
        assert!(slot.is_none());
        model.active_mut().unwrap().cmdr.name = "Mara Voss (Fixture)".into();
        ObjectiveReview::sync(&mut slot, &ctx, tab, &model, false);
        let first = slot.as_ref().unwrap().plan.clone().unwrap();
        ObjectiveReview::sync(&mut slot, &ctx, tab, &model, false);
        assert!(Arc::ptr_eq(
            &first,
            slot.as_ref().unwrap().plan.as_ref().unwrap()
        ));
        assert!(slot.as_ref().unwrap().memory.mission_view(1).is_none());
        for (case, status) in [
            ("paused", GoalStatus::Paused),
            ("completed", GoalStatus::Completed),
        ] {
            let key = format!("dashboard-r12-objective-{case}");
            ObjectiveReview::sync(&mut slot, &ctx, Some(&key), &model, false);
            let fixture = slot.as_ref().unwrap();
            assert!(fixture.memory.active.is_none());
            let saved = fixture.access().record(&fixture.memory).unwrap();
            assert_eq!(saved.status, status);
            assert!(fixture.plan.is_none() && fixture.memory.mission_view(1).is_none());
        }
        model.active_mut().unwrap().cmdr.fid = "Other".into();
        ObjectiveReview::sync(&mut slot, &ctx, tab, &model, false);
        assert!(slot.is_none());
    }
}
