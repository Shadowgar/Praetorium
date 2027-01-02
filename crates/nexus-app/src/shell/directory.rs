use super::*;
use egui::{Key, Modal, Modifiers};
use foundation::roles::*;

fn results(query: &str) -> Vec<Entry> {
    let q = query.trim().to_lowercase();
    let mut matches: Vec<_> = ENTRIES
        .iter()
        .copied()
        .filter(|e| {
            q.is_empty()
                || format!("{} {}", e.name, e.group)
                    .to_lowercase()
                    .contains(&q)
                || e.aliases.contains(&q)
        })
        .collect();
    // A full workspace name wins over group, alias and substring hits.
    matches.sort_by_key(|entry| !entry.name.eq_ignore_ascii_case(&q));
    matches
}

fn step(items: &[Entry], from: usize, delta: isize) -> usize {
    let len = items.len() as isize;
    (1..=len)
        .map(|i| (from as isize + delta * i).rem_euclid(len) as usize)
        .find(|&i| items[i].target != Odyssey)
        .unwrap_or(0)
}

impl NexusApp {
    pub(super) fn start_directory(&mut self, trigger: Option<Id>) {
        self.drawer_trigger = trigger;
        self.drawer_open = false;
        self.directory_open = true;
        self.directory_maximized = false;
        self.workspace_match = 0;
        self.highlight_match = false;
        self.workspace_search.clear();
        self.focus_directory = true;
        self.restore_navigation_focus = false;
    }
    pub(in crate::app) fn navigation_shortcut(&mut self, ctx: &egui::Context) {
        if ctx.memory(|m| m.top_modal_layer().is_none())
            && !egui::Popup::is_any_open(ctx)
            && ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::K))
        {
            self.start_directory(ctx.memory(|m| m.focused()).or(self.drawer_trigger));
        }
    }

    pub(in crate::app) fn navigation_modals(&mut self, ctx: &egui::Context) {
        let c = self.shell_colors(ctx);
        let screen = ctx.content_rect();
        if self.drawer_open {
            let id = Id::new("navigation-drawer");
            let drawer = Modal::new(id)
                .area(Modal::default_area(id).anchor(Align2::LEFT_TOP, Vec2::ZERO))
                .frame(Frame::new().fill(c.side))
                .show(ctx, |ui| {
                    ui.set_min_size(vec2(190_f32.min(screen.width()), screen.height()));
                    ui.set_max_size(ui.min_size());
                    self.sidebar(ui, true, true);
                });
            if drawer.should_close() || !self.drawer_open {
                self.drawer_open = false;
                self.restore_navigation_focus = !self.directory_open;
                ctx.request_repaint();
            }
        } else if self.directory_open {
            let id = Id::new("workspace-directory");
            let esc = ctx.memory(|m| m.top_modal_layer().is_some_and(|l| l.id == id))
                && !egui::Popup::is_any_open(ctx)
                && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
            let dialog = Modal::new(id)
                .backdrop_color(Color32::from_rgba_unmultiplied(3, 7, 11, 200))
                .frame(
                    Frame::new()
                        .fill(c.dialog)
                        .corner_radius(9)
                        .stroke(Stroke::new(1., c.outline))
                        .shadow(egui::Shadow {
                            offset: [0, 22],
                            blur: 80,
                            spread: 0,
                            color: Color32::from_black_alpha(204),
                        }),
                )
                .show(ctx, |ui| self.directory(ui, c, screen.size()));
            if esc || dialog.should_close() || !self.directory_open {
                self.directory_open = false;
                self.workspace_search.clear();
                self.workspace_match = 0;
                self.focus_directory = false;
                self.restore_navigation_focus = true;
                ctx.request_repaint();
            }
        } else if self.restore_navigation_focus {
            if ctx.memory(|m| m.top_modal_layer().is_none()) {
                // A resize may have replaced the sidebar search with the drawer button.
                if let Some(id) = self.drawer_trigger.take()
                    .filter(|id| ctx.read_response(*id).is_some()).or(self.navigation_anchor)
                {
                    ctx.memory_mut(|m| m.request_focus(id));
                }
                self.restore_navigation_focus = false;
            } else {
                ctx.request_repaint();
            }
        }
    }

    fn directory(&mut self, ui: &mut Ui, c: Colors, screen: Vec2) {
        ui.style_mut().scroll_animation = egui::style::ScrollAnimation::none();
        let narrow = screen.x <= 700.;
        let cols = if narrow { 1 } else { 2 };
        let full = self.directory_maximized;
        let width = (if narrow {
            screen.x - 20.
        } else if full {
            screen.x - 48.
        } else {
            840_f32.min(screen.x - 48.)
        }) - 2.;
        let max_h = (if narrow {
            screen.y * 0.94
        } else {
            screen.y - 48.
        }) - 2.;
        let pad = if full { 22. } else { 18. };
        let inset = pad - 4.;
        let w = width - 2. * pad;
        let hint = "Choose a destination to open its workspace. Star a workspace to pin it to the sidebar.";
        let guide = ui.painter().layout(hint.to_string(), small(), c.muted, w);
        let top = 68.4 + inset + 41.5 + 10. + guide.size().y.max(15.4) + 8.;
        let height =
            (top + 55.5 * results(&self.workspace_search).len().div_ceil(cols).max(1) as f32 - 4.
                + inset
                + 43.)
                .min(max_h);
        ui.set_min_size(vec2(width, height));
        ui.set_max_size(vec2(width, height));
        let r = ui.max_rect();
        let p = ui.painter().clone();
        let head = r.min + vec2(18., 24.);
        tracked(ui, head, "Find a workspace", display(19.), -0.3, c.text);
        p.text(
            head + vec2(0., 24.),
            Align2::LEFT_CENTER,
            "Application destinations",
            small(),
            c.muted,
        );
        p.hline(r.x_range(), r.top() + 68., Stroke::new(1., c.control));
        for (i, name, tip) in [
            (
                0,
                "expand",
                if full {
                    "Restore detail size"
                } else {
                    "Expand detail"
                },
            ),
            (1, "x", "Close"),
        ] {
            let rect = Rect::from_min_size(
                r.right_top() + vec2(-85. + 37. * i as f32, 19.),
                Vec2::splat(30.),
            );
            let button = hit(ui, rect, name, tip, None, true).on_hover_text(tip);
            p.rect_filled(
                rect,
                4.,
                if button.hovered() {
                    c.control
                } else {
                    c.action
                },
            );
            icons::paint(ui, name, rect.center(), 16., c.text);
            focus(ui, &button, c);
            if button.clicked() {
                if i == 0 {
                    self.directory_maximized = !full;
                } else {
                    ui.close();
                }
            }
        }
        let field = Rect::from_min_size(r.min + vec2(pad, 68.4 + inset), vec2(w, 41.5));
        p.rect_filled(field, 5., c.field);
        p.rect_stroke(
            field,
            5.,
            Stroke::new(
                1.,
                if ui.visuals().dark_mode {
                    Color32::from_rgb(100, 115, 131)
                } else {
                    c.outline
                },
            ),
            StrokeKind::Inside,
        );
        icons::paint(
            ui,
            "search",
            field.left_center() + vec2(22., 0.),
            18.,
            c.muted,
        );
        let id = Id::new("workspace-search");
        // Keep the input padding clickable without adding another Tab stop.
        if ui.rect_contains_pointer(field) && ui.input(|i| i.pointer.primary_clicked()) {
            ui.memory_mut(|m| m.request_focus(id));
        }
        if self.focus_directory {
            if ui.memory(|m| m.top_modal_layer() == Some(ui.layer_id())) {
                ui.memory_mut(|m| m.request_focus(id));
                self.focus_directory = false;
            } else {
                ui.ctx().request_repaint();
            }
        }
        // Claim navigation keys before TextEdit can move its caret or relinquish focus.
        let (up, down, enter, tab) = if ui.memory(|m| m.has_focus(id)) {
            ui.input_mut(|i| {
                (
                    i.consume_key(Modifiers::NONE, Key::ArrowUp),
                    i.consume_key(Modifiers::NONE, Key::ArrowDown),
                    i.consume_key(Modifiers::NONE, Key::Enter),
                    self.highlight_match && i.consume_key(Modifiers::NONE, Key::Tab),
                )
            })
        } else {
            (false, false, false, false)
        };
        let input = Rect::from_min_max(field.min + vec2(39., 10.), field.max - vec2(13., 10.));
        let response = ui.put(
            input,
            egui::TextEdit::singleline(&mut self.workspace_search)
                .id(id)
                .frame(Frame::new())
                .margin(0)
                .font(body())
                .text_color(c.text)
                .vertical_align(Align::Center)
                .hint_text(
                    RichText::new("Search workspace names…")
                        .font(body())
                        .color(c.dim),
                ),
        );
        if ui.memory(|m| m.has_focus(id)) {
            p.rect_stroke(
                input.expand(1.),
                0.,
                Stroke::new(2., c.focus),
                StrokeKind::Outside,
            );
        }
        p.galley(field.left_bottom() + vec2(0., 10.), guide, c.muted);
        let items = results(&self.workspace_search);
        if response.changed() {
            self.highlight_match = !self.workspace_search.trim().is_empty();
            self.workspace_match = items.iter().position(|e| e.target != Odyssey).unwrap_or(0);
        }
        if up || down {
            self.highlight_match = true;
            self.workspace_match = step(&items, self.workspace_match, if up { -1 } else { 1 });
        }
        let mut chosen = if enter {
            items.get(self.workspace_match).copied()
        } else {
            None
        };
        let list = Rect::from_min_size(
            r.min + vec2(pad, top),
            vec2(w, (height - top - 43. - inset).max(1.)),
        );
        let mut body = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(list)
                .layout(Layout::top_down(Align::Min)),
        );
        body.set_clip_rect(ui.clip_rect().intersect(list));
        body.spacing_mut().item_spacing.y = 4.;
        body.spacing_mut().scroll = egui::style::ScrollStyle::floating();
        egui::ScrollArea::vertical()
            .id_salt("workspace-results")
            .min_scrolled_height(0.)
            .auto_shrink([false, false])
            .show(&mut body, |ui| {
                if items.is_empty() {
                    ui.painter().text(
                        list.min + vec2(1., 10.),
                        Align2::LEFT_CENTER,
                        "No matching workspaces.",
                        small(),
                        c.muted,
                    );
                }
                let cw = if narrow { w } else { (w - 14.) / 2. };
                for (line, pair) in items.chunks(cols).enumerate() {
                    let (_, strip) = ui.allocate_space(vec2(w, 51.5));
                    for (column, &e) in pair.iter().enumerate() {
                        let rect = Rect::from_min_size(
                            strip.min + vec2((cw + 14.) * column as f32, 0.),
                            vec2(cw, 51.5),
                        );
                        let current = line * cols + column == self.workspace_match;
                        let reveal = current && (up || down || response.changed());
                        let selected =
                            current && ui.memory(|m| m.has_focus(id)) && self.highlight_match;
                        let pinned = self.pinned(e);
                        let (open, pin) = result(ui, e, rect, c, pinned, selected);
                        if current && tab && e.target != Odyssey {
                            open.request_focus();
                            open.scroll_to_me(None);
                        } else if reveal {
                            open.scroll_to_me(None);
                        }
                        if open.clicked() {
                            chosen = Some(e);
                        }
                        if let Some(pin) = pin
                            && pin.clicked()
                        {
                            self.toggle_pin(e);
                            pin.request_focus();
                        }
                    }
                }
            });
        let footer = r.bottom() - 43.;
        p.hline(r.x_range(), footer, Stroke::new(1., c.control));
        p.text(
            pos2(r.left() + 18., footer + 22.),
            Align2::LEFT_CENTER,
            "Esc to close",
            tiny(),
            c.dim,
        );
        let rect = Rect::from_min_size(r.right_bottom() - vec2(62., 34.), vec2(44., 26.));
        let close = hit(ui, rect, "close-foot", "Close", None, true);
        p.rect_stroke(rect, 4., Stroke::new(1., c.outline), StrokeKind::Inside);
        p.text(rect.center(), Align2::CENTER_CENTER, "Close", tiny(), c.dim);
        focus(ui, &close, c);
        if close.clicked() {
            ui.close();
        }
        if let Some(e) = chosen {
            self.activate(ui.ctx(), e);
        }
    }
}

