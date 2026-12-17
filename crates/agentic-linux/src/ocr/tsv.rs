use std::collections::BTreeMap;

const WORD_LEVEL: &str = "5";
const COLUMNS: usize = 12;
const GAP_FACTOR: i32 = 2;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OcrLine {
    pub text: String,
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl OcrLine {
    pub fn center(&self) -> (i32, i32) {
        ((self.left + self.right) / 2, (self.top + self.bottom) / 2)
    }
}

pub fn parse_tsv(tsv: &str) -> Vec<OcrLine> {
    let mut rows: BTreeMap<(u32, u32, u32, u32), Vec<OcrLine>> = BTreeMap::new();
    for row in tsv.lines().skip(1) {
        if let Some((key, word)) = parse_word(row) {
            rows.entry(key).or_default().push(word);
        }
    }
    let mut out: Vec<OcrLine> = rows.into_values().flat_map(split_on_gaps).collect();
    out.sort_by_key(|line| (line.top, line.left));
    out
}

fn parse_word(row: &str) -> Option<((u32, u32, u32, u32), OcrLine)> {
    let cells: Vec<&str> = row.split('\t').collect();
    if cells.len() < COLUMNS || cells[0] != WORD_LEVEL {
        return None;
    }
    let text = cells[11].trim();
    let confident = cells[10].parse::<f32>().is_ok_and(|conf| conf >= 0.0);
    if text.is_empty() || !confident {
        return None;
    }
    let number = |index: usize| cells[index].parse::<u32>().unwrap_or_default();
    let value = |index: usize| cells[index].parse::<i32>().unwrap_or_default();
    let (left, top) = (value(6), value(7));
    let word = OcrLine {
        text: text.to_string(),
        left,
        top,
        right: left + value(8),
        bottom: top + value(9),
    };
    Some(((number(1), number(2), number(3), number(4)), word))
}

fn split_on_gaps(mut words: Vec<OcrLine>) -> Vec<OcrLine> {
    words.sort_by_key(|word| word.left);
    let mut out: Vec<OcrLine> = Vec::new();
    for word in words {
        match out.last_mut() {
            Some(line) if word.left - line.right <= GAP_FACTOR * line_height(line, &word) => {
                line.text.push(' ');
                line.text.push_str(&word.text);
                line.top = line.top.min(word.top);
                line.right = line.right.max(word.right);
                line.bottom = line.bottom.max(word.bottom);
            }
            _ => out.push(word),
        }
    }
    out
}

fn line_height(line: &OcrLine, word: &OcrLine) -> i32 {
    (line.bottom - line.top).max(word.bottom - word.top).max(1)
}

pub fn format_lines(lines: &[OcrLine], max_chars: usize) -> String {
    let listing: Vec<String> = lines
        .iter()
        .map(|line| {
            let (x, y) = line.center();
            format!("({x},{y}) {}", line.text)
        })
        .collect();
    listing.join("\n").chars().take(max_chars).collect()
}

pub fn scale_lines(lines: &[OcrLine], factor: f64) -> Vec<OcrLine> {
    if !factor.is_finite() || factor <= 0.0 {
        return lines.to_vec();
    }
    let scale = |value: i32| (f64::from(value) / factor).round() as i32;
    lines
        .iter()
        .map(|line| OcrLine {
            text: line.text.clone(),
            left: scale(line.left),
            top: scale(line.top),
            right: scale(line.right),
            bottom: scale(line.bottom),
        })
        .collect()
}
