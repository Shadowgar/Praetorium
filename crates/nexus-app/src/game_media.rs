//! Optional, separately distributed, authenticated Elite Dangerous artwork.

use egui::{ColorImage, Context, TextureHandle, TextureOptions};
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Subject {
    Ship,
    BodyClass,
    StationClass,
}

struct Asset {
    subject: Subject,
    journal_key: &'static str,
    filename: &'static str,
    sha256: &'static str,
}

// See assets/game-media/README.md for identity, source, and separate reuse terms.
const ASSETS: &[Asset] = &[
    Asset {
        subject: Subject::Ship,
        journal_key: "explorer_nx",
        filename: "explorer_nx.png",
        sha256: "844d992fdc9e81dee031a1165977c409e250829b699912e3b726e09881b4fcd8",
    },
    Asset {
        subject: Subject::Ship,
        journal_key: "krait_light",
        filename: "krait_light.png",
        sha256: "ae549fa6fc038b9308ba7a355dbb7298b0f81149a8dab0ec400751590ede3359",
    },
];

pub const ATTRIBUTION: &str = "Image: Frontier Developments plc";

pub struct Catalogue {
    images: Vec<(&'static Asset, TextureHandle)>,
}

impl Catalogue {
    pub fn load(ctx: &Context) -> Self {
        let mut roots = Vec::new();
        if let Ok(exe) = std::env::current_exe()
            && let Some(parent) = exe.parent()
        {
            roots.push(parent.join("game-media"));
        }
        if cfg!(debug_assertions) {
            roots.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/game-media"));
        }
        let images = ASSETS.iter().filter_map(|asset| {
            let rgba = roots.iter().find_map(|root| {
                let bytes = std::fs::read(root.join(asset.filename)).ok()?;
                if nexus_update::sha256_hex(&bytes) != asset.sha256 {
                    return None;
                }
                Some(image::load_from_memory_with_format(&bytes, image::ImageFormat::Png).ok()?.into_rgba8())
            })?;
            let size = [rgba.width() as usize, rgba.height() as usize];
            let image = ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
            Some((asset, ctx.load_texture(asset.filename, image, TextureOptions::LINEAR)))
        }).collect();
        Self { images }
    }

    pub fn image(&self, subject: Subject, journal_key: &str) -> Option<&TextureHandle> {
        self.images.iter()
            .find(|(asset, _)| asset.subject == subject && asset.journal_key.eq_ignore_ascii_case(journal_key))
            .map(|(_, texture)| texture)
    }
}
