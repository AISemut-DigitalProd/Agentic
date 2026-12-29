use std::path::{Path, PathBuf};

use super::ports::{OcrBox, ScannedPdfPorts};
use super::types::VisualMap;
use super::visual_map::build_visual_map;

pub const MIN_PDF_TEXT_CHARS: usize = 20;
const PAGE_JOIN: &str = "\n\n";
const LINE_JOIN: &str = "\n";
const NO_PAGES_ERROR: &str = "the PDF has no text layer and rendering produced no pages to OCR";
const NO_TEXT_ERROR: &str = "the PDF has no text layer and OCR found no text";
const NO_OCR_ERROR: &str =
    "the PDF has no text layer and no OCR is available; install tesseract and a PDF rasterizer";

pub fn has_enough_text(text: &str) -> bool {
    text.chars().filter(|c| !c.is_whitespace()).count() >= MIN_PDF_TEXT_CHARS
}

pub fn missing_ocr_error() -> String {
    NO_OCR_ERROR.to_string()
}

fn page_text(boxes: &[OcrBox]) -> String {
    let mut ordered: Vec<&OcrBox> = boxes.iter().collect();
    ordered.sort_by_key(|b| (b.top, b.left));
    let lines: Vec<&str> = ordered.iter().map(|b| b.text.trim()).collect();
    lines.join(LINE_JOIN)
}

pub fn ocr_pdf(pdf: &Path, ports: &ScannedPdfPorts) -> Result<(String, Vec<VisualMap>), String> {
    let pages = ports.rasterizer.render_pages(pdf)?;
    let outcome = ocr_pages(&pages, ports);
    ports.rasterizer.release_pages(&pages);
    outcome
}

fn ocr_pages(
    pages: &[PathBuf],
    ports: &ScannedPdfPorts,
) -> Result<(String, Vec<VisualMap>), String> {
    if pages.is_empty() {
        return Err(NO_PAGES_ERROR.to_string());
    }
    let mut texts = Vec::new();
    let mut maps = Vec::new();
    for (index, image) in pages.iter().enumerate() {
        let boxes = ports.ocr.recognize(image)?;
        texts.push(page_text(&boxes));
        maps.push(build_visual_map(index + 1, &boxes));
    }
    let text = texts.join(PAGE_JOIN);
    if !has_enough_text(&text) && text.trim().is_empty() {
        return Err(NO_TEXT_ERROR.to_string());
    }
    Ok((text, maps))
}
