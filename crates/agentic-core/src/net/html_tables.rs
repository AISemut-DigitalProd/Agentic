use super::html_text::flatten_html;

const TABLE_TAG: &str = "table";
const TABLE_OPEN: &str = "<table";
const TABLE_CLOSE: &str = "</table";
const CELL_CHARS: usize = 200;
const ROW_TAG: &str = "tr";
const CELL_TAGS: [&str; 2] = ["td", "th"];
const TAG_END: u8 = b'>';
const TAG_BOUNDARIES: &[u8; 6] = b" >/\t\n\r";

pub enum Segment<'a> {
    Text(&'a str),
    Table(Vec<Vec<String>>),
}

pub fn has_table(html: &str) -> bool {
    find_tag(&html.to_ascii_lowercase(), TABLE_OPEN, 0).is_some()
}

pub fn split_segments(html: &str) -> Vec<Segment<'_>> {
    let lower = html.to_ascii_lowercase();
    let mut segments = Vec::new();
    let mut cursor = 0;
    while let Some(start) = find_tag(&lower, TABLE_OPEN, cursor) {
        let Some(end) = table_end(&lower, start) else {
            break;
        };
        segments.push(Segment::Text(&html[cursor..start]));
        let grid = parse_grid(&html[start..end], &lower[start..end]);
        segments.push(Segment::Table(grid));
        cursor = end;
    }
    segments.push(Segment::Text(&html[cursor..]));
    segments
}

fn find_tag(lower: &str, name: &str, from: usize) -> Option<usize> {
    let mut cursor = from;
    while let Some(offset) = lower[cursor..].find(name) {
        let start = cursor + offset;
        let after = start + name.len();
        let boundary = lower
            .as_bytes()
            .get(after)
            .is_some_and(|byte| TAG_BOUNDARIES.contains(byte));
        if boundary {
            return Some(start);
        }
        cursor = after;
    }
    None
}

fn table_end(lower: &str, start: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut cursor = start;
    loop {
        let open = find_tag(lower, TABLE_OPEN, cursor);
        let close = find_tag(lower, TABLE_CLOSE, cursor)?;
        match open {
            Some(open) if open < close => {
                depth += 1;
                cursor = open + TABLE_OPEN.len();
            }
            _ => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return after_tag(lower, close);
                }
                cursor = close + TABLE_CLOSE.len();
            }
        }
    }
}

fn after_tag(lower: &str, tag_start: usize) -> Option<usize> {
    let offset = lower.as_bytes()[tag_start..]
        .iter()
        .position(|byte| *byte == TAG_END)?;
    Some(tag_start + offset + 1)
}

fn tag_name(tag: &str) -> (bool, &str) {
    let closing = tag.starts_with('/');
    let body = tag.trim_start_matches('/');
    let end = body
        .find(|character: char| !character.is_ascii_alphanumeric())
        .unwrap_or(body.len());
    (closing, &body[..end])
}

#[derive(Default)]
struct GridBuilder {
    grid: Vec<Vec<String>>,
    row: Vec<String>,
    cell_start: Option<usize>,
}

impl GridBuilder {
    fn end_cell(&mut self, html: &str, end: usize) {
        if let Some(start) = self.cell_start.take() {
            let cell = flatten_html(&html[start..end.max(start)], CELL_CHARS);
            self.row.push(cell);
        }
    }

    fn end_row(&mut self) {
        let row = std::mem::take(&mut self.row);
        if row.iter().any(|cell| !cell.is_empty()) {
            self.grid.push(row);
        }
    }
}

struct Tag<'a> {
    closing: bool,
    name: &'a str,
    open: usize,
    close: usize,
}

fn parse_grid(html: &str, lower: &str) -> Vec<Vec<String>> {
    let mut builder = GridBuilder::default();
    let mut depth = 0usize;
    let mut cursor = 0;
    while let Some(offset) = lower[cursor..].find('<') {
        let open = cursor + offset;
        let Some(close) = lower[open..].find('>').map(|found| open + found) else {
            break;
        };
        let (closing, name) = tag_name(&lower[open + 1..close]);
        cursor = close + 1;
        if name == TABLE_TAG {
            depth = if closing {
                depth.saturating_sub(1)
            } else {
                depth + 1
            };
        } else if depth == 1 {
            let tag = Tag {
                closing,
                name,
                open,
                close,
            };
            apply_tag(&mut builder, html, &tag);
        }
    }
    builder.end_cell(html, html.len());
    builder.end_row();
    builder.grid
}

fn apply_tag(builder: &mut GridBuilder, html: &str, tag: &Tag) {
    if tag.name == ROW_TAG {
        builder.end_cell(html, tag.open);
        builder.end_row();
    } else if CELL_TAGS.contains(&tag.name) {
        builder.end_cell(html, tag.open);
        if !tag.closing {
            builder.cell_start = Some(tag.close + 1);
        }
    }
}
