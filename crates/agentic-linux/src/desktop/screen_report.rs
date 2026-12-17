use crate::ocr::{OcrLine, format_lines};

use super::session::ScreenArea;

pub const SCREEN_TEXT_CHARS: usize = 6000;
pub const EMPTY_SCREEN_TEXT: &str =
    "(kosong — pastikan izin Screenshot untuk AISemut_Agentic di GNOME)";
const FRONTMOST_HIDDEN: &str = "unknown (GNOME hides the window list)";

#[derive(Debug, Clone, PartialEq)]
pub struct ScreenView {
    pub image_size: (u32, u32),
    pub area: Option<ScreenArea>,
    pub cursor: Option<(f64, f64)>,
}

pub fn screen_report(view: &ScreenView, lines: &[OcrLine]) -> String {
    let (width, height) = match view.area {
        Some(area) => (area.width as u32, area.height as u32),
        None => view.image_size,
    };
    let (cursor_x, cursor_y) = view.cursor.unwrap_or_default();
    let visible = in_area(lines, view.area);
    let text = format_lines(&visible, SCREEN_TEXT_CHARS);
    let body = if text.trim().is_empty() {
        EMPTY_SCREEN_TEXT
    } else {
        &text
    };
    format!(
        "SCREEN {width}x{height} · frontmost: {FRONTMOST_HIDDEN} · cursor: ({cursor_x:.0},{cursor_y:.0})\nOCR:\n{body}"
    )
}

fn in_area(lines: &[OcrLine], area: Option<ScreenArea>) -> Vec<OcrLine> {
    let Some(area) = area else {
        return lines.to_vec();
    };
    lines
        .iter()
        .filter(|line| {
            let (x, y) = line.center();
            (area.x..area.x + area.width).contains(&x)
                && (area.y..area.y + area.height).contains(&y)
        })
        .map(|line| OcrLine {
            text: line.text.clone(),
            left: line.left - area.x,
            top: line.top - area.y,
            right: line.right - area.x,
            bottom: line.bottom - area.y,
        })
        .collect()
}
