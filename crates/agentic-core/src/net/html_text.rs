use super::html_tables::{Segment, has_table, split_segments};
use crate::table_text::table_to_text;

const SCRIPT_OPEN: &[u8] = b"<script";
const SCRIPT_CLOSE: &str = "</script";
const STYLE_OPEN: &[u8] = b"<style";
const STYLE_CLOSE: &str = "</style";
const ELLIPSIS: char = '…';
const JOINER: &str = "\n";
const ENTITIES: [(&str, &str); 6] = [
    ("&amp;", "&"),
    ("&lt;", "<"),
    ("&gt;", ">"),
    ("&quot;", "\""),
    ("&#39;", "'"),
    ("&nbsp;", " "),
];

pub fn html_to_text(html: &str, max_chars: usize) -> String {
    if !has_table(html) {
        return flatten_html(html, max_chars);
    }
    let mut parts: Vec<String> = Vec::new();
    let mut used = 0;
    for segment in split_segments(html) {
        let remaining = max_chars.saturating_sub(used);
        if remaining == 0 {
            break;
        }
        let text = match segment {
            Segment::Text(text) => flatten_html(text, remaining),
            Segment::Table(grid) => fit(&table_to_text(&grid), remaining),
        };
        if !text.is_empty() {
            used += text.chars().count() + JOINER.len();
            parts.push(text);
        }
    }
    parts.join(JOINER)
}

fn fit(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        return text.to_string();
    }
    let mut cut: String = text.chars().take(limit).collect();
    cut.push(ELLIPSIS);
    cut
}

pub(super) fn flatten_html(html: &str, max_chars: usize) -> String {
    let mut scanner = Scanner {
        html,
        lower: html.to_ascii_lowercase(),
        out: String::with_capacity(html.len().min(max_chars)),
        in_tag: false,
        skip_until: None,
        chars: 0,
    };
    scanner.run(max_chars);
    decode_entities(&scanner.out)
}

struct Scanner<'a> {
    html: &'a str,
    lower: String,
    out: String,
    in_tag: bool,
    skip_until: Option<&'static str>,
    chars: usize,
}

impl Scanner<'_> {
    fn run(&mut self, max_chars: usize) {
        let bytes = self.html.as_bytes();
        let mut index = 0;
        while index < bytes.len() {
            if self.skip_until.is_some() {
                self.skip_block(index);
                index += 1;
                continue;
            }
            match bytes[index] {
                b'<' => self.open_tag(index),
                b'>' => self.close_tag(),
                _ if self.in_tag || !self.html.is_char_boundary(index) => {}
                _ => {
                    let width = self.push_char(index);
                    if self.chars >= max_chars {
                        self.out.push(ELLIPSIS);
                        return;
                    }
                    index += width;
                    continue;
                }
            }
            index += 1;
        }
    }

    fn rest(&self, index: usize) -> &[u8] {
        &self.lower.as_bytes()[index..]
    }

    fn skip_block(&mut self, index: usize) {
        let end_tag = self.skip_until.unwrap_or_default();
        if self.rest(index).starts_with(end_tag.as_bytes()) {
            self.skip_until = None;
            self.in_tag = true;
        }
    }

    fn open_tag(&mut self, index: usize) {
        if self.rest(index).starts_with(SCRIPT_OPEN) {
            self.skip_until = Some(SCRIPT_CLOSE);
        } else if self.rest(index).starts_with(STYLE_OPEN) {
            self.skip_until = Some(STYLE_CLOSE);
        } else {
            self.in_tag = true;
        }
    }

    fn close_tag(&mut self) {
        if self.in_tag {
            self.in_tag = false;
            self.push_space();
        }
    }

    fn push_char(&mut self, index: usize) -> usize {
        let Some(ch) = self.html[index..].chars().next() else {
            return 1;
        };
        if matches!(ch, '\n' | '\r' | '\t') {
            self.push_space();
        } else {
            self.out.push(ch);
            self.chars += 1;
        }
        ch.len_utf8()
    }

    fn push_space(&mut self) {
        if !self.out.ends_with(' ') && !self.out.ends_with('\n') {
            self.out.push(' ');
            self.chars += 1;
        }
    }
}

fn decode_entities(text: &str) -> String {
    ENTITIES
        .iter()
        .fold(text.to_string(), |acc, (entity, plain)| {
            acc.replace(entity, plain)
        })
        .trim()
        .to_string()
}
