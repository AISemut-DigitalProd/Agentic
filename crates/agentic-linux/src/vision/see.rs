use std::path::Path;

use super::chart::describe_chart;
use super::pixels::decode_png;
use super::scene::describe_scene;
use crate::desktop::SCREEN_TEXT_CHARS;
use crate::ocr::{OcrLine, format_lines, recognize, scale_lines};

pub const NOT_PNG: &str = "(visual map needs a PNG image; only OCR text is available)";

pub fn see_image(path: &Path, factor: f64) -> Result<String, String> {
    let lines = recognize(path);
    let found: &[OcrLine] = lines.as_deref().unwrap_or_default();
    let map = std::fs::read(path)
        .map_err(|error| error.to_string())
        .and_then(|bytes| decode_png(&bytes))
        .map(|pixels| {
            let scene = describe_scene(&pixels, found, factor);
            match describe_chart(&pixels, found) {
                Some(chart) => format!("{scene}\n\n{chart}"),
                None => scene,
            }
        });
    let text = lines
        .as_ref()
        .map(|lines| format_lines(&scale_lines(lines, factor), SCREEN_TEXT_CHARS));
    match (text, map) {
        (Ok(text), Ok(map)) => Ok(format!("{text}\n\n{map}")),
        (Ok(text), Err(_)) => Ok(format!("{text}\n\n{NOT_PNG}")),
        (Err(error), Ok(map)) => Ok(format!("(OCR failed: {error})\n\n{map}")),
        (Err(error), Err(_)) => Err(error.clone()),
    }
}
