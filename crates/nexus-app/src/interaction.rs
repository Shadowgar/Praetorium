//! Test-only egui input at rendered coordinates. No OS clipboard or player profile.
use egui::{Event, Key, Pos2, Rect, Ui, pos2, vec2};

pub struct Screen {
    pub ctx: egui::Context,
    pub size: egui::Vec2,
    pub text: Vec<(String, Rect, Rect, usize)>,
    pub names: Vec<String>,
    pub copied: Vec<String>,
    pub opened: Vec<String>,
    time: f64,
}

impl Screen {
    pub fn new(width: f32, height: f32) -> Self {
        let ctx = egui::Context::default();
        crate::theme::install(&ctx);
        Self {
            ctx,
            size: vec2(width, height),
            text: vec![],
            names: vec![],
            copied: vec![],
            opened: vec![],
            time: 0.0,
        }
    }

    pub fn frame(&mut self, events: Vec<Event>, mut draw: impl FnMut(&mut Ui)) {
        self.time += 1.0 / 30.0;
        let screen = Rect::from_min_size(Pos2::ZERO, self.size);
        let input = egui::RawInput { screen_rect: Some(screen), events, time: Some(self.time), ..Default::default() };
        let mut out = self.ctx.run_ui(input, |ui| draw(ui));
        out.textures_delta.clear();
        self.text.clear();
        if let Some(tree) = out.platform_output.accesskit_update {
            self.names = tree
                .nodes
                .iter()
                .filter_map(|(_, node)| node.label().map(str::to_owned))
                .collect();
        }
        for shape in out.shapes {
            if let egui::Shape::Text(t) = shape.shape {
                // Wrapped layouts indent the first row. Hit the glyphs, not the blank leading space.
                let bounds = t.galley.rows.iter().fold(Rect::NOTHING, |r, row| r.union(row.rect_without_leading_space())).translate(t.pos.to_vec2());
                let clip = shape.clip_rect.intersect(screen);
                if clip.intersects(bounds) && !t.galley.elided {
                    self.text.push((t.galley.text().into(), bounds, clip, t.galley.rows.len()));
                }
            }
        }
        for command in out.platform_output.commands {
            match command {
                egui::OutputCommand::CopyText(text) => self.copied.push(text),
                egui::OutputCommand::OpenUrl(link) => self.opened.push(link.url),
                _ => {}
            }
        }
    }

    pub fn settle(&mut self, mut draw: impl FnMut(&mut Ui)) {
        for _ in 0..4 {
            self.frame(vec![], &mut draw);
        }
    }

    pub fn labels(&self) -> Vec<&str> {
        self.text.iter().map(|t| t.0.as_str()).collect()
    }

    pub fn find(&self, label: &str) -> Option<Rect> {
        self.text.iter().find(|(s, r, clip, _)| s.contains(label) && clip.contains_rect(*r)).map(|t| t.1)
    }

    pub fn rect(&self, label: &str) -> Rect {
        self.find(label).unwrap_or_else(|| panic!("missing or clipped {label} at {:?}: {:?}", self.size, self.labels()))
    }

    pub fn whole(&self, label: &str) {
        self.rect(label);
        let (_, rect, _, lines) = self.text.iter().find(|t| t.0.contains(label)).unwrap();
        assert_eq!(*lines, 1, "split {label} at {:?} {rect:?}", self.size);
    }

    pub fn click(&mut self, label: &str, draw: impl FnMut(&mut Ui)) {
        self.click_at(self.rect(label).center(), draw);
    }

    pub fn click_at(&mut self, pos: Pos2, mut draw: impl FnMut(&mut Ui)) {
        let button = |pressed| Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        self.frame(vec![Event::PointerMoved(pos), button(true)], &mut draw);
        self.frame(vec![button(false)], &mut draw);
        self.settle(draw);
    }

    pub fn key(&mut self, key: Key, mut draw: impl FnMut(&mut Ui)) {
        for pressed in [true, false] {
            self.frame(vec![Event::Key { key, pressed, repeat: false, physical_key: None, modifiers: Default::default() }], &mut draw);
        }
        self.settle(draw);
    }

    pub fn scroll(&mut self, x: f32, y: f32, dy: f32, mut draw: impl FnMut(&mut Ui)) {
        self.frame(vec![Event::PointerMoved(pos2(x, y)), Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point, delta: vec2(0.0, dy), phase: egui::TouchPhase::Move,
            modifiers: Default::default(),
        }], &mut draw);
        self.settle(draw);
    }
}
