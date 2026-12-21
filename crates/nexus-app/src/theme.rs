//! Native workspace appearance, typography and egui styles.

use egui::{Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Shadow, Stroke, TextStyle};
use std::sync::Arc;

pub mod pal {
    use egui::Color32;

    // Fixed colors for the separately drawn gameplay overlay.
    pub const TEXT: Color32 = Color32::from_rgb(245, 245, 247);
    pub const DIM: Color32 = Color32::from_rgb(152, 152, 157);

    // Accent: Apple's system orange, close to Elite's HUD orange.
    pub const ACCENT: Color32 = Color32::from_rgb(255, 159, 10);

    // Apple system colours (dark appearance).
    pub const BLUE: Color32 = Color32::from_rgb(10, 132, 255);
    pub const CYAN: Color32 = Color32::from_rgb(100, 210, 255);
    pub const MINT: Color32 = Color32::from_rgb(102, 212, 207);
    pub const GOOD: Color32 = Color32::from_rgb(48, 209, 88);
    pub const WARN: Color32 = Color32::from_rgb(255, 214, 10);
    pub const BAD: Color32 = Color32::from_rgb(255, 69, 58);
    pub const GOLD: Color32 = Color32::from_rgb(255, 204, 0);
    /// Apple's indigo, in its lighter accessible tone: fleet carriers.
    pub const INDIGO: Color32 = Color32::from_rgb(125, 122, 255);

    // The overlay's island: pure black, white text, and opaque equivalents of Apple's translucent greys on black.
    pub const ISLAND: Color32 = Color32::BLACK;
    /// Secondary text on the island (62 % white).
    pub const ISLAND_DIM: Color32 = Color32::from_rgb(146, 146, 152);
    /// The hairline around the island, over whatever is behind it.
    pub const ISLAND_HAIR: Color32 = Color32::from_rgba_premultiplied(23, 23, 23, 23);
    /// A radar dial's face, its rings, and a progress ring's track.
    pub const ISLAND_DIAL: Color32 = Color32::from_rgb(28, 28, 30);
    pub const ISLAND_LINE: Color32 = Color32::from_rgb(58, 58, 60);
    pub const ISLAND_TRACK: Color32 = Color32::from_rgb(41, 41, 42);
    // Workspace roles use the palette of the current native draw. Cockpit painters retain their own colors.
    pub fn window() -> Color32 {
        super::color(Color32::from_rgb(11, 14, 18), Color32::from_rgb(249, 249, 250))
    }
    pub fn sidebar() -> Color32 {
        super::color(Color32::from_rgb(16, 20, 26), Color32::from_rgb(240, 240, 242))
    }
    pub fn card() -> Color32 {
        super::color(Color32::from_rgb(21, 26, 32), Color32::from_rgb(255, 255, 255))
    }
    pub fn card_hi() -> Color32 {
        super::color(Color32::from_rgb(27, 34, 42), Color32::from_rgb(229, 228, 233))
    }
    pub fn control() -> Color32 {
        super::color(Color32::from_rgb(34, 44, 54), Color32::from_rgb(227, 224, 232))
    }
    pub fn field() -> Color32 {
        super::color(Color32::from_rgb(16, 21, 27), Color32::from_rgb(247, 247, 249))
    }
    pub fn separator() -> Color32 {
        if super::current().contrast { return super::color(Color32::from_gray(152), Color32::from_gray(90)); }
        super::color(Color32::from_rgb(43, 51, 61), Color32::from_rgb(222, 222, 227))
    }
    pub fn text() -> Color32 {
        super::color(Color32::from_rgb(227, 232, 237), Color32::from_rgb(32, 32, 36))
    }
    pub fn dim() -> Color32 {
        if super::current().contrast { return text(); }
        super::color(Color32::from_rgb(161, 174, 188), Color32::from_rgb(68, 66, 75))
    }
    pub fn faint() -> Color32 {
        if super::current().contrast { return text(); }
        super::color(Color32::from_rgb(148, 163, 180), Color32::from_rgb(94, 91, 104))
    }
    pub fn on_accent() -> Color32 {
        super::color(Color32::from_rgb(16, 20, 26), Color32::from_rgb(255, 255, 255))
    }
    pub fn good() -> Color32 {
        super::color(Color32::from_rgb(126, 213, 174), Color32::from_rgb(49, 107, 54))
    }
    pub fn warn() -> Color32 {
        super::color(Color32::from_rgb(245, 196, 119), Color32::from_rgb(121, 82, 16))
    }
    pub fn bad() -> Color32 {
        super::color(Color32::from_rgb(241, 143, 137), Color32::from_rgb(157, 53, 47))
    }
    pub fn blue() -> Color32 {
        super::color(Color32::from_rgb(144, 191, 234), Color32::from_rgb(40, 87, 122))
    }
    pub fn cyan() -> Color32 {
        super::color(Color32::from_rgb(144, 191, 234), Color32::from_rgb(40, 87, 122))
    }
    pub fn gold() -> Color32 {
        super::color(Color32::from_rgb(230, 197, 121), Color32::from_rgb(117, 84, 22))
    }
    pub fn teal() -> Color32 {
        super::color(Color32::from_rgb(131, 213, 223), Color32::from_rgb(23, 98, 114))
    }
    pub fn mint() -> Color32 {
        super::color(Color32::from_rgb(166, 220, 192), Color32::from_rgb(23, 96, 68))
    }
    pub fn pink() -> Color32 {
        super::color(Color32::from_rgb(243, 169, 190), Color32::from_rgb(139, 53, 85))
    }
    pub fn purple() -> Color32 {
        super::color(Color32::from_rgb(198, 184, 255), Color32::from_rgb(91, 65, 156))
    }
    pub fn gray() -> Color32 {
        super::color(Color32::from_rgb(148, 163, 180), Color32::from_rgb(94, 91, 104))
    }
    pub fn indigo() -> Color32 {
        super::color(Color32::from_rgb(189, 183, 255), Color32::from_rgb(73, 57, 144))
    }

