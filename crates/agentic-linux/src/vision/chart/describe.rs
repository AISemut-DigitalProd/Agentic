use super::axes::{Axes, find_axes};
use super::bars::{Bar, find_bars};
use super::scale::{Scale, fit_scale};
use crate::ocr::OcrLine;
use crate::vision::pixels::Pixels;

pub const CHART_HEADER: &str = "Grafik batang, nilai perkiraan:";
pub const ESTIMATE_MARK: &str = "perkiraan";
const PERCENT: f64 = 100.0;
const ROUND_TOLERANCE: f64 = 0.05;
const EDGE_OFFSET: f64 = 0.5;

fn format_value(value: f64) -> String {
    if (value - value.round()).abs() < ROUND_TOLERANCE {
        return format!("{}", value.round());
    }
    format!("{value:.1}")
}

fn bar_label(bar: &Bar, index: usize, axes: &Axes, lines: &[OcrLine]) -> String {
    let center = ((bar.left + bar.right) / 2) as i32;
    lines
        .iter()
        .find(|line| {
            line.top >= axes.baseline_y as i32 && line.left <= center && center <= line.right
        })
        .map_or_else(|| format!("#{}", index + 1), |line| line.text.clone())
}

fn bar_height(bar: &Bar, axes: &Axes) -> f64 {
    f64::from(axes.baseline_y) - f64::from(bar.top) + EDGE_OFFSET
}

fn bar_value(bar: &Bar, scale: Option<&Scale>, tallest: f64, axes: &Axes) -> String {
    match scale {
        Some(scale) => {
            let edge = f64::from(bar.top) - EDGE_OFFSET;
            format!("~{} ({ESTIMATE_MARK})", format_value(scale.value_at(edge)))
        }
        None => format!(
            "~{:.0}% tertinggi ({ESTIMATE_MARK})",
            bar_height(bar, axes) / tallest * PERCENT
        ),
    }
}

pub fn describe_chart(pixels: &Pixels, lines: &[OcrLine]) -> Option<String> {
    let axes = find_axes(pixels)?;
    let bars = find_bars(pixels, &axes);
    if bars.is_empty() {
        return None;
    }
    let scale = fit_scale(lines, &axes);
    let tallest = bars
        .iter()
        .map(|bar| bar_height(bar, &axes))
        .fold(f64::MIN_POSITIVE, f64::max);
    let rows: Vec<String> = bars
        .iter()
        .enumerate()
        .map(|(index, bar)| {
            let label = bar_label(bar, index, &axes, lines);
            let value = bar_value(bar, scale.as_ref(), tallest, &axes);
            format!("{label}: {value}")
        })
        .collect();
    Some(format!("{CHART_HEADER}\n{}", rows.join("\n")))
}
