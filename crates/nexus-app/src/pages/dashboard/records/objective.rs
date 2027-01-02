//! A read-only projection. Only Objectives can validate and accept a proposal.
use super::*;
use crate::objectives::{
    Memory, Progress,
    opportunities::Opportunity,
    plan::{PlanProposal, PlanState, PrerequisiteState},
};
use std::sync::{Arc, Weak};
use system::{grid, line_at, note};

pub(in crate::pages::dashboard) fn activity_options(options: &[&Opportunity]) -> Vec<String> {
    options
        .iter()
        .map(|item| {
            format!(
                "{} · {} · {} {} {}",
                item.short_action(),
                item.destination,
                item.outcome,
                item.requires,
                item.evidence
            )
        })
        .collect()
}

pub(super) const TABS: &[&str] = &[
    "Decision",
    "Plan & milestones",
    "Alternatives",
    "Evidence & results",
    "Lifecycle",
];
#[derive(Default)]
pub(in crate::pages::dashboard) struct Selection {
    identity: Option<Id>,
    proposal: Weak<PlanProposal>,
    pub(in crate::pages::dashboard) tab: usize,
    candidate: usize,
    pub(super) explain: bool,
    activity_key: Option<String>,
    reviewed: Option<ReviewedCandidate>,
}

#[derive(PartialEq)]
struct ReviewedCandidate {
    offer: Option<Opportunity>,
    evaluation: Option<(String, String, String)>,
}

impl ReviewedCandidate {
    fn resolve(key: &str, options: &[&Opportunity], evaluated: &[(String, String, String)]) -> Option<Self> {
        let mut offers = options.iter().copied().filter(|o| o.id == key);
        let mut records = evaluated.iter().filter(|r| r.0 == key);
        let offer = offers.next();
        let evaluation = records.next();
        if key.trim().is_empty() || (offer.is_none() && evaluation.is_none())
            || offers.next().is_some() || records.next().is_some()
        {
            return None;
        }
        Some(Self { offer: offer.cloned(), evaluation: evaluation.cloned() })
    }
}

impl Selection {
    pub(in crate::pages::dashboard) fn activity_choice(&self) -> Option<(&str, bool)> {
        if self.tab != 2 { return None; }
        Some((self.activity_key.as_deref()?, self.candidate != usize::MAX && self.reviewed.is_some()))
    }

    pub(in crate::pages::dashboard) fn inspect_candidate(&mut self, key: String, view: &View<'_>) {
        let evaluated = view.proposal.and_then(|p| p.mission.as_ref())
            .map(|m| m.candidate_records()).unwrap_or_default();
        self.reviewed = ReviewedCandidate::resolve(&key, &view.options(), &evaluated);
        self.candidate = usize::MAX;
        self.tab = 2;
        self.activity_key = Some(key);
    }

    pub(in crate::pages::dashboard) fn bind(&mut self, v: &View<'_>) {
        let same = match (&self.proposal.upgrade(), v.proposal) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        };
        if self.identity != Some(v.identity) || !same {
            let carry = self.identity == Some(v.identity) && self.tab == 2 && self.activity_key.is_some();
            *self = Self {
                activity_key: if carry { self.activity_key.take() } else { None },
                reviewed: if carry { self.reviewed.take() } else { None },
                candidate: if carry { usize::MAX } else { 0 },
                tab: if carry { 2 } else { 0 },
                identity: Some(v.identity),
                proposal: v.proposal.map(Arc::downgrade).unwrap_or_default(),
                ..Default::default()
            };
        }
    }
}

