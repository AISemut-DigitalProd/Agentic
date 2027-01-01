use serde_json::Value;

use super::html_text::html_to_text;
use super::json_series::sample_long_series;

const TITLE_CHARS: usize = 300;
const LINK_LABEL_CHARS: usize = 120;
const ANCHOR_OPEN: &str = "<a ";
const HREF_OPEN: &str = "href=\"";
const ANCHOR_CLOSE: &str = "</a>";
const BYTE_ORDER_MARK: char = '\u{feff}';

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageExtract {
    pub title: Option<String>,
    pub text: String,
    pub links: Vec<(String, String)>,
}

pub fn extract_title_and_links(html: &str, max_text: usize, max_links: usize) -> PageExtract {
    let lower = html.to_ascii_lowercase();
    PageExtract {
        title: page_title(html, &lower),
        text: html_to_text(html, max_text),
        links: page_links(html, &lower, max_links),
    }
}

pub fn compact_json_body(body: &str, max_chars: usize) -> Option<String> {
    let trimmed = body.trim_start_matches(BYTE_ORDER_MARK).trim();
    if !(trimmed.starts_with('{') || trimmed.starts_with('[')) {
        return None;
    }
    let mut parsed: Value = serde_json::from_str(trimmed).ok()?;
    let note = sample_long_series(&mut parsed);
    let body = serde_json::to_string(&parsed).ok()?;
    let compact = match note {
        Some(note) => format!("{note}\n{body}"),
        None => body,
    };
    if compact.chars().count() <= max_chars {
        return Some(compact);
    }
    let mut cut: String = compact.chars().take(max_chars).collect();
    cut.push('…');
    Some(cut)
}

pub fn is_http_url(href: &str) -> bool {
    href.starts_with("http://") || href.starts_with("https://")
}

fn page_title(html: &str, lower: &str) -> Option<String> {
    let start = lower.find("<title")?;
    let open_end = lower[start..].find('>').map(|offset| start + offset + 1)?;
    let close = lower[open_end..]
        .find("</title>")
        .map(|offset| open_end + offset)?;
    let cleaned = html_to_text(&html[open_end..close], TITLE_CHARS);
    (!cleaned.is_empty()).then_some(cleaned)
}

fn page_links(html: &str, lower: &str, max_links: usize) -> Vec<(String, String)> {
    let mut links: Vec<(String, String)> = Vec::new();
    let mut cursor = 0;
    while links.len() < max_links {
        let Some((href, label, next)) = next_anchor(html, lower, cursor) else {
            break;
        };
        cursor = next;
        if !is_http_url(&href) || links.iter().any(|(_, seen)| *seen == href) {
            continue;
        }
        let label = if label.is_empty() {
            href.clone()
        } else {
            label
        };
        links.push((label, href));
    }
    links
}

fn next_anchor(html: &str, lower: &str, cursor: usize) -> Option<(String, String, usize)> {
    let at = cursor + lower[cursor..].find(ANCHOR_OPEN)?;
    let href_start = at + lower[at..].find(HREF_OPEN)? + HREF_OPEN.len();
    let href_len = lower[href_start..].find('"')?;
    let href = html[href_start..href_start + href_len].trim().to_string();
    let tag_end = href_start + lower[href_start..].find('>')? + 1;
    let close = lower[tag_end..].find(ANCHOR_CLOSE)?;
    let label = html_to_text(&html[tag_end..tag_end + close], LINK_LABEL_CHARS);
    Some((href, label, tag_end + close + ANCHOR_CLOSE.len()))
}