    pub fn border() -> Color32 { separator() }
    pub fn accent() -> Color32 { super::current().accent_colors().0 }
    pub fn accent_bg() -> Color32 { super::current().accent_colors().1 }
    pub fn accent_soft() -> Color32 { accent() }
    pub fn boundary() -> Color32 { super::color(Color32::from_rgb(82, 97, 112), Color32::from_rgb(121, 117, 128)) }
    pub fn focus() -> Color32 { super::color(Color32::from_rgb(255, 211, 157), Color32::from_rgb(52, 45, 66)) }

}


#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Accent {
    #[default]
    Orange,
    Neutral,
    Violet,
    Blue,
    Green,
    Gold,
    Rose,
}

impl Accent {
    pub const OPTIONS: [(Self, &str); 7] = [
        (Self::Orange, "Orange"), (Self::Neutral, "Neutral"), (Self::Violet, "Violet"),
        (Self::Blue, "Blue"), (Self::Green, "Green"), (Self::Gold, "Gold"), (Self::Rose, "Rose"),
    ];

    pub fn colors(self, theme: egui::Theme) -> (Color32, Color32) {
        let (dark, dark_tint, light, light_tint) = match self {
            Self::Orange => (Color32::from_rgb(255, 171, 90), Color32::from_rgb(48, 37, 28), Color32::from_rgb(166, 75, 0), Color32::from_rgb(255, 240, 224)),
            Self::Neutral => (Color32::from_rgb(221, 217, 227), Color32::from_rgb(45, 45, 50), Color32::from_rgb(81, 77, 88), Color32::from_rgb(238, 238, 240)),
            Self::Violet => (Color32::from_rgb(198, 184, 255), Color32::from_rgb(44, 40, 56), Color32::from_rgb(91, 65, 156), Color32::from_rgb(243, 239, 251)),
            Self::Blue => (Color32::from_rgb(175, 207, 255), Color32::from_rgb(36, 48, 65), Color32::from_rgb(35, 79, 145), Color32::from_rgb(237, 243, 252)),
            Self::Green => (Color32::from_rgb(166, 220, 192), Color32::from_rgb(36, 52, 45), Color32::from_rgb(23, 96, 68), Color32::from_rgb(234, 245, 239)),
            Self::Gold => (Color32::from_rgb(230, 197, 121), Color32::from_rgb(55, 47, 34), Color32::from_rgb(117, 84, 22), Color32::from_rgb(248, 242, 229)),
            Self::Rose => (Color32::from_rgb(243, 169, 190), Color32::from_rgb(56, 41, 50), Color32::from_rgb(139, 53, 85), Color32::from_rgb(249, 237, 242)),

        };
        match theme {
            egui::Theme::Dark => (dark, dark_tint),
            egui::Theme::Light => (light, light_tint),
        }
    }
}

