//! Application navigation. Page identity, dispatch and saved favorites stay native.
use super::*;
use crate::theme::{Accent, bold};
use egui::{FontId, Id, Response, StrokeKind, WidgetInfo, WidgetType, pos2, vec2};
mod directory;
pub(crate) mod foundation;
pub(crate) mod icons;
mod toolbar;
use foundation::Colors;

pub(super) fn shell_capacity(width: f32, collapsed: Option<bool>) -> (f32, i8, i8) {
    let nav = if width <= 700. {
        0.
    } else if collapsed == Some(true) {
        54.
    } else if width <= 1100. {
        145.
    } else if width <= 1320. {
        168.
    } else {
        190.
    };
    // Retain native page gutters. Avoid an extra loss of body width at either
    // expanded breakpoint by spending the preceding gutter surplus first.
    let spare = if nav == 145. {
        (width - 1077.).clamp(0., 23.)
    } else if nav == 168. {
        (width - 1298.).clamp(0., 22.)
    } else {
        0.
    };
    let total = (32. + spare + (width - nav - 1432.).clamp(0., 64.)).floor() as i8;
    (nav, total / 2, total - total / 2)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Target {
    Workspace(Page),
    About,
    Odyssey,
}

#[derive(Clone, Copy)]
struct Entry {
    group: &'static str,
    name: &'static str,
    icon: &'static str,
    target: Target,
    aliases: &'static str,
}
use Target::{About, Odyssey, Workspace};
const COMMAND: &str = "Command";
const OPERATIONS: &str = "Operations";
const ASSETS: &str = "Assets";
const RECORDS: &str = "Records & setup";
pub(super) const PINNED: &str = "Pinned";
const fn entry(
    group: &'static str,
    name: &'static str,
    icon: &'static str,
    target: Target,
    aliases: &'static str,
) -> Entry {
    Entry {
        group,
        name,
        icon,
        target,
        aliases,
    }
}
const ENTRIES: &[Entry] = &[
    entry(
        COMMAND,
        "Dashboard",
        "home",
        Workspace(Page::Dashboard),
        "home",
    ),
    entry(
        COMMAND,
        "Ask",
        "chat",
        Workspace(Page::Ask),
        "current session conversations ask praetorium",
    ),
    entry(
        COMMAND,
        "Objectives",
        "target",
        Workspace(Page::Objectives),
        "",
    ),
    entry(
        OPERATIONS,
        "Navigation",
        "route",
        Workspace(Page::Navigation),
        "",
    ),
    entry(
        OPERATIONS,
        "Exploration",
        "globe",
        Workspace(Page::Exploration),
        "specialists",
    ),
    entry(
        OPERATIONS,
        "Galaxy map",
        "map",
        Workspace(Page::GalaxyMap),
        "",
    ),
    entry(
        OPERATIONS,
        "Exobiology",
        "bio",
        Workspace(Page::Exobiology),
        "specialists",
    ),
    entry(
        OPERATIONS,
        "Market",
        "swap",
        Workspace(Page::Market),
        "specialists",
    ),
    entry(OPERATIONS, "Mining", "pick", Workspace(Page::Mining), ""),
    entry(
        OPERATIONS,
        "Missions",
        "flag",
        Workspace(Page::Missions),
        "",
    ),
    entry(OPERATIONS, "Combat", "shield", Workspace(Page::Combat), ""),
    entry(OPERATIONS, "Odyssey", "odyssey", Odyssey, ""),
    entry(
        OPERATIONS,
        "Powerplay / BGS",
        "power",
        Workspace(Page::Bgs),
        "bgs & powerplay",
    ),
    entry(
        ASSETS,
        "Fleet",
        "ship",
        Workspace(Page::Fleet),
        "fleet & inventory",
    ),
    entry(
        ASSETS,
        "Engineering",
        "engineering",
        Workspace(Page::Engineering),
        "",
    ),
    entry(
        ASSETS,
        "Fleet carrier",
        "fleetcarrier",
        Workspace(Page::Carrier),
        "",
    ),
    entry(
        ASSETS,
        "Colonisation",
        "layers",
        Workspace(Page::Colonisation),
        "",
    ),
    entry(
        RECORDS,
        "Logbook",
        "book",
        Workspace(Page::Logbook),
        "activity",
    ),
    entry(
        RECORDS,
        "Statistics",
        "chart",
        Workspace(Page::Statistics),
        "",
    ),
    entry(RECORDS, "Bindings", "grid", Workspace(Page::Bindings), ""),
    entry(RECORDS, "HUD & cockpit", "eye", Workspace(Page::Hud), ""),
    entry(
        RECORDS,
        "Settings",
        "settings2",
        Workspace(Page::Settings),
        "",
    ),
    entry(
        RECORDS,
        "Accounts & sync",
        "net",
        Workspace(Page::Accounts),
        "",
    ),
    entry(
        RECORDS,
        "Welcome / About",
        "info",
        About,
        "about & support credits licenses",
    ),
];

pub(crate) fn hit(
    ui: &Ui,
    r: Rect,
    key: impl std::hash::Hash + std::fmt::Debug,
    label: &str,
    selected: Option<bool>,
    enabled: bool,
) -> Response {
    let response = ui.interact(
        r,
        ui.make_persistent_id(key),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    response.widget_info(|| match selected {
        Some(on) => WidgetInfo::selected(WidgetType::SelectableLabel, enabled, on, label),
        None => WidgetInfo::labeled(WidgetType::Button, enabled, label),
    });
    if enabled {
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        response
    }
}

pub(crate) fn focus(ui: &Ui, response: &Response, c: Colors) {
    if response.has_focus() {
        ui.painter().rect_stroke(
            response.rect,
            4.,
            Stroke::new(2., c.focus),
            StrokeKind::Inside,
        );
    }
}

pub(crate) fn tracked(ui: &Ui, at: egui::Pos2, text: &str, font: FontId, spacing: f32, color: Color32) {
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), font, color);
    job.sections[0].format.extra_letter_spacing = spacing;
    let galley = ui.painter().layout_job(job);
    ui.painter()
        .galley(at - vec2(0., galley.size().y / 2.), galley, color);
}

