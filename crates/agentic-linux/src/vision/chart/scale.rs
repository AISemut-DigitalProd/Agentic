use super::axes::Axes;
use crate::ocr::OcrLine;

const MIN_TICKS: usize = 2;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scale {
    origin_y: f64,
    origin_value: f64,
    value_per_pixel: f64,
}

impl Scale {
    pub fn value_at(&self, y: f64) -> f64 {
        self.origin_value + (self.origin_y - y) * self.value_per_pixel
    }
}

fn tick_value(text: &str) -> Option<f64> {
    text.trim()
        .trim_end_matches('%')
        .replace(',', "")
        .parse()
        .ok()
}

pub fn fit_scale(lines: &[OcrLine], axes: &Axes) -> Option<Scale> {
    let mut ticks: Vec<(f64, f64)> = lines
        .iter()
        .filter(|line| line.right <= axes.vertical_x as i32)
        .filter_map(|line| Some((f64::from(line.center().1), tick_value(&line.text)?)))
        .collect();
    if ticks.len() < MIN_TICKS {
        return None;
    }
    ticks.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (top_y, top_value) = ticks[0];
    let (low_y, low_value) = ticks[ticks.len() - 1];
    if (low_y - top_y).abs() < f64::EPSILON {
        return None;
    }
    Some(Scale {
        origin_y: low_y,
        origin_value: low_value,
        value_per_pixel: (top_value - low_value) / (low_y - top_y),
    })
}