fn result(
    ui: &Ui,
    e: Entry,
    rect: Rect,
    c: Colors,
    pinned: bool,
    selected: bool,
) -> (Response, Option<Response>) {
    let enabled = e.target != Odyssey;
    let can_pin = enabled && (e.target != Workspace(Page::Dashboard) || pinned);
    let mut main = rect;
    if can_pin {
        main.max.x -= 36.;
    }
    let label = if enabled { e.name } else { "Odyssey · Unavailable" };
    let open = hit(ui, main, ("open", e.name), label, Some(selected), enabled);
    if open.gained_focus() {
        open.scroll_to_me(None);
    }
    let p = ui.painter();
    if selected && enabled {
        p.rect_filled(rect, 0., c.selected);
        p.vline(rect.left() + 1., rect.y_range(), Stroke::new(2., c.accent));
    } else if ui.rect_contains_pointer(rect) {
        p.rect_filled(rect, 0., c.result_hover);
    }
    p.hline(rect.x_range(), rect.bottom() - 0.5, Stroke::new(1., c.rule));
    icons::paint(
        ui,
        e.icon,
        rect.left_center() + vec2(12.5, 0.),
        17.,
        c.muted,
    );
    p.text(
        rect.min + vec2(31., 17.75),
        Align2::LEFT_CENTER,
        e.name,
        display(12.),
        if enabled { c.text } else { c.dim },
    );
    let sub: &str = match e.target {
        Odyssey => "Operations · Unavailable",
        Workspace(Page::Dashboard) => "Command · Home",
        About => "Records & setup · About",
        _ => e.group,
    };
    p.text(
        rect.min + vec2(31., 35.),
        Align2::LEFT_CENTER,
        sub,
        tiny(),
        c.muted,
    );
    focus(ui, &open, c);
    let pin = can_pin.then(|| {
        let area = Rect::from_center_size(rect.right_center() - vec2(15., 0.), Vec2::splat(30.));
        let label = format!("{} {}", if pinned { "Unpin" } else { "Pin" }, e.name);
        let r = hit(ui, area, ("pin", e.name), &label, Some(pinned), true).on_hover_text(label);
        if r.gained_focus() {
            r.scroll_to_me(None);
        }
        if r.hovered() {
            p.rect_filled(area, 4., c.action);
        }
        p.text(
            area.center(),
            Align2::CENTER_CENTER,
            if pinned { "★" } else { "☆" },
            FontId::proportional(16.),
            if pinned { c.accent } else { c.dim },
        );
        focus(ui, &r, c);
        r
    });
    (open, pin)
}

