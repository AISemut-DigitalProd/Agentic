use super::axes::Axes;
use crate::vision::pixels::Pixels;

const FILL_DISTANCE: i32 = 150;
const MIN_BAR_WIDTH: u32 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bar {
    pub left: u32,
    pub right: u32,
    pub top: u32,
}

fn distance(a: [u8; 3], b: [u8; 3]) -> i32 {
    a.iter()
        .zip(b)
        .map(|(left, right)| (i32::from(*left) - i32::from(right)).abs())
        .sum()
}

fn is_fill(pixel: [u8; 3], background: [u8; 3]) -> bool {
    distance(pixel, background) > FILL_DISTANCE
}

fn column_top(pixels: &Pixels, x: u32, baseline_y: u32, background: [u8; 3]) -> Option<u32> {
    let start = baseline_y.checked_sub(1)?;
    if !is_fill(pixels.at(x, start), background) {
        return None;
    }
    let mut top = start;
    while top > 0 && is_fill(pixels.at(x, top - 1), background) {
        top -= 1;
    }
    Some(top)
}

fn wide_enough(bar: Bar) -> Option<Bar> {
    (bar.right - bar.left + 1 >= MIN_BAR_WIDTH).then_some(bar)
}

pub fn find_bars(pixels: &Pixels, axes: &Axes) -> Vec<Bar> {
    let background = pixels.at(0, 0);
    let mut bars = Vec::new();
    let mut open: Option<Bar> = None;
    for x in axes.vertical_x + 1..pixels.width {
        let top = column_top(pixels, x, axes.baseline_y, background);
        open = match (open, top) {
            (Some(bar), Some(top)) => Some(Bar {
                right: x,
                top: bar.top.min(top),
                ..bar
            }),
            (None, Some(top)) => Some(Bar {
                left: x,
                right: x,
                top,
            }),
            (Some(bar), None) => {
                bars.extend(wide_enough(bar));
                None
            }
            (None, None) => None,
        };
    }
    bars.extend(open.and_then(wide_enough));
    bars
}
