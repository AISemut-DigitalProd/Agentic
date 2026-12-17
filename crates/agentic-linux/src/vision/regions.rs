use super::samples::Samples;
use super::shape::shape_name;

const MIN_REGION_SAMPLES: usize = 12;
const BACKGROUND_DIVISOR: usize = 3;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Region {
    pub color: String,
    pub shape: &'static str,
    pub left: u32,
    pub top: u32,
    pub right: u32,
    pub bottom: u32,
    pub center: (u32, u32),
    pub samples: usize,
}

impl Region {
    pub fn contains(&self, (x, y): (i32, i32)) -> bool {
        let inside = |value: i32, low: u32, high: u32| value >= low as i32 && value < high as i32;
        inside(x, self.left, self.right) && inside(y, self.top, self.bottom)
    }
}

pub fn find_regions(samples: &Samples) -> Vec<Region> {
    let total = samples.columns * samples.rows;
    let mut visited = vec![false; total];
    let mut regions = Vec::new();
    for start in 0..total {
        if visited[start] {
            continue;
        }
        let cells = flood(samples, start, &mut visited);
        if cells.len() >= MIN_REGION_SAMPLES && cells.len() * BACKGROUND_DIVISOR < total {
            regions.push(region_from(samples, samples.labels[start], &cells));
        }
    }
    regions
}

fn flood(samples: &Samples, start: usize, visited: &mut [bool]) -> Vec<(usize, usize)> {
    let label = samples.labels[start];
    let mut stack = vec![start];
    let mut cells = Vec::new();
    visited[start] = true;
    while let Some(index) = stack.pop() {
        let (column, row) = (index % samples.columns, index / samples.columns);
        cells.push((column, row));
        for (next_column, next_row) in neighbours(column, row, samples) {
            let next = next_row * samples.columns + next_column;
            if !visited[next] && samples.labels[next] == label {
                visited[next] = true;
                stack.push(next);
            }
        }
    }
    cells
}

fn neighbours(column: usize, row: usize, samples: &Samples) -> Vec<(usize, usize)> {
    let mut out = Vec::with_capacity(4);
    if column > 0 {
        out.push((column - 1, row));
    }
    if row > 0 {
        out.push((column, row - 1));
    }
    if column + 1 < samples.columns {
        out.push((column + 1, row));
    }
    if row + 1 < samples.rows {
        out.push((column, row + 1));
    }
    out
}

fn region_from(samples: &Samples, label: usize, cells: &[(usize, usize)]) -> Region {
    let min_column = cells.iter().map(|cell| cell.0).min().unwrap_or_default();
    let max_column = cells.iter().map(|cell| cell.0).max().unwrap_or_default();
    let min_row = cells.iter().map(|cell| cell.1).min().unwrap_or_default();
    let max_row = cells.iter().map(|cell| cell.1).max().unwrap_or_default();
    let width = max_column - min_column + 1;
    let height = max_row - min_row + 1;
    let fill = row_span_area(cells, min_row, height) as f32 / (width * height) as f32;
    let count = cells.len();
    let mean = |pick: fn(&(usize, usize)) -> usize| cells.iter().map(pick).sum::<usize>() / count;
    let step = samples.step;
    let to_pixel = |cell: usize| cell as u32 * step + step / 2;
    Region {
        color: samples.name(label).to_string(),
        shape: shape_name(width as f32, height as f32, fill),
        left: min_column as u32 * step,
        top: min_row as u32 * step,
        right: (max_column as u32 + 1) * step,
        bottom: (max_row as u32 + 1) * step,
        center: (to_pixel(mean(|cell| cell.0)), to_pixel(mean(|cell| cell.1))),
        samples: count,
    }
}

fn row_span_area(cells: &[(usize, usize)], min_row: usize, height: usize) -> usize {
    let mut spans = vec![(usize::MAX, 0); height];
    for &(column, row) in cells {
        let span = &mut spans[row - min_row];
        span.0 = span.0.min(column);
        span.1 = span.1.max(column);
    }
    spans
        .iter()
        .filter(|span| span.0 != usize::MAX)
        .map(|span| span.1 - span.0 + 1)
        .sum()
}
