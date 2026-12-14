//! R12 outline paths from the approved reference (blob 7e32be61).
//! Rasterize each mask once per physical size, then tint in the egui painter.
use super::*;

pub(crate) fn paint(ui: &Ui, name: &'static str, center: egui::Pos2, size: f32, color: Color32) {
    let pixels = (size * ui.ctx().pixels_per_point()).round() as u32;
    let id = egui::Id::new(("shell-icon", name, pixels));
    let texture = ui.ctx().data(|d| d.get_temp::<egui::TextureHandle>(id)).unwrap_or_else(|| {
        let paths = match name {
            "home" => r#"<path d="M3 11 12 3l9 8v9H3z"/><path d="M9 20v-6h6v6"/>"#,
            "chat" => r#"<path d="M21 4H3v14h5l4 4 4-4h5Z"/>"#,
            "target" => r#"<circle cx="12" cy="12" r="9"/><circle cx="12" cy="12" r="5"/><circle cx="12" cy="12" r="1"/>"#,
            "route" => r#"<circle cx="5" cy="18" r="2"/><circle cx="19" cy="6" r="2"/><path d="M7 18h5a4 4 0 0 0 0-8h-1a3 3 0 0 1 0-6h5"/>"#,
            "globe" => r#"<circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3a15 15 0 0 1 0 18 15 15 0 0 1 0-18Z"/>"#,
            "bio" => r#"<path d="M4 20c9-1 17-9 16-16C9 3 3 9 4 20Z"/><path d="M4 20 15 9M9 15v-5m4 1h5"/>"#,
            "map" => r#"<path d="M20 10c0 5-8 11-8 11S4 15 4 10a8 8 0 1 1 16 0Z"/><circle cx="12" cy="10" r="2.5"/>"#,
            "swap" => r#"<path d="M4 7h16l-4-4m4 4-4 4M20 17H4l4-4m-4 4 4 4"/>"#,
            "pick" => r#"<path d="m5 20 13-13M4 6c6-4 12-3 16 4M9 3l-5 8"/>"#,
            "flag" => r#"<path d="M5 22V3h14l-3 5 3 5H5"/>"#,
            "shield" => r#"<path d="m12 3 8 3v6c0 5-8 9-8 9s-8-4-8-9V6Z"/>"#,
            "ship" => r#"<path d="m12 2 9 18-9-4-9 4 9-18Z"/><path d="M12 7v9"/>"#,
            "layers" => r#"<path d="m12 3 10 6-10 6L2 9Z"/><path d="m2 13 10 6 10-6M2 17l10 6 10-6"/>"#,
            "book" => r#"<path d="M4 4h6a3 3 0 0 1 3 3v14a4 4 0 0 0-3-2H4zM20 4h-4a3 3 0 0 0-3 3"/><path d="M20 4v15h-4a4 4 0 0 0-3 2"/>"#,
            "chart" => r#"<path d="M3 3v18h18M7 16l4-5 4 3 6-8"/>"#,
            "grid" => r#"<rect x="3" y="3" width="7" height="7" rx="1"/><rect x="14" y="3" width="7" height="7" rx="1"/><rect x="3" y="14" width="7" height="7" rx="1"/><rect x="14" y="14" width="7" height="7" rx="1"/>"#,
            "eye" => r#"<path d="M2 12s4-7 10-7 10 7 10 7-4 7-10 7S2 12 2 12Z"/><circle cx="12" cy="12" r="3"/>"#,
            "net" => r#"<circle cx="12" cy="12" r="2"/><path d="M7 7a7 7 0 0 0 0 10M17 7a7 7 0 0 1 0 10M4 4a11 11 0 0 0 0 16M20 4a11 11 0 0 1 0 16"/>"#,
            "info" => r#"<circle cx="12" cy="12" r="9"/><path d="M12 11v6m0-10h.01"/>"#,
            "search" => r#"<circle cx="10.5" cy="10.5" r="6.5"/><path d="m16 16 5 5"/>"#,
            "rail" => r#"<rect x="3" y="4" width="18" height="16" rx="2"/><path d="M9 4v16m7-11-3 3 3 3"/>"#,
            "x" => r#"<path d="m6 6 12 12M18 6 6 18"/>"#,
            "expand" => r#"<path d="M14 4h6v6M20 4l-7 7M10 20H4v-6m0 6 7-7"/>"#,
            "power" => r##"<path d="m12 2 3 6 7 1-5 5 1 7-6-3-6 3 1-7-5-5 7-1z"/>"##,
            "engineering" => r##"<path d="m14 6 4-4 4 4-4 4-4-1-8 11-4-4L13 8z"/>"##,
            "odyssey" => r##"<circle cx="12" cy="4" r="2"/><path d="m9 8 3 2 3-2 3 5m-6-3-2 6-4 5m4-5 5 1 2 4"/>"##,
            "fleetcarrier" => r##"<rect x="3" y="8" width="18" height="8" rx="2"/><path d="M7 5v14m10-14v14M3 12h18"/>"##,
            "settings2" => r##"<path d="M4 6h16M4 12h16M4 18h16"/><circle cx="9" cy="6" r="2" fill="#10141a"/><circle cx="15" cy="12" r="2" fill="#10141a"/><circle cx="8" cy="18" r="2" fill="#10141a"/>"##,
            "user" => r##"<circle cx="12" cy="8" r="3.5"/><path d="M4 21v-2a8 8 0 0 1 16 0v2"/>"##,
            "wallet" => r##"<rect x="3" y="5" width="18" height="15" rx="2"/><path d="M3 8h15M21 11h-6v5h6"/><path d="M17 13.5h.01"/>"##,
            "clock" => r##"<circle cx="12" cy="12" r="9"/><path d="M12 7v5l4 2"/>"##,
            "down" => r##"<path d="m6 9 6 6 6-6"/>"##,
            _ => unreachable!("static shell icon"),
        };
        let svg = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="{pixels}" height="{pixels}" viewBox="0 0 24 24" fill="none" stroke="white" stroke-width="1.65" stroke-linecap="round" stroke-linejoin="round">{paths}</svg>"#);
        let image = egui_extras::image::load_svg_bytes(svg.as_bytes(), &Default::default()).expect("embedded R12 icon");
        let handle = ui.ctx().load_texture(name, image, egui::TextureOptions::LINEAR);
        ui.ctx().data_mut(|d| d.insert_temp(id, handle.clone()));
        handle
    });
    // Align the raster mask with device pixels to avoid a second blur at fractional DPI.
    let scale = ui.ctx().pixels_per_point();
    let origin = (center.to_vec2() * scale - Vec2::splat(pixels as f32 / 2.)).round() / scale;
    ui.painter().image(
        texture.id(),
        Rect::from_min_size(origin.to_pos2(), Vec2::splat(pixels as f32 / scale)),
        Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1., 1.)),
        color,
    );
}