impl NexusApp {
    pub(super) fn shell_colors(&self, ctx: &egui::Context) -> Colors {
        Colors::new(
            ctx.theme(),
            self.appearance.accent,
            self.settings.dashboard.contrast,
        )
    }
    fn activate(&mut self, ctx: &egui::Context, e: Entry) {
        let page = match e.target {
            Workspace(page) => page,
            About => {
                self.settings_ui.show_about(ctx);
                Page::Settings
            }
            Odyssey => return,
        };
        self.closed_nav_groups.remove(e.group);
        self.open_workspace(page);
    }
    fn pinned(&self, e: Entry) -> bool {
        match e.target {
            Workspace(page) => self.settings.dashboard.favorites.contains(&page),
            About => self.settings.dashboard.about_pinned,
            Odyssey => false,
        }
    }
    fn toggle_pin(&mut self, e: Entry) {
        let p = &mut self.settings.dashboard;
        match e.target {
            Workspace(page) if p.favorites.contains(&page) => p.favorites.retain(|&v| v != page),
            Workspace(page) => p.favorites.push(page),
            About => p.about_pinned = !p.about_pinned,
            Odyssey => return,
        }
        self.closed_nav_groups.remove(PINNED);
        self.settings_dirty = Some(Instant::now());
    }

    pub(super) fn sidebar(&mut self, ui: &mut Ui, wide: bool, drawer: bool) {
        let c = self.shell_colors(ui.ctx());
        let panel = ui.max_rect();
        let mut inner = panel;
        inner.max.x -= 1.;
        let p = ui.painter().clone();
        p.vline(
            inner.right() + 0.5,
            panel.y_range(),
            Stroke::new(1., c.border),
        );
        let foot = Rect::from_min_max(pos2(inner.left(), inner.bottom() - 33.), inner.max);
        p.hline(foot.x_range(), foot.top() + 0.5, Stroke::new(1., c.border));
        let version = env!("CARGO_PKG_VERSION")
            .split('-')
            .next_back()
            .unwrap_or_default()
            .to_uppercase();
        if wide {
            p.text(
                foot.left_center() + vec2(10., 0.),
                Align2::LEFT_CENTER,
                &version,
                FontId::proportional(10.),
                c.dim,
            );
            p.text(
                foot.right_center() - vec2(10., 0.),
                Align2::RIGHT_CENTER,
                "DESKTOP",
                FontId::proportional(10.),
                c.dim,
            );
        } else {
            let compact = version.rfind('.').map_or(&version[..], |i| &version[i..]);
            p.text(
                foot.center(),
                Align2::CENTER_CENTER,
                compact,
                FontId::proportional(10.),
                c.dim,
            );
        }
        let account = format!("Commander account menu · Praetorium {} · Desktop", env!("CARGO_PKG_VERSION"));
        let menu = hit(ui, foot, "account", &account, None, true)
            .on_hover_text(format!("Praetorium {} · Desktop\nCommander account menu · New conversation", env!("CARGO_PKG_VERSION")));
        focus(ui, &menu, c);
        self.commander_menu(ui, &menu);
        inner.max.y = foot.top();
        let mut body = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(inner)
                .layout(Layout::top_down(Align::Min)),
        );
        body.set_clip_rect(ui.clip_rect().intersect(inner));
        body.style_mut().scroll_animation = egui::style::ScrollAnimation::none();
        body.spacing_mut().item_spacing.y = 0.;
        body.spacing_mut().scroll = egui::style::ScrollStyle::floating();
        body.spacing_mut().scroll.bar_width = 5.;
        let short = inner.height() < 170.;
        if !short {
            self.header(&mut body, wide, drawer, c);
        }
        egui::ScrollArea::vertical()
            .id_salt(("nav", wide, drawer))
            .min_scrolled_height(0.)
            .auto_shrink([false, false])
            .show(&mut body, |ui| {
                if short {
                    self.header(ui, wide, drawer, c);
                }
                self.update.sidebar_line(ui, &self.settings.updates);
                ui.add_space(if wide { 7. } else { 5. });
                let mut first = true;
                for group in [PINNED, COMMAND, OPERATIONS, ASSETS, RECORDS] {
                    let pinned = group == PINNED;
                    if pinned && !ENTRIES.iter().any(|&e| self.pinned(e)) {
                        continue;
                    }
                    let closed = self.closed_nav_groups.contains(group);
                    if wide {
                        if !first {
                            ui.add_space(9.);
                        }
                        let (_, rect) = ui.allocate_space(vec2(ui.available_width(), 17.));
                        let r = hit(ui, rect, group, group, Some(!closed), true).on_hover_text(
                            if closed {
                                "Expand group"
                            } else {
                                "Collapse group"
                            },
                        );
                        if r.gained_focus() {
                            r.scroll_to_me(None);
                        }
                        tracked(
                            ui,
                            rect.min + vec2(17., 6.),
                            &group.to_uppercase(),
                            bold(9.),
                            1.4,
                            c.dim,
                        );
                        if closed {
                            ui.painter().text(
                                rect.right_center() - vec2(7., 0.),
                                Align2::RIGHT_CENTER,
                                icon::CARET_RIGHT,
                                FontId::proportional(11.),
                                c.dim,
                            );
                            if ENTRIES.iter().any(|&e| {
                                e.target == Workspace(self.page)
                                    && if pinned {
                                        self.pinned(e)
                                    } else {
                                        e.group == group
                                    }
                            }) {
                                ui.painter()
                                    .circle_filled(rect.min + vec2(10., 6.), 2., c.accent);
                            }
                        }
                        focus(ui, &r, c);
                        if r.clicked() {
                            if closed {
                                self.closed_nav_groups.remove(group);
                            } else {
                                self.closed_nav_groups.insert(group.to_owned());
                            }
                        }
                    } else {
                        if !first {
                            ui.add_space(7.);
                            let at = ui.cursor().min;
                            ui.painter().hline(
                                at.x + 10. ..=at.x + ui.available_width() - 10.,
                                at.y + 0.5,
                                Stroke::new(1., c.divider),
                            );
                        }
                        ui.add_space(5.);
                    }
                    first = false;
                    if wide && closed {
                        continue;
                    }
                    for &e in ENTRIES {
                        if if pinned {
                            !self.pinned(e)
                        } else {
                            e.group != group
                        } {
                            continue;
                        }
                        if row(ui, e, self.page, wide, pinned, c).clicked() {
                            self.activate(ui.ctx(), e);
                        }
                    }
                }
                ui.add_space(if wide { 12. } else { 5. });
            });
    }
    fn header(&mut self, ui: &mut Ui, wide: bool, drawer: bool, c: Colors) {
        let small = ui.ctx().content_rect().width() <= 1320.;
        let width = ui.available_width();
        let (_, brand) = ui.allocate_space(vec2(width, 48.));
        let p = ui.painter();
        p.hline(
            brand.x_range(),
            brand.bottom() - 0.5,
            Stroke::new(1., c.border),
        );
        let center = if wide {
            brand.left_center() + vec2(22.5, 0.)
        } else {
            brand.center()
        };
        paint_app_tile(
            p,
            self.brand_icon.id(),
            Rect::from_center_size(center, vec2(25., 28.)),
            1.,
        );
        if wide {
            let sub = FontId::proportional(if small { 7.5 } else { 8. });
            let subtitle = "COMMAND INTELLIGENCE";
            let wrap = widgets::line_width(ui, subtitle, sub.clone())
                + 0.6 * subtitle.len() as f32 > width - 49.;
            tracked(
                ui,
                brand.min + vec2(43., if wrap { 12. } else { 16.5 }),
                "PRAETORIUM",
                bold(if small { 12. } else { 13. }),
                1.2,
                c.text,
            );
            if wrap {
                for (i, t) in ["COMMAND", "INTELLIGENCE"].iter().enumerate() {
                    tracked(
                        ui,
                        brand.min + vec2(43., 28. + 10. * i as f32),
                        t,
                        sub.clone(),
                        0.6,
                        c.dim,
                    );
                }
            } else {
                tracked(
                    ui,
                    brand.min + vec2(43., 33.5),
                    subtitle,
                    sub,
                    0.6,
                    c.dim,
                );
            }
        }
        let brand_button = hit(
            ui,
            brand,
            "brand",
            "Commander menu and New conversation",
            None,
            true,
        )
        .on_hover_text("Commander menu · New conversation");
        focus(ui, &brand_button, c);
        self.commander_menu(ui, &brand_button);
        let (_, tools) = ui.allocate_space(vec2(width, if wide { 45. } else { 80. }));
        let search = if wide {
            Rect::from_min_size(tools.min + vec2(9., 9.), vec2(width - 55., 32.))
        } else {
            Rect::from_min_size(tools.min + vec2(6., 6.), vec2(width - 12., 31.))
        };
        let toggle = if wide {
            Rect::from_min_size(search.right_top() + vec2(6., 0.), vec2(31., 32.))
        } else {
            search.translate(vec2(0., 37.))
        };
        let action = if drawer {
            "Close navigation"
        } else if wide {
            "Collapse sidebar"
        } else {
            "Expand sidebar"
        };
        for (rect, key, label) in [
            (search, "search", "Find a workspace (Ctrl+K)"),
            (toggle, "rail", action),
        ] {
            let r = hit(ui, rect, key, label, None, true).on_hover_text(label);
            let p = ui.painter();
            if r.hovered() {
                p.rect_filled(rect, 5., c.tool_hover);
            }
            p.rect_stroke(
                rect,
                5.,
                Stroke::new(
                    1.,
                    if r.hovered() && ui.visuals().dark_mode {
                        Color32::from_rgb(104, 119, 136)
                    } else {
                        c.control
                    },
                ),
                StrokeKind::Inside,
            );
            let find = key == "search";
            if find && !drawer { self.navigation_anchor = Some(r.id); }
            if find && !drawer && !self.directory_open && !self.restore_navigation_focus {
                self.drawer_trigger = Some(r.id);
            }
            icons::paint(
                ui,
                key,
                if find && wide {
                    rect.left_center() + vec2(15.5, 0.)
                } else {
                    rect.center()
                },
                15.,
                c.muted,
            );
            if find && wide {
                p.text(
                    rect.left_center() + vec2(29., 0.),
                    Align2::LEFT_CENTER,
                    "Search",
                    FontId::proportional(12.),
                    c.muted,
                );
                if !small {
                    p.text(
                        rect.right_center() - vec2(8., 0.),
                        Align2::RIGHT_CENTER,
                        "Ctrl K",
                        FontId::monospace(9.),
                        c.dim,
                    );
                }
            }
            focus(ui, &r, c);
            if r.clicked() {
                if find {
                    self.start_directory(if drawer {
                        self.drawer_trigger
                    } else {
                        Some(r.id)
                    });
                } else if drawer {
                    self.drawer_open = false;
                } else {
                    self.appearance.collapsed = Some(wide);
                }
                ui.ctx().request_repaint();
            }
        }
    }
}

