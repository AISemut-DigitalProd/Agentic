use std::fs;
use std::path::{Path, PathBuf};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;

use crate::openui::esc;

pub const MAX_IMAGE_BYTES: u64 = 12 * 1024 * 1024;
const TEMPLATE: &str = include_str!("../../assets/paperbanana/gallery.html");
const NO_IMAGES: &str = "no PNG images to display.";

pub fn wrap_png_gallery_html(
    title: &str,
    caption: &str,
    png_paths: &[PathBuf],
) -> Result<String, String> {
    if png_paths.is_empty() {
        return Err(NO_IMAGES.into());
    }
    let caption = esc(caption);
    let mut figures = String::new();
    for (index, path) in png_paths.iter().enumerate() {
        let encoded = STANDARD.encode(read_png_capped(path)?);
        let number = index + 1;
        figures.push_str(&format!(
            "<figure class=\"item\">\n<div class=\"frame\"><img class=\"fig\" src=\"data:image/png;base64,{encoded}\" alt=\"PaperBanana figure {number}\"></div>\n<figcaption><b>Figure {number}.</b> {caption}</figcaption>\n<div class=\"actions\"><button class=\"dl\" type=\"button\" data-idx=\"{index}\">Download PNG</button></div>\n</figure>\n"
        ));
    }
    Ok(TEMPLATE
        .replace("{{FIGURES}}", &figures)
        .replace("{{TITLE}}", &esc(title)))
}

fn read_png_capped(path: &Path) -> Result<Vec<u8>, String> {
    let size = fs::metadata(path)
        .map_err(|error| format!("Failed to stat {}: {error}", path.display()))?
        .len();
    if size > MAX_IMAGE_BYTES {
        return Err(format!(
            "{} is larger than 12 MiB; reduce the figure size.",
            path.display()
        ));
    }
    fs::read(path).map_err(|error| format!("Failed to read {}: {error}", path.display()))
}
