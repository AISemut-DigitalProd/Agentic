use super::html_text::html_to_text;
use super::page_extract::is_http_url;
use super::search_result::format_result;

pub const BING_RSS_ENDPOINT: &str = "https://www.bing.com/search?format=rss&q=";
const ITEM_OPEN: &str = "<item>";
const ITEM_CLOSE: &str = "</item>";
const TITLE_CHARS: usize = 140;
const SNIPPET_CHARS: usize = 220;
const CDATA_OPEN: &str = "<![CDATA[";
const CDATA_CLOSE: &str = "]]>";

pub fn parse_bing_rss_results(xml: &str, limit: usize) -> Vec<String> {
    xml.split(ITEM_OPEN)
        .skip(1)
        .filter_map(|chunk| chunk.split(ITEM_CLOSE).next())
        .filter_map(item_fields)
        .take(limit)
        .enumerate()
        .map(|(index, (title, href, snippet))| format_result(index + 1, &title, &href, &snippet))
        .collect()
}

fn item_fields(item: &str) -> Option<(String, String, String)> {
    let title = html_to_text(&tag_text(item, "title")?, TITLE_CHARS);
    let href = tag_text(item, "link")?.trim().to_string();
    if title.is_empty() || !is_http_url(&href) {
        return None;
    }
    let snippet = tag_text(item, "description")
        .map(|text| html_to_text(&text, SNIPPET_CHARS))
        .unwrap_or_default();
    Some((title, href, snippet))
}

fn tag_text(item: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let start = item.find(&open)? + open.len();
    let end = item[start..].find(&close)? + start;
    let raw = item[start..end].trim();
    let unwrapped = raw
        .strip_prefix(CDATA_OPEN)
        .and_then(|inner| inner.strip_suffix(CDATA_CLOSE))
        .unwrap_or(raw);
    Some(unwrapped.to_string())
}