/// Stored alongside the existing native window and route preferences.
#[derive(Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Appearance {
    pub theme: egui::ThemePreference,
    pub accent: Accent,
    pub collapsed: Option<bool>,
}

#[derive(Clone, Copy)]
struct Palette {
    contrast: bool,
    theme: egui::Theme,
    accent: Accent,
}

impl Palette {
    fn accent_colors(self) -> (Color32, Color32) {
        self.accent.colors(self.theme)
    }
}

thread_local! {
    static PALETTE: std::cell::Cell<Palette> = const {
        std::cell::Cell::new(Palette { contrast: false, theme: egui::Theme::Dark, accent: Accent::Orange })
    };
}

pub(crate) fn workspace_colors() -> crate::app::shell::foundation::Colors {
    let palette = current();
    crate::app::shell::foundation::Colors::new(palette.theme, palette.accent, palette.contrast)
}

fn current() -> Palette {
    PALETTE.get()
}

fn color(dark: Color32, light: Color32) -> Color32 {
    match current().theme {
        egui::Theme::Dark => dark,
        egui::Theme::Light => light,
    }
}

pub struct DrawPalette(Palette);

impl Drop for DrawPalette {
    fn drop(&mut self) {
        PALETTE.set(self.0);
    }
}

/// Custom native painters share the active egui style for the duration of this draw.
pub fn for_draw(theme: egui::Theme, accent: Accent) -> DrawPalette {
    DrawPalette(PALETTE.replace(Palette { theme, accent, contrast: false }))
}

pub fn apply(ctx: &egui::Context, appearance: Appearance) {
    ctx.set_theme(appearance.theme);
    for theme in [egui::Theme::Dark, egui::Theme::Light] {
        let _palette = for_draw(theme, appearance.accent);
        ctx.style_mut_of(theme, |style| workspace_style(style, theme));
    }
}

/// Semibold: headings, numbers, emphasis.
pub fn display_family() -> FontFamily {
    FontFamily::Name("semibold".into())
}

/// Semibold text of `size` (headings, figures, emphasis).
pub fn display(size: f32) -> FontId {
    FontId::new(size, display_family())
}

/// Bold text of `size` (large titles).
pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}

/// Medium text of `size` (the overlay's secondary lines).
pub fn medium(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("medium".into()))
}

/// Phosphor's filled icons at `size` (the overlay's glyphs; `egui_phosphor::fill` names them).
pub fn icon_fill(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(ICON_FILL.into()))
}

/// The font family of Phosphor's filled icons.
const ICON_FILL: &str = "phosphor-fill";

/// Type scale (points), after Apple's text styles, sized for reading at arm's length on a desktop
/// monitor. Nothing in the app is smaller than `CAPTION`.
pub mod size {
    pub const TITLE: f32 = 24.0;
    pub const TITLE3: f32 = 19.0;
    pub const HEADLINE: f32 = 15.5;
    pub const BODY: f32 = 14.0;
    pub const CALLOUT: f32 = 13.0;
    pub const FOOTNOTE: f32 = 13.0;
    pub const CAPTION: f32 = 12.0;
}

/// The first font file found among `names`, in the user's or the system's font folder.
fn find_font(names: &[&str]) -> Option<Vec<u8>> {
    let mut dirs = Vec::new();
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        dirs.push(std::path::PathBuf::from(local).join("Microsoft").join("Windows").join("Fonts"));
    }
    if let Some(w) = std::env::var_os("WINDIR") {
        dirs.push(std::path::PathBuf::from(w).join("Fonts"));
    }
    names.iter().find_map(|n| dirs.iter().find_map(|d| std::fs::read(d.join(n)).ok()))
}

/// Inter (SIL OFL 1.1, data/fonts/inter): the closest open match to Apple's SF Pro, compiled in so
/// every PC gets the same type.
const INTER_REGULAR: &[u8] = include_bytes!("../../../data/fonts/inter/Inter-Regular.ttf");
const INTER_MEDIUM: &[u8] = include_bytes!("../../../data/fonts/inter/Inter-Medium.ttf");
const INTER_SEMIBOLD: &[u8] = include_bytes!("../../../data/fonts/inter/Inter-SemiBold.ttf");
const INTER_BOLD: &[u8] = include_bytes!("../../../data/fonts/inter/Inter-Bold.ttf");
/// Monospace from the system (Cascadia Mono on Windows 11, Consolas everywhere).
const MONO: &[&str] = &["CascadiaMono.ttf", "consola.ttf"];

pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);

    fonts.font_data.insert("ui".into(), Arc::new(FontData::from_static(INTER_REGULAR)));
    if let Some(f) = fonts.families.get_mut(&FontFamily::Proportional) {
        // Inter first for text. Its private-use mappings were removed (tools/fonts), so icon code
        // points fall through to Phosphor.
        f.insert(0, "ui".into());
    }
    // Segoe UI as a fallback for glyphs Inter lacks, then emoji.
    if let Some(bytes) = find_font(&["segoeui.ttf"]) {
        fonts.font_data.insert("segoe".into(), Arc::new(FontData::from_owned(bytes)));
        if let Some(f) = fonts.families.get_mut(&FontFamily::Proportional) {
            f.push("segoe".into());
        }
    }
    if let Some(bytes) = find_font(&["seguiemj.ttf"]) {
        fonts.font_data.insert("emoji".into(), Arc::new(FontData::from_owned(bytes)));
        if let Some(f) = fonts.families.get_mut(&FontFamily::Proportional) {
            f.push("emoji".into());
        }
    }
    if let Some(bytes) = find_font(MONO) {
        fonts.font_data.insert("mono".into(), Arc::new(FontData::from_owned(bytes)));
        if let Some(f) = fonts.families.get_mut(&FontFamily::Monospace) {
            f.insert(0, "mono".into());
        }
    }
    // Each weight falls back to the regular stack (icons, emoji, missing glyphs).
    let proportional = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    for (family, bytes) in [("medium", INTER_MEDIUM), ("semibold", INTER_SEMIBOLD), ("bold", INTER_BOLD)] {
        fonts.font_data.insert(family.into(), Arc::new(FontData::from_static(bytes)));
        let mut stack = vec![family.to_string()];
        stack.extend(proportional.iter().cloned());
        fonts.families.insert(FontFamily::Name(family.into()), stack);
    }
    // The filled icons share the regular set's code points, so they get a family of their own instead of joining the
    // text's fallbacks (Inter first: it answers for letters, the icons fall through to Phosphor).
    egui_phosphor::add_font_bytes_as_family(&mut fonts, ICON_FILL, egui_phosphor::Variant::Fill.font_bytes());
    ctx.set_fonts(fonts);

    apply(ctx, Appearance::default());
}