pub(in crate::pages::dashboard) struct View<'a> {
    gs: &'a GameState,
    pub(in crate::pages::dashboard) pending: bool,
    pub(in crate::pages::dashboard) trade_summary: bool,
    pub(in crate::pages::dashboard) income: Option<(String,String)>,
    memory: Option<&'a Memory>,
    pub(super) item: Option<&'a Objective>,
    mission: Option<&'a MissionView>,
    advice: Option<&'a Guidance>,
    proposal: Option<&'a Arc<PlanProposal>>,
    progress: Option<Progress>,
    access: Access,
    live: bool,
    pub(in crate::pages::dashboard) identity: Id,
}
fn money(n: u64) -> String {
    format!("{} Cr", nexus_data::names::group_unsigned(n))
}
impl<'a> View<'a> {
    pub(in crate::pages::dashboard) fn new(
        gs: &'a GameState,
        memory: Option<&'a Memory>,
        mission: Option<&'a MissionView>,
        advice: Option<&'a Guidance>,
        proposal: Option<&'a Arc<PlanProposal>>,
        live: bool,
        access: Access,
    ) -> Self {
        let item = memory.and_then(|m| access.record(m));
        let identity = Id::new((
            &gs.cmdr.fid,
            &gs.cmdr.name,
            gs.session.start.0,
            item.map(|o| {
                (
                    o.id,
                    o.status as u8,
                    &o.draft.title,
                    memory.and_then(|m| m.mission_version(o.id)),
                )
            }),
            proposal.is_some(),
            access as u8,
        ));
        Self {
            gs,
            pending: false,
            trade_summary: false,
            income: None,
            memory,
            item,
            mission,
            advice,
            proposal,
            progress: item.and_then(|o| o.current_progress(live.then_some(gs))),
            access,
            live,
            identity,
        }
    }
    pub(in crate::pages::dashboard) fn options(&self) -> Vec<&'a Opportunity> {
        self.proposal
            .and_then(|p| p.mission.as_ref())
            .map(|p| p.ranked_opportunities())
            .unwrap_or_default()
    }

    fn empty(&self) -> (&'static str, &'static str, &'static str) {
        match self.access {
            Access::Loading => (
                "Loading objectives",
                "Waiting for this commander’s records.",
                "Open Objectives",
            ),
            Access::Unbound => (
                "Commander connection unavailable",
                "Check the commander and journal folder.",
                "Open Objectives",
            ),
            Access::Unavailable => (
                "Objective storage unavailable",
                "Review storage and reload options in Objectives.",
                "Review storage",
            ),
            Access::ReadOnly => (
                "Objectives are read-only",
                "Check storage access before creating a goal.",
                "Open Objectives",
            ),
            Access::Editable
                if self
                    .memory
                    .is_some_and(|m| m.objectives.is_empty() && m.active.is_none()) =>
            {
                (
                    "No active objective",
                    "Choose a goal to track with journal evidence or your own reports.",
                    "Create objective",
                )
            }
            Access::Editable if self.memory.is_some_and(|m| m.active.is_none()) => (
                "No active objective selected",
                "Choose a saved objective or start a new one.",
                "Choose objective",
            ),
            _ => (
                "Objective records unavailable",
                "Check the selected record in Objectives.",
                "Review storage",
            ),
        }
    }
    fn review(&self) -> Action {
        if let Some(o) = self.item {
            Action::Review(o.id)
        } else if self.access == Access::Editable
            && self
                .memory
                .is_some_and(|m| m.objectives.is_empty() && m.active.is_none())
        {
            Action::Create
        } else {
            Action::Open(Page::Objectives)
        }
    }
    pub(in crate::pages::dashboard) fn state(&self) -> &'static str {
        let Some(o) = self.item else {
            return self.empty().0;
        };
        if o.status != GoalStatus::Running {
            return o.status.label();
        }
        if let Some(m) = self.mission.filter(|m| !m.historical) {
            if m.blocked {
                return "Blocked";
            }
            if m.suspended {
                return "Suspended";
            }
            return if !m
                .timeline
                .iter()
                .any(|s| matches!(s.state, crate::presentation::StepState::Completed))
            {
                "Accepted"
            } else {
                "Executing"
            };
        }
        "Active"
    }
    fn scope(&self) -> &'static str {
        match self.access {
            Access::Loading => "Loading · retained",
            Access::Unbound => "Unbound · retained",
            Access::Unavailable => "Storage unavailable · retained",
            Access::ReadOnly => "Read-only",
            #[cfg(debug_assertions)]
            Access::SavedReview => "Isolated replay · saved record",
            Access::Editable if crate::launch::isolated() => "Isolated replay",
            Access::Editable if !self.live => "Offline · retained",
            Access::Editable => "Commander record",
        }
    }
    pub(in crate::pages::dashboard) fn activity_scope(&self) -> String {
        let source = if self.live { "Observed activity" } else { "Recorded activity" };
        let scope = match self.access {
            Access::Loading | Access::Unbound | Access::Unavailable => "Mission status unavailable".into(),
            _ => match self.mission.filter(|m| !m.historical) {
                Some(m) => format!("Accepted mission · {}", m.status),
                None => "No accepted Praetorium mission".into(),
            },
        };
        format!("{source} · {scope}")
    }
    fn context(&self) -> String {
        if let Some(m) = self.mission.filter(|m| !m.historical) {
            return format!("Accepted mission · {}", m.current_stop());
        }
        if let Some(p) = self.proposal {
            let stage = if p.steps.is_empty() { "Research" } else { "Proposed" };
            return format!("{stage} · no accepted mission");
        }
        if let Some(m) = self.mission {
            return format!("No accepted mission · History · {}", m.status);
        }
        "No accepted mission".into()
    }
    fn card_context(&self) -> String {
        if self.mission.is_some_and(|m| m.historical) && self.proposal.is_none() {
            "No accepted mission".into()
        } else {
            self.context()
        }
    }
    fn decision(&self) -> (String, String) {
        if self.live
            && self.item.is_none()
            && self.mission.is_none()
            && let Some(summary) = &self.income
        {
            return summary.clone();
        }
        let Some(g) = self.advice else {
            return (self.empty().0.into(), self.empty().1.into());
        };
        if matches!(
            self.access,
            Access::Loading | Access::Unbound | Access::Unavailable
        ) {
            return ("Check objective access".into(), self.empty().1.into());
        }
        if let Some(p) = self.proposal
            && p.mission.as_ref().is_some_and(|m| {
                matches!(
                    m.executive_decision(),
                    Some(crate::objectives::executive::Decision::Insufficient(_))
                )
            })
        {
            return (
                "Review the evidence gaps".into(),
                "Current research cannot establish a supported recommendation.".into(),
            );
        }
        let action = if g.target.is_empty() || self.mission.is_some_and(|m| m.leg.is_some()) {
            g.action.clone()
        } else {
            format!("{} · {}", g.action, g.target)
        };
        let reason = if let Some(m) = self.mission.filter(|m| m.trade && m.leg.is_some()) {
            if let Some(gross) = m.gross_sale {
                format!("{} gross proceeds · Review realized margin after purchase costs.", money(gross))
            } else if let Some(cost) = m.acquisition_cost {
                format!("{} purchase cost · No sale recorded yet.", money(cost))
            } else {
                "Verify the supplier and stock. Docking alone does not establish a purchase.".into()
            }
        } else if !g.reason.is_empty() {
            g.reason.clone()
        } else if self.mission.is_some_and(|m| !m.historical) {
            "Next unverified milestone in the accepted plan. Check journal coverage.".into()
        } else {
            "Review the supporting evidence in Objectives.".into()
        };
        (action, reason)
    }
    fn progress(&self) -> String {
        let Some(o) = self.item else {
            return UNKNOWN.into();
        };
        let c = &o.draft.criterion;
        if c.target() == 0
            && let Some(m) = self.mission.filter(|m| !m.historical)
        {
            return format!(
                "{} of {} mission steps verified",
                m.confirmed,
                m.timeline.len()
            );
        }
        if c.target() == 0 {
            return "Ongoing · no fixed target".into();
        }
        self.progress.as_ref().map_or_else(
            || UNKNOWN.into(),
            |p| format!("{} of {}", c.amount(p.confirmed), c.amount(c.target())),
        )
    }
    fn ledger(&self) -> (String, &'static str, String) {
        let Some(m) = self.mission else {
            return (UNKNOWN.into(), "Held estimate", UNKNOWN.into());
        };
        let row = |name| {
            m.reward_rows
                .iter()
                .find(|r| r.label == name)
                .map(|r| r.value.clone())
        };
        let gross = m
            .gross_sale
            .map(money)
            .or_else(|| row("Objective-attributed Vista payout"))
            .unwrap_or_else(|| "Unknown".into());
        if let Some(cost) = m.acquisition_cost {
            return (gross, "Cargo acquisition cost", money(cost));
        }
        if m.trade {
            return (gross, "Cargo acquisition cost", UNKNOWN.into());
        }
        if let Some(held) = row("Held biological data estimate") {
            return (gross, "Held estimate", held);
        }
        if let Some(est) = row("Accepted cartographic estimate") {
            return (gross, "Mapping estimate", est);
        }
        (gross, "Held estimate", "Unknown".into())
    }
    fn evidence(&self) -> String {
        let Some(p) = &self.progress else {
            return format!("{} · Progress unavailable", self.scope());
        };
        format!(
            "{} · {} · {}",
            self.scope(),
            p.source.label(),
            p.observed_at
                .map(stamp)
                .unwrap_or_else(|| "Time unknown".into())
        )
    }
    fn available_leg(&self) -> Option<&crate::objectives::mission::MissionLeg> {
        if matches!(self.access, Access::Loading | Access::Unavailable | Access::Unbound)
            || !self.item.is_some_and(|o| o.status == GoalStatus::Running)
        {
            return None;
        }
        self.mission.filter(|m| !m.historical && !m.suspended && !m.blocked && !m.completed)
            .and_then(|m| m.leg.as_ref())
    }
    fn primary(&self) -> (&'static str, Section, usize) {
        if self.mission.is_some_and(|m| m.blocked) {
            ("Review recovery", Section::Objective, 1)
        } else if self.proposal.is_some() {
            ("Compare candidates", Section::Objective, 2)
        } else if self.mission.is_some_and(|m| !m.historical && !m.suspended)
            && self.item.is_some_and(|o| o.status == GoalStatus::Running)
        {
            ("Inspect activity", Section::Current, 0)
        } else {
            ("Review plan", Section::Objective, 1)
        }
    }
}
fn button(ui: &mut Ui, r: Rect, c: Colors, label: &str, primary: bool) -> bool {
    let text = RichText::new(label)
        .font(bold(11.))
        .color(if primary { c.bg } else { c.text });
    ui.put(
        r,
        egui::Button::new(text)
            .fill(if primary { c.accent } else { c.action })
            .stroke(Stroke::new(1., if primary { c.accent } else { c.outline }))
            .corner_radius(4)
            .truncate(),
    )
    .clicked()
}
impl View<'_> {
    pub(in crate::pages::dashboard) fn card(
        &self,
        ui: &mut Ui,
        r: Rect,
        c: Colors,
        state: &mut Selection,
        dest: &mut Option<Action>,
    ) -> Option<Section> {
        let res = ui
            .interact(r, ui.id().with("Active objective"), egui::Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        let (decision, reason) = self.decision();
        let leg = self.available_leg();
        let info = format!(
            "Active objective · {} · {} · {} · {} · {} · {}",
            self.item.map_or("", |o| o.draft.title.as_str()),
            self.state(),
            self.context(),
            decision,
            reason,
            self.evidence()
        );
        // Keep the full accessible description without floating a second
        // copy over the comparison when the inspector opens.
        let res = res.on_hover_text("Open objective and mission");
        res.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &info));
        ui.painter().rect(
            r,
            6.,
            c.panel,
            Stroke::new(1., if res.hovered() { c.accent } else { c.border }),
            egui::StrokeKind::Inside,
        );
        focus(ui, &res, c);
        let mut tile = child(ui, r);
        tile.set_clip_rect(r.intersect(ui.clip_rect()));
        let ui = &mut tile;
        let h = r.height();
        let small = h < 145.;
        let x = r.left() + 9.;
        let w = r.width() - 18.;
        let top = r.top();
        let head = if small { 21. } else { 28. };
        let y = top + head / 2.;
        icons::paint(ui, "target", pos2(x + 8., y), 15., c.accent);
        let title_width = widgets::line_width(ui, "ACTIVE OBJECTIVE", bold(if small { 11. } else { 12. }));
        let show_link = w >= 136. + title_width;
        line_at(
            ui,
            pos2(x + 22., y),
            w - if show_link { 135. } else { 22. },
            "ACTIVE OBJECTIVE",
            bold(if small { 11. } else { 12. }),
            c.text,
        );
        if show_link && self.pending {
            if button(
                ui,
                Rect::from_center_size(pos2(x + w - 52., y), vec2(104., head - 2.)),
                c,
                "Review Ask",
                false,
            ) {
                *dest = Some(Action::Open(Page::Ask));
            }
        } else if show_link {
            line_at(
                ui,
                pos2(x + w - 106., y),
                91.,
                "Objective details",
                FontId::proportional(10.),
                c.muted,
            );
            icons::paint(ui, "expand", pos2(x + w - 6., y), 12., c.muted);
        }
        let y = top + head;
        ui.painter().hline(r.x_range(), y, Stroke::new(1., c.rule));
        let mut open = res.clicked().then_some(Section::Objective);
        if open.is_some() {
            state.tab = 0
        }
        let area = |x, y, w, h| Rect::from_min_size(pos2(x, y), vec2(w, h));
        let Some(o) = self.item else {
            let (title, why, label) = self.empty();
            // Use the same thresholds for reserving text and moving the
            // action below it, including the heights between layout steps.
            let has_title = h - head >= 49.;
            let has_reason = h - head >= 90.;
            if has_title {
                line_at(
                    ui,
                    pos2(x, y + 16.),
                    w,
                    title,
                    bold(if w < 270. { 12. } else { 15. }),
                    c.text,
                );
            }
            if has_reason {
                let mut text = child(ui, area(x, y + 32., w, 34.));
                wrapped(&mut text, why, 12., 2, c.muted);
            }
            if h - head >= 24. {
                let by = if has_reason {
                    y + 68.
                } else if has_title {
                    y + 29.
                } else {
                    y + 1.
                };
                let height = (r.bottom() - by - 1.).clamp(19., 28.);
                // The tile has its own child UI. Keep the native button's
                // minimum and padding inside the space reserved for it.
                ui.spacing_mut().interact_size.y = height;
                ui.spacing_mut().button_padding.y = ((height - 16.) * 0.5).clamp(1., 5.);
                if button(
                    ui,
                    area(x, by, w.min(152.), height),
                    c,
                    label,
                    true,
                ) {
                    *dest = Some(self.review())
                }
            }
            return open;
        };
        let warn = self.mission.is_some_and(|m| m.blocked || m.suspended)
            || self.access != Access::Editable;
        let tone = if warn {
            c.warn
        } else if self.proposal.is_some() {
            c.blue
        } else {
            c.green
        };
        let tag = self.state();
        let tw = (widgets::line_width(ui, tag, bold(10.)) + 14.).min(w * 0.42);
        let remaining = h - head;
        if remaining < 54. {
            if remaining >= 15. {
                line_at(ui, pos2(x, y + 10.), w, &decision, bold(12.), c.text)
            }
            return open;
        }
        let badge = area(x + w - tw, y + 5., tw, 18.);
        ui.painter().rect(
            badge,
            4.,
            tone.gamma_multiply(0.09),
            Stroke::new(1., tone.gamma_multiply(0.55)),
            egui::StrokeKind::Inside,
        );
        line_at(
            ui,
            badge.left_center() + vec2(7., 0.),
            tw - 10.,
            tag,
            bold(10.),
            tone,
        );
        let title_width = (w - tw - 6.).max(1.);
        // Use a second line only where it leaves room for the decision and actions.
        let wrap_title = remaining >= 112. && widgets::line_width(ui, &o.draft.title, bold(13.)) > title_width;
        let mut extra = 0.;
        if wrap_title {
            let mut job = egui::text::LayoutJob::simple(o.draft.title.clone(), bold(13.), c.text, title_width);
            job.wrap.max_rows = if remaining >= 300. { 3 } else { 2 };
            job.wrap.break_anywhere = !o.draft.title.contains(char::is_whitespace);
            let text = ui.painter().layout_job(job);
            let at = pos2(x, y + 3.);
            extra = (text.size().y - 20.).max(14.);
            if text.elided {
                ui.interact(Rect::from_min_size(at, text.size()), ui.id().with("objective-title"), egui::Sense::hover())
                    .on_hover_text(&o.draft.title);
            }
            ui.painter().galley(at, text, c.text);
        } else {
            line_at(
                ui,
                pos2(x, y + 14.),
                title_width,
                &o.draft.title,
                bold([17.,16.,15.,14.].into_iter().find(|size|!small && widgets::line_width(ui,&o.draft.title,bold(*size))<=w-tw-6.).unwrap_or(13.)),
                c.text,
            );
        }
        if self.trade_summary && remaining < 95. {
            let hint = self.mission.and_then(|m|m.action.as_deref()).unwrap_or(&decision).lines().next().unwrap_or(&decision);
            let button_width = widgets::line_width(ui, "Use mission system", bold(11.)) + 2. * ui.spacing().button_padding.x + 10.;
            let quick = leg.is_some() && w >= button_width + 185. && remaining >= 56.;
            if quick && button(ui, area(x+w-button_width,y+28.,button_width,24.),c,"Use mission system",true) {
                *dest = leg.cloned().map(Action::PrepareLeg);
            }
            let width = if quick { w - button_width - 6. } else { w };
            let mut body = child(ui, area(x, y + 28. + extra, width, (remaining - 28. - extra).max(1.)));
            let stop = leg.map(|l| format!("{} / {}", l.task, l.target()));
            let text = if hint.starts_with("Bought ") || hint.starts_with("Sold ") {
                hint
            } else { stop.as_deref().unwrap_or(hint) };
            let available = remaining - 30. - extra;
            let layout = ui.painter().layout(text.into(), super::super::display(12.), c.text, width);
            let lines = layout.rows.iter().take_while(|row| row.rect().bottom() <= available).count();
            wrapped(&mut body, text, 12., lines.max(1), if warn { c.warn } else { c.muted });
            return open;
        }
        let full = remaining >= 215. + extra;
        let context = remaining >= 126. + extra;
        let mut top = y + 27. + extra;
        if full {
            line_at(
                ui,
                pos2(x, top + 5.),
                w,
                &o.draft.criterion.summary(),
                FontId::proportional(11.),
                c.muted,
            );
            top += 15.;
        }
        if context {
            line_at(
                ui,
                pos2(x, top + 6.),
                w,
                &self.card_context(),
                FontId::proportional(11.),
                c.muted,
            );
            top += 17.;
        }
        let bottom = r.bottom() - 5.;
        // Trade keeps a decision summary. The full ledger stays in Results.
        let show_ledger =
            !self.trade_summary && remaining >= 198. && self.mission.is_some_and(|m| !m.historical);
        let show_progress = remaining >= 148. + extra && (!self.trade_summary || remaining >= 204.);
        let foot = if show_ledger {
            75.
        } else if show_progress {
            37.
        } else {
            0.
        };
        let dh = bottom - top - foot;
        let frame = area(x, top, w, dh);
        ui.painter().rect(
            frame,
            5.,
            c.secondary,
            Stroke::new(1., c.divider),
            egui::StrokeKind::Inside,
        );
        ui.painter().rect_filled(
            area(x, top + 1., 3., dh - 2.),
            2.,
            if warn { c.warn } else { c.accent },
        );
        let dx = x + 10.;
        let dw = w - 18.;
        let mut at = top + if dh >= 116. { 10. } else { 4. };
        if dh >= 89. {
            let label = if warn {
                if self.mission.is_some_and(|m|m.blocked) {"RECOVERY REQUIRED"} else {"REVIEW REQUIRED"}
            } else if self.proposal.is_some() {
                "PRAETORIUM · RESEARCH DIRECTION"
            } else if !self.live {
                "RECORDED NEXT ACTION"
            } else {
                "PRAETORIUM · NEXT ACTION"
            };
            line_at(
                ui,
                pos2(dx, at + 5.),
                dw,
                label,
                bold(9.),
                if warn { c.warn } else { c.accent },
            );
            at += if dh >= 116. { 18. } else { 13. };
        }
        let controls = dh >= 57.;
        let (primary, section, tab) = self.primary();
        let primary = if leg.is_some() { "Use mission system" } else { primary };
        let secondary = if tab == 2 { "Review plan" } else { "Review alternatives" };
        let min_width = |label: &str| widgets::line_width(ui, label, bold(11.))
            + 2. * ui.spacing().button_padding.x + 5.;
        let first = min_width(primary);
        let second = min_width(secondary);
        let paired = first + second + 6. <= dw;
        let stacked = !paired && frame.bottom() - at >= 90.;
        let end = frame.bottom() - if stacked { 63. } else if controls { 34. } else { 2. };
        let mut text = child(ui, area(dx, at, dw, (end - at).max(1.)));
        let compact = leg.map(|leg| {
            if let Some(action) = self.mission.filter(|m| m.trade).and_then(|m| m.action.as_deref())
                && (action.starts_with("Bought ") || action.starts_with("Sold "))
            {
                return action.to_owned();
            }
            format!("{} / {}", leg.task, leg.target())
        });
        let action = compact.as_deref().unwrap_or(&decision);
        let available = end - at;
        let mut size = if dh >= 116. { 16. } else if dh >= 70. { 14. } else { 12. };
        // Measure proportional text against the actual button boundary.
        loop {
            let galley = ui.painter().layout(action.into(), super::super::display(size), c.text, dw);
            if size <= 12. || galley.size().y <= available {
                let rows = galley.rows.iter().take_while(|row| row.rect().bottom() <= available).count();
                wrapped(&mut text, action, size, rows.max(1), c.text);
                break;
            }
            size -= 1.;
        }
        let space = end - text.cursor().min.y;
        if space >= 14. {
            wrapped(
                &mut text,
                &reason,
                11.,
                if space >= 29. { 2 } else { 1 },
                c.muted,
            );
        }
        if end - text.cursor().min.y >= 36.
            && let Some(m) = self.mission.filter(|m| !m.historical)
        {
            text.add_space(4.);
            wrapped(&mut text, &m.journal_summary(), 11., 2, c.accent);
        }
        if controls {
            let by = frame.bottom() - 30.;
            let width = if paired {
                ((dw - 6.) / 2.).min(155.).clamp(first, (dw - second - 6.).max(first))
            } else { dw };
            if button(ui, area(dx, if stacked { by - 29. } else { by }, width, 25.), c, primary, true) {
                if let Some(leg) = leg {
                    *dest = Some(Action::PrepareLeg(leg.clone()));
                } else if self.mission.is_some_and(|m| m.blocked) {
                    *dest = Some(self.review());
                } else {
                    open = Some(section);
                    state.tab = tab;
                }
            }
            let plan = tab == 2;
            if (paired || stacked) && button(ui,
                if stacked { area(dx, by, dw, 25.) }
                else { area(dx + width + 6., by, (dw - width - 6.).min(155.), 25.) },
                c, secondary, false)
            {
                state.tab = if plan { 1 } else { 2 };
                open = Some(Section::Objective);
            }
        }
        if show_progress {
            let y = frame.bottom() + 11.;
            let progress = self.progress();
            let long = if self.proposal.is_some() { "DECISION STATE" } else { "CURRENT PROGRESS" };
            let label = if widgets::line_width(ui, long, bold(9.))
                + widgets::line_width(ui, &progress, bold(11.)) + 10. <= w { long } else { "PROGRESS" };
            let offset = widgets::line_width(ui, label, bold(9.)) + 9.;
            line_at(
                ui,
                pos2(x, y),
                offset - 4.,
                label,
                bold(9.),
                c.dim,
            );
            line_at(
                ui,
                pos2(x + offset, y),
                w - offset,
                &progress,
                bold(11.),
                c.text,
            );
            if show_ledger {
                ui.painter()
                    .hline(x..=x + w, y + 10., Stroke::new(1., c.rule));
                let (paid, key, other) = self.ledger();
                let prior = format!("Prior {}", key.to_lowercase());
                let historical = self.mission.is_some_and(|m| m.historical);
                for (i, (k, v, tone)) in [
                    (
                        if self.mission.is_some_and(|m| m.historical) {
                            "Prior mission proceeds"
                        } else {
                            "Realized mission proceeds"
                        },
                        paid,
                        c.green,
                    ),
                    (if historical { prior.as_str() } else { key }, other, c.accent),
                ]
                .into_iter()
                .enumerate()
                {
                    let xx = x + i as f32 * w / 2.;
                    let color = if v == UNKNOWN || v == "Unknown" {
                        c.muted
                    } else {
                        tone
                    };
                    line_at(ui, pos2(xx, y + 22.), w / 2. - 4., &v, bold(13.), color);
                    line_at(
                        ui,
                        pos2(xx, y + 36.),
                        w / 2. - 4.,
                        k,
                        FontId::proportional(10.),
                        c.dim,
                    );
                }
            }
            line_at(
                ui,
                pos2(x, bottom - 7.),
                w,
                &self.evidence(),
                FontId::proportional(10.),
                c.muted,
            );
        }
        open
    }
}
fn heading(ui: &mut Ui, c: Colors, title: &str) {
    ui.add(egui::Label::new(RichText::new(title).font(bold(16.)).color(c.text)).wrap());
    ui.add_space(6.);
}
fn supporting(ui: &mut Ui, c: Colors, next: &mut Section) {
    ui.add_space(9.);
    ui.spacing_mut().item_spacing = vec2(6., 5.);
    ui.horizontal_wrapped(|ui| {
        for (label, section) in [
            ("Activity ↗", Section::Current),
            ("Navigation ↗", Section::Route),
            ("Ship ↗", Section::Ship),
            ("Connections ↗", Section::Connections),
        ] {
            if action(ui, c, label) {
                *next = section
            }
        }
    });
}

