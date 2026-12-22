use super::ports::OcrBox;
use super::types::VisualMap;
use crate::marks::{Mark, MarkSnapshot, format_mark_line};

const TEXT_ROLE: &str = "text";
const MAP_HEADER: &str =
    "Visual map of page {page} (numbered text blocks with their pixel centers, top to bottom):";

pub fn build_visual_map(page: usize, boxes: &[OcrBox]) -> VisualMap {
    let mut ordered: Vec<&OcrBox> = boxes.iter().filter(|b| !b.text.trim().is_empty()).collect();
    ordered.sort_by_key(|b| (b.top, b.left));
    let marks: Vec<Mark> = ordered
        .iter()
        .enumerate()
        .map(|(index, ocr)| Mark {
            number: u32::try_from(index + 1).unwrap_or(u32::MAX),
            role: TEXT_ROLE.to_string(),
            label: ocr.text.clone(),
            x: (ocr.left + ocr.right) / 2,
            y: (ocr.top + ocr.bottom) / 2,
            disabled: false,
        })
        .collect();
    let header = MAP_HEADER.replace("{page}", &page.to_string());
    let lines: Vec<String> = marks.iter().map(format_mark_line).collect();
    let rendering = format!("{header}\n{}", lines.join("\n"));
    VisualMap {
        page,
        snapshot: MarkSnapshot {
            id: page as u64,
            marks,
        },
        rendering,
    }
}