fn workspace_style(style: &mut egui::Style, theme: egui::Theme) {
    style.text_styles = [
        (TextStyle::Heading, display(size::TITLE3)),
        (TextStyle::Body, FontId::proportional(size::BODY)),
        (TextStyle::Button, FontId::proportional(size::CALLOUT)),
        (TextStyle::Small, FontId::proportional(size::FOOTNOTE)),
        (TextStyle::Monospace, FontId::monospace(13.0)),
    ]
    .into();
    let sp = &mut style.spacing;
    sp.item_spacing = egui::vec2(8.0, 8.0);
    sp.button_padding = egui::vec2(10.0, 5.0);
    sp.interact_size = egui::vec2(40.0, 28.0);
    sp.window_margin = Margin::same(16);
    sp.menu_margin = Margin::same(6);
    sp.indent = 18.0;
    sp.icon_width = 16.0;
    sp.icon_width_inner = 10.0;
    sp.icon_spacing = 8.0;
    sp.combo_height = 340.0;
    sp.slider_width = 160.0;
    sp.slider_rail_height = 4.0;
    sp.text_edit_width = 240.0;
    sp.scroll = egui::style::ScrollStyle::floating();
    sp.scroll.bar_width = 7.0;
    sp.scroll.floating_allocated_width = 0.0;

    let v = &mut style.visuals;
    *v = match theme { egui::Theme::Dark => egui::Visuals::dark(), egui::Theme::Light => egui::Visuals::light() };
    v.panel_fill = pal::window();
    v.window_fill = pal::card();
    v.extreme_bg_color = pal::field();
    v.text_edit_bg_color = Some(pal::field());
    v.faint_bg_color = pal::sidebar();
    v.code_bg_color = pal::field();
    v.hyperlink_color = pal::accent();
    v.warn_fg_color = pal::warn();
    v.error_fg_color = pal::bad();
    v.window_corner_radius = CornerRadius::same(8);
    v.menu_corner_radius = CornerRadius::same(6);
    v.window_stroke = Stroke::new(1.0, pal::separator());
    v.window_shadow = Shadow { offset: [0, 14], blur: 44, spread: 0, color: Color32::from_black_alpha(140) };
    v.popup_shadow = Shadow { offset: [0, 10], blur: 30, spread: 0, color: Color32::from_black_alpha(130) };
    v.selection.bg_fill = pal::accent_bg();
    v.selection.stroke = Stroke::new(1.5, pal::accent());
    v.text_cursor.stroke = Stroke::new(2.0, pal::accent());
    v.override_text_color = None;
    v.striped = false;
    v.slider_trailing_fill = true;
    v.handle_shape = egui::style::HandleShape::Circle;
    v.collapsing_header_frame = false;
    v.indent_has_left_vline = false;
    v.interact_cursor = None;

    let w = &mut v.widgets;
    let r = CornerRadius::same(4);
    // Static surfaces: separators and frames use this stroke, labels this text colour.
    w.noninteractive.bg_fill = pal::card();
    w.noninteractive.weak_bg_fill = pal::card();
    w.noninteractive.bg_stroke = Stroke::new(1.0, pal::separator());
    w.noninteractive.fg_stroke = Stroke::new(1.0, pal::text());
    w.noninteractive.corner_radius = r;
    // Buttons, combo boxes, slider rails, checkboxes.
    w.inactive.bg_fill = pal::control();
    w.inactive.weak_bg_fill = pal::card_hi();
    w.inactive.bg_stroke = Stroke::new(1.0, pal::boundary());
    w.inactive.fg_stroke = Stroke::new(1.0, pal::text());
    w.inactive.corner_radius = r;
    w.inactive.expansion = 0.0;
    w.hovered.bg_fill = pal::control();
    w.hovered.weak_bg_fill = pal::card_hi();
    w.hovered.bg_stroke = Stroke::new(1.0, pal::boundary());
    w.hovered.fg_stroke = Stroke::new(1.0, pal::text());
    w.hovered.corner_radius = r;
    w.hovered.expansion = 0.0;
    w.active.bg_fill = pal::control();
    w.active.weak_bg_fill = pal::control();
    w.active.bg_stroke = Stroke::new(2.0, pal::focus());
    w.active.fg_stroke = Stroke::new(1.0, pal::text());
    w.active.corner_radius = r;
    w.active.expansion = 0.0;
    w.open.bg_fill = pal::card_hi();
    w.open.weak_bg_fill = pal::card_hi();
    w.open.bg_stroke = Stroke::NONE;
    w.open.fg_stroke = Stroke::new(1.0, pal::text());
    w.open.corner_radius = r;
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appearance_uses_system_theme_and_preserves_explicit_prefs() {
        let ctx = egui::Context::default();
        let defaults: Appearance = serde_json::from_str("{}").unwrap();
        assert_eq!(defaults.theme, egui::ThemePreference::System);
        assert_eq!(defaults.accent, Accent::Orange);
        assert_eq!(defaults.collapsed, None);
        apply(&ctx, defaults);
        for (theme, accent) in [
            (egui::Theme::Dark, Color32::from_rgb(255, 171, 90)),
            (egui::Theme::Light, Color32::from_rgb(166, 75, 0)),
        ] {
            let mut output = ctx.run_ui(egui::RawInput { system_theme: Some(theme), ..Default::default() }, |ui| {
                assert_eq!(ui.ctx().theme(), theme);
                assert_eq!(ui.visuals().hyperlink_color, accent);
            });
            output.textures_delta.clear();
        }
        let explicit = Appearance { theme: egui::ThemePreference::Dark, accent: Accent::Violet, collapsed: Some(true) };
        let stored = serde_json::to_string(&explicit).unwrap();
        let restored = serde_json::from_str::<Appearance>(&stored).unwrap();
        assert_eq!(restored.theme, explicit.theme);
        assert_eq!(restored.accent, explicit.accent);
        assert_eq!(restored.collapsed, explicit.collapsed);
        apply(&ctx, restored);
        let mut output = ctx.run_ui(egui::RawInput { system_theme: Some(egui::Theme::Light), ..Default::default() }, |ui| {
            assert_eq!(ui.ctx().theme(), egui::Theme::Dark);
            assert_eq!(ui.visuals().hyperlink_color, Accent::Violet.colors(egui::Theme::Dark).0);
        });
        output.textures_delta.clear();
    }
}

pub fn enhanced_contrast(enabled: bool) {
    PALETTE.set(Palette { contrast: enabled, ..current() });
}
