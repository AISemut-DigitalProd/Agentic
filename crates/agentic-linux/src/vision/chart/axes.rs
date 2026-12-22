use crate::vision::pixels::Pixels;

const DARK_LIMIT: u8 = 100;
const MIN_AXIS_PERCENT: usize = 40;
const PERCENT: usize = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Axes {
    pub vertical_x: u32,
    pub baseline_y: u32,
}

fn is_dark(pixel: [u8; 3]) -> bool {
    pixel.iter().all(|channel| *channel < DARK_LIMIT)
}

fn longest_run(length: u32, is_set: impl Fn(u32) -> bool) -> u32 {
    let (mut best, mut current) = (0, 0);
    for index in 0..length {
        current = if is_set(index) { current + 1 } else { 0 };
        best = best.max(current);
    }
    best
}

fn strongest_line(lines: u32, length: u32, is_set: impl Fn(u32, u32) -> bool) -> Option<u32> {
    let mut best: Option<(u32, u32)> = None;
    for line in 0..lines {
        let run = longest_run(length, |index| is_set(line, index));
        if run > best.map_or(0, |(_, best_run)| best_run) {
            best = Some((line, run));
        }
    }
    let (line, run) = best?;
    (run as usize * PERCENT >= length as usize * MIN_AXIS_PERCENT).then_some(line)
}

pub fn find_axes(pixels: &Pixels) -> Option<Axes> {
    let vertical_x = strongest_line(pixels.width, pixels.height, |x, y| is_dark(pixels.at(x, y)))?;
    let baseline_y = strongest_line(pixels.height, pixels.width, |y, x| is_dark(pixels.at(x, y)))?;
    Some(Axes {
        vertical_x,
        baseline_y,
    })
}
