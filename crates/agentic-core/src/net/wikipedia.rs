use serde_json::Value;
use url::form_urlencoded::byte_serialize;

use super::html_text::html_to_text;
use super::search_result::format_result;

pub const WIKIPEDIA_ENDPOINT: &str =
    "https://en.wikipedia.org/w/api.php?action=query&list=search&format=json&srlimit=10&srsearch=";
const ARTICLE_BASE: &str = "https://en.wikipedia.org/wiki/";
const SNIPPET_CHARS: usize = 220;

pub fn parse_wikipedia_results(json: &str, limit: usize) -> Vec<String> {
    let Ok(root) = serde_json::from_str::<Value>(json) else {
        return Vec::new();
    };
    let hits = root["query"]["search"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    hits.iter()
        .filter_map(hit_fields)
        .take(limit)
        .enumerate()
        .map(|(index, (title, href, snippet))| format_result(index + 1, &title, &href, &snippet))
        .collect()
}

fn hit_fields(hit: &Value) -> Option<(String, String, String)> {
    let title = hit["title"].as_str()?.trim();
    if title.is_empty() {
        return None;
    }
    let slug: String = byte_serialize(title.replace(' ', "_").as_bytes()).collect();
    let snippet = html_to_text(hit["snippet"].as_str().unwrap_or_default(), SNIPPET_CHARS)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    Some((title.to_string(), format!("{ARTICLE_BASE}{slug}"), snippet))
}