impl View<'_> {
    pub(super) fn summary(&self, ui: &mut Ui, l: LayoutSpec) {
        let title = self
            .item
            .map_or_else(|| self.empty().0, |o| o.draft.title.as_str());
        let goal = self
            .item
            .map_or_else(|| self.empty().1.into(), |o| o.draft.criterion.summary());
        let context = self.context();
        l.summary(
            ui,
            Some("target"),
            "OBJECTIVE",
            title,
            &goal,
            &format!("{} · {}\n{context}", self.state(), self.scope()),
        );
    }

    pub(super) fn inspect(
        &self,
        fixed_summary: bool,
        ui: &mut Ui,
        l: LayoutSpec,
        state: &mut Selection,
        next: &mut Section,
        dest: &mut Option<Action>,
    ) {
        let c = l.0;
        let title = self
            .item
            .map_or_else(|| self.empty().0, |o| o.draft.title.as_str());
        let goal = self
            .item
            .map_or_else(|| self.empty().1.into(), |o| o.draft.criterion.summary());
        let context = self.context();
        if !fixed_summary {
            self.summary(ui, l);
        }
        if self.pending
            && let Some(plan) = self.memory.and_then(|m| m.pending_plan.as_ref())
        {
            ui.horizontal_wrapped(|ui| {
                note(
                    ui,
                    c,
                    format!("Pending in Ask / {}", plan.offer.draft.title),
                );
                if action(ui, c, "Review in Ask") {
                    *dest = Some(Action::Open(Page::Ask));
                }
            });
        }
        if state.explain {
            note(ui,c,"A proposal awaits approval. A milestone needs journal evidence. Proceeds are sales before costs. Commodity margin subtracts the cost of units sold. A contract reward belongs to the game mission.");
            ui.add_space(8.);
        }
        if state.tab == 1 && let Some(m) = self.mission.filter(|m| !m.historical) {
            ui.horizontal_wrapped(|ui| {
                if let Some(leg) = &m.leg {
                    heading(ui, c, &format!("Next stop / {}", leg.target()));
                    if self.available_leg().is_some() && action(ui, c, "Use mission system") {
                        *dest = Some(Action::PrepareLeg(leg.clone()));
                    }
                }
                note(ui, c, m.journal_summary());
                if let Some((qty, cost)) = m.held_cost {
                    note(ui, c, format!("Unsold by receipts · {qty} t · {} Cr cost basis. Verify cargo aboard.",nexus_data::names::group_unsigned(cost)));
                }
            });
        }
        let Some(o) = self.item else {
            l.group(ui, "Objective access", |ui| {
                heading(ui, c, title);
                note(ui, c, self.empty().1);
                ui.add_space(10.);
                if action(ui, c, self.empty().2) {
                    *dest = Some(self.review())
                }
                if link(ui, "All objectives").clicked() {
                    *dest = Some(Action::Open(Page::Objectives))
                }
            });
            ui.add_space(10.);
            self.lifecycle(ui, l);
            if let Some(memory) = self.memory.filter(|m| !m.objectives.is_empty()) {
                ui.add_space(10.);
                l.group(ui, "Saved objectives", |ui| {
                    for saved in &memory.objectives {
                        let summary = format!(
                            "#{} · {} · {}",
                            saved.id,
                            saved.draft.title,
                            saved.status.label()
                        );
                        note(ui, c, summary);
                        if let Some(p) = saved.current_progress(self.live.then_some(self.gs)) {
                            note(
                                ui,
                                c,
                                format!(
                                    "{} · {} · {}",
                                    saved.draft.criterion.summary(),
                                    saved.draft.criterion.amount(p.confirmed),
                                    p.source.label()
                                ),
                            );
                        }
                        if let Some(m) = memory.mission_view(saved.id) {
                            note(ui, c, format!("{} · {}", if m.historical { "History" } else { "Accepted mission" }, m.status));
                        }
                        if action(ui, c, &format!("Review #{} ↗", saved.id)) {
                            *dest = Some(Action::Review(saved.id))
                        }
                        ui.add_space(6.);
                    }
                });
            }
            contract(ui, self.gs, dest);
            return;
        };
        ui.add_space(4.);
        match state.tab {
            0 => {
                let (act, reason) = self.decision();
                grid(ui, 2, |ui, i| {
                    if i == 0 {
                        l.group(ui, "Decision now", |ui| {
                            heading(ui, c, &act);
                            note(ui, c, &reason);
                            ui.add_space(9.);
                            if !fixed_summary && !self.mission.is_some_and(|m| m.trade && m.leg.is_some()) {
                                note(ui, c, &context);
                                ui.add_space(10.);
                            }
                            ui.horizontal_wrapped(|ui| {
                                let compare = self.proposal.is_some();
                                let label = if compare { "Compare candidates" }
                                    else if self.mission.is_some_and(|m| !m.historical) { "Review mission" }
                                    else { "Review plan" };
                                if ui.add(egui::Button::new(RichText::new(label).font(bold(11.)).color(c.bg))
                                    .fill(c.accent).min_size(vec2(0.,28.))).clicked() {
                                    state.tab = if compare { 2 } else { 1 }
                                }
                                if let Some(leg) = self.available_leg()
                                    && action(ui,c,"Use mission system") {
                                    *dest=Some(Action::PrepareLeg(leg.clone()));
                                }
                                if self.mission.is_some_and(|m| m.trade)
                                    && action(ui, c, "Evidence & results") {
                                    state.tab = 3;
                                }
                                if self.mission.is_some_and(|m| m.blocked) && action(ui, c, "Review recovery") {
                                    *dest = Some(self.review());
                                }
                                if action(ui, c, "Inspect supporting context ↗") {
                                    *next = if self.mission.is_some_and(|m| m.blocked) {
                                        Section::Connections
                                    } else {
                                        Section::Current
                                    }
                                }
                            });
                        });
                    } else {
                        l.group(ui, "Why this is relevant", |ui| {
                            l.facts(
                                ui,
                                &[
                                    ("Progress", self.progress()),
                                    ("Source", self.evidence()),
                                    (
                                        "Target",
                                        self.advice.map_or(UNKNOWN, |g| known(&g.target)).into(),
                                    ),
                                    ("Guidance", self.advice.map_or(UNKNOWN, |g| g.label).into()),
                                ],
                            );
                            ui.add_space(6.);
                            note(ui, c, o.draft.criterion.measurement());

                        });
                    }
                });
                ui.add_space(if fixed_summary { 5. } else { 10. });
                l.group(ui, "Goal identity & constraints", |ui| {
                    // The fixed summary already carries the goal type and mission.
                    let mut fields = vec![
                            ("Goal", format!("#{} · {title}", o.id)),
                            ("Type", goal),
                            ("Mission", context),
                            ("Commander", known(&self.gs.cmdr.name).into()),
                            (
                                "Constraints",
                                if o.draft.constraints.is_empty() {
                                    "None recorded".into()
                                } else {
                                    o.draft.constraints.clone()
                                },
                            ),
                            ("Description", known(&o.draft.description).into()),
                    ];
                    if fixed_summary {
                        fields.drain(1..3);
                    }
                    l.facts(ui, &fields);
                    supporting(ui,c,next);
                });
            }
            1 => self.plan(ui, l, o, state, next),
            2 => self.alternatives(ui, l, state, next, dest),
            3 => self.results(ui, l, o, next),
            _ => self.lifecycle(ui, l),
        }
        ui.add_space(if fixed_summary { 4. } else { 10. });
        ui.horizontal_wrapped(|ui| {
            if action(ui, c, "Review in Objectives ↗") {
                *dest = Some(self.review())
            }
            if link(ui, "All objectives").clicked() {
                *dest = Some(Action::Open(Page::Objectives))
            }
        });
        if !self.gs.missions.active.is_empty() {
            ui.add_space(10.);
            l.group(ui, "Game contract · separate journal record", |ui| {
                contract(ui, self.gs, dest)
            });
        }
    }

    fn plan(
        &self,
        ui: &mut Ui,
        l: LayoutSpec,
        o: &Objective,
        state: &mut Selection,
        next: &mut Section,
    ) {
        use crate::presentation::StepState;
        let c = l.0;
        let active = self.mission.filter(|m| !m.historical);
        let proposal = self.proposal;
        let plan_title = match active {
            Some(m) if m.suspended || m.blocked => "Preserved mission context",
            Some(_) => "Accepted mission overview",
            None if proposal.is_some() => "Reviewable proposal",
            None if self.mission.is_some() => "Mission history",
            _ => "Objective checklist",
        };
        grid(ui, 2, |ui, i| {
            if i == 0 {
                l.group(ui,plan_title,|ui|{
                if let Some(p)=proposal{
                    heading(ui,c,"Proposed · not accepted");
                    if let Some(m)=&p.mission{note(ui,c,m.opportunity_summary())}
                    ui.add_space(8.);
                    note(ui,c,match p.state{
                        PlanState::ReadyForReview=>"Ready for review",
                        PlanState::NeedsVerification=>"Preparation requires verification",
                        PlanState::Paused=>"Paused",
                        PlanState::Completed=>"Completed"
                    });
                    for req in &p.prerequisites{
                        let status=match req.state{PrerequisiteState::Satisfied=>"Satisfied",PrerequisiteState::Unmet=>"Unmet",PrerequisiteState::Unknown=>"Unknown"};
                        note(ui,c,format!("{} · {status}",crate::pages::objectives::fact_label(req.fact)));
                    }
                }else if let Some(m)=self.mission{
                    heading(ui,c,&m.status);
                    let version=self.memory.and_then(|db|db.mission_version(o.id)).map(|(id,rev)|format!("#{id} · revision {rev}")).unwrap_or_else(||UNKNOWN.into());
                    l.facts(ui,&[("Mission",version),("Destination",m.destination.clone()),("Current stage",m.action.clone().unwrap_or_else(||"No current instruction".into())),("Collection",m.collection.clone().unwrap_or_else(||UNKNOWN.into()))]);
                    for (species,at) in &m.analyses{note(ui,c,format!("{species} · {}",stamp(*at)))}
                    if m.finish_early{note(ui,c,"Partial collection recorded. Review early finish in Objectives.")}
                }else{note(ui,c,"No accepted plan. Review your saved checklist or research options in Objectives.")}
                ui.add_space(9.);
                if action(ui,c,"Compare alternatives"){state.tab=2}
            });
            } else {
                l.group(ui,"Milestones & completion evidence",|ui|{
                if proposal.is_none() && let Some(m) = self.mission.filter(|m| m.historical) {
                    note(ui, c, format!("Mission history · {}", m.status));
                }
                let mut rows:Vec<Vec<String>>=Vec::new();
                if let Some(p)=proposal{
                    for step in &p.steps{rows.push(vec![p.step_text(step),"Not accepted".into()])}
                }else if let Some(m)=self.mission{
                    for step in &m.timeline{
                        let phase=match step.state{StepState::Completed=>"Done",StepState::Current=>"Current",StepState::Pending=>"Pending",StepState::Blocked=>"Blocked"};
                        rows.push(vec![step.title.to_owned(),std::iter::once(phase.to_owned()).chain(step.evidence.iter().cloned()).collect::<Vec<_>>().join("\n")]);
                    }
                }
                if rows.is_empty(){note(ui,c,"No mission milestones available.")}else{l.table(ui,&["Stage","Status and evidence"],&rows,false)}
                for step in &o.draft.steps{
                    let kind=if step.milestone{"Milestone"}else{"Checklist"};
                    note(ui,c,format!("{kind} · {} · {}",if step.done{"Checked"}else{"Open"},step.text));
                }
                ui.add_space(8.);
                note(ui,c,"Location or stage alone cannot establish completion. Checklist updates are separate from journal evidence.");
            });
            }
        });
        ui.add_space(10.);
        l.group(ui,"Preparation and recovery",|ui|{
            note(ui,c,if active.is_some_and(|m|m.blocked){"Check journal coverage and review recovery in Objectives. Earlier evidence is retained."}else{"Verify the route, equipment and destination before continuing. Review changes and confirm the exact current proposal in Objectives."});
            supporting(ui,c,next);
        });
    }
    fn preview(&self, ui: &mut Ui, c: Colors, state: &Selection, dest: &mut Option<Action>) {
        if let Some(o) = self.item {
            let choice = self.proposal.zip(state.activity_key.as_deref())
                .filter(|_| state.candidate != usize::MAX && self.live && self.access == Access::Editable
                    && self.memory.is_some_and(|m| m.mission_available() && !m.has_current_mission(o.id)))
                .and_then(|(proposal, key)| proposal.unique_choice(&self.gs.location.system, key));
            if let Some(choice) = choice {
                if action(ui, c, "Preview selected mission ↗") {
                    *dest = Some(Action::Preview(o.id, choice));
                }
            } else {
                note(ui, c, if state.activity_key.is_none() {
                    "Select a candidate to review its mission."
                } else if !self.live {
                    "A live journal is required for mission acceptance."
                } else if !self.memory.is_some_and(|m| m.mission_available()) || self.access != Access::Editable {
                    "Mission storage is unavailable or read-only."
                } else {
                    "No unique eligible mission for this selection. Check the current evidence in Objectives."
                });
            }
        }
    }

    fn alternatives(&self, ui: &mut Ui, l: LayoutSpec, state: &mut Selection, next: &mut Section, dest: &mut Option<Action>) {
        let c = l.0;
        let options = self.options();
        let plan = self.proposal.and_then(|p| p.mission.as_ref());
        let records = plan.map(|m| m.options()).unwrap_or_default();
        let evaluated = plan.map(|m| m.candidate_records()).unwrap_or_default();
        let choices: Vec<_> = options
            .iter()
            .map(|item| {
                (
                    format!(
                        "{} · {}\n{}",
                        item.short_action(),
                        item.destination,
                        known(&item.outcome)
                    ),
                    evaluated.iter().find(|(key, _, _)| key == &item.id),
                )
            })
            .chain(
                evaluated
                    .iter()
                    .filter(|(key, _, _)| !options.iter().any(|o| &o.id == key))
                    .map(|entry| (entry.1.clone(), Some(entry))),
            )
            .collect();
        // Activity handoff is keyed. Never substitute another candidate after a refresh.
        if let Some(key) = &state.activity_key {
            let mut matching = choices.iter().enumerate().filter_map(|(i, (_, record))| {
                let id = options.get(i).map(|o| &o.id).or_else(|| record.map(|r| &r.0));
                (id == Some(key)).then_some(i)
            });
            state.candidate = match (matching.next(), matching.next()) {
                (Some(i), None) if state.reviewed.is_some()
                    && ReviewedCandidate::resolve(key, &options, &evaluated) == state.reviewed => i,
                _ => usize::MAX,
            };
        }
        let available = !choices.is_empty();
        grid(ui, 2, |ui, i| {
            if i == 0 {
                l.group(
                    ui,
                    if available {
                        "Candidates · comparison"
                    } else {
                        "Current plan"
                    },
                    |ui| {
                        if !available {
                            heading(ui, c, &self.context());
                            note(ui, c, self.decision().1);
                        }
                        for (j, (title, _)) in choices.iter().enumerate() {
                            let selected = state.activity_key.is_some() && state.candidate == j;
                            let btn = egui::Button::new(
                                RichText::new(title.as_str()).color(c.text).size(12.),
                            )
                            .wrap()
                            .selected(selected)
                            .fill(if selected { c.selected } else { c.secondary })
                            .stroke(Stroke::new(1., if selected { c.accent } else { c.divider }))
                            .min_size(vec2(ui.available_width(), 43.));
                            if ui.add(btn).clicked() {
                                state.activity_key = options.get(j).map(|o| o.id.clone())
                                    .or_else(|| choices[j].1.map(|r| r.0.clone()));
                                state.reviewed = state.activity_key.as_deref()
                                    .and_then(|key| ReviewedCandidate::resolve(key, &options, &evaluated));
                                state.candidate = if state.reviewed.is_some() { j } else { usize::MAX };
                            }
                            ui.add_space(5.);
                        }
                    },
                );
            } else {
                l.group(ui, if !available { "Reassessment" }
                    else if state.activity_key.is_none() { "First candidate" }
                    else { "Selected candidate" }, |ui| {
                self.preview(ui, c, state, dest);
                ui.add_space(6.);
                if state.candidate == usize::MAX {
                    note(ui,c,"The inspected candidate changed or is no longer uniquely available. Choose a current record.");
                }else if let Some(item)=options.get(state.candidate){
                    heading(ui,c,&item.destination);
                    note(ui,c,&item.action);
                    ui.add_space(9.);
                    for (key,value) in [("Outcome",known(&item.outcome).into()),
                        ("Time and cost comparison",plan.map_or_else(|| UNKNOWN.into(), |p| p.comparison_line(item))),
                        ("Net income rate",plan.and_then(|p| p.net_hourly(&item.id))
                            .map_or_else(|| UNKNOWN.into(), |[lo, hi]|format!("Estimated {lo} to {hi} Cr/h after fuel"))),
                        ("Readiness",known(&item.requires).into())] {
                        heading(ui,c,key);
                        note(ui,c,value);
                        ui.add_space(7.);
                    }
                    ui.collapsing("Candidate evidence", |ui| note(ui,c,known(&item.evidence)));
                }else if let Some((_,Some((_,title,detail))))=choices.get(state.candidate){
                    heading(ui,c,title);
                    note(ui,c,detail);
                }else{
                    note(ui,c,"No comparable current offers. Keep the recorded goal and check the evidence before requesting reassessment in Objectives.");
                }
                supporting(ui,c,next);
            });
            }
        });
        ui.add_space(10.);
        l.group(ui,if available{"Ranking rules"}else{"Replacement boundary"},|ui|{
            note(ui,c,"Selection only inspects an offer. The native recommendation order can include conditional or incomplete records. A net rate needs supported costs and total elapsed time. Reassessment never replaces a goal or accepts a mission.");
            if !records.is_empty(){ui.collapsing("Readiness, rejected options and coverage",|ui|for row in records{note(ui,c,row);ui.add_space(6.);});}
            if let Some(report)=plan.and_then(|m|m.research_details()){ui.collapsing("Research evidence",|ui|note(ui,c,report));}
        });
    }
}
impl View<'_> {
    fn results(&self, ui: &mut Ui, l: LayoutSpec, o: &Objective, next: &mut Section) {
        let c = l.0;
        let (paid, key, other) = self.ledger();
        let receipt = if self.mission.is_some_and(|m| m.gross_sale.is_some()) {
            "Journal sale · gross"
        } else if self.mission.is_some_and(|m| m.trade && m.acquisition_cost.is_some()) {
            "Purchase recorded · sale pending"
        } else if paid != "Unknown" && paid != UNKNOWN {
            "Matched Vista receipt"
        } else {
            "Unverified"
        };
        if let Some(m) = self.mission.filter(|m| m.trade) {
            ui.horizontal_wrapped(|ui| {
                for step in &m.timeline {
                    if let Some(quantity) = step.evidence.first()
                        && (quantity.starts_with("Bought ") || quantity.starts_with("Sold "))
                    {
                        heading(ui, c, quantity);
                    }
                }
                note(ui, c, m.journal_summary());
            });
            if let Some(action) = &m.action {
                note(ui, c, action);
            }
            ui.add_space(6.);
        }
        grid(ui, 2, |ui, i| {
            if i == 0 {
                l.group(ui, "Outcome accounting", |ui| {
                    let s = self.mission.map(|m| &m.settlement);
                    let estimate = self.progress.as_ref().and_then(|p| p.estimate)
                        .map(|v| o.draft.criterion.amount(v));
                    if let Some(m) = self.mission.filter(|m| m.historical) {
                        note(ui, c, format!("Historical mission · {}", m.status));
                        ui.add_space(8.);
                    }
                    l.facts(ui, &[
                        (if self.mission.is_some_and(|m| m.historical) { "Prior mission proceeds" } else { "Realized mission proceeds" }, paid.clone()),
                        (key, other.clone()),
                        ("Progress", self.progress()),
                        ("Goal estimate", estimate.unwrap_or_else(|| UNKNOWN.into())),
                        ("Receipt attribution", receipt.into()),
                        ("Time to finish or close", s.and_then(|s| s.work_time.clone()).unwrap_or_else(|| UNKNOWN.into())),
                        ("Recorded expenses", s.and_then(|s| s.recorded_expenses.as_deref()).unwrap_or(UNKNOWN).into()),
                        ("Net income rate", s.and_then(|s| s.net_rate.as_ref()).map_or_else(|| UNKNOWN.into(), |n|format!("{n} Cr/h"))),
                    ]);
                    ui.add_space(9.);
                    if self.mission.is_some_and(|m|m.trade) {
                        note(ui,c,"Ordinary trade · A matching market sale confirms proceeds. Unsold cargo retains its cost. Contract delivery and rewards are separate.");
                    } else {
                        note(ui, c, "Gross proceeds exclude operating costs. Held data and mapping estimates are separate from receipts.");
                    }
                });
            } else {
                l.group(ui, "Evidence and limitations", |ui| {
                    heading(ui, c, &self.evidence());
                    note(ui, c, o.draft.criterion.measurement());
                    ui.add_space(7.);
                    if o.status != GoalStatus::Running {
                        note(ui, c, "Saved progress is frozen for this objective.")
                    }
                    if o.tracks_current_arrival() && self.progress.is_none() {
                        note(ui, c, Objective::ARRIVAL_UNAVAILABLE)
                    }
                    if let Some(m) = self.mission {
                        note(ui, c, m.current_stop());
                        for reward in &m.rewards {
                            ui.add_space(6.);
                            note(ui, c, reward)
                        }
                    }
                });
            }
        });
        ui.add_space(10.);
        l.group(ui, "Detailed accounting", |ui| {
            if let Some(m) = self.mission
                && !m.reward_rows.is_empty()
            {
                note(ui, c, m.current_stop());
                let mut records: Vec<_> = m.reward_rows.iter().collect();
                if m.trade { records.rotate_left(1); }
                let rows = records.into_iter()
                    .map(|r| vec![r.label.into(), r.value.clone(), r.basis.clone()])
                    .collect::<Vec<_>>();
                l.table(ui, &["Record", "Value", "Basis"], &rows, false);
                ui.add_space(9.);
            }
            let flow = self.gs.cash_flow();
            if !self.gs.session.start.is_zero() {
                note(ui, c, format!("Current session · all activities · cash movement {} · operating costs {} · cargo margin {}",
                    credits(flow.movement), credits(flow.operating()), super::financial::margin(&flow)));
            }
            if action(ui, c, "Inspect holdings ↗") { *next = Section::Holdings; }
            if action(ui, c, "Open financial details ↗") {
                *next = Section::Session
            }
        });
    }
    fn lifecycle(&self, ui: &mut Ui, l: LayoutSpec) {
        let c = l.0;
        let mut rows = Vec::new();
        if let Some(o) = self.item {
            rows.extend(
                o.history
                    .iter()
                    .rev()
                    .map(|e| vec![stamp(e.at), e.change.label()]),
            );
        }
        grid(ui, 2, |ui, i| {
            if i == 0 {
                l.group(ui, "Objective lifecycle", |ui| {
                    heading(ui, c, self.state());
                    note(ui, c, self.context());
                    ui.add_space(9.);
                    l.facts(
                        ui,
                        &[
                            (
                                "Tracking",
                                self.item
                                    .map_or("No active selection", |o| o.status.label())
                                    .into(),
                            ),
                            ("Access", self.scope().into()),
                            (
                                "Saved objectives",
                                self.memory.map_or_else(
                                    || UNKNOWN.into(),
                                    |m| m.objectives.len().to_string(),
                                ),
                            ),
                            (
                                "Proposal",
                                if self.proposal.is_some() {
                                    "Review only"
                                } else {
                                    "None displayed"
                                }
                                .into(),
                            ),
                        ],
                    );
                    if let Some(m) = self.mission {
                        ui.add_space(8.);
                        note(ui, c, &m.status);
                        if m.completed {
                            note(
                                ui,
                                c,
                                if m.trade { "The matching market sale confirms proceeds." } else { "Check receipts separately for settlement." },
                            )
                        }
                    }
                });
            } else {
                l.group(ui, "Recorded changes", |ui| {
                    if rows.is_empty() {
                        note(ui, c, "No retained objective changes available.")
                    } else {
                        l.table(ui, &["Recorded", "Change"], &rows, false)
                    }
                });
            }
        });
        ui.add_space(10.);
        l.group(ui,"Management and consent",|ui|note(ui,c,"Create, choose, pause or resume in Objectives. Reviewing a proposal leaves the current mission unchanged. Acceptance requires an explicit decision on the current scope. A market sale confirms trade proceeds. Contract rewards require their own evidence."));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        interaction::Screen,
        objectives::{
            Criterion, EvidenceKind,
            plan::{fixture_input, mapping_fixture},
        },
    };
    #[test]
    fn m1_card_handoff_keeps_pending_separate_and_validates_target() {
        let (model, mut memory) = mapping_fixture();
        crate::objectives::populate_mission_fixture(&mut memory, false);
        let m = memory.current_mission(memory.active.unwrap()).unwrap();
        let g = guidance(&memory.objectives[0], Some(&m), None);
        let mut view = View::new(
            model.active().unwrap(),
            Some(&memory),
            Some(&m),
            Some(&g),
            None,
            true,
            Access::Editable,
        );
        view.pending = true;
        view.trade_summary = true;
        let mut screen = Screen::new(440., 360.);
        let mut state = Selection::default();
        let mut ask = false;
        let mut nav = crate::pages::navigation::NavUi::default();
        let mut draw = |ui: &mut Ui| {
            let c = Colors::new(ui.ctx().theme(), Default::default(), false);
            let mut action = None;
            view.card(
                ui,
                ui.available_rect_before_wrap(),
                c,
                &mut state,
                &mut action,
            );
            match action {
                Some(Action::Open(Page::Ask)) => ask = true,
                Some(Action::PrepareLeg(leg)) => assert!(nav.prepare_mission_leg(&memory, &leg)),
                _ => (),
            }
        };
        screen.settle(&mut draw);
        screen.whole("Review Ask");
        screen.click("Review Ask", &mut draw);
        screen.click("Use mission system", &mut draw);
        assert!(ask);
        assert_eq!(nav.to, m.leg.as_ref().unwrap().system);
        assert!(nav.planned.is_none());
        assert_eq!(
            memory
                .current_mission(memory.active.unwrap())
                .unwrap()
                .confirmed,
            m.confirmed
        );
        let mut evidence = false;
        let mut draw = |ui: &mut Ui| {
            evidence |= matches!(
                crate::pages::navigation::mission_strip(ui, &m, &nav, Some("Detour")),
                Some(crate::pages::navigation::MissionLink::Evidence)
            );
        };
        screen.settle(&mut draw);
        screen.whole("In planner");
        screen.rect("Route ends at Detour");
        screen.click("Review evidence", &mut draw);
        assert!(evidence);
    }

    #[test]
    fn short_trade_tile_uses_free_lines_and_waits_for_journal_before_handoff() {
        let (model, mut memory) = mapping_fixture();
        crate::objectives::populate_mission_fixture(&mut memory, false);
        let mut m = memory.current_mission(memory.active.unwrap()).unwrap();
        let leg = m.leg.as_mut().unwrap();
        leg.system = "Praea Euq AB-C d10-123".into();
        leg.site = "Charles Darwin Orbital Research Station".into();
        let stop = format!("{} / {}", leg.task, leg.target());
        m.action = None;
        let mut screen = Screen::new(365., 114.);
        for access in [Access::Editable, Access::Loading, Access::Unavailable] {
            let mut view = View::new(model.active().unwrap(), Some(&memory), Some(&m), None, None, true, access);
            view.trade_summary = true;
            screen.settle(|ui| {
                let c = Colors::new(egui::Theme::Light, Default::default(), false);
                view.card(ui, ui.available_rect_before_wrap(), c, &mut Selection::default(), &mut None);
            });
            assert_eq!(screen.find("Use mission system").is_some(), access == Access::Editable);
            if access == Access::Editable {
                assert!(screen.rect(&stop).height() > 30.);
            }
        }
    }

    #[test]
    fn compact_empty_objective_keeps_text_clear_of_create() {
        let gs = GameState::default();
        let memory = Memory::default();
        let view = View::new(&gs, Some(&memory), None, None, None, true, Access::Editable);
        let mut screen = Screen::new(330., 120.);
        for remaining in [48., 49., 51., 52., 89., 90., 97., 98.] {
            screen.size.y = remaining + 21.;
            let mut action = None;
            let mut draw = |ui: &mut Ui| {
                let rect = ui.available_rect_before_wrap();
                let c = Colors::new(egui::Theme::Light, Default::default(), false);
                view.card(ui, rect, c, &mut Selection::default(), &mut action);
            };
            screen.settle(&mut draw);
            let button = screen.rect("Create objective");
            for (text, threshold) in [("No active objective", 49.), ("Choose a goal", 90.)] {
                assert_eq!(screen.find(text).is_some(), remaining >= threshold);
                if remaining >= threshold {
                    assert!(screen.rect(text).bottom() < button.top());
                }
            }
            screen.click("Create objective", &mut draw);
            assert!(matches!(action, Some(Action::Create)));
        }
    }

    #[test]
    fn m1_short_light_objective_wraps_above_both_actions() {
        let (model, mut memory) = mapping_fixture();
        memory.objectives[0].draft.title = "Map the unexplored planets in the destination system".into();
        let plan = Arc::new(fixture_input(&memory, 1, &model, true).generate(1).unwrap());
        let view = View::new(model.active().unwrap(), Some(&memory), None, None,
            Some(&plan), true, Access::Editable);
        let mut screen = Screen::new(330., 166.);
        crate::theme::apply(&screen.ctx, crate::theme::Appearance {
            theme: egui::ThemePreference::Light, ..Default::default()
        });
        screen.settle(|ui| {
            let _palette = crate::theme::for_draw(ui.ctx().theme(), Default::default());
            let rect = ui.available_rect_before_wrap();
            view.card(ui, rect, crate::theme::workspace_colors(), &mut Selection::default(), &mut None);
        });
        let title = screen.rect(&memory.objectives[0].draft.title);
        assert!(title.height() > 18.);
        assert!(title.bottom() < screen.rect("Compare candidates").top());
        screen.whole("Review plan");
    }

    #[test]
    fn tall_objective_uses_room_for_long_titles_without_moving_actions_outside() {
        let (model, mut memory) = mapping_fixture();
        memory.objectives[0].draft.title = "Map unexplored planets and moons in the remote system before returning".into();
        let plan = Arc::new(fixture_input(&memory, 1, &model, true).generate(1).unwrap());
        let view = View::new(model.active().unwrap(), Some(&memory), None, None, Some(&plan), true, Access::Editable);
        let mut screen = Screen::new(272., 390.);
        screen.settle(|ui| {
            let rect = ui.available_rect_before_wrap();
            view.card(ui, rect, Colors::new(ui.ctx().theme(), Default::default(), false), &mut Selection::default(), &mut None);
        });
        let title = screen.rect(&memory.objectives[0].draft.title);
        assert!(screen.text.iter().any(|(label, bounds, _, rows)| {
            label == &memory.objectives[0].draft.title && *bounds == title && *rows == 3
        }), "expected three visible title rows, got {title:?}");
        assert!(title.bottom() < screen.rect("Compare candidates").top());
        screen.whole("Review plan");
    }

    #[test]
    fn objective_actions_stack_without_hiding_the_second_choice() {
        let (model, memory) = mapping_fixture();
        let plan = Arc::new(fixture_input(&memory, 1, &model, true).generate(1).unwrap());
        let view = View::new(model.active().unwrap(), Some(&memory), None, None,
            Some(&plan), true, Access::Editable);
        for width in [225., 420.] {
            let mut screen = Screen::new(width, 360.);
            let mut state = Selection::default();
            let mut draw = |ui: &mut Ui| {
                let c = Colors::new(ui.ctx().theme(), Default::default(), false);
                let rect = ui.available_rect_before_wrap();
                view.card(ui, rect, c, &mut state, &mut None);
            };
            screen.settle(&mut draw);
            let first = screen.rect("Compare candidates");
            let second = screen.rect("Review plan");
            assert!(!first.intersects(second));
            assert_eq!(first.bottom() < second.top(), width < 300.);
            screen.click("Review plan", &mut draw);
            assert_eq!(state.tab, 1);
        }
    }

    #[test]
    fn objective_scope_progress_and_consent() {
        let (model, mut memory) = mapping_fixture();
        let gs = model.active().unwrap();
        let plan = Arc::new(fixture_input(&memory, 1, &model, true).generate(1).unwrap());
        let v = View::new(
            gs,
            Some(&memory),
            None,
            None,
            Some(&plan),
            true,
            Access::Editable,
        );
        assert_eq!(v.state(), "Active");
        assert_eq!(v.context(), "Proposed · no accepted mission");
        assert!(matches!(v.review(), Action::Review(1)));
        assert!(plan.mission.as_ref().unwrap().candidate_records().len() >= 2);
        let mut state = Selection::default();
        state.bind(&v);
        state.candidate = 1;
        state.bind(&v);
        assert_eq!(state.candidate, 1);
        let revised = Arc::new(fixture_input(&memory, 2, &model, true).generate(1).unwrap());
        state.bind(&View::new(
            gs,
            Some(&memory),
            None,
            None,
            Some(&revised),
            true,
            Access::Editable,
        ));
        assert_eq!(state.candidate, 0);
        state.candidate = 1;
        state.bind(&View::new(
            &GameState::default(),
            Some(&memory),
            None,
            None,
            Some(&revised),
            true,
            Access::Editable,
        ));
        assert_eq!(state.candidate, 0);
        assert!(memory.mission_view(1).is_none());
        let obj = &mut memory.objectives[0];
        obj.draft.criterion = Criterion::Destination("Sol".into());
        obj.progress = Some(Progress {
            confirmed: 1,
            estimate: None,
            source: EvidenceKind::JournalArrival,
            observed_at: Some(Timestamp(2)),
        });
        let retained = View::new(gs, Some(&memory), None, None, None, false, Access::ReadOnly);
        assert_eq!(retained.progress(), UNKNOWN);
        memory.objectives[0].status = GoalStatus::Paused;
        let paused = View::new(gs, Some(&memory), None, None, None, false, Access::ReadOnly);
        assert_eq!(paused.progress(), "1 of 1");
        assert_eq!(paused.state(), "Paused");
        memory.active = None;
        let saved = View::new(gs, Some(&memory), None, None, None, false, Access::Editable);
        assert_eq!(saved.empty().2, "Choose objective");
        assert!(matches!(saved.review(), Action::Open(Page::Objectives)));
    }
    #[test]
    fn m1_supporting_links_preserve_companion_and_contract_scope() {
        use std::cell::Cell;
        let (mut model, mut memory) = mapping_fixture();
        crate::objectives::populate_mission_fixture(&mut memory, false);
        let before = memory.clone();
        let game = model.active_mut().unwrap();
        game.missions.active.insert(42, nexus_model::missions::Mission {
            id: 42,
            title: "Cargo contract".into(),
            cargo_delivered: 3,
            cargo_total: 9,
            reward: Some(9000),
            ..Default::default()
        });
        game.missions.active.insert(43, nexus_model::missions::Mission {
            id: 43,
            title: "Later but expired".into(),
            accepted: nexus_journal::Timestamp(1),
            expiry: Some(nexus_journal::Timestamp(2)),
            ..Default::default()
        });
        let m = memory.current_mission(1).unwrap();
        let g = guidance(memory.objective(1).unwrap(), Some(&m), None);
        let v = View::new(game, Some(&memory), Some(&m), Some(&g), None, true, Access::Editable);
        let mut screen = Screen::new(1100., 1000.);
        let mut selection = Selection::default();
        let target = Cell::new(Section::Objective);
        let page = Cell::new(None);
        let mut draw = |ui: &mut Ui| {
            let c = Colors::new(ui.ctx().theme(), Default::default(), false);
            let mut action = None;
            let mut next = Section::Objective;
            v.inspect(false, ui, LayoutSpec(c), &mut selection, &mut next, &mut action);
            if next != Section::Objective { target.set(next); }
            if let Some(Action::Open(p)) = action { page.set(Some(p)); }
        };
        screen.settle(&mut draw);
        for (label, section) in [
            ("Activity ↗",Section::Current), ("Navigation ↗",Section::Route),
            ("Ship ↗",Section::Ship), ("Connections ↗",Section::Connections),
        ] {
            screen.click(label, &mut draw);
            assert!(target.replace(Section::Objective) == section);
        }
        screen.rect("3 / 9 delivered");
        screen.rect("Journal mission · deadline unknown");
        assert!(screen.find("Later but expired").is_none());
        let link = screen.text.iter().rev().find(|(s,_,_,_)| s.starts_with("Mission")).unwrap().1;
        screen.click_at(link.center(), &mut draw);
        assert!(page.get() == Some(Page::Missions));
        assert_eq!(memory, before);
        assert!(m.gross_sale.is_none());
    }

    #[test]
    fn objective_accepted_blocked_and_ledger() {
        let (model, mut memory) = mapping_fixture();
        let gs = model.active().unwrap();
        memory.objectives[0].draft.criterion = Criterion::OngoingIncome;
        for blocked in [false, true] {
            crate::objectives::populate_mission_fixture(&mut memory, blocked);
            let mut m = memory.mission_view(1).unwrap();
            let g = guidance(memory.objective(1).unwrap(), Some(&m), None);
            let view = View::new(
                gs,
                Some(&memory),
                Some(&m),
                Some(&g),
                None,
                false,
                Access::Editable,
            );
            assert_eq!(view.state(), if blocked { "Blocked" } else { "Accepted" });
            if blocked {
                assert_eq!(view.primary().0, "Review recovery");
                assert!(matches!(view.review(), Action::Review(1)));
                assert!(view.available_leg().is_none());
            }
            assert_ne!(gs.location.system, m.destination);
            assert!(view.activity_scope().contains(&m.destination));
            assert_eq!(view.ledger().0, "Unknown");
            assert!(!view.decision().0.is_empty());
            m.acquisition_cost = Some(35);
            m.gross_sale = Some(45);
            let v = View::new(
                gs,
                Some(&memory),
                Some(&m),
                None,
                None,
                true,
                Access::Editable,
            );
            assert_eq!(
                v.ledger(),
                ("45 Cr".into(), "Cargo acquisition cost", "35 Cr".into())
            );
            m.suspended = true;
            m.blocked = false;
            assert_eq!(
                View::new(
                    gs,
                    Some(&memory),
                    Some(&m),
                    None,
                    None,
                    true,
                    Access::Editable
                )
                .state(),
                "Suspended"
            );
            m.historical = true;
            m.completed = true;
            m.suspended = false;
            m.status = format!("{} · Complete", m.destination);
            let history = View::new(gs, Some(&memory), Some(&m), None, None, true, Access::Editable);
            assert_eq!(history.state(), "Active");
            assert_eq!(history.card_context(), "No accepted mission");
            assert!(history.context().contains(&m.status));
            assert!(history.activity_scope().contains("No accepted Praetorium mission"));
            assert!(!history.activity_scope().contains(&m.destination));
        }
    }
    #[test]
    fn reviewed_candidate_rejects_reused_keys_and_ambiguous_evaluations() {
        let (model, memory) = mapping_fixture();
        let plan = fixture_input(&memory, 1, &model, true).generate(1).unwrap();
        let mission = plan.mission.as_ref().unwrap();
        let offers = mission.ranked_opportunities();
        let records = mission.candidate_records();
        let key = &offers[0].id;
        let reviewed = ReviewedCandidate::resolve(key, &offers, &records).unwrap();
        let mut changed = (*offers[0]).clone();
        changed.action = "Different mission".into();
        assert!(ReviewedCandidate::resolve(key, &[&changed], &records).as_ref() != Some(&reviewed));
        let mut duplicate = records.clone();
        duplicate.push(records.iter().find(|r| &r.0 == key).unwrap().clone());
        assert!(ReviewedCandidate::resolve(key, &offers, &duplicate).is_none());
        assert!(ReviewedCandidate::resolve(key, &[offers[0], offers[0]], &records).is_none());
    }

    #[test]
    fn activity_review_key_survives_reorder_and_removal() {
        let (model, memory) = mapping_fixture();
        let mut screen = Screen::new(1250., 850.);
        let mut state = Selection::default();
        for revision in 1..=3 {
            let mut proposal = fixture_input(&memory, revision, &model, true).generate(1).unwrap();
            let mission = proposal.mission.as_mut().unwrap();
            let offers = &mut mission.decision_context.as_mut().unwrap().offers;
            if revision == 2 {
                let mut extra = offers[0].clone();
                extra.id = "some-other-record".into();
                extra.destination = "Sol D".into();
                offers.insert(0, extra);
            }
            if revision == 3 {
                mission.append_rejected_mapping_fixture();
            }
            let plan = Arc::new(proposal);
            let v = View::new(model.active().unwrap(), Some(&memory), None, None, Some(&plan), true, Access::Editable);
            state.bind(&v);
            if revision == 1 {
                state.inspect_candidate(v.options()[0].id.clone(), &v);
            }
            if revision == 3 {
                state.inspect_candidate("some-other-record".into(), &v);
            }
            screen.settle(|ui| {
                let l = LayoutSpec(Colors::new(ui.ctx().theme(), Default::default(), false));
                v.alternatives(ui, l, &mut state, &mut Section::Objective, &mut None);
            });
            if revision < 3 {
                assert_eq!(state.tab, 2);
                assert_eq!(v.options()[state.candidate].destination, "Sol A");
            } else {
                screen.rect("no longer uniquely available");
            }
        }
    }

    #[test]
    fn mixed_candidate_identity_matches_selected_detail() {
        let (model, memory) = mapping_fixture();
        let mut proposal = fixture_input(&memory, 1, &model, true).generate(1).unwrap();
        let mission = proposal.mission.as_mut().unwrap();
        mission.append_rejected_mapping_fixture();
        // A ranked offer without a matching evaluation precedes the matching
        // ranked record. Both change the indices of the remaining evaluations.
        let offers = &mut mission.decision_context.as_mut().unwrap().offers;
        assert_eq!(offers.len(), 1);
        let mut extra = offers[0].clone();
        extra.id = "map/10477373803/4".into();
        extra.destination = "Sol D".into();
        extra.action = "Review the distant body".into();
        offers.insert(0, extra);
        let plan = Arc::new(proposal);
        let mission = plan.mission.as_ref().unwrap();
        let ranked = mission.ranked_opportunities();
        let evaluated = mission.candidate_records();
        assert_eq!(ranked[1].id, evaluated[0].0);
        assert!(evaluated[1].1.starts_with("Sol B"));
        assert_eq!(evaluated[2].1, "Sol C · Rejected");
        let v = View::new(
            model.active().unwrap(),
            Some(&memory),
            None,
            None,
            Some(&plan),
            true,
            Access::Editable,
        );
        let mut state = Selection::default();
        let mut screen = Screen::new(1250., 850.);
        let mut draw = |ui: &mut Ui| {
            state.bind(&v);
            let l = LayoutSpec(Colors::new(ui.ctx().theme(), Default::default(), false));
            v.alternatives(ui, l, &mut state, &mut Section::Objective, &mut None);
        };
        screen.settle(&mut draw);
        for (label, detail) in [
            ("Sol C · Rejected", evaluated[2].2.as_str()),
            ("Map · Sol A", ranked[1].action.as_str()),
            ("Sol B ·", evaluated[1].2.as_str()),
            ("Map · Sol D", ranked[0].action.as_str()),
        ] {
            let row = screen
                .text
                .iter()
                .find(|(s, r, _, _)| r.left() < 600. && s.starts_with(label))
                .unwrap()
                .1;
            screen.click_at(row.center(), &mut draw);
            screen.settle(&mut draw);
            assert!(
                screen
                    .text
                    .iter()
                    .any(|(s, r, _, _)| r.left() > 600. && s == detail),
                "{label} selected the wrong detail: {:?}",
                screen.labels()
            );
        }
        assert_eq!(memory.active, Some(1));
        assert!(memory.mission_view(1).is_none());
    }

    #[test]
    fn objective_actions_and_candidate_selection() {
        use std::cell::Cell;
        let (model, memory) = mapping_fixture();
        let gs = model.active().unwrap();
        let plan = Arc::new(fixture_input(&memory, 1, &model, true).generate(1).unwrap());
        let mut screen = Screen::new(1440., 1100.);
        let media = Catalogue::load(&screen.ctx);
        let mut board = Board::default();
        let mut prefs = Preferences::default();
        let mut svc = crate::assistant::AssistantService::default();
        let mut input = String::new();
        let reviewed = Cell::new(None);
        let opener = Cell::new(Id::NULL);
        let selected = Cell::new(0);
        let mut draw = |ui: &mut Ui| {
            opener.set(ui.id().with("Active objective"));
            let action = render(
                ui,
                DashboardData {
                    gs,
                    hidden_depots: &[],
                    memory: Some(&memory),
                    live: true,
                    media: &media,
                    planned: None,
                },
                &mut input,
                Context {
                    access: Access::Editable,
                    guidance: crate::pages::objectives::ObjectiveUi::proposal_guidance(&plan),
                    source: Source::Offline,
                },
                &mut board,
                &mut prefs,
                &mut svc,
                Some(&plan),
                Connections::default(),
            );
            if let Some(Action::Review(id)) = action {
                reviewed.set(Some(id))
            }
            selected.set(board.goal.candidate);
        };
        screen.settle(&mut draw);
        screen.ctx.memory_mut(|m| m.request_focus(opener.get()));
        screen.key(Key::Enter, &mut draw);
        screen.whole("DECISION NOW");
        screen.click("Explain relevant terminology",&mut draw);
        screen.rect("A proposal awaits approval");
        screen.click("Explain relevant terminology",&mut draw);
        assert!(screen.find("A proposal awaits approval").is_none());
        let x = screen.rect("DECISION NOW").left();
        let y = screen.rect("Objective & mission").center().y + 10.;
        screen.click_at(pos2(720. + 599. - 69., y), &mut draw);
        assert!(screen.rect("DECISION NOW").left() < x - 40.);
        let y = screen.rect("Objective & mission").center().y + 10.;
        screen.click_at(pos2(720. + 695. - 69., y), &mut draw);
        assert!((screen.rect("DECISION NOW").left() - x).abs() < 2.);
        screen.click("Alternatives", &mut draw);
        screen.whole("FIRST CANDIDATE");
        let tabs_y = screen.rect("Plan & milestones").top();
        screen.key(Key::PageDown, &mut draw);
        screen.whole("Evidence & results");
        assert!((tabs_y - screen.rect("Plan & milestones").top()).abs() < 1.);
        screen.key(Key::PageUp, &mut draw);
        let choice = screen.rect("Sol B ·");
        screen.click_at(choice.center(), &mut draw);
        assert_eq!(selected.get(), 1);
        screen.click("Watch ·", &mut draw);
        screen.click("Back to details", &mut draw);
        screen.whole("SELECTED CANDIDATE");
        assert_eq!(selected.get(), 1);
        screen.click("Plan & milestones", &mut draw);
        screen.whole("REVIEWABLE PROPOSAL");
        screen.click("Evidence & results", &mut draw);
        screen.whole("OUTCOME ACCOUNTING");
        screen.click("Open financial details", &mut draw);
        screen.whole("Session finances");
        screen.key(Key::Escape, &mut draw);
        assert!(screen.ctx.memory(|m| m.has_focus(opener.get())));
        screen.click("ACTIVE OBJECTIVE", &mut draw);
        screen.click("Lifecycle", &mut draw);
        screen.whole("OBJECTIVE LIFECYCLE");
        screen.click("Review in Objectives", &mut draw);
        assert_eq!(reviewed.get(), Some(1));
        assert!(memory.mission_view(1).is_none());
    }
}
