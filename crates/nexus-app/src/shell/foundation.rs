//! Scoped R12 roles. Other workspaces and gameplay overlays keep their palettes.
use super::*;

const fn rgb(n: u32) -> Color32 {
    Color32::from_rgb((n >> 16) as u8, (n >> 8) as u8, n as u8)
}

#[derive(Clone, Copy)]
#[allow(dead_code)] // Instrument roles are available without changing their renderers.
pub(crate) struct Colors {
    pub bg: Color32,
    pub side: Color32,
    pub panel: Color32,
    pub secondary: Color32,
    pub border: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub dim: Color32,
    pub accent: Color32,
    pub orange: Color32,
    pub green: Color32,
    pub blue: Color32,
    pub warn: Color32,
    pub red: Color32,
    pub nav: Color32,
    pub selected: Color32,
    pub active: Color32,
    pub pinned: Color32,
    pub hover: Color32,
    pub focus: Color32,
    pub control: Color32,
    pub tool_hover: Color32,
    pub divider: Color32,
    pub dialog: Color32,
    pub rule: Color32,
    pub field: Color32,
    pub outline: Color32,
    pub action: Color32,
    pub result_hover: Color32,
    pub contrast: bool,
}
impl Colors {
    pub fn new(theme: egui::Theme, accent: Accent, contrast: bool) -> Self {
        let (ink, tint) = accent.colors(theme);
        if theme == egui::Theme::Light {
            return Self {
                bg: pal::window(),
                side: pal::sidebar(),
                panel: pal::card(),
                secondary: pal::card_hi(),
                border: pal::separator(),
                text: pal::text(),
                muted: pal::dim(),
                dim: pal::dim(),
                accent: ink,
                orange: Accent::Orange.colors(theme).0,
                green: pal::good(),
                blue: pal::blue(),
                warn: pal::warn(),
                red: pal::bad(),
                nav: pal::text(),
                selected: tint,
                active: ink,
                pinned: ink,
                hover: pal::control(),
                focus: pal::focus(),
                control: pal::separator(),
                tool_hover: pal::control(),
                divider: pal::separator(),
                dialog: pal::card(),
                rule: pal::separator(),
                field: pal::field(),
                outline: pal::dim(),
                action: pal::control(),
                result_hover: pal::card_hi(),
                contrast,
            };
        }
        let default = accent == Accent::Orange;
        Self {
            bg: rgb(0x0b0e12),
            side: rgb(0x10141a),
            panel: rgb(0x151a20),
            secondary: rgb(0x1b222a),
            border: rgb(if contrast { 0x465360 } else { 0x2b333d }),
            text: rgb(0xe3e8ed),
            muted: rgb(if contrast { 0xc2cdd8 } else { 0xa1aebc }),
            dim: rgb(if contrast { 0xc2cdd8 } else { 0x94a3b4 }),
            accent: if default { rgb(0xffab5a) } else { ink },
            orange: rgb(0xe58b36),
            green: rgb(if contrast { 0x9be6c3 } else { 0x7ed5ae }),
            blue: rgb(0x90bfea),
            warn: rgb(if contrast { 0xffdb9e } else { 0xf5c477 }),
            red: rgb(0xf18f89),
            nav: rgb(0xaeb9c7),
            selected: if default { rgb(0x30251c) } else { tint },
            active: if default { rgb(0xffc08a) } else { ink },
            pinned: if default { rgb(0xe2c39f) } else { ink },
            hover: rgb(0x242c34),
            focus: rgb(0xffd39d),
            control: rgb(if contrast { 0x647383 } else { 0x35414d }),
            tool_hover: rgb(0x222c36),
            divider: rgb(0x303a46),
            dialog: rgb(0x151b22),
            rule: rgb(0x303943),
            field: rgb(0x10151b),
            outline: rgb(0x526170),
            action: rgb(0x29333e),
            result_hover: rgb(0x1b242e),
            contrast,
        }
    }
}

#[allow(dead_code)]
pub(crate) mod roles {
    use super::*;
    pub fn body() -> FontId {
        FontId::proportional(13.)
    }
    pub fn heading(label: &str) -> RichText {
        RichText::new(label.to_uppercase()).font(bold(11.))
    }
    pub fn primary() -> FontId {
        display(18.)
    }
    pub fn small() -> FontId {
        FontId::proportional(11.)
    }
    pub fn tiny() -> FontId {
        FontId::proportional(10.)
    }
    pub fn eyebrow() -> FontId {
        bold(9.)
    }
    pub fn gap(short: bool) -> f32 {
        if short { 6. } else { 8. }
    }
    pub fn panel(c: Colors) -> Frame {
        Frame::new()
            .corner_radius(6)
            .fill(c.panel)
            .stroke(Stroke::new(1., c.border))
    }
}