#[test]
fn directory_exact_workspace_click_and_pin_are_independent() {
    let mut screen = crate::interaction::Screen::new(350., 160.);
    let mut checked = 0;
    for entry in ENTRIES {
        let Workspace(page) = entry.target else { continue };
        let found = results(&format!(" {} ", entry.name.to_uppercase()))[0];
        assert_eq!(found.target, Workspace(page));
        let mut actions = Vec::new();
        let mut draw = |ui: &mut Ui| {
            let rect = ui.allocate_space(vec2(318., 53.)).1;
            let c = Colors::new(egui::Theme::Dark, Accent::Orange, true);
            let (open, pin) = result(ui, found, rect, c, false, true);
            if open.clicked() { actions.push((found.target, false)); }
            if pin.is_some_and(|p| p.clicked()) { actions.push((found.target, true)); }
        };
        screen.settle(&mut draw);
        screen.click(found.name, &mut draw);
        if page != Page::Dashboard {
            screen.click("☆", &mut draw);
            assert_eq!(actions, [(Workspace(page), false), (Workspace(page), true)]);
        } else {
            assert_eq!(actions, [(Workspace(page), false)]);
        }
        checked += 1;
    }
    assert_eq!(checked,22);
}

#[test]
fn directory_aliases_groups_and_unavailable() {
    for (alias, page) in [
        ("activity", Page::Logbook),
        ("CURRENT SESSION", Page::Ask),
        ("inventory", Page::Fleet),
        ("bgs & powerplay", Page::Bgs),
    ] {
        assert_eq!(results(alias)[0].target, Workspace(page));
    }
    let ops = results("operations");
    assert_eq!(ops.len(), 10);
    assert_eq!(ops[step(&ops, 7, 1)].target, Workspace(Page::Bgs));
    assert_eq!(step(&[], 0, -1), 0);
    assert_eq!(step(&ops, 0, -1), 9);
}
