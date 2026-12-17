use super::samples::Samples;

pub const GRID_COLUMNS: usize = 8;
pub const GRID_ROWS: usize = 6;

pub fn layout_rows(samples: &Samples) -> Vec<String> {
    (0..GRID_ROWS)
        .map(|row| {
            let cells: Vec<&str> = (0..GRID_COLUMNS)
                .map(|column| dominant(samples, column, row))
                .collect();
            format!("row {}: {}", row + 1, run_length(&cells))
        })
        .collect()
}

fn dominant(samples: &Samples, column: usize, row: usize) -> &str {
    let columns = span(samples.columns, column, GRID_COLUMNS);
    let rows = span(samples.rows, row, GRID_ROWS);
    let mut counts = vec![0usize; samples.names.len()];
    for sample_row in rows {
        for sample_column in columns.clone() {
            counts[samples.label(sample_column, sample_row)] += 1;
        }
    }
    let best = (0..counts.len())
        .max_by_key(|label| counts[*label])
        .unwrap_or_default();
    samples.name(best)
}

fn span(length: usize, index: usize, parts: usize) -> std::ops::Range<usize> {
    let start = index * length / parts;
    let end = ((index + 1) * length / parts).max(start + 1).min(length);
    start.min(length.saturating_sub(1))..end
}

fn run_length(cells: &[&str]) -> String {
    let mut runs: Vec<(&str, usize)> = Vec::new();
    for cell in cells {
        match runs.last_mut() {
            Some((name, count)) if name == cell => *count += 1,
            _ => runs.push((cell, 1)),
        }
    }
    runs.iter()
        .map(|(name, count)| match count {
            1 => name.to_string(),
            _ => format!("{name} x{count}"),
        })
        .collect::<Vec<_>>()
        .join(", ")
}