fn row(ui: &mut Ui, e: Entry, page: Page, wide: bool, pinned: bool, c: Colors) -> Response {
    let (_, outer) = ui.allocate_space(vec2(ui.available_width(), if wide { 28. } else { 27. }));
    let rect = outer.shrink2(vec2(if wide { 8. } else { 6. }, 0.));
    let selected = e.target == Workspace(page);
    let enabled = e.target != Odyssey;
    let label = if enabled {
        e.name
    } else {
        "Odyssey · Unavailable"
    };
    let r = hit(
        ui,
        rect,
        ("destination", pinned, e.name),
        label,
        Some(selected),
        enabled,
    )
    .on_hover_text(label);
    if r.gained_focus() {
        r.scroll_to_me(None);
    }
    let p = ui.painter();
    if r.hovered() && enabled {
        p.rect_filled(rect, 4., c.hover);
    } else if selected {
        p.rect_filled(rect, 4., c.selected);
    }
    if selected {
        p.rect_filled(
            Rect::from_min_size(rect.min, vec2(2., rect.height())),
            1.,
            c.accent,
        );
    }
    let color = if !enabled {
        c.dim
    } else if pinned {
        c.pinned
    } else if selected {
        c.active
    } else {
        c.nav
    };
    let at = if wide {
        rect.left_center() + vec2(16.5, 0.)
    } else {
        rect.center() + vec2(if selected { 1. } else { 0. }, 0.)
    };
    icons::paint(ui, e.icon, at, 15., color.gamma_multiply(0.86));
    if wide {
        let font = if c.contrast {
            display(12.)
        } else {
            FontId::proportional(12.)
        };
        let mut job = egui::text::LayoutJob::simple_singleline(e.name.to_owned(), font, color);
        // The narrow reference wraps long names within a fixed-height row.
        let max = rect.width() - 42.;
        job.wrap.max_width = max;
        job.wrap.max_rows = 2;
        job.wrap.break_anywhere = false;
        job.sections[0].format.line_height = Some(14.);
        let g = p.layout_job(job);
        p.galley(rect.left_center() + vec2(33., -g.size().y / 2.), g, color);
    }
    focus(ui, &r, c);
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn design_02a_r6_navigation_preserves_body_and_preferences() {
        for preference in [None, Some(false), Some(true)] {
            let mut last = 0.;
            for width in 701..=2048 {
                let (nav, l, r) = shell_capacity(width as f32, preference);
                let expected = if preference == Some(true) {
                    54.
                } else if width <= 1100 {
                    145.
                } else if width <= 1320 {
                    168.
                } else {
                    190.
                };
                assert_eq!(nav, expected);
                let body = width as f32 - nav - f32::from(l) - f32::from(r);
                assert!(body >= last, "{preference:?} at {width}");
                last = body;
            }
            assert_eq!(shell_capacity(700., preference).0, 0.);
        }
    }

    #[test]
    fn dashboard_favorites_are_independent_navigation_targets() {
        use crate::interaction::Screen;
        let mut screen = Screen::new(145., 170.);
        let c = Colors::new(egui::Theme::Dark, Accent::Orange, true);
        let mut count = 0;
        for &page in Page::GROUPS.iter().flat_map(|(_, group)| group.iter()) {
            count += 1;
            let mut matches = ENTRIES.iter().filter(|e| e.target == Workspace(page));
            let e = *matches.next().unwrap();
            assert!(matches.next().is_none());
            let selected = std::cell::Cell::new(None);
            let mut draw = |ui: &mut Ui| {
                let a = row(ui, e, page, true, true, c);
                let b = row(ui, e, page, true, false, c);
                assert_ne!(a.id, b.id);
                if a.clicked() {
                    selected.set(Some((page, true)));
                }
                if b.clicked() {
                    selected.set(Some((page, false)));
                }
            };
            screen.settle(&mut draw);
            screen.rect(e.name);
            screen.click_at(pos2(20., 14.), &mut draw);
            assert_eq!(selected.take(), Some((page, true)));
            screen.click_at(pos2(20., 48.), &mut draw);
            assert_eq!(selected.take(), Some((page, false)));
        }
        assert_eq!(count, 22);
    }
}
